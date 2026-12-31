//! The engine clears a command context's binding tables with stores that stay in the processor's cache.
//!
//! Every job that records commands clears 29 KB of its context when it begins and when it ends (+0x4E8AA10), in five loops of `clzero`. On the console
//! that is quick. On a PC's Ryzen the instruction puts the lines out of the cache, and the recording reads them back from memory right after; a processor
//! without it raises an exception for each loop, which `larp_loader` answers. One loop of 32-byte stores over the same bytes takes the place of the five and
//! goes on at the function's own end, which sets what registers it uses. The range checks before the loops fail for a context at the very end of
//! the address space alone.
//!
//! From Beer, by way of qfv (`title_hooks/ctx_clear.rs`, commit fc0aa2df, GPL-3.0-or-later). They measured a clear and a read of what was cleared on a Zen
//! processor: 4.8 to 5.3 µs before, 1.3 to 2.0 after. Not measured here. `LARP_CONTEXT_CLEAR=0`: as the engine has it.
use super::title_code::{self, Site};

/// The first three range checks. `rcx` is the context, `rax` the first byte to clear.
const AT: usize = 0x4E8_AA30;
const HAS: [u8; 38] = [
    0x48, 0x3D, 0x7F, 0xC6, 0xFF, 0xFF, // cmp rax, ..
    0x0F, 0x87, 0xE9, 0x00, 0x00, 0x00, // ja
    0x49, 0x81, 0xFA, 0x7F, 0xE4, 0xFF, 0xFF, // cmp r10, ..
    0x0F, 0x87, 0xDC, 0x00, 0x00, 0x00, // ja
    0x49, 0x81, 0xF9, 0x3F, 0xF3, 0xFF, 0xFF, // cmp r9, ..
    0x0F, 0x87, 0xCF, 0x00, 0x00, 0x00, // ja
];
/// The function's own end: `vxorps xmm0, xmm0, xmm0`, `mov rax, ..`. Its aligned stores show that the context is aligned.
const END: Site = Site { at: 0x4E8_AAFC, bytes: &[0xC5, 0xF8, 0x57, 0xC0, 0x48, 0xB8] };
/// What the loops clear, from the context on.
const CLEARED: std::ops::Range<usize> = 0x40..0x7440;

const GETS: [u8; 38] = {
    let to = (END.at - (AT + 34)) as u32;
    let (end, to) = ((CLEARED.end as u32).to_le_bytes(), to.to_le_bytes());
    [
        0xC5, 0xF8, 0x57, 0xC0, // vxorps xmm0, xmm0, xmm0
        0x48, 0x8D, 0x91, end[0], end[1], end[2], end[3], // lea rdx, [rcx+end]
        0xC5, 0xFC, 0x29, 0x00, // again: vmovaps [rax], ymm0
        0xC5, 0xFC, 0x29, 0x40, 0x20, // vmovaps [rax+20h], ymm0
        0x48, 0x83, 0xC0, 0x40, // add rax, 40h
        0x48, 0x39, 0xD0, // cmp rax, rdx
        0x72, 0xEE, // jb again
        0xE9, to[0], to[1], to[2], to[3], // jmp END
        0xCC, 0xCC, 0xCC, 0xCC,
    ]
};

/// # Safety
/// The program of this build is mapped at `base` and nothing of it runs yet.
pub(super) unsafe fn install(base: usize) {
    // SAFETY: by contract.
    if let Err(why) = unsafe { title_code::compare(base, &[&END]) } {
        tracing::warn!("the engine: a context's clear: {why}; it stays as it is");
        return;
    }
    // SAFETY: by contract; the bytes are compared.
    unsafe { super::mend(base, "LARP_CONTEXT_CLEAR", AT, &HAS, &GETS, "a command context is cleared in the cache") };
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};

    #[repr(align(64))]
    struct Context([u8; 0x8000]);

    #[test]
    fn it_clears_what_the_five_loops_cleared_and_nothing_else() {
        assert_eq!(CLEARED.len() % 0x40, 0);
        // `lea rax, [rcx+40h]` first, as the function has it; at its end `vzeroupper`, `ret`.
        let mut code = vec![0xCC; END.at - AT + 16];
        code[..4].copy_from_slice(&[0x48, 0x8D, 0x41, 0x40]);
        code[4..][..GETS.len()].copy_from_slice(&GETS);
        code[4 + END.at - AT..][..4].copy_from_slice(&[0xC5, 0xF8, 0x77, 0xC3]);
        let mut context = Box::new(Context([0xA5; 0x8000]));
        // SAFETY: a page of our own with the code above, which writes to the context it is given.
        unsafe {
            let page = VirtualAlloc(std::ptr::null(), code.len(), MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
            assert!(!page.is_null());
            page.cast::<u8>().copy_from_nonoverlapping(code.as_ptr(), code.len());
            let clear: extern "system" fn(*mut u8) = std::mem::transmute(page);
            clear(context.0.as_mut_ptr());
            VirtualFree(page, 0, MEM_RELEASE);
        }
        for (at, &byte) in context.0.iter().enumerate() {
            assert_eq!(byte, if CLEARED.contains(&at) { 0 } else { 0xA5 }, "{at:#x}");
        }
    }
}
