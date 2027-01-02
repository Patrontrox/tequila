//! Two small functions the engine runs many times a frame, written anew with the same result in fewer steps. Opt-in, not compared in the game yet:
//! `LARP_PC_HOT_FUNCTIONS=1` for both and those of [`super::seen_and_waited`], or some of the names.
//!
//! - `buckets`: a hash table's nodes go back to its free list. Empty buckets, nearly all of them, are passed over sixteen at a time and not written
//!   again. With AVX-512 (Ryzen 7000 and 9000) a table of 4,096 buckets and 64 nodes took 23% less time than with AVX2, on a Xeon outside the game.
//! - `release`: a job that is done is taken off the counts of those that wait for it, 256 jobs at a time where the engine has 128. (512 at a time
//!   were no faster.)
//!
//! From Ravana 1.0.0 (`ravana-runtime/src/title_jobs`, github.com/iamsandakelum/ravana, GPL-3.0-or-later): what the functions do, where they are
//! and how they begin. Its other two, a look-up and spheres around a point, are not here: they do the engine's work with the engine's instructions.
use std::arch::x86_64::*;

use super::title_code::{self, Site};

/// Name, place and first bytes (whole instructions, a jump fits in), and ours with AVX2 and with AVX-512.
struct Function {
    name: &'static str,
    site: Site,
    avx2: usize,
    avx512: usize,
}

fn functions() -> [Function; 2] {
    let release = release as *const () as usize;
    [
        Function {
            name: "buckets",
            site: Site { at: 0x55a_e100, bytes: &[0x56, 0x48, 0x8b, 0x81, 0x10, 0x00, 0x0f, 0x00] },
            avx2: buckets_avx2 as *const () as usize,
            avx512: buckets_avx512 as *const () as usize,
        },
        Function {
            name: "release",
            site: Site { at: 0x4e5_3ad0, bytes: &[0x48, 0x0f, 0xbf, 0xc2, 0x48, 0xc7, 0xc2, 0xe0, 0xfd, 0xff, 0xff] },
            avx2: release,
            avx512: release,
        },
    ]
}

/// Which of them somebody asked for.
pub(super) fn asked(said: Option<&str>, name: &str) -> bool {
    said.is_some_and(|said| said.split(',').map(str::trim).any(|word| word == "1" || word.eq_ignore_ascii_case(name)))
}

/// What the switch says, which is for all of them, or the variable, which may name some.
pub(super) fn said() -> Option<String> {
    match crate::settings::trials::said(larp_game::settings::Ours::EngineFunctions) {
        Some(on) => Some(on.to_string()),
        None => std::env::var("LARP_PC_HOT_FUNCTIONS").ok(),
    }
}

/// Call before the game runs.
pub(super) fn install(base: usize) {
    let said = said();
    let avx512 = is_x86_feature_detected!("avx512f");
    if !is_x86_feature_detected!("avx2") {
        return;
    }
    for function in functions().iter().filter(|f| asked(said.as_deref(), f.name)) {
        let ours = if avx512 { function.avx512 } else { function.avx2 };
        // SAFETY: the mapped program of the build, of which nothing runs yet. The bytes there are compared, ours takes the same arguments and does
        // the same, and the processor was asked for what it needs.
        match unsafe { place(base, function, ours) } {
            Ok(()) => tracing::info!("the engine: `{}` is ours (engine_functions)", function.name),
            Err(why) => tracing::warn!("the engine: `{}` stays the game's: {why}", function.name),
        }
    }
}

/// # Safety
/// `base` is the mapped program of the build, of which nothing runs yet; `ours` does what `function` does.
unsafe fn place(base: usize, function: &Function, ours: usize) -> Result<(), String> {
    // SAFETY: by contract.
    unsafe {
        title_code::compare(base, &[&function.site])?;
        larp_loader::replace(base + function.site.at, function.site.bytes, ours).map_err(|e| e.to_string())
    }
}

/// # Safety
/// There is a `T` at `at`, in whatever alignment.
#[inline(always)]
unsafe fn get<T: Copy>(at: usize) -> T {
    // SAFETY: by contract.
    unsafe { (at as *const T).read_unaligned() }
}

/// # Safety
/// `at` can be written.
#[inline(always)]
unsafe fn put<T>(at: usize, value: T) {
    // SAFETY: by contract.
    unsafe { (at as *mut T).write_unaligned(value) }
}

/// `buckets(owner) -> table`. The table at the owner's `+0xf0010` has buckets, each the first node of a chain or none. Bucket after bucket the nodes go
/// to the front of its free list, until as many went as it has (a chain always as a whole). Then it has none, and the owner's word at `+0xf001c` is 0x3000.
/// `held`: which of the sixteen buckets there have a chain.
///
/// # Safety
/// As the engine's: an owner whose table nobody else has in hand.
#[inline(always)]
unsafe fn empty(owner: usize, held: impl Fn(usize) -> u32) -> usize {
    // SAFETY: by contract; the offsets are the engine's.
    unsafe {
        let table: usize = get(owner + 0xf_0010);
        let (count, mut left) = (get::<u32>(table + 8) as usize, get::<u32>(table + 0x10));
        if left != 0 && count != 0 {
            let first: usize = get(table);
            let mut free: usize = get(table + 0x28);
            let mut take = |bucket: usize, left: &mut u32| {
                let mut node: usize = get(bucket);
                while node != 0 {
                    let next = get(node + 0x20);
                    put(node, free);
                    free = node;
                    *left = left.wrapping_sub(1);
                    node = next;
                }
                put(bucket, 0usize);
            };
            let mut at = 0;
            while left != 0 && count - at >= 16 {
                let mut set = held(first + at * 8);
                while set != 0 && left != 0 {
                    take(first + (at + set.trailing_zeros() as usize) * 8, &mut left);
                    set &= set - 1;
                }
                at += 16;
            }
            while left != 0 && at < count {
                let bucket = first + at * 8;
                if get::<usize>(bucket) != 0 {
                    take(bucket, &mut left);
                }
                at += 1;
            }
            put(table + 0x28, free);
        }
        put(table + 0x10, 0u32);
        put(owner + 0xf_001c, 0x3000u32);
        table
    }
}

/// # Safety
/// [`empty`]'s, and AVX2.
#[target_feature(enable = "avx2")]
unsafe extern "system" fn buckets_avx2(owner: usize) -> usize {
    // SAFETY: by contract.
    unsafe {
        empty(owner, |at| {
            let none = |n: usize| {
                let four = _mm256_loadu_si256((at + n * 32) as *const _);
                _mm256_movemask_pd(_mm256_castsi256_pd(_mm256_cmpeq_epi64(four, _mm256_setzero_si256()))) as u32
            };
            !(none(0) | none(1) << 4 | none(2) << 8 | none(3) << 12) & 0xffff
        })
    }
}

/// # Safety
/// [`empty`]'s, and AVX-512 (F).
#[target_feature(enable = "avx512f")]
unsafe extern "system" fn buckets_avx512(owner: usize) -> usize {
    // SAFETY: by contract.
    unsafe {
        empty(owner, |at| {
            let some = |n: usize| {
                let eight = _mm512_loadu_si512((at + n * 64) as *const _);
                u32::from(_mm512_test_epi64_mask(eight, eight))
            };
            some(0) | some(1) << 8
        })
    }
}

/// The bytes of a plane, and of a job's row of those that wait for it: a bit for each of the 4,352 jobs.
const PLANE: usize = 0x220;

/// `release(graph, job)`. From the graph's `+0x310` on are seven planes, the bits of how many jobs each job still waits for, the lowest first, and an
/// eighth with those that wait for any. The rows are where `+0x1aa0` says. One is taken off the count of each job in the row of `job` (modulo 128),
/// the eighth plane is written anew, and the byte at `+0x1850` is set.
///
/// # Safety
/// As the engine's: a graph of its own that nobody else has in hand, and a job of it. AVX2.
#[target_feature(enable = "avx2")]
unsafe extern "system" fn release(graph: usize, job: u32) {
    // SAFETY: by contract.
    unsafe {
        let row = get::<usize>(graph + 0x1aa0).wrapping_add((job as i16 as isize as usize).wrapping_mul(PLANE));
        let planes = graph + 0x310;
        for at in (0..PLANE).step_by(32) {
            let mut borrow = _mm256_loadu_si256((row + at) as *const __m256i);
            let mut waits = _mm256_setzero_si256();
            for bit in 0..7 {
                let place = (planes + bit * PLANE + at) as *mut __m256i;
                let was = _mm256_loadu_si256(place);
                let is = _mm256_xor_si256(was, borrow);
                _mm256_storeu_si256(place, is);
                borrow = _mm256_andnot_si256(was, borrow);
                waits = _mm256_or_si256(waits, is);
            }
            _mm256_storeu_si256((planes + 7 * PLANE + at) as *mut __m256i, waits);
        }
        put(graph + 0x1850, 1u8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look random, the same each time.
    struct Dice(u64);

    impl Dice {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    fn at<T>(of: &[T]) -> usize {
        of.as_ptr() as usize
    }

    fn can(wide: bool) -> bool {
        is_x86_feature_detected!("avx2") && (!wide || is_x86_feature_detected!("avx512f"))
    }

    #[test]
    fn named_alone_or_all() {
        assert!([None, Some(""), Some("0"), Some("release")].iter().all(|said| !asked(*said, "buckets")));
        assert!([Some("1"), Some("buckets"), Some("release, Buckets")].iter().all(|said| asked(*said, "buckets")));
    }

    /// The free list and the chains of a table of `count` buckets, as numbers of nodes.
    fn emptied(count: usize, chains: &[(usize, usize)], says: u32, ours: unsafe extern "system" fn(usize) -> usize) -> (Vec<usize>, Vec<usize>, u32, u32) {
        let mut nodes = vec![[0usize; 5]; chains.iter().map(|c| c.1).sum::<usize>() + 1];
        let mut buckets = vec![0usize; count];
        let base = nodes.as_ptr() as usize;
        let mut n = 1;
        for &(bucket, long) in chains {
            for _ in 0..long {
                nodes[n][4] = buckets[bucket];
                buckets[bucket] = base + n * 40;
                n += 1;
            }
        }
        // (Node 0 was free before.)
        let table = [at(&buckets), count, says as usize, 0, 0, base];
        let owner = vec![0usize; 0xf_0028 / 8];
        // SAFETY: an owner as the engine's, and the processor was asked.
        unsafe {
            put(at(&owner) + 0xf_0010, at(&table));
            assert_eq!(ours(at(&owner)), at(&table));
            let mut free = Vec::new();
            let mut node: usize = get(at(&table) + 0x28);
            while node != 0 {
                free.push((node - base) / 40);
                node = get(node);
            }
            let left = (0..count).filter(|&b| get::<usize>(at(&buckets) + b * 8) != 0).collect();
            (free, left, get(at(&table) + 0x10), get(at(&owner) + 0xf_001c))
        }
    }

    #[test]
    fn a_tables_nodes_go_to_its_free_list_in_order() {
        for (wide, ours) in [(false, buckets_avx2 as unsafe extern "system" fn(usize) -> usize), (true, buckets_avx512)] {
            if !can(wide) {
                continue;
            }
            // The last made of a chain is its first node, and the last freed is the first of the list.
            let all = emptied(37, &[(0, 2), (15, 1), (16, 1), (35, 3)], 7, ours);
            assert_eq!(all, (vec![5, 6, 7, 4, 3, 1, 2, 0], vec![], 0, 0x3000));
            let some = emptied(37, &[(0, 2), (15, 1), (16, 1), (35, 3)], 3, ours);
            assert_eq!(some, (vec![3, 1, 2, 0], vec![16, 35], 0, 0x3000), "no more than it says it has");
            assert_eq!(emptied(37, &[(4, 1)], 0, ours), (vec![0], vec![4], 0, 0x3000));
        }
    }

    #[test]
    fn a_job_that_is_done_is_taken_off_the_counts() {
        let mut dice = Dice(5);
        if can(false) {
            for shift in [0, 16] {
                let mut graph = vec![0u8; 0x1ab0 + shift];
                let rows: Vec<u8> = (0..3 * PLANE).map(|_| (dice.next() & dice.next()) as u8).collect();
                let base = graph.as_mut_ptr() as usize + shift;
                for byte in &mut graph[shift + 0x310..shift + 0x310 + 7 * PLANE] {
                    *byte = dice.next() as u8;
                }
                // SAFETY: inside the graph.
                unsafe { put(base + 0x1aa0, at(&rows)) };
                let bit = |graph: &[u8], plane: usize, job: usize| graph[shift + 0x310 + plane * PLANE + job / 8] >> (job % 8) & 1;
                let count = |graph: &[u8], job| (0..7).fold(0, |sum, plane| sum | bit(graph, plane, job) << plane);
                let was = graph.clone();
                // SAFETY: a graph as the engine's, and the processor was asked.
                unsafe { release(base, 0xabc_0002) };
                for job in 0..PLANE * 8 {
                    let one = rows[2 * PLANE + job / 8] >> (job % 8) & 1;
                    let is = count(&graph, job);
                    assert_eq!(is, count(&was, job).wrapping_sub(one) & 127, "{job}");
                    assert_eq!(bit(&graph, 7, job), u8::from(is != 0), "{job}");
                }
                assert_eq!(graph[shift + 0x1850], 1);
                let beside = |g: &[u8]| [&g[..shift + 0x310], &g[shift + 0x310 + 8 * PLANE..shift + 0x1850], &g[shift + 0x1851..]].concat();
                assert_eq!(beside(&graph), beside(&was));
            }
        }
    }

    #[test]
    fn other_code_is_left_alone() {
        use crate::engine::title_code::image::Image;
        let all = functions();
        let image = Image::new(&all.iter().map(|f| &f.site).collect::<Vec<_>>());
        for function in &all {
            let first = function.site.bytes[0];
            image.write(function.site.at, &[first ^ 1]);
            // SAFETY: the test's own image, which nothing runs.
            assert!(unsafe { place(image.base, function, function.avx2) }.is_err());
            image.write(function.site.at, &[first]);
            // SAFETY: the same.
            unsafe { place(image.base, function, function.avx2) }.unwrap();
            assert_eq!(image.read(function.site.at, 1), [0xe9], "a jump");
        }
    }
}
