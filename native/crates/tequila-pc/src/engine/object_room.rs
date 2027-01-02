//! More room for objects of the world that are there in full, and for things the engine has by name.
//!
//! What stands around in the world far away is a short entry only. Coming nearer it is made in full, in a pool of 1,500 the engine sets up once at the
//! start. Nobody asks whether a place is free: with none left the engine stops itself, at +0x515566b.
//!
//! A second pool ends the same way, at +0x3e425da: 40,000 entries of 16 bytes, one for each thing the engine has by its name while something names it.
//! It has 60,000 now (0.3 MiB more); the table beside it is made after the pool's own number. Places have 16 bits.
//!
//! A third one, at +0xb03e31: entries of 3,984 bytes, whose use is not known. A player's game ended there 20 seconds after its start. The engine
//! has 550 on both consoles; at most 380 were seen in use, while a world loads, and they go again. It has 1,100 places now (2.1 MiB more). What the engine
//! keeps beside it grows with the number in use; its number is handed on in 16 bits. (From Mandy, `53c24a03e` by OreoFR, GPL-3.0-or-later.)
//!
//! A fourth ends at +0x5248f91: 55,000 objects of 192 bytes that the engine's worker threads take. A player's game ended there after an hour and 24
//! minutes, with 55,000 of 55,000 in use and four workers at the empty pool at once. It has 100,000 now (8.4 MiB more), and all who use it go by its own
//! number. The log says how many are in use. (From clancy-larp, `d89b16b` by ka1qux, GPL-3.0-or-later.)
//!
//! Adapted from Darner (trustno1-coder, GPL-3.0-or-later), commit bc59b57d.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

/// Where the engine asks its list of pools how many places this one has.
const AT: usize = 0x05BB_10E0;
const ASKS: [u8; 5] = [0xE8, 0x5B, 0xDE, 0x51, 0xFF]; // call +0x50cef40
/// How many there are now. (A handle has 17 bits for the place.)
const PLACES: u32 = 3000;

/// Where the engine asks for the second pool's, and how many there are now.
const NAMED_AT: usize = 0x05DC_1020;
const NAMED_ASKS: [u8; 5] = [0xE8, 0x1B, 0xDF, 0x30, 0xFF]; // call +0x50cef40
const NAMED_PLACES: u32 = 60_000;

/// Where the engine asks for the third pool's, and how many there are now.
const LARGE_AT: usize = 0x05D3_F7E7;
const LARGE_ASKS: [u8; 5] = [0xE8, 0x54, 0xF7, 0x38, 0xFF]; // call +0x50cef40
const LARGE_PLACES: u32 = 1_100;

/// Where the engine asks for the fourth pool's, and how many there are now. (A place has 17 bits, too.)
const TASKS_AT: usize = 0x05AB_B940;
const TASKS_ASKS: [u8; 5] = [0xE8, 0xFB, 0x35, 0x61, 0xFF]; // call +0x50cef40
pub(super) const TASKS_PLACES: u32 = 100_000;

/// Where the engine has the pools' addresses, and in a pool: how many places there are, and how many are in use.
const POOL: usize = 0x098F_1478;
const NAMED_POOL: usize = 0x098D_26A0;
const LARGE_POOL: usize = 0x0800_A290;
const TASKS_POOL: usize = 0x098F_14D0;
const COUNT: usize = 0xC;
const USED: usize = 0x10;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The most in use at the start of a frame since the last line, and in all.
static MOST: AtomicU32 = AtomicU32::new(0);
static EVER: AtomicU32 = AtomicU32::new(0);
/// Of the second pool, in all.
static NAMED_EVER: AtomicU32 = AtomicU32::new(0);
/// Of the third: in use at the start of the last frame, how many places there are, and the most in use in all. (The engine gives this one back when
/// a session ends, on the thread that begins its frames: only that one looks into it.)
static LARGE: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];

/// Of the fourth, in all.
static TASKS_EVER: AtomicU32 = AtomicU32::new(0);

/// How many places are in use in the pool whose address is at `pool`, and how many there are; none before the engine has made it.
///
/// # Safety
/// `base` is where the program of this build is mapped.
pub(super) unsafe fn used(base: usize, pool: usize) -> Option<(u32, u32)> {
    // SAFETY: by contract; the engine sets the address once the pool is made, and keeps the pool to its end.
    unsafe {
        let pool = (*((base + pool) as *const AtomicUsize)).load(Relaxed);
        let at = |field: usize| (*((pool + field) as *const AtomicU32)).load(Relaxed);
        (pool != 0).then(|| (at(USED), at(COUNT)))
    }
}

/// Once a frame.
pub(super) fn look() {
    let base = BASE.load(Relaxed);
    if base == 0 {
        return;
    }
    // SAFETY: the base `install` was given.
    if let Some((used, _)) = unsafe { used(base, POOL) } {
        MOST.fetch_max(used, Relaxed);
        EVER.fetch_max(used, Relaxed);
    }
    // SAFETY: as above.
    if let Some((used, _)) = unsafe { used(base, NAMED_POOL) } {
        NAMED_EVER.fetch_max(used, Relaxed);
    }
    // SAFETY: as above.
    if let Some((used, _)) = unsafe { used(base, TASKS_POOL) } {
        TASKS_EVER.fetch_max(used, Relaxed);
    }
    // SAFETY: as above.
    if let Some((used, of)) = unsafe { used(base, LARGE_POOL) } {
        LARGE[0].store(used, Relaxed);
        LARGE[1].store(of, Relaxed);
        LARGE[2].fetch_max(used, Relaxed);
    }
}

/// How many places are in use in each of the two pools, and how many there are.
pub(crate) fn full() -> [Option<(u32, u32)>; 2] {
    let base = BASE.load(Relaxed);
    // SAFETY: the base `install` was given.
    [POOL, NAMED_POOL].map(|pool| if base == 0 { None } else { unsafe { used(base, pool) } })
}

/// How full the pools are, for the log.
pub(crate) fn line() -> Option<String> {
    let base = BASE.load(Relaxed);
    if base == 0 {
        return None;
    }
    // SAFETY: the base `install` was given.
    let (now, of) = unsafe { used(base, POOL) }?;
    let most = MOST.swap(0, Relaxed).max(now);
    // SAFETY: as above.
    let named = unsafe { used(base, NAMED_POOL) }.map_or_else(String::new, |(now, of)| format!("; things by name: {now} of {of}, at most {}", NAMED_EVER.load(Relaxed).max(now)));
    let [large, places, ever] = [0, 1, 2].map(|n: usize| LARGE[n].load(Relaxed));
    let large = if places == 0 { String::new() } else { format!("; entries of 3,984 bytes: {large} of {places}, at most {ever}") };
    // SAFETY: as above.
    let tasks = unsafe { used(base, TASKS_POOL) }.map_or_else(String::new, |(now, of)| format!("; the workers' objects: {now} of {of}, at most {}", TASKS_EVER.load(Relaxed).max(now)));
    Some(format!("the world's objects there in full: {now} of {of}, at most {most} since the last line and {} in all{named}{large}{tasks}", EVER.load(Relaxed).max(most)))
}

/// The answer instead of the question.
const fn says(places: u32) -> [u8; 5] {
    let n = places.to_le_bytes();
    [0xB8, n[0], n[1], n[2], n[3]] // mov eax, places
}

/// # Safety
/// The program of this build is mapped at `base` and nothing of it runs yet.
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    // SAFETY: by contract; the bytes are compared.
    unsafe { super::change(base, AT, &ASKS, &says(PLACES), "room for the world's objects") }?;
    // SAFETY: as above.
    unsafe { super::change(base, NAMED_AT, &NAMED_ASKS, &says(NAMED_PLACES), "room for things by name") }?;
    // SAFETY: as above.
    unsafe { super::change(base, LARGE_AT, &LARGE_ASKS, &says(LARGE_PLACES), "room for the entries of 3,984 bytes") }?;
    // SAFETY: as above.
    unsafe { super::change(base, TASKS_AT, &TASKS_ASKS, &says(TASKS_PLACES), "room for the workers' objects") }?;
    BASE.store(base, Relaxed);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_pool_is_told_its_places() {
        assert_eq!(super::says(super::PLACES), [0xB8, 0xB8, 0x0B, 0, 0]);
        // (The last handle's place, 0x1ffff, means none, and the one before it ends the list of free ones.)
        const { assert!(super::PLACES > 1500 && super::PLACES < 0x1_FFFE) };
        // The call the bytes make goes to the engine's look into its list.
        let by = i32::from_le_bytes(super::ASKS[1..].try_into().unwrap());
        assert_eq!((super::AT + 5).wrapping_add_signed(by as isize), 0x050C_EF40);
        // The second pool's: 0xfffe ends the list of its free places.
        assert_eq!(super::says(super::NAMED_PLACES), [0xB8, 0x60, 0xEA, 0, 0]);
        const { assert!(super::NAMED_PLACES > 40_000 && super::NAMED_PLACES < 0xFFFE) };
        let by = i32::from_le_bytes(super::NAMED_ASKS[1..].try_into().unwrap());
        assert_eq!((super::NAMED_AT + 5).wrapping_add_signed(by as isize), 0x050C_EF40);
        // The third's: its number is handed on in 16 bits.
        const { assert!(super::LARGE_PLACES > 550 && super::LARGE_PLACES < 0xFFFF) };
        let by = i32::from_le_bytes(super::LARGE_ASKS[1..].try_into().unwrap());
        assert_eq!((super::LARGE_AT + 5).wrapping_add_signed(by as isize), 0x050C_EF40);
        // The fourth's.
        assert_eq!(super::says(super::TASKS_PLACES), [0xB8, 0xA0, 0x86, 0x01, 0]);
        const { assert!(super::TASKS_PLACES > 55_000 && super::TASKS_PLACES < 0x1_FFFE) };
        let by = i32::from_le_bytes(super::TASKS_ASKS[1..].try_into().unwrap());
        assert_eq!((super::TASKS_AT + 5).wrapping_add_signed(by as isize), 0x050C_EF40);
    }

    #[test]
    fn the_places_in_use_are_read_from_the_pool() {
        let pool = [0u32, 0, 0x730, 3000, 1234, 0];
        let mut address = 0usize;
        // SAFETY: a base from which the engine's place for the address is the variable above.
        let used = |address: &usize| unsafe { super::used((address as *const usize as usize).wrapping_sub(super::POOL), super::POOL) };
        assert_eq!(used(&address), None);
        address = pool.as_ptr() as usize;
        assert_eq!(used(&address), Some((1234, 3000)));
    }
}
