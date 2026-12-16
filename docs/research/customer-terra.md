# Example customer: Terra

> **Use this for needs and pain points only.** Terra is an example customer, not a model of good design. Its numbers show how one implementation behaved, not what is achievable. Where this note describes how they built something, that is context, not advice. Our designs come from outside research and our own measurements ([how we weigh sources](README.md)).

Terra is an existing game in `~/src/terra`, built in Rust on Bevy 0.20. We read it to learn what a game like it needs from an engine. We do not plan to reuse its code.

**How this was done.** Read-only survey of docs, decisions, research notes, patches, data files and commit subjects. Nothing was built or run. Every number is one that Terra's own notes recorded, unless marked *(inference)*. Paths are `terra/path:line`. A source given as `Dnnn` is `terra/docs/decisions/Dnnn.md`.

**Read the numbers with care.** They come from different machines (RTX 3080, 4090 and 5090, a small integrated GPU) and different dates. Only compare numbers inside one row.

## 1. The game and its targets

Terra is a third-person multiplayer survival sandbox with role-playing parts. Players dig, gather, build, fight creatures, and cross portals between procedurally generated round worlds, called realms (`terra/README.md:3`, `terra/README.md:18`). It is in pre-production, made by two developers and many coding agents. In about five weeks (2026-10-06 to 2026-11-10) it reached 3,877 commits, about 383,000 lines of Rust in 27 crates, about 17,000 lines of shader code, and over 640 written decisions. The thousand-player goal is a design test, not a result: "nothing has been measured at any scale" (`terra/docs/multiplayer.md:3`).

| Target | Number they wrote down | Source |
|---|---|---|
| Players | 1,000 at once on one persistent server; a few friends is the small case | `terra/docs/multiplayer.md:3` |
| Players in view | "dozens" for the mid-range target; crowds of a few hundred are discussed | `terra/docs/tech.md:12` |
| Main frame target | 75 fps, so 13.3 ms at the 99th percentile, 1080p, RTX 3080, high preset | `terra/docs/tech.md:12`, D25 |
| Mid-range target | 60 fps, 1080p, mid-range discrete GPU, 4-core CPU, on a 1,000-player server | `terra/docs/tech.md:12` |
| Low target | 30 fps on an integrated GPU, low preset | D239, line 9 |
| Hitch | A frame over 26.7 ms. The goal is none | `terra/docs/development.md:211` |
| Server tick | 64 a second, so 15.6 ms for everything | D138, `terra/docs/v0-goals.md:90` |
| World size | Radius 30 km: 189 km round, 11,300 km² of surface, horizon at 319 m at eye height on flat ground | `terra/docs/worlds.md:51` |
| View distance | Terrain to several km; far tree cards to 4.5 km; sun shadows to 300 m on high, 1,200 m on ultra | `terra/docs/demos.md:160`, D428 |
| Terrain pieces in view | About 890 chunks at the start; 8,330 at the lake | `terra/docs/terrain.md:44` |
| Trees | Up to 995,328 choppable trees on a 2 km test planet; 7,292 drawn | `terra/research/forest-scale-test.md:24` |
| Entities in a busy scene | About 147,000 with a distance range, in a town at dusk | D587, line 11 |
| Moving bodies | Under 25 µs a body a tick on one core; goal of 1,000 bodies | `terra/docs/controller.md:163` |
| Realm crossing | Covered for under 3 s; aim under 1 s when warmed | D501, `terra/docs/v0-goals.md:95` |

Not yet given a number: host frame, server tick per realm, bytes per player, memory, first load, making a new world (`terra/docs/v0-goals.md:87`).

**One difference from our engine.** For Terra a browser build is "nice to have, not a requirement" (D10, line 5). So none of its frame numbers were earned in a browser.

## 2. The systems

"Engine" means we should ship it. "Hook" means the engine gives the mechanism and the game gives the content or rules. "Game" means leave it out.

### Rendering and the world you see

| System | What the game needs from it | How they built it | Where it belongs |
|---|---|---|---|
| Core renderer | Many thousands of objects, few draw calls, cost that follows change and not count | Bevy, heavily patched | Engine |
| Anti-aliasing and upscaling | Draw small, show large, stay sharp | Bevy TAA, plus their own port of FSR 2.2 upscaling (D616) | Engine |
| Quality presets | Low, medium, high, ultra; chosen from the GPU | Own (D239) | Engine |
| Diggable terrain | Smooth ground you can dig anywhere; detail falls with distance; blended materials; ask "where is the ground?" from any code | Own voxel crate, `transvoxel` crate for meshing | Engine for storage, meshing, detail levels and queries. Game for the shape of the land |
| Vegetation | A million trees that can be felled; grass; wind; soft fades between detail levels; cheap far trees | Own, all of it. Bevy "has no grass, scatter, impostors or wind" (`terra/docs/biomes.md:125`) | Engine. Species are game data |
| Water | Sea on a round world, lakes at different heights, foam, reflections, swimming | Own shaders and level queries | Engine surface and query; game places it |
| Sky and air | Physical sky, sun, moon, stars, haze seen from ground and from peaks | Bevy atmosphere, patched | Engine |
| Clouds | Volumetric clouds seen from below, inside and above; within 1.5 ms on a 3080 with shadows and shafts (`terra/docs/sky.md:161`) | Own | Engine |
| Weather and climate | Rain, snow, wind, wetness and seasons, the same for everyone. Worked out from place, time and seed, so the server sends only a clock (D315) | Own `terra_climate` | Hook. Engine draws rain, snow, wetness and wind; game owns the climate |
| Sun shadows | Long range, stable, cheap when nothing moves | Bevy cascades, patched | Engine |
| Indirect light | Dark forests, caves and rooms; correct wherever the camera is | Bevy light volumes and probes, patched; a camera-following version is only proposed (`terra/docs/sky-visibility.md`) | Engine |
| Exposure and colour | The eye adapts; fire stays orange, not salmon | Bevy, plus own curves and a second path for flames | Engine |
| Fire and effects | One fire system, from candle to dragon breath. Budget 0.3 ms for a near campfire, 1.5 ms for a burning village (`terra/docs/fire-module.md:71`) | Own | Engine for effects, particles and light budget; game for looks |

### Characters, movement and play

| System | What the game needs from it | How they built it | Where it belongs |
|---|---|---|---|
| Character bodies | One skeleton, many body shapes; clothes made once that fit all; hide skin under clothes; attach points | Own, over Bevy skinning; own skinning shader (`terra/docs/characters.md:80`) | Engine |
| Animation | Clips matched to true speed, foot planting, look and hand reach, smooth changes, layers by body part | Bevy graph for clips; own for the rest. Bevy has no IK, root motion, retargeting or spring bones (`terra/research/bevy-character-capabilities.md:20`) | Engine |
| Physics and mover | Capsule that walks on dug ground, stairs and builds, on a round world, the same result on every machine | Own port of Jolt's character mover (D53). Avian was considered, not used | Engine |
| Rigid bodies | Falling trees and rubble | Own small rules | Engine, small version first |
| Combat | Moves as data; blade sweeps; hit areas; parry; server judges with up to 250 ms rewind (`terra/docs/netcode.md:44`) | Own `terra_motion`, no Bevy | Hook. Engine: sweeps, hit shapes, rewind. Game: moves and damage |
| Building | Half-metre blocks and kits, support rules, rooms, merged meshes, far versions, undo | Own, three large crates | Hook. Engine: chunked mesh building, texture arrays, budgeted upload. Game: rules and kits |
| Creatures and AI | Many kinds from data; think less when far away (D145) | Own | Hook. Engine: update-rate levels and nearby search. Game: behaviour |
| Navigation | Path finding, people avoiding each other; still no path finding over dug ground | Own A* and a port of RVO2 (`terra/docs/demos.md:320`) | Engine |
| Camera | Third-person boom, fade what blocks the view, combat framing; also a fixed top-down camera | Own, from data | Engine rigs. Never assume one camera type |
| Input | Actions, two bindings each, remap | Own, on Bevy input | Engine |

### World, network and storage

| System | What the game needs from it | How they built it | Where it belongs |
|---|---|---|---|
| Procedural generation | The same world from one seed on every machine; land, towns, dungeons | Own, five crates, using `libm` for exact maths (D30) | Hook. Engine: seeded random streams, exact maths, noise, background jobs. Game: rules |
| Networking | Server decides; client predicts; small byte budget; nothing sent to everyone | Own `terra_net`, no engine inside. `renet` was the first pick (D34) | Engine |
| Realms | Several worlds on one server; quick crossing; no leaks | Own, one Bevy `World` per realm, many on the server (`terra/docs/instances.md:30`) | Engine |
| Saving | Seed, plus a list of changes, plus snapshots; one folder a world | Own, RON files. Old versions are refused (D353) | Engine for the log, snapshots and versions; game for records |
| Large-world precision | Worlds 30 km in radius without jitter | Mover uses 64-bit positions; a moving origin is planned but not built (`terra/docs/tech.md:33`) | Engine |

### Sound, screens and tools

| System | What the game needs from it | How they built it | Where it belongs |
|---|---|---|---|
| Audio | Sounds as facts in the world, mix groups, ambience, footsteps; later muffling and echo | Bevy audio, which has "no effects such as reverb or muffling" (`terra/docs/audio.md:20`) | Engine |
| Game screens | Bag, build menu, options, title, character maker, item icons | Bevy UI | Engine |
| Asset pipeline | Bake compressed textures with all sizes; check every model's scale, axes and attach points | Own `cook` (D188) and model contract (`terra/docs/art-style.md:127`) | Engine |
| Agent and test tools | Run without a window; step time; press keys; take pictures; ask "why is this like that?" | Own remote protocol, large | Engine |
| Performance tools | Budgets in a file; named groups; history; automatic search for the bad commit | Own (D607 to D610) | Engine |

**The pattern.** Terra set out saying "we do not write a renderer, an animation system, an asset pipeline" (`terra/docs/tech.md:35`). It ended up extending or patching all three.

## 3. Every Bevy patch

Terra carries five patched Bevy crates (`terra/patches/README.md:7`). All but one change are marked "not yet offered" upstream. One is already fixed on Bevy's main branch (D594).

### Speed and memory

| Patch | Why | Result they measured | What our engine needs |
|---|---|---|---|
| `bevy_mesh`: pack vertices in normal memory, then copy once (D435) | Writing small pieces straight into GPU upload memory is very slow | 16.5 to 1.2 ms per MiB. Castle: 99th percentile 167.7 to 26.7 ms, hitches 144 to 26 (3080) | A fast bulk upload path, and no other path |
| `bevy_render`: write draw lists only when changed (D583) | 229 of about 380 buffer writes a frame were unchanged shadow lists | Median 10.32 to 9.16 ms; 99th percentile 15.86 to 13.38 (5090) | Unchanged things cost nothing |
| `bevy_render`: update distance ranges one entity at a time (D587) | One change made it re-read all 147,000 | 2.1 to 2.7 ms removed on those frames | Same |
| `bevy_render`: merge small GPU bookkeeping steps (D613) | One GPU step per batch, per view, per phase | 0.69 to 0.03 ms (4090) | Batch GPU bookkeeping |
| `bevy_pbr`: check materials on one thread (D537) | Work was split across threads once for each of 26 material types | These checks took 2.9 ms a frame; frames got 4 to 7% faster | Cost must not grow with the number of material types |
| `bevy_pbr`: skip a shadow pass that draws nothing (D582) | It still opened GPU work | Less submit time | Empty passes cost nothing |
| `bevy_pbr`: redraw sky tables only when inputs change (D614), and spread that work (D615) | Same work each frame | 0.153 to 0.079 ms for D615 (4090) | Same |
| `bevy_pbr`: skip the fog's lamp loop where there is no lamp (D595); sample sun dimming at two points (D604) | Fog was among the dearest screen effects | 1.44 to 1.09 ms; 0.73 to 0.51 ms | Cheap fog by design |
| `bevy_render`: draw order in the cut-out depth pass (D618) | Hide more before drawing leaves | 0.035 ms | Material draw priority |

### Correct pictures

| Patch | Why | What our engine needs |
|---|---|---|
| `bevy_pbr`: which light source wins, blending, and light outside a volume (D485, D336) | Turning the camera could remove the sky's light from the land, or draw black frames while shaders were rebuilt | Light on a surface must not depend on where the camera looks. No shader rebuilds in play |
| `bevy_pbr`: 64 light probes in view (D485) | Too few for a town of rooms | Many local probes |
| `bevy_pbr`: accept sky light worked out on the CPU (D492) | Bevy's own pass cost 2.28 ms on the integrated GPU | Cheap sky light |
| `bevy_pbr`: brighter sun for the air only (D212) | Sky and ground needed different values | Exposure applied once, at the end |
| `bevy_pbr`: fire glow in fog (D496); let fire draw after fog (D553) | No way to order a custom pass | Named, ordered places for custom passes |
| `bevy_render`: find the right camera for shadow detail (D612) | Shadow cost changed at random between loads: 0.16 or 0.41 ms | Same input, same frame |
| `bevy_pbr`: fog rays far from the origin (D594) and with a flat camera | At 30 km the rays snapped to a grid | Test every pass at 30 km and with every camera type |
| `bevy_render` and `bevy_pbr`: one way to make last frame's view | A still camera far out saw false motion | Same |

### Missing features

| Patch | Why | What our engine needs |
|---|---|---|
| `bevy_anti_alias`: upscaling in the TAA pass (D616) | A 3816x1550 window took 41.6 ms on a 3080. Bevy's TAA works only at the drawn size | Pixel budget and upscaler, built in |
| `bevy_pbr` and `bevy_render`: many passes honour the smaller drawn size (D616) | Each pass assumed full size | One "drawn size" that all passes must use |
| `bevy_gltf`, `bevy_mesh`, `bevy_pbr`: eight bones per vertex (D601) | The importer dropped the second set | Import everything, or fail loudly |

### Changes outside the patch folder

These are also evidence that the engine lacked something.

- **Shader text replaced while running** (`terra/crates/terra_world/src/shader_patch.rs`): colour grading, film curve, fog start distance, air start distance, fade pattern, light falloff, fog scatter from lamps (about twelve times too bright near fire), flame colour, and skinning. *Need: shader hooks with a stable contract.*
- **glTF loading gated** (D361): too many nested file reads at once overflowed the stack. *Need: a loader that limits itself.*
- **Texture sizes made by hand**: Bevy makes no smaller versions of glTF textures. *Need: bake them.*
- **Upload limits added** (D420, D541, D543). *Need: a budget in the engine.*
- **Frame pacing added.** *Need: built in.*
- **Render errors made fatal in scripted runs** (D549, D555). *Need: loud failures.*

## 4. Pain points

Commit counts are keyword matches in commit subjects. They overlap and only show rough attention.

| Pain | Evidence | What our engine needs |
|---|---|---|
| **Finding slowdowns, not fixing them.** Fixes were small; finding took 1 to 20 hours each | `terra/research/2026-11-03-performance-systems.md:9`; 11 failures in its table | Budgets as data, a profiler with named groups, and a check on each change |
| **Work crossing a boundary nobody watched.** Load work moved into play; background work took the foreground's cores | `terra/research/2026-11-03-performance-systems.md:10` | One scheduler for all background work, with limits per frame |
| **Nobody owned the cores.** About fifty threads could run on sixteen cores. One pool took 14, and the lake went from 9.8 to as much as 23.8 ms with over 750 hitches | same file, lines 12 and 22; fixed by D606 | One job system. No private thread pools |
| **Fixed-tick spiral.** Slow creature code made each tick 35 to 40 ms, so the lake ran at 4 fps | same file, line 20 | Tick budget with alarms; slow down cleanly |
| **Hitches from GPU uploads and memory.** 343 commits mention hitches, stalls or freezes | D435, D541, D543, D420 | Budgeted uploads; memory taken in small blocks |
| **Loading.** The lake took 350 s, then 105 s, then about 43 s. A 10 s goal is recommended but still open | D603, D608, D580 | Show the game early, stream the rest; cache generated data |
| **Lighting that depends on the camera.** Thirteen constants exist only to cancel another system. The tuned light ran in a test scene, not in play | `terra/research/2026-11-09-lighting-system-review.md:10`, `:11`, `:17` | One designed light pipeline: per surface point, exposed once |
| **Fire.** About 30 rounds, then "wow fire is absolutely terrible". Causes were colour curve and exposure, more than the flame. 421 commits | `terra/research/2026-10-19-fire-step-back.md:3` | A good default effects and exposure setup |
| **Animation.** Many correction layers fought each other; clips played at the wrong speed. 540 commits | `terra/research/2026-10-29-why-the-skeleton-moves-wrong.md` | Few layers in a fixed order; clip speed checked on import |
| **The same picture faults again and again.** Of 60 reviews: colour cast about 35, subject hidden about 30, far detail lost about 28 | `terra/research/2026-10-18-recurring-film-defects.md:7` | Automatic picture checks; good far versions |
| **Building meshes with gaps and flicker.** 814 commits mention building | Own mesh checker and random tests | Mesh checker in the engine |
| **Silent failures.** A broken shader drew nothing and the test passed | D549, D555 | Every failure stops the run and says what to do |
| **Single-player habits.** 116 queries assumed one player, across 39 files | `terra/research/ecs-audit.md:33` | Many players from the first line. No "the player" lookup on the server |
| **Upgrades.** Bevy 0.20 changed the shader language; several add-ons had no 0.20 release | `terra/research/bevy-0-20-upgrade.md:7`, `terra/docs/tech.md:123` | Core features in the engine; automatic migrations |
| **Agents waiting.** 62% of agent hours were spent waiting on one GPU queue. The GPU was busy only about 27% of that time | `terra/research/2026-10-19-agent-throughput.md:7` | Many small headless runs at once; most checks with no GPU |
| **Agents reading.** A character job used about 21 million input tokens. 41% was spent before the first edit; reading source was the largest sink | `terra/research/2026-11-05-agent-pipeline-tokens.md:11` to `:13` | Small documented API, code maps, short tool output |
| **Models judging pictures.** Cited research: models find 83% of glitches in one image, but 45% when comparing versions | `terra/research/agent-debugging-tools.md:45` | Expose facts as data. Use pictures second |

## 5. Performance facts they measured

### Whole frames, RTX 3080, 1080p, high preset, 2026-10-15

Source: `terra/research/2026-10-15-75fps-budget.md`, table from line 16. Milliseconds.

| Scene | Median | 99th percentile | Limited by |
|---|---|---|---|
| Yard (nearly empty) | 6.85 | 7.82 | |
| World | 10.91 | 21.78 | CPU |
| Walk | 12.59 | 23.87 | mixed |
| Forest | 13.20 | 14.61 | GPU |
| Town of 300 buildings | 10.88 | 32.10 | CPU, streaming |

**Medians were close to target. The 99th percentile was not.** The slow frames were mostly CPU work, streaming and building.

Where the GPU time went in `walk` (about 12.3 ms):

| Part | ms |
|---|---|
| Main drawing (about 8 million triangles) | 3.74 |
| All sun shadow costs, some counted inside other rows | about 3.5 |
| Depth pass | 1.91 |
| Haze and light shafts | 1.74 |
| GPU bookkeeping | 0.78 |
| Ambient shade | 0.37 |
| Sky tables | 0.33 |

### Later results, after the fixes (RTX 4090, their test machine, 2026-11-03)

Source: D608, line 9. Milliseconds. The lake loaded in 43.3 s.

| Scene | Median | 99th percentile |
|---|---|---|
| Lake, playing | 9.37 | 11.16, no hitches |
| Forest run | 7.88 | 9.96 |
| Town at dusk | 9.41 | 11.89 |

I found no matching full table for the 3080 after these fixes. So the main target is not shown to be met.

### Other useful numbers

| Fact | Number | Source |
|---|---|---|
| Cost of pixels at the lake (4090) | About 3.6 ms fixed, plus 1.5 ms per million pixels | D616, line 5 |
| Upscaling gain at the lake (4090) | GPU 9.93 to 7.91 ms | D616 |
| Integrated GPU, village | 287.6 to 34.3 ms with the low preset | `terra/research/integrated-gpu.md:15` |
| Integrated GPU, forest | 375.5 to 90.6 ms; still far over 33 ms | `terra/research/integrated-gpu.md:19` |
| Haze alone on the integrated GPU | 90 ms | `terra/research/integrated-gpu.md:27` |
| 1,000 dressed characters (5090) | 13.3 ms: CPU 10.2, GPU 3.9 | `terra/research/bevy-character-capabilities.md:57` |
| Bone data for 1,000 characters | About 24 MB a frame, as Bevy stores it per mesh and not per skeleton | `terra/research/bevy-character-capabilities.md:16` |
| One terrain chunk | 12.8 to 3.1 ms by sharing height samples | `terra/research/terrain-meshing.md:11` |
| Share of chunk time spent asking "how high is the land?" | 95% | `terra/research/terrain-meshing.md:23` |
| Ground with 10,000 edits, before an index | 4.8 ms a body a tick, against 13 µs undug | D524 |
| Near campfire (3080) | 5.3 ms at dusk, 15.3 ms at night. The flame itself is 1.7 | `terra/docs/fire.md:360` |
| Network, the running game hosting four scripted players, 1% loss | 4.7 kB/s down, 3.7 kB/s up a player | `terra/docs/netcode.md:66` |
| Network, server cost | 3.9 µs a client a tick, in a small test game | `terra/docs/netcode.md:63` |
| Realms on a server (movement layer only) | Empty: 10 MB, 12 µs a tick. Four players: 0.4 ms a tick | `terra/docs/instances.md:46` |
| Realm crossing, warmed | 2.2 to 2.9 s in the test; full worlds took 8 s warmed, 19 to 24 s cold | `terra/docs/v0-tracks.md:14` |

**What dominated:** shadows, pixels, haze, leaves (triangles and cut-outs), and CPU work that repeated unchanged work.

**What was not measured:** 1,000 connected players, hundreds of players in one place, bytes for a crowd, and anything in a browser.

### What the browser changes *(inference, not tested)*

- Terra's speed relies on native features. Core WebGPU has no bindless textures and no standard multi-draw. We need our own batching plan.
- Its thread pools and its several gigabytes of GPU memory will not carry over.
- Terra's own web note names file reads, threads and the clock as blockers (`terra/research/web-build.md:20` to `:24`). Our engine should hide all three from game code.
- Treat Terra's 3080 numbers as a best case, not a promise for the browser.

## 6. What is data, and how it went

**Shape.** Mostly one RON file per feature in `terra/assets/data/` (D136). Files are read at start into tables. Names become numbers once. Many reload while running. A mistake stops the game and names the file. Code asks what a kind can do; it never checks for a kind by name.

| Data | Files | Notes |
|---|---|---|
| Items, recipes, stations | `items.ron`, `recipes.ron`, `stations.ron` | |
| Creatures and movement | `creatures.ron`, `movers.ron` | Temper, hit areas, clips, speeds |
| Fighting | `moves/*.ron`, `contacts.ron` | Timings, cancels; which hit makes which sound |
| Plants | `flora.ron`, `foliage.ron`, `trees/` | |
| Weather and climate | `climate.ron`, `weather.ron` | |
| Building | `builds.ron`, `kits/`, `packs/` | A kit can be a few lines: pattern, material pack, cost, weight |
| Dungeons and towns | `dungeons/`, `settlement.ron`, `townsfolk.ron` | |
| Camera | `camera.ron` | |
| Budgets | `perf/budgets.ron` | Read by both the bench and the game (D607) |
| Newer item parts | `kinds/*.json`, `parts/*.json` | With a JSON Schema. Each field must be filled, or marked open with a reason |

**What worked**

- A new kind is a new file, with no code.
- Comments at the top of each file explain each field. This suits coding agents.
- Schemas catch missing fields early.
- Live reload keeps the old data if the new data is wrong.
- One budgets file replaced numbers spread through the code.

**What did not**

- Ground materials are still constants in code.
- One world is described across several files. The team now wants one file per realm (`terra/docs/v0-goals.md:56`).
- Many look settings were tuned per place, in code.
- Two formats now exist, RON and JSON with a schema.
- Building patterns stayed as code, on purpose: "Patterns are code, kits are data".

**For our engine:** pick one format with a schema from the first day. Create the schema from the Rust types. Give errors with file, line and fix.

## 7. Top 20 engine requirements, ranked

Ranked by how much of the game depends on it, how much time it cost Terra, and how hard it is to add later. The ranking is my judgement.

| # | Requirement | Why |
|---|---|---|
| 1 | **Server decides, client predicts.** Fixed tick, player intent, replay, smoothing, nearby-only updates, byte budgets per client, ordered world changes, a fake bad network for tests | Terra built its own. Existing libraries needed Bevy in every peer |
| 2 | **One background scheduler** with priorities and per-frame limits for time and bytes. Terra's limit is 2 ms and 8 MiB (D608) | Most bad frames came from here |
| 3 | **One job system that owns all threads**, and works in a browser | 14 of 16 cores were lost to one pool |
| 4 | **A renderer where unchanged things cost nothing** | The most common patch theme |
| 5 | **Fast, budgeted GPU upload and memory** | 16.5 to 1.2 ms per MiB |
| 6 | **Built for agents.** Run with no window, step, press, take pictures, read state, ask why, fail loudly | 62% of agent hours were waiting |
| 7 | **Performance budgets built in**, with named groups, history and per-change checks | Finding took up to 20 hours |
| 8 | **Large round worlds.** Any "up", exact positions at 30 km, camera-relative drawing | Touches every system; hard to add later |
| 9 | **Diggable terrain** with detail levels, change log, indexed edits and fast ground queries | Core of the game; most other systems ask it questions |
| 10 | **Mass vegetation.** Scatter, wind, soft fades, far cards, removal of single plants | Bevy had none; a million trees |
| 11 | **One light pipeline.** Exposed once, worked out per surface point, sky visibility that follows the camera, local probes | About 60 decisions and still not settled |
| 12 | **Shadows with cached far parts**, whose casters do not depend on the view | About 3.5 of 12.3 ms |
| 13 | **Upscaling, pixel budget and quality presets** from the start | 41.6 ms at a large window |
| 14 | **Characters at crowd scale.** Bones stored once per skeleton, eight influences, body shapes, fitted clothes, attach points, detail levels | 24 MB a frame at 1,000 characters |
| 15 | **Animation.** Speed-matched clips, few ordered layers, foot planting, reach, body masks, retargeting | 540 commits |
| 16 | **Exact, engine-free movement and shape queries** over terrain, builds and bodies | Needed for prediction; gives the same answer everywhere |
| 17 | **Data-driven kinds** with one schema, checks and live reload, plus seeded random and exact maths | New content without code; same world from one seed |
| 18 | **Many worlds in one server**, with clean-up checks and fast crossing | Portals; also the path to more than one process |
| 19 | **Sky, clouds, fog, weather and effects** driven by a clock and seed, with cost limits | Large visual share; nothing extra to send |
| 20 | **The rest of the box.** Asset baking and checks, save log with snapshots, spatial audio with muffling, game screens, input remap, path finding and avoidance | Each is needed; each was built or worked round |

### What to leave to the game

Land shape rules, biomes, town and dungeon rules, building kits, combat moves, creature behaviour, climate rules, recipes, and the final look.

### Open questions for our design

1. Is diggable terrain a core part or an optional module? Terra needs it, but many games do not.
2. What frame target do we set for a browser, and on which GPU? Terra gives no browser number.
3. What proves 1,000 players? Terra has no such test. We should build a bot load test early.
