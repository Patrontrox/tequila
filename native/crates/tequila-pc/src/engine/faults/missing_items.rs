//! A vehicle without the part that has its items.
//!
//! **What goes wrong.** As a vehicle's dirt is made and put on, the engine asks for the part with its items and reads it without a look whether there is
//! one. The lookup gives a place in its pool, or 0x10 where there is none, and the read then goes to 0x2c or 0x20: a crash, met in a shoot-out with
//! explosions. A caller of it does look, for a use of its own, and goes on to here without one.
//!
//! **What this does.** Nothing before the fault itself. The exception handler finds one of three instructions, with 0x10 in its register and that very
//! address, and has it read zeros. With 0 the chance the dirt lies by begins at 1, which is what the engine makes of a 0 there, and for the other two it
//! takes its own way for a vehicle that gets no dirt. The register is not used again on any way from there. Anything else stays a crash.
//!
//! From Mandy (`8aa5ec8e3` by underlight3d, GPL-3.0-or-later): the finding, the places, the lengths and hashes of the code around them and what a zero
//! means at each. Their tests ran the title's own functions; ours have none of its code and try the handler alone.
use super::super::image;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_sys::Win32::Foundation::EXCEPTION_ACCESS_VIOLATION;
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, EXCEPTION_RECORD,
};

/// `LARP_MISSING_ITEMS_GUARD=0`: a vehicle that has not the part with its items ends the game as its dirt is made, as before.
pub(super) const SWITCH: &str = "LARP_MISSING_ITEMS_GUARD";
/// What the lookup gives where there is nothing.
const NOTHING: u64 = 0x10;

struct Place {
    /// The instruction, and how far behind the register it reads.
    at: usize,
    field: u64,
    /// The code around it: where, how long, and its FNV-1a.
    code: (usize, usize, u64),
}

const PLACES: [Place; 3] = [
    Place { at: 0x96_79b9, field: 0x1c, code: (0x96_79b4, 21, 0x09d5_af8a_5123_2581) },
    Place { at: 0x96_7af3, field: 0x10, code: (0x96_7aee, 12, 0xc4ae_8afa_a933_2d19) },
    Place { at: 0x96_7c4e, field: 0x10, code: (0x96_7c49, 12, 0x42f9_3310_7095_5756) },
];

#[repr(C, align(64))]
struct Zeros([u64; 8]);
static ZEROS: Zeros = Zeros([0; 8]);

/// Those that are guarded: the address, and how far it reads.
static GUARDED: OnceLock<Vec<(usize, u64)>> = OnceLock::new();
static TIMES: AtomicU32 = AtomicU32::new(0);

pub(super) fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &b| (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Whether the read goes on, of zeros. If not, nothing was changed.
fn answer(guarded: &[(usize, u64)], fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    let at = fault.ExceptionAddress as usize;
    let Some(&(_, field)) = guarded.iter().find(|g| g.0 == at) else { return false };
    let read = fault.ExceptionCode == EXCEPTION_ACCESS_VIOLATION && fault.ExceptionFlags == 0 && fault.NumberParameters == 2 && fault.ExceptionInformation[0] == 0;
    if !read || ctx.Rip != at as u64 || ctx.Rax != NOTHING || fault.ExceptionInformation[1] as u64 != NOTHING + field {
        return false;
    }
    ctx.Rax = ZEROS.0.as_ptr() as u64;
    true
}

unsafe extern "system" fn handler(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched and its context.
    let (fault, ctx) = unsafe { (&*(*info).ExceptionRecord, &mut *(*info).ContextRecord) };
    if GUARDED.get().is_some_and(|all| answer(all, fault, ctx)) {
        // (No line from here: whoever faulted may hold the log.)
        TIMES.fetch_add(1, Relaxed);
        return EXCEPTION_CONTINUE_EXECUTION;
    }
    EXCEPTION_CONTINUE_SEARCH
}

fn guard(all: Vec<(usize, u64)>) {
    if GUARDED.set(all).is_ok() {
        // SAFETY: a function that stays, and acts on a fault of these reads alone.
        unsafe { AddVectoredExceptionHandler(1, Some(handler)) };
    }
}

/// Guards those of the three whose code is as it should be: how many.
///
/// # Safety
/// As [`super::install`].
pub(super) unsafe fn install(base: usize) -> usize {
    let same = |p: &&Place| {
        let (at, len, hash) = p.code;
        let mut found = vec![0; len];
        image::read(base + at, &mut found) && fnv1a(&found) == hash
    };
    let all: Vec<_> = PLACES.iter().filter(same).map(|p| (base + p.at, p.field)).collect();
    let n = all.len();
    if n != 0 {
        guard(all);
    }
    n
}

/// For the log, when there were more.
pub(super) fn line() -> Option<String> {
    static SAID: AtomicU32 = AtomicU32::new(0);
    let times = TIMES.load(Relaxed);
    (SAID.swap(times, Relaxed) != times).then(|| format!("a vehicle had not the part with its items, {times} times by now: no dirt on it, where it would have been a crash"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_very_read_through_nothing_goes_on() {
        let guarded = [(0x5000, 0x1c)];
        let asked = |change: fn(&mut EXCEPTION_RECORD, &mut CONTEXT)| {
            // SAFETY: numbers and pointers, for which nought is a value.
            let (mut fault, mut ctx): (EXCEPTION_RECORD, CONTEXT) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
            (fault.ExceptionCode, fault.ExceptionAddress, fault.NumberParameters) = (EXCEPTION_ACCESS_VIOLATION, 0x5000 as *mut _, 2);
            fault.ExceptionInformation[1] = 0x2c;
            (ctx.Rip, ctx.Rax) = (0x5000, NOTHING);
            change(&mut fault, &mut ctx);
            let before = ctx.Rax;
            let goes = answer(&guarded, &fault, &mut ctx);
            assert_eq!(ctx.Rax, if goes { ZEROS.0.as_ptr() as u64 } else { before });
            goes
        };
        assert!(asked(|_, _| {}));
        assert!(!asked(|f, _| f.ExceptionInformation[0] = 1), "a write");
        assert!(!asked(|f, c| (c.Rax, f.ExceptionInformation[1]) = (0, 0x1c)), "nought itself is another fault");
        assert!(!asked(|f, _| f.ExceptionInformation[1] = 0x20), "another address");
        assert!(!asked(|f, c| (f.ExceptionAddress, c.Rip) = (0x5001 as *mut _, 0x5001)), "another place");
        assert!(PLACES.iter().all(|p| p.field as usize + 8 <= size_of::<Zeros>()));
        assert!(PLACES.iter().all(|p| (p.code.0..p.code.0 + p.code.1).contains(&p.at)));
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c, "the hash is the usual one");
    }

    /// A real read through 0x10 gives nought, and the run goes on. (The only test that sets the handler: it stays.)
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn a_real_read_goes_on_through_the_handler() {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
        // mov eax, 0x10; mov eax, [rax+0x1c]; add eax, 5; ret
        const CODE: [u8; 12] = [0xb8, 0x10, 0, 0, 0, 0x8b, 0x40, 0x1c, 0x83, 0xc0, 0x05, 0xc3];
        // SAFETY: a page of our own with a whole function in it.
        let got = unsafe {
            let page = VirtualAlloc(std::ptr::null(), 0x1000, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE).cast::<u8>();
            assert!(!page.is_null());
            page.copy_from_nonoverlapping(CODE.as_ptr(), CODE.len());
            guard(vec![(page as usize + 5, 0x1c)]);
            std::mem::transmute::<*mut u8, extern "system" fn() -> u32>(page)()
        };
        assert_eq!(got, 5);
        assert!(line().is_some_and(|l| l.contains("1 times")) && line().is_none());
    }
}
