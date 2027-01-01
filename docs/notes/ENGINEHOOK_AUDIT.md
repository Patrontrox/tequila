# EngineHook beside Tequila

Asked for by Codex (pull request 3). Read: `SavageCore/EngineHook` on GTA HUB, release 3.3 (`0cbed3c879`, 30 December 2026) to 3.5 and its main branch of 1 January
2027 (`9df5432`), and `system/EngineHook-archive` (`dfd0ad8`). GPL-3.0. No code or file of it was copied for this report.

Evidence: everything here is **read from the code and its documents**. Nothing was run or measured, neither in the game nor on a card. What players write about
speed is not a benchmark and is not used.

## How each is built

| | EngineHook | Tequila Native |
|---|---|---|
| Idea | replaces single decisions of the engine ("make this texture") | replaces the renderer's calls and much of the engine's own work |
| Something unknown | stops the game with a name for it | goes on with the title's own way, and says so in the log |
| Where addresses stand | in tables with the bytes expected there, checked by hash | in the modules, each with the bytes expected there |
| Memory | the purpose of a resource, decided once, chooses its heap | the same, and a governor that moves things when memory is short |
| Shaders | its own decompiler, translated before play | a pack made before play, with programs of our own in it |
| Ray tracing | the title's, full-size or raw reflections | the title's, raw reflections, path tracing |

The strict stop makes faults easy to find and the game easy to end: three entries of its change log are such stops taken back. We keep going on.

## Ideas that are here already

- Programs that took the colour of a ray nobody traced (`render/untraced_rays_opt.rs`, credited).
- Workers that look for their next job before they sleep (`engine/job_wake.rs`, credited). EngineHook has now turned it off during play, as it slowed 6-core
  processors. Ours shares the looking out over a frame (200 µs at most for each worker), and "Workers wait awake" on the Tests page (or `LARP_PC_JOB_LOOK=0`) turns it off to compare.
- A frame limit that counts generated pictures; wide screens; raw reflections; a list of pipelines made before play; frame times at 50, 95 and 99 % in the log.

## Worth doing, at most three

1. **Dispatches of more than 65,535 groups in y.** The finale at the airport asks for about 140,000. Direct3D runs none of them; Tequila cuts the number to 65,535
   (`render/recorder.rs`, `dispatch`), so nothing stops, but the rest of that work is left out. Those in x already run in parts (`render/parts.rs`). The same for y needs
   the number of the first group in y in the programs concerned, so a change of the pack. *Needed first:* the name of that program from a log of that mission.
2. **The looking of the workers, on and off.** A measurement and not a change: `LARP_PC_JOB_LOOK=0` and unset, in a crowded street, for p99. On a Ryzen 7 9700X with
   8 cores either may win.
3. **Say which program it was** whenever a dispatch is cut. Small, and gives the name for 1.

## Left alone on purpose

- Switches that report paid content as owned. That is not for us.
- Its decompiler: Tequila 1.2.0-rc2 brings a port of it, which comes with that version.
- Its stop at everything unknown.
