//! What path tracing did, in the log. The switch says what was asked for, and fewer pictures a second that something was done, but not what.
//!
//! One line with each report counts the passes that were recorded, what lit the bounce, and what was refused. With the detailed log the card's own
//! counts of rays come along: the programs have always counted one pixel of 256 into a buffer nobody read. The copy of 160 bytes a pass is made for those
//! who ask for it alone, and read once the card is through with the pass.
use super::{Lane, frontdoor, reservoir};
use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use windows::Win32::Graphics::Direct3D12::*;

/// What a pass did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Did {
    #[default]
    Other,
    Sun,
    Guide,
    /// The bounce read the surfaces its rays met and the frame's lamps.
    Real,
    /// It read the light the title keeps for its own use, near by.
    Stored,
    /// There was none of that either: contact shadows only.
    Contact,
    /// Reflections ([`super::mirror`]).
    Mirror,
}
const KINDS: usize = 7;
pub(super) const WORDS: usize = 40;
/// `STAT_GLOWS`.
const GLOWS: usize = 38;
/// A menu, a loading screen or a pause has no passes for so long.
const SOME: u64 = 300;

static FRAMES: AtomicU64 = AtomicU64::new(0);
static DID: [AtomicU64; KINDS] = [const { AtomicU64::new(0) }; KINDS];
/// Pictures whose reflections stayed the engine's, though ours were asked for.
static NO_MIRROR: AtomicU64 = AtomicU64::new(0);
static COUNTS: Mutex<[[u64; WORDS]; KINDS]> = Mutex::new([[0; WORDS]; KINDS]);
static REFUSED: Mutex<[u64; frontdoor::REFUSAL_COUNT]> = Mutex::new([0; frontdoor::REFUSAL_COUNT]);

pub(super) fn frame() {
    FRAMES.fetch_add(1, Relaxed);
}

pub(super) fn did(what: Did) {
    DID[what as usize].fetch_add(1, Relaxed);
}

pub(super) fn no_mirror() {
    NO_MIRROR.fetch_add(1, Relaxed);
}

/// Which it is, by the program and whether the title's light was there for it.
pub(super) fn of(lane: Lane, shader: usize, lit: bool) -> Did {
    match (lane, shader) {
        (Lane::Sun, _) => Did::Sun,
        (Lane::Guide, _) => Did::Guide,
        (Lane::Mirror, _) => Did::Mirror,
        (_, 8) => Did::Real,
        (_, 3) if lit => Did::Stored,
        (_, 1 | 3) => Did::Contact,
        _ => Did::Other,
    }
}

/// Where the card's counts of one pass go.
pub(super) struct Counts {
    read: ID3D12Resource,
    copied: Cell<bool>,
}

impl Counts {
    pub(super) fn new(device: &ID3D12Device) -> Option<Self> {
        let asked = crate::settings::trials::on(larp_game::settings::Ours::DetailedLog, || false);
        asked.then(|| Self::made(device)).flatten()
    }

    pub(super) fn made(device: &ID3D12Device) -> Option<Self> {
        let desc = reservoir::buffer_desc(4 * WORDS as u64, D3D12_RESOURCE_FLAG_NONE);
        let read = reservoir::allocate_buffer(device, &desc, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST).ok()?;
        Some(Self { read, copied: Cell::new(false) })
    }

    /// Behind the pass, and behind a barrier for all memory.
    pub(super) fn copy(&self, list: &ID3D12GraphicsCommandList7, stats: &ID3D12Resource) {
        // SAFETY: an open list; both have so many bytes and live until the card is through with it.
        unsafe { list.CopyBufferRegion(&self.read, 0, stats, 0, 4 * WORDS as u64) };
        self.copied.set(true);
    }

    /// The card is through with the pass. (One that was cancelled copied nothing.)
    pub(super) fn retire(&self, what: Did) {
        if let Some(counts) = self.take() {
            let mut all = COUNTS.lock().unwrap_or_else(|e| e.into_inner());
            all[what as usize].iter_mut().zip(counts).for_each(|(all, n)| *all += u64::from(n));
        }
    }

    pub(super) fn take(&self) -> Option<[u32; WORDS]> {
        if !self.copied.replace(false) {
            return None;
        }
        let mut p = std::ptr::null_mut();
        // SAFETY: our buffer of so many words, which the card no longer writes.
        unsafe {
            self.read.Map(0, None, Some(&mut p)).ok()?;
            let counts = p.cast::<[u32; WORDS]>().read_unaligned();
            self.read.Unmap(0, Some(&D3D12_RANGE::default()));
            Some(counts)
        }
    }
}

/// What the line and the warning are made of.
struct Seen {
    mode: u8,
    frames: u64,
    did: [u64; KINDS],
    refused: Vec<(frontdoor::Refusal, u64)>,
    no_mirror: u64,
    /// How often the lamps' shadows went raw and not, if that is asked for.
    lamps: Option<[u64; 2]>,
    counts: [[u64; WORDS]; KINDS],
}

fn share(part: u64, all: u64) -> u64 {
    (part * 100 + all / 2).checked_div(all).unwrap_or(0)
}

impl Seen {
    fn line(&self) -> String {
        let n = |what: Did| self.did[what as usize];
        let mut line = format!(
            "path tracing {}: in {} frames {} passes for the sun, {} for light that bounces ({} from the real surfaces and lamps, {} from the light the game keeps, {} without either: contact shadows only), {} guides for Ray Reconstruction",
            super::ProfileMode::from_u8(self.mode).as_str(),
            self.frames,
            n(Did::Sun),
            n(Did::Real) + n(Did::Stored) + n(Did::Contact),
            n(Did::Real),
            n(Did::Stored),
            n(Did::Contact),
            n(Did::Guide)
        );
        if n(Did::Mirror) + self.no_mirror != 0 {
            line += &format!(", {} for reflections ({} stayed the game's)", n(Did::Mirror), self.no_mirror);
        }
        if !self.refused.is_empty() {
            let all: Vec<_> = self.refused.iter().map(|(why, n)| format!("{why:?} {n}")).collect();
            line += &format!("; the game's own pass stayed: {}", all.join(", "));
        }
        let of = |what: Did| &self.counts[what as usize];
        // (The words as each program numbers them: pt_sun_shadow.hlsl, pt_gi_contact.hlsl, pt_gi_shared.hlsli.)
        let sun = of(Did::Sun);
        if sun[3] != 0 {
            line += &format!("; of the sun's rays {}% were blocked", share(sun[0], sun[3]));
        }
        let near = of(Did::Stored);
        if near[2] != 0 {
            line += &format!("; of the rays into the kept light {}% met something near, {}% found light there", share(near[0], near[2]), share(near[5], near[2]));
            if near[13] != 0 {
                line += &format!(", and light that bounces is at {}% of the game's", share(near[14], near[13]));
            }
        }
        let real = of(Did::Real);
        if real[6] != 0 {
            line += &format!(
                "; of the rays to real surfaces {}% met one, {}% the sky, {}% something that cannot be read; {}% of them were in the sun, {}% by a lamp, {}% met what glows by itself",
                share(real[0], real[6]),
                share(real[1], real[6]),
                share(real[2] + real[10], real[6]),
                share(real[4], real[6]),
                share(real[5], real[6]),
                share(real[GLOWS], real[6])
            );
        }
        // (pt_mirror.hlsl, which counts every ray.)
        let mirrored = of(Did::Mirror);
        if mirrored[6] != 0 {
            let of_rays = |at: usize| share(mirrored[at], mirrored[6]);
            line += &format!(
                "; of the rays of reflections {}% met something, {}% the sky, {}% something that cannot be read; {}% have our light ({}% in the sun, {}% by a lamp), {}% met what the picture shows and {}% what glows, which stay the game's",
                of_rays(0),
                of_rays(1),
                of_rays(2),
                of_rays(8),
                of_rays(4),
                of_rays(5),
                of_rays(3),
                of_rays(9)
            );
        }
        if let Some([raw, before]) = self.lamps {
            line += &format!("; the lamps' shadows were a ray for each pixel {raw} times, and the game's own {before} times");
        }
        line
    }

    /// What is wrong if it is on and does not do what it is for.
    fn warning(&self) -> Option<&'static str> {
        let n = |what: Did| self.did[what as usize];
        let bounced = n(Did::Real) + n(Did::Stored) + n(Did::Contact);
        if self.mode == 0 || self.frames < SOME {
            None
        } else if n(Did::Sun) + bounced == 0 {
            Some("path tracing is on, and nothing was traced (a menu, a pause or a loading screen has nothing to trace either)")
        } else if self.mode == super::ProfileMode::Full as u8 && bounced != 0 && n(Did::Contact) * 2 > bounced {
            Some("path tracing Full had no light for most of its bounces: there are contact shadows only")
        } else if self.mode == super::ProfileMode::Full as u8 && self.lamps == Some([0, 0]) {
            Some("path tracing for lamps is on, and the game traces no shadows of lamps: that needs Ray-traced local shadows above Low, and a restart (or no lamp is near)")
        } else if self.mode == super::ProfileMode::Full as u8 && matches!(self.lamps, Some([0, _])) {
            Some("path tracing for lamps is on, and all of their shadows were the game's own: that needs Ray Reconstruction")
        } else {
            None
        }
    }
}

/// With the log's other lines: what was done since the last time.
pub(crate) fn say() {
    let frames = FRAMES.swap(0, Relaxed);
    let did = std::array::from_fn(|i| DID[i].swap(0, Relaxed));
    let counts = std::mem::replace(&mut *COUNTS.lock().unwrap_or_else(|e| e.into_inner()), [[0; WORDS]; KINDS]);
    let lamps = crate::render::raw_shadows::lamps_since();
    let mode = frontdoor::runtime_mode();
    if mode == 0 || frames == 0 {
        return;
    }
    let now = frontdoor::refused();
    let before = std::mem::replace(&mut *REFUSED.lock().unwrap_or_else(|e| e.into_inner()), now.map(|(_, n)| n));
    let refused = now.into_iter().zip(before).map(|((why, n), before)| (why, n - before)).filter(|(_, n)| *n != 0).collect();
    let seen = Seen { mode, frames, did, refused, no_mirror: NO_MIRROR.swap(0, Relaxed), counts, lamps };
    tracing::info!("{}", seen.line());
    if let Some(warning) = seen.warning() {
        tracing::warn!("{warning}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(mode: u8, frames: u64, did: [(Did, u64); 3]) -> Seen {
        let mut all = [0; KINDS];
        did.into_iter().for_each(|(what, n)| all[what as usize] = n);
        Seen { mode, frames, did: all, refused: Vec::new(), no_mirror: 0, counts: [[0; WORDS]; KINDS], lamps: None }
    }

    #[test]
    fn full_that_does_nothing_or_has_no_light_is_told() {
        let none = [(Did::Sun, 0), (Did::Stored, 0), (Did::Contact, 0)];
        assert!(seen(2, SOME, none).warning().unwrap().contains("nothing was traced"));
        // (Too few frames to say so, and nobody asked for it.)
        assert!(seen(2, SOME - 1, none).warning().is_none() && seen(0, SOME, none).warning().is_none());
        let dark = [(Did::Sun, 400), (Did::Stored, 10), (Did::Contact, 390)];
        assert!(seen(2, 400, dark).warning().unwrap().contains("contact shadows only"));
        // Lite has nothing else. A cut or two is no fault.
        assert!(seen(1, 400, dark).warning().is_none());
        assert!(seen(2, 400, [(Did::Sun, 400), (Did::Real, 390), (Did::Contact, 10)]).warning().is_none());
    }

    #[test]
    fn a_line_says_what_lit_the_bounce_and_what_the_rays_met() {
        let mut s = seen(2, 600, [(Did::Sun, 600), (Did::Real, 500), (Did::Stored, 100)]);
        s.refused = vec![(frontdoor::Refusal::TlasUnready, 7)];
        s.counts[Did::Real as usize][..7].copy_from_slice(&[600, 300, 50, 0, 200, 400, 1000]);
        s.counts[Did::Real as usize][GLOWS] = 30;
        s.counts[Did::Stored as usize][..3].copy_from_slice(&[25, 75, 100]);
        s.counts[Did::Stored as usize][13..15].copy_from_slice(&[200, 150]);
        assert!(!s.line().contains("reflections"), "nobody asked");
        s.did[Did::Mirror as usize] = 590;
        s.no_mirror = 10;
        s.counts[Did::Mirror as usize][..10].copy_from_slice(&[700, 250, 50, 300, 100, 200, 1000, 0, 350, 20]);
        let line = s.line();
        for part in ["590 for reflections (10 stayed", "70% met something, 25% the sky", "35% have our light (10% in the sun, 20% by a lamp), 30% met what the picture shows and 2% what glows", "path tracing full: in 600 frames 600 passes", "500 from the real", "100 from the light", "TlasUnready 7", "60% met one, 30% the sky, 5% something", "20% of them were in the sun, 40% by a lamp, 3% met what glows", "25% met something near", "at 75% of the game's"] {
            assert!(line.contains(part), "{part}: {line}");
        }
    }

    #[test]
    fn lamps_nobody_traces_are_told() {
        let mut s = seen(2, SOME, [(Did::Sun, 400), (Did::Real, 390), (Did::Contact, 10)]);
        assert!(!s.line().contains("lamps' shadows"), "nobody asked");
        s.lamps = Some([0, 0]);
        assert!(s.warning().unwrap().contains("above Low"));
        s.lamps = Some([0, 300]);
        assert!(s.warning().unwrap().contains("Ray Reconstruction"));
        s.lamps = Some([300, 20]);
        assert!(s.warning().is_none() && s.line().contains("a ray for each pixel 300 times, and the game's own 20 times"));
    }

    #[test]
    fn the_words_are_those_of_the_programs() {
        let is = |text: &str, name: &str, at: usize| {
            let line = text.lines().find(|l| l.starts_with("static const uint") && l.split_whitespace().nth(3) == Some(name)).unwrap_or_else(|| panic!("no {name}"));
            assert!(line.contains(&format!("= {at}u;")), "{line}");
        };
        let sun = include_str!("../../../shaders/pt/pt_sun_shadow.hlsl");
        for (n, at) in [("STAT_BLOCKED", 0), ("STAT_TOTAL", 3)] {
            is(sun, n, at);
        }
        let near = include_str!("../../../shaders/pt/pt_gi_contact.hlsl");
        for (n, at) in [("STAT_HIT", 0), ("STAT_TOTAL", 2), ("STAT_CACHE_LIT", 5), ("STAT_STOCK_LUMA", 13), ("STAT_FINAL_LUMA", 14)] {
            is(near, n, at);
        }
        let real = include_str!("../../../shaders/pt/pt_gi_shared.hlsli");
        let glow = include_str!("../../../shaders/pt/pt_glow.hlsli");
        assert!(glow.contains("STAT_GLOWS = STAT_REAL_OOB_SUBCASES + PT_OOB_SUBCASES;") && GLOWS == 16 + 13 + 9);
        for (n, at) in [("STAT_REAL_HIT", 0), ("STAT_REAL_MISS", 1), ("STAT_REAL_UNKNOWN", 2), ("STAT_REAL_SUN_LIT", 4), ("STAT_REAL_RIS_LIT", 5), ("STAT_REAL_FALLBACK", 3), ("STAT_REAL_TOTAL", 6), ("STAT_REAL_REPLACED", 8), ("STAT_REAL_NO_EXPOSURE", 9), ("STAT_REAL_INVALID", 10)] {
            is(real, n, at);
        }
    }
}
