//! A program whose dispatch the renderer folds: what it asks for in y comes in y and z, and is put together here again. (After Mandy's `bf69d26ba`,
//! GPL-3.0-or-later.)
//!
//! Direct3D promises 65,535 groups along each axis. The program here is dispatched with more in y, and z is always 1. The renderer gives such a
//! dispatch as `(x, y / k, k)` (`tequila-pc`, `render/parts.rs`), and the program reads the number of its group in y as `y | z << 16`: each group has a
//! number of its own, as y is below 65,536. Where nothing is folded z is 0, and the program is what it was.
//!
//! The numbers over 65,535 are others than the engine's. That is right for a program that takes the number as the seed of random numbers and for
//! nothing else. No other may stand here.

use super::bitcode::{Bin, Module, V};

/// Leaves that come off plants where something goes through them: a group for each 64 plants in x, and for each random point of a box in y.
const LEAVES: u64 = 0xe75a_b410_050a_e3e0;

/// Whether the program emitted now puts the number of its group together from y and z.
pub(super) fn of_this_program() -> bool {
    super::by_hash::current_hash() == LEAVES
}

/// The number of a group in y from its numbers in the dispatch.
pub(super) fn joined(m: &mut Module, block: usize, y: V, z: V) -> V {
    let by = m.i32(16);
    let high = m.bin(block, Bin::Shl, z, by);
    m.bin(block, Bin::Or, y, high)
}
