//! `tupdate` against the detours of `sync`. (Apart from `tupdate.rs`, which the native version takes too, without `sync`.)

use crate::tupdate::{ORIG96, PATCH_RANGES};

#[test]
fn patch_ranges_only_overlap_the_sync_streaming_bit_detour() {
    assert_eq!(
        PATCH_RANGES,
        &[
            ("tupdate_prefetch", 0x4eea9a0, 0x4eea9a0 + 205),
            ("anim_lpt_prio", 0x7487b, 0x74882),
            ("stream_bit_test_or", 0x4d9edf0, 0x4d9edf0 + 96),
        ]
    );
    // Tequila's sync.rs has no TARGET_RANGES table: its public detour
    // RVAs, each a 5-byte `jmp rel32`.
    use crate::sync::{
        CRIT_SECTION_LOCK_FAST_RVA, CRIT_SECTION_LOCK_RVA, CRIT_SECTION_UNLOCK_RVA,
        MARK_STREAMING_BIT_RVA, MARK_STREAMING_RAW_RVA, MPMC_DRAIN_QUEUE_RVA,
        MPMC_PRIORITY_POP_RVA, MPMC_PRIORITY_PUSH_RVA, NODE_SPIN_LOCK_RVA,
        NODE_SPIN_TRY_LOCK_RVA, RWLOCK_ACQ_READ_RVA, RWLOCK_ACQ_WRITE_RVA,
        RWLOCK_REL_READ_RVA, RWLOCK_REL_SHARED_DIRECT_RVA, RWLOCK_REL_WRITE_RVA,
        WAIT_GFX_FLUSH_RVA,
    };
    let sync_ranges: Vec<(&str, usize, usize)> = [
        ("vic_CriticalSectionLock", CRIT_SECTION_LOCK_RVA),
        ("CriticalSectionLockFast", CRIT_SECTION_LOCK_FAST_RVA),
        ("NodeSpinLock", NODE_SPIN_LOCK_RVA),
        ("NodeSpinTryLock", NODE_SPIN_TRY_LOCK_RVA),
        ("vic_CriticalSectionUnlock", CRIT_SECTION_UNLOCK_RVA),
        ("MpmcPriorityPop", MPMC_PRIORITY_POP_RVA),
        ("MpmcPriorityPush", MPMC_PRIORITY_PUSH_RVA),
        ("MpmcDrainQueue", MPMC_DRAIN_QUEUE_RVA),
        ("vic_MarkStreamingBit", MARK_STREAMING_BIT_RVA),
        ("vic_MarkStreamingBitRaw", MARK_STREAMING_RAW_RVA),
        ("RwLockAcquireRead", RWLOCK_ACQ_READ_RVA),
        ("RwLockAcquireWrite", RWLOCK_ACQ_WRITE_RVA),
        ("RwLockReleaseRead", RWLOCK_REL_READ_RVA),
        ("RwLockReleaseWrite", RWLOCK_REL_WRITE_RVA),
        ("RwLockReleaseSharedDirect", RWLOCK_REL_SHARED_DIRECT_RVA),
        ("WaitGfxFlush", WAIT_GFX_FLUSH_RVA),
    ]
    .into_iter()
    .map(|(name, rva)| (name, rva, rva + 5))
    .collect();
    let mut overlaps = Vec::new();
    for &(ours, start, end) in PATCH_RANGES {
        for &(theirs, other_start, other_end) in &sync_ranges {
            if start < other_end && other_start < end {
                overlaps.push((ours, theirs));
            }
        }
    }
    assert_eq!(
        overlaps,
        [("stream_bit_test_or", "vic_MarkStreamingBitRaw")]
    );
}

#[test]
fn the_streaming_bit_begins_as_sync_has_it() {
    assert_eq!(&ORIG96[..crate::sync::MARK_STREAMING_RAW_PROLOGUE.len()], crate::sync::MARK_STREAMING_RAW_PROLOGUE);
}
