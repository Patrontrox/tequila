// After Darner 7ff8c26d, GPL-3.0-or-later.
//! The light grid's program takes a tile's edges by the view's size, not by the whole number of tiles (`emit/by_hash/code.rs`, "Light grid").
//!
//! Here, not in `src/`: `emit/by_hash.rs` is among `larp_shader::sources`, and a test added to it would change the
//! key of every kept translation.

/// `by_hash::Code`, for the table's text.
struct Code {
    len: usize,
    fnv: u64,
    from: usize,
    to: usize,
    words: &'static [u32],
    every_host: bool,
}
const DEFRAG_SCAN: &[u32] = include!("../src/emit/by_hash/defrag_scan.rs");
const CODE: &[Code] = include!("../src/emit/by_hash/code.rs");

#[test]
fn a_tile_of_the_light_grid_has_its_edges_by_the_views_size() {
    assert!(!DEFRAG_SCAN.is_empty());
    let rules: Vec<_> = CODE.iter().filter(|r| (r.len, r.fnv) == (47232, 0xe7e7_54db_dba2_9163)).collect();
    let [rule] = rules[..] else { panic!("{} rules", rules.len()) };
    assert!(rule.every_host);
    // To the last byte of the stretch: nothing of the title's code is left standing half.
    assert_eq!(rule.words.len() * 4, rule.to - rule.from);
    // (The decoder reads up to an s_endpgm.)
    let code: Vec<u8> = rule.words.iter().chain(&[0xBF81_0000]).flat_map(|w| w.to_le_bytes()).collect();
    let text: Vec<String> = larp_shader::gfx10::decode(&code).unwrap().iter().map(|i| i.text(true)).collect();
    let at = |what: &str| text.iter().position(|t| t == what).unwrap_or_else(|| panic!("no {what} in {text:#?}"));
    // The view's size is read while the program still has the buffer it is in.
    assert!(at("s_buffer_load_dwordx2 s[44:45], s[16:19], 0x000044") < at("s_buffer_load_dwordx4 s[16:19], s[16:19], 0x00001c"));
    let loaded = text.iter().rposition(|t| t == "s_waitcnt lgkmcnt(0)").unwrap();
    for (size, over, edges) in [
        ("v_rcp_iflag_f32 v7, s44", "v_mul_legacy_f32 v7, lit(0x42000000), v7", ["v_mul_legacy_f32 v44, v6, v7", "v_mul_legacy_f32 v42, v5, v7 clamp"]),
        ("v_rcp_iflag_f32 v2, s45", "v_mul_legacy_f32 v2, lit(0x42000000), v2", ["v_mul_legacy_f32 v43, v4, v2", "v_mul_legacy_f32 v41, v11, v2 clamp"]),
    ] {
        assert!(loaded < at(size) && at(size) < at(over));
        assert!(edges.iter().all(|edge| at(over) < at(edge)));
    }
}
