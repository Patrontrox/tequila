//! What a piece of a stage of the title's work was waited for by, when it is done.
//!
//! The title's work is a graph of stages, and a stage is many pieces. Who waits for a piece is a
//! ring of nodes from a pool that all threads take from and give back to: when the piece is done
//! ([`done`], [`release`]), every node says of which other piece one less is missing, one that
//! misses nothing is made ready to run, and the node goes back to the pool.
//!
//! The title gives each node back by itself: a division to find its number, a locked step for how
//! many are out, and another, tried until no other thread was quicker, for the pool's first. Here
//! the nodes of a ring are linked while it is walked and go back together, by one step of each
//! kind. (From Mandy, GPL-3.0-or-later; see [`super`].)

use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering::*};

/// A node's number, and above it how often it was given back.
const NUMBER: u32 = 0x1_FFFF;
const ROUND: u32 = !NUMBER;
/// No ring.
const NONE: u32 = 0xFFFF;
/// What the pool's first is counted by: the title compares all of it.
const CHANGE: u64 = 1 << 32;
/// Bytes of a stage in the graph's table, and of a piece.
const STAGE: usize = 0x48;
const PIECE: usize = 0x20;

/// Where the title's own are.
const POOL: usize = 0x764_9C50;
const READY: usize = 0x4E6_A510;
const LAUNCH: usize = 0x5_60B0;
const EMPTIED: usize = 0x18_9080;
const FREE: usize = 0x4D9_C130;

#[repr(C)]
struct Pool {
    nodes: *mut u8,
    size: u32,
    _room: u32,
    /// How many are out.
    out: AtomicU32,
    _more: u32,
    /// Set if the pages of nodes that are back are given away.
    pages: *const u8,
    first: AtomicU64,
    /// Of each node that is back which is the next, and its rounds.
    links: *mut u32,
    /// Bits a node's rounds must have for it to be out. (The title takes one without them for
    /// nought, and reads there: a node of a ring has them.)
    _out_with: u32,
}

const _: () = {
    assert!(std::mem::offset_of!(Pool, out) == 0x10);
    assert!(std::mem::offset_of!(Pool, pages) == 0x18);
    assert!(std::mem::offset_of!(Pool, first) == 0x20);
    assert!(std::mem::offset_of!(Pool, links) == 0x28);
};

/// Which piece of which stage waits, and the next in the ring.
#[repr(C)]
struct Node {
    stage: i16,
    piece: i16,
    next: u32,
}

/// `stage`, which of its pieces, and the lists for what is ready. Whether a list has any now.
type Ready = unsafe extern "win64" fn(*const u8, i32, *mut u8) -> u8;
type Launch = unsafe extern "win64" fn(*mut u8, u32, u32, u32);
type Emptied = unsafe extern "win64" fn(*const Pool, *mut Node);
type Free = unsafe extern "win64" fn(*mut u8);

/// One of the title's functions.
///
/// # Safety
/// `F` is what the function at `rva` is.
unsafe fn title<F: Copy>(rva: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<usize>()) };
    let at = super::title() + rva;
    // SAFETY: by contract.
    unsafe { std::mem::transmute_copy(&at) }
}

unsafe fn read<T: Copy>(from: *const u8, at: usize) -> T {
    // SAFETY: the caller's.
    unsafe { from.add(at).cast::<T>().read_unaligned() }
}

/// Nodes on their way back to the pool, linked from the last to the first.
struct Back<'a> {
    pool: &'a Pool,
    many: u32,
    last: u32,
    /// The first and its rounds, whose link is known only when they go.
    first: u32,
    round: u32,
}

impl<'a> Back<'a> {
    /// # Safety
    /// The title's pool is there.
    unsafe fn new() -> Self {
        // SAFETY: by contract.
        let pool = unsafe { &**((super::title() + POOL) as *const *const Pool) };
        Self {
            pool,
            many: 0,
            last: 0,
            first: 0,
            round: 0,
        }
    }

    /// # Safety
    /// `node` is the number of a node nobody has any more.
    unsafe fn add(&mut self, node: u32) {
        // SAFETY: by contract; until the node is back its link is this thread's.
        unsafe {
            let link = self.pool.links.add(node as usize);
            // (The rounds go from the last to the second, not to none.)
            let round = match link.read() & ROUND {
                ROUND => CHANGED_ONCE,
                round => round + CHANGED_ONCE,
            };
            if self.many == 0 {
                (self.first, self.round) = (node, round);
            } else {
                link.write(self.last | round);
            }
        }
        self.last = node;
        self.many += 1;
    }

    /// # Safety
    /// As [`Back::add`].
    unsafe fn give(&mut self) {
        if self.many == 0 {
            return;
        }
        let pool = self.pool;
        pool.out.fetch_sub(self.many, SeqCst);
        let mut first = pool.first.load(Acquire);
        loop {
            let next = first as u32 & NUMBER;
            // SAFETY: as in `add`.
            unsafe {
                let link = pool.links.add(self.first as usize);
                AtomicU32::from_ptr(link).store(next | self.round, Release);
            }
            let ours = (first & !(CHANGE - 1)).wrapping_add(CHANGE) | u64::from(self.last);
            match pool.first.compare_exchange(first, ours, SeqCst, Acquire) {
                Ok(_) => break,
                Err(now) => first = now,
            }
        }
        self.many = 0;
    }
}

const CHANGED_ONCE: u32 = NUMBER + 1;

/// Walks the ring at `slot`, which is none then.
///
/// # Safety
/// As [`release`].
unsafe fn walk(graph: *const u8, slot: *mut u32, lists: *mut u8, any: *mut u8, back: &mut Back) {
    let pool = back.pool;
    // SAFETY: by contract; the title's own places.
    unsafe {
        let node = |number: u32| {
            let at = (number & NUMBER).wrapping_mul(pool.size);
            pool.nodes.add(at as usize).cast::<Node>()
        };
        let stages: *const u8 = read(graph, 0x28);
        let first = (*node(slot.read())).next;
        slot.write(NONE);
        let mut number = first;
        loop {
            let at = node(number);
            let piece = i32::from((*at).piece);
            let stage = i32::from((*at).stage) as u32 as usize;
            let stage: *const u8 = read(stages, stage * STAGE);
            // A stage's pieces are in two tables, the first as long as it says.
            let split = i32::from(read::<u16>(stage, 0x20));
            let (pieces, before) = if split > piece {
                (0x18, 0)
            } else {
                (0x30, split)
            };
            let pieces: *mut u8 = read(stage, pieces);
            let missing = pieces.add((piece - before) as u32 as usize * PIECE + 0x18);
            if AtomicU16::from_ptr(missing.cast()).fetch_sub(1, SeqCst) == 1
                && title::<Ready>(READY)(stage, piece, lists) != 0
            {
                any.write(1);
            }
            let next = (*at).next;
            back.add(number & NUMBER);
            if !pool.pages.is_null() {
                back.give();
                title::<Emptied>(EMPTIED)(pool, at);
            }
            if next == first {
                return;
            }
            number = next;
        }
    }
}

/// Lets go all that waits in the ring at `slot` (`title+0x4e7f170`): what is ready goes in
/// `lists`, and `any` says that there is some.
///
/// # Safety
/// As the title calls its own.
pub(super) unsafe extern "win64" fn release(
    graph: *const u8,
    slot: *mut u32,
    lists: *mut u8,
    any: *mut u8,
) {
    // SAFETY: by contract.
    unsafe {
        let mut back = Back::new();
        walk(graph, slot, lists, any, &mut back);
        back.give();
    }
}

/// The title's lists for what is ready, each with room of its own: where it is, for how many, and
/// that room.
const LISTS: [(usize, u64, usize); 5] = [
    (0x000, 0x78, 0x010),
    (0x3D0, 0x78, 0x3E0),
    (0x458, 0x40, 0x468),
    (0x668, 0x40, 0x678),
    (0x878, 0x40, 0x888),
];

#[repr(C, align(16))]
struct Lists {
    // (The title's begin 8 bytes past a multiple of 16.)
    _before: u64,
    lists: MaybeUninit<[u8; 0xAA0]>,
}

/// Says of the `count` pieces `which` of `stage` that they are done (`title+0x4e7eea0`): what
/// waited for one that nothing else holds is let go, and what is ready then is launched.
///
/// # Safety
/// As the title calls its own.
pub(super) unsafe extern "win64" fn done(
    graph: *const u8,
    stage: u32,
    which: *const u16,
    count: i32,
) {
    let mut own = Lists {
        _before: 0,
        lists: MaybeUninit::uninit(),
    };
    let lists: *mut u8 = own.lists.as_mut_ptr().cast();
    // SAFETY: by contract; the title's own places.
    unsafe {
        for (list, room, own) in LISTS {
            lists.add(list).cast::<u64>().write(room);
            lists.add(list + 8).cast::<*mut u8>().write(lists.add(own));
        }
        let stage = read::<*const u8>(graph, 0x28).add(stage as usize * STAGE);
        let owner: *const u8 = read(read(read(stage, 0), 0xF0), 0x80);
        lists.add(0xA88).cast::<u64>().write(0);
        lists.add(0xA90).cast::<u64>().write(read(owner, 0xB8));
        lists.add(0xA98).write(0);
        let mut any = 0;
        if count > 0 {
            let slots: *mut u8 = read(stage, 0x10);
            let mut back = Back::new();
            for i in 0..count as usize {
                let slot = slots.add(usize::from(which.add(i).read()) * 8);
                if AtomicU8::from_ptr(slot.add(4)).fetch_sub(1, SeqCst) != 1 {
                    continue;
                }
                slot.add(5).write_volatile(0);
                let slot = slot.cast::<u32>();
                if slot.read_volatile() != NONE {
                    walk(graph, slot, lists, &mut any, &mut back);
                }
            }
            back.give();
        }
        if any & 1 != 0 {
            title::<Launch>(LAUNCH)(lists, 0, 7, 4);
        }
        // What outgrew its own room.
        for (list, _, own) in LISTS.into_iter().rev() {
            let room: *mut u8 = read(lists, list + 8);
            if room != lists.add(own) && !room.is_null() {
                title::<Free>(FREE)(room);
            }
        }
    }
}

