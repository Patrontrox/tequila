//! Who holds the game's ticks where DLSS makes two pictures or more to a frame by itself (an RTX 50 at 3x and above): found out in play.
//!
//! The driver's sleep has no margin, and what it costs with one picture to a frame was measured ([`super::tickhold`]): the card stands without work for a
//! part of each frame. With more pictures nobody has measured it, and the cards differ, so the ticks were always the driver's there. Now both take
//! turns, in the order driver, hold, hold, driver and the other way round, so that a scene that slowly gets heavier says nothing for either. Four turns
//! are one comparison. The hold gets the ticks if the engine's own frames come faster with it, by more than the comparisons differ from each other,
//! and are not done much later after their tick; in every other case they stay the driver's, as before.
//!
//! This is only the reckoning; [`super::tickhold`] feeds it, [`super::reflex`] goes by it. `LARP_PC_REFLEX_MFG`: `auto` (without it), `driver`, `hold`.

/// The frames of a turn, and those at its beginning that do not count: they were on their way before it.
const FRAMES: usize = 200;
const SETTLES: usize = 40;
/// A frame that took so many times the turn's middle one is somebody else's doing.
const ODD: i64 = 3;
/// Where the driver's two turns, or the hold's, differ by more than this part the scene changed, and the comparison says nothing.
const CHANGED: f64 = 0.12;
/// The comparisons it takes at least, those after which it ends undecided, and how many may be thrown away.
const LEAST: usize = 3;
const MOST: usize = 8;
const TRIES: usize = 20;
/// How many standard errors the difference has to be, and what the hold has to win: this part of a frame's time.
const SURE: f64 = 2.5;
const WINS: f64 = 0.02;
/// By how much later after its tick a frame may be done with it.
const LATER: f64 = 0.08;
/// One comparison this bad for the hold is enough.
const FAR_WORSE: f64 = 0.20;
/// So many frames after an answer it is looked at again; twice as many each time.
const AGAIN: u64 = 20_000;

/// One turn: how long a frame took, and how long after its tick the card was done with it.
#[derive(Clone, Copy, Debug)]
struct Turn {
    time: f64,
    late: f64,
}

#[derive(Default)]
pub(super) struct Trial {
    /// What was reckoned with: how many pictures to a frame.
    each: u32,
    /// The turn of the comparison (0 to 3), and whether it began with the hold.
    turn: usize,
    turned: bool,
    /// The frames of this turn, those left out as well.
    seen: usize,
    frames: Vec<(i64, i64)>,
    turns: Vec<Turn>,
    /// What each comparison said: the logarithms of the hold's part of the driver's time, and of its lateness.
    said: Vec<[f64; 2]>,
    tried: usize,
    /// The answer, the frames since, and how often there was one.
    answer: Option<bool>,
    since: u64,
    answers: u32,
}

fn mean(of: impl ExactSizeIterator<Item = f64>) -> f64 {
    let n = of.len().max(1);
    of.sum::<f64>() / n as f64
}

fn turn_of(frames: &[(i64, i64)]) -> Option<Turn> {
    let mut times: Vec<_> = frames.iter().map(|f| f.0).collect();
    times.sort_unstable();
    let odd = times.get(times.len() / 2)? * ODD;
    let kept: Vec<_> = frames.iter().filter(|f| f.0 <= odd).collect();
    let turn = Turn { time: mean(kept.iter().map(|f| f.0 as f64)), late: mean(kept.iter().map(|f| f.1 as f64)) };
    (turn.time > 0.0 && turn.late > 0.0).then_some(turn)
}

impl Trial {
    /// Whether the hold has the ticks now.
    pub(super) fn holds(&self) -> bool {
        self.answer.unwrap_or_else(|| self.turned != matches!(self.turn, 1 | 2))
    }

    /// Still taking turns.
    pub(super) fn runs(&self) -> bool {
        self.answer.is_none()
    }

    /// Another number of pictures, or another frame rate: what was found out does not count for it.
    pub(super) fn begin(&mut self, each: u32) {
        *self = Self { each, ..Self::default() };
    }

    /// Something else than play (a menu, a loading screen, another window, a frame limit): the comparison begins anew.
    pub(super) fn disturbed(&mut self) {
        (self.turn, self.seen) = (0, 0);
        self.frames.clear();
        self.turns.clear();
    }

    /// The hold cannot do it here: presents stand whatever it does, or it locked the title at half its rate.
    pub(super) fn fails(&mut self, why: &str) -> Option<String> {
        (self.answer != Some(false)).then(|| self.answered(false, why))
    }

    fn answered(&mut self, hold: bool, why: &str) -> String {
        self.disturbed();
        (self.answer, self.since) = (Some(hold), 0);
        self.answers += 1;
        let n = self.said.len();
        let [time, late] = [0, 1].map(|i| 100.0 * (mean(self.said.iter().map(|s| s[i])).exp() - 1.0));
        self.said.clear();
        self.tried = 0;
        let whose = if hold { "the hold keeps the ticks" } else { "the driver keeps the ticks" };
        let found = match n {
            0 => String::new(),
            _ => format!(". In {n} comparisons the time of a frame was {time:+.1} % with the hold against the driver's sleep, and from its tick to its end {late:+.1} %"),
        };
        format!("Reflex with {} pictures to a frame: {whose} ({why}){found}", self.each + 1)
    }

    /// The card is done with a frame: `took` after the one before it and `late` after its tick, in microseconds. What there is to say.
    pub(super) fn frame(&mut self, took: i64, late: i64) -> Option<String> {
        if self.answer.is_some() {
            self.since += 1;
            if self.since >= AGAIN << self.answers.saturating_sub(1).min(8) {
                (self.answer, self.since) = (None, 0);
            }
            return None;
        }
        self.seen += 1;
        if self.seen > SETTLES {
            self.frames.push((took, late));
        }
        if self.seen < FRAMES {
            return None;
        }
        let turn = turn_of(&self.frames);
        self.frames.clear();
        self.seen = 0;
        let Some(turn) = turn else {
            self.disturbed();
            return None;
        };
        self.turns.push(turn);
        self.turn += 1;
        if self.turn < 4 {
            return None;
        }
        let of = [self.turns[0], self.turns[1], self.turns[2], self.turns[3]];
        let began_with_hold = self.turned;
        self.turns.clear();
        (self.turn, self.turned) = (0, !self.turned);
        self.compare(of, began_with_hold)
    }

    fn compare(&mut self, [a, b, c, d]: [Turn; 4], began_with_hold: bool) -> Option<String> {
        let ([driver, driver2], [hold, hold2]) = if began_with_hold { ([b, c], [a, d]) } else { ([a, d], [b, c]) };
        self.tried += 1;
        let apart = |x: Turn, y: Turn| (x.time / y.time).ln().abs();
        if apart(driver, driver2).max(apart(hold, hold2)) <= CHANGED {
            let part = |of: fn(Turn) -> f64| ((of(hold) + of(hold2)) / (of(driver) + of(driver2))).ln();
            let time = part(|t| t.time);
            self.said.push([time, part(|t| t.late)]);
            if time > FAR_WORSE {
                return Some(self.answered(false, "frames took far longer with the hold"));
            }
        }
        self.decide()
    }

    fn decide(&mut self) -> Option<String> {
        let n = self.said.len();
        let ends = n >= MOST || self.tried >= TRIES;
        if n < LEAST {
            return ends.then(|| self.answered(false, "the scene changed too much to tell"));
        }
        let [time, late] = [0, 1].map(|i| mean(self.said.iter().map(|s| s[i])));
        let apart = self.said.iter().map(|s| (s[0] - time).powi(2)).sum::<f64>() / (n - 1) as f64;
        let sure = time.abs() > SURE * (apart / n as f64).sqrt();
        if sure && time < -WINS {
            return Some(match late <= LATER {
                true => self.answered(true, "it is faster"),
                false => self.answered(false, "the hold is faster, but adds too much latency"),
            });
        }
        if sure && time > WINS {
            return Some(self.answered(false, "it is faster"));
        }
        ends.then(|| self.answered(false, "no difference worth it"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays `frames` frames; `cost` says what one takes with the hold or without, by its number. What was said last.
    fn play(trial: &mut Trial, frames: usize, cost: impl Fn(bool, usize) -> (i64, i64)) -> Option<String> {
        (0..frames).filter_map(|i| {
            let (took, late) = cost(trial.holds(), i);
            // (From frame to frame it goes up and down a little.)
            trial.frame(took + (i as i64 * 7919) % 1_500 - 750, late)
        })
        .last()
    }

    fn new() -> Trial {
        let mut trial = Trial::default();
        trial.begin(2);
        trial
    }

    #[test]
    fn it_begins_with_the_driver_and_both_get_as_many_turns() {
        let mut trial = new();
        assert!(!trial.holds() && trial.runs());
        let mut whose = Vec::new();
        for _ in 0..8 {
            whose.push(trial.holds());
            play(&mut trial, FRAMES, |_, _| (28_000, 60_000));
        }
        assert_eq!(whose, [false, true, true, false, true, false, false, true]);
    }

    #[test]
    fn a_faster_hold_gets_the_ticks() {
        let mut trial = new();
        let said = play(&mut trial, FRAMES * 4 * LEAST, |hold, _| if hold { (25_500, 58_000) } else { (28_500, 60_000) }).unwrap();
        assert!(trial.holds() && !trial.runs(), "{said}");
        assert!(said.contains("3 pictures") && said.contains("the hold keeps") && said.contains("-10.5 %"), "{said}");
    }

    #[test]
    fn a_slower_or_equal_hold_does_not() {
        for with in [28_500, 28_400, 30_000] {
            let mut trial = new();
            let said = play(&mut trial, FRAMES * 4 * MOST, |hold, _| (if hold { with } else { 28_500 }, 60_000));
            assert!(!trial.holds() && !trial.runs(), "{with}: {said:?}");
        }
    }

    #[test]
    fn frames_are_not_bought_with_latency() {
        let mut trial = new();
        let said = play(&mut trial, FRAMES * 4 * MOST, |hold, _| if hold { (26_000, 72_000) } else { (28_500, 60_000) }).unwrap();
        assert!(!trial.holds() && said.contains("latency"), "{said}");
    }

    #[test]
    fn a_hold_that_halves_the_rate_is_out_after_one_comparison() {
        let mut trial = new();
        assert!(play(&mut trial, FRAMES * 4, |hold, _| (if hold { 51_000 } else { 28_500 }, 60_000)).is_some());
        assert!(!trial.holds() && !trial.runs());
    }

    #[test]
    fn a_scene_that_gets_heavier_speaks_for_nobody() {
        // By a half over the whole of it, and no difference between the two.
        let mut trial = new();
        play(&mut trial, FRAMES * 4 * MOST, |_, i| (24_000 + (12_000 * i / (FRAMES * 4 * MOST)) as i64, 60_000));
        assert!(!trial.holds() && !trial.runs());
        // And one with a difference still shows it.
        let mut trial = new();
        play(&mut trial, FRAMES * 4 * MOST, |hold, i| {
            let scene = 24_000 + (12_000 * i / (FRAMES * 4 * MOST)) as i64;
            (if hold { scene * 9 / 10 } else { scene }, 60_000)
        });
        assert!(trial.holds() && !trial.runs());
    }

    #[test]
    fn long_frames_do_not_decide() {
        let mut trial = new();
        let cost = |hold: bool, i: usize| match (i % 90, hold) {
            (0, false) => (280_000, 300_000),
            (_, true) => (28_600, 60_000),
            _ => (28_500, 60_000),
        };
        play(&mut trial, FRAMES * 4 * MOST, cost);
        assert!(!trial.holds() && !trial.runs());
    }

    #[test]
    fn what_disturbs_it_or_makes_it_fail() {
        let mut trial = new();
        play(&mut trial, FRAMES * 2, |_, _| (28_000, 60_000));
        assert!(trial.holds());
        trial.disturbed();
        assert!(!trial.holds() && trial.runs(), "from the driver's turn on");
        assert!(trial.fails("presents stand").is_some() && trial.fails("presents stand").is_none());
        assert!(!trial.holds() && !trial.runs());
        trial.begin(3);
        assert!(trial.runs(), "another number of pictures");
    }

    #[test]
    fn an_answer_is_looked_at_again_ever_more_seldom() {
        let mut trial = new();
        for times in 0..3 {
            while trial.runs() {
                play(&mut trial, 1, |hold, _| (if hold { 25_000 } else { 28_000 }, 60_000));
            }
            assert!(trial.holds());
            let mut frames = 0;
            while !trial.runs() {
                trial.frame(25_000, 60_000);
                frames += 1;
            }
            assert_eq!(frames, AGAIN << times);
        }
    }
}
