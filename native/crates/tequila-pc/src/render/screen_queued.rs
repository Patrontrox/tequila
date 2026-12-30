//! How many of our pictures the card may have in front of it, where nothing else sees to that. A part of [`super`]; off by itself.
//!
//! With the card as the limit every frame waits in line behind others, and what the player did is as much older when it is shown. Reflex keeps the line
//! short, and [`tickhold`] does with it, but only where the driver has it: on AMD's and Intel's cards, and with `reflex` off, a present came back as
//! soon as Windows let it. With `LARP_PRESENTS_AHEAD=<1 to 3>` a present waits until the card has no more than so many of our pictures, its own
//! counted (for less latency without Reflex; 2 where 1 costs frames). With V-Sync no more than so many wait for the screen either ([`vblanks`]).
//!
//! The rule is that of Tequila's `crates/larp-gpu/src/host.rs` (`pace_presents`). Not with Reflex or Anti-Lag 2, nor with generated pictures or a window that is
//! Streamline's or Intel's: those have a pace of their own. A wait ends after [`LONGEST`] whatever the card does, and after [`ENOUGH`] such waits in a
//! row there are none any more: then what the card waits for comes from behind the present, and holding that back helps nobody.
use std::collections::VecDeque;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

use super::{Air, By};

const MOST: u32 = 3;
const LONGEST: Duration = Duration::from_millis(100);
const ENOUGH: u32 = 8;

/// What the player asks for. None: a present waits for nothing of this.
pub(super) fn asked() -> Option<u32> {
    static ASKED: OnceLock<Option<u32>> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let most = meant(std::env::var("LARP_PRESENTS_AHEAD").ok().as_deref());
        if let Some(most) = most {
            tracing::info!("pace: without Reflex and generated pictures the card gets no more than {most} of our pictures at a time");
        }
        most
    })
}

fn meant(said: Option<&str>) -> Option<u32> {
    said.and_then(|v| v.trim().parse::<u32>().ok()).filter(|&n| n != 0).map(|n| n.min(MOST))
}

struct Event(HANDLE);

// SAFETY: a handle of the process, for any of its threads.
unsafe impl Send for Event {}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: ours. (The window's lists have all run by then: no fence is to set it any more.)
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// The signals behind the pictures the card may still have, the oldest first.
#[derive(Default)]
pub(super) struct Queued {
    sent: VecDeque<(u64, By)>,
    event: Option<Event>,
    waits: u64,
    waited: Duration,
    /// Waits in a row that ended without what they were for.
    vain: u32,
}

impl Queued {
    /// Before the present of the picture that `n` in the queue of `by` is behind.
    pub(super) fn waits(&mut self, air: &Air, most: u32, n: u64, by: By) {
        if self.vain >= ENOUGH {
            return;
        }
        self.sent.push_back((n, by));
        let Some((n, by)) = oldest(&mut self.sent, most, |by| air.done(by)) else { return };
        let began = Instant::now();
        let there = self.until(|| air.done(by) >= n, |event| {
            // SAFETY: a fence of ours, and an event that lives until the card is through with all of the window's lists.
            unsafe { air.fences[by as usize].SetEventOnCompletion(n, event) }.is_ok()
        });
        self.waits += 1;
        self.waited += began.elapsed();
        if self.counts(there) {
            tracing::warn!("pace: {ENOUGH} presents in a row waited {LONGEST:?} for the card in vain: from here on none does (LARP_PRESENTS_AHEAD)");
            self.sent.clear();
        }
    }

    /// Something else has the pace: what was sent meanwhile is not known here.
    pub(super) fn rests(&mut self) {
        self.sent.clear();
        self.vain = if self.vain >= ENOUGH { ENOUGH } else { 0 };
    }

    /// For the screen's line in the log.
    pub(super) fn line(&self) -> String {
        if self.waits == 0 {
            return String::new();
        }
        let off = if self.vain >= ENOUGH { ", given up" } else { "" };
        format!("; {} presents waited for the card, {:.1} ms each{off}", self.waits, self.waited.as_secs_f64() * 1000.0 / self.waits as f64)
    }

    /// Whether that was one wait in vain too many.
    fn counts(&mut self, there: bool) -> bool {
        self.vain = if there { 0 } else { self.vain + 1 };
        self.vain >= ENOUGH
    }

    /// Until `done`, for [`LONGEST`] at the most: whether it is. `ask`: has the event set then.
    fn until(&mut self, done: impl Fn() -> bool, ask: impl FnOnce(HANDLE) -> bool) -> bool {
        if self.event.is_none() {
            // SAFETY: a plain creation.
            self.event = unsafe { CreateEventW(None, false, false, None) }.ok().map(Event);
        }
        let Some(event) = &self.event else { return true };
        let end = Instant::now() + LONGEST;
        if !ask(event.0) {
            return true;
        }
        // (The event may still be set for a wait that was over before the card was so far.)
        while !done() {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            // SAFETY: the event is ours. (Whole milliseconds, never none.)
            unsafe { WaitForSingleObject(event.0, left.as_millis() as u32 + 1) };
        }
        true
    }
}

/// The signal to wait for, so that the card has no more than `most` of `sent`. Those it is through with go.
fn oldest(sent: &mut VecDeque<(u64, By)>, most: u32, done: impl Fn(By) -> u64) -> Option<(u64, By)> {
    sent.retain(|&(n, by)| done(by) < n);
    let over = sent.len().checked_sub(most.max(1) as usize)?;
    sent.get(over.checked_sub(1)?).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_unless_a_number_is_named() {
        assert_eq!([None, Some(""), Some("0"), Some("off"), Some("-1")].map(meant), [None; 5]);
        assert_eq!([Some("1"), Some(" 2 "), Some("3"), Some("9")].map(meant), [Some(1), Some(2), Some(3), Some(3)]);
    }

    #[test]
    fn a_present_waits_for_the_one_that_leaves_so_many() {
        let sent = || VecDeque::from([(3, By::Engine), (5, By::Engine), (8, By::Window)]);
        let to = |most, engines, windows| {
            let mut sent = sent();
            let to = oldest(&mut sent, most, |by| if by == By::Engine { engines } else { windows });
            (to.map(|(n, _)| n), sent.len())
        };
        assert_eq!([to(1, 0, 0), to(2, 0, 0), to(3, 0, 0)], [(Some(5), 3), (Some(3), 3), (None, 3)]);
        assert_eq!([to(1, 3, 0), to(2, 3, 0)], [(Some(5), 2), (None, 2)], "the first is done");
        assert_eq!([to(1, 5, 0), to(1, 5, 8)], [(None, 1), (None, 0)]);
        assert_eq!(to(1, u64::MAX, u64::MAX), (None, 0), "a card that is gone holds nobody");
        assert_eq!(oldest(&mut VecDeque::from([(1, By::Engine)]), 1, |_| 0), None, "its own picture is never waited for");
    }

    #[test]
    fn a_wait_ends_with_the_card_or_without_it() {
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        use windows::Win32::System::Threading::SetEvent;
        static DONE: AtomicBool = AtomicBool::new(false);
        let mut q = Queued::default();
        let began = Instant::now();
        assert!(q.until(|| DONE.load(SeqCst), |event| {
            let event = event.0 as usize;
            std::thread::spawn(move || {
                // One that is too early, as an old wait's, and the right one.
                for done in [false, true] {
                    std::thread::sleep(Duration::from_millis(10));
                    DONE.store(done, SeqCst);
                    // SAFETY: the event lives as long as the test.
                    unsafe { SetEvent(HANDLE(event as *mut _)) }.unwrap();
                }
            });
            true
        }));
        assert!(began.elapsed() >= Duration::from_millis(18));
        let began = Instant::now();
        assert!(!q.until(|| false, |_| true));
        assert!(began.elapsed() >= LONGEST);
        assert!(q.until(|| false, |_| false), "nobody would wake it");
    }

    #[test]
    fn it_gives_up_only_after_many_in_a_row() {
        let mut q = Queued::default();
        assert!((1..ENOUGH).all(|_| !q.counts(false)));
        assert!(!q.counts(true));
        assert!((1..ENOUGH).all(|_| !q.counts(false)));
        assert!(q.counts(false));
        q.rests();
        assert_eq!(q.vain, ENOUGH, "for good");
    }
}
