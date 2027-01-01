# Tests that fail on the CI's software card

On GitHub's Windows machines 21 of some 3,650 tests of `tequila-pc` fail at every run. This says of each why, so that a new failure is not taken for an old one.
Read from the log of run 53097700424 (`6cc1d68a`). The column "alone" is what the step "What failed, each alone" of `codex-windows-checks.yml` found; it is
empty until that step has run once.

What is *measured* is the message. What it comes from is *read from the code*, and is a guess where it says so.

| Kind | Tests | Message | A fault of the program? |
|---|---|---|---|
| A: no room for one more window or device | `buffers::a_copied_buffer_uav…`, `buffers::cached_frame_heap…`, `buffers::bindless_and_cached_uavs…`, both of `desc_eh`, both of `kept` | `a window: Not enough memory resources (0x8007000E)` | No: the software card, with other tests' devices beside it |
| B: as A, but the test does not say so | `buffers::a_gpu_copy_without…`, `adjacent_uploads…`, `sparse_small_and_large…`, `streaming_reuses…`, `the_card_has_what…`, `unlocks_with_sums…`, `full_tables_and_dense…` | `None` where a buffer should be, "memory of the card's", 0 instead of 1 | Probably not (guess: the same want of room) |
| C: the device is gone | `pipelines::rectangles_are_whole…`, `screen::reno4_game_ui_white…` | `0x887A0005`, "D3D12 device for UI brightness test" | Probably not (guess: the software card stopped) |
| D: time | `hotspots::native_scan_drains_wrapped_ring…`, `looks::a_thread_that_stands_still…`, `files_card::a_move_put_off…` | "ring did not drain" after 20 s, a thread not among those seen, `pace true` | Not seen in the code of the queue (see below) |
| E: needs more than there is | `pipelines::a_state_somebody_draws_with…` | "too few went for this to say anything" | No: the test says itself that it cannot tell |
| F: another compiler | `pipelines::the_quad_masks_program…` | "is not this source's compile" | No: compiled here again, all instructions are the same; only the compiler's own name in the file differs (1.8.2502.11 and 1.8.0.4789) |

**The queue (`priority_scan`).** It matters most, as a job lost there would stop the game. The reader takes a place by compare-and-swap only when its sequence says that
the value is there, and frees it behind that; that is the usual queue for many readers, and no order of steps was found that loses a value. The test has five threads
that turn without rest and a writer that gives its processor away 2,048 times, against a limit of 20 s. Beside thousands of other tests each of these turns can take a whole time
slice. It passes here under Wine.
