//! What somebody else writes into `settings.ini` while the game runs: the launcher, above all. It counts as if it had been chosen in F10, so a switch
//! in the launcher shows in the game at once where that is possible, and at the next start where it is not.
//!
//! Only what differs from the file as it was last known counts: nothing of what is merely tried in a menu, or was changed for this run alone, goes
//! back because of another line.
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use larp_game::settings::SETTINGS;

use super::file::File;

const EVERY: Duration = Duration::from_millis(500);

/// The file as this program last read or wrote it.
static KNOWN: Mutex<Option<String>> = Mutex::new(None);

fn known() -> MutexGuard<'static, Option<String>> {
    KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn begins(text: &str) {
    *known() = Some(text.to_owned());
}

/// This program wrote `text` where `before` stood. (If that was not what is known, somebody else's change is in there too: the next look finds it.)
pub(super) fn wrote(before: Option<&str>, text: &str) {
    let mut known = known();
    if known.as_deref() == before {
        *known = Some(text.to_owned());
    }
}

/// The options whose line says something else in `new` than in `old`, with what it says (none: there is no line any more).
fn changed<'a>(old: &File, new: &'a File) -> Vec<(&'static str, Option<&'a str>)> {
    SETTINGS
        .iter()
        .filter(|def| !def.at_launch() && !def.ini_only() && !super::idle(def))
        .filter_map(|def| {
            let was = old.entries().filter(|e| e.key == def.key).last().map(|e| e.value);
            let is = new.entries().filter(|e| e.key == def.key).last().map(|e| e.value);
            (was != is).then_some((def.key, is))
        })
        .collect()
}

/// Takes over what is new in the file: how many options changed.
fn look(path: &Path) -> usize {
    let new = {
        let _one = super::one_writes();
        let Ok(Some(text)) = super::read(path) else { return 0 };
        let mut known = known();
        let Some(old) = known.as_ref().filter(|old| **old != text) else { return 0 };
        let file = File::parse(&text);
        let new: Vec<_> = changed(&File::parse(old), &file).into_iter().map(|(key, value)| (key, value.unwrap_or("default").to_owned())).collect();
        *known = Some(text);
        new
    };
    let mut taken = 0;
    for (key, value) in new {
        // (One that means nothing here counts for nothing, as at the start.)
        let Ok(pick) = super::named(key, &value) else { continue };
        let has = super::state().as_ref().and_then(|s| Some(s.opts.iter().find(|o| o.def.key == key)?.pick));
        if has == Some(pick) {
            continue;
        }
        match super::take(key, pick) {
            Ok(_) => taken += 1,
            Err(why) => tracing::info!("settings: {key} = {value} was written into the file, and does not count now: {why}"),
        }
    }
    if taken != 0 {
        tracing::info!("settings: {taken} of them come from settings.ini, which another program changed");
    }
    taken
}

/// Looks at the file from now on.
pub(super) fn start(path: PathBuf) {
    let stamp = |path: &Path| -> Option<(SystemTime, u64)> {
        let is = std::fs::metadata(path).ok()?;
        Some((is.modified().ok()?, is.len()))
    };
    let looks = move || {
        let mut seen = None;
        loop {
            let is = stamp(&path);
            if is.is_some() && is != seen {
                seen = is;
                look(&path);
            }
            std::thread::sleep(EVERY);
        }
    };
    if let Err(e) = std::thread::Builder::new().name("pc-settings-file".into()).spawn(looks) {
        tracing::warn!("settings: what the launcher changes counts at the next start only: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::look;

    fn pick(key: &str) -> Option<usize> {
        state().as_ref().unwrap().opts.iter().find(|o| o.def.key == key).unwrap().pick
    }

    #[test]
    fn what_the_launcher_writes_counts_and_nothing_else_moves() {
        let _one = alone();
        let folder = std::env::temp_dir().join(format!("tequila-follow-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.ini");
        std::fs::write(&path, "[picture]\nmotion_blur = on\nsteady_leaves = off\nframe_rate = 60\n").unwrap();
        load(path.clone());
        assert_eq!(look(&path), 0, "as it was read");
        // Something is only tried in a menu, and the launcher changes another line.
        try_out("motion_blur", "off").unwrap();
        std::fs::write(&path, "[picture]\nmotion_blur = on\nsteady_leaves = on\nframe_rate = 60\nfacade_programs = off\n").unwrap();
        assert_eq!(look(&path), 2);
        assert_eq!(trials::said(Ours::SteadyLeaves), Some(1), "at once");
        assert_eq!(trials::said(Ours::FacadePrograms), None, "the next start's");
        assert_eq!(pick("facade_programs"), named("facade_programs", "off").unwrap());
        assert_eq!(pick("motion_blur"), named("motion_blur", "off").unwrap(), "what is tried stays");
        // This program's own writing is no news, but what came with it from the launcher is.
        choose("steady_leaves", named("steady_leaves", "off").unwrap()).unwrap();
        assert_eq!(look(&path), 0);
        std::fs::write(&path, std::fs::read_to_string(&path).unwrap().replace("frame_rate = 60", "frame_rate = 30\nrr_water = off")).unwrap();
        choose("steady_leaves", named("steady_leaves", "on").unwrap()).unwrap();
        assert_eq!(look(&path), 2);
        assert_eq!((trials::said(Ours::RrWater), trials::said(Ours::SteadyLeaves)), (Some(0), Some(1)));
        // A line that is gone is the default again, and one that means nothing changes nothing.
        std::fs::write(&path, "[picture]\nsteady_leaves = perhaps\n").unwrap();
        look(&path);
        assert_eq!((pick("rr_water"), trials::said(Ours::RrWater)), (None, None));
        assert_eq!(trials::said(Ours::SteadyLeaves), Some(1));
        std::fs::write(&path, "").unwrap();
        load(path);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
