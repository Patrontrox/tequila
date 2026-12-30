//! Makes the blocks of every format but BC7 (`bc7_fast.rs`) from their
//! records with whole-register arithmetic: indices lie in 4-bit fields of a
//! u64, one per pixel, endpoints in the lanes of a vector. No PEXT here: it
//! takes hundreds of cycles on Zen 1 and 2. The scalar makers in `stream.rs`
//! are what the tests compare with.

use std::arch::x86_64::*;

use super::{
    ANCHOR2, BC6_BITS, BC6_CODE, BC6_LAYOUT, Bc6Ep, Bc6Ix, DICTIONARY, Error, HISTORY, Plain,
    Tables, bc6_index_bits, bc7_fast, references,
};

/// What references reach: nothing (reference 0), the dictionary standing in
/// for blocks -1 to -255, and the blocks so far, in one array. Which of the
/// three a reference means is as good as random, so asking costs more than
/// all else a block takes; here it is one index.
pub(super) struct Window<T> {
    /// 0: zero; then the 255 entries before `at`'s first position, 256.
    entries: [T; 2 * HISTORY],
    at: usize,
}

impl<T: Copy + Default> Window<T> {
    pub(super) fn new(dictionary: &[T]) -> Self {
        let mut entries = [T::default(); 2 * HISTORY];
        for (to, from) in entries[1..HISTORY].iter_mut().zip(dictionary.iter().rev()) {
            *to = *from;
        }
        debug_assert_eq!(dictionary.len(), DICTIONARY);
        Self {
            entries,
            at: HISTORY,
        }
    }

    /// The block `r` (at most 255) before the next.
    #[inline(always)]
    pub(super) fn get(&self, r: usize) -> &T {
        let some = usize::from(r != 0).wrapping_neg();
        // `at` is from 256 to 511.
        &self.entries[((self.at - (r & 255)) & some) % (2 * HISTORY)]
    }

    #[inline(always)]
    pub(super) fn push(&mut self, v: T) {
        self.entries[self.at % (2 * HISTORY)] = v;
        self.at += 1;
        if self.at == 2 * HISTORY {
            self.entries.copy_within(HISTORY + 1.., 1);
            self.at = HISTORY;
        }
    }
}

const LOW_BITS: u64 = 0x1111_1111_1111_1111;

/// The low three bits of each 4-bit field, packed.
#[inline(always)]
fn squeeze3(v: u64) -> u64 {
    // The gap is narrower than the fields: each half is masked by itself.
    let v = v & 0x0707_0707_0707_0707 | v >> 1 & 0x3838_3838_3838_3838;
    let v = v & 0x003f_003f_003f_003f | v >> 2 & 0x0fc0_0fc0_0fc0_0fc0;
    let v = v & 0x0000_0fff_0000_0fff | v >> 4 & 0x00ff_f000_00ff_f000;
    v & 0x00ff_ffff | v >> 8 & 0xffff_ff00_0000
}

/// The low two bits of each 4-bit field, packed.
#[inline(always)]
fn squeeze2(v: u64) -> u32 {
    let v = v & (3 * LOW_BITS);
    let v = (v | v >> 2) & 0x0f0f_0f0f_0f0f_0f0f;
    let v = (v | v >> 4) & 0x00ff_00ff_00ff_00ff;
    let v = (v | v >> 8) & 0x0000_ffff_0000_ffff;
    (v | v >> 16) as u32
}

// BC1, BC3, BC4, BC5.

/// [`Plain`], packed: an endpoint a byte, an index a 4-bit field.
#[derive(Clone, Copy, Default)]
pub(super) struct Packed {
    ep: u64,
    ix: [u64; 2],
}

impl Packed {
    fn new(p: &Plain) -> Self {
        let half = |ix: &[u8]| {
            ix.iter()
                .enumerate()
                .fold(0, |v, (p, &i)| v | u64::from(i & 7) << (4 * p))
        };
        Self {
            ep: u64::from_le_bytes(p.ep),
            ix: [half(&p.ix[..16]), half(&p.ix[16..])],
        }
    }
}

/// The index rank tables and dictionaries as the makers here use them.
pub(super) struct PlainTables {
    /// A 2x2 quad's four 2-bit residuals at the quad's pixels.
    quads1: [u32; 256],
    quads3: [u32; 256],
    bc1: Vec<Packed>,
    bc3: Vec<Packed>,
    bc4: Vec<Packed>,
    bc5: Vec<Packed>,
}

impl PlainTables {
    pub(super) fn new(t: &Tables) -> Self {
        let quads = |rank: &[u8; 256]| {
            rank.map(|v| {
                let v = u32::from(v);
                v & 3 | (v >> 2 & 3) << 4 | (v >> 4 & 3) << 16 | (v >> 6 & 3) << 20
            })
        };
        let pack = |d: &[Plain]| d.iter().map(Packed::new).collect();
        Self {
            quads1: quads(&t.rank1),
            quads3: quads(&t.rank3c),
            bc1: pack(&t.bc1),
            bc3: pack(&t.bc3),
            bc4: pack(&t.bc4),
            bc5: pack(&t.bc5),
        }
    }
}

#[inline(always)]
fn quads(table: &[u32; 256], s: &[u8; 4]) -> u64 {
    let q = |k: usize| u64::from(table[usize::from(s[k])]);
    q(0) | q(1) << 8 | q(2) << 32 | q(3) << 40
}

#[inline(always)]
fn pairs(rank: &[u8; 64], s: &[u8; 8]) -> u64 {
    // Spelled out: array::map and from_fn stay calls in some builds.
    let p = |k: usize| rank[usize::from(s[k] & 63)];
    u64::from_le_bytes([p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7)]) & (7 * LOW_BITS)
}

/// The sum of the references and residuals, endpoints zigzag coded, cut to
/// their widths by the masks.
#[inline(always)]
fn sum(ep: Packed, ix: Packed, residual: Packed, ep_mask: u64, ix_mask: [u64; 2]) -> Packed {
    const TOP: u64 = 0x8080_8080_8080_8080;
    let odd = residual.ep & 0x0101_0101_0101_0101;
    let r = (residual.ep >> 1 & !TOP) ^ (odd << 8).wrapping_sub(odd);
    let ep = ((ep.ep & !TOP) + (r & !TOP)) ^ ((ep.ep ^ r) & TOP);
    // Indices are below 8: a sum stays within its field.
    let ix = |k: usize| (ix.ix[k] + residual.ix[k]) & ix_mask[k];
    Packed {
        ep: ep & ep_mask,
        ix: [ix(0), ix(1)],
    }
}

/// Indices along the endpoint line to BC1's codes: 0, 2, 3, 1.
#[inline(always)]
fn color(ep: u64, ix: u64) -> u64 {
    let e = ep.to_le_bytes();
    let end = |k: usize| u64::from(e[k]) << 11 | u64::from(e[k + 1]) << 5 | u64::from(e[k + 2]);
    let codes = (ix >> 1 & LOW_BITS) | ((ix << 1) ^ ix) & (2 * LOW_BITS);
    end(0) | end(3) << 16 | u64::from(squeeze2(codes)) << 32
}

/// Indices along the endpoint line to BC4's codes: 0, 2-7, 1; endpoints are
/// kept 128 below their stored value.
#[inline(always)]
fn alpha(ends: u16, ix: u64) -> u64 {
    let codes = ix + ((ix | ix >> 1 | ix >> 2) & LOW_BITS);
    let codes = codes | (codes >> 3 & LOW_BITS);
    u64::from(ends ^ 0x8080) | squeeze3(codes) << 16
}

const EP_COLOR: u64 = 0x1f3f_1f1f_3f1f;
const IX2: u64 = 3 * LOW_BITS;
const IX3: u64 = 7 * LOW_BITS;

/// A maker of BC1, 3, 4 or 5 (`BC`) blocks for `stream::blocks`.
pub(super) fn plain<'a, const BC: u8>(
    t: &'a Tables,
    p: &'a PlainTables,
) -> impl FnMut(usize, &[u8], &mut [u8]) -> Result<(), Error> + 'a {
    let dictionary = match BC {
        1 => &p.bc1,
        3 => &p.bc3,
        4 => &p.bc4,
        _ => &p.bc5,
    };
    let mut window = Window::new(dictionary);
    move |_, s, block| {
        let (ep_ref, ix_ref) = references(s, matches!(BC, 3 | 5));
        let (ep, ix) = (*window.get(ep_ref), *window.get(ix_ref));
        let v = match BC {
            1 => {
                let s: &[u8; 12] = s.try_into().unwrap();
                let r = Packed {
                    ep: u64::from_le_bytes([s[2], s[3], s[4], s[5], s[6], s[7], 0, 0]),
                    ix: [quads(&p.quads1, &[s[8], s[9], s[10], s[11]]), 0],
                };
                sum(ep, ix, r, EP_COLOR, [IX2, 0])
            }
            3 => {
                let s: &[u8; 24] = s.try_into().unwrap();
                let r = Packed {
                    ep: u64::from_le_bytes([s[14], s[16], s[18], s[15], s[17], s[19], s[4], s[5]]),
                    ix: [
                        pairs(&t.rank3a, s[6..14].try_into().unwrap()),
                        quads(&p.quads3, s[20..24].try_into().unwrap()),
                    ],
                };
                sum(ep, ix, r, EP_COLOR | 0xffff << 48, [IX3, IX2])
            }
            4 => {
                let s: &[u8; 12] = s.try_into().unwrap();
                let r = Packed {
                    ep: u64::from_le_bytes([s[2], s[3], 0, 0, 0, 0, 0, 0]),
                    ix: [pairs(&t.rank4, s[4..12].try_into().unwrap()), 0],
                };
                sum(ep, ix, r, 0xffff, [IX3, 0])
            }
            _ => {
                let s: &[u8; 24] = s.try_into().unwrap();
                let r = Packed {
                    ep: u64::from_le_bytes([s[4], s[5], s[6], s[7], 0, 0, 0, 0]),
                    ix: [
                        pairs(&t.rank5, s[8..16].try_into().unwrap()),
                        pairs(&t.rank5, s[16..24].try_into().unwrap()),
                    ],
                };
                sum(ep, ix, r, 0xffff_ffff, [IX3, IX3])
            }
        };
        window.push(v);
        let halves = match BC {
            1 => [color(v.ep, v.ix[0]), 0],
            3 => [alpha((v.ep >> 48) as u16, v.ix[0]), color(v.ep, v.ix[1])],
            4 => [alpha(v.ep as u16, v.ix[0]), 0],
            _ => [
                alpha(v.ep as u16, v.ix[0]),
                alpha((v.ep >> 16) as u16, v.ix[1]),
            ],
        };
        for (out, half) in block.chunks_exact_mut(8).zip(halves) {
            out.copy_from_slice(&half.to_le_bytes());
        }
        Ok(())
    }
}

// BC6H.

/// Endpoints 0-3 as R G B and nothing; indices left-aligned in their fields.
#[derive(Clone, Copy, Default)]
#[repr(align(32))]
pub(super) struct Wide {
    ep: [u16; 16],
    ix: u64,
}

impl Wide {
    pub(super) fn new((ep, ix): &(Bc6Ep, Bc6Ix)) -> Self {
        let width = u32::from(bc6_index_bits(ix.mode));
        let index = |p: usize| match width {
            0 => 0,
            _ => u64::from((ix.ix[p] as u16) << (16 - width) >> 12),
        };
        Self {
            ep: std::array::from_fn(|k| ep.e[k / 4].get(k % 4).copied().unwrap_or(0)),
            ix: (0..16).fold(0, |v, p| v | index(p) << (4 * p)),
        }
    }
}

/// A run of the block's header: bits `mask` of endpoint lane `lane` from bit
/// `from` up, at bit `at` of half `half`.
#[derive(Clone, Copy)]
struct Field {
    lane: u8,
    from: u8,
    half: u8,
    at: u8,
    mask: u16,
}

/// What a BC6H mode's blocks have in common.
#[derive(Clone, Copy)]
struct Mode {
    /// Residuals to the top of their lanes, and what a sum keeps.
    scale: [u16; 16],
    mask: [u16; 16],
    code: u64,
    /// Where the partition goes in the upper half (its 5 bits are the last
    /// of the 82 of a two-subset header).
    fields: [Field; MOST_FIELDS],
    used: u8,
    /// Shifts of the base endpoint and the others (the same in all channels
    /// where it is read: the modes of one subset).
    base: u8,
    other: u8,
}

/// Runs of the longest header, and one more for one split between the halves.
const MOST_FIELDS: usize = 25;

static MODES: [Mode; 15] = {
    const NONE: Field = Field {
        lane: 0,
        from: 0,
        half: 0,
        at: 0,
        mask: 0,
    };
    const EMPTY: Mode = Mode {
        scale: [0; 16],
        mask: [0; 16],
        code: 0,
        fields: [NONE; MOST_FIELDS],
        used: 0,
        base: 0,
        other: 0,
    };
    let mut modes = [EMPTY; 15];
    let mut m = 1;
    while m < 15 {
        let bits = BC6_BITS[m];
        let mut out = EMPTY;
        let mut k = 0;
        while k < 16 {
            if k % 4 < 3 {
                let b = if k < 4 { bits[0] } else { bits[1 + k % 4] };
                out.scale[k] = 1 << (16 - b);
                out.mask[k] = 0xffff << (16 - b);
            }
            k += 1;
        }
        let (code, mut at) = BC6_CODE[m];
        out.code = code;
        out.base = 16 - bits[0];
        out.other = 16 - bits[1];
        let mut run = 0;
        while run < BC6_LAYOUT[m].len() {
            let r = BC6_LAYOUT[m][run];
            run += 1;
            if r.ch == 3 {
                // The partition: bits 77-81.
                assert!(at == 77 && run == BC6_LAYOUT[m].len());
                continue;
            }
            // In one piece, or two at the seam of the halves.
            let mut done = 0;
            while done < r.len {
                let here = at + done as u32;
                let room = 64 - here % 64;
                let left = (r.len - done) as u32;
                let len = if left < room { left } else { room };
                let b = if r.ep == 0 {
                    bits[0]
                } else {
                    bits[1 + r.ch as usize]
                };
                out.fields[out.used as usize] = Field {
                    lane: r.ep * 4 + r.ch,
                    from: 16 - b + r.first + done,
                    half: (here / 64) as u8,
                    at: (here % 64) as u8,
                    mask: ((1u32 << len) - 1) as u16,
                };
                out.used += 1;
                done += len as u8;
            }
            at += r.len as u32;
        }
        assert!(at == if m < 11 { 77 } else { 65 });
        modes[m] = out;
        m += 1;
    }
    modes
};

/// A byte's bits, each followed by a zero.
static SPREAD: [u16; 256] = {
    let mut t = [0; 256];
    let mut b = 0;
    while b < 256 {
        let mut k = 0;
        while k < 8 {
            t[b] |= ((b >> k & 1) << (2 * k)) as u16;
            k += 1;
        }
        b += 1;
    }
    t
};

/// Makes the next BC6H block from its record.
///
/// # Safety
/// The processor has AVX2.
#[target_feature(enable = "avx2")]
pub(super) unsafe fn bc6(
    s: &[u8; 32],
    block: &mut [u8],
    window: &mut Window<Wide>,
) -> Result<(), Error> {
    let (ep_ref, ix_ref) = references(s, true);
    let mode = usize::from(s[30].wrapping_add(1));
    if !(1..=14).contains(&mode) {
        return Err(Error("BC6H mode out of range"));
    }
    let m = &MODES[mode];
    let two = mode < 11;
    let wide = |k: usize| SPREAD[usize::from(s[k])] | SPREAD[usize::from(s[k + 1])] << 1;
    let b = |k: usize| u16::from(s[k]);
    let mut raw = [
        wide(4),
        wide(6),
        wide(8),
        0,
        wide(10),
        wide(12),
        wide(14),
        0, //
        b(16),
        b(18),
        b(20),
        0,
        b(17),
        b(19),
        b(21),
        0,
    ];
    if !two {
        raw[8..].fill(0);
    }
    let base = window.get(ep_ref).ep;
    let mut ep = [0u16; 16];
    // SAFETY: every array is 32 bytes; unaligned loads and a store.
    unsafe {
        let load = |a: &[u16; 16]| _mm256_loadu_si256(a.as_ptr().cast());
        let raw = load(&raw);
        let sign = _mm256_sub_epi16(
            _mm256_setzero_si256(),
            _mm256_and_si256(raw, _mm256_set1_epi16(1)),
        );
        let residual = _mm256_xor_si256(_mm256_srli_epi16::<1>(raw), sign);
        let sum = _mm256_add_epi16(load(&base), _mm256_mullo_epi16(residual, load(&m.scale)));
        _mm256_storeu_si256(ep.as_mut_ptr().cast(), _mm256_and_si256(sum, load(&m.mask)));
    }
    if !two {
        for c in 0..3 {
            ep[8 + c] = (ep[c] >> m.base) << m.other;
            ep[12 + c] = ep[4 + c];
        }
    }
    let bits = if two { 3 } else { 4 };
    let live = if two { 14 * LOW_BITS } else { 15 * LOW_BITS };
    let ix_base = window.get(ix_ref).ix;
    let ix = bc7_fast::indices(s, 0, bits, ix_base, live);
    window.push(Wide { ep, ix });
    // Fields: the working value has its top bit flipped.
    let mut halves = [m.code, 0];
    for f in &m.fields[..usize::from(m.used)] {
        let v = (ep[usize::from(f.lane & 15)] ^ 0x8000) >> (f.from & 15) & f.mask;
        halves[usize::from(f.half & 1)] |= u64::from(v) << (f.at & 63);
    }
    // The indices, theirs flipped too, each anchor pixel's without its top bit.
    let ix = ix ^ (8 * LOW_BITS);
    if two {
        let part = usize::from(s[31] & 31);
        let v = squeeze3(ix >> 1);
        let keep = (1u64 << (3 * u32::from(ANCHOR2[part]) + 2)) - 1;
        let v = v & keep | v >> 1 & !keep;
        let v = v & 3 | v >> 1 & !3;
        halves[1] |= (part as u64) << 13 | v << 18;
    } else {
        halves[1] |= (ix & 7 | ix >> 1 & !7) << 1;
    }
    block[..8].copy_from_slice(&halves[0].to_le_bytes());
    block[8..].copy_from_slice(&halves[1].to_le_bytes());
    Ok(())
}
