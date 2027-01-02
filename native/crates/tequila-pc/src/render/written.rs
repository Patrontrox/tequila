//! How much of a buffer the engine has written when it unlocks it.
//!
//! The engine has large buffers that it fills from the first byte on in every frame, as far as it has something to put there, and it unlocks them
//! without a word about how far that was. So all of each was read, and compared or copied for the card. The functions here fill theirs in one go, and how
//! many entries it was still stands where they had it from at the unlock. What lies behind is as it was at the unlock before, or as it was when the
//! buffer was made, and that the card has.
//!
//! Most of them are of the scene for the rays. The list of the lights of each cell is another's ([`crate::engine`], `buffer_eh.rs`).
//!
//! `written_parts` in the page Tests, at once, else `LARP_PC_WRITTEN_PARTS`, on unless `0`.
//!
//! From Mandy (`6ef00b432` by Tweek, GPL-3.0-or-later), by way of Shiraz. There it kept 12 of the 24 MiB of a frame's copies away; here much of that
//! was compared and not copied. Not measured here.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use larp_game::settings::Ours;

use crate::title::get;

/// How many entries there are.
enum Many {
    /// In the title's data, 32 bits.
    At(usize),
    /// The lesser of two of 16 bits there.
    LesserAt(usize, usize),
    /// What the caller has in rbx at the unlock.
    InRbx,
}
use Many::{At, InRbx, LesserAt};

/// Behind the call of the unlock; how many entries; bytes of one.
const FILLERS: [(usize, Many, u32); 6] = [
    // Instances for rays, by the function that makes ready what a structure is built from: it leaves out those the rays are not to meet.
    (0x7_58E8, InRbx, 0x40),
    // The pass that collects the instances for rays: three of its buffers.
    (0x16F_0544, LesserAt(0x840_643C, 0x840_6478), 0x44),
    (0x16F_0668, At(0x840_644C), 0x30),
    (0x16F_1E59, At(0x840_C804), 0xB0),
    (0xB5_C87A, At(0x983_C150), 0x40),
    (0x27B_0487, At(0x78A_99B0), 0x200),
];

/// So many unlocks, and the bytes nobody had to look at.
static UNLOCKS: AtomicU64 = AtomicU64::new(0);
static LEFT: AtomicU64 = AtomicU64::new(0);

fn on() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    crate::settings::trials::on(Ours::WrittenParts, || *ASKED.get_or_init(|| super::dlss_inputs::says("LARP_PC_WRITTEN_PARTS")))
}

/// The bytes from the first on that the engine has written, by where it called the unlock from (`back`, an address in the title that begins at `base`)
/// and what it had in rbx there. `None`: not known.
///
/// # Safety
/// The title's program lies at `base`.
pub(super) unsafe fn bytes(base: usize, back: usize, rbx: usize) -> Option<u64> {
    let (_, many, each) = FILLERS.iter().find(|f| f.0 == back.wrapping_sub(base))?;
    if !on() {
        return None;
    }
    // SAFETY: the caller's: data of the title's.
    let many = unsafe {
        match *many {
            At(rva) => get::<u32>(base + rva),
            LesserAt(a, b) => u32::from(get::<u16>(base + a).min(get::<u16>(base + b))),
            InRbx => rbx as u32,
        }
    };
    // (The engine reckons with 32 bits. More than the buffer has is [`part_of`]'s to leave.)
    Some(u64::from(many) * u64::from(*each))
}

/// Of a buffer of `len` bytes, the part worth going the shorter way for. Of one that is half full or more all is compared, as of any other: what
/// did not change is not written then.
pub(super) fn part_of(written: Option<u64>, len: u64) -> Option<u64> {
    let part = written.filter(|&w| w <= len / 2)?;
    UNLOCKS.fetch_add(1, Relaxed);
    LEFT.fetch_add(len - part, Relaxed);
    Some(part)
}

pub(super) fn line() -> String {
    format!("; {} looked at as far as the engine wrote ({} MiB left out)", UNLOCKS.load(Relaxed), LEFT.load(Relaxed) >> 20)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_far_it_is_is_told_by_where_the_unlock_was_called() {
        // (None of these reads the title.)
        let base = 0x10_0000usize;
        for (back, rbx, want) in [(0x7_58E8, 3, Some(0xC0)), (0x7_58E8, 0, Some(0)), (0x7_58E8, 7 << 32 | 2, Some(0x80)), (0x7_58E9, 3, None), (0x4E8_ABE0, 3, None)] {
            // SAFETY: as above.
            assert_eq!(unsafe { bytes(base, base + back, rbx) }, want, "{back:#x}");
        }
        // SAFETY: as above.
        assert_eq!(unsafe { bytes(base, 0x5000, 3) }, None);
    }

    #[test]
    fn only_a_buffer_less_than_half_full_goes_the_shorter_way() {
        assert_eq!([None, Some(0), Some(50), Some(51), Some(100), Some(u64::MAX)].map(|w| part_of(w, 100)), [None, Some(0), Some(50), None, None, None]);
    }
}
