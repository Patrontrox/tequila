//! Which build this is. The library the program begins in says it (`apps/game`): compiled in here, every test build would compile this crate anew.

use std::sync::OnceLock;

static ID: OnceLock<&'static str> = OnceLock::new();

/// Call before anything else; `version`: Tequila's, for the panels, where the release action gives one.
pub fn set(id: Option<&'static str>, version: Option<&'static str>) {
    if let Some(id) = id {
        let _ = ID.set(id);
    }
    if let Some(version) = version {
        tequila_overlay::version::set(version);
    }
}

pub(crate) fn id() -> &'static str {
    ID.get().copied().unwrap_or("dev")
}
