//! More places where the engine reads through nothing, or stops itself, and goes on with an answer it has itself for "there is none".
//!
//! Most are a lookup whose answer is tested everywhere but at one place, or an object that another thread takes away between the question and the use. On
//! the console the threads keep other times. As in [`super::missing_items`] nothing is done before the fault itself: the exception handler finds the place
//! in [`PLACES`], compares the engine's code as it stands, the register that holds nothing and the address read, and changes registers alone. Anything else
//! stays a crash, and so does a place that comes back without the engine getting on.
//!
//! What is not here because it is prevented before it happens: the kind of a streamed object ([`super::super::kind_lookup`]), the bounds of a room
//! ([`super::super::interior_bounds`]), the way into a junction ([`super::super::junctionguard`]), legs, pairs of fast bodies and halves (beside this file).
//!
//! From Mandy (`crates/leonida-loader/src/title_faults.rs`, by underlight3d and OreoFR, GPL-3.0-or-later): the finding, the places, the lengths and hashes
//! of the code around them and what each answer means.
use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use super::super::image;
use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, EXCEPTION_BREAKPOINT};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, CONTEXT, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, EXCEPTION_RECORD,
};

/// `LARP_GONE_THINGS_GUARD=0`: the game ends where the engine reads something that is gone, or where one of its small sets is full, as before.
pub(super) const SWITCH: &str = "LARP_GONE_THINGS_GUARD";
pub(super) const HOW_MANY: usize = PLACES.len();

/// The program at `base`, and a bit for each place whose code is the one known.
static GUARDED: OnceLock<(usize, u64)> = OnceLock::new();
static COUNTS: [AtomicU64; PLACES.len()] = [const { AtomicU64::new(0) }; PLACES.len()];
/// What the log has said of them.
static SAID: AtomicU64 = AtomicU64::new(0);

fn number<const N: usize>(address: u64) -> Option<[u8; N]> {
    let mut bytes = [0; N];
    image::read(address as usize, &mut bytes).then_some(bytes)
}

type Register = fn(&mut CONTEXT) -> &mut u64;

fn rax(ctx: &mut CONTEXT) -> &mut u64 {
    &mut ctx.Rax
}

fn rcx(ctx: &mut CONTEXT) -> &mut u64 {
    &mut ctx.Rcx
}

fn rdx(ctx: &mut CONTEXT) -> &mut u64 {
    &mut ctx.Rdx
}

fn rdi(ctx: &mut CONTEXT) -> &mut u64 {
    &mut ctx.Rdi
}

fn r8(ctx: &mut CONTEXT) -> &mut u64 {
    &mut ctx.R8
}

fn r12(ctx: &mut CONTEXT) -> &mut u64 {
    &mut ctx.R12
}

fn r14(ctx: &mut CONTEXT) -> &mut u64 {
    &mut ctx.R14
}

/// What is wrong at a place.
enum Fault {
    /// A read through `register`, which holds `holds` (what the engine made of nothing), at `field` behind it.
    Reads { register: Register, holds: u64, field: u64 },
    /// The same where the register may hold either of these.
    ReadsEither { register: Register, holds: [u64; 2], field: u64 },
    /// The same with nothing in the register, and only where this is so.
    ReadsWhere { register: Register, field: u64, so: fn(&CONTEXT) -> bool },
    /// A read somewhere behind this register, which holds nothing.
    ReadsFrom(Register),
    /// The call of an object's second function (`[rax + 8]`), where `rax` is no table of the engine's.
    NoTable,
    /// A stop of the engine's own (`int3`).
    Stop,
}

/// Bytes read in the place of an object that is not there, on a boundary any of the engine's reads can ask for.
#[repr(C, align(64))]
struct Bytes([f32; 0x180 / 4]);

static ZEROS: Bytes = Bytes([0.; 0x180 / 4]);

/// The part with a vehicle's items as the engine makes it new, before it fills it in from the vehicle's model: memory set to 0,
/// and then what +0x32fc90 writes (the list at 0x320) and, called by it, +0xb9850 and +0xb98f0 (the rest). Of that, what the
/// engine reads where it gets this one ([`Answer::AsNew`]), and 0 for the rest.
#[repr(C, align(64))]
struct Items([u32; 0x330 / 4]);
static NEW_ITEMS: Items = {
    let mut items = [0; 0x330 / 4];
    items[0x64 / 4] = u32::MAX; // none of the looks its model has
    items[0x1a4 / 4] = 1000_f32.to_bits();
    Items(items)
};

/// How the engine goes on.
enum Answer {
    /// At this place, `eax` with this in it where the engine reads one there.
    At(usize, Option<u32>),
    /// With the same read, of [`ZEROS`]: the register then holds their address.
    Zeros,
    /// With the same read, in [`NEW_ITEMS`]: as far into them as the register is behind nothing.
    AsNew,
    /// At this place, once the caller of the search for a name in a full set has been told that the name is not new.
    NameLeftOut(usize),
}

/// Code of the engine's: how long, and its FNV-1a.
struct Code(usize, u64);

struct Place {
    /// The instruction that faults.
    at: usize,
    fault: Fault,
    answer: Answer,
    /// The code around the fault and where the engine goes on.
    code: &'static [(usize, Code)],
    /// What happened, for the log.
    what: &'static str,
}

const fn reads(register: Register, field: u64) -> Fault {
    Fault::Reads { register, holds: 0, field }
}

/// A read of that part as a vehicle's look is made and kept up, through a register that is `holds` behind where it would be.
const fn look(at: usize, register: Register, holds: u64, field: u64, code: &'static [(usize, Code)]) -> Place {
    let what = "a vehicle had not the part with its items as its look was asked for: as with a new one";
    Place { at, fault: Fault::Reads { register, holds, field }, answer: Answer::AsNew, code, what }
}

/// A read of what is asked how fast it moves at a point: of an object of zeros the engine says that it stands still.
const fn still(at: usize, field: u64, code: &'static [(usize, Code)]) -> Place {
    let what = "what was asked how fast it moves, as the ground under a wheel is, was gone: it stands still";
    Place { at, fault: reads(r14, field), answer: Answer::Zeros, code, what }
}

/// Whether the parent in `rsi` has room for the object in `rdi` from its first matrix on: for this one frame its parts
/// then stand in a neighbour's place.
fn parent_has_room(ctx: &CONTEXT) -> bool {
    let room = |field: u64| number(ctx.Rsi + field).map(u32::from_le_bytes);
    if number(ctx.Rdi + 0x30) != Some([0xc_u8]) {
        return room(0x358).is_some_and(|room| room != 0);
    }
    let parts = number(ctx.Rdi + 0x110).map(u64::from_le_bytes).filter(|&parts| parts != 0);
    let count = parts.and_then(|parts| number(parts + 0x98)).map(u16::from_le_bytes);
    count.zip(room(0x364)).is_some_and(|(count, room)| u32::from(count) <= room)
}

const fn no_slot(at: usize, field: u64, code: &'static [(usize, Code)]) -> Place {
    Place {
        at,
        fault: Fault::ReadsWhere { register: r12, field, so: parent_has_room },
        answer: Answer::Zeros,
        code,
        what: "an object had no slot in its parent this frame: the first one",
    }
}

static PLACES: [Place; 22] = [
    // How fast something moves at a point, which a vehicle asks of the ground under each wheel. It looks the ground up several times and tests all but the
    // last look ([`super::super::wheelguard`]), and another thread may let the ground go later still. An object of zeros is fixed to nothing, is no part of
    // another and has no body: the engine then answers 0 by its own way, as for ground that does not move, and gives back the lock it took right before the
    // first of the two reads. The second is the first one's for a thread that had the lock already. (Mandy `a626b627b`, by way of Shiraz `e6ba71bc`.)
    still(
        0x26_ea7a,
        0x38,
        &[
            (0x26_ea77, Code(16, 0x61b5_f8c4_0dd4_8f6a)),
            (0x26_e903, Code(21, 0xcef6_a12f_bbe9_7a73)),
            (0x26_e9f8, Code(20, 0x3ad2_e482_bec7_8bb8)),
            (0x26_ebd2, Code(18, 0xb7e6_50ec_7503_9344)),
        ],
    ),
    still(
        0x26_e903,
        0x156,
        &[
            (0x26_e903, Code(21, 0xcef6_a12f_bbe9_7a73)),
            (0x26_e9f8, Code(20, 0x3ad2_e482_bec7_8bb8)),
            (0x26_ebd2, Code(18, 0xb7e6_50ec_7503_9344)),
        ],
    ),
    // Two questions in a row for a part of an object: the engine looks whether there is one the first time alone, and the second time it was gone. (Mandy,
    // by way of Shiraz `21c180e3`.)
    Place {
        at: 0x19b_b7f5,
        fault: reads(rax, 0x9c),
        answer: Answer::At(0x19b_b7d1, None),
        code: &[(0x19b_b7c0, Code(59, 0x2ada_cffd_df3a_69d0))],
        what: "a part of an object went between two looks at it: as if it had none",
    },
    // What an object has of its own in one of the engine's tables. Nearly all who ask look at the answer, which may be nothing; who asks for an object
    // found by its number may come with none. (Mandy, `5d09aae8b`.)
    Place {
        at: 0x501_ee55,
        fault: reads(rcx, 0x58c),
        answer: Answer::At(0x501_ef2c, None),
        code: &[
            (0x501_ee50, Code(34, 0xbe29_c39d_6e0f_a50f)),
            (0x501_ef2c, Code(7, 0x820e_18a3_67db_85cf)),
            (0x501_eeae, Code(6, 0xad76_53aa_e1c4_d663)),
        ],
        what: "an object that was not there was asked for what it has in a table: nothing",
    },
    // The ground under a character: the list of what the character touches is gone while its count is not yet 0. The
    // three searches in it answer as for a character that touches nothing.
    Place {
        at: 0x33a_e9a0,
        fault: reads(rcx, 0x8),
        answer: Answer::At(0x33a_e9d9, Some(0)),
        code: &[
            (0x33a_e999, Code(13, 0x0b10_2c3a_6d1e_63f9)),
            (0x33a_e9d3, Code(18, 0xe187_0399_b519_cbe2)),
        ],
        what: "a character's list of contacts was gone while its count was not: no ground",
    },
    Place {
        at: 0x33a_e356,
        fault: reads(rcx, 0x8),
        answer: Answer::At(0x33a_e309, Some(0)),
        code: &[
            (0x33a_e34f, Code(13, 0x0b10_2c3a_6d1e_63f9)),
            (0x33a_e304, Code(9, 0xe4c8_61e2_cf55_d2f1)),
        ],
        what: "a character's list of contacts was gone while its count was not: no ground",
    },
    Place {
        at: 0x33a_db05,
        fault: reads(rax, 0x30),
        answer: Answer::At(0x33a_dee9, None),
        code: &[
            (0x33a_daf5, Code(22, 0xbcf2_3255_4b55_43e0)),
            (0x33a_dee9, Code(11, 0x0949_e920_3832_50a2)),
        ],
        what: "a character's list of contacts was gone while its count was not: the first, as in an empty list",
    },
    // A queued job whose object was destroyed before its turn: its table of functions is no table. The engine has a kind
    // of object it does not call there either; this one goes the same way.
    Place {
        at: 0x27_efbe,
        fault: Fault::NoTable,
        answer: Answer::At(0x27_efc1, None),
        code: &[
            (0x27_efb1, Code(16, 0x500a_6b05_a3e9_1f2e)),
            (0x27_efc1, Code(11, 0x1f5b_4365_6c8f_5b4c)),
        ],
        what: "a queued job's object was destroyed before its turn: the job is left out",
    },
    // Stops of the engine's own (`int3`), after which it goes on by itself where a debugger lets it.
    //
    // The world's paths for walkers are emptied while a piece of them is still loading or in use: the piece stays, as in
    // the two stores beside it, which look before they ask.
    Place {
        at: 0x1bb_686b,
        fault: Fault::Stop,
        answer: Answer::At(0x1bb_686c, None),
        code: &[
            (0x1bb_685e, Code(14, 0xbdce_55a8_7cff_f5c7)),
            (0x1bb_686c, Code(8, 0x6997_7fa9_61b8_61cf)),
        ],
        what: "a piece of the walkers' paths was still in use as they were emptied: it stays",
    },
    // A pool of the scripts' objects is taken down with some left in it. The engine has cleared the pool's marks right
    // before it stops, and takes the pool down right after.
    Place {
        at: 0x3dd_e8ad,
        fault: Fault::Stop,
        answer: Answer::At(0x3dd_e8ae, None),
        code: &[(0x3dd_e89c, Code(21, 0xc232_114e_57b0_9405))],
        what: "a pool of the scripts' objects still had some as the session ended: taken down all the same",
    },
    // The table of what a frame draws, looked in before it is made: no table, so nothing is found. (Where the table is there and the
    // entry is not, `view_guard` has the search end.)
    Place {
        at: 0x50e_b81a,
        fault: Fault::ReadsFrom(rdx),
        answer: Answer::At(0x50e_b910, None),
        code: &[
            (0x50e_b80f, Code(27, 0xe6b4_cc97_ae96_7ce1)),
            (0x50e_b910, Code(17, 0xa8cb_c5f5_ec1e_4f4e)),
        ],
        what: "the table of what the frame draws was not made yet: nothing found",
    },
    // Each frame one job notes the slot of every object in its parent's matrices, and later jobs look it up. The engine
    // reads it unchecked for an object that is not in the list.
    no_slot(0x4f1_3bad, 4, &[(0x4f1_3b91, Code(34, 0x1798_756d_67d2_e669))]),
    no_slot(0x4f1_4120, 6, &[(0x4f1_4116, Code(16, 0xe873_8a17_9c3b_8d94))]),
    // A small set of names is full (27): the engine stops. Its callers go on to their next name if this one is not new.
    Place {
        at: 0x2b2_258f,
        fault: Fault::Stop,
        answer: Answer::NameLeftOut(0x2b2_26f6),
        code: &[(0x2b2_258f, Code(12, 0x6752_85fa_4bcc_cdfc)), (0x2b2_26f6, Code(13, 0x26d5_d98e_3dcc_2cd5))],
        what: "a set of names was full: the name is left out",
    },
    // The scripts' collector marks what is still in use. An object whose first word is empty, or has nothing but the mark (2) for which the function
    // leaves by its other way, has no kind to look up: it leaves here too.
    Place {
        at: 0x6e_03db,
        fault: Fault::ReadsEither { register: rax, holds: [0, 2], field: 8 },
        answer: Answer::At(0x6e_039a, None),
        code: &[
            (0x6e_03db, Code(4, 0xcabe_17da_68a2_95a4)),
            (0x6e_039a, Code(17, 0xd3ea_d9d8_62df_e0a1)),
        ],
        what: "the scripts' collector met an object without a kind: passed over",
    },
    // What an object hangs on, and that on another: as one of them moves or goes, the engine goes up to the last. It asks
    // that one's object whether it counts without a look whether there still is one. With 0 the way up ends at it, and
    // nothing there is touched; what comes after does look.
    Place {
        at: 0x73_6546,
        fault: reads(rax, 0x1a),
        answer: Answer::Zeros,
        code: &[(0x73_6546, Code(4, 0x33f9_682b_7065_05d9))],
        what: "the last of the things that hang on each other had lost its object: the way up ends there",
    },
    // A thread shares its work on moving bodies with others, and its own part can end the sharing and take away what is shared before one of them has
    // begun. That one leaves as the engine has it leave who comes when the work is over, and takes back what it had counted until here.
    Place {
        at: 0x4ba_e4fb,
        fault: reads(rdi, 0x170),
        answer: Answer::At(0x4ba_e5ff, None),
        code: &[
            (0x4ba_e4fb, Code(6, 0xaca6_f1d6_93cf_154c)),
            (0x4ba_e5ff, Code(6, 0x9397_ec04_b950_36fa)),
        ],
        what: "a thread came to help with moving bodies when that work was over and gone: it leaves again",
    },
    // The look of a vehicle without the part that has its items ([`super::missing_items`]). No report names these four. The first two follow on the dirt, where
    // the engine makes its look right after its dirt; the last two read the part as the engine keeps the look up, and whether it does that for such a
    // vehicle is not known. As the look is made the engine takes some numbers of the part over, and leaves that out where it has no vehicle at all: so
    // it does here, and what was there before stays. The others find the part as the engine makes it new: nothing named in it, none of its model's
    // looks, an empty list. The third goes on through the register to the function called next, which leaves at once for "none". (0 for the dirt
    // is what a new part has there, too.) Other reads of the part stay a crash, as +0x37d850, +0x1f7f95d, +0x967b01 and +0x967c5c.
    Place {
        at: 0x82_d167,
        fault: Fault::Reads { register: rdx, holds: 0x10, field: 0x54 },
        answer: Answer::At(0x82_d215, None),
        code: &[(0x82_d160, Code(10, 0x3c01_2317_8c5c_e6a5)), (0x82_d215, Code(12, 0x865e_42be_bd9c_4dcf))],
        what: "a vehicle had not the part with its items as its look was made: as it was before",
    },
    look(0x374_bb68, rdi, 0x10, 0x10, &[(0x374_bb63, Code(14, 0x546d_5a6d_b2c1_37e0))]),
    look(0x1d_b5c5, rcx, 0x60, 0x144, &[(0x1d_b5c0, Code(19, 0xe7d5_c515_048c_7cd4))]),
    look(0x4e6_80f7, rax, 0, 0x324, &[(0x4e6_80f2, Code(18, 0xee10_3957_43aa_17fe))]),
    // A walk over the parts of an object. The engine looks whether a part is there for its first question and then reads what the part belongs to all the same.
    // Met right after a teleport out of a fight. It goes on to the next part, as where the part belongs to nothing.
    Place {
        at: 0xf4_e711,
        fault: reads(rax, 0x58),
        answer: Answer::At(0xf4_e887, None),
        code: &[
            (0xf4_e6ed, Code(39, 0x8082_ea3b_1b2b_cc2f)),
            (0xf4_e887, Code(11, 0x807d_ae4b_6e30_63a6)),
        ],
        what: "a part of an object was gone as the engine went through them: the next one",
    },
];

/// Whether `code` is at `at` now. No use of the heap.
fn stands(at: usize, code: &Code) -> bool {
    let mut found = [0u8; 64];
    found.get_mut(..code.0).is_some_and(|found| image::read(at, found) && super::missing_items::fnv1a(found) == code.1)
}

/// Whether a read, at `address` where that is known, is what failed.
fn read_failed(fault: &EXCEPTION_RECORD, address: Option<usize>) -> bool {
    fault.ExceptionCode == EXCEPTION_ACCESS_VIOLATION
        && fault.NumberParameters == 2
        && fault.ExceptionInformation[0] == 0
        && address.is_none_or(|address| fault.ExceptionInformation[1] == address)
}

/// Whether `fault` is what is wrong at a place of the image at `base`.
fn is_the_fault(kind: &Fault, base: usize, fault: &EXCEPTION_RECORD, ctx: &mut CONTEXT) -> bool {
    match *kind {
        Fault::Reads { register, holds, field } => {
            read_failed(fault, Some((holds + field) as usize)) && *register(ctx) == holds
        }
        Fault::ReadsEither { register, holds, field } => {
            let holds_now = *register(ctx);
            holds.contains(&holds_now) && read_failed(fault, Some((holds_now + field) as usize))
        }
        Fault::ReadsWhere { register, field, so } => {
            read_failed(fault, Some(field as usize)) && *register(ctx) == 0 && so(ctx)
        }
        Fault::ReadsFrom(register) => read_failed(fault, None) && *register(ctx) == 0,
        // (An address no pointer can have is told as the last one.)
        Fault::NoTable => {
            let slot = ctx.Rax.wrapping_add(8) as usize;
            (read_failed(fault, Some(slot)) || read_failed(fault, Some(usize::MAX)))
                && (ctx.Rax as usize).wrapping_sub(base) >= image::BYTES
        }
        Fault::Stop => fault.ExceptionCode == EXCEPTION_BREAKPOINT,
    }
}

/// Has `ctx` go on with `place`'s answer, if the fault is the one it is for.
fn answer(
    place: &Place,
    base: usize,
    fault: &EXCEPTION_RECORD,
    ctx: &mut CONTEXT,
    stands: impl Fn(usize, &Code) -> bool,
) -> bool {
    // (After a stop the system may say either end of it for where the thread is.)
    let there = fault.ExceptionFlags == 0
        && (fault.ExceptionCode == EXCEPTION_BREAKPOINT || fault.ExceptionAddress as usize == ctx.Rip as usize);
    if !there
        || !is_the_fault(&place.fault, base, fault, ctx)
        || !place.code.iter().all(|(at, code)| stands(base + at, code))
    {
        return false;
    }
    match place.answer {
        Answer::At(at, value) => {
            if let Some(value) = value {
                ctx.Rax = value.into();
            }
            ctx.Rip = (base + at) as u64;
        }
        Answer::Zeros => {
            let (Fault::Reads { register, .. } | Fault::ReadsWhere { register, .. }) = place.fault else { return false };
            *register(ctx) = ZEROS.0.as_ptr() as u64;
        }
        Answer::AsNew => {
            let Fault::Reads { register, holds, .. } = place.fault else { return false };
            *register(ctx) = &raw const NEW_ITEMS as u64 + holds;
        }
        // `rax` is where the answer goes, `rdx` the set's count of groups of 16 and `r9` the first of them.
        Answer::NameLeftOut(then) => {
            const SAID: usize = 17;
            if number::<SAID>(ctx.Rax).is_none() {
                return false;
            }
            let end = (ctx.Rdx as u32).wrapping_mul(16).to_le_bytes();
            let mut said = [0u8; SAID];
            said[..8].copy_from_slice(&ctx.R9.to_le_bytes());
            said[8..12].copy_from_slice(&end);
            said[12..16].copy_from_slice(&end);
            // SAFETY: the engine's own place for it on this thread's stack, there a moment ago, which its next instructions fill in.
            unsafe { std::ptr::copy_nonoverlapping(said.as_ptr(), ctx.Rax as *mut u8, SAID) };
            ctx.Rip = (base + then) as u64;
        }
    }
    true
}

/// More answers for one place of one thread within [`TIGHT`] are a loop that does not get on. A walk over the objects
/// around the player asks some hundreds of times in a frame.
const MOST: u32 = 4096;
const TIGHT: Duration = Duration::from_millis(100);

thread_local! {
    // (Plain data: nothing is run for it as a thread ends.) The place, since when, and how often.
    static REPEAT: Cell<(usize, Option<Instant>, u32)> = const { Cell::new((0, None, 0)) };
}

/// Counts an answer for `place` on this thread: false once it repeats without the engine getting on.
pub(crate) fn gets_on(place: usize, now: Instant) -> bool {
    REPEAT
        .try_with(|repeat| {
            let (last, since, times) = repeat.get();
            let again = last == place && since.is_some_and(|since| now.saturating_duration_since(since) < TIGHT);
            let (since, times) = if again { (since, times + 1) } else { (Some(now), 1) };
            repeat.set((place, since, times));
            times <= MOST
        })
        .unwrap_or(false)
}

unsafe extern "system" fn handler(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: the system passes the exception being dispatched and its context.
    let (fault, ctx) = unsafe { (&*(*info).ExceptionRecord, &mut *(*info).ContextRecord) };
    let Some(&(base, known)) = GUARDED.get() else { return EXCEPTION_CONTINUE_SEARCH };
    let at = (fault.ExceptionAddress as usize).wrapping_sub(base);
    let Some(i) = PLACES.iter().position(|place| place.at == at).filter(|i| known >> i & 1 != 0) else { return EXCEPTION_CONTINUE_SEARCH };
    let before = *ctx;
    if !answer(&PLACES[i], base, fault, ctx, stands) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if !gets_on(i, Instant::now()) {
        *ctx = before;
        return EXCEPTION_CONTINUE_SEARCH;
    }
    // (No line from here: whoever faulted may hold the log.)
    COUNTS[i].fetch_add(1, Relaxed);
    EXCEPTION_CONTINUE_EXECUTION
}

/// Guards the places that are as known, and says how many.
///
/// # Safety
/// The program of this build is mapped at `base`, for good, and nothing of it runs yet.
pub(super) unsafe fn install(base: usize) -> usize {
    let known = PLACES.iter().enumerate().filter(|(_, p)| p.code.iter().all(|(at, code)| stands(base + at, code))).fold(0, |bits, (i, _)| bits | 1 << i);
    if known != 0 && GUARDED.set((base, known)).is_ok() {
        // SAFETY: a function that stays, and acts on the faults of these places alone.
        unsafe { AddVectoredExceptionHandler(1, Some(handler)) };
    }
    known.count_ones() as usize
}

/// For the log, when there were more: what happened, and how often by now.
pub(super) fn line() -> Option<String> {
    let counts = COUNTS.each_ref().map(|n| n.load(Relaxed));
    let all = counts.iter().sum();
    if SAID.swap(all, Relaxed) == all {
        return None;
    }
    let what: Vec<_> = PLACES.iter().zip(counts).filter(|(_, n)| *n != 0).map(|(p, n)| format!("{} (+{:#x}, {n} times)", p.what, p.at)).collect();
    Some(format!("where it would have been a crash the game went on: {}", what.join("; ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE_AT: usize = 0x1_8000_0000;

    fn place(at: usize) -> &'static Place {
        PLACES.iter().find(|place| place.at == at).expect("a place of the table")
    }

    /// The fault `place` is for, with every other register at a value of its own.
    fn faulting(place: &Place) -> (EXCEPTION_RECORD, CONTEXT) {
        // SAFETY: numbers, pointers and arrays of bytes.
        let (mut fault, mut ctx): (EXCEPTION_RECORD, CONTEXT) = unsafe { std::mem::zeroed() };
        (ctx.Rax, ctx.Rcx, ctx.Rdx, ctx.R8) = (0x7777, 0x7777, 0x7777, 0x7777);
        ctx.Rip = (BASE_AT + place.at) as u64;
        fault.ExceptionAddress = ctx.Rip as *mut _;
        (fault.ExceptionCode, fault.NumberParameters) = (EXCEPTION_ACCESS_VIOLATION, 2);
        match place.fault {
            Fault::Reads { register, holds, field } => {
                *register(&mut ctx) = holds;
                fault.ExceptionInformation[1] = (holds + field) as usize;
            }
            Fault::ReadsEither { register, holds, field } => {
                *register(&mut ctx) = holds[0];
                fault.ExceptionInformation[1] = (holds[0] + field) as usize;
            }
            Fault::ReadsWhere { register, field, .. } => {
                *register(&mut ctx) = 0;
                fault.ExceptionInformation[1] = field as usize;
            }
            Fault::ReadsFrom(register) => *register(&mut ctx) = 0,
            Fault::NoTable => (ctx.Rax, fault.ExceptionInformation[1]) = (0, 8),
            Fault::Stop => (fault.ExceptionCode, fault.NumberParameters) = (EXCEPTION_BREAKPOINT, 1),
        }
        (fault, ctx)
    }

    fn there(_: usize, _: &Code) -> bool {
        true
    }

    /// Where the title goes on after the fault of the place at `at`, and what `rax` then is.
    fn goes_on(at: usize) -> (usize, u64) {
        let (fault, mut ctx) = faulting(place(at));
        assert!(answer(place(at), BASE_AT, &fault, &mut ctx, there), "{at:#x}");
        (ctx.Rip as usize - BASE_AT, ctx.Rax)
    }

    /// The end of what hangs on each other without its object: the bit the engine asks for is not set.
    #[test]
    fn the_last_of_a_chain_without_its_object_ends_it() {
        let (at, record) = goes_on(0x73_6546);
        assert_eq!(at, 0x73_6546, "the same read again");
        // SAFETY: the bytes the register now holds the address of.
        assert_eq!(unsafe { *((record + 0x1a) as *const u8) } & 0x20, 0);
    }

    /// What is gone stands still, by the same read of an object that has no more than zeros as far as the engine reads one.
    #[test]
    fn what_is_gone_stands_still() {
        for (at, field) in [(0x26_ea7a, 0x38), (0x26_e903, 0x156)] {
            let asked = |holds: u64, address: u64, stands: fn(usize, &Code) -> bool| {
                let (mut fault, mut ctx) = faulting(place(at));
                (ctx.R14, fault.ExceptionInformation[1]) = (holds, address as usize);
                let goes = answer(place(at), BASE_AT, &fault, &mut ctx, stands);
                assert_eq!(ctx.Rip, (BASE_AT + at) as u64, "the same read again, or none");
                assert_eq!(ctx.R14, if goes { ZEROS.0.as_ptr() as u64 } else { holds });
                goes
            };
            assert!(asked(0, field, there), "{at:#x}");
            assert!(!asked(0, field + 8, there) && !asked(0x7777, 0x7777 + field, there), "{at:#x}: another read");
            assert!(!asked(0, field, |_, _| false), "{at:#x}: other code");
        }
        assert!(size_of::<Bytes>() > 0x156 && ZEROS.0.iter().all(|number| number.to_bits() == 0));
        assert_eq!(goes_on(0x19b_b7f5), (0x19b_b7d1, 0), "a part that went between two looks");
    }

    /// A vehicle without the part with its items, as its look is made and kept up: once the engine leaves by the end it has, and
    /// then it reads the part as it would be new. Behind another number, or in other code, it is another fault.
    #[test]
    fn a_vehicle_without_its_items_looks_as_with_new_ones() {
        let new = &raw const NEW_ITEMS as u64;
        for (at, register, holds, field, goes) in [
            (0x82_d167, rdx as Register, 0x10, 0x54, None),
            (0x374_bb68, rdi, 0x10, 0x10, Some(new + 0x10)),
            (0x1d_b5c5, rcx, 0x60, 0x144, Some(new + 0x60)),
            (0x4e6_80f7, rax, 0, 0x324, Some(new)),
        ] {
            let place = place(at);
            let asked = |held: u64, address: u64, stands: fn(usize, &Code) -> bool| {
                let (mut fault, mut ctx) = faulting(place);
                *register(&mut ctx) = held;
                fault.ExceptionInformation[1] = address as usize;
                let answered = answer(place, BASE_AT, &fault, &mut ctx, stands);
                let on = if answered && goes.is_none() { 0x82_d215 } else { at };
                assert_eq!(ctx.Rip, (BASE_AT + on) as u64, "{at:#x}");
                assert_eq!(*register(&mut ctx), goes.filter(|_| answered).unwrap_or(held), "{at:#x}");
                answered
            };
            assert!(asked(holds, holds + field, there), "{at:#x}");
            for other in [holds + 0x10, holds ^ 0x40, 0x7777] {
                assert!(!asked(other, other + field, there) && !asked(other, holds + field, there), "{at:#x}: {other:#x}");
            }
            assert!(!asked(holds, holds + field, |_, _| false), "{at:#x}: other code");
        }
    }

    /// What those reads find, each at the field the engine reads.
    #[test]
    fn new_items_are_none() {
        let word = |at: usize| NEW_ITEMS.0[at / 4];
        assert_eq!((word(0x10 + 0x10), word(0x10 + 0x14)), (0, 0), "+0x374bb68: nothing is named");
        assert_eq!(f32::from_bits(word(0x60 + 0x144)), 1000., "+0x1db5c5: how far away it changes");
        assert_eq!((word(0x60 + 0x130), word(0x60 + 0x4)), (0, u32::MAX), "+0x1db5cd, +0x3775906: no marks, and none of the looks");
        assert_eq!((word(0x324), word(0x328), word(0x32c)), (0, 0, 0), "+0x4e680f7, +0x4e680fd: a list with nothing in it");
        assert_eq!(size_of_val(&NEW_ITEMS.0), 0x330, "as far as is read");
    }

    /// The list of contacts is gone: the two that ask for the ground answer no, the search its first place.
    #[test]
    fn a_character_without_contacts_stands_on_nothing() {
        for (at, on) in [(0x33a_e9a0, 0x33a_e9d9), (0x33a_e356, 0x33a_e309), (0x33a_db05, 0x33a_dee9)] {
            assert_eq!(goes_on(at), (on, 0));
        }
    }

    /// Only where the table is no part of the engine: a read that fails in one of its tables is something else.
    #[test]
    fn a_job_of_a_destroyed_object_is_left_out() {
        let place = place(0x27_efbe);
        let asked = |table: usize, address: usize| {
            let (mut fault, mut ctx) = faulting(place);
            (ctx.Rax, fault.ExceptionInformation[1]) = (table as u64, address);
            answer(place, BASE_AT, &fault, &mut ctx, there).then_some(ctx.Rip as usize - BASE_AT)
        };
        for (table, address) in [(0, 8), (0x1000_0170_0e05_e7a0, usize::MAX), (0x2_0000_0000, 0x2_0000_0008)] {
            assert_eq!(asked(table, address), Some(0x27_efc1), "{table:#x}");
        }
        assert_eq!(asked(BASE_AT + 0x600_0000, BASE_AT + 0x600_0008), None);
    }

    /// An object of the scripts with an empty first word, or the mark alone, and no other.
    #[test]
    fn an_object_without_a_kind_is_passed_over_by_the_collector() {
        let place = place(0x6e_03db);
        for (holds, goes) in [(0u64, true), (2, true), (1, false), (0x1_0000, false)] {
            let (mut fault, mut ctx) = faulting(place);
            (ctx.Rax, fault.ExceptionInformation[1]) = (holds, holds as usize + 8);
            assert_eq!(answer(place, BASE_AT, &fault, &mut ctx, there), goes, "{holds:#x}");
            assert_eq!(ctx.Rip as usize - BASE_AT, if goes { 0x6e_039a } else { place.at });
        }
        // A read of another field is another fault.
        let (mut fault, mut ctx) = faulting(place);
        fault.ExceptionInformation[1] = 0x10;
        assert!(!answer(place, BASE_AT, &fault, &mut ctx, there));
    }

    #[test]
    fn a_helper_that_comes_too_late_leaves_again() {
        assert_eq!(goes_on(0x4ba_e4fb).0, 0x4ba_e5ff);
    }

    #[test]
    fn a_stop_of_the_engine_s_own_is_stepped_over() {
        for at in [0x1bb_686b, 0x3dd_e8ad] {
            assert_eq!(goes_on(at).0, at + 1);
        }
    }

    #[test]
    fn a_table_that_is_not_there_has_nothing() {
        let place = place(0x50e_b81a);
        let (mut fault, mut ctx) = faulting(place);
        fault.ExceptionInformation[1] = 0x12_3450; // the place of a group, from nothing
        assert!(answer(place, BASE_AT, &fault, &mut ctx, there));
        assert_eq!(ctx.Rip, (BASE_AT + 0x50e_b910) as u64);
    }

    /// An object that is in none of its parent's slots stands in the first where its parts fit, and is a crash where not.
    #[test]
    fn an_object_without_a_slot_gets_the_first_where_it_fits() {
        let mut parts = [0u16; 0x50];
        parts[0x98 / 2] = 3;
        let (mut object, mut parent) = ([0u64; 0x24], [0u64; 0x6e]);
        object[0x110 / 8] = parts.as_ptr() as u64;
        for (kind, at, room, fits) in
            [(0xc, 0x4f1_4120, 3, true), (0xc, 0x4f1_4120, 2, false), (2, 0x4f1_3bad, 1, true), (2, 0x4f1_3bad, 0, false)]
        {
            object[0x30 / 8] = kind;
            (parent[0x358 / 8], parent[0x360 / 8]) = (room, room << 32);
            let (fault, mut ctx) = faulting(place(at));
            (ctx.Rdi, ctx.Rsi) = (object.as_ptr() as u64, parent.as_ptr() as u64);
            assert_eq!(answer(place(at), BASE_AT, &fault, &mut ctx, there), fits, "{kind:#x} {room}");
            assert_eq!(ctx.R12, if fits { ZEROS.0.as_ptr() as u64 } else { 0 });
        }
    }

    /// The caller hears that the name is there already, at the end of the set; a place for that which is not there is a crash.
    #[test]
    fn a_name_too_many_is_left_out() {
        let place = place(0x2b2_258f);
        let mut said = [0xffu8; 24];
        let (fault, mut ctx) = faulting(place);
        (ctx.Rax, ctx.Rdx, ctx.R9) = (said.as_mut_ptr() as u64, 2, 0x1234_5678);
        assert!(answer(place, BASE_AT, &fault, &mut ctx, there));
        assert_eq!(ctx.Rip, (BASE_AT + 0x2b2_26f6) as u64);
        assert_eq!(said[..8], 0x1234_5678_u64.to_le_bytes());
        assert_eq!((&said[8..12], &said[12..16], said[16]), (&[32, 0, 0, 0][..], &[32, 0, 0, 0][..], 0));
        assert_eq!(said[17..], [0xff; 7]);
        let (fault, mut ctx) = faulting(place);
        ctx.Rax = 0;
        assert!(!answer(place, BASE_AT, &fault, &mut ctx, there));
    }

    /// Every place: its own fault is answered, and no other.
    #[test]
    fn any_other_fault_stays_a_crash() {
        // (Those that look at more of the engine than registers have tests of their own.)
        let alone = |place: &&Place| ![0x4f1_3bad, 0x4f1_4120, 0x2b2_258f].contains(&place.at);
        for place in PLACES.iter().filter(alone) {
            let (fault, ctx) = faulting(place);
            assert!(answer(place, BASE_AT, &fault, &mut { ctx }, there), "{:#x}", place.at);
            assert!(!answer(place, BASE_AT, &fault, &mut { ctx }, |_, _| false), "other code there");
            let refused = |change: &dyn Fn(&mut EXCEPTION_RECORD, &mut CONTEXT)| {
                let (mut fault, mut ctx) = faulting(place);
                change(&mut fault, &mut ctx);
                let before = (ctx.Rip, ctx.Rax, ctx.Rcx, ctx.Rdx, ctx.R8);
                assert!(!answer(place, BASE_AT, &fault, &mut ctx, there), "{:#x}", place.at);
                assert_eq!(before, (ctx.Rip, ctx.Rax, ctx.Rcx, ctx.Rdx, ctx.R8), "nothing changed");
            };
            refused(&|fault, _| fault.ExceptionFlags = 1);
            refused(&|fault, _| {
                let other = [EXCEPTION_ACCESS_VIOLATION, EXCEPTION_BREAKPOINT];
                fault.ExceptionCode = other[usize::from(fault.ExceptionCode == other[0])];
                fault.NumberParameters = 0;
            });
            if fault.ExceptionCode == EXCEPTION_ACCESS_VIOLATION {
                refused(&|_, ctx| ctx.Rip += 1);
                refused(&|fault, _| fault.ExceptionInformation[0] = 1); // a write
            }
            match place.fault {
                Fault::Reads { register, .. } | Fault::ReadsEither { register, .. } | Fault::ReadsWhere { register, .. } => {
                    refused(&|fault, _| fault.ExceptionInformation[1] += 8);
                    refused(&|_, ctx| *register(ctx) += 0x1000);
                }
                Fault::ReadsFrom(register) => refused(&|_, ctx| *register(ctx) += 0x1000),
                Fault::NoTable => refused(&|fault, _| fault.ExceptionInformation[1] += 8),
                Fault::Stop => {}
            }
        }
    }

    #[test]
    fn a_place_that_comes_back_without_end_is_given_up() {
        let start = Instant::now();
        assert!((0..MOST).all(|_| gets_on(usize::MAX, start)));
        assert!(!gets_on(usize::MAX, start));
        assert!(gets_on(usize::MAX, start + TIGHT), "one in a while is none");
    }

    #[test]
    fn every_place_is_there_once_and_compares_its_own_code() {
        for (i, place) in PLACES.iter().enumerate() {
            assert!(PLACES[..i].iter().all(|other| other.at != place.at), "{:#x} twice", place.at);
            assert!(place.code.iter().any(|(at, code)| (*at..at + code.0).contains(&place.at)), "{:#x}", place.at);
            assert!(place.code.iter().all(|(_, code)| code.0 <= 64), "{:#x}", place.at);
        }
    }

    /// The engine's own code (`TEQUILA_TEST_PROGRAM`), behind all that is put into it.
    #[test]
    #[ignore = "needs the game's program"]
    fn the_places_are_the_engine_s() {
        let laid = super::super::super::program_tests::lay_out();
        for place in &PLACES {
            assert!(place.code.iter().all(|(at, code)| stands(laid.base + at, code)), "{:#x}", place.at);
        }
    }

    #[test]
    fn code_is_compared_whole() {
        let own = [0x90u8, 0xCC, 0xC3];
        let page = own.as_ptr() as usize;
        assert!(stands(page, &Code(own.len(), super::super::missing_items::fnv1a(&own))));
        assert!(!stands(page, &Code(2, super::super::missing_items::fnv1a(&own))));
    }
}
