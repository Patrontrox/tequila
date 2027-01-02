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
//! **What the table's size also decides:** before the engine loads a piece of its map it asks how many places that table has, and loads only what fits. With
//! a larger one it loaded half as many models again (Mandy saw 76,291 at the most in place of some 51,000), more work in every frame, and a pool of what some
//! models have beside them ran empty after five minutes. So that one question ([`LOADS`]) gets the engine's own number, and the pool ([`BESIDE`]) has room for
//! as many as a crowd brings. Where the question is not found just once, nothing here is changed.
//!
//! A place has 22 bits in a model's handle, and the lists beside the table ask for its size when they are made. From Mandy's `crowd_room.rs` (`aa9f1607b`,
//! `6bd6e789a` and `4c302a66c`, by OreoFR, GPL-3.0-or-later), written anew for this one table. Not seen in the game.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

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
/// What some of the largest pool's models have beside them, 64 bytes each: its number, and how many more. The engine has 24,000 and stops where it is empty
/// (+0x524a749, +0x1774c41); some 17,000 are taken with 51,000 models.
const BESIDE: (u32, u32) = (0x19B7_5682, 16_000);
/// The function that decides whether a piece of the map is loaded, and its length; and the one it asks for the table's size.
const LOADS: (usize, usize) = (0x0096_2D70, 117);
const ASKS: usize = 0x0096_2DF0;
/// Where the engine has the address of its list of sizes, and how far in the table and the number of its buckets are.
const SIZES: (usize, usize, usize) = (0x0ABB_EEF0, 8, 0x10);
static BASE: AtomicUsize = AtomicUsize::new(0);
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
        Some(many) if which == BESIDE.0 => many.saturating_add(BESIDE.1),
        Some(many) => many,
        None => otherwise,
    }
}

/// How many places the table has, for whoever asks whether more may be loaded: as many as the engine gave it.
extern "system" fn may_load() -> u32 {
    let (sizes, table, buckets) = SIZES;
    // SAFETY: the engine has asked for the size of that very table through this address before it loads anything.
    unsafe {
        let of = ((BASE.load(Relaxed).wrapping_add(sizes)) as *const usize).read();
        // (1 is what the engine says where nobody gave it a number.)
        said(((of + table) as *const *const *const Entry).read(), ((of + buckets) as *const u32).read(), MODELS).unwrap_or(1)
    }
}

/// Where in `code`, the function that begins at `at`, the one direct call of `target` is. Nothing as well where there are two.
fn the_call(code: &[u8], at: usize, target: usize) -> Option<usize> {
    let goes = |n: &usize| code[*n] == 0xE8 && (at + n + 5).wrapping_add_signed(i32::from_le_bytes([code[n + 1], code[n + 2], code[n + 3], code[n + 4]]) as isize) == target;
    let mut calls = (0..code.len().saturating_sub(4)).filter(goes);
    calls.next().filter(|_| calls.next().is_none())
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
        // First the question whether more may be loaded: without that the table must not grow.
        let asks = base + LOADS.0;
        let code = std::slice::from_raw_parts(asks as *const u8, LOADS.1);
        let n = the_call(code, asks, base + ASKS).ok_or_else(|| format!("+{:#x} does not ask for it once", LOADS.0))?;
        let old = <[u8; 5]>::try_from(&code[n..n + 5]).map_err(|e| e.to_string())?;
        BASE.store(base, Relaxed);
        larp_loader::call_site(asks + n, &old, may_load as *const () as usize).map_err(|e| e.to_string())?;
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
        // (And 64 bytes and four of each of what some have beside them.)
        // Of a model in the pool: its entry and four bytes beside it. Of one in the table: eight bytes, two in a list and a bit in each of six more.
        assert!(MORE as usize * (192 + 4 + 11) + BESIDE.1 as usize * (64 + 4) <= MORE_FOR_MODELS);
        // All six pools together, and 22 bits for a place.
        const { assert!(60_000 + MORE > 59_865 + MORE && 60_000 + MORE < 1 << 22) };
        assert_eq!(fnv1a(b"a"), 0xAF63_DC4C_8601_EC8C);
    }

    /// The engine may load as much as before, whatever the table has, and what goes with the models grows with them.
    #[test]
    fn no_more_is_loaded_than_before() {
        let beside = Entry { which: BESIDE.0, many: 24_000, next: std::ptr::null() };
        let models = Entry { which: MODELS, many: 60_000, next: &beside };
        let one = [&models as *const Entry];
        assert_eq!([asked(one.as_ptr(), 1, MODELS, 1), asked(one.as_ptr(), 1, BESIDE.0, 1)], [105_000, 40_000]);
        // The list of sizes as the engine has it: at 8 the table, at 16 how many buckets.
        let list = [0usize, one.as_ptr() as usize, 1];
        let at = list.as_ptr() as usize;
        BASE.store((&raw const at as usize).wrapping_sub(SIZES.0), Relaxed);
        assert_eq!(may_load(), 60_000);
        let none = [0usize, 0, 0];
        let at = none.as_ptr() as usize;
        BASE.store((&raw const at as usize).wrapping_sub(SIZES.0), Relaxed);
        assert_eq!(may_load(), 1);
        BASE.store(0, Relaxed);

        let call = |at: usize, to: usize| [&[0xE8][..], &(to as i32 - at as i32 - 5).to_le_bytes()].concat();
        let code = [&[0x90; 3][..], &call(0x1003, 0x5000), &[0x90, 0xE8], &call(0x100A, 0x4000), &[0xC3]].concat();
        assert_eq!([0x5000, 0x4000, 0x3000].map(|to| the_call(&code, 0x1000, to)), [Some(3), Some(10), None]);
        let twice = [call(0x1000, 0x5000), call(0x1005, 0x5000)].concat();
        assert_eq!((the_call(&twice, 0x1000, 0x5000), the_call(&twice[..4], 0x1000, 0x5000), the_call(&[], 0x1000, 0x5000)), (None, None, None));
    }

    #[test]
    fn other_code_is_left_alone() {
        let image = vec![0u8; ASKED + LENGTH];
        // SAFETY: bytes of this test's, which are compared and not written.
        assert!(unsafe { place(image.as_ptr() as usize) }.unwrap_err().contains("other code"));
    }
}
