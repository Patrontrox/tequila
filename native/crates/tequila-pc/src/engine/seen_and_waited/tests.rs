//! Without the game's program: worlds made up here, and what comes of them worked out the slow way. (Beside the title's own code they were compared by
//! their author.)
use super::super::title_code::image::Image;
use super::*;
use std::sync::Mutex;

/// Who has [`TITLE`].
static ALONE: Mutex<()> = Mutex::new(());

/// Numbers that look random, the same each time.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, most: usize) -> usize {
        (self.next() >> 11) as usize % most
    }
}

/// A jump to `to` at `at`.
fn jump(image: &Image, at: usize, to: usize) {
    let mut code = [0x48, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xE0];
    code[2..10].copy_from_slice(&to.to_le_bytes());
    image.write(at, &code);
}

#[test]
fn other_code_is_left_alone() {
    for group in &GROUPS {
        let image = Image::new(&[]);
        let places = group.functions.iter().map(|f| (f.0.0, f.0.1)).chain(group.beside.iter().map(|k| (k.0, k.1)));
        let places: Vec<_> = places.chain(group.calls.iter().map(|c| (c.0, 5))).collect();
        places.iter().for_each(|&(at, long)| image.write(at, &vec![0x90; long]));
        // SAFETY: memory of the test's own, which nothing runs.
        let why = unsafe { place(image.base, group) }.unwrap_err();
        assert!(why.contains("other code"), "{}: {why}", group.name);
        assert!(places.iter().all(|&(at, long)| image.read(at, long).iter().all(|&b| b == 0x90)), "{}", group.name);
        // And where a page is not even there.
        // SAFETY: the same.
        assert!(unsafe { place(Image::new(&[]).base, group) }.is_err());
    }
}

#[test]
fn a_call_names_what_it_calls() {
    assert_eq!(call(0x1000, 0x2000), [0xE8, 0xFB, 0x0F, 0, 0]);
    assert_eq!(call(0x2000, 0x1000), [0xE8, 0xFB, 0xEF, 0xFF, 0xFF]);
}

#[test]
fn each_has_a_name_of_its_own() {
    for group in &GROUPS {
        assert!(super::super::hot_functions::asked(Some("1"), group.name));
        assert_eq!(GROUPS.iter().filter(|g| super::super::hot_functions::asked(Some(group.name), g.name)).count(), 1);
        assert!(!super::super::hot_functions::asked(Some("buckets,release"), group.name));
    }
}

const STAGE: usize = 0x48;
const NODES: usize = 2048;
const PIECES: usize = 64;
const STAGES: usize = 8;
const SLOTS: usize = 32;

/// What the engine's other functions were asked.
static READY: Mutex<Vec<(usize, i32)>> = Mutex::new(Vec::new());
static LAUNCHED: AtomicUsize = AtomicUsize::new(0);

unsafe extern "win64" fn ready(stage: *const u8, piece: i32, _lists: *mut u8) -> u8 {
    // SAFETY: a stage of the test's.
    READY.lock().unwrap().push((unsafe { read(stage as usize + 0x38) }, piece));
    1
}

unsafe extern "win64" fn launch(_lists: *mut u8, _: u32, _: u32, _: u32) {
    LAUNCHED.fetch_add(1, Relaxed);
}

/// Rings of nodes at slots, each naming a piece of a stage.
struct Work {
    nodes: Vec<[u32; 2]>,
    links: Vec<u32>,
    missing: Vec<[u32; 8]>,
    pool: [u64; 7],
    stages: Vec<[usize; 9]>,
    bodies: Vec<[usize; 32]>,
    graph: [usize; 6],
    slots: Vec<[u32; 2]>,
    rings: Vec<Vec<u32>>,
}

impl Work {
    fn new(dice: &mut Dice) -> Box<Self> {
        let mut work = Box::new(Work {
            nodes: vec![[0; 2]; NODES],
            links: vec![7 << 17; NODES],
            missing: vec![[0; 8]; STAGES * PIECES],
            pool: [0; 7],
            stages: vec![[0; 9]; STAGES],
            bodies: vec![[0; 32]; STAGES],
            graph: [0; 6],
            slots: vec![[0xFFFF, 0x101]; SLOTS],
            rings: vec![],
        });
        let w = &mut *work;
        for stage in 0..STAGES {
            let split = dice.below(PIECES + 1);
            let first = w.missing[stage * PIECES..].as_ptr() as usize;
            let own = w.bodies[stage].as_ptr() as usize;
            let body = &mut w.bodies[stage];
            (body[3], body[4], body[6], body[7]) = (first, split, first + split * 0x20, stage);
            // From here on to what the lists are told, all in itself.
            (body[0xF0 / 8], body[0x80 / 8]) = (own, own);
            w.stages[stage][0] = own;
            w.stages[stage][2] = w.slots.as_ptr() as usize;
        }
        assert_eq!(size_of_val(&w.stages[0]), STAGE);
        w.graph[5] = w.stages.as_ptr() as usize;
        let mut free: Vec<u32> = (0..NODES as u32 - 1).collect();
        (1..free.len()).rev().for_each(|n| free.swap(n, dice.below(n + 1)));
        for slot in 0..SLOTS {
            let ring: Vec<u32> = free.drain(..dice.below(20)).collect();
            for (n, &node) in ring.iter().enumerate() {
                let (stage, piece) = (dice.below(STAGES), dice.below(PIECES));
                w.nodes[node as usize] = [(piece << 16 | stage) as u32, ring[(n + 1) % ring.len()] | 5 << 17];
                w.missing[stage * PIECES + piece][6] += 1;
            }
            // (A slot names the last of its ring.)
            w.slots[slot][0] = ring.last().map_or(0xFFFF, |&n| n | 5 << 17);
            w.rings.push(ring);
        }
        // Some miss one more, which does not come.
        w.missing.iter_mut().for_each(|m| m[6] += dice.below(2) as u32);
        w.pool = [w.nodes.as_ptr() as u64, 8, 1500, 0, 3 << 32 | (NODES as u64 - 1), w.links.as_ptr() as u64, 0];
        work
    }

    /// The nodes that are back, the last first.
    fn back(&self) -> Vec<u32> {
        let mut back = Vec::new();
        let mut node = self.pool[4] as u32 & 0x1_FFFF;
        while node != NODES as u32 - 1 {
            back.push(node);
            assert!(back.len() < NODES, "a ring in the pool");
            node = self.links[node as usize] & 0x1_FFFF;
        }
        back
    }
}

#[test]
fn what_waited_is_let_go_and_every_node_is_back() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let image = Image::new(&[]);
    jump(&image, 0x4E6_A510, ready as *const () as usize);
    jump(&image, 0x5_60B0, launch as *const () as usize);
    TITLE.store(image.base, Relaxed);
    let mut dice = Dice(0x1234_5678_9ABC_DEF1);
    for round in 0..200 {
        let work = Work::new(&mut dice);
        image.write(0x764_9C50, &(work.pool.as_ptr() as usize).to_le_bytes());
        // One by one: what each ring takes from each piece.
        let mut missing: Vec<u32> = work.missing.iter().map(|m| m[6]).collect();
        let mut expected = Vec::new();
        for &node in work.rings.iter().flatten() {
            let which = work.nodes[node as usize][0];
            let (stage, piece) = ((which & 0xFFFF) as usize, (which >> 16) as usize);
            missing[stage * PIECES + piece] -= 1;
            if missing[stage * PIECES + piece] == 0 {
                expected.push((stage, piece as i32));
            }
        }
        READY.lock().unwrap().clear();
        LAUNCHED.store(0, Relaxed);
        let graph = work.graph.as_ptr().cast();
        // SAFETY: all of it is the test's.
        unsafe {
            if round % 2 == 0 {
                let which: Vec<u16> = (0..SLOTS as u16).collect();
                stages::done(graph, 3, which.as_ptr(), SLOTS as i32);
                assert_eq!(LAUNCHED.load(Relaxed), usize::from(!expected.is_empty()));
            } else {
                let (mut lists, mut any) = ([0u64; 0x160], 0);
                for slot in (0..SLOTS).filter(|&n| !work.rings[n].is_empty()) {
                    stages::release(graph, work.slots[slot].as_ptr().cast_mut(), lists.as_mut_ptr().cast(), &mut any);
                }
                assert_eq!(any == 1, !expected.is_empty());
            }
        }
        // (Read anew: they were written through pointers.)
        let work = std::hint::black_box(work);
        assert_eq!(*READY.lock().unwrap(), expected, "{round}");
        assert!(work.missing.iter().map(|m| m[6]).eq(missing), "{round}");
        let nodes: Vec<u32> = work.rings.iter().flatten().copied().collect();
        assert_eq!(work.back(), nodes.iter().rev().copied().collect::<Vec<_>>(), "{round}");
        assert_eq!(work.pool[2] as usize, 1500 - nodes.len());
        assert!(nodes.iter().all(|&n| work.links[n as usize] >> 17 == 8), "each was given back once more");
        assert!(work.slots.iter().all(|s| s[0] == 0xFFFF));
    }
}

#[repr(C, align(32))]
#[derive(Clone)]
struct Grid([u8; 0x100]);

impl Grid {
    fn put<const N: usize>(&mut self, at: usize, values: [f32; N]) {
        values.iter().enumerate().for_each(|(n, v)| self.0[at + n * 4..][..4].copy_from_slice(&v.to_le_bytes()));
    }
}

/// Where a grid has things is what its bits say, and a ball around all of it touches some.
#[test]
fn a_grid_goes_as_far_as_its_bits() {
    if !usable() {
        return;
    }
    let mut dice = Dice(77);
    let mut shape = Grid([0; 0x100]).0.to_vec();
    shape.resize(0x400, 0);
    let shape: Vec<u128> = shape.chunks(16).map(|c| u128::from_le_bytes(c.try_into().unwrap())).collect();
    let mut shape = shape;
    // A view that sees all: from far above to far below, and one edge on either side.
    let quad = |v: [f32; 4]| v.iter().rev().fold(0u128, |all, f| all << 32 | u128::from(f.to_bits()));
    shape[0] = quad([-1e6, -1e6, 1e6, 1e6]);
    shape[1] = quad([-1e6, -1e6, -1e6, 1e6]);
    shape[9] = 1;
    shape[10] = quad([1e6, -1e6, 1e6, 1e6]);
    shape[18] = 1;
    for _ in 0..2000 {
        let width = [16usize, 32, 64][dice.below(3)];
        let (columns, lines) = (1 + dice.below(width), 1 + dice.below((1024 / width).min(64)));
        let mut grid = Grid([0; 0x100]);
        let mut has = Vec::new();
        for _ in 0..dice.below(12) {
            let (x, y) = (dice.below(columns), dice.below(lines));
            has.push((x as f32, y as f32));
            let bit = y * width + x;
            grid.0[bit / 8] |= 1 << (bit % 8);
        }
        grid.put(0x80, [10.0, 20.0, 3.0, 0.0, 2.0, 2.0, 4.0, 2.0]);
        (grid.0[0xA0], grid.0[0xA1], grid.0[0xA2]) = (columns as u8, lines as u8, width as u8);
        grid.put(0xA4, [0.5, 7.0]);
        let least = |of: fn(&(f32, f32)) -> f32| has.iter().map(of).fold(f32::MAX, f32::min);
        let most = |of: fn(&(f32, f32)) -> f32| has.iter().map(of).fold(f32::MIN, f32::max);
        let at = grid.0.as_ptr() as usize;
        // SAFETY: a grid and a view as the engine's; the processor was asked.
        unsafe {
            let found = grids::bounds(at, shape.as_ptr() as usize).expect("all of it is seen");
            let found: [[f32; 4]; 2] = std::mem::transmute(found);
            if has.is_empty() {
                assert_eq!((found[0][0], found[1][0]), (f32::MAX, f32::MIN));
            } else {
                assert_eq!(found[0][..3], [10.0 + 2.0 * least(|p| p.0), 20.0 + 2.0 * least(|p| p.1), 3.0]);
                assert_eq!(found[1][..3], [12.0 + 2.0 * most(|p| p.0), 22.0 + 2.0 * most(|p| p.1), 7.0]);
            }
            assert_eq!(grids::covers(at, &_mm_setr_ps(10.0, 20.0, 3.0, 1000.0)), !has.is_empty());
            // (From there on the engine's own look is asked.)
            assert!(!grids::covers(at, &_mm_setr_ps(1e4, 20.0, 3.0, 100.0)));
        }
    }
}

unsafe extern "win64" fn options() -> usize {
    static OPTIONS: [u32; 0x80] = [0; 0x80];
    OPTIONS.as_ptr() as usize
}

/// Who is seen has the marks of the views that see it, and no one beside it has.
#[test]
fn what_is_seen_is_marked_by_who_sees_it() {
    if !usable() {
        return;
    }
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let image = Image::new(&[]);
    jump(&image, 0x4F2_B4A0, options as *const () as usize);
    // All that is read of the engine's: nought where nothing else is said.
    for (at, long) in [(0x68B_9D64, 4), (0x765_F610, 8), (0x76D_5420, 0x180), (0x8FD_C4E0, 16), (0x98D_7810, 16), (0x98E_6410, 32)] {
        image.write(at, &vec![0; long]);
    }
    for (at, long) in [(0x9F1_60C0, 64), (0x9F3_6100, 0x60), (0xA21_0D10, 4), (0xA94_BBB0, 0x200), (0xAB7_5FB0, 256), (0xABB_E7C0, 128)] {
        image.write(at, &vec![0; long]);
    }
    let (main, lit, rest) = (1u64 << 3, 1u64 << 9, 1u64 << 20);
    image.write(0x8FD_C4E0, &main.to_le_bytes());
    image.write(0x98E_6418, &lit.to_le_bytes());
    image.write(0x8FD_C4E8, &rest.to_le_bytes());
    TITLE.store(image.base, Relaxed);
    let mut dice = Dice(9);
    for size in [0x100usize, 0x140, 0x1C0] {
        const THINGS: usize = 700;
        let mut things = vec![0u64; THINGS * size / 8];
        let first = things.as_mut_ptr() as usize;
        (0..THINGS).for_each(|n| things[(n * size + 0x90) / 8] = 0x40 << 32);
        let pool = [first, size, 0, 0, 0, 0];
        let marks = vec![0u32; THINGS / 8 + 1];
        image.write(0xABB_E7C0, &(pool.as_ptr() as usize).to_le_bytes());
        image.write(0xAB7_5FB0, &(marks.as_ptr() as usize).to_le_bytes());
        let mut expected = marks.clone();
        let mut lines: Vec<Line> = (0..500)
            .map(|_| {
                let n = dice.below(THINGS);
                let [by_main, by_lit, by_rest, live] = [(); 4].map(|()| dice.below(2) as u64);
                if live == 1 {
                    expected[n / 8] |= (8 | by_main | by_lit << 1 | by_rest << 2) as u32 * (1 << (n % 8 * 4));
                }
                let views = (by_main * main | by_lit * lit | by_rest * rest) << 8 | 0x5A;
                Line { object: first + n * size, distance: 1.0, flags: live as u32, views, kind: 1 << 2 }
            })
            .collect();
        // SAFETY: things and places of the test's own; the processor was asked.
        unsafe { emitted(lines.as_mut_ptr(), lines.len() as u32) };
        let (marks, things) = std::hint::black_box((marks, things));
        assert_eq!(marks, expected, "{size:#x}");
        for (n, thing) in things.chunks(size / 8).enumerate() {
            let seen = expected[n / 8] >> (n % 8 * 4) & 8 != 0;
            assert_eq!(thing[0x90 / 8], if seen { 0x5A } else { 0x40 << 32 }, "how far it has faded in, and that it was let go");
        }
    }
}
