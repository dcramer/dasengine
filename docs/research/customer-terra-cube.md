# Customer study: terra-cube

> **Use this for needs and pain points only.** terra-cube is an example customer, not a model of good design. Its numbers show how one implementation behaved, not what is achievable. Where this note describes how they built something, that is context, not advice. Our designs come from outside research and our own measurements ([how we weigh sources](README.md)).

What a voxel sandbox like terra-cube needs from an engine. Written 2026-12-14 from the repo as it stood that day.

**How to read this.** Paths are given as `terra-cube/path:line`. A bare name such as `2026-12-03-web-loading.md:177` is in `terra-cube/docs/research/`. A bare `:177` is in the file named just before it. Where a table has a "Line" column, the file is named above the table. "Inference" marks a conclusion of ours that the repo does not state.

**Limits of the evidence.**

- This was a reading exercise. Nothing was built, run or measured for it.
- Almost every timing in the repo came from shared, busy machines. Treat them as good to about a factor of two unless a table says otherwise.
- The browser numbers come from one kind of machine: Chromium on Linux with an RTX 3080. WebGPU was never measured on a Mac or on Windows (`terra-cube/docs/research/2026-12-01-browser-client.md:50`, `:162`).
- The last commit to the web crates is from 2026-12-06. The native game moved on for eight more days, so the browser build is probably further behind than its notes say.

---

## 1. The game and its scale

terra-cube is a Rust voxel sandbox and action RPG. The world is generated from a seed. The player can dig, fell trees, build, craft, fight, use magic and live beside a village that runs its own day. The simulation runs with no window. A Bevy 0.20 client draws it. The visual target is Icarus and Enshrouded: scanned materials, dense forest, soft light, realistic people (`terra-cube/AGENTS.md:3`). The stated ambition is "like ready player one, many worlds, many assets, many players at once" (`terra-cube/docs/research/2026-12-01-browser-client.md:3`). Two people and their coding agents made 2,326 commits in five weeks (2026-11-09 to 2026-12-14). The result is about 178,000 lines of Rust, 3,500 lines of shader code and 988 MB of assets.

| Measure | Number | Source |
|---|---|---|
| Island today | 2 km across | `terra-cube/docs/engine.md:462` |
| World size wanted | "Procedural and much larger"; 30 km in the lore | `terra-cube/docs/engine.md:352`, `terra-cube/docs/design/worlds.md:147` |
| Cell, chunk, region | 0.25 m; 32³ cells (8 m); 32 m square | `terra-cube/docs/engine.md:31`, `terra-cube/crates/cube_sim/src/terrain.rs:93` |
| Smallest editable bit | 5 cm (125 to a cell) | `terra-cube/docs/engine.md:32` |
| Full cells held round the player | Made to 208 m, dropped past 272 m; about 1.3 GB | `terra-cube/crates/cube_game/src/world.rs:445`, `terra-cube/docs/engine.md:466` |
| Height map of the whole island | 67 million columns; 335 MB in the game | `terra-cube/docs/research/2026-12-01-browser-client.md:130`, `terra-cube/docs/engine.md:471` |
| Detail levels | Full to 40 m, half to 104 m, quarter to 168 m, eighth beyond | `terra-cube/crates/cube_game/src/world.rs:2077` |
| Faces in view at the start | Bar of 2 million | `terra-cube/docs/engine.md:482` |
| Creatures | About 6,000 on the island; about 120 awake, within 110 m | `terra-cube/docs/engine.md:470` |
| Settlements wanted | Camp of 2–5 up to a great town of several hundred | `terra-cube/docs/design/tribe.md:438-442` |
| Settlement today | One hamlet: 3 households, 7 people | `terra-cube/docs/design/settlements.md:7` |
| Simulation rate | 60 ticks a second, fixed | `terra-cube/docs/simulation.md:29` |
| Frame goal | 1080p, 16.7 ms, 99th percentile under 25 ms (proposed) | `terra-cube/docs/research/2026-12-12-fidelity.md:65` |
| Frame today, native Windows | 18.6 ms median, 34.0 ms at the 99th percentile. A quieter, earlier run: 16.8 and 29.4 | `terra-cube/docs/research/2026-12-14-path-matching.md:24`, `2026-12-13-action-pace.md:116` |
| Load target, native Windows | 20 s; measured 21.7–22.2 s | `terra-cube/docs/research/2026-12-13-action-pace.md:116` |
| Players in one world | No target written. 100 test bots were measured | `terra-cube/docs/research/2026-12-01-browser-client.md:117` |
| Work left to reach the visual target in one area | 28–48 person-weeks (their estimate) | `terra-cube/docs/research/2026-12-12-fidelity.md:52` |

---

## 2. Every major system

"Engine" means ship it built in. "Game" means the game writes it. "Both" says where the line falls.

| System | What the game needs | How they built it | Engine or game? |
|---|---|---|---|
| **Rendering core** | Physically based materials, sun shadows, ambient occlusion, reflections, anti-aliasing, tone mapping, millions of faces | Bevy's renderer with 16 custom shader files (3,532 lines). Terrain, wind, water, fog and light needed their own | Engine |
| **Terrain and voxels** | Fully editable ground, smooth to look at, exact to build on. Seams hidden between detail levels | Own crate, `cube_voxel`. The drawn surface is smoothed over the cells; it is not marching cubes, because building and digging want the grid (`terra-cube/docs/engine.md:34`). No greedy meshing yet (`:36`) | Engine, as an optional module |
| **Ground materials** | Many scanned surfaces blended by slope, height and wetness. No visible tiling | 10 ground surfaces and more for bark and buildings, up to 4 blended per face, broken-up tiling, projection from three sides (`terra-cube/docs/research/2026-11-29-scanned-ground.md`) | Engine for the blending; game for the rules and pictures |
| **Far land** | The whole island visible with no holes | 4 m terrain quads plus coarse trees, swapped as real land loads (`terra-cube/crates/cube_game/src/far.rs:1`) | Engine |
| **Vegetation** | Dense grass, bushes, large trees with real crowns. Trees can be cut | Trees grown from a seed by data. Grass as blades near the eye, made on other threads (`terra-cube/crates/cube_game/src/sward.rs:1`). No impostors | Engine: grass, tree levels, impostors, wind. Game: species |
| **Wind** | One wind that moves plants, drifting things and sound together | One wind field. Two shaders must hold the same motion and change together (`terra-cube/docs/engine.md:310`) | Engine |
| **Water** | Lakes, sea and rivers with foam, reflections, depth colour, floating | Water as cells, drawn see-through. Current is not built (`terra-cube/docs/design/water.md`) | Engine |
| **Sky and weather** | Day, night, seasons, rain, snow, clouds, fog, wet ground | The simulation owns the calendar and the weather. Bevy's atmosphere, plus own fog pass, sun shafts and clouds | Both: engine draws, game decides the weather |
| **Lighting and bounce light** | Rooms, caves and forest floors that look right, and change when a wall is cut | Native only: a 24 × 12 × 24 m field of light samples 0.75 m apart, 40 rays each, traced on the CPU through the cells (`terra-cube/docs/research/2026-12-13-lighting.md:40`). Off in the browser | Engine |
| **Visual effects** | Dust, sparks, flame, smoke, magic, impact marks | Separate small systems for each | Engine: particles, decals, lights. Game: the effects |
| **Animation** | Recorded motion with no pops or sliding feet | Own system on Bevy's clip player: dead blending (carry the old motion on and fade it out), motion search, foot placement, hand placement, matching stops to distance (`terra-cube/crates/cube_game/src/blend.rs:1`, `feet.rs:1`) | Engine |
| **Locomotion** | Walk 1.4, run 3.5–4.5, sprint 6.5 m/s. Steps, slopes, jumps, swimming, landings that keep speed | Movement in the simulation; pose in the game. A 90° turn in the air now keeps speed after landing: 4.47 m in the next second, was 1.48 (`terra-cube/docs/research/2026-12-13-action-pace.md`) | Engine: a tunable character mover. Game: the numbers |
| **Bodies and equipment** | One standard skeleton, clothes in slots, held items, dyes | 11 slots, 57 pieces in the first set. Hidden skin is left out by section. Data in `wardrobe.toml` (`terra-cube/docs/research/2026-11-29-realistic-assets.md`) | Engine: shared-skeleton parts, sockets, hiding. Game: the wardrobe |
| **Physics and loose objects** | Felled trees, logs, rubble, floating. The world stops things exactly | Own box-against-voxel code. Rapier was rejected: it wanted a second copy of the land and its result depends on the order of edits (`terra-cube/docs/engine.md:58`) | Engine |
| **Combat** | Weapon contact by body part, guard, dodge, stagger, lock-on, short freeze on a hit | Rules in the simulation. The player's blow was traced from the drawn weapon, which is a known fault (`terra-cube/docs/simulation.md:45`) | Both: engine gives hit shapes, clip events and server checks. Game gives rules |
| **Building** | Pieces that snap, join, need support and can fall | 35 piece kinds in data. Each is a record plus stamped cells. One entity per piece was rejected because "a village is thousands" (`terra-cube/docs/engine.md:213`) | Both: engine gives snapping, stamps, support graph. Game gives pieces |
| **Creatures and AI** | About 50 kinds. Animals hunt, flee, rest. People work and keep a day | Data per kind; states in code (`mind.rs`, 1,866 lines). Animals do not plan paths | Game, on engine tools |
| **Ecology** | Where each kind lives, numbers over years | Niches in data; far populations step by the day | Game |
| **Navigation** | People find ways through land that changes | A kept walk map: half-metre squares joined into larger pieces, remade when a chunk changes (`terra-cube/crates/cube_sim/src/walk.rs:1`). About 1.5 ms per column, on the tick (`terra-cube/TODO.md:346`) | Engine |
| **World generation** | The same land from the same seed, in any order | Code plus ordered rules in `land.toml`. Regions come out the same in any order (`terra-cube/docs/engine.md:465`) | Both: engine gives noise, rules, scatter and scheduling. Game gives the recipe |
| **Audio** | Placed sounds, rooms, muffling behind walls, quiet beds, limits on repeats | Sounds found by name; 295 files, 13 MB. Every sound played is logged so a test can judge it (`terra-cube/crates/cube_game/src/audio.rs:12`) | Engine: mixer, rooms, sets, limits. Game: sounds |
| **UI** | HUD, a book with pages, a build planner, drag and drop, item pictures | `bevy_egui`. Pages run off a screen narrower than about 1,040 points (`terra-cube/TODO.md:260`) | Engine: layout, themes, focus. Game: screens |
| **Networking** | Many worlds, many players, a server in charge | Not in the native game. A trial exists in `crates/web` with no server authority (section 3) | Engine |
| **Saves** | Keep a world, survive a crash, open old saves | Seed + journal of edits + JSON of the living. 2,000 creatures take 2.7 MB and load in 34 ms (`terra-cube/docs/design/worlds.md:28`) | Engine |
| **Asset pipeline ("forge")** | Turn bought and generated models into game-ready ones, with checks | 27,813 lines. Reads glTF and FBX, retargets motion, bakes clips and contacts, makes detail levels, checks against the source | Engine for the general part. Game for its sources |
| **Dev tools** | An agent can run, see, measure and judge the game without a person | Headless worlds, scripted scenes, pictures, about 116–130 automatic "judgments", debug views (section 5) | Engine |
| **Input** | Actions by name, rebinding, the same path for scripts | One action table (`terra-cube/crates/cube_game/src/keys.rs:1`). Touch exists only on the video-stream page | Engine |
| **Camera** | Third person, first person, build, overhead. Never inside a wall | Own code. One doorway caused a 2.61 m jump in a frame before a fix brought it to 0.47 m (`terra-cube/docs/research/2026-12-10-village-camera.md`) | Engine: a camera kit. Game: the tuning |
| **Several worlds at once** | Walk through a gate into another world | A second realm in one run, as an experiment. Leaving a saved world still restarts the program (`terra-cube/docs/design/worlds.md`) | Engine |

---

## 3. The browser story

### 3.1 Three routes were tried

All three are on the main branch, in `crates/web`. All are trials.

| | A. New page | B. The whole game in the page | C. Video |
|---|---|---|---|
| What | three.js page, Rust world server | The Bevy game built to wasm | The native game on a server GPU, sent as video |
| Path | `/` | `/game/` | `/stream/` |
| First visit to play | 5.3–7.7 s for the land to be drawn | 12.0–12.5 s locally, 15.0 s over the internet tunnel | 0.4–0.8 s if a game is already waiting; 11–15 s cold |
| First visit download | 2.29 MB of world data | 139 MB | A stream at about 8 Mbit/s |
| Frame rate | 60 fps (WebGL2) | 22–25 fps settled; 5–10 fps in the first 30 s of play | 52–60 pictures a second |
| Look | Flat colours, one sun. Creatures are boxes | Most of the native look; several features off | Exactly native |
| Multiplayer | Yes, 100 bots tested | No | One game per player |
| Main limit | The look was never ported; no server authority | One thread | One GPU share per player |

Sources: `terra-cube/docs/research/2026-12-01-browser-client.md:50`, `:79`, `:80`, `:98`, `:150`; `terra-cube/docs/research/2026-12-03-web-loading.md:177`, `:216`, `:227`, `:232`; `terra-cube/docs/research/2026-12-04-streaming.md:47-57`, `:130-132`.

**The lesson for us.** Route A had the right shape and the wrong look. Route B had the right look and the wrong shape. No route had both. That gap is the product.

### 3.2 Route A: what runs where

```
Rust server (crates/web)                     Browser page (client/main.js, 428 lines)
------------------------                     ----------------------------------------
one Sim per world, own thread, 60 Hz         page thread: three.js, input, camera,
regions made once, kept encoded      ---->     joins meshes, 4 ms a frame at most
one WebSocket per player                     up to 8 workers: web_mesh (208 KB wasm)
  land columns, mesh orders                    unpack columns, build meshes
  creature snapshots every 100 ms            page's own wasm: unpack, ground height
```

- **The server** makes a region once and shares its encoded form with every player. It keeps full cells only near players (`terra-cube/docs/research/2026-12-01-browser-client.md:72-73`).
- **The page** sends its position every 250 ms. The server believes it.
- **The workers** use the game's own mesher, compiled to wasm. Near chunks matched the server's exactly (`:68`).
- **Every column goes to every worker.** Any worker can then mesh any chunk (`:74`).

### 3.3 Route A: the wire format

From `terra-cube/crates/web_mesh/src/wire.rs:1-28`. Every binary frame is deflate-compressed. The first byte says what it is.

| Kind | Meaning | Contents |
|---|---|---|
| 1 | A chunk's mesh | 40-byte head, 16-bit positions, 8-bit normals, 16-bit colours, indices |
| 2 | A chunk dropped | Chunk position |
| 4 | A column of chunks at a detail level | Near: one byte per cell, then 125 bits for each broken cell. Far: groups of land and water, then the ground height of each cell column as small differences |
| 5 | Chunks to mesh | List of chunk and level |
| 6 | A column forgotten | Column and level |
| 7 | What is alive nearby | 24 bytes each: id, kind, dead, own, position, facing |
| Text | JSON | Client: join, then position. Server: a hello with the arrival point and kinds |

What it lacks: a version number, differences instead of full snapshots, commands from the player, and any correction from the server.

### 3.4 Route A: what was measured

**Send cells, not meshes.** This is the clearest result in the repo. Lines are in `terra-cube/docs/research/2026-12-01-browser-client.md`.

| Same arrival | As meshes | As cells | Line |
|---|---|---|---|
| Full detail, 505 chunks | 81 MB | 0.65 MB | 36 |
| Half detail, 2,871 chunks | 18.6 MB | 0.65 MB | 37 |
| Quarter detail, 6,657 chunks | 11.0 MB | 0.40 MB | 38 |
| Eighth detail, 8,377 chunks | 4.1 MB | 0.21 MB | 39 |

(The far levels were sampled cells in this first trial. The later, exact format raised the arrival from 1.1 to 2.3 MB.)

**One server, many players.**

| 100 bots | Together in one world | Spread over four worlds | Line |
|---|---|---|---|
| Creatures and players awake, per world | 195 | 635–717 | 119 |
| Time per tick | 1.6 ms | 5.7–7.2 ms | 120 |
| Creature data per player | 19 KB/s | 19–23 KB/s | 121 |
| Server memory | 0.9 GB | 7.7 GB | 122 |

- A walking player costs about 60 KB/s in all, or half a megabit (`:135`).
- 100 walking players in four worlds used about 8 cores of a 24-thread server (`:137`).
- One world is one thread. It holds about 1,700 awake agents, or some 60 players spread apart (`:124`).
- **Memory runs out first**, not CPU or bandwidth. A chunk takes 32 KB even if it is all air. A small palette per chunk should save about 25 times. It was not built (`:90`, `:131`).

**Costs inside the page.**

| Change | Before | After | Line |
|---|---|---|---|
| Unpack in wasm instead of one browser stream object per message | Arrival 33 s | 7.7 s | 98 |
| Join a region's chunks into one mesh | 1,662 draws, 7.6 ms median frame | 98 draws, 0.4 ms | 99 |
| Draw all creatures as one instanced mesh | — | 156 creatures and 30 players at 60 fps | 114 |

Each draw cost the page about 5 µs per frame.

**wasm speed is not the problem.** The same Rust ran as fast in wasm as natively on one core. A chunk took 23.7 ms against 24.5. A region took 44 ms against 62 (`:56-57`). Making the whole island took 66 s in wasm against 4–10 s natively, only because wasm had one thread (`:58`).

**What still fell behind.** At 5 m/s the eight workers were 246 chunks behind after 40 s (`:102`). Far chunks were the waste: 7–9 ms each for 14 to 100 faces, because the coarse data was expanded and then reduced again. The worst frame while walking was 67–84 ms and was never traced (`:82`, `:157`).

**One serious server fault.** The simulation thread took a read lock on the world again and again. The land maker waited for its write lock. Every connection then waited behind that. The server stopped answering within a minute with 30 fast bots. The fix was for the simulation to publish a read-only snapshot that connections read (`:115`).

### 3.5 Route B: what runs where

- The whole Bevy game runs in one wasm module on the page's main thread.
- Up to eight workers run `web_work`, a 173 KB wasm with only the mesher (`terra-cube/docs/research/2026-12-03-web-loading.md:182`).
- Each worker job carries the cells it needs and every setting the mesher reads. A job is 74 KB (`:183-184`).
- The server also sends the island's height map, called "the lie", and the finished hamlet.
- The browser has no file system, so the tables and textures the game reads by path come as one bundle, `files.bin` (`terra-cube/docs/research/2026-12-01-browser-client.md:145`).

**Download.** Lines are in `terra-cube/docs/research/2026-12-03-web-loading.md`.

| Part | 2 December | 3 December | Line |
|---|---|---|---|
| Files read by path | 202 MB | 52 MB | 11 |
| Clothes, bodies, held things | 142 MB | 27 MB | 12 |
| Other creatures' models | about 80 MB | 0 at arrival; fetched when first drawn | 13 |
| The program (wasm) | 20 MB | 10.5 MB | 14 |
| Sound and pictures | about 5 MB | about 5 MB | 15 |
| **All** | **442 MB** | **100 MB** | 16 |

It later rose to 139 MB. They chose to send 22.6 MB of ready-made texture to save about 5 s of page time (`:210`, `:216`). A later visit fetches nothing.

**Time to play, step by step** (seed 6, same machine).

| Step | Time to play | Line |
|---|---|---|
| Everything made in the page | 113–117 s | 135 |
| Island height map sent by the server (6.2 MB) | 35–37 s | 135 |
| Faster hash function in the mesher | 25–26 s | 168 |
| Meshes and grass made in workers | 23 s | 168 |
| Textures and hamlet sent ready-made | 12.0–12.5 s first visit; 10.5–10.9 s later | 227 |
| The same over the internet tunnel | 15.0 s; 10.8 s | 232 |

A second visit downloads nothing and is still only about 1.5–4 s faster. **After the first fixes, work in the page was the wait, not the network.**

**Frame rate.**

| When | Rate | Source |
|---|---|---|
| First 15 s of play | 8.6–9.2 fps | `2026-12-03-web-loading.md:177` |
| Next 15 s | 4.9–9.4 fps (seed 7: 11–15) | `:177` |
| Settled | 22–25 fps at 1600 × 900 | `2026-12-01-browser-client.md:150` |
| The user's own summary | "8–18 fps" | `2026-12-04-streaming.md:3` |

**Where the page's thread went in the first 30 s of play** (`2026-12-03-web-loading.md:194-198`).

| Work | Seconds of 30 |
|---|---|
| Making region cells | 14.3 (48%) |
| Renderer: buffer uploads, shader compiles | 7.5 |
| Copying jobs to workers | 3.0, later cut to 0.4 |
| Simulation ticks | 1.2 |

The simulation is cheap. Making land and feeding the GPU are not. The thread was busy 99% of the time (`:32`).

**The size of the program.** The wasm was 89 MB raw. 82 MB of that was code, in 300,000 functions. Bevy's generic code was 24 MB; the Rust core and collections were 13 MB; the game's own crates were about 4 MB (`:34`). The best build is 71 MB raw and 10.5 MB sent. It takes 10–12 minutes to build, against 3 (`:42`, `:50`). For contrast, the two worker modules are 173 KB and 208 KB.

### 3.6 Threading problems

| Problem | What it cost | What they did |
|---|---|---|
| Bevy runs its task pool on the page's one thread in a browser | Every "background" job blocks the frame | A second small wasm in workers, for meshes and grass only |
| Shared-memory threads could not be turned on | wgpu may move between threads in wasm only without atomics, and Bevy needs that. Atomics also need the standard library rebuilt on nightly Rust (`2026-12-03-web-loading.md:185`) | Not solved |
| Region cells could not move to a worker | Each worker would need its own 134 MB copy of the island (`:186`) | Still on the main thread; half the frame |
| Settings were global variables and environment switches | A worker sees none of them | Every switch is packed into each job |
| Work sized for many cores | 2 fps at the start of play | `at_once`: one region, four meshes and one grass patch per frame (`terra-cube/crates/cube_game/src/main.rs:124-131`) |
| `std::thread::scope` and `Instant::now` fail in the browser | Crashes | Run in turn; use a web clock |

### 3.7 WebGPU differences they hit

- A shader stage may use only 12 uniform buffers. The game needed 13–14. Screen reflections and contact shadows are off in the browser because of this (`2026-12-01-browser-client.md:146`).
- Chrome's shader compiler rejects code that the native one accepts (`:147`).
- Soft shadow edges and the bounce-light field are native only (`terra-cube/crates/cube_game/src/world.rs:1417-1429`, `radiance.rs:97`).
- Ground textures are 285 MB of raw RGBA on the GPU. JPEG shrinks the download to 38 MB and saves no GPU memory (`2026-12-03-web-loading.md:20-23`).
- A headless browser has only software WebGPU. It cannot judge the page (`2026-12-01-browser-client.md:150`). **An agent needs a real GPU browser to check its work.**

### 3.8 Same seed, different machine

- The native build and the wasm build made different texture bytes, because their float functions differ. Node and the browser agreed with each other (`2026-12-03-web-loading.md:221`).
- The island height map did match to the byte (`:150`).
- The repo's own conclusion: land must use the same float functions everywhere before a client may make it from the seed (`2026-12-01-browser-client.md:161`).

### 3.9 Route C: video

- The native game runs on a server GPU. H.264 video goes over a WebSocket. The page decodes it with WebCodecs. Sound is Opus.
- Input to picture took 87 ms median, 99 ms at the 90th percentile. The game's own share was 33 ms (`2026-12-04-streaming.md:53`, `:55`).
- Each game holds 3.1–3.3 GB of GPU memory plus 0.4 GB for its encoder. The limit was set at two players (`:60`).
- On a slow link, sending every picture let the delay grow to 6–20 s. Holding pictures back kept the worst under 1 s (`:91-95`).
- It is a fair fallback for weak devices. It cannot be the main plan. A GPU share per player is too dear.

### 3.10 Tried and dropped

| Tried | Why dropped |
|---|---|
| Meshes made on the server | 58 MB per arrival, 3 MB/s walking, 16 cores for 10 players (`2026-12-01-browser-client.md:44`) |
| One browser decompression stream per message | Took 33 s of arrival |
| wasm built for smallest size | "s" was 7% slower; "z" ran at half speed or worse (`2026-12-03-web-loading.md:53`) |
| `wasm-opt` | Under 1% saved (`:54`) |
| Threads inside the game's wasm | Blocked by wgpu, Bevy and nightly Rust |
| Browser's own JPEG decoder | Bytes differ from the game's decoder (`:225`) |
| Making the island in the page | 61–67 s; now only a fallback with no server |

### 3.11 Still open

1. No server authority and no prediction. Nobody's hands change the shared world (`2026-12-01-browser-client.md:155`).
2. The full look on a page that keeps 60 fps. Never shown.
3. Region cells off the main thread.
4. Small chunks in memory (a palette).
5. Textures compressed for the GPU: BC7 for desktops, ASTC for phones and Macs. Planned, not built (`2026-12-03-web-loading.md:113-116`).
6. A list of assets tagged by place, with fetching ahead of the player. Estimated at "weeks" (`:117-126`).
7. Files named by content and kept in the browser's own store (`:101-106`).
8. A size budget. None exists. The note suggests about 50 MB before the first frame, to play in 15 s at 100 Mbit/s (`:241`).
9. Macs, Windows, Safari and phones: not tested on routes A and B.
10. One person's model is 14–21 MB. The bought models came to 573 MB (`2026-12-01-browser-client.md:160`).

### 3.12 The needs behind this

These are needs. How to meet each one is open until outside research or our own measurement settles it.

- **Work must not block the page.** Half of their frame never left the main thread.
- **Uploads and shader compiles must not stall play.** They took 7.5 s of the first 30.
- **Downloads and builds must be small and quick.** Theirs were 10.5 MB of program, 139 MB in total, and 10 to 12 minutes a build. None of these is a target for us.
- **World data must be cheap to send.** They found one form up to about 125 times smaller than another. Other forms were not compared.
- **Memory must not grow with the whole world,** on the server or in a worker.
- **Unknown: the graphics cost of a high-fidelity look in a browser.** Their frame rate was held back by the main thread, so it says little about the GPU. We have to measure this ourselves.

---

## 4. Simulation apart from drawing

### 4.1 The decision

The world is one value, called the realm. It steps itself once per tick from a list of commands and returns a list of events. The client sends commands and draws what the realm holds. It decides nothing about the world (`terra-cube/docs/simulation.md:7`, `:27-37`). The models named are Minecraft (a server even when alone), Factorio (a replay is its inputs) and RimWorld (one tick manager).

**Why.** A village must run for days with no window. A seed must replay. Rules must be testable in milliseconds. A server must be possible later.

**Rules worth copying.**

- A command says what was asked, never what happened.
- Work done on other threads is taken in at a fixed tick, not when it happens to finish.
- Only the client crate links the engine. The voxel, animation and simulation crates use no drawing types (`terra-cube/docs/engine.md:25-27`).

### 4.2 How well it worked

| Worked | Did not work |
|---|---|
| The same crates compiled to wasm and to a server unchanged (`2026-12-01-browser-client.md:52`) | The tick could only read the cells, so every change to the world was made by the client (`terra-cube/docs/research/2026-11-29-simulation-boundary.md:7`) |
| One player became many players by changing one focus point to a list | About 900 of the 3,100 lines in `player.rs` were world rules (`:41`) |
| Villages run for days with no window | Headless tools copied client rules in about ten places (`:28`) |
| Hundreds of fast tests with no GPU | 767 pairs of client systems could run in either order. Fixed on 2026-11-30 |
| Saves are small: seed, edits, the living | Event lists that only the client emptied grew without end in headless runs |
| | A sword blow depended on the drawn bone from the last frame |

**State today.** The design is right and the move is unfinished. Of its steps, only the fixed order of client systems (5a) is recorded as done (`terra-cube/docs/simulation.md:49-63`). Player commands, contact from baked paths, and regions owned by the realm are still planned.

**The lesson.** The split was a rule in a document, so it leaked. Our engine should make the wrong thing impossible: client code should have no way to write world state.

### 4.3 The ECS in the simulation

- **Before 5 December**, a creature was one struct with 46 fields, and its kind had 57 more. The user asked for an ECS so that attributes for combat, harvesting and so on could be added freely (`terra-cube/docs/simulation.md:67`).
- **Decided:** use `bevy_ecs` alone, with no app and no drawing, owned by the simulation and separate from the client's ECS. `hecs`, `legion` and `specs` were set aside (`terra-cube/docs/research/2026-12-05-sim-ecs.md:13`).
- **Rules:** systems run in one fixed chain on one thread. Creatures are visited in id order. There is one random generator. What passes between rules in a tick lives in a resource that is cleared each tick.
- **Progress:** fighting, movement, minds, packs and a few more are split out. Health, death, the villagers' day and the village rules are not. A compatibility view keeps about 600 old call sites working. A test stops anyone adding a field to the old struct.
- **Two traps:** query order is storage order, which is not stable. And the client's Bevy turned on parallel execution for every schedule, including the simulation's.

**What our ECS should do because of this:** stable visit order by default, a fixed declared order of systems, built-in per-tick event lists, components attached from data, and separate server and client worlds. An order that is not declared should be an error.

---

## 5. What cost them the most time

Commit counts are a rough guide to effort. Client code took 862 commits, the simulation 701, tools 485, creature assets 362, forge 348. Inside the client, `player.rs` took 235, `world.rs` 210 and `motion.rs` 138.

| # | Pain | Evidence | What the engine must do |
|---|---|---|---|
| 1 | **One browser thread** | Half of the first 30 s spent making land; 5–10 fps | Workers built in. No engine job may silently run on the main thread |
| 2 | **People that move well** | The most reworked area: many dated notes on retargeting, feet, hands, held items, turns and landings | Ship the whole motion stack, with checks for pops, sliding and clipping |
| 3 | **Slow proof** | A launch was about 25 s of each judgment (`terra-cube/docs/research/2026-11-27-dev-tools.md:12`). The full run took 76–95 minutes (`:57`, `terra-cube/TODO.md:467`) | Start a test scene in under a second or two. Keep one process alive and reset it |
| 4 | **Tests that fail on a busy machine** | Over twenty bug entries (`2026-11-27-dev-tools.md:11`) | A fixed clock in tests. Frames wait for async work. Time bars only on a quiet machine |
| 5 | **Rare slow frames** | 99th percentile over 30 ms for weeks. Remaking a region with a building took 360–460 ms (`terra-cube/TODO.md:395`). First use of a material took 41 of 54 ms (`terra-cube/crates/cube_game/src/main.rs:1050`). Three guesses in a row at the cause were wrong (`terra-cube/AGENTS.md:88`) | Budgets for uploads and compiles. Shader warm-up. Built-in timing per pass and per system, on by default |
| 6 | **Flickering surfaces** | 375,940 pairs of faces in the same plane, brought to 0 by a tool and a ranking rule (`terra-cube/docs/research/2026-11-16-render-debug-tools.md:73-87`) | A depth-layer rule in the material system, and a tool that finds overlaps |
| 7 | **Light tuned by eye** | Bevy's light volumes ignore walls (`terra-cube/docs/research/2026-12-13-lighting.md:24`). A fog fault meant the sun never lit the fog (`terra-cube/docs/research/2026-11-29-scanned-ground.md:80`). Two shaders tried to undo the camera's exposure (`2026-12-13-lighting.md:10`) | One physical light model with sky visibility and bounce. A tool that compares pictures with reference photographs |
| 8 | **A moving engine** | Breaking releases every 3–5 months. Agents' memory of the API is out of date (`terra-cube/AGENTS.md:79`) | A small, stable API. Examples shipped with it. Errors that say the fix |
| 9 | **Errors that tools hid** | A shader that failed to compile did not fail the picture test (`terra-cube/TODO.md:475`) | Any shader, asset or validation error fails the run |
| 10 | **Rules leaking into the client** | Section 4.2 | Enforce the boundary by type |
| 11 | **The look changed direction** | From plain cubes to scanned realism on 2026-11-29, after three weeks | Do not build one look in. Keep terrain data apart from how it is drawn |
| 12 | **Tests that read printed text** | 338 places matched a log line by its words (`terra-cube/docs/research/2026-11-24-judgments.md:13`) | Structured facts with named fields, for tests and agents |
| 13 | **Test places in a wild world** | One test passed between 1 in 3 and 5 in 6 times. On a prepared stage it passed 13 of 13 (`2026-11-24-judgments.md:60`) | Small named stages: flat, hill, rock, pond |
| 14 | **Builds** | A test program was 2,329 MB with full debug data (`terra-cube/docs/research/2026-12-13-rust-builds.md:3`). Web builds took 10–12 minutes. Parallel worktrees filled disks and once linked old code | Thin crates, few generics, a data-only edit path that needs no build |
| 15 | **Heavy assets** | 659 MB of models in 313 files. Bought people had up to 179,000 triangles and no detail levels | Automatic detail levels, texture packing and size limits at import |
| 16 | **Leaving a world** | The program restarts, because teardown touches about a dozen systems | A world is an object that can be made and dropped cleanly |

**What worked well for agents and should be copied.**

- Each tool answers in a few lines and ends in a clear verdict (`terra-cube/AGENTS.md:81`).
- Rules are held by tests, not only by prose (`terra-cube/AGENTS.md:57`).
- A scripted scene gives a picture, a film strip or a video from one command.
- Debug views show one thing at a time: detail level, normals, surface weights (`terra-cube/crates/cube_game/src/debug.rs`).
- Scripts use the same input path as a player.

They still wanted a way for an agent to drive a running game (`terra-cube/docs/engine.md:514`).

---

## 6. What is data

### 6.1 Format

TOML files, read into typed Rust structs. There are about 48 shared tables with 11,922 lines, plus one `creature.toml` for each of about 50 kinds. Most are lists of rows, such as `[[item]]` or `[[tree]]`. The comment at the top of each file is its only schema.

| Data | Where | Size |
|---|---|---|
| Items | `terra-cube/assets/world/items.toml` | 57 |
| Magic: powers, essences, stones | `magic.toml` | 67 |
| Ground, plants, biomes | `land.toml` | 61 rows |
| Building pieces and materials | `built.toml` | 35 pieces |
| Trees | `flora.toml` | 8 |
| Hamlet, people, camp, skills | One file each | 8–21 rows |
| Clothing | `terra-cube/assets/creatures/wardrobe.toml` | 844 lines |
| How things are held | `held.toml` | 551 lines |
| Fight moves | `terra-cube/assets/creatures/fights.toml` | 1,865 lines |
| A creature | `terra-cube/assets/creatures/ID/creature.toml` | Life, body, clips, roles |

Placement uses ordered rules. The first rule that fits wins. A real one, from `terra-cube/assets/world/land.toml:383`:

```toml
[[cover]]
biomes = ["meadow", "forest"]
path = [0.0001, 0.19]
wet = false
slope = 1
damp = [0.43, 1.0]
patch = { size = 3.1, seed = 241, over = 0.52 }
chance = 0.23
put = "fern"
```

### 6.2 What worked

- **The rule "a new kind is a row; a new ability is code."** Beech, aspen and spruce were added as data alone (`terra-cube/docs/engine.md:365`).
- **Code may not name a kind.** A test enforces it (`terra-cube/AGENTS.md:66`).
- **Files that refuse to load when wrong.** A missing reference, or a building material with no evidence recorded, is an error (`terra-cube/AGENTS.md:70`).
- **Generated files are never edited by hand.** A command remakes them.
- **Text files suit agents.** They are easy to read, compare and merge.

### 6.3 What did not

- The schema lives only in comments. An editor or an agent cannot check a file without running the game's loader.
- Some lists are still code: the biomes, the size scale, rock classes and small flying life (`terra-cube/docs/engine.md:369`).
- Reading by file path does not work in a browser. It forced the `files.bin` bundle.
- Many settings are environment variables and global values. They do not reach workers, and are not saved with the world.
- A change to world tuning changes the world made from a seed. Old saves then need a version check.
- We found no hot reload of these tables. We did not prove that there is none.

---

## 7. The top 20 requirements, ranked

Ranked by how much of this game depends on each one, and by how costly it was to add late. The order is our judgement.

| # | Requirement | Why, in one line |
|---|---|---|
| 1 | **A browser runtime built on workers.** Main thread kept nearly free. Small wasm | The one thing that sank the full game in a page |
| 2 | **A Rust server in charge, with shared rules.** Commands in, events out, prediction and correction, a versioned protocol | Wanted by the game; never built. Client code must be unable to write world state |
| 3 | **Worlds streamed by place.** Compact source data, client-built meshes, detail levels, priorities, small chunks in memory | 81 MB became 0.65 MB; server memory is the first limit |
| 4 | **An asset pipeline with budgets.** GPU-compressed textures, compact meshes, automatic detail levels, content-named files, lasting browser cache, fetch by place | 442 MB first visit; still 139 MB |
| 5 | **Steady frames.** Budgets for uploads and compiles, shader warm-up, timing of every pass and system | 34 ms at the 99th percentile natively; 7.5 of 30 s in uploads and compiles in the page |
| 6 | **A fixed-tick, repeatable ECS.** Stable order, one seeded generator, the same float results in every build | Replays, saves, tests and prediction all rest on it |
| 7 | **Tools for agents.** Fast headless scenes, scripted input, pictures, structured facts, a fixed clock, stages, control of a running game | 25 s launches and 76–95 minute proofs set the pace of all work |
| 8 | **Sending each player only what matters.** Areas of interest, snapshots as differences, sleep for far things, snapshots readable without locks | 6,000 creatures, about 120 awake; one lock stopped a server |
| 9 | **An editable terrain module.** Fine cells, smooth surface, scanned material blending, edits as a journal | The heart of this game. Optional for others |
| 10 | **Bounce light and sky light that follow edits, on WebGPU** | Rooms and forests fail without it. Theirs is native only |
| 11 | **Sky, air, fog, weather, exposure and colour as one system** | Many separate passes fought each other |
| 12 | **Plants at scale.** GPU grass, trees, impostors, one shared wind | Most of the visual target is forest |
| 13 | **A full character motion stack.** Retargeting, motion search, smooth joins, feet, hands, contact data for the server | The most reworked area of the game |
| 14 | **Modular characters.** One skeleton, slots, hidden skin, sockets, held items | Equipment that shows is a core promise |
| 15 | **Physics that shares the world's data.** Character mover, rigid pieces, floating, support and collapse | An outside engine needed a second copy of the land |
| 16 | **Data tables with real schemas.** Checked references, clear errors, hot reload, reach into workers | 12,000 lines of TOML today, with comments as schema |
| 17 | **Saves and several worlds.** Seed, journal, versioned state, clean teardown, gates between worlds | Leaving a world restarts the program |
| 18 | **Paths through a changing world, and cheap far simulation** | Villages of hundreds are the goal; the walk map runs on the tick |
| 19 | **Water, effects, decals, and a rule for surfaces in one plane** | 375,940 clashing face pairs |
| 20 | **Audio, UI, input and camera kits.** Rooms and muffling, small screens, touch, rebinding, cameras that avoid walls | Each was written by hand; none covers phones in the engine-drawn page |

**What should stay in the game:** species, items, recipes, fight rules, minds and daily life, ecology, story, building pieces, and the art itself.

### Size of this customer

Taken or derived from this customer. They describe its load and its current behaviour. They are not targets for our engine.

| Budget | Value |
|---|---|
| World data at arrival | About 2.3 MB measured |
| World data while walking | About 60 KB/s per player measured |
| Download before play | 50 MB suggested in their notes. Not our target; set from outside data |
| Time to play, first visit | 15 s suggested in their notes. Not our target; set from outside data |
| Faces in view | 2 million |
| Draw calls | About 100 for the land after joining regions, in the plain look with no shadows |
| Awake agents per world | 1,700 on one thread at 4 µs each |
| Players per server | 100 bots measured on about 8 cores |
| Creatures known per world | 6,000 and more |
| Frame | 16.7 ms, under 25 ms at the 99th percentile |
