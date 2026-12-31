//! What the player chooses for the sun's traced shadows, beside the engine's own quality of them:
//!
//! * **Softer shadow noise** (`softer_shadow_noise`): the blur over the shadows of leaves is two and a half times as wide
//!   (`shaders/replace/sun_leaf_alpha.hlsli`). The programs are told with the first of their constants.
//! * **More rays** ("Ray-traced sun shadows" at Ultra, which the engine draws as it does High): the tiled traces run in another form
//!   ([`super::pack::FINER`], `shaders/native-replace/finer`) with two rays for each of the usual one.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use super::pack::FINER;

static SOFTER: AtomicBool = AtomicBool::new(false);
static MORE: AtomicBool = AtomicBool::new(false);

/// `SUN_LEAF_SOFTER` of the programs.
const TOLD: u32 = 0x534f_4654;

/// The traces of the sun with fewer rays than pixels that go by a list of tiles: these have the finer form.
const TILED: [u64; 6] = [
    0xffd9_788b_a9fe_c033,
    0xa41f_0b55_3a07_e79d,
    0x693d_1d78_7d4a_22eb,
    0x22f3_f0f7_4693_bff9,
    0x7ec1_22fc_9eed_f367,
    0x2219_25bf_9ed4_e06e,
];

/// The others: with a ray for each pixel, or for the whole picture.
const OTHERS: [u64; 14] = [
    0x1250_dc06_56b3_c091,
    0x43ce_3255_529b_200a,
    0x8137_8347_8ebb_80e6,
    0xb1e1_f8b5_8b12_a8bb,
    0xa96b_b7e1_9625_fc8d,
    0xc2d3_fdef_fa83_9418,
    0x9701_445d_b7a7_e2f9,
    0x9ad3_5778_22ed_8af2,
    0xd50c_03da_6d93_5d87,
    0xf656_e96a_62bb_116b,
    0x534b_3645_dd34_4ab2,
    0x8816_46f6_29ed_5b13,
    0xe9c3_9e7e_fe3c_508d,
    0xfb51_5ca9_5d69_4c18,
];

pub(crate) fn soften(on: bool) {
    SOFTER.store(on, Relaxed);
}

/// The quality the player chose for the sun's traced shadows: Ultra has more rays.
pub(crate) fn quality(value: Option<f64>) {
    MORE.store(value.is_some_and(|v| v >= 3.0), Relaxed);
}

/// Whether trace `hash` is to run in its finer form.
pub(super) fn finer(hash: u64) -> bool {
    MORE.load(Relaxed) && TILED.contains(&hash)
}

/// What is to be compiled before play, by hash and form.
pub(super) fn wanted() -> Vec<(u64, u8)> {
    if MORE.load(Relaxed) { TILED.map(|hash| (hash, FINER)).to_vec() } else { Vec::new() }
}

/// The first word for a trace of the sun's.
pub(super) fn word(hash: u64) -> Option<u32> {
    (SOFTER.load(Relaxed) && (TILED.contains(&hash) || OTHERS.contains(&hash))).then_some(TOLD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_suns_traces_are_told_and_only_the_tiled_ones_get_more_rays() {
        let _alone = crate::settings::alone();
        soften(false);
        quality(Some(2.0));
        assert!(word(TILED[0]).is_none() && !finer(TILED[0]) && wanted().is_empty());
        soften(true);
        quality(Some(3.0));
        assert!(TILED.iter().chain(&OTHERS).all(|&hash| word(hash) == Some(TOLD)));
        assert!(TILED.iter().all(|&hash| finer(hash)) && !OTHERS.iter().any(|&hash| finer(hash)));
        assert!(word(1).is_none() && !finer(1));
        assert_eq!(wanted().len(), 6);
        soften(false);
        quality(None);
        assert!(word(TILED[0]).is_none() && wanted().is_empty());
    }

    /// The programs look for the same number.
    #[test]
    fn the_programs_know_the_word() {
        let text = include_str!("../../../../../shaders/replace/sun_leaf_alpha.hlsli");
        assert!(text.contains(&format!("SUN_LEAF_SOFTER = {TOLD:#x}u;")));
    }

    /// Each has its finer form there, which reads the same constants.
    #[test]
    #[ignore = "needs the pack of the game's programs"]
    fn the_finer_forms_are_in_the_real_pack() {
        use super::super::desc::Stage;
        let pack = super::super::pack::Pack::open(&super::super::pack::tests::real()).unwrap();
        for hash in TILED {
            let form = pack.second(hash, Stage::Compute, FINER).unwrap_or_else(|| panic!("{hash:016x}: no finer form"));
            form.unwrap_or_else(|why| panic!("{hash:016x}: {why}"));
        }
    }
}
