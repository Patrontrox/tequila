# Repositories followed for news

Looked at for fixes and speed-ups that fit both versions. Everything listed on PortWatch (`portwatch-vi.xyz`) and on `activity.wtf` is followed; these are followed besides,
or first of all.

| Repository | What it is good for | Last looked at |
|---|---|---|
| `recompdev/tequila` | the official version, `main` | `4d901129` |
| `Ememas07/tequila` | release branches and pull requests | v1.0.1-rc1 as released (`50c9e217`), pull requests up to 93 |
| `3DpCode/tequila` (r3d) | light, ray-traced shadows of the sun and lamps | `20bdc408` |
| `git.larpcity.xyz/larpcity/larp` | classic line, very active: shaders, ray tracing, frame generation pacing | `b2160ffb1`; the code of eleven changes read. Taken: #1674, #1725, #1693, #1778. To look at: rays without a direction (#1722, #1723), light probes at global illumination Ultra (#1657; we hold Ultra at High), reflection distances by the depth texture (#1824), wave-32 mesh fold (#326) |
| `git.gtahub.st/system/EngineHook-archive` | an archive: order of the engine's lists, shader tunings | `dfd0ad8`, its last state |
| `NVIDIA-RTX/RTXNTC` | neural texture compression | v0.10.1 beta: DirectX 12 needs a preview driver (620.12) and Windows in developer mode. It saves card memory only when textures are decoded while drawing, which costs card time, and every texture would have to be compressed again |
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
| `ReVIctory`, `VIctory-xmem`, `foxhound`, `hyphen`, `MiniXS`, GitHub's `larp` | taken down |
| OceanDrive, ReVIve, GIMZZY, CNF, mythical-larp, Whiplash | not read: their hosts are not reached from here, or there is no source listed |
