//! The lanes stepped 16 at a time with AVX-512, for the processors that have
//! its byte instructions (Zen 4 and later, Ice Lake to Rocket Lake). The same
//! round as `avx2.rs`, whose comments say what each step is for, with about
//! half the work: every field of a lane but its state fits 16 bits, so all 16
//! lanes are one register; the lane flags are mask registers; and the bytes
//! of a round reach their lanes with one deposit and one expand.

use std::arch::x86_64::*;

use super::{
    BAD_END, BUCKETS, CHUNK, Error, LOW, Lanes, MODELS, RECORD_SLACK, ROUND_BYTES, STUCK, Tables,
    legal_end,
};

/// Whether this processor runs [`run`].
pub(super) fn usable() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx512f")
        && has!("avx512bw")
        && has!("avx512vl")
        && has!("avx512dq")
        && has!("avx512vbmi2")
        && has!("bmi2")
        && has!("popcnt")
}

/// What the lanes' models give per bucket: two values of 16 lanes each, side
/// by side in one register.
#[repr(C, align(64))]
struct Pair([[u16; 16]; 2]);

pub(super) struct Models {
    /// The buckets' starts - 1 (1-8; 65535, which no slot is above, for an
    /// unused one), twice.
    bounds: [Pair; BUCKETS - 1],
    /// Decode frequency and its reciprocal ([`Models::set`]).
    freq: [Pair; BUCKETS],
    /// Start and first symbol.
    first: [Pair; BUCKETS],
}

impl Models {
    pub(super) const EMPTY: Self = Models {
        bounds: [const { Pair([[0; 16]; 2]) }; BUCKETS - 1],
        freq: [const { Pair([[0; 16]; 2]) }; BUCKETS],
        first: [const { Pair([[0; 16]; 2]) }; BUCKETS],
    };

    /// Lane `j` goes on with model `model`.
    pub(super) fn set(&mut self, t: &Tables, j: usize, model: u8) {
        let model = usize::from(model) % MODELS;
        let (start, slots) = (&t.start[model], &t.slots[model]);
        for (b, bounds) in self.bounds.iter_mut().enumerate() {
            // Starts are 1 to 65536.
            let bound = (start[b + 1] - 1) as u16;
            bounds.0[0][j] = bound;
            bounds.0[1][j] = bound;
        }
        for b in 0..BUCKETS {
            let freq = slots[b].freq;
            self.freq[b].0[0][j] = freq as u16;
            // floor(2^16 / freq), at most 2^16 - 1: for an offset below 2^16
            // the upper half of the product is the quotient or one less.
            // Bucket 0 holds one symbol: its quotient is 0.
            self.freq[b].0[1][j] = match freq {
                0 => 0,
                _ if b == 0 => 0,
                _ => ((1 << 16) / freq).min(0xffff) as u16,
            };
            // Bucket 0's offsets count from slot 1.
            self.first[b].0[0][j] = if b == 0 { 1 } else { start[b] as u16 };
            self.first[b].0[1][j] = if b == 0 { 0 } else { 1 << (b - 1) };
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512dq,avx512vbmi2")]
#[inline]
fn load(p: &Pair) -> __m512i {
    // SAFETY: 64 bytes, aligned.
    unsafe { _mm512_load_si512((&raw const *p).cast()) }
}

/// 16 lanes of u32 as their low and high halves.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512dq,avx512vbmi2")]
fn halves(a: &[u32; 16]) -> (__m256i, __m256i) {
    // SAFETY: 16 u32 in bounds; an unaligned load.
    let v = unsafe { _mm512_loadu_si512(a.as_ptr().cast()) };
    (
        _mm512_cvtepi32_epi16(v),
        _mm512_cvtepi32_epi16(_mm512_srli_epi32::<16>(v)),
    )
}

/// The reverse of [`halves`].
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512dq,avx512vbmi2")]
fn store(a: &mut [u32; 16], lo: __m256i, hi: __m256i) {
    let hi = _mm512_slli_epi32::<16>(_mm512_cvtepu16_epi32(hi));
    let v = _mm512_or_si512(_mm512_cvtepu16_epi32(lo), hi);
    // SAFETY: 16 u32 in bounds; an unaligned store.
    unsafe { _mm512_storeu_si512(a.as_mut_ptr().cast(), v) };
}

/// One rANS decode per lane at states `hi << 16 | lo`, each lane with its
/// model in `m`: the symbols and the next states' halves, as [`super::rans`]
/// makes them.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512dq,avx512vbmi2")]
fn rans(m: &Models, hi: __m256i, lo: __m256i) -> (__m256i, __m256i, __m256i) {
    // The bucket: the last whose start is at or below the slot (starts
    // ascend). Buckets 0-4 and 5-8 are searched side by side.
    let slot = _mm512_broadcast_i64x4(lo);
    let reached = |b: usize| _mm512_cmpgt_epu16_mask(slot, load(&m.bounds[b - 1]));
    let (r1, r5) = (reached(1), reached(5));
    let (mut freq, mut first) = (load(&m.freq[0]), load(&m.first[0]));
    let (mut freq_up, mut first_up) = (load(&m.freq[5]), load(&m.first[5]));
    macro_rules! step {
        ($mask:expr, $b:expr, $freq:ident, $first:ident) => {
            let mask = $mask;
            $freq = _mm512_mask_mov_epi16($freq, mask, load(&m.freq[$b]));
            $first = _mm512_mask_mov_epi16($first, mask, load(&m.first[$b]));
        };
    }
    step!(r1, 1, freq, first);
    step!(reached(2), 2, freq, first);
    step!(reached(3), 3, freq, first);
    step!(reached(4), 4, freq, first);
    step!(reached(6), 6, freq_up, first_up);
    step!(reached(7), 7, freq_up, first_up);
    step!(reached(8), 8, freq_up, first_up);
    freq = _mm512_mask_mov_epi16(freq, r5, freq_up);
    first = _mm512_mask_mov_epi16(first, r5, first_up);
    let recip = _mm512_extracti64x4_epi64::<1>(freq);
    let freq = _mm512_castsi512_si256(freq);
    let offset = _mm256_sub_epi16(lo, _mm512_castsi512_si256(first));
    // The quotient, then one more where the reciprocal left it short (never
    // in bucket 0).
    let q = _mm256_mulhi_epu16(offset, recip);
    let rem = _mm256_sub_epi16(offset, _mm256_mullo_epi16(q, freq));
    let short = _mm256_mask_cmpge_epu16_mask(r1 as u16, rem, freq);
    let rem = _mm256_mask_sub_epi16(rem, short, rem, freq);
    let sym = _mm256_add_epi16(_mm512_extracti64x4_epi64::<1>(first), q);
    let sym = _mm256_mask_sub_epi16(sym, short, sym, _mm256_set1_epi16(-1));
    // hi * freq + rem, in halves. At slot 0, which the format never uses, the
    // remainder is -1, all ones in the upper half too.
    let product = _mm256_mullo_epi16(hi, freq);
    let next_lo = _mm256_add_epi16(product, rem);
    let carry = _mm256_cmplt_epu16_mask(next_lo, product);
    let next_hi = _mm256_mulhi_epu16(hi, freq);
    let next_hi = _mm256_mask_sub_epi16(next_hi, carry, next_hi, _mm256_set1_epi16(-1));
    let below = _mm256_testn_epi16_mask(lo, lo);
    let next_hi = _mm256_mask_add_epi16(next_hi, below, next_hi, _mm256_set1_epi16(-1));
    (sym, next_hi, next_lo)
}

/// [`rans`] in every lane with model `model`, at the states `x` (16 at a
/// time), for the tests: the symbols and next states.
///
/// # Safety
/// The processor is [`usable`].
#[cfg(test)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512dq,avx512vbmi2")]
pub(super) unsafe fn rans_all(t: &Tables, model: u8, x: &[u32]) -> Vec<(u32, u32)> {
    let mut m = Models::EMPTY;
    for j in 0..16 {
        m.set(t, j, model);
    }
    let mut decoded = Vec::with_capacity(x.len());
    for x in x.chunks_exact(16) {
        let (lo, hi) = halves(x.try_into().unwrap());
        let (sym, hi, lo) = rans(&m, hi, lo);
        let (mut a, mut b) = ([0; 16], [0; 16]);
        store(&mut a, sym, _mm256_setzero_si256());
        store(&mut b, lo, hi);
        decoded.extend(a.into_iter().zip(b));
    }
    decoded
}

/// Rounds of the schedule until `count` (at most [`CHUNK`]) more records are
/// done (see [`Lanes::run`]); the lane state is in registers between them.
///
/// # Safety
/// The processor is [`usable`].
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512dq,avx512vbmi2,bmi2,popcnt")]
pub(super) unsafe fn run(
    l: &mut Lanes,
    m: &mut Models,
    t: &Tables,
    records: &mut [u8],
    count: usize,
) -> Result<(), Error> {
    let (n, per, live) = (l.n, l.per, l.live);
    let stride = n * per;
    let positions = count * per;
    assert!(records.len() >= count * stride + RECORD_SLACK);
    assert!(positions <= 2 * CHUNK && matches!(per, 1 | 2));
    // Each position's symbols, 16 bytes apart; made records at the end.
    let mut rows = [[0u8; 16]; 2 * CHUNK];
    let src = l.src;
    let zero = _mm256_setzero_si256();
    let low_hi = _mm256_set1_epi16((LOW >> 16) as i16);
    let (mut lo, mut hi) = halves(&l.x);
    let (mut left, left_hi) = halves(&l.left);
    let bytes = |a: &[u32; 16]| {
        let v: [u8; 16] = std::array::from_fn(|j| a[j] as u8);
        // SAFETY: 16 bytes in bounds; an unaligned load.
        unsafe { _mm_loadu_si128(v.as_ptr().cast()) }
    };
    let (mut latch, mut out, mut symbols) = (bytes(&l.latch), bytes(&l.out), bytes(&l.symbols));
    // Lanes with 65536 payload bytes or more to go (a fragment has 65792 at
    // most), beyond what `left` holds.
    let mut over = u32::from(_mm256_test_epi16_mask(left_hi, left_hi));
    // The lane bits too stay in registers; the scalar code that takes over
    // now and then finds them in `l`.
    let (mut latched, mut holding, mut need, mut stalled, mut payload, mut done) =
        (l.latched, l.holding, l.need, l.stalled, l.payload, l.done);
    let (mut next, mut idle) = (l.next, l.idle);
    macro_rules! scalar {
        ($body:block) => {{
            (l.latched, l.need, l.payload) = (latched, need, payload);
            $body(latched, need, payload) = (l.latched, l.need, l.payload);
        }};
    }
    macro_rules! store_left {
        () => {
            store(&mut l.left, left, _mm256_maskz_set1_epi16(over as u16, 1))
        };
    }
    let mut pos = 0;
    while pos < positions {
        let active = !stalled & live;
        let pl = active & payload;
        let headers = active & !payload & latched;
        if headers != 0 {
            store(&mut l.latch, _mm256_cvtepu8_epi16(latch), zero);
            store_left!();
            scalar!({
                let mut h = headers;
                while h != 0 {
                    let j = h.trailing_zeros() as usize;
                    let first = l.phase[j] == 0;
                    l.header(t, j);
                    if first {
                        m.set(t, j, l.model[j]);
                    }
                    h &= h - 1;
                }
            });
            let left_hi;
            (left, left_hi) = halves(&l.left);
            over = u32::from(_mm256_test_epi16_mask(left_hi, left_hi));
        }
        // Payload steps: take the latched byte while below 2^24 ...
        let read = _mm256_mask_cmplt_epu16_mask((pl & latched) as u16, hi, low_hi);
        let hi1 = _mm256_mask_shldi_epi16::<8>(hi, read, hi, lo);
        let fresh = _mm256_cvtepu8_epi16(latch);
        let shifted = _mm256_or_si256(_mm256_slli_epi16::<8>(lo), fresh);
        let lo1 = _mm256_mask_mov_epi16(lo, read, shifted);
        left = _mm256_mask_add_epi16(left, read, left, _mm256_set1_epi16(-1));
        let read = u32::from(read);
        latched &= !read;
        // ... and decode while above.
        let above = _mm256_cmpgt_epu16_mask(hi1, low_hi)
            | _mm256_mask_test_epi16_mask(_mm256_cmpeq_epu16_mask(hi1, low_hi), lo1, lo1);
        let decode = above & pl as u16;
        let decoded = u32::from(decode);
        let (sym, next_hi, next_lo) = rans(m, hi1, lo1);
        let mut drained = u32::from(_mm256_testn_epi16_mask(left, left));
        if over != 0 {
            let wrapped = _mm256_cmpeq_epi16_mask(left, _mm256_set1_epi16(-1));
            over &= !(u32::from(wrapped) & read);
            drained &= !over;
        }
        hi = _mm256_mask_mov_epi16(hi1, decode, next_hi);
        lo = _mm256_mask_mov_epi16(lo1, decode, next_lo);
        out = _mm256_mask_cvtepi16_epi8(out, decode, sym);
        holding |= decoded;
        need = (need & !pl) | (pl & !drained & !latched);
        // At exactly 2^24 the lane neither reads nor decodes again; only a
        // lane that has delivered its symbols may end up there.
        let last = l.final_chunk && pos + 1 == positions;
        let draining = if last { done } else { 0 };
        if decoded & draining != 0 {
            return Err(BAD_END);
        }
        let mut ends = pl & !decoded & drained & !draining;
        if ends != 0 {
            store(&mut l.x, lo, hi);
            // A short refill needs another cycle before requesting a header.
            for j in 0..n {
                if read >> j & 1 != 0 && l.x[j] != LOW {
                    ends &= !(1 << j);
                }
            }
            scalar!({
                while ends != 0 {
                    l.end(ends.trailing_zeros() as usize)?;
                    ends &= ends - 1;
                }
            });
            (lo, hi) = halves(&l.x);
        }
        // The round's bytes: lanes that ask (and do not hold a symbol of a
        // position they have delivered), in order, 8 at most.
        let waiting = holding & done;
        let asking = need & !waiting & live;
        let ahead = &src[next..];
        let (input, limit) = if ahead.len() >= 16 {
            // SAFETY: 16 bytes in bounds.
            (unsafe { _mm_loadu_si128(ahead.as_ptr().cast()) }, 0xff)
        } else {
            // SAFETY: only the bytes in bounds are read.
            let input =
                unsafe { _mm_maskz_loadu_epi8((1u16 << ahead.len()) - 1, ahead.as_ptr().cast()) };
            (input, (1u32 << ahead.len().min(ROUND_BYTES)) - 1)
        };
        let fetch = _pdep_u32(limit, asking);
        let taken = fetch.count_ones();
        // A lane with no grant must also stall at EOF.
        stalled = (asking & !fetch) | waiting;
        latch = _mm_mask_expand_epi8(latch, fetch as u16, input);
        latched |= fetch;
        next += taken as usize;
        // Lanes that may, deliver their symbol of the position.
        let deliver = !stalled & holding & live;
        symbols = _mm_mask_mov_epi8(symbols, deliver as u16, out);
        holding &= !deliver;
        done |= deliver;
        let mut complete = done == live;
        if last {
            complete &= drained & live == live;
            if complete {
                store(&mut l.x, lo, hi);
                if l.x[..n].iter().any(|&state| !legal_end(state)) {
                    return Err(BAD_END);
                }
            }
        }
        // Whether a position ends with a round is as good as random: write
        // its symbols always, and only move on when it does.
        // SAFETY: a whole element of the array.
        unsafe { _mm_storeu_si128(rows[pos].as_mut_ptr().cast(), symbols) };
        pos += usize::from(complete);
        done &= u32::from(complete).wrapping_sub(1);
        idle = if (taken | deliver) != 0 || complete {
            0
        } else {
            idle + 1
        };
        if idle > 3 {
            return Err(STUCK);
        }
    }
    for i in 0..count {
        // SAFETY: rows are 16 bytes; 16 (`per` 1) or 32 (`per` 2) bytes from
        // `i * stride` lie within the records and their slack.
        unsafe {
            let to = records.as_mut_ptr().add(i * stride).cast::<__m128i>();
            let even = _mm_loadu_si128(rows[i * per].as_ptr().cast());
            if per == 1 {
                _mm_storeu_si128(to, even);
            } else {
                let odd = _mm_loadu_si128(rows[i * 2 + 1].as_ptr().cast());
                _mm_storeu_si128(to, _mm_unpacklo_epi8(even, odd));
                _mm_storeu_si128(to.add(1), _mm_unpackhi_epi8(even, odd));
            }
        }
    }
    store(&mut l.x, lo, hi);
    store_left!();
    store(&mut l.latch, _mm256_cvtepu8_epi16(latch), zero);
    store(&mut l.out, _mm256_cvtepu8_epi16(out), zero);
    store(&mut l.symbols, _mm256_cvtepu8_epi16(symbols), zero);
    (l.latched, l.holding, l.need, l.stalled, l.payload, l.done) =
        (latched, holding, need, stalled, payload, done);
    (l.next, l.idle) = (next, idle);
    Ok(())
}
