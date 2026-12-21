# Simulation and gameplay systems

What should each non-rendering system look like, and which version should we build first?

Every link was read on 2026-12-14.

## How to read this

- **[M]** means we measured it ourselves. See Appendix 1.
- **[J]** means it is our judgement. No source proves it.
- **[U]** means we could not verify it. The full list is in section 12.
- A link means the page says so. It does not mean we tested it.
- `terra` and `terra-cube` appear only to show what games need. They are not evidence that a design is good.

Words used throughout:

| Term | Meaning |
|---|---|
| ECS | Entity component system. A game object is an id (entity) with pieces of data attached (components). Functions (systems) run over all objects that have certain data. |
| Tick | One step of the game simulation, for example 1/60 of a second. |
| Wasm | WebAssembly. Compiled code that browsers, and servers too, can run. |
| Prediction | The browser runs the player's own movement at once, without waiting for the server. |
| Rollback | When the server disagrees, the browser goes back to the server's state and replays its newer inputs. |
| Deterministic | The same start and the same inputs give exactly the same result. |
| SIMD | One processor instruction that works on several numbers at once. |

## 1. The decisions

| # | Decision | Recommendation | Confidence |
|---|---|---|---|
| 1 | Language for game rules | Rust, in a separate rules crate that owns no state. Build it both as normal server code and as a wasm module that can be swapped while running. Numbers live in data files. TypeScript for screens only. | Medium. Needs experiment `rules-language-loop` |
| 2 | ECS storage | Tables grouped by component set, plus opt-in side storage. A core that does not know Rust types, with a thin typed layer on top | High |
| 3 | Naming every component | One type registry used by saves, network, tools and agents | High |
| 4 | Repeatable results | Not lockstep. But follow a short set of maths rules, and check state hashes in tests | High |
| 5 | Physics | Our own Rust engine, following Box3D's published design ("Soft Step" solver). Queries and character movement first, stacking bodies second | Medium |
| 6 | Character movement | A capsule moved by our code, not by the physics solver | High |
| 7 | Terrain | One chunked voxel store, with two ways to make surfaces: blocky and smooth | Medium |
| 8 | Animation | State machine plus a selection table, with short blends. Motion matching second | High |
| 9 | Motion data | CC0 and CC BY sets, plus generated motion. Avoid LaFAN1 and AMASS | High |
| 10 | Finding paths | Grid search in layers for block worlds; tiled navigation mesh for smooth worlds | Medium |
| 11 | Creature minds | A state tree with scores. Language models may suggest goals, never act each tick | Medium |
| 12 | Sound | Our own Rust mixer inside one AudioWorklet | Medium |
| 13 | Effects | GPU particles described by data. No live fluid simulation | High |
| 14 | Screens | Ordinary HTML over the canvas | High |

## 2. Which language should game rules be written in?

"Game rules" means code that changes game state: moving, hitting, stamina, crafting, creature behaviour. It does not mean menus.

This choice is hard to undo. It also has a real conflict in it:

- The [networking note](networking.md) says predicted rules must run as the same code on both sides.
- The [agent tooling note](agent-tooling.md) says agents should not wait for a Rust build while tuning play.

### 2.1 The four options

| | A. Shared Rust | B. Hot-swapped wasm module | C. TypeScript | D. Embedded script (Luau) |
|---|---|---|---|---|
| What it is | One Rust crate. Compiled into the server, and into the browser's wasm | The same crate, built alone as a small wasm file. Server and browser both load that file | Rules run in the browser's own engine, and in V8 inside the Rust server | A small language with its own runtime, linked into both sides |
| Time from edit to running | Rebuild and relink both sides, then restart | Rebuild one small file, then swap. State stays in the host | Near zero | Near zero |
| Same prediction code on both sides | Same source, two compiled forms | **Same bytes** | Same source, different engines | Same source, same runtime compiled twice |
| Repeatable results | Good, with maths rules [M] | **Best** | Basic maths fine; `Math.sin` and friends may differ [U] | Depends on the maths library built in, and on table order [U] |
| Speed on the server | **Best** | Slower than native | Fast once warmed up; pauses for garbage collection | Slowest |
| Safety | Compiler checks. A crash can end the server | **Walled off.** A crash can be contained | Memory safe. Types can be bypassed | Walled off |
| What agents know | Well | Same as A, plus our module rules | **Best known by volume** | Little public code |
| Debugging in a browser | Weak | Weak | **Best** | We would have to build it |

### 2.2 The evidence

**Iteration time**

- Building only a small crate can be quick. In our toy test, a debug rebuild with 210 systems took 0.3 s for type-erased tables and 6.5 s for the full Bevy set-up. The machine was busy, so treat these as rough [M].
- Rust can patch a running program. Subsecond lists wasm32 as supported. But [only the main crate is patched, and changing a struct's layout can crash the program](https://docs.rs/subsecond/latest/subsecond/).
- Bevy's use of it [did not support wasm, or systems whose parameters change](https://bevy.org/news/bevy-0-17/), as of 0.17.
- Luau's compiler handles [about 950,000 lines in about one second](https://luau.org/performance).
- Microsoft Flight Simulator ships add-ons as wasm. In debug mode it can [patch a module while it runs and keep its memory](https://docs.flightsimulator.com/html/Programming_Tools/WASM/WebAssembly.htm), but not change an existing type. The feature is marked experimental. So wasm rules work in a shipped game, and swapping has the same limit as Subsecond.

**Same code on both sides**

- Roblox lets authors [bind one function that runs on both sides](https://devforum.roblox.com/t/full-release-ship-fair-and-competitive-games-with-server-authority/4727993), in Luau, with prediction and rollback. So a script language can do this at large scale. (Read by the networking note, not by us.)
- Roblox also shows the price. [Only certain engine members may be used inside those functions](https://create.roblox.com/docs/projects/server-authority), and state kept outside the engine does not roll back. Any option needs that rule: **state lives in the ECS, never in the rules code** [J].

**Repeatable results**

- Wasm's deterministic profile fixes [not-a-number values and relaxed SIMD](https://webassembly.github.io/spec/core/appendix/profiles.html). Those, and failing to grow memory, are the main sources of difference.
- Rust built twice also matched bit for bit in our test, as long as we avoided the standard library's `sin`, `cos`, `exp` and `powf` [M]. Rust's own docs say their precision [varies by platform and version](https://doc.rust-lang.org/std/primitive.f32.html).

**Speed**

- A 2019 paper found wasm [about 45% slower than native in Firefox and 55% in Chrome](https://arxiv.org/abs/1901.09056) on a standard set of programs. It is old. We have no current figure for Wasmtime, the usual server-side runtime.
- Luau turns code into machine code [only on x64 and arm64](https://luau.org/performance). In a browser it would be an interpreter running inside wasm.
- Rhai, a script language for Rust, is [2 to 3 times slower than Python 3](https://rhai.rs/book/about/benchmarks.html) in its standard form. That rules it out for rules that run every tick [J].
- A call from JavaScript into wasm costs [3 to 12 nanoseconds](browser-platform.md), so the border between languages is cheap if calls are few.

**Safety**

- Wasmtime checks [every memory access, so a module can only touch its own memory](https://docs.wasmtime.dev/security.html). It can also [stop code that runs too long](https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html).
- Luau is also [built to be sandboxed](https://luau.org/sandbox), but has no memory limit by default.

**What agents know**

| Source | Rust | TypeScript or JavaScript | Limits |
|---|---|---|---|
| [SWE-bench Multilingual](https://www.swebench.com/multilingual.html) (fixing real bugs) | 58% | 35% | One 2025 model. About 43 tasks each |
| [Multi-SWE-bench](https://arxiv.org/html/2504.02605v1), best result | 15.9% | 11.6% TypeScript, 5.1% JavaScript | 2025 models |

- TypeScript is [the most used language on GitHub by monthly contributors](https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/). The same report counts about 3,600 Luau developers.
- So "agents know TypeScript better" is true by volume, but **the two tests we found do not show agents doing worse in Rust**. Both tests are old and small. Neither is about games.

### 2.3 Recommendation

**Write rules in Rust. Shape the crate so it can be built both ways (A and B).**

1. **Numbers first.** Damage, speeds, timings and drop rates live in data files that reload at once. Many tuning edits then need no build at all.
2. **One rules crate.** It holds functions only. It keeps no state of its own. It gets columns of component data in, and gives back changed columns and a list of commands.
3. **While developing**, build that crate as a small wasm module. Swap it on the server and in the browser between two ticks. If a component's layout changed, convert the data through the type registry, or restart from a snapshot.
4. **When released**, start with the native build on the server. Test whether shipping the wasm module there too is fast enough. If it is, use it: both sides then run the same bytes, and a crash stops one rule instead of the world.
5. **TypeScript** for screens, menus and tools. It never changes game state directly.
6. **No script language yet.** If players later write mods, the same wasm border serves them. Luau is the fallback if they need something simpler.

Why not TypeScript everywhere: the server is Rust, so we would embed V8 and copy or share all state across the border every tick. Rules that touch thousands of creatures would sit on the slow side of it [J]. It is still the strongest rival, because its edit loop is the best.

**What would change this answer.** The choice rests on an edit loop we have not measured.

### 2.4 The experiment that settles it: `rules-language-loop`

Status: **not run.** It needs builds, and the disk limit forbids them today.

- Write the same three rules four ways: walking, a sword swing with hit timing, and a stamina effect. Use Rust linked in, Rust as a module, TypeScript, and Luau.
- Give agents 20 small rule changes in each, with hidden tests.

| Measure | Rust module wins if | TypeScript wins if |
|---|---|---|
| Save to new behaviour on both sides, 95th percentile | 3 s or less | Rust takes over 10 s |
| Agent tasks passed | Within 10 points of TypeScript | More than 15 points better |
| Server time per tick, 1,000 players and 1,000 awake creatures | Under 3 ms for rules | Under 3 ms as well |
| State hash equal on both sides after 10,000 ticks | Always | Close enough that corrections cannot be seen |

The limits in this table are our judgement. If results fall between the two columns, choose Rust, because it avoids a second runtime on the server.

## 3. ECS core

### 3.1 State of the art

There are two main ways to store components.

- **Tables** (also called archetypes): all entities with the same set of components sit together, one array per component. Reading many is fast. Adding or removing a component moves the entity to another table.
- **Sparse sets**: each component type has its own packed list. Adding and removing is fast. Reading several components together is slower.

| Library | Storage | Relationships | Notable | Licence |
|---|---|---|---|---|
| Bevy 0.20.1 | Tables, sparse sets by choice | Parent and child, and other links. [One source points at one target](https://docs.rs/bevy_ecs/latest/bevy_ecs/relationship/trait.Relationship.html) | Reflection, observers, [remote protocol by component name](https://docs.rs/bevy_remote/latest/bevy_remote/) | MIT or Apache-2.0 |
| [flecs 4.2](https://github.com/SanderMertens/flecs) | Tables, side storage by choice | Many-to-many pairs, part of the core | Queries that follow links, prefabs, web inspector, [runs in browsers](https://github.com/SanderMertens/flecs) | MIT |
| [hecs](https://github.com/Ralith/hecs) | Tables | None | A small library with no systems of its own | MIT or Apache-2.0 |
| [EnTT 4.0](https://github.com/skypjack/entt) | [Sparse sets, with optional groups](https://skypjack.github.io/entt/md_docs_2md_2entity.html) | None in core | Pay only for what you use | MIT |
| Unity Entities | [Tables in 16 KiB chunks](https://docs.unity3d.com/Packages/com.unity.entities@6.5/manual/concepts-archetypes.html) | Parent and child | [Now shipped with the editor from 6.4](https://discussions.unity.com/t/ecs-development-status-december-2025/1699284/1) | Not open |
| Unreal Mass | [Tables in chunks](https://dev.epicgames.com/documentation/unreal-engine/overview-of-mass-entity-in-unreal-engine?lang=en-US) | Not covered on that page | Built for crowds. [5.9 adds replicated crowds, marked experimental](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes) | Not open |

Useful facts:

- **Splitting is the main cost of rich links.** Flecs stores a link as part of the table's identity. So many different targets make many small tables. It is tuned for [hundreds of thousands of tables](https://www.flecs.dev/flecs/Relationships.html), and still added a [`DontFragment` option](https://www.flecs.dev/flecs/ComponentTraits.html) that keeps a component out of the tables.
- **Change marks can cost or save a lot.** Bevy 0.20 added one mark per whole column. Its own mesh code got [132 times faster](https://bevy.org/news/bevy-0-20/), because unchanged columns are skipped.
- **Whole-slice access helps SIMD.** In Bevy 0.19, updating 10,000 positions took [5.51 µs row by row and 1.87 µs as slices](https://bevy.org/news/bevy-0-19/), both with AVX2.
- **Moving only what changed matters.** Bevy cut parent-to-child position updates [from 1.1 ms to 0.1 ms](https://bevy.org/news/bevy-0-16/) on one large scene by skipping still branches.
- **Hidden order bugs are common.** Bevy 0.20 can [shuffle the order of conflicting systems](https://bevy.org/news/bevy-0-20/) to expose them.

### 3.2 The cost of generic Rust

Rust copies generic code once per type. An ECS with a fully typed interface makes a new copy for each query. We found no published figure, so we measured [M]:

| Version | Wasm for 210 systems, raw | Gzip | Each extra system, raw |
|---|---|---|---|
| Type-erased core | 96 KB | 15 KB | 0.35 KB |
| hecs | 721 KB | 75 KB | 2.9 KB |
| bevy_ecs | 1,074 KB | 179 KB | 3.0 KB |

- A type-erased system was **about 8 times smaller**. It treats a column as plain bytes with a known size.
- Bevy's base cost was 482 KB raw and 136 KB gzipped, before any game code.
- The erased version lacks change marks and checks, so a real one will be bigger.
- This matters more for build time than download [J]. At 215 gzipped bytes per system, even 1,000 Bevy systems add only about 0.2 MB.

How to avoid the cost:

1. Matching, scheduling, change marks and moves are ordinary functions that work on component ids.
2. The typed layer only turns a byte column into a Rust slice. Keep it to a few lines.
3. No trait tricks with long tuples. Use a small macro that lists reads and writes.
4. Check wasm size and build time in every change.

### 3.3 The real options

| Option | For | Against |
|---|---|---|
| **1. Our own tables with an erased core** | Small, quick to build, components can be made while running, and any tool can read any column | We write unsafe code and must test it hard |
| 2. Use hecs or bevy_ecs | Works today | Goes against the "own ECS" rule. Costs above. Bevy releases [every few months](https://bevy.org/news/) with changes |
| 3. Copy flecs in full | Most powerful links and queries | Large. Its hard parts took years |

### 3.4 Build first

**Option 1**, with these parts:

| Part | Design |
|---|---|
| Storage | Tables in fixed-size chunks. Side storage for components that come and go often, such as "burning" |
| Registry | Every component is registered with name, id, size, fields, defaults, version, and marks such as "save", "send" and "predict". Works for components made by data or by a wasm module too |
| Links | A component holds the target. The ECS keeps the reverse list. One target per link kind. Links do not split tables |
| Change marks | One per row and one per chunk column. The network and the save code need "what changed since tick N" |
| Commands | Adding, removing and spawning wait until a fixed point in the tick, and apply in a fixed order |
| Schedule | A short list of named phases. Order inside a phase is written down. Fail at start-up if two systems touch the same data with no order |
| Parallel work | Split one system over chunks. Do not run different systems at once in version one |
| Events | Typed queues read in the next phase. Watchers only for "added" and "removed" |
| Templates | A text file that lists components and children. A template can build on another. Spawning is a copy |

Why this order: tools, saves, network and agents all need the registry. If it comes later, each will invent its own [J].

The registry is proven. Bevy's remote protocol lets any program [query, read, insert and change components by name](https://docs.rs/bevy_remote/latest/bevy_remote/). Its reflection can also [cut generated code compared with per-type saving code](https://docs.rs/bevy_reflect/latest/bevy_reflect/).

**Threads in the browser.** Shared-memory threads need [two special page headers](https://web.dev/articles/webassembly-threads), and the main thread may not block. In Rust they still need [the nightly compiler and a rebuilt standard library](https://wasm-bindgen.github.io/wasm-bindgen/examples/raytrace.html). Bevy's work on this [has been open since 2022](https://github.com/bevyengine/bevy/issues/4078). So the simulation must run well on one thread. Threads are an extra.

### 3.5 Defer

- Many-to-many links and queries that walk links.
- Running different systems at the same time.
- A template editor.

### 3.6 Pitfalls

- Tables with one entity each, caused by using components as flags.
- Order that depends on a hash map or thread timing. Always visit in a fixed order.
- Letting game code hold pointers into tables while spawning.
- Reusing an entity id without a generation number.
- Two ways to write a component, one of which skips the change mark.

## 4. Physics

### 4.1 State of the art

| Engine | Language, licence | State | Same result on every machine? | Notes |
|---|---|---|---|---|
| [Jolt 5.7](https://github.com/jrouwe/JoltPhysics) | C++, MIT | Mature | Yes, as an option. [About 8% slower. Tested on x86, ARM, RISC-V and wasm](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md) | Widest feature list: vehicles, soft bodies, buoyancy, characters |
| [Rapier 0.36](https://github.com/dimforge/rapier/blob/master/CHANGELOG.md) | Rust, Apache-2.0 | Active | Yes, as an option. [No measurable cost since 0.35, with any number of threads](https://github.com/dimforge/rapier/blob/master/CHANGELOG.md) | Voxel shape. Soft bodies with tearing arrived in 0.36 |
| [Box3D 0.1](https://github.com/erincatto/box3d) | C17, MIT | [Its author calls it alpha](https://box2d.org/posts/2026/06/announcing-box3d/) | [Yes, by default, on 64-bit machines](https://github.com/erincatto/box3d/blob/main/docs/simulation.md) | By the author of Box2D. Made for a large open-world game |
| [Avian 0.8](https://github.com/avianphysics/avian) | Rust, MIT or Apache-2.0 | Active | Not discussed in [the release post](https://joonaa.dev/blog/14/avian-0-8) | Lives inside Bevy's ECS |
| [PhysX 5](https://github.com/NVIDIA-Omniverse/PhysX) | C++, BSD-3 | Mature | [Only on one platform and build](https://developer.playcanvas.com/user-manual/physics/ammo-alternatives/) | Strong on GPU and robots |
| Havok | Closed | Mature | [U] | [$50,000 for budgets under $20m](https://www.havok.com/pricing/) [U] |

**Speed.** One public test compares four engines inside Godot. The [blog post](https://godot.rapier.rs/blog/v0-35-0) and the [report in its repository](https://github.com/Ughuuu/benchmarks-repo) disagree on who wins:

| Scene | Rapier, post / report | Box3D, post / report | Jolt, post / report |
|---|---|---|---|
| Pyramid, 3,795 bodies | 14.6 / 24.9 ms | 13.5 / 28.2 ms | 26.9 / 30.1 ms |
| Mixed pile, 5,000 bodies | 11.3 / 11.7 ms | 9.7 / 14.1 ms | 13.7 / 13.3 ms |

- The author publishes a Rapier plug-in. Box3D gained threads between the two runs.
- So the three are in the same class. It does not show a clear winner.
- It ran natively, not in a browser.
- **The useful lesson:** about 4,000 to 5,000 awake, touching bodies fill a 60 Hz tick on a desktop, even with the best engines. Plan for hundreds awake, not thousands [J].

### 4.2 Solvers

The solver decides how bodies push on each other.

| Solver | Idea | For | Against | Use |
|---|---|---|---|---|
| Sequential impulse | Many passes over all contacts at one time step | Simple. [Jolt uses it](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md) | Weaker on long chains | No |
| **Soft Step** (also "TGS Soft") | Several small time steps, each with one pass and springy contacts, then a clean-up pass | [Stiff looking at low cost](https://box2d.org/posts/2024/02/solver2d/). Used by Box2D, Box3D and Rapier's family | More passes over memory | **Rigid bodies** |
| XPBD | Moves positions directly, then works out speeds | [Small steps beat many passes](https://matthias-research.github.io/pages/publications/smallsteps.pdf). Easy to write | [Had trouble with friction](https://box2d.org/posts/2024/02/solver2d/) in Catto's comparison | **Rope and cloth** |
| AVBD (2025) | Solves one body at a time, raising stiffness as it goes | [Claims millions of objects on a GPU](https://graphics.cs.utah.edu/research/projects/avbd/). Demo code is [MIT](https://github.com/savant117/avbd-demo3d) | We found no use in a shipped game, and no patent statement [U] | Watch |

Two details bring most of the speed and stability:

- **Graph colouring** sorts contacts into groups where no body appears twice. Each group can then use SIMD and threads safely. SIMD made one Box2D scene [about 1.9 times faster](https://box2d.org/posts/2024/08/simd-matters/) (SSE2 against plain code).
- **Contact recycling** reuses last tick's contacts when bodies barely moved. It gave Box2D 3.2 [about 40%](https://box2d.org/posts/2026/10/box2d-3.2/). In Avian, a stack of 100 cubes [stood with 4 small steps; without recycling 40 were not enough](https://joonaa.dev/blog/14/avian-0-8).

### 4.3 Repeatable results on every machine

We do not need this for correctness, because the server is in charge. We want it for three reasons [J]: fewer visible corrections, exact replays of bugs, and tests that compare a hash.

It is cheap if done from the start. In our test, plain arithmetic matched bit for bit between native x86 and wasm, even after 600 steps of a toy pile. Standard `sin` differed in 1.2% of inputs, `exp` in 9.8% and `powf` in 11.9% [M].

The rules, taken from [Box2D](https://box2d.org/posts/2024/08/determinism/) and [Jolt](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md):

1. Use our own `sin`, `cos`, `atan2`, `exp` and `pow`. The [`libm` crate](https://github.com/rust-lang/compiler-builtins) (MIT) matched in our test [M].
2. Never let the compiler merge a multiply and an add into one step. Rust does not do this by itself [M, on x86 only].
3. Do not use wasm's relaxed SIMD. Its results [may vary by hardware](https://webassembly.github.io/spec/core/appendix/profiles.html).
4. Use the same lane count everywhere, or prove that results match. Rapier's 8-lane mode [does not work with its repeatable mode](https://rapier.rs/docs/user_guides/rust/determinism).
5. No order from hash maps, thread timing or unstable sorts.
6. In every change, run one scene on x86, ARM and wasm. Compare the hash of all positions.

### 4.4 Shapes for the ground

| Shape | For | Against |
|---|---|---|
| Height field | Small, fast | No caves or overhangs |
| Triangle mesh per chunk | Matches what is drawn. Works for smooth voxels | Costly to rebuild. Godot's voxel module says making the collider costs [3 to 5 times more than making the mesh](https://voxel-tools.readthedocs.io/en/latest/performance/) |
| Voxel grid read directly | An edit changes a few cells. No mesh | Only for block worlds |

- Roblox used [8×8×8 chunks and its own small tree](https://zeux.io/2017/12/30/voxel-terrain-physics/), at about 24.5 bits a triangle, against about 45 with the compact tree of the engine it used before. Building it took about as long as making the mesh.
- Rapier's library stores [one byte a voxel, in 8×8×8 chunks, and marks inner faces](https://docs.rs/parry3d/latest/parry3d/shape/struct.Voxels.html). That stops bodies catching on seams.
- Box3D bakes [about 50,000 building pieces into one shape](https://box2d.org/posts/2026/06/announcing-box3d/) for player strongholds. Survival bases need this.

**Ghost collisions** are the classic fault: a body slides over flat ground and trips on the seam between two triangles. Fix it when building the mesh, by [marking which edges really stick out](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md). Box3D lists this as [a known issue to improve](https://box2d.org/posts/2026/06/announcing-box3d/). Unreal fixed one form of it only [in 5.9](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes).

### 4.5 Moving characters

| Option | For | Against |
|---|---|---|
| **Capsule moved by our code** | Full control. Can be replayed alone, many times, without the rest of the world | We must write pushing, stairs, slopes and moving floors |
| Capsule as a physics body | Pushes and is pushed properly | Fights the solver. Replaying it means replaying the world |

- Box3D, [Jolt](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md) and [Rapier](https://rapier.rs/docs/user_guides/rust/character_controller) all offer the first kind for players. Jolt advises the second only for simple creatures.
- Box3D's steps are a good recipe: [sweep the capsule, move it, gather the surfaces it touches, solve them together, clip the speed](https://github.com/erincatto/box3d/blob/main/docs/character.md).
- Unreal's Mover is a useful model: movement written once, with rollback built in. It is [still experimental in 5.9](https://dev.epicgames.com/documentation/unreal-engine/mover-in-unreal-engine).

**Our design:** movement is a pure function of (movement state, input, read-only world). Walking, swimming, climbing and gliding are modes. Knock-back, dashes and attack lunges are extra moves layered on top, with a start tick and an end tick.

### 4.6 Built for prediction

- Predict the player's own capsule. Also predict things the player is driving or pushing. Show the rest slightly in the past.
- Netcode for Entities rolls back [only the objects that got an update](https://docs.unity3d.com/Packages/com.unity.netcode@6.5/manual/intro-to-prediction.html). Roblox predicts [whole joined groups near the player](https://create.roblox.com/docs/projects/server-authority).
- Unreal offers two modes. Full replay is [accurate but costs more CPU, memory and network](https://dev.epicgames.com/documentation/unreal-engine/networked-physics-overview?lang=en-US). Blending toward the server is cheaper.
- So physics needs: a save and restore call for **one island** (a group of touching bodies), stable ids, and stored contact forces inside the saved state [J]. Without the stored forces, replays differ from the first run.
- Jolt's [notes on rollback](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md) warn that settings changed by game code, such as friction, must be restored by you.

### 4.7 The rest

| Topic | First version | Later |
|---|---|---|
| Fast objects | Sweep fast bodies against the static world. Box2D, [Avian](https://joonaa.dev/blog/14/avian-0-8) and [Rapier](https://github.com/dimforge/rapier/blob/master/CHANGELOG.md) all do this by default | Sweeps between moving bodies |
| Large worlds | Positions as 64-bit, all other maths as 32-bit. Costs Jolt [5 to 10%](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md); Box3D says [a few percent](https://github.com/erincatto/box3d/blob/main/docs/large_worlds.md) | |
| Finding pairs | A tree of boxes. Separate trees for still and moving things | |
| Joints and ragdolls | Ball and hinge joints with limits. Ragdolls run in the browser only, for looks | Ragdolls that try to match an animation |
| Vehicles | Wheels as rays with springs | Full wheels, tracks |
| Breaking things | Pieces cut in advance, held by breakable links. [CoACD](https://github.com/SarahWeiii/CoACD) (MIT) splits a mesh into simple solid parts. NVIDIA [Blast](https://github.com/NVIDIAGameWorks/Blast) is worth reading | Cutting while playing |
| Rope and cloth | XPBD, in the browser only | Shared ropes that carry weight |
| Floating | Push up by volume under water, plus drag. Jolt has [working code](https://github.com/jrouwe/JoltPhysics) | Waves that push boats |

### 4.8 The real options

1. **Our own Rust engine, following Box3D.** The code is C17 and MIT, and its layout is [almost the same as Box2D's](https://box2d.org/posts/2026/06/announcing-box3d/), which has the best explanations we found.
2. **Our own design from papers.** More freedom, more mistakes.
3. **Rapier, for now.** Fastest to a result. It breaks the "own physics" rule, but could stand in while we test the rest.

### 4.9 Build first

**Option 1, in this order.** Each step is useful alone.

1. Shapes, the box tree, and queries: rays, sweeps and overlaps.
2. The character capsule against terrain chunks. Most of a survival game needs only this and step 1.
3. Rigid bodies with Soft Step, islands, sleep and recycling.
4. Joints, breakable links, floating.
5. Save and restore for one island. Predicted pushing and vehicles.

**Test against others.** Run the same scenes in Rapier and Box3D as outside programs, and compare. They need not be in our product. This is the best defence against quiet physics bugs [J].

### 4.10 Defer

Soft bodies that affect play, tracked vehicles, live cutting, GPU physics, AVBD.

### 4.11 Pitfalls

- Starting with stacking boxes. Games need queries and movement first.
- Colliders built on the main thread.
- One body per building piece.
- Replaying the whole world to correct one player.
- Trusting browser speed from native tests. No four-way browser test exists [U].

## 5. Animation

Terms: a **clip** is one recorded movement. A **pose** is the position of every bone at one moment. **Skinning** bends the visible mesh to follow the bones. **Root motion** is movement of the whole body stored in the clip.

### 5.1 State of the art

| Way to choose what plays | How it works | For | Against |
|---|---|---|---|
| State machine and blend tree | Named states, with rules for moving between them | Easy to read, test and debug | Rules multiply as moves are added |
| Selection table ("chooser") | [Rows of conditions, each naming an asset](https://dev.epicgames.com/documentation/unreal-engine/dynamic-asset-selection-in-unreal-engine?lang=en-US) | Data, not code. Easy for agents to add a row | Needs good blending |
| Motion matching | Many times a second, [search a database for the pose that best fits](https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-matching-in-unreal-engine) the body and the path ahead | Natural movement with few hand-made links | Needs a lot of good data |
| Learned motion matching | Small neural networks replace the database | Ubisoft cut [590 MB to 17 MB, and 8.5 MB when rounded](https://www.ubisoft.com/en-us/studio/laforge/news/6xXL85Q3bF2vEj76xmnmIu/introducing-learned-motion-matching) | Must retrain after every change |

- Unreal is moving these onto a new animation system. It is [experimental in 5.9](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes).
- Motion matching does run in a browser. One developer ran Unreal 5.8's sample there, [choosing from over 500 clips each frame](https://forums.unrealengine.com/t/running-ue-5-8-natively-in-the-browser-via-webassembly-webgpu-game-animation-sample/2838620). It is one person's report.
- A small, readable version with a web demo is [MIT code](https://github.com/orangeduck/Motion-Matching). Its sample data is not free for commercial use.

### 5.2 Build first

1. **Clip format.** Take in glTF. Compress offline.
2. **Playback.** Sample, blend, layer, mask by body part. All on the CPU, in Rust. The server needs some poses for hits.
3. **State machine plus selection table**, both as data.
4. **Short blends** with "dead blending".
5. **Fix-ups.** Two-bone leg and arm solver, foot placement, look-at.
6. **GPU skinning.**
7. **Motion matching** for walking and running, once enough data exists.

Why this order: melee, tools and creatures need exact, named moves. A state machine gives that. Motion matching improves walking, and can later replace one state without touching the rest [J].

### 5.3 The parts

**Compression.** [ACL](https://github.com/nfrechette/acl) (C++, MIT) is the model to follow. It squeezed 9.8 hours of motion [from 1,429 MB to 67 MB, about 21 to 1, with at most 0.01 cm of error](https://github.com/nfrechette/acl/blob/develop/docs/cmu_performance.md). One pose takes [0.7 to 22 µs on an old iPad](https://github.com/nfrechette/acl/blob/develop/docs/decompression_performance.md), depending on the skeleton. It is tested on wasm. Port the main path only: even samples, a bit rate chosen per bone, and error measured on a pretend skin point [J].

**Blending.** Plain cross-fades run both clips. *Inertialisation* stops the old clip and fades out the difference. [*Dead blending*](https://www.theorangeduck.com/page/dead-blending) guesses the old clip forward and fades to the new one. It needs only the current pose and speed. It is simpler and looks better on big changes. Keep blends short, because long guesses go wrong.

**Skinning on WebGPU.** Run it in a compute shader. Write skinned vertices to a buffer once, then reuse them for the main view and every shadow. A 60-bone body needs 2,880 bytes of matrices, so 200 bodies need about 0.6 MB a frame (our arithmetic). We found no current benchmark of browser crowds [U].

**Crowds.** Far bodies play from a texture of baked poses, with no per-body CPU work. Expect trade-offs: one three.js author found this [not fast enough for 2,024 bodies](https://discourse.threejs.org/t/utsubo-2024-webgpu-experiment/60492) and moved to compute. Update far bodies less often first [J].

**Root motion and the network.** Two rules [J]:

- *Walking*: code moves the capsule. The animation follows it. Holden's [comparison](https://www.theorangeduck.com/page/code-vs-data-driven-displacement) lists the fixes for sliding feet: limit how fast the body is pulled toward the capsule, clamp the gap, then lock the feet.
- *Attacks, dodges and climbs*: extract the root path from the clip into a small curve when building assets. The curve becomes a movement layer, run by the same code on both sides. Clips are never evaluated just to know where a player is.

**Warping** bends the root path so that a leap [lands on a chosen target](https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-warping-in-unreal-engine). In a networked game, the target must be part of the predicted state [J].

**Hits.** A sword's path should come from the same baked curves: hand and blade positions by tick. The server sweeps between them. This avoids running full skeletons on the server for every player [J].

**Events on clips** (footstep, swing start) come in two kinds. Kind one is cosmetic and may be skipped. Kind two changes the game, and must be ticks in the ability data, not in the clip [J].

**Full-body solving.** Start with two-bone. FABRIK (a simple chain solver) helps with tails and ropes. Leave full-body for later.

**Moving clips between skeletons.** Fix one standard human skeleton early. NVIDIA's [SOMA retargeter](https://github.com/NVIDIA/soma-retargeter) and Meta's [Momentum](https://github.com/facebookresearch/momentum) are open (Apache-2.0 and MIT). Do this offline.

**Faces.** Support a list of face shapes. Defer real speech animation. Meta's [MHR](https://github.com/facebookresearch/MHR) body has 72 expression controls, under Apache-2.0. NVIDIA's [Audio2Face SDK](https://github.com/NVIDIA/Audio2Face-3D-SDK) is MIT.

**Physics-driven bodies** learned by training are strong in research ([ProtoMotions](https://github.com/NVlabs/ProtoMotions), [MimicKit](https://github.com/xbpeng/MimicKit), both Apache-2.0). Defer: they need full simulation per body.

### 5.4 Motion data and its licences

| Source | Size | Terms | Use? |
|---|---|---|---|
| [100STYLE](https://www.ianxmason.com/100style/) | Over 4 million frames, 100 walking styles | CC BY 4.0. Credit needed | **Yes** |
| [Quaternius library](https://quaternius.com/packs/universalanimationlibrary.html) | Over 120 game clips, with and without root motion | CC0 | **Yes** |
| Mixamo | Large | [Free in games. Not to be shared as raw files. Not for training models](https://community.adobe.com/questions-696/mixamo-faq-licensing-royalties-ownership-eula-and-tos-589400) (Adobe forum copy) | Only for quick tests. Our asset files could count as sharing |
| CMU | 9.8 hours in the set ACL uses | [Search results quote both "free for all uses" and "for research"](https://mocap.cs.cmu.edu/resources.php) [U] | Ask first |
| [LaFAN1](https://github.com/ubisoft/ubisoft-laforge-animation-dataset) | 4.6 hours | CC BY-NC-ND: no commercial use | **No** |
| [AMASS](https://amass.is.tue.mpg.de/license.html) | Large | No commercial use, and no training for it | **No** |
| [BONES-SEED](https://huggingface.co/datasets/bones-studio/seed) | 142,220 clips, 288 hours | [Only firms under $1m revenue, or universities. Ends when you grow. No sharing](https://bones.studio/info/seed-license) | **No**, too risky |

Watch for hidden terms: code may be free while its sample data is not.

### 5.5 Generated motion

- [Kimodo](https://github.com/nv-tlabs/kimodo) (NVIDIA, 2026) turns text, key poses and paths into motion. It needs [about 17 GB of GPU memory, or under 3 GB with the text part on the CPU](https://github.com/nv-tlabs/kimodo).
- Its code is Apache-2.0. Most models use the [NVIDIA Open Model License](https://www.nvidia.com/en-us/agreements/enterprise-software/nvidia-open-model-license/), which allows commercial use and claims no rights over output. **The SMPL-X version is for research only.**
- [ARDY](https://github.com/nv-tlabs/ardy) does this live. It was tested on an RTX 4090, so it is not for browsers. It also relies on a text model with its own access terms.
- Tencent's [HY-Motion](https://github.com/Tencent-Hunyuan/HY-Motion-1.0) licence excludes the EU, UK and South Korea, and bars using its output there. **Avoid.**

### 5.6 How agents can make and check animation

Making:

1. Describe the move and its key poses in a text file.
2. Generate several versions. Pick by score, then by eye.
3. Clean up with the same solver the game uses.
4. Tag contacts, swing windows and loops automatically, then review.

Checking. These numbers need no eyes. The first two come from [Kimodo's benchmark](https://research.nvidia.com/labs/sil/projects/kimodo/docs/benchmark/metrics.html):

| Check | Measure |
|---|---|
| Sliding feet | Share of frames where a toe is under 5 cm and moves faster than 0.2 m/s |
| Contacts | Do marked contacts agree with height and speed? |
| Loop | Gap in pose and speed between the last frame and the first |
| Pops | Largest jump in joint speed across a change |
| Limits | Joints past their range; limbs through the body |
| Timing | Does the blade cross the target inside the hit window? |
| Match | Largest gap between capsule and hips |

Then look: a strip of poses from the front and side, with foot paths drawn. Numbers catch faults. Only a picture shows whether a move reads well [J].

### 5.7 Defer and pitfalls

Defer: learned motion matching, full-body solving, muscles, speech, animation run fully on the GPU.

Pitfalls:

- Game timing hidden in clips.
- Different skeletons for each asset pack.
- Building a graph editor before the data format is settled.
- Judging motion only from still pictures.
- Motion matching with ten minutes of data.

**Code to study:** ACL (MIT), [ozz-animation](https://github.com/guillaumeblanc/ozz-animation) (MIT, tested on wasm), Motion-Matching (MIT), [Esoterica](https://github.com/BobbyAnguelov/Esoterica) (MIT, a full engine with an animation graph). Do not copy from [AI4AnimationPy](https://github.com/facebookresearch/ai4animationpy): it is non-commercial.

## 6. Navigation and creature behaviour

### 6.1 Finding a path

Terms: a **navigation mesh** (navmesh) is a map of flat areas a body can walk on. A **flow field** stores, for each cell, which way to go to reach one goal.

| Option | How | Best for | Weak at |
|---|---|---|---|
| Navmesh, [Recast](https://github.com/recastnavigation/recastnavigation) style | Turn the world into small boxes, drop what cannot be walked, join the rest into polygons. Done tile by tile | Smooth ground, buildings | Rebuilding after each edit. One mesh per body size |
| **Grid search in layers** | Search chunk to chunk first, then cell to cell | Block worlds, constant edits | Smooth slopes, large bodies |
| Flow field | One field shared by all who want the same goal | Hordes | Many different goals |

- Recast is used by [Unity, Unreal, Godot and O3DE](https://github.com/recastnavigation/recastnavigation), under the free Zlib licence. A Rust port, [rerecast](https://github.com/janhohenheim/rerecast), covers building the mesh but not searching it. It is young.
- Godot's voxel module says navmeshes on edited terrain are [hard, because they must be rebuilt again and again](https://voxel-tools.readthedocs.io/en/latest/navigation/).
- Flow fields use [10×10 cell sectors, joined by gateways, and share work between units](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter23_Crowd_Pathfinding_and_Steering_Using_Flow_Field_Tiles.pdf). One Rust version builds an open route in [3 ms, but a maze in 283 ms](https://docs.rs/crate/bevy_flowfield_tiles_plugin/latest/source/README.md). So give it a time budget.
- A 2026 paper claims [1,000 walkers at over 350 frames a second](https://arxiv.org/abs/2602.04130) with a Recast base. We did not check it.

**Build first:** layered grid search for villagers in block worlds. Then a tiled navmesh for smooth worlds. Both sit behind one interface: "path from A to B for this body", answered some ticks later. Rebuild only touched tiles, on a budget. **Add flow fields** when a game has hordes.

**Avoiding each other.** ORCA has each body [take half the effort to avoid a crash](https://gamma.cs.unc.edu/ORCA/). It handles thousands in a few milliseconds. [RVO2](https://github.com/snape/RVO2) is Apache-2.0. Start with simple pushing apart, and use ORCA for crowds near players [J].

### 6.2 Choosing what to do

| Option | Idea | Verdict [J] |
|---|---|---|
| Behaviour tree | Re-checks a tree of choices again and again | Well known, but costly to re-check and easy to tangle |
| **State tree** | [States in a tree. New choices are made only when a change is triggered](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-state-tree-in-unreal-engine) | **Base** |
| **Scores** (utility) | Give each option a score. Pick the best | **Use inside the state tree** for needs, such as hungry or afraid |
| Planners (GOAP, HTN) | Search for a chain of actions to reach a goal | Later, for villagers' work. An open example: [Fluid HTN](https://github.com/ptrefall/fluid-hierarchical-task-network) (MIT) |

State trees fit agents well. They are data, each state can be tested alone, and "why did it do that?" has one answer: the path and the last trigger.

**Senses.** Copy Unreal's shape: [sight, hearing and damage, each with a range, a larger range for losing sight, and a memory time](https://dev.epicgames.com/documentation/unreal-engine/ai-perception-in-unreal-engine?lang=en-US). Spread sight checks over ticks.

### 6.3 Doing less when far away

Needs from the example games: 1,000 players on one server, and 6,000 creatures with about 120 awake ([terra](customer-terra.md), [terra-cube](customer-terra-cube.md)).

| Level | When | What runs |
|---|---|---|
| Live | Near a player | Everything, each tick or every few ticks |
| Coarse | Loaded, not near | Moves along its path, no physics. Thinks about once a second |
| Asleep | Not loaded | Nothing. On waking, work out what should have happened |

- Unreal's crowd system also has [four levels, set by distance and by a maximum count](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-mass-gameplay-in-unreal-engine). **The count cap matters most**: it holds the tick when players gather.
- Paper, a Minecraft server, slows animals, monsters and villagers beyond [32 blocks, and wakes a few now and then](https://docs.papermc.io/paper/reference/spigot-configuration/).
- "Work out what should have happened" needs jobs written as start time plus length. Design villager jobs that way from day one [J].

### 6.4 Characters driven by language models

- Research shows it can be done: [25 agents in a small town](https://arxiv.org/abs/2304.03442), and [10 to over 1,000 in Minecraft](https://arxiv.org/abs/2411.00114). Both are studies, not shipped games.
- We found no solid cost per player hour [U].
- **Rule:** the model runs outside the tick. It gives a goal, a mood or a line of speech, from a fixed list of allowed actions. The state tree carries it out. If the model is slow or down, the creature acts normally.
- Player text must never become an instruction with power. The server checks each action as it would a player's.
- Defer until villagers work well without it.

### 6.5 Pitfalls

- Every creature searching for a path in the same tick.
- Behaviour that needs a player nearby to be right.
- Paths that ignore edits made after they were found. Re-check the next few cells while walking.
- Tuning by watching. Run 100 villagers for ten game days with no window, and count the stuck ones.

**Code to study:** Recast (Zlib), rerecast (MIT or Apache-2.0), [landmass](https://github.com/andriyDev/landmass) (MIT or Apache-2.0), [navcat](https://github.com/isaac-mason/navcat) (MIT), [bevy_northstar](https://docs.rs/crate/bevy_northstar/latest) (MIT). [Veloren](https://github.com/veloren/veloren) is a Rust voxel game with simulated characters, but it is GPL-3.0: **read about it, do not copy it.**

## 7. Audio

### 7.1 The options

| Option | For | Against |
|---|---|---|
| Browser audio nodes | Quick. Includes [3D sound through measured ear filters (HRTF)](https://developer.mozilla.org/en-US/docs/Web/API/PannerNode/panningModel) | Cannot be tested without a browser. Different from a native client. Cost per sound is out of our hands |
| **Our own mixer in an AudioWorklet** | Same Rust code everywhere. Can render to a file in tests | We write everything. Late work is heard as clicks |
| Buy FMOD or Wwise | Best tools for sound designers | Closed. Breaks the "own code" rule |

An **AudioWorklet** runs our code on the browser's audio thread. It works in blocks of [128 samples, about 3 ms](https://developer.chrome.com/blog/audio-worklet-design-pattern). It works in all main browsers ([support data](https://github.com/mdn/browser-compat-data/blob/main/api/AudioWorklet.json)).

**Build first:** our own mixer, as a small wasm module of its own. It gets commands through a queue. It must not share a lock with the game, or allocate while playing.

Why: sound becomes testable. An agent can render ten seconds of a scene to a file and check loudness, clipping, timing and which sounds played [J].

### 7.2 Design

| Part | First version |
|---|---|
| Sound events | The game says "footstep, wet stone, here". Data picks the clip, pitch and volume. The FMOD and Wwise idea |
| Voice limits | About 32 to 64 real voices [J]. The rest are tracked but silent. Limits per kind of sound, with priority |
| Buses | Music, speech, effects, interface. Others duck under speech |
| Position | Left-right pan, distance, and a filter for distance and walls |
| Walls | One ray per important sound, a few times a second. Blocked means quieter and duller |
| Rooms | Zones that set the echo. In a voxel world, estimate room size by casting rays around the listener |
| Music | Layers that start on the beat, and fade in and out |

**Ear filters** (HRTF) come second. Offer them for headphones.

**Bent and bounced sound.** [Steam Audio](https://github.com/ValveSoftware/steam-audio) is Apache-2.0 and has ear filters, blocking, echoes and paths around corners. It gives no browser build [U], and warns that live echoes have [a significant CPU cost](https://valvesoftware.github.io/steam-audio/doc/capi/guide.html). Use it as reading. Microsoft's Project Acoustics is [archived](https://github.com/microsoft/ProjectAcoustics).

### 7.3 Loading sound

- Use **Opus** for everything long.
- Decode short sounds in full. Decoded sound is [32-bit float](https://developer.mozilla.org/en-US/docs/Web/API/AudioBuffer), so stereo at 48 kHz takes 23 MB a minute (our arithmetic). Mozilla suggests this only for sounds [under 45 seconds](https://developer.mozilla.org/en-US/docs/Web/API/AudioBuffer).
- Stream music and speech with WebCodecs' `AudioDecoder`. It is in Chrome 94, Firefox 130 and Safari 26, but [not in Firefox for Android](https://github.com/mdn/browser-compat-data/blob/main/api/AudioDecoder.json). There, use a wasm build of [libopus](https://github.com/xiph/opus) (BSD style).
- Safari's Opus support has [been partial on desktop](https://caniuse.com/opus). Test each file type on real devices.

### 7.4 Defer and pitfalls

Defer: traced echoes, voice synthesis, a sound editor.

Pitfalls: sound before the player's first click is blocked; loading a sound at the moment it should play; a hundred copies of one sound; sound driven by server messages instead of local prediction.

**Code to study:** [Firewheel](https://github.com/BillyDM/Firewheel) and [Kira](https://github.com/tesselode/kira) (Rust, MIT or Apache-2.0), [miniaudio](https://github.com/mackron/miniaudio) (public domain or MIT-0 [U]).

## 8. Visual effects

**State of the art.** Unreal's Niagara and Unity's VFX Graph share one idea: particles live on the GPU, and small data-described steps run in order. In Niagara, [a system holds emitters; each has steps for spawning, updating and drawing](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-niagara-effects-for-unreal-engine). Data interfaces let particles read the world.

| Option | For | Against |
|---|---|---|
| CPU particles | Simple. Can hit things | A few thousand at most [J] |
| **GPU particles from a data file** | Tens of thousands and more. One format for tools and agents | More work; collision only with what is on screen |
| Live fluids | Beautiful | Unreal's own are [still beta, and it suggests baking them to image strips](https://dev.epicgames.com/documentation/unreal-engine/fluid-simulation-in-unreal-engine---overview?lang=en-US) |

**Build first:**

1. A text format: spawn, start values, steps, drawing. A fixed list of about 25 steps, such as gravity, drag, noise, colour over life [J].
2. A generator that turns it into one compute shader for each effect.
3. Flat pictures, stretched sparks, small meshes, and lit smoke from image strips.
4. Ribbons, for sword trails.
5. Decals (marks laid on surfaces), with a fixed maximum.
6. Budgets by count and by screen area. Overdraw (many clear layers in one spot) is the usual cost.

**Defer:** live fluids, a graph editor, particles that change the game.

**Pitfalls:** one draw call per effect; sorting everything; a shader built at first use, which stalls. Warm them up while loading.

**Code to study:** [Hanabi](https://github.com/djeedai/bevy_hanabi) (Rust, MIT or Apache-2.0). It has ribbons and [runs in browsers only through WebGPU](https://github.com/djeedai/bevy_hanabi/blob/main/docs/wasm.md).

## 9. World

### 9.1 Terrain

| Option | For | Against |
|---|---|---|
| Height field | Tiny and fast. Far views are easy | No caves. Digging only makes pits |
| Smooth voxels | Dig anything | More memory, harder detail levels, slower colliders |
| **One voxel store, made from a height rule plus edits** | Untouched land costs almost nothing. Any place can be dug | Two surface makers to maintain |

**Build first: the third.** A chunk is one of three things: empty, solid, or stored. Untouched chunks come from the seed. Only edits are saved and sent. Godot's voxel module networks terrain this way: [send edited blocks, and let the client build the rest](https://voxel-tools.readthedocs.io/en/latest/multiplayer/).

The same store serves both example games:

- **Block worlds:** cells hold a material. Faces are drawn flat.
- **Smooth worlds:** cells also hold distance to the surface, in 8 or 16 bits. The voxel module prefers [16 bits when there are detail levels](https://voxel-tools.readthedocs.io/en/latest/smooth_terrain/).

A 32×32×32 chunk at 16 bits is 64 KB before packing (our arithmetic).

**Making smooth surfaces:**

| Method | Speed | Detail levels |
|---|---|---|
| Surface Nets | [About 20 million triangles a second on one 2.5 GHz core](https://github.com/bonsairobo/fast-surface-nets-rs), says its author | Seams are your problem |
| **Transvoxel** | Slower, by [one developer's account](https://gamedev.net/forums/topic/719387-surface-nets-lod-chunk-structure) | [Built for it: special cells join two levels](https://transvoxel.org/) |
| Dual contouring | Slower | Sharp edges, but seams are hard |

**Pick Transvoxel.** Its author states it is [free of patent claims](https://transvoxel.org/), and its [tables are MIT](https://github.com/EricLengyel/Transvoxel).

**An edit must feel instant.** Predict it, remesh that chunk first, and build its collider at the same time.

### 9.2 Plants and placement

- Unreal's PCG is the model: a graph of steps over points that carry data. Its best idea is [grid sizes by scale: big cells for trees, small ones for grass, made near the player while running](https://dev.epicgames.com/documentation/unreal-engine/using-pcg-generation-modes-in-unreal-engine?lang=en-US).
- **Build first:** a list of placement rules in data (density, slope, height, distance from others, seed). No graph. The result for a cell depends only on the seed, the cell and the rules.
- **Trees that can be felled are game objects. Grass is not**: the GPU makes it.
- Removed plants are saved as "gone" marks by cell.
- Pitfall: at coarse detail, plants [float or sink](https://voxel-tools.readthedocs.io/en/latest/instancing/). Place them from the density rule, not from the mesh.

For patterns such as dungeons, [WaveFunctionCollapse](https://github.com/mxgmn/WaveFunctionCollapse) and [DeBroglie](https://github.com/BorisTheBrave/DeBroglie) are MIT. For noise, [FastNoiseLite](https://github.com/Auburn/FastNoiseLite) is MIT. Check any noise for equal results on server and browser.

### 9.3 Weather and time of day

One shared state: time, clouds, rain, wind, temperature. The server owns it and sends key points. The browser blends between them. Sky, sound, plants and rules all read the same values.

### 9.4 Large worlds

Terms: a 32-bit number has about 7 digits. At 10,000 km from the centre, [its smallest step is about one metre](https://github.com/erincatto/box3d/blob/main/docs/large_worlds.md).

| Option | For | Against |
|---|---|---|
| Move the world's centre now and then | Old and simple | Awful with many players on one server |
| **64-bit positions in the simulation, 32-bit from the camera for drawing** | Simple to think about. [Jolt](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md) and Box3D do it | GPUs have no 64-bit floats in WebGPU, so convert first |
| Whole-number cells plus a small offset | Exact at any size. [big_space](https://github.com/aevyrie/big_space) does it | Every sum handles two parts |

**Pick the second.** Use whole-number chunk ids for storage and network. Send positions relative to a chunk.

**Loading.** Unreal's defaults are a fair start: [128 m cells and a 256 m range, with at most 4 loading at once](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine?lang=en-US). Three rules [J]: load by importance rather than distance alone; keep collision ahead of the player; never show a hole.

### 9.5 Defer and pitfalls

Defer: flowing water in voxels, erosion while playing, planets you can walk around, a placement graph.

Pitfalls: changing the world rule after people have saved worlds (give it a version); a remesh for each block in a big explosion (batch them); light and paths that forget an edit.

**Code to study:** [godot_voxel](https://github.com/Zylann/godot_voxel) (MIT) is the best single source for smooth terrain, streaming and edits.

## 10. Gameplay foundation

### 10.1 Each system

| System | Learn from | Build first | Defer |
|---|---|---|---|
| **Input** | Unreal Enhanced Input: [named actions, sets of bindings that turn on and off, triggers such as "hold", and injected fake input](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine) | The same, as data. Tests and agents use the injected path. Predicted input is a small fixed struct per tick | Touch gestures |
| **Abilities** | Unreal GAS (10.2) | Attributes, effects, tags, abilities, all as data | Player-made spells |
| **Tags** | Names in a tree, such as `state.stunned` | One registry. Numbers when running, names in files | |
| **Timers** | | Stored as an end tick, never as a countdown. Survives rollback and saves | |
| **Interaction** | | "What am I looking at?" with a ranked list, a prompt and a reach check on the server | |
| **Inventory** | | Slots with item id, count and own data. Every move is one server action that fully happens or does not | Trading between servers |
| **Quests and talk** | [Yarn Spinner](https://github.com/YarnSpinnerTool/YarnSpinner) and [ink](https://github.com/inkle/ink), both MIT, with [Rust](https://github.com/YarnSpinnerTool/YarnSpinner-Rust) [ports](https://github.com/bladecoder/blade-ink-rs) | Quests as state trees over events and tags. Talk in Yarn's text format | Own talk language |
| **Cameras** | Cinemachine: [many virtual cameras, one real one, and a brain that picks and blends](https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/concept-essential-elements.html) | The same: follow, orbit, aim, plus wall avoidance and shake | Camera paths |
| **Saving** | | 10.3 | |
| **Settings** | | One typed list with ranges. The screen is made from it | |
| **Cutscenes** | Unreal Sequencer | Timed tracks that set components by name. Skippable. Uses the registry | An editor |

### 10.2 Abilities

The GAS idea is sound: [numbers live in attributes; effects change them for an instant, a time or for ever; tags say what is allowed; cues play sound and light](https://github.com/tranek/GASDocumentation).

Its known faults, from the [same guide](https://github.com/tranek/GASDocumentation): it needs a lot of set-up code; ending an effect is not predicted; short cooldowns suffer with delay; multiplying effects combine in surprising ways.

Fix them in ours [J]:

- Fixed maths order, written down: base, then add, then multiply, then clamp.
- Everything is stored by start tick and end tick. So endings can be predicted too.
- An ability is a timeline in data: wind-up, active, recovery, with cancel windows.
- Each number can explain itself: "42 = 30 base + 10 sword + 5% wet".

### 10.3 Saving

- Save by component name and version, using the registry. Unknown data is kept, not dropped.
- Terrain edits are kept by chunk. Things are kept by region. Players are kept alone.
- On the server, one embedded database such as SQLite. Write from a copy, off the main thread, every few seconds.
- In the browser, only settings and caches. SQLite can [store in the browser's private file area](https://www.sqlite.org/wasm/doc/trunk/persistence.md), and one mode needs no special headers.
- Keep old saves in the tests. Load each one in every build.

### 10.4 Screens

| Option | For | Against |
|---|---|---|
| **HTML over the canvas** | Text, languages, screen readers, typing and layout all work. Agents know it | Moving many labels every frame is slow |
| Our own, drawn in the canvas | Same on native | We would rebuild text, input and accessibility |
| HTML drawn inside the canvas | HTML on a sign in the world. [Stays readable to screen readers](https://developer.chrome.com/blog/html-in-canvas) | Shipped in Chrome 157, October 2026. [Not in Firefox or Safari](https://github.com/mdn/browser-compat-data/blob/main/api/CanvasRenderingContext2D.json) |

**Build first:** HTML for menus and most of the display. Draw name tags, health bars and damage numbers in the engine, as text from an image atlas. Treat the third as a bonus.

Languages: every text has an id from the first day. [Fluent](https://github.com/projectfluent/fluent-rs) (Apache-2.0) handles plurals and grammar.

Accessibility from the start: rebinding, text size, colour choices, less shake, captions with direction.

### 10.5 Do we need a script language?

No, not now. See section 2. Data files cover tuning. A wasm module covers changed rules. Mods can come later through the same door.

An early example exists for Bevy. [Wasvy](https://github.com/wasvy-org/wasvy) loads wasm mods, but passes components as JSON text. Avoid that: share plain columns of bytes instead [J].

### 10.6 Pitfalls

- An ability system so general that a sword swing needs six files.
- Countdown timers, which break rollback.
- Game state that exists only in the screen code.
- A cutscene that changes state in ways the server never saw.

## 11. Order of work and main risks

### 11.1 Order

Each step ends in something that can be checked.

| # | Step | Checked by |
|---|---|---|
| 1 | Component registry, tables, change marks, save and load | Any component read and changed by name. Load what was saved |
| 2 | Maths rules, and a state hash | Same hash on x86, ARM and wasm |
| 3 | Experiment `rules-language-loop` | The table in 2.4 |
| 4 | Voxel store, one surface maker, queries, capsule | Walk, jump and dig in a browser, against a server |
| 5 | Input, camera, abilities, sound events | One full fight, with 150 ms of delay |
| 6 | Clips, state machine, skinning, foot fixes | Foot-slide score under a set limit |
| 7 | Paths, state trees, three levels of creature | 100 villagers for ten days, none stuck |
| 8 | Bodies, joints, breaking pieces | Same scenes as Rapier and Box3D, similar results |
| 9 | Effects, placement, weather, second surface maker | Budgets hold |
| 10 | Motion matching, ear filters, planners | Better scores than what they replace |

### 11.2 Main risks

| Risk | Why | What to do |
|---|---|---|
| **Too much at once** | Each system here is a product elsewhere | Follow the order. One example game drives each step |
| **Physics bugs that look like game bugs** | Box3D's author has written engines since 2004, and still calls it alpha | Queries first. Compare with other engines |
| **The rules language is wrong** | The edit loop has not been measured | Run the experiment before writing many rules |
| **Threads in browsers** | Need special headers and nightly Rust | Everything must run on one simulation thread |
| **Motion licences** | The best known sets are not for commercial use | Record source and licence for each clip. Fail the build without them |
| **Unreal in the browser** | 5.9 [builds for browsers, as an experiment](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes) | Compete on load time and on how well agents can work, not on features |

## 12. What we could not verify

**Limits of this research**

- The web search allowance was shared and ran out several times. Some areas had one search, not many.
- The network failed near the end. A few last checks were not made.
- Many pages were read through a summary tool, not word by word.

**Open facts**

| Claim | State |
|---|---|
| `Math.sin` and others may differ between browsers | Widely said. We could not open the language standard to quote it |
| CMU motion terms | Quoted two ways in search results. Its own page would not open securely |
| Mixamo terms | From an Adobe forum copy. The official page refused us |
| Havok's price | From search results. The page itself did not open. Coverage says it is per game |
| Steam Audio in a browser | We found no build. That does not prove there is none |
| AVBD in shipped games, and patents | Nothing found |
| Browser crowd speed | No current benchmark found |
| Cost of language-model characters | Only vendors' and bloggers' claims |
| Four-way physics speed in browsers | No test found |
| Wasmtime's speed against native today | Only the 2019 browser paper |
| Motion matching over a network | No good source found. Our design is judgement |
| Navmesh tile rebuild times | No figures found |
| Unreal 5.9 browser download size | No figures found |
| Voxel size and data use in shipped voxel survival games | No figures found |

**Experiments still to run**

| Name | Question | State |
|---|---|---|
| `rules-language-loop` | Which language for rules? | Not run. Needs builds |
| `ecs-rebuild-timing` | True rebuild time by ECS style | Not run. Earlier times were taken on a busy machine |
| `hash-on-arm` | Do our maths rules hold on ARM and in Safari and Firefox? | Not run |
| `crowd-skinning` | How many bodies at 60 frames a second in a browser? | Not run |
| `dig-latency` | Time from click to new surface and collider | Not run |

## Appendix 1: what we measured

These are small tests, run on 2026-12-14. The sources sit in the session's scratch folder and may be deleted, so the methods are written out here.

Machine: Intel i7-10700K, Linux under WSL2, stable Rust installed that day, Node 22.16.

### A1.1 What does a typed ECS interface cost in wasm size?

**Method.** We generated the same toy program several ways. It has 32 component types, and 10 or 210 systems. Each system reads two components and writes one. Settings: `opt-level="s"`, full link-time optimisation, one codegen unit, `panic="abort"`, stripped. No `wasm-opt`.

| Version | Systems | Raw bytes | Gzip bytes | Crates in lock file |
|---|---|---|---|---|
| Type-erased tables, hand-written | 10 | 26,420 | 8,442 | 1 |
| Type-erased tables, hand-written | 210 | 95,612 | 14,679 | 1 |
| hecs 0.11.4 | 10 | 146,030 | 30,045 | 5 |
| hecs 0.11.4 | 210 | 720,543 | 74,822 | 5 |
| bevy_ecs 0.20.1, `std` | 10 | 482,214 | 136,044 | 103 |
| bevy_ecs 0.20.1, `std` | 210 | 1,074,027 | 178,999 | 103 |
| bevy_ecs 0.20.1, `std`, `multi_threaded`, `bevy_reflect` | 10 | 483,485 | 136,254 | 110 |
| bevy_ecs 0.20.1, `std`, `multi_threaded`, `bevy_reflect` | 210 | 1,075,264 | 179,225 | 110 |

Each extra system (difference divided by 200):

| Version | Raw | Gzip |
|---|---|---|
| Type-erased | 346 bytes | 31 bytes |
| hecs | 2,873 bytes | 224 bytes |
| bevy_ecs, `std` | 2,959 bytes | 215 bytes |

**Limits**

- The systems are near copies, so gzip flatters all versions.
- The hand-written version has no change marks, checks or scheduler. It is a floor, not a fair rival.
- It measures size, not speed.

**Build times.** Other jobs were running, so these are rough:

| Version, 210 systems | Clean release build | Debug rebuild after one edit |
|---|---|---|
| Type-erased | 1.7 s | 0.3 s |
| hecs | 57 s | 0.9 s |
| bevy_ecs, `std` | 72 s | 1.7 s |
| bevy_ecs, `multi_threaded`, `bevy_reflect` | 221 s | 6.5 s |

**UNFINISHED: experiment `ecs-rebuild-timing`.** We meant to time the rebuilds again with nothing else running. It was never started, because the disk filled up. Do not quote these times as a benchmark.

### A1.2 Does Rust float maths match between native x86 and wasm?

**Method.** One Rust library, built for native x86-64 (glibc 2.35) and for `wasm32-unknown-unknown` (run in Node). We hashed one million inputs per function. The toy pile is 256 spheres stepped 600 times with only `+ - * / sqrt`.

| Calculation | Bit for bit equal? | Inputs that differ, of 1,000,000 | Largest gap |
|---|---|---|---|
| `+ - * / sqrt abs` | Yes | 0 | 0 |
| Toy pile, 600 steps | Yes | 0 | 0 |
| `libm` 0.2.16: `sinf`, `atan2f`, `expf`, `powf` | Yes | 0 | 0 |
| Standard `f32::sin` | No | 12,426 | 1 unit in the last place |
| Standard `f32::cos` | No | 12,710 | 1 unit |
| Standard `f32::atan2` | No | 8 | 1 unit |
| Standard `f32::exp` | No | 98,232 | 1 unit |
| Standard `f32::powf` | No | 118,680 | 1 unit |

Turning on `target-cpu=native` for x86, or `simd128` for wasm, did not change any row's hash.

**Limits.** No ARM machine. No hand-written SIMD. No not-a-number values. One browser engine family (V8). A toy pile, not a real physics engine.

## How people run

Looked up on 2026-12-20, after wardens ran with their legs stretched out as in the splits.

| Metres a second | Measured | Ours before | Ours now |
|---|---|---|---|
| 2.3 | 1.36 strides a second, each foot down for 41 % of the time ([31 runners](https://pmc.ncbi.nlm.nih.gov/articles/PMC11571469/)) | 1.07 | 1.3 |

- Runners are told apart by [two numbers](https://www.frontiersin.org/articles/10.3389/fphys.2022.1044363): how long a foot is down, and steps a second. `Gait` has both.
- We found no table for how high a heel comes up at each speed. 30 cm at 5.6 m/s was chosen by looking at pictures of whole strides.
- [Semi-procedural walking](https://runevision.com/tech/locomotion/) bends recorded steps to the ground. It needs recordings. `das_motion` can play those, but the people of `das_figures` have none yet.
