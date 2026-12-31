//! The programs of path tracing are made on a thread of their own, as soon as the choice that needs them is made. The thread that draws made each when a
//! picture first wanted it, in the middle of it, and once more after path tracing was off for a moment, for they went with it. Until one is there the
//! pass that wants it stays the title's, as where anything else is missing.
//!
//! `LARP_PC_PT_AHEAD=0`: each program of path tracing is made when a picture first wants it, as before, and that picture waits for it.
use super::gpu::{self, Pass};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use windows::Win32::Graphics::Direct3D12::ID3D12Device;

/// Why a pass is not recorded that only waits for its program: no fault, and nothing to say in every picture.
pub(super) const SOON: &str = "its program is being made";

pub(super) type Code = (&'static str, &'static [u8]);

pub(super) fn ahead() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PC_PT_AHEAD").ok().is_none_or(|v| !matches!(v.trim(), "0" | "off")))
}

#[derive(Clone)]
enum Is {
    Soon,
    There(Arc<Pass>),
    Not(String),
}

/// What is there, and what is to be made next.
struct Shelf {
    all: HashMap<&'static str, Is>,
    wanted: VecDeque<Code>,
    /// A thread is at it.
    busy: bool,
}

impl Shelf {
    fn new() -> Self {
        Self { all: HashMap::new(), wanted: VecDeque::new(), busy: false }
    }

    /// `true`: it was not asked for yet. (`first`: a picture waits for it.)
    fn ask(&mut self, code: Code, first: bool) -> bool {
        if self.all.contains_key(code.0) {
            if first && let Some(at) = self.wanted.iter().position(|w| w.0 == code.0).filter(|&at| at != 0) {
                let code = self.wanted.remove(at).unwrap_or(code);
                self.wanted.push_front(code);
            }
            return false;
        }
        self.all.insert(code.0, Is::Soon);
        if first { self.wanted.push_front(code) } else { self.wanted.push_back(code) }
        true
    }

    fn next(&mut self) -> Option<Code> {
        let next = self.wanted.pop_front();
        self.busy = next.is_some();
        next
    }
}

static SHELF: Mutex<Option<Shelf>> = Mutex::new(None);
/// What was asked for last ([`choice`]).
static CHOICE: AtomicU32 = AtomicU32::new(0);

fn held() -> std::sync::MutexGuard<'static, Option<Shelf>> {
    SHELF.lock().unwrap_or_else(|e| e.into_inner())
}

/// The program, if it is there. Else it is made next, by another thread.
pub(super) fn get(device: &ID3D12Device, code: Code) -> Result<Arc<Pass>, String> {
    match held().as_ref().and_then(|s| s.all.get(code.0)).cloned() {
        Some(Is::There(pass)) => return Ok(pass),
        Some(Is::Not(why)) => return Err(why),
        Some(Is::Soon) | None => {}
    }
    ask(device, [code], true);
    Err(SOON.into())
}

fn ask(device: &ID3D12Device, codes: impl IntoIterator<Item = Code>, first: bool) {
    let begin = {
        let mut shelf = held();
        let shelf = shelf.get_or_insert_with(Shelf::new);
        for code in codes {
            shelf.ask(code, first);
        }
        let begin = !shelf.busy && !shelf.wanted.is_empty();
        shelf.busy |= begin;
        begin
    };
    if !begin {
        return;
    }
    let device = device.clone();
    let work = move || make_all(&device);
    if let Err(why) = crate::render::driver::thread().name("path tracing ahead".into()).spawn(work) {
        // (The next that asks tries again. Nobody draws with what is not there.)
        tracing::warn!("path tracing: no thread to make its programs: {why}");
        if let Some(shelf) = held().as_mut() {
            shelf.busy = false;
        }
    }
}

fn make_all(device: &ID3D12Device) {
    let (start, mut n, mut longest) = (Instant::now(), 0, (0.0, ""));
    loop {
        let Some((name, code)) = held().as_mut().and_then(Shelf::next) else { break };
        let at = Instant::now();
        let made = match gpu::make_pass(device, code) {
            Ok(pass) => Is::There(Arc::new(pass)),
            Err(why) => {
                tracing::warn!("path tracing: the program {name} cannot be made: {why}");
                Is::Not(format!("{name}: {why}"))
            }
        };
        let ms = at.elapsed().as_secs_f64() * 1e3;
        if ms > longest.0 {
            longest = (ms, name);
        }
        n += 1;
        if let Some(shelf) = held().as_mut() {
            shelf.all.insert(name, made);
        }
    }
    tracing::info!("path tracing: {n} programs made beside the game in {:.0} ms, the longest {:.0} ms ({})", start.elapsed().as_secs_f64() * 1e3, longest.0, longest.1);
}

/// Once in every frame: what the choices of now need is made before a picture wants it.
pub(super) fn follow(device: &ID3D12Device) {
    if !ahead() || !super::owns_indirect() {
        return;
    }
    let now = HERE | choice();
    if CHOICE.swap(now, Relaxed) == now {
        return;
    }
    let names = needed(now);
    let all: Vec<Code> = gpu::all_shaders().collect();
    let further = now & FURTHER != 0;
    let codes: Vec<_> = names.iter().filter_map(|name| all.iter().find(|c| c.0 == *name)).map(|&code| gpu::or_further(code, further)).collect();
    ask(device, codes, false);
}

/// So that no choice is nought, as before the first.
const HERE: u32 = 1;
const FULL: u32 = 2;
const REAL: u32 = 4;
const RESERVOIRS: u32 = 8;
const CACHE: u32 = 16;
const MIRRORS: u32 = 32;
const SHADE: u32 = 64;
const TRACED: u32 = 128;
const FURTHER: u32 = 256;

fn choice() -> u32 {
    let mode = super::reuse::Mode::asked();
    let bit = |on: bool, bit: u32| if on { bit } else { 0 };
    let real = super::real_bounce_enabled();
    bit(super::runtime_mode() != 0, TRACED)
        | bit(super::runtime_mode() == super::ProfileMode::Full as u8, FULL)
        | bit(real, REAL)
        | bit(real && mode.reservoirs, RESERVOIRS)
        | bit(real && mode.cache, CACHE)
        | bit(super::mirrors_enabled(), MIRRORS)
        | bit(super::rtao_running(), SHADE)
        | bit(real && super::further_rays() != 0, FURTHER)
}

/// The programs a choice wants, those every picture has first.
fn needed(choice: u32) -> Vec<&'static str> {
    let is = |bit: u32| choice & bit != 0;
    let mut all = Vec::new();
    if is(SHADE) {
        all.extend(["pt_standalone_ao", "pt_ao_trace", "pt_ao_apply"]);
    }
    if is(TRACED) {
        all.extend(["pt_contact_ao", "pt_guide_fill"]);
    }
    if is(FULL) {
        all.extend(["pt_sun_shadow", "pt_gi_bounce"]);
    }
    if is(REAL) {
        let mode = super::reuse::Mode { reservoirs: is(RESERVOIRS), cache: is(CACHE) };
        if mode == super::reuse::Mode::OFF {
            all.push("pt_gi_real_bounce");
        } else {
            all.extend(super::reuse::programs_of(mode));
        }
    }
    if is(MIRRORS) {
        all.push("pt_mirror");
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_picture_waits_for_is_made_next_and_nothing_twice() {
        let mut shelf = Shelf::new();
        let code = |name: &'static str| (name, &b""[..]);
        assert!(shelf.ask(code("a"), false) && shelf.ask(code("b"), false) && shelf.ask(code("c"), false));
        assert!(!shelf.ask(code("a"), false), "asked for already");
        assert!(!shelf.ask(code("c"), true) && shelf.ask(code("d"), true));
        let order: Vec<_> = std::iter::from_fn(|| shelf.next().map(|c| c.0)).collect();
        assert_eq!(order, ["d", "c", "a", "b"]);
        assert!(!shelf.busy, "the thread is over");
        assert!(!shelf.ask(code("a"), true) && shelf.wanted.is_empty(), "being made, or there");
    }

    #[test]
    fn each_choice_has_the_programs_a_picture_will_want() {
        let known: Vec<_> = gpu::all_shaders().map(|c| c.0).collect();
        for choice in 0..256 {
            let names = needed(choice);
            assert!(names.iter().all(|n| known.contains(n)), "{choice}: {names:?}");
            assert!((1..names.len()).all(|i| !names[..i].contains(&names[i])), "{choice}: twice");
        }
        for (name, code) in gpu::all_shaders() {
            assert_eq!(gpu::or_further((name, code), false).0, name);
            let traces = name == "pt_gi_real_bounce" || name.starts_with("pt_reuse_initial") && !name.ends_with("_further");
            assert_eq!(gpu::or_further((name, code), true).0 != name, traces, "{name}");
        }
        assert!(needed(HERE | FULL).contains(&"pt_sun_shadow") && !needed(HERE).contains(&"pt_sun_shadow"));
        assert!(needed(HERE | FULL | REAL).contains(&"pt_gi_real_bounce"));
        let max = needed(HERE | FULL | REAL | RESERVOIRS | CACHE | MIRRORS);
        assert!(["pt_reuse_cache_clear", "pt_reuse_initial_rc", "pt_reuse_write_r", "pt_mirror"].iter().all(|n| max.contains(n)), "{max:?}");
    }
}
