//! The quick card's third page: which effect a fault in the picture comes from, and what each costs here.
//!
//! The player's picture stays as it is but for one effect, the one the cursor is on, which is off for as long. So a trail behind a car or a black wall is
//! gone at the row whose effect draws it; Home marks that row. Left and right take the effect back in and out in the same place. Beside each row
//! stands how fast the engine's own frames came without that effect (generated pictures do not count), and how much shorter a frame was.
//!
//! End measures by itself, for a player who stands still: the player's picture, a row, the player's picture, the next row and so on. A row is held against the
//! turns right before and after it, so that a scene that slowly gets heavier says nothing for or against an effect.
//!
//! All of it lasts until the page is left. Nothing goes to `settings.ini`; the log has what was found.
use std::time::{Duration, Instant};

use larp_core::i18n;
use tequila_overlay::overlay::{Band, Panel, Row, Span, Tone};

use super::{Pick, now, try_value};
use crate::render::{frames, renewed};
use crate::settings;

/// How an effect goes off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// It does not: the player's picture.
    Yours,
    Setting(&'static str),
    /// [`renewed::turn_light`]: the switch in the settings counts at the next start only.
    SteadyLight,
}

/// The rows, each with its text (a name that is the same everywhere stands for itself).
const ROWS: [(&str, Way); 8] = [
    ("quick.check.yours", Way::Yours),
    ("setting.frame_generation.label", Way::Setting("frame_generation")),
    ("DLSS 5", Way::Setting("neural_rendering")),
    ("setting.steady_indirect_light.label", Way::SteadyLight),
    ("look.start.path_tracing.label", Way::Setting("path_tracing")),
    ("setting.ray_reconstruction.label", Way::Setting("ray_reconstruction")),
    ("look.start.standalone_rtao.label", Way::Setting("standalone_rtao")),
    ("setting.motion_blur.label", Way::Setting("motion_blur")),
];

/// After a change the picture and the frame rate need so long to settle, and in a turn of the measuring so long is counted then.
const SETTLES: Duration = Duration::from_secs(3);
const COUNTS: Duration = Duration::from_secs(6);
/// With fewer frames a row says nothing, and so many of the last are kept.
const LEAST: usize = 60;
const KEPT: usize = 6_000;
/// A frame that took so many times the middle one is a hitch: it would hide what an effect costs.
const ODD: f32 = 3.0;

/// The middle of what frames took, without hitches: their mean in milliseconds.
fn mean(times: &[f32]) -> Option<f64> {
    let mut sorted = times.to_vec();
    sorted.sort_unstable_by(f32::total_cmp);
    let most = sorted.get(sorted.len() / 2)? * ODD;
    let kept = &sorted[..sorted.partition_point(|&t| t <= most)];
    let mean = kept.iter().map(|&t| f64::from(t)).sum::<f64>() / kept.len().max(1) as f64;
    (times.len() >= LEAST && mean > 0.0).then_some(mean)
}

/// What the measuring goes through: the player's picture before, between and after the rows.
fn plan(rows: impl Iterator<Item = usize>) -> Vec<usize> {
    std::iter::once(0).chain(rows.filter(|&row| row != 0).flat_map(|row| [row, 0])).collect()
}

/// The measuring under way.
#[derive(Default)]
struct Round {
    plan: Vec<usize>,
    /// What a frame took in each turn so far.
    said: Vec<Option<f64>>,
}

impl Round {
    fn row(&self) -> Option<usize> {
        self.plan.get(self.said.len()).copied()
    }

    /// How much less a frame took at a row than in the turns beside it.
    fn saved(&self) -> impl Iterator<Item = (usize, f64)> {
        let of = |turn: usize| self.said.get(turn).copied().flatten();
        self.plan.iter().enumerate().skip(1).step_by(2).filter_map(move |(turn, &row)| Some((row, (of(turn - 1)? + of(turn + 1)?) / 2.0 - of(turn)?)))
    }
}

/// The page while it shows.
pub(super) struct Check {
    pub(super) cursor: usize,
    /// The row's effect is in again for now.
    with: bool,
    /// What the player had, of the setting that is off now.
    was: Option<(&'static str, Pick)>,
    since: Instant,
    /// The frames there had been when the counting began.
    counted: Option<u64>,
    took: [Vec<f32>; ROWS.len()],
    saved: [Option<f64>; ROWS.len()],
    marked: [bool; ROWS.len()],
    round: Option<Round>,
}

impl Check {
    pub(super) fn begin(at: Instant) -> Self {
        Self { cursor: 0, with: false, was: None, since: at, counted: None, took: Default::default(), saved: Default::default(), marked: Default::default(), round: None }
    }

    /// Whether the row's effect is on in the player's picture, and may go off.
    fn can(row: usize) -> bool {
        match ROWS[row].1 {
            Way::Yours => true,
            Way::SteadyLight => renewed::light_turns() && renewed::light_is_steady(),
            Way::Setting(key) => {
                let later = super::def_of(key).is_none_or(|def| matches!(settings::when_of(def), larp_game::settings::When::Start(_)));
                let fixed = settings::shown().iter().any(|s| s.def.key == key && s.fixed.is_some());
                !later && !fixed && now(key).is_some_and(|(_, _, text)| text != "off")
            }
        }
    }

    /// The player's picture again.
    fn back(&mut self) {
        renewed::turn_light(false);
        if let Some((key, pick)) = self.was.take() {
            _ = settings::try_pick(key, pick);
        }
    }

    /// The picture without the row's effect, or with it.
    fn show(&mut self, row: usize, with: bool, at: Instant) {
        self.back();
        (self.cursor, self.with) = (row, with);
        (self.since, self.counted) = (at, None);
        if with || !Self::can(row) {
            return;
        }
        match ROWS[row].1 {
            Way::Yours => {}
            Way::SteadyLight => renewed::turn_light(true),
            Way::Setting(key) => {
                self.was = now(key).map(|(pick, ..)| (key, pick));
                try_value(key, "off");
            }
        }
    }

    pub(super) fn go(&mut self, down: bool, at: Instant) {
        self.round = None;
        let n = ROWS.len();
        self.show((self.cursor + if down { 1 } else { n - 1 }) % n, false, at);
    }

    /// The effect in or out in the same place.
    pub(super) fn blink(&mut self, at: Instant) {
        self.round = None;
        self.show(self.cursor, !self.with, at);
    }

    pub(super) fn mark(&mut self) {
        self.marked[self.cursor] ^= self.cursor != 0;
    }

    /// Measures all rows by itself, or stops that.
    pub(super) fn measure(&mut self, at: Instant) {
        if self.round.take().is_some() {
            return self.show(0, false, at);
        }
        self.back();
        self.took = Default::default();
        self.saved = Default::default();
        self.round = Some(Round { plan: plan((1..ROWS.len()).filter(|&row| Self::can(row))), said: Vec::new() });
        self.show(0, false, at);
    }

    /// Looks at the frames there have been since the last look.
    pub(super) fn turn(&mut self, at: Instant) {
        let gone = at.saturating_duration_since(self.since);
        if gone < SETTLES {
            return;
        }
        let drawn = frames::now();
        let Some(before) = self.counted.replace(drawn) else { return };
        let new = drawn.saturating_sub(before) as usize;
        if new != 0 && frames::world_drawn() {
            let all = frames::last_minute();
            self.count(&all[all.len().saturating_sub(new)..]);
        }
        if self.round.is_some() && gone >= SETTLES + COUNTS {
            self.next(at);
        }
    }

    fn count(&mut self, new: &[f32]) {
        let row = if self.with || !Self::can_now(self) { 0 } else { self.cursor };
        let took = &mut self.took[row];
        took.extend_from_slice(new);
        let old = took.len().saturating_sub(KEPT);
        took.drain(..old);
    }

    /// Whether the picture is without the row's effect now.
    fn can_now(&self) -> bool {
        match ROWS[self.cursor].1 {
            Way::Yours => true,
            Way::SteadyLight => Self::can(self.cursor),
            Way::Setting(_) => self.was.is_some(),
        }
    }

    /// The next turn of the measuring, or its end.
    fn next(&mut self, at: Instant) {
        let Some(round) = &mut self.round else { return };
        let row = self.cursor;
        // (Each turn by itself: the player's picture has several.)
        let turn = std::mem::take(&mut self.took[row]);
        round.said.push(mean(&turn));
        if row != 0 || round.row().is_none() {
            self.took[row] = turn;
        }
        match round.row() {
            Some(row) => self.show(row, false, at),
            None => {
                for (row, saved) in round.saved().collect::<Vec<_>>() {
                    self.saved[row] = Some(saved);
                }
                self.round = None;
                self.say();
                self.show(0, false, at);
            }
        }
    }

    /// By how much a frame is shorter without a row's effect: as the measuring found, else against all there is of the player's picture.
    fn shorter(&self, row: usize) -> Option<f64> {
        (row != 0).then(|| self.saved[row].or_else(|| Some(mean(&self.took[0])? - mean(&self.took[row])?))).flatten()
    }

    fn say(&self) {
        for (row, (_, way)) in ROWS.iter().enumerate() {
            let Some(ms) = mean(&self.took[row]) else { continue };
            let what = match way {
                Way::Yours => "the player's picture".to_owned(),
                Way::Setting(key) => format!("without {key}"),
                Way::SteadyLight => "without steady_indirect_light".to_owned(),
            };
            let less = self.shorter(row).map_or_else(String::new, |less| format!(", a frame {less:.1} ms shorter"));
            let how = if self.saved[row].is_some() { " (measured in turns)" } else { "" };
            let marked = if self.marked[row] { "; the player marked it: the fault is gone here" } else { "" };
            tracing::info!("quick card: check: {what}: {:.1} fps of the engine's own, {ms:.1} ms{less}{how}{marked}", 1000.0 / ms);
        }
        for (_, way) in ROWS.iter().enumerate().filter(|(row, _)| self.marked[*row] && mean(&self.took[*row]).is_none()).map(|(_, row)| row) {
            tracing::info!("quick card: check: {way:?}: the player marked it: the fault is gone here");
        }
    }

    /// The page is left.
    pub(super) fn end(mut self) {
        self.back();
        self.say();
    }

    fn value(&self, row: usize) -> String {
        if row != 0 && row != self.cursor && !Self::can(row) || row != 0 && row == self.cursor && !self.with && !self.can_now() {
            return i18n::text("quick.check.is_off").to_owned();
        }
        let Some(ms) = mean(&self.took[row]) else {
            return if row == self.cursor { "..." } else { "-" }.to_owned();
        };
        match self.shorter(row) {
            Some(less) => format!("{:.1} fps  {:+.1} ms", 1000.0 / ms, -less),
            None => format!("{:.1} fps", 1000.0 / ms),
        }
    }

    pub(super) fn panel(&self, tabs: Vec<String>, active_tab: usize) -> Panel {
        let span = |column, tone, text| Span { column, tone, text };
        let mut rows: Vec<Row> = (0..ROWS.len())
            .map(|row| {
                let label = i18n::text(ROWS[row].0);
                Row {
                    band: if row == self.cursor { Band::Selected } else { Band::Plain },
                    spans: vec![
                        span(0, Tone::Text, if self.marked[row] { format!("• {label}") } else { label.to_owned() }),
                        span(1, Tone::Value, self.value(row)),
                    ],
                }
            })
            .collect();
        let hint = match &self.round {
            Some(round) => i18n::format("quick.check.measuring", &[&(round.said.len() + 1).min(round.plan.len()), &round.plan.len()]),
            None => i18n::text("quick.check.keys").to_owned(),
        };
        // (The card's last line.)
        rows.push(Row { band: Band::Title, spans: vec![span(0, Tone::Dim, hint)] });
        Panel { columns: 52, rows, tabs, active_tab }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_a_setting_that_can_be_off_and_has_its_text() {
        for (text, way) in ROWS {
            assert!(text == "DLSS 5" || i18n::text(text) != text, "{text}");
            if let Way::Setting(key) = way {
                assert!(settings::named(key, "off").is_ok(), "{key}");
            }
        }
        assert_eq!(ROWS[0].1, Way::Yours);
    }

    #[test]
    fn a_hitch_does_not_hide_what_a_frame_takes() {
        let mut times = vec![30.0; 200];
        times.extend([280.0, 410.0]);
        assert_eq!(mean(&times), Some(30.0));
        assert_eq!(mean(&times[..LEAST - 1]), None);
        assert_eq!(mean(&[]), None);
    }

    #[test]
    fn a_scene_that_gets_heavier_says_nothing_for_an_effect() {
        let plan = plan([1, 3].into_iter());
        assert_eq!(plan, [0, 1, 0, 3, 0]);
        // A millisecond more each turn; the first effect costs four, the second none.
        let said = plan.iter().enumerate().map(|(turn, &row)| Some(30.0 + turn as f64 - if row == 1 { 4.0 } else { 0.0 })).collect();
        let round = Round { plan, said };
        assert_eq!(round.saved().collect::<Vec<_>>(), [(1, 4.0), (3, 0.0)]);
        assert_eq!(round.row(), None);
        let torn = Round { plan: super::plan([1].into_iter()), said: vec![Some(30.0), None, Some(30.0)] };
        assert_eq!(torn.saved().count(), 0);
    }

    #[test]
    fn a_row_is_off_only_while_it_shows_and_the_file_stays() {
        let _one = settings::alone();
        let folder = std::env::temp_dir().join(format!("tequila-quick-check-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("settings.ini");
        let first = "[picture]\nneural_rendering = on\nframe_generation = 6x\nmotion_blur = off\n";
        std::fs::write(&file, first).unwrap();
        settings::load(file.clone());
        let is = |key: &str| now(key).unwrap().2;
        let at = Instant::now();
        let place = |of: Way| ROWS.iter().position(|row| row.1 == of).unwrap();
        let mut check = Check::begin(at);

        check.go(true, at);
        assert_eq!([is("frame_generation"), is("neural_rendering")], ["off", "on"]);
        check.blink(at);
        assert_eq!(is("frame_generation"), "6x");
        check.count(&[30.0; LEAST]);
        assert_eq!([check.took[0].len(), check.took[1].len()], [LEAST, 0], "with the effect it is the player's picture");
        check.blink(at);
        check.count(&[25.0; LEAST]);
        assert_eq!(check.shorter(1), Some(5.0));
        assert!(check.value(1).ends_with("fps  -5.0 ms"), "{}", check.value(1));
        check.go(true, at);
        assert_eq!([is("frame_generation"), is("neural_rendering")], ["6x", "off"]);
        check.mark();
        assert!(check.marked[2]);

        // What is off already cannot go off, and is not measured.
        check.show(place(Way::Setting("motion_blur")), false, at);
        assert!(check.was.is_none() && !Check::can(check.cursor));
        check.measure(at);
        assert_eq!(check.round.as_ref().unwrap().plan[..5], [0, 1, 0, 2, 0]);
        for _ in 0..5 {
            check.count(&[if check.cursor == 1 { 24.0 } else { 30.0 }; LEAST]);
            check.next(at);
        }
        assert!(check.round.is_none() && check.cursor == 0);
        assert_eq!([check.shorter(1), check.shorter(2)], [Some(6.0), Some(0.0)]);
        check.measure(at);
        check.go(true, at);
        assert!(check.round.is_none() && check.shorter(1).is_none(), "a key of the player's ends it");
        check.measure(at);
        check.measure(at);
        assert!(check.round.is_none() && check.cursor == 0);
        assert_eq!([is("frame_generation"), is("neural_rendering")], ["6x", "on"], "the player's again");
        check.go(true, at);
        check.end();
        assert_eq!(is("frame_generation"), "6x");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), first);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    #[ignore = "paints the page into the folder TEQUILA_TEST_CARD"]
    fn the_page_painted() {
        let folder = std::path::PathBuf::from(std::env::var("TEQUILA_TEST_CARD").unwrap());
        let _one = settings::alone();
        let mut check = Check::begin(Instant::now());
        (check.cursor, check.with) = (1, true);
        check.marked[3] = true;
        for (row, ms) in [(0, 37.0), (1, 34.5), (3, 35.2)] {
            check.took[row] = vec![ms; LEAST];
        }
        // (In every language: the last line has to fit.)
        for (language, _) in i18n::languages() {
            i18n::set_language(Some(language));
            let size = [2560, 1440];
            tequila_overlay::overlay::show_at_bottom(check.panel(vec!["DLSS 5".into(), "PRO / RT".into(), i18n::text("quick.check.tab").into()], 2));
            let laid = tequila_overlay::overlay::lay(size);
            let image = &laid[0].image;
            let mut all = format!("P6 {} {} 255\n", image.size[0], image.size[1]).into_bytes();
            all.extend(image.texels.iter().flat_map(|t| { let [b, g, r, _] = t.to_le_bytes(); [r, g, b] }));
            std::fs::write(folder.join(format!("card-{language}.ppm")), all).unwrap();
        }
        i18n::set_language(Some("en"));
    }
}
