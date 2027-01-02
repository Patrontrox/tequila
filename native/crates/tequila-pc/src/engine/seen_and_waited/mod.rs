//! Functions the engine runs for each block of what is seen and for each piece of work, written anew with the same outcome: the switch
//! `engine_functions` ("Tests" in F10 and the launcher), beside those of [`super::hot_functions`], which has the variable too. Off by default.
//!
//! - `lines` ([`lines`]): what becomes of what is seen (marks, what is to be loaded and how urgent it is), once over the lines and not twice;
//! - `grids` ([`grids`]): which part of a grid of grass or stones a view sees, and whether one is near;
//! - `stages` ([`stages`]): what waited for a piece of work is let go, and its nodes go back to their pool together.
//!
//! From Mandy (MandyFR/mandy, `crates/leonida-sooner`, `0f0b7f41b`, `293d09f5e` and `ec214c57c` by OreoFR, GPL-3.0-or-later). Its author compared each with
//! the title's own code to the last bit, and measured them in the game by turns with the title's, on an RTX 4070 Laptop at 1280x720: 0.33 ms less a frame for
//! the first two (give or take 0.15), and 0.21 (0.11) for the third together with one that is here already, on by default (`LARP_STREAM_BIT_TEST_OR`).
//! Nothing is measured here. Her curves and keys are not here, as no gain in a frame is told of them; those for hidden triangles, balls and jobs that
//! wait are here by other ways (`avx512`, `hot_functions`).
//!
//! Each goes in whole, and only where all the code it stands for and counts on is the one known.
use std::arch::x86_64::*;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use super::image;

/// An array of what `expr` is for each number. (What `map` and its like are given is a function of its own here, which would be made without AVX2.)
macro_rules! for_each {
    ($n:ident in [$($number:literal),*] => $expr:expr) => {
        [$({
            let $n: usize = $number;
            $expr
        }),*]
    };
}

mod grids;
mod lines;
mod stages;

static TITLE: AtomicUsize = AtomicUsize::new(0);

/// Where the engine is mapped.
fn title() -> usize {
    TITLE.load(Relaxed)
}

/// Code of the engine's: where, how long, and its FNV-1a.
type Known = (usize, usize, u64);

struct Group {
    name: &'static str,
    /// Whole functions, and ours.
    functions: &'static [(Known, fn() -> usize)],
    /// Calls: where, what they call, and ours.
    calls: &'static [(usize, usize, fn() -> usize)],
    /// What ours count on beside those.
    beside: &'static [Known],
}

macro_rules! ours {
    ($f:path) => {
        || $f as *const () as usize
    };
}

static GROUPS: [Group; 3] = [
    Group {
        name: "lines",
        functions: &[((0x4F2_AB60, 1405, 0xB110_0251_E903_2131), ours!(emitted))],
        calls: &[],
        beside: &[
            (0x9_67E0, 1661, 0x5441_C274_39AE_F5A2),
            (0x4E7_CD20, 1160, 0x2981_12F4_B3E7_18A2),
            (0x4F2_B110, 326, 0x1712_A217_3297_BEC7),
            (0x4F2_B260, 27, 0x181C_B6C5_F9D2_95FB),
            (0x4F2_B280, 70, 0xF28E_BF2C_949E_95F5),
            (0x4F2_B2D0, 101, 0xA4B1_D7E5_E78D_BAA4),
        ],
    },
    Group {
        name: "grids",
        functions: &[],
        calls: &[
            (0xA_45C3, 0x4EF_DE00, ours!(grid_bounds)),
            (0xA_52AA, 0x4EF_DE00, ours!(grid_bounds)),
            (0xA_5BE8, 0x4E9_A620, ours!(grid_touched)),
            (0xA_5C44, 0x4E9_A620, ours!(grid_touched)),
            (0xA_5CB9, 0x4E9_A620, ours!(grid_touched)),
            (0xA_5D2E, 0x4E9_A620, ours!(grid_touched)),
        ],
        beside: &[
            // (What is before it is not as in the file: the loader puts calls there.)
            (0x4EF_DE51, 716, 0x5C35_30AA_E460_3E00),
            (0x4EF_E190, 3488, 0xC4CD_1876_1B0D_3D64),
            (0x4E9_A620, 163, 0x24D8_8609_5D76_E7C3),
            (0x4E9_A6D0, 1982, 0xDD0A_6478_D34D_8FBA),
        ],
    },
    Group {
        name: "stages",
        functions: &[
            ((0x4E7_EEA0, 688, 0x5F20_4BF2_7508_6EFF), ours!(stages::done)),
            ((0x4E7_F170, 461, 0x2596_AE9A_6EC1_4AE0), ours!(stages::release)),
        ],
        calls: &[],
        beside: &[],
    },
];

/// What the engine itself wants of a processor.
fn usable() -> bool {
    is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("popcnt")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash, &b| (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3))
}

/// Whether the code there is that one.
fn stands(base: usize, &(at, long, hash): &Known) -> Result<(), String> {
    let mut found = vec![0; long];
    if image::read(base + at, &mut found) && fnv1a(&found) == hash { Ok(()) } else { Err(format!("other code at +{at:#x}")) }
}

fn call(at: usize, to: usize) -> [u8; 5] {
    let mut bytes = [0xE8; 5];
    bytes[1..].copy_from_slice(&(to.wrapping_sub(at + 5) as i32).to_le_bytes());
    bytes
}

/// All of a group or nothing of it, unless the system refuses a page halfway.
///
/// # Safety
/// The engine of this build is mapped at `base` and nothing of it runs yet.
unsafe fn place(base: usize, group: &Group) -> Result<(), String> {
    for known in group.functions.iter().map(|f| &f.0).chain(group.beside) {
        stands(base, known)?;
    }
    for &(at, to, _) in group.calls {
        let mut found = [0; 5];
        if !image::read(base + at, &mut found) || found != call(at, to) {
            return Err(format!("another call at +{at:#x}"));
        }
    }
    for &((at, ..), ours) in group.functions {
        let mut first = [0; 5];
        image::read(base + at, &mut first);
        // SAFETY: the first bytes of the function just compared whole; ours takes what it takes and does the same.
        unsafe { larp_loader::replace(base + at, &first, ours()) }.map_err(|e| format!("+{at:#x}: {e}"))?;
    }
    for &(at, to, ours) in group.calls {
        // SAFETY: the same for a call.
        unsafe { larp_loader::call_site(base + at, &call(at, to), ours()) }.map_err(|e| format!("+{at:#x}: {e}"))?;
    }
    Ok(())
}

/// Puts those somebody asked for in place, before all others that change a part of their code. Whether `lines` is.
///
/// # Safety
/// As [`place`].
pub(super) unsafe fn install(base: usize) -> bool {
    let Some(said) = super::hot_functions::said() else { return false };
    if !usable() {
        return false;
    }
    TITLE.store(base, Relaxed);
    let mut lines = false;
    for group in GROUPS.iter().filter(|g| super::hot_functions::asked(Some(&said), g.name)) {
        // (Of people in reflections, a few bytes inside the function change what it does.)
        if group.name == "lines" && super::reflected::people() {
            tracing::info!("the engine: `lines` stays the game's: people in reflections are kept up to date in there");
            continue;
        }
        // SAFETY: by contract; the processor was asked.
        match unsafe { place(base, group) } {
            Ok(()) => {
                lines |= group.name == "lines";
                tracing::info!("the engine: `{}` is ours (engine_functions)", group.name);
            }
            Err(why) => tracing::warn!("the engine: `{}` stays the game's: {why}", group.name),
        }
    }
    lines
}

/// A line of the list of what is drawn.
#[derive(Clone, Copy)]
#[repr(C)]
struct Line {
    object: usize,
    distance: f32,
    flags: u32,
    views: u64,
    kind: u64,
}

const _: () = assert!(size_of::<Line>() == 0x20);

/// # Safety
/// A `T` can be read there.
#[inline(always)]
unsafe fn read<T: Copy>(at: usize) -> T {
    // SAFETY: by contract.
    unsafe { (at as *const T).read_unaligned() }
}

/// # Safety
/// A `T` can be written there.
#[inline(always)]
unsafe fn write<T>(at: usize, value: T) {
    // SAFETY: by contract.
    unsafe { (at as *mut T).write_unaligned(value) }
}

#[inline(always)]
fn fetch(at: usize) {
    // SAFETY: any address may be asked for.
    unsafe { _mm_prefetch::<_MM_HINT_T0>(at as *const i8) };
}

/// One of the engine's functions.
///
/// # Safety
/// `F` is what the function at `rva` is.
#[inline(always)]
unsafe fn title_fn<F: Copy>(rva: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<usize>()) };
    let at = title() + rva;
    // SAFETY: by contract.
    unsafe { std::mem::transmute_copy(&at) }
}

/// Goes over the lines of a block once they are all there (`+0x4f2ab60`).
///
/// # Safety
/// As the engine calls its own.
#[target_feature(enable = "avx2,fma,popcnt,bmi1,bmi2")]
unsafe extern "win64" fn emitted(lines: *mut Line, count: u32) {
    // SAFETY: by contract.
    unsafe {
        if count != 0 {
            lines::emit(std::slice::from_raw_parts_mut(lines, count as usize));
        }
    }
}

/// From where to where what a grid has inside `shape` goes (`+0x4efde00`).
///
/// # Safety
/// As the engine calls its own.
#[target_feature(enable = "avx2,fma,popcnt,bmi1,bmi2")]
unsafe extern "win64" fn grid_bounds(grid: usize, out: *mut [__m128; 2], shape: usize) {
    // SAFETY: by contract.
    unsafe { out.write(grids::within(grid, shape)) };
}

/// Whether anything a grid has is in the ball `around` (`+0x4e9a620`).
///
/// # Safety
/// As the engine calls its own.
#[target_feature(enable = "avx2,fma,popcnt,bmi1,bmi2")]
unsafe extern "win64" fn grid_touched(grid: usize, around: *const __m128) -> bool {
    // SAFETY: by contract.
    unsafe { grids::touches(grid, &*around) }
}

#[cfg(test)]
mod tests;
