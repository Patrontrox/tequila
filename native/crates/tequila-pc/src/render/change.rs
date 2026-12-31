//! What a change of the upscaler or of frame generation costs, in the log: another upscaler, mode or size, another generator or number of pictures.
//!
//! The engine ends the old one and makes targets and the next one in the frames right after. What the old one had goes back once the card is through
//! with it, so both lie in the card's memory for a moment. On a card with room for that nothing shows; on a full one the new targets go to the PC's
//! memory. One line for each change says which of the two it was: memory before, the most, and after, when the last of the old went back, and how long
//! the frames took meanwhile. Nothing is asked of the card while nothing changes.
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Frames are looked at for so long at least, also where all of the old went back at once,
const LEAST: Duration = Duration::from_secs(5);
/// and for so long at the most.
const MOST: Duration = Duration::from_secs(30);

/// Of the card's own memory and of the PC's that it reads: what the game has, and what Windows gives it.
type Memory = Option<[[u64; 2]; 2]>;

struct Change {
    what: &'static str,
    began: Instant,
    before: Memory,
    /// The most of both kinds.
    most: [u64; 2],
    /// When a frame was last seen, and how long each took.
    last: Instant,
    frames: Vec<Duration>,
    /// Since when nothing of the old is there.
    empty: Option<Instant>,
    /// Others that came before it was over.
    more: u32,
}

impl Change {
    fn new(what: &'static str, now: Instant, before: Memory) -> Change {
        Change { what, began: now, before, most: before.map_or([0; 2], |m| m.map(|[used, _]| used)), last: now, frames: Vec::new(), empty: None, more: 0 }
    }

    /// A frame ended; `left`: how many things of the old are still there. The line, once it is over.
    fn frame(&mut self, now: Instant, left: usize, memory: Memory) -> Option<String> {
        self.frames.push(now.saturating_duration_since(self.last));
        self.last = now;
        if let Some(memory) = memory {
            self.most = std::array::from_fn(|i| self.most[i].max(memory[i][0]));
        }
        self.empty = if left == 0 { self.empty.or(Some(now)) } else { None };
        let ago = now.saturating_duration_since(self.began);
        ((left == 0 && ago >= LEAST) || ago >= MOST).then(|| self.line(left, memory))
    }

    fn line(&mut self, left: usize, after: Memory) -> String {
        let mib = |bytes: u64| bytes >> 20;
        let memory = match self.before.zip(after) {
            Some(([card, pc], [card_after, pc_after])) => format!(
                "the card's memory {} MiB before, {} at most, {} after of {}; the PC's that it reads {}, {}, {}",
                mib(card[0]), mib(self.most[0]), mib(card_after[0]), mib(card_after[1]), mib(pc[0]), mib(self.most[1]), mib(pc_after[0])
            ),
            None => "Windows did not say how much memory there was".into(),
        };
        let old = match self.empty {
            Some(when) => format!("the old one's went back after {} ms", when.saturating_duration_since(self.began).as_millis()),
            None => format!("{left} things of the old one are still there"),
        };
        self.frames.sort_unstable();
        let of = |part: usize| self.frames[(self.frames.len() * part / 100).min(self.frames.len() - 1)].as_secs_f64() * 1000.0;
        let more = if self.more == 0 { String::new() } else { format!(" (and {} more meanwhile)", self.more) };
        format!(
            "{} changed{more}: {memory}; {old}; {} frames in {:.1} s, half within {:.1} ms, 99 of 100 within {:.1}, the longest {:.1}",
            self.what,
            self.frames.len(),
            self.last.saturating_duration_since(self.began).as_secs_f64(),
            of(50),
            of(99),
            of(100)
        )
    }
}

static NOW: Mutex<Option<Change>> = Mutex::new(None);
/// Whether there is one, for those who ask each frame.
static ON: AtomicBool = AtomicBool::new(false);

/// `what` was just left for another one.
pub(super) fn begins(what: &'static str) {
    let mut now = NOW.lock().unwrap_or_else(|e| e.into_inner());
    match now.as_mut() {
        Some(change) => change.more += 1,
        None => *now = Some(Change::new(what, Instant::now(), super::figures::memory())),
    }
    ON.store(true, Relaxed);
}

/// A frame ended. `left`: how many things of the old are still there.
pub(super) fn frame(left: impl FnOnce() -> usize) {
    if !ON.load(Relaxed) {
        return;
    }
    let mut now = NOW.lock().unwrap_or_else(|e| e.into_inner());
    let said = now.as_mut().and_then(|change| change.frame(Instant::now(), left(), super::figures::memory()));
    if let Some(line) = said {
        *now = None;
        ON.store(false, Relaxed);
        drop(now);
        tracing::info!("PC renderer: {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1 << 20;

    fn memory(card: u64, pc: u64) -> Memory {
        Some([[card * MIB, 8000 * MIB], [pc * MIB, 16000 * MIB]])
    }

    #[test]
    fn a_change_says_what_both_took_and_when_the_old_one_went() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut c = Change::new("the upscaler", start, memory(6000, 300));
        // Both are there, then the card is through with the old one.
        assert_eq!(c.frame(at(10), 3, memory(6900, 420)), None);
        assert_eq!(c.frame(at(90), 3, memory(6900, 420)), None);
        assert_eq!(c.frame(at(100), 0, memory(6100, 300)), None);
        for n in 2..=499 {
            assert_eq!(c.frame(at(n * 10 + 90), 0, memory(6100, 300)).is_some(), n * 10 + 90 >= 5000);
            if n * 10 + 90 >= 5000 { break }
        }
        let line = c.line(0, memory(6100, 300));
        for part in ["the upscaler changed: ", "6000 MiB before, 6900 at most, 6100 after of 8000", "300, 420, 300", "went back after 100 ms", "half within 10.0 ms", "the longest 80.0"] {
            assert!(line.contains(part), "{part}: {line}");
        }
    }

    #[test]
    fn what_does_not_go_is_said_as_well() {
        let start = Instant::now();
        let mut c = Change::new("the upscaler", start, None);
        c.more = 1;
        assert_eq!(c.frame(start + LEAST * 2, 2, None), None);
        let line = c.frame(start + MOST, 2, None).unwrap();
        assert!(line.contains("(and 1 more meanwhile)") && line.contains("2 things of the old one are still there") && line.contains("did not say"), "{line}");
    }
}
