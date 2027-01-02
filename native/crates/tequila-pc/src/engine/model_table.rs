//! Places in the engine's table of all its models, as many more as their pool got (`LARP_PC_MODEL_TABLE`; `0`: as the engine has it).
//!
//! Each of the engine's models has a place in one of six pools, by its kind, and one in a table of them all. The pools have 59,865 places together and the
//! table has 60,000; the engine stops itself where either is full, at +0x5248f91 and at +0x2677612. [`super::object_room`] gives the largest pool
//! 100,000 places in place of 55,000, so that a crowded scene does not end the game. With the table as it was the game would only end 5,000 models later.
//!
//! The engine asks one small function how many places a table has, by a number for each, and asks for this one again each time it looks for a free place. So
//! that function is ours here, with the same answers but for that one number. Both the pool and the table come out of one heap of the engine's, which its
//! start leaves nearly full: it gets what they take more, and where it cannot be made larger the table stays as it was.
//!
//! A place has 22 bits in a model's handle, and the lists beside the table ask for its size when they are made. From Mandy's `crowd_room.rs` (`aa9f1607b`
//! and before, by OreoFR, GPL-3.0-or-later), written anew for this one table. Not seen in the game.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use crate::system::memory::{MORE_FOR_MODELS, PROCESSORS};

/// `(table, buckets, which, otherwise) -> how many`: its length, the FNV-1a (64-bit) of its code, and its first instructions.
const ASKED: usize = 0x050C_EF40;
const LENGTH: usize = 50;
const CODE: u64 = 0x5ED7_7D0D_35E2_EA5F;
const BEGINS: [u8; 7] = [0x85, 0xD2, 0x74, 0x2A, 0x41, 0x89, 0xD2];

/// The table's number.
const MODELS: u32 = 0x76BC_4F20;
/// As many more as the pool got.
const MORE: u32 = super::object_room::TASKS_PLACES - 55_000;
/// The size of the heap for either console, and what the engine has there. The first is `system::memory`'s to change, which comes later and asks [`room`].
const HEAP: [(usize, u64); 2] = [(0x0618_6280, 0x1020_0000), (0x0618_62D0, PROCESSORS[1] as u64)];

/// Whether the table is larger, and its heap has to be.
static LARGER: AtomicBool = AtomicBool::new(false);

/// How many bytes more the heap is to have.
pub(crate) fn room() -> u64 {
    if LARGER.load(Relaxed) { MORE_FOR_MODELS as u64 } else { 0 }
}

/// An entry of the engine's list of sizes: which, how many (-1: nobody says), and the next of its bucket.
#[repr(C)]
struct Entry {
    which: u32,
    many: u32,
    next: *const Entry,
}

/// What the engine's function answers; nothing where it gives back what it was asked with.
///
/// # Safety
/// `table` is the engine's table of `buckets` lists, as it gives them.
unsafe fn said(table: *const *const Entry, buckets: u32, which: u32) -> Option<u32> {
    if buckets == 0 {
        return None;
    }
    // SAFETY: by contract; each entry leads to the next or to nothing.
    unsafe {
        let mut at = *table.add((which % buckets) as usize);
        while let Some(entry) = at.as_ref() {
            if entry.which == which {
                return (entry.many != u32::MAX).then_some(entry.many);
            }
            at = entry.next;
        }
    }
    None
}

/// In place of the engine's function.
extern "system" fn asked(table: *const *const Entry, buckets: u32, which: u32, otherwise: u32) -> u32 {
    // SAFETY: the engine's own arguments.
    match unsafe { said(table, buckets, which) } {
        Some(many) if which == MODELS => many.saturating_add(MORE),
        Some(many) => many,
        None => otherwise,
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |hash, &b| (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3))
}

/// # Safety
/// The program of this build is mapped at `base`, and nothing of it runs yet, and `system::memory` has not changed its heaps.
pub(super) unsafe fn install(base: usize) {
    if !super::enabled("LARP_PC_MODEL_TABLE") {
        tracing::info!("the engine: its table of models as it was (LARP_PC_MODEL_TABLE)");
        return;
    }
    // SAFETY: by contract; all is compared before it is written.
    match unsafe { place(base) } {
        Ok(()) => tracing::info!("the engine: {MORE} places more in its table of models, as in their pool"),
        Err(why) => tracing::warn!("the engine: its table of models stays as it was: {why}"),
    }
}

/// # Safety
/// As [`install`].
unsafe fn place(base: usize) -> Result<(), String> {
    // SAFETY: by contract.
    unsafe {
        if fnv1a(std::slice::from_raw_parts((base + ASKED) as *const u8, LENGTH)) != CODE {
            return Err(format!("+{ASKED:#x} is other code"));
        }
        let (at, was) = (base + HEAP[1].0, HEAP[1].1.to_le_bytes());
        let gets = (PROCESSORS[2] as u64).to_le_bytes();
        const { assert!(PROCESSORS[2] == PROCESSORS[1] + MORE_FOR_MODELS) };
        if let Some((at, _)) = HEAP.into_iter().find(|(at, was)| ((base + at) as *const u64).read_unaligned() != *was) {
            return Err(format!("the heap at +{at:#x} has another size"));
        }
        larp_loader::patch(at, &was, &gets).map_err(|e| format!("the heap's size: {e}"))?;
        // (Where this fails the heap stays larger, which takes nothing from anybody.)
        larp_loader::replace(base + ASKED, &BEGINS, asked as *const () as usize).map_err(|e| e.to_string())?;
        LARGER.store(true, Relaxed);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_of_models_grows_and_nothing_else_does() {
        let third = Entry { which: MODELS, many: 60_000, next: std::ptr::null() };
        let second = Entry { which: 9, many: u32::MAX, next: &third };
        let first = Entry { which: 5, many: 0, next: &second };
        let one = [&first as *const Entry];
        let ask = |which, otherwise| asked(one.as_ptr(), 1, which, otherwise);
        assert_eq!([ask(5, 7), ask(9, 7), ask(6, 7), ask(MODELS, 1)], [0, 7, 7, 105_000]);
        // Of several buckets the one the number falls into.
        let none = std::ptr::null();
        let mut many = [none as *const Entry; 7];
        many[(MODELS % 7) as usize] = &third;
        assert_eq!(asked(many.as_ptr(), 7, MODELS, 1), 105_000);
        assert_eq!(asked(many.as_ptr(), 7, MODELS + 1, 3), 3);
        assert_eq!(asked(std::ptr::null(), 0, MODELS, 1), 1, "no table yet");
    }

    #[test]
    fn there_is_room_for_it() {
        // Of a model in the pool: its entry and four bytes beside it. Of one in the table: eight bytes, two in a list and a bit in each of six more.
        assert!(MORE as usize * (192 + 4 + 11) <= MORE_FOR_MODELS);
        // All six pools together, and 22 bits for a place.
        const { assert!(60_000 + MORE > 59_865 + MORE && 60_000 + MORE < 1 << 22) };
        assert_eq!(fnv1a(b"a"), 0xAF63_DC4C_8601_EC8C);
    }

    #[test]
    fn other_code_is_left_alone() {
        let image = vec![0u8; ASKED + LENGTH];
        // SAFETY: bytes of this test's, which are compared and not written.
        assert!(unsafe { place(image.as_ptr() as usize) }.unwrap_err().contains("other code"));
    }
}
