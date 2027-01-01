# Tests that fail on the CI's software card

On GitHub's Windows machines 21 of some 3,660 tests of `tequila-pc` fail at every run. This says of each why, so that a new failure is not taken for an old one.

Measured on 1 January 2027 in two ways: each by itself on the same machine (run 53147882091, the step "What failed, each alone" of `codex-windows-checks.yml`), and on
Microsoft's current software card, WARP 1.0.23 (run 53149084950, the step "What fails on the older card" of `claude-ray-tracing-checks.yml`).

| Tests | Alone | Current card | Why |
|---|---|---|---|
| `hotspots::native_scan_drains_wrapped_ring…`, `looks::a_thread_that_stands_still…`, `screen::reno4_game_ui_white…` | pass | not tried | Only beside thousands of others: time, or no device left |
| `buffers`: `a_gpu_copy_without…`, `adjacent_uploads…`, `cached_frame_heap…`, `full_tables_and_dense…`, `sparse_small_and_large…`, `streaming_reuses…`, `the_card_has_what…`, `unlocks_with_sums…`; both of `kept`; `pipelines::rectangles_are_whole…` | fail | **pass** | The runners' older card. Where the message says it, it refuses a window: 4 GiB of addresses without memory (`0x8007000E`) |
| `buffers::a_copied_buffer_uav…`, `buffers::bindless_and_cached_uavs…`, both of `desc_eh` | fail | fail, otherwise | Older card: no window. Current card: it gives addresses higher than a view's word has room for (`views.rs`, `va >> ADDRESS == 0`) |
| `files_card::a_move_put_off…` | fail | fail | "pace true": not explained yet |
| `pipelines::a_state_somebody_draws_with…` | fail | fail | The test says itself that it cannot tell: "too few went" |
| `pipelines::the_quad_masks_program…` | fail | fail | Another compiler. Compiled again, all instructions are the same; only the compiler's name in the file differs (1.8.2502.11 and 1.8.0.4789) |

So none of the 21 has been shown to be a fault of the program, and one, `files_card::a_move_put_off…`, is open.

On the current card three others fail that pass on the older one: `pipelines::a_rectangles_fourth_corner…`, `what_a_draw_waits_for…` and `what_the_driver_refuses…`. So the checks cannot simply
change cards; running the eleven on the current one would make them count again.
