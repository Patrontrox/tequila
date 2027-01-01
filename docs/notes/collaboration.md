# Two agents on one fork

Who works on what in `Patrontrox/tequila`, so that nobody writes over the other. Whoever starts or ends something changes this file on their own branch.

## State on 2026-12-31

- Base: `experimental` at `2485d89bdacfc4c9549569f3aca75925f00f7c34`. Nobody pushes to it now; changes come as pull requests inside this fork.
- **The owner's rule since 1 January 2027: there are two branches, `experimental` and `main`.** All work is pushed to `experimental`, no others are made, and nothing goes to `main` until the owner says so. A push to `experimental` that changes more than documents publishes a test build, unless its last commit says `[skip ci]`. What is said of other branches below is history.
- `main` is `dc9231d5`. The branches `pr/*` hold single changes meant for upstream; `claude/bcpack-avx512` and `wip-mesh-as-vertices` (`cead76a1`) are old, the second is contained in `wip-corners`.
- GitHub Actions works again. `experimental` at the base above is built and out as v1.0.1-test.21. Of `wip-corners` there is no Windows build, and its changes below `crates/larp-shader` are unchecked with the classic renderer, which only compiles there.

| branch | who | what |
| --- | --- | --- |
| `wip-corners` | Claude | Shiraz's drawing of mesh programs as vertex programs on NVIDIA cards. Its shorter freezes for missing shaders (`957a49d2`) were read and not taken: draws of the world wait 8 ms a frame here already (`LARP_PIPELINE_WAIT_MS`), not 250; shaders are made before play; and no texture is moved beside the card, which the third part is about |
| (own branch) | Codex | review of `experimental`: CPU and GPU bottlenecks, memory, DLSS and ray tracing |

## Files `wip-corners` touches

- `crates/larp-shader/src/emit/{bitcode.rs,mod.rs,shader.rs,shapes_tests.rs}`, `emit/bitcode/mesh_vertex.rs`, `src/lib.rs`
- `crates/larp-pack/src/{lib.rs,main.rs}`, `apps/larp/src/native/{making.rs,programs.rs}`
- `native/crates/tequila-pc/src/render/`: `corners.rs`, `corners_tests.rs` (new), `clock.rs`, `commands.rs`, `hooks.rs`, `list_bias.rs`, `joined.rs`, `mod.rs`, `pack.rs`, `pipelines.rs`, `plan.rs`, `prepare.rs`, `programs.rs`, `recorder.rs`, `rootsig.rs`, `start.rs`, `submit.rs`, `transfer.rs`, `work.rs`; `shaders/corners_arguments.*`
- the switch: `crates/larp-game/src/settings.rs`, `native/crates/tequila-pc/src/settings/`, `panels/tequila/menu.rs`, `native/locales`, `launcher/src-tauri/src/settings.rs`, `launcher/src/controls.ts`, `launcher/src/locales/tequila/es.ts`

Overlap is likeliest in `recorder.rs`, `submit.rs`, `programs.rs` and `prepare.rs`: findings there are best left as notes or a small pull request, not as a rewrite. Any change below `crates/larp-shader/src` makes every player's shaders again once, so those are worth collecting.

## Tests that fail without a change of ours

Cross-built for `x86_64-pc-windows-gnu` and run under Wine 9 without a graphics card, `tequila-pc` at the base above. A failure that is not here is new.

- `render::` (1744 pass, 14 fail): `budget_news::tests::{an_event_is_news_once, listeners_come_and_go_by_themselves}`, `buffers::tests::bytes_with_a_page_missing_are_not_read`, `busy::tests::a_spinning_thread_is_told_from_a_sleeping_one`, `cvv::adapter::tests::only_a_windows_without_such_heaps_is_asked_for_them`, `driver::tests::windows_file_is_the_same_until_somebody_deletes_it`, `filling::tests::it_knows_its_own`, `guard::tests::only_a_read_next_to_nothing_in_the_compiler_is_caught`, `hitch_chain::tests::{a_ring_goes_on_to_the_next_thread_when_its_own_is_gone, real_waits_are_followed_from_thread_to_thread}`, `pipelines::tests::a_pc_with_more_memory_keeps_more_of_them`, `renewed::tiles::a_tile_of_two_objects_is_not_taken_for_one_whatever_the_size_of_a_wave`, `rr::tests::what_the_engine_let_go_is_in_no_picture`, `screen::tests::reno4_game_ui_white_is_independent_of_the_scene`
- `engine::` (987 pass, 4 fail): `rt_gather::lanes::tests::every_form_makes_the_plain_forms_bits`, `tick_4dcd::tests::the_filter_is_the_one_written_down_plainly`, `update_profile::tests::{a_wait_goes_to_the_job_that_is_waited_for, an_address_counts_for_the_function_it_is_in}`
- the rest (587 pass, 13 fail): in `system::` `bars`, `comfort`, `icon`, `opens`, `program` (6), `reads`, `saves` (2)
- `panels::` (110 pass, 2 fail): `load::tests::this_program_has_memory_and_takes_time`, `waiting::tests::the_window_hears_what_is_pressed_and_goes_when_it_is_told_to`
- `larp-shader`: 99 and 804 pass, none fails. `larp-pack`: 27 pass, none fails (28 on `wip-corners`). Launcher, JavaScript: 61 pass, none fails. Launcher, Rust on Linux: 8 fail, for they need Windows.

On Windows itself (GitHub's runner, MSVC, Microsoft's software card) 21 fail and 3445 pass in the [run of #1](https://github.com/Patrontrox/tequila/actions/runs/52877332365), which has nothing of `wip-corners`: `engine::hotspots::priority_scan::tests::native_scan_drains_wrapped_ring_once_per_item`, `render::buffers::tests::a_copied_buffer_uav_excludes_an_existing_shadow_on_every_clear`, `render::buffers::tests::a_gpu_copy_without_a_cpu_stamp_invalidates_the_diff_and_restores_the_bytes`, `render::buffers::tests::adjacent_uploads_share_a_tile_but_only_overlapping_bytes_stale_a_seed`, `render::buffers::tests::bindless_and_cached_uavs_survive_slot_and_buffer_reuse_until_the_last_overwrite`, `render::buffers::tests::cached_frame_heap_honours_a_valid_partial_unlock_and_falls_back_to_whole`, `render::buffers::tests::full_tables_and_dense_bypasses_still_upload_and_are_profiled_separately`, `render::buffers::tests::sparse_small_and_large_unlocks_reach_the_card_with_and_without_batching`, `render::buffers::tests::streaming_reuses_its_list_and_the_card_keeps_the_last_bytes`, `render::buffers::tests::the_card_has_what_the_processor_wrote_as_long_as_the_buffer_lives`, `render::buffers::tests::unlocks_with_sums_and_with_copies_never_leave_old_bytes_on_the_card`, `render::desc_eh::tests::a_table_is_filled_as_the_engine_fills_it`, `render::desc_eh::tests::a_table_that_is_not_among_the_records_is_left_to_the_engine`, `render::files_card::tests::a_move_put_off_does_not_hold_the_recovery`, `render::kept::tests::a_copy_serves_until_its_memory_is_written_again`, `render::kept::tests::expired_constant_copies_make_room_for_different_sizes`, `render::looks::tests::a_thread_that_stands_still_keeps_its_number`, `render::pipelines::tests::a_state_somebody_draws_with_does_not_go`, `render::pipelines::tests::rectangles_are_whole_and_the_quad_mask_leaves_pixels_out`, `render::pipelines::tests::the_quad_masks_program_is_its_sources_signed_and_takes_the_position_alone`, `render::screen::tests::reno4_game_ui_white_is_independent_of_the_scene`.

Many tests of the renderer return at once without a Direct3D 12 card: they count as passed and say nothing. On a software card (vkd3d-proton over lavapipe) `render::corners` and `render::submit` do run, with `TEQUILA_TEST_NO_MESH=1`: it draws nothing with mesh programs.

Still to be run on a real NVIDIA card: `render::recorder::tests::{a_vertex_program_draws_what_the_mesh_program_did, a_converted_mesh_program_and_its_vertex_program_draw_the_same}` (they want `dxc.exe` of the Windows SDK) and `render::corners::tests::a_strip_is_drawn_from_its_numbers`. They compare the two ways picture by picture.

## What to measure

No gain in frame rate or latency has been measured for anything on `wip-corners`, nor for the last commits of `experimental`. To claim one takes the same place, save, weather, resolution, DLSS mode and settings, frame generation off, the shaders made beforehand, and at least three runs each way:

- average, 1% and 0.1% low of the frame time, and the longest frame; how many frames took over 33 and over 100 ms
- the card's time a frame and its load; the processor's time a frame; graphics memory in use and what Windows moved out of it
- of missing shaders: how many were waited for and for how long (`waited` in the log's lines of the renderer), on a first and on a second run
- of this branch: the log's line on vertex programs for mesh programs (draws, lists divided, numbers a frame, why a draw kept its mesh program), and the same place with the switch "Shapes as vertex programs" on and off

## Reparto solicitado por Juanlu el 1 de enero de 2027

Claude y Codex comparten la revisión de todos los repositorios del inventario de
`docs/notes/followed-repos.md`, incluidos los listados de PortWatch y activity.wtf.
Ambos mantienen esta responsabilidad; no se asigna en exclusiva a Codex. Antes de empezar una integración,
comprobar la actividad y las notas del otro agente para evitar trabajo duplicado.

Prioridades del propietario: máxima fidelidad gráfica, máximos FPS y mínima
latencia. Evaluar los tres aspectos y la estabilidad. Una ganancia de FPS que
reduce calidad o aumenta latencia debe quedar identificada como un compromiso,
sin presentarla como una mejora general. Registrar fuente, SHA, licencia,
diferencias respecto a experimental, pruebas y límites de la evidencia.
La ausencia de regresiones exige comprobaciones; no se puede prometer por
inspección del código. La validación en GPU sigue pendiente cuando no se ejecuta.

Esta nota registra el encargo. No acredita una nueva revisión completa del
inventario ni modifica las rutinas programadas de Claude o ChatGPT.


## Investigación en curso de Codex

- Renderizador. Los errores «a window» llegan de CreateReservedResource en
  render/space.rs. Revisar la creación de ventanas de 2 * STEP y el consumo de
  recursos del ejecutor antes de atribuirlos a un fallo de dibujo.
- Path Tracing. Revisar la coherencia de full_paths entre When::Now en el menú
  y enabled() almacenado en OnceLock. El perfil cambia durante la partida,
  pero activar las pasadas depende del arranque. No cambiar esta semántica
  sin comprobar los dos comportamientos.
- La ejecución Windows 53198127788 seguía en curso al iniciar esta investigación.
  Estas observaciones son hipótesis de trabajo, sin corrección validada todavía.
