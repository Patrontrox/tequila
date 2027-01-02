//! A hit for somebody who cannot take it is thrown away, in place of a read through nothing.
//!
//! What hits a person makes a reaction, which goes to the part of the person that takes them. Not everybody has that, and the title read through nothing
//! (+0x871cd2), as when a boat was pushed into people. The title can throw a reaction away, and does so here.
//!
//! `LARP_PC_GAME_GUARDS=0` leaves the title alone. From Darner (`lost_reaction.rs`), by way of Shiraz (`nobody_there.rs`, `21c180e3`), GPL-3.0-or-later.
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

use super::title_code::{self, Site};

/// Hands a reaction (`held` holds it) to who is to have it. Its first instructions: five registers kept, and room on the stack.
const HAND: Site = Site { at: 0x87_1CB0, bytes: &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60] };
type Hand = unsafe extern "system" fn(usize, *mut *mut usize);

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static THROWN: AtomicU64 = AtomicU64::new(0);

/// # Safety
/// Called by the title only, in place of [`HAND`].
unsafe extern "system" fn hand(to: usize, held: *mut *mut usize) {
    // SAFETY: what is handed over is its receiver's alone from here on; with no receiver, nobody's. A reaction begins with its table of functions, whose
    // first takes it down (1: and gives its memory back). The title's function looks at `to` only where the holder has one.
    unsafe {
        if to == 0 && !held.is_null() && !(*held).is_null() {
            let reaction = held.replace(std::ptr::null_mut());
            std::mem::transmute::<usize, unsafe extern "system" fn(*mut usize, u32)>(*(*reaction as *const usize))(reaction, 1);
            let n = THROWN.fetch_add(1, Relaxed) + 1;
            if title_code::to_say(n) {
                tracing::info!("lost reaction: a hit was for somebody who cannot take one, and is thrown away ({n} so far; said at 1, 2, 4, 8, ...)");
            }
        }
        std::mem::transmute::<usize, Hand>(ORIGINAL.load(Relaxed))(to, held);
    }
}

/// # Safety
/// The title is mapped at `base` and none of its code runs yet.
unsafe fn place(base: usize) -> Result<(), String> {
    // SAFETY: by contract.
    unsafe { title_code::compare(base, &[&HAND]) }?;
    // SAFETY: as above; whole instructions that are entered at their first alone and have no address in them.
    unsafe { larp_loader::detour(base + HAND.at, HAND.bytes, &[], hand as *const () as usize, &ORIGINAL) }.map_err(|e| format!("title+{:#x}: {e}", HAND.at))
}

/// Call once, before the title runs.
pub(super) fn install(base: usize) {
    title_code::guard(title_code::GUARDS, "lost reaction", "a hit for somebody who cannot take one can end the game", || {
        // SAFETY: the mapped image of the build, before any title thread runs.
        unsafe { place(base) }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;

    static TAKEN_DOWN: AtomicU32 = AtomicU32::new(0);
    static GIVEN: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

    extern "system" fn take_down(_: *mut usize, and_its_memory: u32) {
        TAKEN_DOWN.fetch_add(and_its_memory, Relaxed);
    }

    unsafe extern "system" fn title_s(to: usize, held: *mut *mut usize) {
        GIVEN[0].store(to, Relaxed);
        // SAFETY: the test's holder, or none.
        GIVEN[1].store(if held.is_null() { 0 } else { unsafe { *held as usize } }, Relaxed);
    }

    /// (The only test that sets `ORIGINAL`.)
    #[test]
    fn a_reaction_for_nobody_is_thrown_away_and_any_other_is_handed_over() {
        ORIGINAL.store(title_s as *const () as usize, Relaxed);
        let table = [take_down as *const () as usize];
        let mut reaction = [table.as_ptr() as usize, 7];
        let reaction = reaction.as_mut_ptr();
        let mut held = reaction;
        let given = || [0, 1].map(|i: usize| GIVEN[i].load(Relaxed));
        // SAFETY: a holder and a reaction laid out as the title's.
        unsafe {
            hand(0x1234, &mut held);
            assert_eq!((TAKEN_DOWN.load(Relaxed), given()), (0, [0x1234, reaction as usize]));
            hand(0, &mut held);
            assert_eq!((TAKEN_DOWN.load(Relaxed), given(), held.is_null()), (1, [0, 0], true));
            hand(0, &mut held);
            hand(0, std::ptr::null_mut());
        }
        assert_eq!(TAKEN_DOWN.load(Relaxed), 1);
    }

    #[test]
    fn other_code_is_left_alone() {
        let image = title_code::image::Image::new(&[&HAND]);
        image.refuses_other_code(&[&HAND], place);
    }
}
