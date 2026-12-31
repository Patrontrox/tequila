//! What the screen shows, in the reflections of Max Ray Tracing ([`super::raw`]; the setting `mirror_screen`).
//!
//! The engine has two uses for the picture itself when it traces what is mirrored: a ray of the solid scene looks there first, and what a ray met
//! among the triangles takes its light from there where the picture shows that place. That light is the finished one, with every lamp and every sign.
//! What only the triangles tell is lit by the few lamps that belong to them, and a wall of neon is a dark one in the floor before it.
//!
//! Both go to a share of the rays: `min(pictures since the reflections began anew, most) / most`, held to 0..1. Max Ray Tracing has them begin anew
//! in every picture, so that share was nought in each. With `most` at -1 it is 1 in each (`min(0, -1) / -1`). And whether a ray looks at the picture
//! first is one `setae al` behind a comparison, which Max Ray Tracing had answered with no.
//!
//! From Mandy `682a9d816` and `b363f5526` by OreoFR (`apps/leonida/src/raw_reflections.rs`, GPL-3.0-or-later). The places of the engine are those
//! Coroq has read too (`console_pace/reflections.rs`, `MOST`). Ours: one byte of code changes and never an instruction's length, the choice in play,
//! and the way back if the picture's own rays are bound in another way than is known.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::*};

use larp_game::settings::Ours;

/// The engine's number of pictures it takes to trust the screen again: a float, 8 usually.
const MOST: usize = 0x06B4_E004;
const AT_ONCE: u32 = (-1.0f32).to_bits();
/// Where the share is made of it: so many bytes, by their hash.
const SHARE: (usize, usize, u64) = (0x0022_AFB6, 85, 0x5064_7fad_1391_c8a2);
/// The comparison ahead of the choice (a load and a `vucomiss`, eight bytes each).
const COMPARED: (usize, usize) = (0x0359_2869, 16);
/// `setae al`, or what [`super::raw_title`] has there instead of it.
const CHOICE: usize = 0x0359_2879;
const TAKEN_OUT: [u8; 3] = [0xb0, 0x00, 0x90];
/// `setl al`: never true after a `vucomiss`, which clears both flags it compares.
const NEVER: [u8; 3] = [0x0f, 0x9c, 0xc0];
const BY_THE_ENGINE: u8 = 0x93;

/// The float's address (0: this build is another).
static TRUST: AtomicUsize = AtomicUsize::new(0);
/// What the engine had there (0: nothing to give back).
static WAS: AtomicU32 = AtomicU32::new(0);
/// The address of the choice's middle byte (0: it cannot be changed in play).
static FIRST: AtomicUsize = AtomicUsize::new(0);
static FIRST_NOW: AtomicBool = AtomicBool::new(false);
/// The rays that look at the picture first are not bound as is known.
static OTHER_RAYS: AtomicBool = AtomicBool::new(false);

const OFF: u8 = 0;
const LIGHT: u8 = 1;
const LOOK_FIRST: u8 = 2;

/// `LARP_MIRROR_SCREEN`: `0` the rays alone, `light` (usual) or `first`.
fn from_word(said: Option<&str>) -> u8 {
    match said.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("0" | "off") => OFF,
        Some("2" | "first") => LOOK_FIRST,
        _ => LIGHT,
    }
}

fn chosen() -> u8 {
    static SAID: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    crate::settings::trials::said(Ours::MirrorScreen).unwrap_or_else(|| *SAID.get_or_init(|| from_word(std::env::var("LARP_MIRROR_SCREEN").ok().as_deref())))
}

/// Whether what the picture shows is to be mirrored as it is.
pub(super) fn shows() -> bool {
    used()
}

/// Whether anything of the picture is used in reflections, so that a steady one of it is worth making ([`super::raw_seen`]).
pub(super) fn used() -> bool {
    TRUST.load(Relaxed) != 0 && chosen() != OFF
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Whether these are a load of a float and a `vucomiss`, in either order, each by an address: the flags are the comparison's behind them.
fn compares_floats(code: &[u8]) -> bool {
    let is = |c: &[u8], what: &[u8]| c.len() == 8 && c[0] == 0xc5 && what.contains(&c[2]) && c[3] & 0xc7 == 0x05;
    let Some((a, b)) = code.split_at_checked(8) else { return false };
    is(a, &[0x10, 0x28]) && is(b, &[0x2e, 0x2f]) || is(a, &[0x2e, 0x2f]) && is(b, &[0x10, 0x28])
}

/// Behind the change of the title for raw rays, before it runs. Nothing is written if its code is another.
///
/// # Safety
/// The program of this build is mapped at `base`, nothing of it runs yet, and [`super::raw_title::change`] has changed it.
pub(super) unsafe fn install(base: usize) {
    // SAFETY: places in the program, by contract.
    let there = |at: usize, len: usize| unsafe { std::slice::from_raw_parts((base + at) as *const u8, len) };
    if fnv(there(SHARE.0, SHARE.1)) != SHARE.2 {
        tracing::warn!("Max Ray Tracing: the engine's code around +{:#x} is another; what the screen shows stays out of reflections", SHARE.0);
        return;
    }
    TRUST.store(base + MOST, Release);
    if compares_floats(there(COMPARED.0, COMPARED.1)) && there(CHOICE, 3) == TAKEN_OUT {
        // SAFETY: just compared; nothing of it runs.
        match unsafe { larp_loader::patch(base + CHOICE, &TAKEN_OUT, &NEVER) } {
            Ok(()) => FIRST.store(base + CHOICE + 1, Release),
            Err(e) => tracing::warn!("Max Ray Tracing: rays cannot look at the picture first: {e}"),
        }
    } else {
        tracing::warn!("Max Ray Tracing: rays cannot look at the picture first, the engine's comparison is another");
    }
    follow();
}

/// One byte of the engine's code. (Either makes a whole instruction, whenever another thread comes by.)
fn change_byte(at: usize, byte: u8) -> bool {
    // SAFETY: a byte that [`install`] has compared; the call makes the page writable for the write and flushes the code.
    unsafe {
        use windows_sys::Win32::System::{Diagnostics::Debug::WriteProcessMemory, Threading::GetCurrentProcess};
        WriteProcessMemory(GetCurrentProcess(), at as _, (&raw const byte).cast(), 1, std::ptr::null_mut()) != 0
    }
}

/// Once in every picture with raw rays, and it counts from the next one on.
pub(super) fn follow() {
    let at = TRUST.load(Acquire);
    if at == 0 {
        return;
    }
    let mut chosen = chosen();
    if chosen == LOOK_FIRST && OTHER_RAYS.load(Relaxed) {
        chosen = LIGHT;
    }
    // SAFETY: a float of the engine's data, aligned, which it reads and writes whole.
    trust(unsafe { &*(at as *const AtomicU32) }, &WAS, chosen != OFF);
    let (byte, first) = (FIRST.load(Acquire), chosen == LOOK_FIRST);
    if byte != 0 && FIRST_NOW.load(Relaxed) != first && change_byte(byte, if first { BY_THE_ENGINE } else { NEVER[1] }) {
        FIRST_NOW.store(first, Relaxed);
    }
    static SAID: AtomicU32 = AtomicU32::new(u32::MAX);
    if SAID.swap(chosen.into(), Relaxed) != u32::from(chosen) {
        let what = ["is left out", "gives its light to what rays meet", "is looked at first, and gives its light to what rays meet"][usize::from(chosen.min(2))];
        tracing::info!("Max Ray Tracing: what the screen shows {what}");
    }
}

/// Holds the engine's number, or gives it back as it last was. (Its settings may write it anew at any time.)
fn trust(now: &AtomicU32, was: &AtomicU32, at_once: bool) {
    if at_once {
        let had = now.swap(AT_ONCE, Relaxed);
        if had != AT_ONCE {
            was.store(had, Relaxed);
        }
    } else {
        let had = was.swap(0, Relaxed);
        if had != 0 {
            let _ = now.compare_exchange(AT_ONCE, had, Relaxed, Relaxed);
        }
    }
}

/// The words of the rays that looked at the picture first are not where they are known to be: back to those that do not, for good.
pub(super) fn other_rays(why: &str) {
    if !OTHER_RAYS.swap(true, Relaxed) {
        tracing::warn!("Max Ray Tracing: rays do not look at the picture first in this run: {why}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_s_number_is_held_and_comes_back_as_it_last_was() {
        let (now, was) = (AtomicU32::new(8.0f32.to_bits()), AtomicU32::new(0));
        let is = |v: f32| assert_eq!(f32::from_bits(now.load(Relaxed)), v);
        trust(&now, &was, false);
        is(8.0);
        (0..3).for_each(|_| trust(&now, &was, true));
        is(-1.0);
        // The engine's settings write another.
        now.store(4.0f32.to_bits(), Relaxed);
        trust(&now, &was, true);
        is(-1.0);
        (0..2).for_each(|_| trust(&now, &was, false));
        is(4.0);
        // The share the engine makes of it, in a picture that begins anew.
        let share = |most: f32| (0f32.min(most) / most).clamp(0.0, 1.0);
        assert_eq!((share(8.0), share(-1.0)), (0.0, 1.0));
    }

    #[test]
    fn only_a_comparison_of_floats_lets_the_byte_change() {
        let load = [0xc5, 0xfa, 0x10, 0x05, 1, 2, 3, 4];
        let compare = [0xc5, 0xf8, 0x2e, 0x05, 1, 2, 3, 4];
        let whole = [0x48, 0x8b, 0x05, 1, 2, 3, 4, 0x90];
        assert!(compares_floats(&[load, compare].concat()) && compares_floats(&[compare, load].concat()));
        assert!(!compares_floats(&[load, load].concat()) && !compares_floats(&[whole, compare].concat()) && !compares_floats(&[whole, whole].concat()));
        // Same length, same register, and only the middle byte is another.
        assert_eq!([NEVER[0], BY_THE_ENGINE, NEVER[2]], [0x0f, 0x93, 0xc0]);
        assert_eq!(fnv(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn the_variable_has_three_words() {
        assert_eq!([None, Some("0"), Some("OFF"), Some("light"), Some("first"), Some("1"), Some("?")].map(from_word), [LIGHT, OFF, OFF, LIGHT, LOOK_FIRST, LIGHT, LIGHT]);
    }
}
