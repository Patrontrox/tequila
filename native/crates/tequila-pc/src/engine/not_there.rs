//! Two places where the title does not look whether something is there.
//!
//! 1. **A car's kit of parts.** A saved car names its kit, and the search of the title's list (`+0x32e84f4`) has no end: with a kit that a mod brought and that is no
//!    longer there, the game stands still until its own watch ends it after 30 seconds. Here the list is looked through first, and a car whose kit is not in it goes on
//!    without parts, as the title does when it has no room for them.
//! 2. **The loading screen's first picture.** The thread that draws it can be faster than the one that makes the pools a draw takes its records from (`+0xcc1385`). The
//!    title says when they are made (a byte set at `+0xcc138c`); until then the draw is left out.
//!
//! The first from **PengVIn** (`8c886d3b`, `pengvin-game/src/vehicle_guards.rs`, found by a reader of players' crash files), the second from **strata**
//! (`strata-engine/src/guards/loading_draw.rs`), both GPL-3.0-or-later. Read in the code; not met here. [`GUARDS`]`=0` leaves both out.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use super::title_code::{GUARDS, Site, compare, guard, to_say};

/// The loading of a car's parts: four pushes, `sub rsp, 0x28`, and a read beside the code, of which only its head is compared.
const KIT: Site = Site { at: 0x32e_8450, bytes: &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28, 0x44, 0x8b, 0x15] };
const KIT_ENTRY: usize = 8;
/// `mov rcx, [rip+KITS]`, in its search.
const KIT_READS: Site = Site { at: 0x32e_84f4, bytes: &[0x48, 0x8b, 0x0d, 0x25, 0xaa, 0x63, 0x07] };
/// The pointer to the list: its number at `+0x14`, at `+0x18` its entries, which are offsets from [`KIT_BASE`]; a kit has its name at `+0x20`.
const KITS: usize = 0xa92_2f20;
const KIT_BASE: usize = 0xab8_3ec0;

/// `mov byte [rip+MADE], 1`, once the pools are made.
const MADE_SET: Site = Site { at: 0xcc_138c, bytes: &[0xc6, 0x05, 0xe9, 0xed, 0x2f, 0x08, 0x01] };
const MADE: usize = 0x8fc_017c;
/// The loading thread's call of its draw.
const DRAW_CALL: Site = Site { at: 0x4fd_1c39, bytes: &[0xe8, 0x52, 0x05, 0x15, 0xfb] };
const DRAW: usize = 0x12_2190;

type LoadKit = unsafe extern "system" fn(*mut u32, u32, usize, u32) -> usize;

static IMAGE: AtomicUsize = AtomicUsize::new(0);
static LOAD_KIT: AtomicUsize = AtomicUsize::new(0);
static WITHOUT: AtomicU64 = AtomicU64::new(0);

/// # Safety
/// `list` is null or the title's list, with its entries as offsets from `base`.
unsafe fn has_kit(list: usize, base: usize, name: u32) -> bool {
    if list == 0 {
        return false;
    }
    // SAFETY: by contract.
    unsafe {
        let count = *((list + 0x14) as *const u32) as usize;
        let entries = *((list + 0x18) as *const *const u32);
        !entries.is_null() && (0..count).any(|i| matches!(*entries.add(i), at if at != 0 && *((base + at as usize + 0x20) as *const u32) == name))
    }
}

unsafe extern "system" fn load_kit(handle: *mut u32, name: u32, parts: usize, more: u32) -> usize {
    let image = IMAGE.load(Ordering::Acquire);
    // SAFETY: the title's own call and its own list; `handle` is where it wants the answer, nought for none.
    unsafe {
        if !has_kit(*((image + KITS) as *const usize), *((image + KIT_BASE) as *const usize), name) {
            let n = WITHOUT.fetch_add(1, Ordering::Relaxed) + 1;
            if to_say(n) {
                tracing::warn!("the engine: a car names a kit of parts that is not there ({name:#x}) and goes without ({n} so far)");
            }
            *handle = 0;
            return 0;
        }
        let original: LoadKit = std::mem::transmute(LOAD_KIT.load(Ordering::Acquire));
        original(handle, name, parts, more)
    }
}

/// In place of the call: on to `draw` once the byte at `made` is 1, else back. `rax` is nobody's at a call.
fn when_made(made: usize, draw: usize) -> Vec<u8> {
    let mut code = vec![0x48, 0xb8]; // mov rax, made
    code.extend((made as u64).to_le_bytes());
    code.extend([0x80, 0x38, 0x01, 0x74, 0x01, 0xc3]); // cmp byte [rax], 1; je +1; ret
    code.extend([0x48, 0xb8]); // mov rax, draw
    code.extend((draw as u64).to_le_bytes());
    code.extend([0xff, 0xe0]); // jmp rax
    code
}

/// # Safety
/// The program of this build is mapped at `base` and nothing of it runs yet.
pub(super) unsafe fn install(base: usize) {
    guard(GUARDS, "a car whose kit of parts is not there", "the game can stand still over one", || {
        IMAGE.store(base, Ordering::Release);
        // SAFETY: by contract; both places are compared before anything is written, and the displaced instructions are whole and have no address in them.
        unsafe {
            compare(base, &[&KIT, &KIT_READS])?;
            larp_loader::detour(base + KIT.at, &KIT.bytes[..KIT_ENTRY], &[], load_kit as *const () as usize, &LOAD_KIT).map_err(|e| e.to_string())
        }
    });
    guard(GUARDS, "the loading screen before there is anything to draw with", "the game can end as it starts", || {
        // SAFETY: as above; the stub stands for one whole call and comes back behind it.
        unsafe {
            compare(base, &[&MADE_SET, &DRAW_CALL])?;
            larp_loader::call_stub(base + DRAW_CALL.at, DRAW_CALL.bytes, &when_made(base + MADE, base + DRAW)).map_err(|e| e.to_string())
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where code with a 32-bit displacement at `at..at + 4` and its end at `end` points.
    fn points(site: &Site, at: usize, end: usize) -> usize {
        (site.at + end).wrapping_add_signed(i32::from_le_bytes(site.bytes[at..at + 4].try_into().unwrap()) as isize)
    }

    #[test]
    fn the_codes_own_addresses_are_the_ones_named() {
        assert_eq!(points(&KIT_READS, 3, 7), KITS);
        assert_eq!(points(&MADE_SET, 2, 7), MADE);
        assert_eq!(points(&DRAW_CALL, 1, 5), DRAW);
    }

    #[test]
    fn a_kit_is_looked_for_to_the_end_of_the_list_and_no_further() {
        let mut kits = [0u32; 64];
        for (i, name) in [0x10, 0x20, 0x30].into_iter().enumerate() {
            kits[16 * (i + 1) + 8] = name;
        }
        // (An empty place, then three kits.)
        let entries = [0u32, 0x40, 0x80, 0xc0];
        let list = [0u64, 0, 4 << 32, entries.as_ptr() as u64];
        let (list, base) = (list.as_ptr() as usize, kits.as_ptr() as usize);
        // SAFETY: laid out above as the title has them.
        unsafe {
            assert!([0x10, 0x20, 0x30].into_iter().all(|name| has_kit(list, base, name)));
            assert!([0, 0x25, 0xc2d3_0274].into_iter().all(|name| !has_kit(list, base, name)));
            assert!(!has_kit(0, base, 0x10));
        }
    }

    #[test]
    fn the_loading_screen_waits_for_what_it_draws_with() {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};
        static DRAWN: AtomicU64 = AtomicU64::new(0);
        unsafe extern "system" fn draw(what: u64) {
            DRAWN.fetch_add(what, Ordering::Relaxed);
        }
        let made = std::sync::atomic::AtomicU8::new(0);
        let code = when_made(made.as_ptr() as usize, draw as *const () as usize);
        // SAFETY: memory of this test alone, given back at its end; the code is the one above.
        unsafe {
            let at = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
            assert!(!at.is_null());
            std::ptr::copy_nonoverlapping(code.as_ptr(), at.cast(), code.len());
            let run: unsafe extern "system" fn(u64) = std::mem::transmute(at);
            run(3);
            assert_eq!(DRAWN.load(Ordering::Relaxed), 0);
            made.store(1, Ordering::Release);
            run(3);
            assert_eq!(DRAWN.load(Ordering::Relaxed), 3);
            VirtualFree(at, 0, MEM_RELEASE);
        }
    }
}
