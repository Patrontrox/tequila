//! Which Tequila this is, as the panels show it. The program says it at its start: with the version compiled in here, every test build would compile
//! this crate, and all that is built on it, once more.

use std::sync::OnceLock;

static SAID: OnceLock<&'static str> = OnceLock::new();

/// Call at the program's start; the first one counts.
pub fn set(version: &'static str) {
    let _ = SAID.set(version);
}

pub fn version() -> &'static str {
    SAID.get().copied().unwrap_or(env!("CARGO_PKG_VERSION"))
}
