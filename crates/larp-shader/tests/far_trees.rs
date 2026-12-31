//! The rules of `by_hash/code.rs` for the batches of far trees and plants, held against each other.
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

/// CS_Slod_BatchCull and its siblings: the halves of a group meet before its first lane takes
/// the group off the batch's count, and again before that count is read, on hosts of 32-lane
/// waves only.
#[test]
fn slod_batches_wait_for_both_halves_of_a_group() {
    const BARRIER: u32 = 0xbf8a_0000;
    // The length and the key of the code, the patch before the branch, the wait after the count.
    const PROGRAMS: [(usize, u64, usize, usize); 6] = [
        (21376, 0x0d55_91d8_3a5a_8bcb, 0x4ee8, 0x4f30),
        (11136, 0x0454_e1ad_b35e_9aac, 0x26c8, 0x2710),
        (8832, 0x3038_4946_b5c4_c819, 0x1e74, 0x1eb0),
        (8832, 0x9b23_a084_7bc3_2624, 0x1e74, 0x1eb0),
        (19584, 0x3f88_2082_9385_7e16, 0x4808, 0x4850),
        (19584, 0xf37f_3f88_02d6_64ce, 0x4800, 0x4848),
    ];
    for (len, fnv, before, after) in PROGRAMS {
        let rules: Vec<&Code> = CODE.iter().filter(|r| r.len == len && r.fnv == fnv).collect();
        let [count, read] = rules[..] else {
            panic!("{fnv:#018x}: {} rules", rules.len());
        };
        assert_eq!((count.from, read.from, read.to), (before, after, after + 4), "{fnv:#018x}");
        // The code moves by the room of a dropped wait: it fills its stretch exactly.
        assert_eq!(count.to, before + 4 * count.words.len(), "{fnv:#018x}");
        assert!(count.to <= read.from && read.to <= len, "{fnv:#018x}");
        // Every lane waits: the barrier stands before exec is cut down to the first lane.
        assert_eq!(count.words[0], BARRIER, "{fnv:#018x}");
        assert_eq!(count.words[1] & 0xff80_ff00, 0xbe80_2400, "{fnv:#018x}: s_and_saveexec_b64");
        assert_eq!(read.words, [BARRIER], "{fnv:#018x}");
        // The other lanes' branch still passes the count, and not the second wait.
        assert_eq!(count.words[2] >> 16, 0xbf88, "{fnv:#018x}: s_cbranch_execz");
        let target = before + 12 + 4 * (count.words[2] & 0xffff) as usize;
        assert!((count.to..=read.from).contains(&target), "{fnv:#018x}: to {target:#x}");
        // A host with the console's waves keeps the title's code.
        assert!(!count.every_host && !read.every_host, "{fnv:#018x}");
    }
}
