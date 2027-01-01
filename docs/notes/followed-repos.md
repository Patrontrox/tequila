# Repositories followed for news

Looked at for fixes and speed-ups that fit both versions. Everything listed on PortWatch (`portwatch-vi.xyz`) and on `activity.wtf` is followed; these are followed besides,
or first of all.

| Repository | What it is good for | Last looked at |
|---|---|---|
| `recompdev/tequila` | the official version, `main` | `4d901129` |
| `Thanontos/CNF-Inevitable-Build` (GTAHub) | Classic on CNF's code: recording threads, sun shadows far out, texture memory | its changelog, 1.0.18 (`285b8cd`) |
| `recklessfish/cnf-v2` (GTAHub) | CNF v2 itself, compiled only, without source | its text, `ee424ca0e9` |
| `fsamareanu/CNF-Larp-Custom` (GitHub) | Classic on CNF's code: first-use stutter, streamed textures, whole routes measured on an RTX 4090 | messages of its measurements, `a635319`; the code is on the list (`pendientes.md`) |
| `Ememas07/tequila` | release branches and pull requests | v1.0.1-rc1 as released (`50c9e217`), pull requests up to 106; #102 taken |
| `3DpCode/tequila` (r3d) | light, ray-traced shadows of the sun and lamps | `20bdc408` |
| `git.larpcity.xyz/larpcity/larp` | classic line, very active: shaders, ray tracing, frame generation pacing | `b2160ffb1`; the code of eleven changes read. Taken: #1674, #1725, #1693, #1778. To look at: rays without a direction (#1722, #1723), light probes at global illumination Ultra (#1657; we hold Ultra at High), reflection distances by the depth texture (#1824), wave-32 mesh fold (#326) |
| `git.gtahub.st/system/EngineHook-archive` | an archive: order of the engine's lists, shader tunings | `dfd0ad8`, its last state |
| `git.gtahub.st/SavageCore/EngineHook` | EngineHook as it goes on, 3.5 on 1 January | `9df5432`, read for `ENGINEHOOK_AUDIT.md` |
| `NVIDIA-RTX/RTXNTC` | neural texture compression | v0.10.1 beta: DirectX 12 needs a preview driver (620.12) and Windows in developer mode. It saves card memory only when textures are decoded while drawing, which costs card time, and every texture would have to be compressed again |
| KZIOX REAL (`libertycity.net/files/gta-6/252065-kziox-real-3-3-1.html`) | graphics mod: light, wet streets, textures, a small network on the picture | 3.3.1. Its page allows no copies elsewhere and no use of its parts without leave. On 2026-12-31 the owner of this repository reported that the author gave leave to include it here and keep it up to date, with credit. Not included yet: the archive is still to come and to be looked through (nothing made from the game's own art goes into a release). It needs VISE, on Native 1.2.2 (the one we install) |
| `kingzzim7-create/kziox-lc` | launcher of a build of what may be the same author | `f6132c9`, November 28; no licence |
| Mandy, MochaMishu's LarpSandwich Native, PengVIn, WingVIn, Suspect, Darner, LMB, VK, vilocity, vcrr | graphics and frame rate | see `ATTRIBUTION.md` |

## activity.wtf (48 builds, read on 2026-12-30)

One bench measures them on the same RTX 5050 Laptop. The list of changes since December 8 was read for the ones we did not have; the code only of the
changes named below.

| Repository | Found |
|---|---|
| `git.gtahub.st/TrustNo1/Darner` | taken: light grid at sizes that are no multiple of 32, light of probes that face another way. Hair in the sun's shadow and fine hair were here already. To look at: indirect light evened out for six frames (`01fd6663`), leaves cut out of ray-traced sun shadows (`5988d3ad`), a mirror's guide for Ray Reconstruction (`badc8740`), frame pacing under a cap (`03e8a83b`), smaller ray structures (`414f55b2`) |
| `github.com/2archiver/Shiraz` | to look at: mesh programs drawn as vertex programs, measured in play (`9230c73`; no figures of what it gains, and still being mended: the drawing test, stops of up to five seconds), mesh programs that hand on only what is read (`50b2765`), copies made only when asked for (`9becea9`) |
| `github.com/lewisdoesstuff/qfv` | Vulkan renderer: little fits |
| `github.com/HellzYeahh/PegasusVI`, `github.com/kaix777/kaixabank`, `git.gtahub.st/proneon/Vertex`, `github.com/motherforge/mothercore`, `github.com/cixxwastaken/larp-rtx` | classic line; to look at with the next classic work |
| `git.gtahub.st/Canigia/ViceBar`, `github.com/nebulabeta/NebulaLauncher` | Tequila's engine with a launcher of their own |
| `FaelSemW/Rafx-Nvidia`, `MrEikka/jaxe`, `BvtterFvcker/VIcious-Cycle`, `RicerBoy/DropItLikeItsHot`, `OBERON-gg/miranda`, `ScikuVRC/project-luna`, `MasterProgramX/valkyrie`, `fauxn9/Project-Echidna`, `ImTaneax/VIctory-RTX3050-4gb`, `lmaoroflexe/victory-lowmem` | nothing taken from their lists |
| `apex-compute/ANR` | neural upscaling, ray reconstruction and frame generation for all cards, 0.2.0. No licence in it and the network is closed: its files must not be in our repository or releases |
| `ReVIctory`, `VIctory-xmem`, `foxhound`, `hyphen`, `MiniXS`, GitHub's `larp` | taken down |
| OceanDrive, ReVIve, GIMZZY, CNF, mythical-larp, Whiplash | not read: their hosts are not reached from here, or there is no source listed |

## Sweep of 2026-12-31, all 227 clones (read by commit titles and changed files; the code only where it is named here)

No clone failed. The changes of the day before were compared with `experimental` and `wip-corners`.

| Source | Result |
|---|---|
| Mandy `cc0e5787c`, `d052901d6` | taken |
| Mandy `83be7a891` (no clear of the effects' target), `97b593342` (small layouts without the heap), `3206d9627` (no camera from before a cut), `8b9539278` | here already in another form: `engine/wide_clear.rs`, `Layouts::Few`, `streamline.rs`, layer gradients |
| Mandy `ba649c01c` (no wait between two reads of a buffer) | not taken: it holds where each wait is for everything behind it. Ours name who waits (`Wait::of`), so a second reader may still need its own |
| Mandy `98e566deb`, `edeebaca2` (views once a frame) | put off: `recorder.rs`, which `wip-corners` changes as well |
| Mandy `c14a23fa0` (what an upscaler leaves goes back once the card is through) | two gaps closed in `claude/scaler-and-tracing`. What stood here, that we go by five seconds, was wrong: DLSS, FSR, XeSS and Ray Reconstruction asked the card already |
| Mandy `474c4bf23`, `38f5fd37f` (DLSS models J and K) | to look at: picture alone, needs comparing in the game |
| vilocity `db951db7` | two of three taken; the third is `engine/view_guard.rs`. `2f589f2b` was here in classic |
| `Ememas07/tequila#102` | taken. #104 to #106 are tools for finding flicker: to look at |
| r3d `340a3b4c`, `6b547ce0`, `173a6399` | here already |
| WingVIn `fbc70cfd` (full card: textures come back sooner) | Vulkan and AMD alone, one commit for everything: read by its notes, nothing taken. `um/resting.rs` and `um/allowance.rs` to look at for ideas |
| Shiraz `957a49d2`, `7d422230` | not taken: ours waits 8 ms a frame, not 250. Its list of 578 pairs that players' draws waited for would change only the order here: our preparation makes everything the engine is known to create |
| qfv, Valkyrie, Rafx, Miranda, Snap, VIctory-MA, Revive | titles alone, not compared |

New in PortWatch's lists and reached from here: `ball-droid/xbox6pc` (`299fba1`), `Lkxex/LucVIa` (`752ba0d`), `zhu120212-dot/scarlett-larp-nvidia` (`61ea9ab`): none changed since the middle of December, code not read.
`boykopovar/anyps5` (`ca4ab39e`) is a PlayStation 5 emulator: another machine. Asked for and refused, gone or private: `ivall/xcl`, `brcly/tuxbox`, `fxceless/victory-fork`,
`marvisak/victory`, `belobug/victory-belobug-amd`, `codefloe.com/x2win-scarlett`. OceanDrive, ReVIve's own host, GIMZZY, CNF, mythical-larp and Whiplash are still not reached. activity.wtf builds its list in the
browser: its newest entries were not read this time.

### Later the same day (227 clones, by titles; nothing taken)

| Source | To look at |
|---|---|
| Mandy `8aa5ec8e3` | a crash where a part of a car is missing; not seen working in the game |
| Mandy `b59ebd0b9`, `71f852943` | lighter decoding of the game's sound; a switch of its own for the part of the simulation that leaves nothing out |
| `Ememas07/tequila#109` (`c3da98c8`) | cards of 8 GB or less: the new buffers after a change of upscaler land in the PC's memory and stay |
| Omega-VI 4.1.0, vcrr 0.7.6, larp-nomesh-patch, VI-AIO | titles alone |
| `sanzaru-js/Bedrock` (`420813ba`), `dagorhir` (`0c936088`) | new to these notes, not read |

### 1 January 2027, 13:45 UTC

Read: Mandy `649b2a69a`, `e22a08f7b` (taken), `f459f974d` (there already, and now in two more places), `2a85376f0` (comes with Tequila 1.2.0-rc2), `1fce5be1c`; Revive `e280978`;
EngineHook. Of everything else titles alone. Pull request 529 of recompdev is in no branch yet.

| Source | To look at |
|---|---|
| **Tequila 1.2.0-rc2** (`em/main`, `d0396d1e`) | 236 commits; 71 files where both sides changed; has VIPT 0.4.2 in the place of the older path tracing; prepares all shaders again |
| `recompdev/tequila#649` (`85875f27`) | no trail of shade beside fast vehicles, with steady indirect light; the same program as in rc2 |
| Mandy `1fce5be1c` | one picture in double glass (Classic); a pass, no new shaders |
| Mandy `87d73177d` | three heaps of views, so that none is written over while a list may read it |
| Mandy `d738d73e3` | twelve shorter compute programs, timed by them on an RTX 4070 Laptop |
| Revive `e280978` | dark walls on an RTX 3080 Ti; not for other cards |
