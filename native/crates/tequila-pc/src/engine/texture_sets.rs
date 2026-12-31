//! Room for the sets of textures that the things in view ask for.
//!
//! They lie in one pool of 104,000 nodes, made at +0x3e42c80. With none left the engine stops itself (+0x3e42d40), which was seen with the distances of
//! textures and objects at 4 to 8 times the usual. It gets twice as many, 5 MB more: a node's number has 18 bits.
//!
//! `LARP_TEXTURE_SET_ROOM=0`: the engine's own number.
//!
//! From Leila (tshadofr, `engine/slot_pools.rs`), there from VODKA Continued `fcfc2c5f` (GPL-3.0-or-later). The other pools of that file have more room
//! here already: [`super::event_pool`], [`super::interior_bounds`] and the asynchronous jobs of [`super::faults`].
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// The call that asks how large the pool is to be, and the function it calls: `(table, chains, name, otherwise)`.
const SETS: usize = 0x1D4_B890;
const SETS_CODE: [u8; 5] = [0xE8, 0xAB, 0x36, 0x38, 0x03];
const POOL_SIZE: usize = 0x50C_EF40;
const MOST: u32 = 0x3_FFFF;

static BASE: AtomicUsize = AtomicUsize::new(0);

fn nodes(own: u32) -> u32 {
    own.saturating_mul(2).min(MOST).max(own)
}

unsafe extern "system" fn asks(table: usize, chains: u32, name: u32, otherwise: u32) -> u32 {
    // SAFETY: the engine's own function, as its call would have it.
    let own = unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(usize, u32, u32, u32) -> u32>(BASE.load(Relaxed) + POOL_SIZE)(table, chains, name, otherwise) };
    let nodes = nodes(own);
    tracing::info!("the engine: {nodes} nodes for sets of textures instead of {own}");
    nodes
}

/// # Safety
/// The program of this build is mapped at `base` and nothing of it runs yet.
pub(super) unsafe fn install(base: usize) {
    if !super::enabled("LARP_TEXTURE_SET_ROOM") {
        return;
    }
    BASE.store(base, Relaxed);
    // SAFETY: a call, compared with what is there; ours takes the same and gives the same kind of number.
    if let Err(e) = unsafe { larp_loader::call_site(base + SETS, &SETS_CODE, asks as *const () as usize) } {
        tracing::warn!("the engine: room for sets of textures stays as it is: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twice_as_many_as_a_number_has_bits_for() {
        assert_eq!([104_000, 200_000, 300_000, 0].map(nodes), [208_000, MOST, 300_000, 0]);
        assert_eq!((SETS + 5).wrapping_add_signed(i32::from_le_bytes(SETS_CODE[1..].try_into().unwrap()) as isize), POOL_SIZE);
    }
}
