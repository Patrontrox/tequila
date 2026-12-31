//! Two ends of a run by something that is just going (retail build `1.0.2.1`).
//!
//! **A listener that leaves a list that is going** (`+0x507_F850`, `+0x540_25C0`). A listener reads which list it is in, takes that list's lock and goes
//! through its two tables. A list that goes takes every listener out under the same lock, says so in each, and then gives its tables back. A listener
//! that read the list before that, and had the lock after it, went through tables that were gone. With the lock taken, one that is no longer in the list
//! now goes to the function's end, where it is cleared and the lock given back.
//!
//! **A deadly hit on something that is being taken away** (`+0x2B8_31E0`, and the work that deals one later, `+0x3BB_31A0`). Both need the part of the
//! object that remembers who hit it last, ask for it where it is missing, and used the second answer without a look. For an object on its way out the part
//! is not made. With none the function now ends there: such an object takes no hit.
//!
//! From vilocity (`db951db7`, `engine/apps/vilocity-engine/src/gamefixes.rs`, GPL-3.0-or-later): the finding, the places and the code put there. That
//! commit's third fix, the search of the draw data that goes round for ever, is here already ([`super::super::view_guard`]).
use super::{Edit, Fix};

/// `mov r8d, [rcx+count]; test r8d, r8d`, with the lock of the list (rcx) taken; rdx is the listener, which names its list at +8.
pub(super) const FIRST_LIST: (usize, [u8; 7]) = (0x507_F889, [0x44, 0x8B, 0x41, 0x24, 0x45, 0x85, 0xC0]);
pub(super) const SECOND_LIST: (usize, [u8; 7]) = (0x540_25F9, [0x44, 0x8B, 0x41, 0x54, 0x45, 0x85, 0xC0]);
/// Where those functions clear the listener and give the lock back, behind the place the call returns to.
pub(super) const ENDS: [u8; 2] = [0x71, 0x75];

/// `cmp [rdx+8], rcx; jne gone; <the engine's own two>; ret; gone: add qword [rsp], end; ret`. The `je` behind it reads the flags of the `test`.
fn leaves(own: &[u8; 7], end: u8) -> Vec<u8> {
    let mut code = vec![0x48, 0x39, 0x4A, 0x08, 0x75, 0x08];
    code.extend(own);
    code.extend([0xC3, 0x48, 0x83, 0x04, 0x24, end, 0xC3]);
    code
}

/// `LARP_LISTENER_LIST_FIX=0`: a listener goes through the tables of a list that is gone, which may end the game.
pub(super) fn listeners(_base: usize) -> Fix {
    let edits = vec![
        Edit::call(FIRST_LIST.0, &FIRST_LIST.1, leaves(&FIRST_LIST.1, ENDS[0])),
        Edit::call(SECOND_LIST.0, &SECOND_LIST.1, leaves(&SECOND_LIST.1, ENDS[1])),
    ];
    Fix { name: "a listener whose list is going", switch: "LARP_LISTENER_LIST_FIX", anchors: Vec::new(), edits }
}

/// `mov rbx, rax; jmp <the rest>`: the part, looked up again.
pub(super) const HIT_AT: usize = 0x2B8_368D;
const HIT: [u8; 8] = [0x48, 0x89, 0xC3, 0xE9, 0x7F, 0xFB, 0xFF, 0xFF];
/// `jmp <the rest>`: the same in the work that deals the hit later.
pub(super) const LATER_AT: usize = 0x3BB_3568;
const LATER: [u8; 5] = [0xE9, 0x6E, 0xFC, 0xFF, 0xFF];

/// `LARP_DEADLY_HIT_FIX=0`: a deadly hit on something that is being taken away is worked out all the same, which may end the game.
pub(super) fn deadly_hit(_base: usize) -> Fix {
    // mov rbx, rax; test rax, rax; jz +9; sub qword [rsp], 0x47E (the rest); ret; sub qword [rsp], 0x5D (the way out, before anything of the hit is made); ret
    let hit = vec![
        0x48, 0x89, 0xC3, 0x48, 0x85, 0xC0, 0x74, 0x09, 0x48, 0x81, 0x2C, 0x24, 0x7E, 0x04, 0, 0, 0xC3, 0x48, 0x83, 0x2C, 0x24, 0x5D, 0xC3,
    ];
    // test rax, rax; jz +9; sub qword [rsp], 0x392 (the rest); ret; sub qword [rsp], 0x69 (the way out); ret
    let later = vec![0x48, 0x85, 0xC0, 0x74, 0x09, 0x48, 0x81, 0x2C, 0x24, 0x92, 0x03, 0, 0, 0xC3, 0x48, 0x83, 0x2C, 0x24, 0x69, 0xC3];
    let edits = vec![Edit::call(HIT_AT, &HIT, hit), Edit::call(LATER_AT, &LATER, later)];
    Fix { name: "a deadly hit on something that is going", switch: "LARP_DEADLY_HIT_FIX", anchors: Vec::new(), edits }
}
