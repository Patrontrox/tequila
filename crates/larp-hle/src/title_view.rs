//! Two faults of the engine's own picture, for the one build known. Both versions take this file: Native by its path.
//! From PengVIn 0.3.3 (`868b0c8`, `crates/pengvin-game/src/cull_area.rs` and `photo_flash.rs`, GPL-3.0-or-later), which found and explained them.
//!
//! **Nearby things that drop out for one frame** (`LARP_STEADY_CORNERS`). Each frame the build of the cull view (`+0xA1C600`) asks a function
//! (`+0x55CA220`) where the four corners of the view lie, near and far, and takes from that which nearby objects are drawn at full detail.
//! The function multiplies and inverts three matrices in f32 with estimates. The far plane is 10,000 units out and the near one at 0.05, so
//! each far corner jumps by some 200 units (up to 850) from frame to frame with the camera still, and flowers beside the player are gone for
//! one of them. The eight calls come here: the title's function runs, and the far point is worked out again from the same matrices in f64.
//!
//! **Photos of the game's phone with a white veil** (`LARP_PHOTO_AFTER_FLASH`). The shutter's flash fades by time, over 200 ms, but the photo is copied
//! some eight frames after the press: at 30 fps the flash is gone then, at 50 and more it is still in the picture. The call of the copy
//! (`+0x17C1B25`) waits until the flash's strength this frame is below 0.004. The photo's state moves on in the copy alone, so the next frame
//! asks again; after 45 frames it runs anyway.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

struct Site {
    at: usize,
    bytes: &'static [u8],
}

/// Unless a switch says no.
fn wanted(switch: &str) -> bool {
    !matches!(std::env::var(switch).ok().as_deref().map(str::trim), Some("0" | "off" | "false" | "no"))
}

/// # Safety
/// `base` is a mapped image that reaches past `site`.
unsafe fn is_there(base: usize, site: &Site) -> bool {
    // SAFETY: by the contract.
    unsafe { std::slice::from_raw_parts((base + site.at) as *const u8, site.bytes.len()) == site.bytes }
}

/// Puts both in. Call before the title runs.
///
/// # Safety
/// `base` is the mapped image of the build these places are of, whole, and none of its code runs yet.
pub unsafe fn install(base: usize) {
    // `LARP_STEADY_CORNERS=0` leaves the corners of the view as the title works them out: nearby plants and objects can drop out for single frames.
    if wanted("LARP_STEADY_CORNERS") {
        // SAFETY: the contract is the caller's.
        said("the corners of the view in double precision", unsafe { place_corners(base) });
    }
    // `LARP_PHOTO_AFTER_FLASH=0` copies the phone's photo some eight frames after the press, as the title does: above 50 fps with a white veil.
    if wanted("LARP_PHOTO_AFTER_FLASH") {
        // SAFETY: as above.
        said("the phone's photo waits for its flash", unsafe { place_photo(base) });
    }
}

fn said(what: &str, placed: Result<(), String>) {
    match placed {
        Ok(()) => tracing::info!("title view: {what}"),
        Err(why) => tracing::warn!("title view: {what}: left out: {why}"),
    }
}

/// The function's beginning, and how it reads the camera and the projection from the view (`rcx`).
const CORNER_FN: Site = Site {
    at: 0x55c_a220,
    bytes: &[
        0x48, 0x81, 0xec, 0x88, 0x00, 0x00, 0x00, 0xc5, 0x78, 0x29, 0x6c, 0x24, 0x70, 0xc5, 0x78, 0x29, 0x64, 0x24,
        0x60, 0xc5, 0x78, 0x29, 0x5c, 0x24, 0x50, 0xc5, 0x78, 0x29, 0x54, 0x24, 0x40, 0xc5, 0x78, 0x29, 0x4c, 0x24,
        0x30, 0xc5, 0x78, 0x29, 0x44, 0x24, 0x20, 0xc5, 0xf8, 0x29, 0x7c, 0x24, 0x10, 0xc5, 0xf8, 0x29, 0x34, 0x24,
        0xc5, 0xf8, 0x28, 0xa9, 0x90, 0x00, 0x00, 0x00, 0xc4, 0xe2, 0x79, 0x18, 0x41, 0x44, 0xc5, 0x78, 0x28, 0x81,
        0xb0, 0x00, 0x00, 0x00, 0xc4, 0x62, 0x79, 0x18, 0x49, 0x4c, 0xc5, 0xf8, 0x28, 0xb1, 0x80, 0x00, 0x00, 0x00,
        0xc4, 0xe2, 0x79, 0x18, 0x59, 0x40, 0xc5, 0xf8, 0x28, 0xb9, 0xa0, 0x00, 0x00, 0x00,
    ],
};

/// The calls of it: four for the area of five points, four for the one of eight.
const CALLS: [(usize, [u8; 5]); 8] = [
    (0xa1_c6c9, [0xe8, 0x52, 0xdb, 0xba, 0x04]),
    (0xa1_c6e6, [0xe8, 0x35, 0xdb, 0xba, 0x04]),
    (0xa1_c703, [0xe8, 0x18, 0xdb, 0xba, 0x04]),
    (0xa1_c720, [0xe8, 0xfb, 0xda, 0xba, 0x04]),
    (0xa1_c8ab, [0xe8, 0x70, 0xd9, 0xba, 0x04]),
    (0xa1_c8cd, [0xe8, 0x4e, 0xd9, 0xba, 0x04]),
    (0xa1_c8ef, [0xe8, 0x2c, 0xd9, 0xba, 0x04]),
    (0xa1_c914, [0xe8, 0x07, 0xd9, 0xba, 0x04]),
];

/// Where the view keeps its camera, projection and viewport.
const CAMERA: usize = 0x40;
const PROJECTION: usize = 0x80;
const VIEWPORT: usize = 0x200;

/// (the view, the corner's x and y in the viewport, the point at depth 0, the point at depth 1).
type Corner = unsafe extern "system" fn(*const u8, f32, f32, *mut [f32; 4], *mut [f32; 4]);

/// The title's function.
static CORNER: AtomicUsize = AtomicUsize::new(0);

type Matrix = [[f64; 4]; 4];

fn widened(m: &[f32; 16]) -> Matrix {
    std::array::from_fn(|r| std::array::from_fn(|c| f64::from(m[r * 4 + c])))
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|r| std::array::from_fn(|c| (0..4).map(|k| a[r][k] * b[k][c]).sum()))
}

/// Gauss-Jordan with partial pivoting; `None` for a matrix with no inverse.
fn inverse(m: &Matrix) -> Option<Matrix> {
    let mut a = *m;
    let mut inv: Matrix = std::array::from_fn(|r| std::array::from_fn(|c| if r == c { 1.0 } else { 0.0 }));
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))?;
        a.swap(pivot, col);
        inv.swap(pivot, col);
        let d = a[col][col];
        if d == 0.0 || !d.is_finite() {
            return None;
        }
        for c in 0..4 {
            a[col][c] /= d;
            inv[col][c] /= d;
        }
        for r in (0..4).filter(|&r| r != col) {
            let k = a[r][col];
            for c in 0..4 {
                a[r][c] -= k * a[col][c];
                inv[r][c] -= k * inv[col][c];
            }
        }
    }
    Some(inv)
}

/// The world point that the camera, projection and viewport put at `(x, y)` in the viewport at
/// depth 1, as the title's function gives it (`w` 1), worked out in f64.
fn far_point(camera: &[f32; 16], projection: &[f32; 16], viewport: &[f32; 16], x: f32, y: f32) -> Option<[f32; 4]> {
    let to_viewport = product(&product(&widened(camera), &widened(projection)), &widened(viewport));
    let from_viewport = inverse(&to_viewport)?;
    let at = [f64::from(x), f64::from(y), 1.0, 1.0];
    let h: [f64; 4] = std::array::from_fn(|c| (0..4).map(|k| at[k] * from_viewport[k][c]).sum());
    if h[3] == 0.0 || !h.iter().all(|v| v.is_finite()) {
        return None;
    }
    Some([(h[0] / h[3]) as f32, (h[1] / h[3]) as f32, (h[2] / h[3]) as f32, 1.0])
}

/// In place of the title's function, at the eight calls.
unsafe extern "system" fn corner(view: *const u8, x: f32, y: f32, near: *mut [f32; 4], far: *mut [f32; 4]) {
    // SAFETY: the title's function, set before any call was changed, with what its caller gave.
    unsafe { std::mem::transmute::<usize, Corner>(CORNER.load(Relaxed))(view, x, y, near, far) };
    // SAFETY: the view the function just read the same matrices from.
    let matrix = |at: usize| unsafe { view.add(at).cast::<[f32; 16]>().read_unaligned() };
    if let Some(point) = far_point(&matrix(CAMERA), &matrix(PROJECTION), &matrix(VIEWPORT), x, y) {
        // SAFETY: the point the title's function just wrote.
        unsafe { far.write_unaligned(point) };
    }
}

/// # Safety
/// As [`install`].
unsafe fn place_corners(base: usize) -> Result<(), String> {
    // SAFETY: by the contract.
    if !unsafe { is_there(base, &CORNER_FN) } || CALLS.iter().any(|(at, call)| unsafe { *((base + at) as *const [u8; 5]) } != *call) {
        return Err("not the code this was written for".into());
    }
    CORNER.store(base + CORNER_FN.at, Relaxed);
    for (at, call) in CALLS {
        // SAFETY: a direct call, compared above; `corner` takes and answers the same.
        unsafe { larp_loader::call_site(base + at, &call, corner as *const () as usize) }.map_err(|e| format!("+{at:#x}: {e}"))?;
    }
    Ok(())
}

/// Where the pass that draws the flash loads its colour from `rdi`: `vmovaps xmm0, [rdi + 0x10fe0]`.
const FLASH: Site = Site { at: 0x17c_1aa2, bytes: &[0xc5, 0xf8, 0x28, 0x87, 0xe0, 0x0f, 0x01, 0x00] };
/// Its call of the photo's copy, right behind that, with `rdi` as it was.
const COPY_CALL: (usize, [u8; 5]) = (0x17c_1b25, [0xe8, 0xa6, 0xe9, 0x0f, 0x01]);
const COPY: usize = 0x28c_04d0;

static COPIES: AtomicUsize = AtomicUsize::new(0);
/// The frames in a row the copy has waited.
static HELD: AtomicU32 = AtomicU32::new(0);

/// In place of the photo's copy: goes on to it, or back without it while the flash is seen. Touches `rax` alone.
#[unsafe(naked)]
unsafe extern "system" fn photo() {
    core::arch::naked_asm!(
        "mov eax, dword ptr [rdi + 0x10fec]", // the flash's strength, nought or more: such floats compare as their bits do
        "cmp eax, {faded}",
        "jle 2f",
        "inc dword ptr [rip + {held}]",
        "cmp dword ptr [rip + {held}], {most}",
        "jae 2f",
        "ret",
        "2:",
        "mov dword ptr [rip + {held}], 0",
        "jmp qword ptr [rip + {copies}]",
        faded = const 0x3B83_126F, // 0.004
        most = const 45,
        held = sym HELD,
        copies = sym COPIES,
    )
}

/// # Safety
/// As [`install`].
unsafe fn place_photo(base: usize) -> Result<(), String> {
    let (at, call) = COPY_CALL;
    // SAFETY: by the contract.
    if !unsafe { is_there(base, &FLASH) } || unsafe { *((base + at) as *const [u8; 5]) } != call {
        return Err("not the code this was written for".into());
    }
    COPIES.store(base + COPY, Relaxed);
    // SAFETY: a direct call, compared above; `photo` leaves every argument as it is.
    unsafe { larp_loader::call_site(base + at, &call, photo as *const () as usize) }.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_call_is_one_of_the_function_it_is_said_to_call() {
        let to = |at: usize, call: [u8; 5]| at.wrapping_add_signed(5 + i32::from_le_bytes(call[1..].try_into().unwrap()) as isize);
        assert!(CALLS.iter().all(|&(at, call)| to(at, call) == CORNER_FN.at));
        assert_eq!(to(COPY_CALL.0, COPY_CALL.1), COPY);
        assert_eq!(f32::from_bits(0x3B83_126F), 0.004);
    }

    /// The copy as the title calls it: `rdi` is the pass, and it leaves it as it was.
    #[test]
    fn a_photo_waits_for_its_flash_but_not_for_ever() {
        static TAKEN: AtomicU32 = AtomicU32::new(0);
        unsafe extern "system" fn copy() {
            TAKEN.fetch_add(1, Relaxed);
        }
        let mut pass = vec![0u8; 0x10ff0];
        let mut frame = |strength: f32| {
            pass[0x10fec..][..4].copy_from_slice(&strength.to_le_bytes());
            let before = TAKEN.load(Relaxed);
            // SAFETY: `photo` reads the pass alone and calls `copy`; the stack is aligned for a call.
            unsafe {
                core::arch::asm!(
                    "push rdi", "push rbp", "mov rbp, rsp", "and rsp, -16", "sub rsp, 32",
                    "mov rdi, {pass}", "call {photo}",
                    "mov rsp, rbp", "pop rbp", "pop rdi",
                    pass = in(reg) pass.as_ptr(), photo = in(reg) photo as *const () as usize, clobber_abi("system"),
                );
            }
            TAKEN.load(Relaxed) != before
        };
        COPIES.store(copy as *const () as usize, Relaxed);
        assert_eq!([0.0, 0.004, 0.5, 0.13, 0.005, 0.003].map(&mut frame), [true, true, false, false, false, true]);
        // It never fades: the 45th frame has it, and the count starts anew.
        assert_eq!((0..90).filter(|_| frame(0.5)).count(), 2);
        assert!(frame(0.0));
    }

    /// A camera at `c` turned a quarter turn about z (world x is its y, world y its -x), with the
    /// title's projection (no jitter) and its 416x240 cull viewport.
    fn title_like(c: [f32; 3]) -> ([f32; 16], [f32; 16], [f32; 16]) {
        let camera = [
            0.0, 1.0, 0.0, 0.0, //
            -1.0, 0.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            c[1], -c[0], -c[2], 1.0,
        ];
        let projection = [
            1.218_750_1, 0.0, 0.0, 0.0, //
            0.0, 2.166_667, 0.0, 0.0, //
            0.0, 0.0, -1.000_005, -1.0, //
            0.0, 0.0, -0.050_000_25, 0.0,
        ];
        let viewport = [
            208.0, 0.0, 0.0, 0.0, //
            0.0, -120.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            208.0, 120.0, 0.0, 1.0,
        ];
        (camera, projection, viewport)
    }

    #[test]
    fn far_corners_lie_on_the_far_plane_through_the_viewport_corners() {
        let c = [-3805.496_f32, -6096.4756, 2592.5566];
        let (camera, projection, viewport) = title_like(c);
        let p = |i: usize| f64::from(projection[i]);
        // Depth 1: (z p10 + p14) / (z p11) = 1, so the far plane is at z = p14 / (p11 - p10).
        let z = p(14) / (p(11) - p(10));
        let cases = [("top left", 0.0, 0.0, -1.0, 1.0), ("top right", 416.0, 0.0, 1.0, 1.0), ("bottom right", 416.0, 240.0, 1.0, -1.0), ("bottom left", 0.0, 240.0, -1.0, -1.0)];
        for (name, x, y, ndc_x, ndc_y) in cases {
            let seen = [ndc_x * -z / p(0), ndc_y * -z / p(5), z];
            let want = [f64::from(c[0]) + seen[1], f64::from(c[1]) - seen[0], f64::from(c[2]) + seen[2]];
            let got = far_point(&camera, &projection, &viewport, x, y).expect("an invertible view");
            for k in 0..3 {
                assert!((f64::from(got[k]) - want[k]).abs() < 0.01, "case {name}: {got:?} against {want:?}");
            }
            assert_eq!(got[3], 1.0, "case {name}");
        }
    }
}
