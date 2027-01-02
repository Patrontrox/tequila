//! The switches of what is still being tried ("Tests" in F10 and in the launcher), for those who ask often or before there are settings.
//!
//! `settings.ini` has the first word, then the variable a thing had before it had a switch, then what is usual. So whoever has such a variable keeps
//! what he has, and it does not lock the switch.
use std::sync::atomic::{AtomicI8, Ordering::Relaxed};

use larp_game::settings::{Ours, SETTINGS, Target};

const UNSAID: i8 = -1;
const KNOWN: [Ours; 44] = [
    Ours::SteadyLight,
    Ours::SteadyLeaves,
    Ours::TickPacing,
    Ours::TexturePacing,
    Ours::MemoryGuard,
    Ours::RrWater,
    Ours::ReflexWithin,
    Ours::GlassGuard,
    Ours::TracedLight,
    Ours::TracedView,
    Ours::TracedGlow,
    Ours::TracedBounces,
    Ours::TracedMirrors,
    Ours::TracedWater,
    Ours::TracedGlass,
    Ours::TracedLamps,
    Ours::FullPaths,
    Ours::LivelyReflections,
    Ours::MirrorScreen,
    Ours::VertexShapes,
    Ours::LeafShadows,
    Ours::FacadePrograms,
    Ours::ShorterLights,
    Ours::SharedRays,
    Ours::FineReflections,
    Ours::FartherReflections,
    Ours::LightingParts,
    Ours::WorkersLook,
    Ours::LightsFirst,
    Ours::WorkersYield,
    Ours::CoresApart,
    Ours::GatesApart,
    Ours::FastReads,
    Ours::SeeThroughAhead,
    Ours::CardLoad,
    Ours::SideBySide,
    Ours::EngineFunctions,
    Ours::LessRam,
    Ours::FarSimulation,
    Ours::MoreTextures,
    Ours::WrittenParts,
    Ours::RayGroups,
    Ours::FineHair,
    Ours::DetailedLog,
];
static SAID: [AtomicI8; KNOWN.len()] = [const { AtomicI8::new(UNSAID) }; KNOWN.len()];

fn place(what: Ours) -> Option<&'static AtomicI8> {
    KNOWN.iter().position(|&known| known == what).map(|i| &SAID[i])
}

/// What counts of `what` from now on (none: nothing is chosen).
pub(super) fn tell(what: Ours, value: Option<f64>) {
    if let Some(place) = place(what) {
        place.store(value.map_or(UNSAID, |v| v as i8), Relaxed);
    }
}

/// What the player chose.
pub(crate) fn said(what: Ours) -> Option<u8> {
    u8::try_from(place(what)?.load(Relaxed)).ok()
}

/// Whether `what` is on: as chosen, else as `otherwise` says.
pub(crate) fn on(what: Ours, otherwise: impl FnOnce() -> bool) -> bool {
    said(what).map_or_else(otherwise, |v| v != 0)
}

/// What `auto`, `on` and `off` of `what` stand for, as its variable would say it: `None` leaves it to the variable or to the PC.
pub(crate) fn forced(what: Ours) -> Option<bool> {
    match said(what) {
        Some(1) => Some(true),
        Some(2) => Some(false),
        _ => None,
    }
}

/// For a process that only compiles, and so has no settings: these alone, from the text of the file. (It has to choose the programs the game will.)
pub(crate) fn read(text: &str) {
    let file = super::file::File::parse(text);
    for def in SETTINGS {
        let Target::Ours(what) = def.target else { continue };
        if place(what).is_none() {
            continue;
        }
        let last = file.entries().filter(|e| e.key == def.key).filter_map(|e| super::choice(def, e.value)).last();
        tell(what, last.flatten().map(|i| def.choices[i].value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_comes_before_what_was_said_elsewhere() {
        let _one = super::super::alone();
        read("[picture]\nfacade_programs = off\ntick_pacing = driver\nmemory_guard = on\nmemory_guard = default\nsteady_leaves = maybe\n");
        assert_eq!((said(Ours::FacadePrograms), said(Ours::TickPacing)), (Some(0), Some(1)));
        assert_eq!((said(Ours::MemoryGuard), said(Ours::SteadyLeaves)), (None, None));
        assert!(!on(Ours::FacadePrograms, || true) && on(Ours::MemoryGuard, || true) && !on(Ours::MemoryGuard, || false));
        assert_eq!(said(Ours::Pace), None, "one that is not here");
        read("");
        assert!(KNOWN.iter().all(|&what| said(what).is_none()));
    }
}
