# Engine landscape, component map and names

Question: what does a competitive modern 3D engine contain, what should we call things, and what should we build first?

All sources were read on 2026-12-14 unless a line says otherwise.

**How to read this note**

- A link means the claim was checked against that page. Two exceptions: links on engine terms in section B, and links that only name a tool, were checked only to be the right page.
- † means general knowledge that was not checked today. Treat it as a lead.
- **Unverified** means we looked and could not confirm it.
- Columns named "lesson", "mistake", "minimum", "recommended" and similar are our judgement.
- The web search allowance ran out twice. After that, only known addresses were opened. Gaps are listed at the end.
- Some sites refused automated reading. Where that happened, a news report or a second source is used.

**Contents**: [Short version](#short-version) · [A. Landscape](#a-landscape-today) · [B. Component map](#b-component-map) · [C. Data](#c-data-driven-practice) · [D. Assets](#d-asset-pipeline) · [E. Names](#e-names) · [F. Why engines fail](#f-why-new-engines-fail) · [G. Dependencies](#g-dependencies) · [Gaps](#gaps-and-unverified-items)

## Short version

1. **The gap is real, but it is closing.** No engine we checked is web-first, server-run and agent-first at once. Unreal 5.9 now has an [experimental WebGPU browser target](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes). Unreal 6 early access is planned for [the end of 2027](https://gamesbeat.com/unreal-engine-6-will-combine-ue5-and-uefn-into-a-unified-engine-state-of-unreal/).
2. **An agent connection is no longer special.** Unreal, Unity, Roblox and PlayCanvas all have one. The difference must come from better feedback, not from having a connection.
3. **Server authority must be there on day one.** Roblox added it [years after launch](https://devforum.roblox.com/t/full-release-ship-fair-and-competitive-games-with-server-authority/4727993), and games must change settings and code to use it.
4. **In most failures we read about, no shipped game steered the engine**, or it served too many games at once. Build one small real game from the start.
5. **Data should be small text files with a strict checker.** The format matters less than the schema, stable ids and good error messages.
6. **Write what makes us different. Depend on what is dangerous or defined by a standard.** Section G has a rule you can adopt as written.
7. **Agent tools are covered separately** in [agent-tooling.md](agent-tooling.md).

## A. Landscape today

### Large general engines

| Engine | State | Best at | Data | Multiplayer | Web | Tools | Lesson to take | Mistake to avoid |
|---|---|---|---|---|---|---|---|---|
| **Unreal** | [5.9 is the latest](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes). 6 is due in early access [at the end of 2027](https://gamesbeat.com/unreal-engine-6-will-combine-ue5-and-uefn-into-a-unified-engine-state-of-unreal/) | High-end visuals and large worlds | [Data assets](https://dev.epicgames.com/documentation/en-us/unreal-engine/data-assets-in-unreal-engine), [registries](https://dev.epicgames.com/documentation/en-us/unreal-engine/data-registries-in-unreal-engine), mostly binary files † | Server-run. The newer system, Iris, is [still opt-in](https://dev.epicgames.com/documentation/en-us/unreal-engine/introduction-to-iris-in-unreal-engine) | [Experimental; code-only projects; no Nanite](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes) | Largest editor set; [experimental agent connection](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes) | [One file per placed object](https://dev.epicgames.com/documentation/en-us/unreal-engine/one-file-per-actor-in-unreal-engine) cuts team conflicts | Two of everything during long migrations |
| **Unity** | [6.6 is current](https://docs.unity3d.com/Manual/WhatsNewUnity66.html). Unity 7 full release is planned for [early 2027](https://unity.com/news/unity-7-roadmap-revealed-at-unite-seoul) | Reach across devices; hiring pool † | [Shared data objects](https://docs.unity3d.com/6000.6/Documentation/Manual/script-serialization-best-practices.html); text files [without comments](https://docs.unity3d.com/Manual/UnityYAML.html) | [Add-on package with prediction](https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/prediction-n4e.html) | [WebGL2 is the default; WebGPU is optional](https://docs.unity3d.com/6000.7/Documentation/Manual/web-graphics-apis-intro.html) | Mature editor; [official agent connection in beta](https://unity.com/blog/unity-ai-mcp-how-to-get-started) | Its ECS is now [a core package](https://docs.unity3d.com/Packages/com.unity.entities@6.5/changelog/CHANGELOG.html). Start with one object model | Running two object models for years, then having to [unify them](https://discussions.unity.com/t/ecs-development-status-for-unity-6-6/1724480) |
| **Godot** | [4.8](https://godotengine.org/releases/4.8/), released [10 Dec 2026](https://github.com/godotengine/godot/releases/tag/4.8-stable) | Small teams, quick start, open licence † | [Readable text scenes with ids that survive moves](https://docs.godotengine.org/en/stable/engine_details/file_formats/tscn.html) | [Built-in calls and sync nodes](https://docs.godotengine.org/en/stable/tutorials/networking/high_level_multiplayer.html) | [WebGL2 only, no WebGPU, no C#](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html) | Light editor, built with itself † | Text scenes with stable ids | The editor [throws away comments](https://docs.godotengine.org/en/stable/engine_details/file_formats/tscn.html) when it saves |
| **O3DE** | [26.10](https://docs.o3de.org/docs/release-notes/2610-0-release-notes/) | Robotics and simulation | Prefabs in JSON † | Built-in module † | [Groundwork only](https://docs.o3de.org/docs/release-notes/2610-0-release-notes/) | Full editor | Modular parts | Inheriting an old engine. It is [still removing CryEngine code](https://docs.o3de.org/docs/release-notes/2610-0-release-notes/) |

### Rust, C# and other open engines

| Engine | State | Best at | Data | Multiplayer | Web | Tools | Lesson to take | Mistake to avoid |
|---|---|---|---|---|---|---|---|---|
| **Bevy** | [0.20, Oct 2026](https://bevy.org/news/bevy-0-20/) | Clean Rust ECS | [Scenes as patches, written in code](https://bevy.org/news/bevy-0-19/); the scene file loader has [not shipped](https://bevy.org/news/bevy-0-20/) | None built in; [third-party](https://github.com/cBournhonesque/lightyear) | WebGL2 by default; WebGPU ["experimental"](https://github.com/bevyengine/bevy/blob/main/examples/README.md) | No editor yet; [remote inspection protocol](https://docs.rs/bevy_remote/latest/bevy_remote/) | Plain functions as systems; inspection over a simple protocol | Frequent breaking changes. Its own guide warns of [one about every three months](https://bevy.org/learn/quick-start/introduction/) |
| **Fyrox** | [1.0, Mar 2026](https://fyrox.rs/blog/post/fyrox-game-engine-1-0-0/) | Rust with a native editor | Scene tree † | None built in † | [Browser export](https://fyrox.rs/blog/post/fyrox-game-engine-1-0-0/) | Editor | A small team can finish. It took [seven years](https://fyrox.rs/blog/post/fyrox-game-engine-1-0-0/) | Being complete without a well-known game |
| **Flax** | [1.13](https://github.com/FlaxEngine/FlaxEngine/releases) | Compact Unreal/Unity-style workflow † | JSON assets † | Built-in basics † | [Experimental WebGPU; no C# scripts](https://docs.flaxengine.com/manual/platforms/web.html) | Editor | WebGPU without a WebGL path is possible | Adding web late, so the main script language does not run there |
| **Stride** | [4.4](https://doc.stride3d.net/latest/en/releasenotes/) | C# all the way down | Typed asset constants, so [a rename becomes a build error](https://doc.stride3d.net/latest/en/releasenotes/) | None built in † | None found | [Command line tool; faster asset cache](https://doc.stride3d.net/latest/en/releasenotes/) | Make bad references fail the build | An editor tied to one desktop system, now [being rewritten](https://doc.stride3d.net/latest/en/releasenotes/) |
| **s&box / Source 2** | [Free to play from 15 Dec 2026](https://www.gamingonlinux.com/2026/12/s-box-from-facepunch-studios-goes-free-to-play-on-december-15/page=1/). Source 2 itself is not generally licensed † | Fast C# modding | C# components and scenes † | Built in † | None found | Editor and hot reload † | Fast reload keeps creators | Building on a core you do not control. The [open C# layer sits on closed native files](https://github.com/Facepunch/sbox-public), and the team calls its export licence [a problem](https://www.gamingonlinux.com/2026/12/s-box-from-facepunch-studios-goes-free-to-play-on-december-15/page=1/) |

### Web and multiplayer platforms

| Engine | State | Best at | Data | Multiplayer | Web | Tools | Lesson to take | Mistake to avoid |
|---|---|---|---|---|---|---|---|---|
| **Roblox** | Live platform | Multiplayer by default, creators, hosting | Object tree; [Rojo](https://rojo.space/docs/v7/) was built by others to use files and git | [Server authority with prediction and rollback](https://create.roblox.com/docs/projects/server-authority) | No browser play † | Studio, [built-in agent connection](https://create.roblox.com/docs/studio/mcp) | Publishing includes servers | Adding server authority and file-based work late |
| **PlayCanvas** | [Engine 2.24](https://github.com/playcanvas/engine/releases) | Small, fast web 3D; splats | JSON scenes in a hosted editor † | None built in † | [WebGPU with WebGL2 fallback](https://playcanvas.com/products/engine) | [Browser editor with an agent connection and agent-ready docs](https://github.com/playcanvas/editor) | An editor in a link is good for oversight | Project data living in a service first |
| **Babylon.js** | [9.x](https://github.com/BabylonJS/Babylon.js/releases) | Full web renderer with strong compatibility | Code first; own scene file † | None built in † | [WebGPU and WebGL](https://doc.babylonjs.com/setup/support/webGPU) | [Inspector, frame graph](https://blogs.windows.com/windowsdeveloper/2026/03/26/announcing-babylon-js-9-0) | Good inspector inside the running page | Carrying every old path forever |
| **three.js** | [r187](https://github.com/mrdoob/three.js/releases) | Reach and mindshare | Code only | None | [WebGPU with automatic WebGL2 fallback](https://threejs.org/manual/pages/webgpurenderer.html) | [Agent-ready docs](https://threejs.org/docs/llms.txt) | Agents know it well, so borrow its common names | It is a renderer, not an engine. Every team rebuilds the rest |
| **Hytopia, now Far Worlds** | [Renamed](https://hytopia.com). It is now [one co-op browser game](https://farworlds.com/facts.md) | Instant play in a browser | TypeScript server kit ([interview](https://gamesbeat.com/hytopias-post-minecraft-pivot-aims-to-give-ugc-developers-more-control/)) | Built in | [WebGL2, no account needed](https://farworlds.com/facts.md) | Web world editor | No install and no account | Platform before a hit game. The reason for the change is **unverified** |
| **Ambient** | [Paused indefinitely](https://github.com/AmbientRun/Ambient) | The closest earlier attempt to our idea: Rust, WebAssembly, WebGPU, multiplayer ECS | ECS as a shared database | Built in | Yes | Command line | The design is feasible | A runtime with no hit game. Its reason for stopping is **unverified** |
| **SpacetimeDB** | Used by [BitCraft](https://bitcraftonline.com/news/spacetimedb-and-bitcraft) | Server logic inside a database | Tables | Built in | Client libraries † | Command line † | State and saves can be one thing | Tying game logic to one database |

### In-house engines

| Engine | Best at | Data and tools | Lesson to take | Mistake to avoid |
|---|---|---|---|---|
| **Decima** (Guerrilla) | Large, detailed worlds | [Asset database rebuilt for millions of files](https://www.guerrilla-games.com/read/scaling-tools-for-millions-of-assets-for-horizon-forbidden-west); content comes from one server | Keep facts about every asset in one fast index | Tools that must open every file. The studio [rebuilt its tool pipeline](https://www.gdcvault.com/play/1024124/Creating-a-Tools-Pipeline-for) |
| **Frostbite** (EA) | Rendering; it popularised the [frame graph](https://www.gdcvault.com/play/1024612/FrameGraph-Extensible-Rendering-Architecture-in) | Staff called it ["full of razor blades"](https://kotaku.com/how-biowares-anthem-went-wrong-1833731964) and poorly documented | Describe a frame as data | Forcing a shooter engine onto other kinds of game |
| **RE Engine** (Capcom) | Fast work at high quality | [All game code in C#, with hot reload](https://docswell.com/s/CAPCOM_RandD/ZGXVYD-RE2023). Its successor aims for [one language, one data structure and searchable logs](https://wccftech.com/capcom-rex-engine-ai-generation/) | Iteration speed is a feature | Letting iteration slow down as games grow |
| **id Tech 8** (id) | Speed with rich lighting | [Path tracing added in about six months](https://developer.nvidia.com/blog/how-id-software-used-neural-rendering-and-path-tracing-in-doom-the-dark-ages) | A narrow engine for a narrow kind of game goes far | Assuming its depth transfers to a general engine |
| **Northlight** (Remedy) | Mood and storytelling | [New ECS during a real game; replaced its own script language with Luau](https://www.remedygames.com/article/how-northlight-makes-alan-wake-2-shine), removing about 80,000 lines | Use an existing language | Inventing a script language |
| **Snowdrop** (Massive) | Tools for large teams | [Nodes used everywhere; fast iteration as a core rule](https://www.massive.se/blog/games-technology/snowdrop/the-history-of-snowdrop-from-rd-concept-to-aaa-engine/) | Build the engine around iteration time | Visual graphs do not suit agents or text diffs |
| **Anvil** (Ubisoft) | Large open worlds † | **Unverified**: no primary source found | None drawn | None drawn |

### Notes

- **Unreal 6 is moving toward agents.** Epic says Blueprints and the Actor framework [will not ship in Unreal 6](https://www.gamedeveloper.com/programming/unreal-engine-6-to-remove-blueprints-and-actor-gameplay-framework-from-the-beginning). Its stated goals include a new data model and "AI operability". Developers have pushed back.
- **Large worlds on one server are still hard.** Epic says its current code handles [about 100 players on one server thread](https://gamesbeat.com/unreal-engine-6-will-combine-ue5-and-uefn-into-a-unified-engine-state-of-unreal/). Spreading one world over many machines is still research there. One example customer [needs 1,000 players](customer-terra.md), so this is a real risk. Measure it early.
- **Agent use is normal among creators.** Roblox says [44% of its top 1,000 creators](https://about.roblox.com/newsroom/2026/04/roblox-studio-going-agentic) used its assistant or outside AI tools in a month-long window.
- **Open source control for large files is moving.** Epic's [Lore](https://github.com/EpicGames/lore) is open source and written in Rust, but is not yet 1.0.

### What browsers can do today

| Feature | State | What it means for us |
|---|---|---|
| WebGPU | [About 87% of users in full, plus 3% partial](https://github.com/Fyrd/caniuse/blob/main/features-json/webgpu.json). Gaps remain on [Linux, Firefox for Android and some phones](https://github.com/gpuweb/gpuweb/wiki/Implementation-Status) | WebGPU-only is now reasonable. About one user in ten cannot play |
| WebTransport | [About 92% of users](https://caniuse.com/webtransport). Safari supports it [from 26.4](https://github.com/Fyrd/caniuse/blob/main/features-json/webtransport.json) | Use it first. Keep WebSocket as a fallback |
| Texture compression | [BC and ASTC are optional](https://developer.mozilla.org/en-US/docs/Web/API/GPUSupportedFeatures) | Ship one format that converts on load |
| zstd over HTTP | [About 84% of users](https://caniuse.com/zstd) | Good default. Keep a second encoding |
| Threads in WebAssembly | They need [special page headers](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html) | Set the headers from day one. Still run with one thread |
| Memory | Unreal caps its browser build at [4 GB](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes) | Streaming and budgets are core features, not polish |

## B. Component map

How to read the tables:

- Linked terms were checked. Unlinked terms are from general knowledge (†).
- "–" means we know of no built-in equivalent. Outside add-ons may exist.
- "First version" is the least a real game needs. "State of the art" is what leaders add.
- **When** is our proposed order: **1** first playable game, **2** before outside players, **3** later or on demand.

### B1. Core

| Plain name | Unreal / Unity / Godot / Bevy | What it is | First version | State of the art | When |
|---|---|---|---|---|---|
| Entities and components | [Actor](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine), Mass / GameObject, [Entities](https://docs.unity3d.com/Packages/com.unity.entities@6.5/manual/concepts-archetypes.html) / [Node](https://docs.godotengine.org/en/stable/getting_started/introduction/key_concepts_overview.html) / [Entity, component](https://docs.rs/bevy_ecs/latest/bevy_ecs/) | How game objects are stored | Tables by component set, queries, relations | Change tracking per field, parallel by default | 1 |
| System schedule | Tick groups / system groups / `_process` / [schedule](https://docs.rs/bevy_ecs/latest/bevy_ecs/) | The order logic runs in | Named stages, fixed step, conflict checks | Automatic parallel runs, random order tests | 1 |
| Events and commands | Delegates / events / signals / events, observers | How parts tell each other things | Typed events, delayed world changes | Event history that can be searched | 1 |
| Type information | UObject reflection / serialization / ClassDB / reflect | Lets tools read and write any type | Derived from Rust types | Schemas, docs and editors made from it | 1 |
| Time | World time / Time / delta / Time | Clocks and fixed steps | Fixed simulation step, separate drawing step | Pause, slow motion, rewind | 1 |
| Maths and random numbers | FMath / Mathematics / Vector3 / glam | Vectors, seeded random | One maths module, seeded streams | Same result on every machine | 1 |
| Tasks | Task graph / jobs / WorkerThreadPool / task pools | Work across cores | Works with one thread or many | Load balancing, timeline view | 1 |
| Memory budgets | LLM tracker / Memory Profiler / monitors / – | Limits per part | Counters and hard caps | Per-asset cost, automatic eviction | 2 |

### B2. World and content

| Plain name | Unreal / Unity / Godot / Bevy | What it is | First version | State of the art | When |
|---|---|---|---|---|---|
| Scene | Level / scene / [scene](https://docs.godotengine.org/en/stable/getting_started/introduction/key_concepts_overview.html) / [scene](https://docs.rs/bevy_scene/latest/bevy_scene/) | A saved set of entities | One file per entity | Layers, variants, live edit | 1 |
| Prefab | Blueprint class / [prefab](https://docs.unity3d.com/Manual/Prefabs.html) / packed scene / [scene patch](https://bevy.org/news/bevy-0-19/) | A reusable entity template | One parent, field overrides | Nested prefabs, override view | 1 |
| Definitions | [Data asset](https://dev.epicgames.com/documentation/en-us/unreal-engine/data-assets-in-unreal-engine) / ScriptableObject / [resource](https://docs.godotengine.org/en/stable/tutorials/scripting/resources.html) / asset | Facts such as item stats | Text file plus schema | Live edit, balance reports | 1 |
| World streaming | [World Partition](https://dev.epicgames.com/documentation/en-us/unreal-engine/world-partition-in-unreal-engine) / scene streaming / – / – | Loads the world near players | Grid cells, distance rules | Far stand-ins, memory-aware loading | 2 |
| Terrain | Landscape / Terrain / – / – | Ground surface | Only if the game needs it | Editing in play, caves, erosion | 3 |
| World generation | Procedural tools / – / – / – | Builds content by rule | Seeded functions in Rust | Preview, constraints, partial rebuild | 3 |
| Save data | [SaveGame](https://dev.epicgames.com/documentation/en-us/unreal-engine/saving-and-loading-your-game-in-unreal-engine) / – / [saving guide](https://docs.godotengine.org/en/stable/tutorials/io/saving_games.html) / – | Lasting state | Version number, atomic writes | Snapshots, point-in-time restore | 1 |
| Save versioning | Custom versions / – / – / – | Old saves keep working | Ordered upgrade steps, old-save tests | [Tracked upgrades per mod](https://lua-api.factorio.com/latest/auxiliary/data-lifecycle.html) | 2 |

### B3. Drawing

| Plain name | Unreal / Unity / Godot / Bevy | What it is | First version | State of the art | When |
|---|---|---|---|---|---|
| Graphics layer | RHI / graphics API / RenderingDevice / [wgpu](https://github.com/gfx-rs/wgpu) | Talks to the GPU | WebGPU only | Device-lost recovery, capability tiers | 1 |
| Render graph | [Render dependency graph](https://dev.epicgames.com/documentation/en-us/unreal-engine/render-dependency-graph-in-unreal-engine) / Render Graph / – / render schedule | Lists passes and what they use | Order and temporary textures | Memory reuse, pass culling, viewer | 1 |
| Mesh drawing | [Nanite](https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-virtualized-geometry-in-unreal-engine) / GPU Resident Drawer / mesh instances / GPU-driven meshes | Draws many objects | Instancing, view culling | GPU-driven, fine-grained detail | 1 |
| Detail levels | LOD, HLOD / [LOD Group](https://docs.unity3d.com/6000.0/Documentation/Manual/LevelOfDetail.html) / mesh LOD / visibility range | Cheaper shapes far away | Made on import | [Continuous cluster detail](https://github.com/zeux/meshoptimizer) | 2 |
| Materials | Material / material / material / material | How a surface looks | One standard physical material | Layers, cloth, skin | 1 |
| Shaders | HLSL, graphs / HLSL, graphs / own language, graphs / [WESL](https://bevy.org/news/bevy-0-20/) | GPU code | WGSL with shared modules, build-time checks | Few variants, compile before play | 1 |
| Lights and shadows | MegaLights, virtual shadows / clustered lights / clustered lights / clustered lights | Direct light | Sun, point and spot lights, cascades | Thousands of lights, cached shadows | 1 |
| Bounced light | [Lumen](https://dev.epicgames.com/documentation/en-us/unreal-engine/lumen-global-illumination-and-reflections-in-unreal-engine) / baked or probes / SDFGI, baked / [Solari](https://bevy.org/news/bevy-0-20/) | Indirect light | Sky light, probes | Real-time bounce with a cheap tier | 2 |
| Sky, fog, water | Sky atmosphere / volumes / environment / atmosphere | Air and weather | Sky, height fog | Volume clouds and fog, weather | 2 |
| Image finishing | [Temporal super resolution](https://dev.epicgames.com/documentation/en-us/unreal-engine/temporal-super-resolution-in-unreal-engine) / STP, URP volumes / environment / post process | Tone, anti-aliasing, upscaling | Tone mapping, temporal smoothing | Upscaling, HDR screens | 1 |
| Effects | Niagara / VFX Graph / particles, [trails](https://godotengine.org/releases/4.8/) / – | Fire, smoke, sparks | GPU particles from a data file | Collisions, ribbons, budgets | 2 |
| Decals | Decals / decals / decals / decals | Marks on surfaces | Simple projected marks | Thousands, clustered | 3 |
| Texture streaming | Virtual textures / mipmap streaming / [new in 4.8](https://godotengine.org/releases/4.8/) / – | Loads only needed detail | Detail level by distance | Feedback from the GPU | 2 |
| Debug drawing | Draw debug / Gizmos / debug shapes / gizmos | Lines and labels in the world | Lines, boxes, text by entity | Recorded and replayed with time | 1 |

### B4. Motion, physics and sound

| Plain name | Unreal / Unity / Godot / Bevy | What it is | First version | State of the art | When |
|---|---|---|---|---|---|
| Physics | [Chaos](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine) / PhysX, Unity Physics / [Jolt or built-in](https://docs.godotengine.org/en/stable/tutorials/physics/using_jolt_physics.html) / – | Bodies, collisions, casts | Static world, simple shapes, queries | Vehicles, breakage, same result everywhere | 1 |
| Character movement | CharacterMovement, Mover / CharacterController / CharacterBody3D / – | Walking, steps, slopes | Capsule mover that can be predicted | Climbing, moving floors | 1 |
| Skeleton animation | Skeletal mesh / Animator / AnimationPlayer / [animation](https://docs.rs/bevy/latest/bevy/animation/graph/struct.AnimationGraph.html) | Moves a rigged body | Play, blend, GPU skinning | Compression, thousands of bodies | 1 |
| Animation control | [Animation blueprint](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-blueprints-in-unreal-engine) / [Animator controller](https://docs.unity3d.com/Manual/class-AnimatorController.html) / [AnimationTree](https://docs.godotengine.org/en/stable/tutorials/animation/animation_tree.html) / AnimationGraph | Picks and mixes clips | States and blends as data | [Motion matching](https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-matching-in-unreal-engine) | 2 |
| Pose fixing | Control Rig, IK / Animation Rigging / IK / – | Feet on ground, hands on objects | Two-bone fix | Full body, learned motion | 2 |
| Cloth and hair | Cloth, Groom / Cloth / soft body / – | Soft moving parts | Skip | Real-time strands and cloth | 3 |
| Sound | [MetaSounds](https://dev.epicgames.com/documentation/en-us/unreal-engine/metasounds-in-unreal-engine) / Audio Mixer / buses / audio | Plays and mixes audio | 3D sound, groups, limits | Echo from level shape, sound graphs | 1 |
| Music | Quartz / – / interactive streams / – | Music that follows play | Crossfade | Beat-aligned layers | 3 |
| Cutscenes | [Sequencer](https://dev.epicgames.com/documentation/en-us/unreal-engine/sequencer-cinematic-editor-unreal-engine) / [Timeline](https://docs.unity3d.com/Manual/com.unity.timeline.html) / AnimationPlayer / – | Timed camera and actions | Camera moves from data | Blending with live play | 3 |

### B5. Play

| Plain name | Unreal / Unity / Godot / Bevy | What it is | First version | State of the art | When |
|---|---|---|---|---|---|
| Input | [Enhanced Input](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine) / [Input System](https://docs.unity3d.com/Packages/com.unity.inputsystem@1.11/manual/index.html) / [InputEvent](https://docs.godotengine.org/en/stable/tutorials/inputs/inputevent.html) / [input](https://docs.rs/bevy_input/latest/bevy_input/) | Turns keys into actions | Named actions, pad and touch, rebinding | Input recording, icons per device | 1 |
| Camera | Camera manager / Cinemachine / Camera3D / camera | What the player sees | Follow, first person, collision | Rule-based framing | 1 |
| Rules of play | [Gameplay framework](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-framework-in-unreal-engine) / – / – / states | Match flow, teams, scores | States and match rules | Swappable modes | 1 |
| Abilities and effects | [Gameplay Ability System](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-ability-system-for-unreal-engine) / – / – / – | Actions, costs, buffs | Stats, timers, tags | Predicted, fully data-driven | 2 |
| Items and inventory | – / – / – / – | Things players hold | Shared stack and slot rules | Trade, crafting, no duplication | 2 |
| Path finding | [Navigation](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine) / NavMesh / [navigation](https://docs.godotengine.org/en/stable/tutorials/navigation/index.html) / – | Walkable map and routes | Built mesh, steering | Live updates, crowds, links | 2 |
| Character decisions | [Behaviour trees](https://dev.epicgames.com/documentation/en-us/unreal-engine/behavior-trees-in-unreal-engine), StateTree / Behavior / – / – | What non-players do | State machine in Rust | Planning, senses, decision history | 2 |
| Dialogue and quests | – / – / – / – | Story steps | Data file plus events | Branching, tests for dead ends | 3 |
| User interface | UMG, Slate / UI Toolkit / [Control nodes](https://docs.godotengine.org/en/stable/tutorials/ui/index.html) / [Feathers](https://bevy.org/news/bevy-0-20/) | Menus and in-game displays | Browser page elements for menus | In-world screens, one theme | 1 |
| Text | Slate / TextMesh Pro / TextServer / text | Letters on screen | Browser text; image atlas in world | All scripts, right to left | 1 |

### B6. Multiplayer and servers

| Plain name | Unreal / Unity / Godot / Bevy | What it is | First version | State of the art | When |
|---|---|---|---|---|---|
| Connection | [Net driver](https://dev.epicgames.com/documentation/en-us/unreal-engine/networking-and-multiplayer-in-unreal-engine) / Transport / MultiplayerPeer / – | Moves bytes | WebTransport plus WebSocket | Moves between networks smoothly | 1 |
| Sync | Replication / [ghosts](https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/ghost-snapshots.html) / [MultiplayerSynchronizer](https://docs.godotengine.org/en/stable/classes/class_multiplayersynchronizer.html) / – | Sends world state to clients | Changed fields only, typed schema | Bit packing, priorities | 1 |
| Prediction and correction | Network Prediction / [prediction](https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/prediction-n4e.html) / – / – | [Client acts now, server confirms](https://www.gabrielgambetta.com/client-side-prediction-server-reconciliation.html) | Own character only | Whole nearby scene, smooth fixes | 1 |
| Relevance | [Relevancy](https://dev.epicgames.com/documentation/en-us/unreal-engine/actor-relevancy-in-unreal-engine), [Replication Graph](https://dev.epicgames.com/documentation/en-us/unreal-engine/replication-graph-in-unreal-engine) / [relevancy](https://docs.unity3d.com/Packages/com.unity.netcode@1.5/manual/optimizations.html) / visibility filters / – | Who gets sent what | Grid by distance, team rules | Budget per player, hidden-data rules | 1 |
| Late-hit fairness | Lag compensation / same / – / – | Judges a shot by what the shooter saw | Short position history | Limits on advantage | 2 |
| Requests and events | RPC / RPC / RPC / – | Messages outside state sync | Typed, limited in rate, checked | Recorded and replayable | 1 |
| Accounts and sessions | [Online Services](https://dev.epicgames.com/docs/epic-online-services) / Authentication / – / – | Who is playing | Guest, then one login | Linked accounts, bans | 2 |
| Parties and matchmaking | Sessions / Matchmaker / – / – | Finds a game | Join by link | Skill, region, backfill | 2 |
| Server fleet | – / – / – / – | Starts and stops servers | One machine, many matches | [Fleet manager](https://github.com/googleforgames/agones), drain on update | 2 |
| Voice and chat | Voice / [Vivox](https://docs.unity.com/ugs/manual/vivox-unity/manual/Unity/Unity) / – / – | Players talk | Quick phrases, then text | Near-by voice, safety tools | 3 |
| Large world | [About 100 players on a server thread](https://gamesbeat.com/unreal-engine-6-will-combine-ue5-and-uefn-into-a-unified-engine-state-of-unreal/) / – / – / – | Many players in one place | Measure one process first | Split world over processes | 3 |

### B7. Asset build and tools

| Plain name | Unreal / Unity / Godot / Bevy | What it is | First version | State of the art | When |
|---|---|---|---|---|---|
| Asset import | Interchange / [AssetDatabase](https://docs.unity3d.com/Manual/AssetDatabase.html) / [import](https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/import_process.html) / [assets](https://docs.rs/bevy/latest/bevy/asset/index.html) | Reads source files | glTF, PNG, WAV | Presets by folder, clear reports | 1 |
| Asset build | [Cooking](https://dev.epicgames.com/documentation/en-us/unreal-engine/cooking-content-in-unreal-engine) / content build / export / [processor](https://docs.rs/bevy/latest/bevy/asset/processor/index.html) | Makes fast, small files for play | Command line, repeatable | Only changed parts, shared cache | 1 |
| Content addressing | [Derived data cache](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-derived-data-cache-in-unreal-engine) / content hashes / – / – | A file is named by its hash | Hash is the file name | Shared across games, chunked | 1 |
| Bundles and patches | Pak, IoStore / [content directories](https://docs.unity3d.com/Manual/WhatsNewUnity66.html), [Addressables](https://docs.unity3d.com/Manual/com.unity.addressables.html) / [PCK](https://docs.godotengine.org/en/stable/tutorials/export/exporting_pcks.html) / – | What gets downloaded | Start-up set plus on demand | Smallest update, download order from play data | 2 |
| Hot reload | Live Coding / – / script reload / [hot patching](https://bevy.org/news/bevy-0-17/) | Change without restart | Data, shaders and assets first | Code reload that keeps state | 1 |
| Editor | Unreal Editor / Unity Editor / Godot Editor / none yet | Human view and edit | Viewer, inspector, timeline | Shared live editing | 2 |
| Agent access | [Unreal MCP](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes) / [Unity MCP](https://unity.com/blog/unity-ai-mcp-how-to-get-started) / – / [remote protocol](https://docs.rs/bevy_remote/latest/bevy_remote/) | Agents run and inspect the game | Command line with JSON | See [agent-tooling.md](agent-tooling.md) | 1 |
| Profiler | [Insights](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-insights-in-unreal-engine) / [Profiler](https://docs.unity3d.com/Manual/Profiler.html) / profiler / [diagnostics](https://docs.rs/bevy_diagnostic/latest/bevy_diagnostic/) | Where time goes | CPU and GPU time per system | Compare two runs, blame a change | 1 |
| Automated tests | [Automation](https://dev.epicgames.com/documentation/en-us/unreal-engine/automation-test-framework-in-unreal-engine), [Gauntlet](https://dev.epicgames.com/documentation/en-us/unreal-engine/gauntlet-automation-framework-in-unreal-engine) / [Test Framework](https://docs.unity3d.com/Manual/com.unity.test-framework.html) / – / – | Proves it still works | Headless worlds, scripted players | [Gameplay tests from the start](https://gdcvault.com/play/1026366/Automated-Testing-of-Gameplay-Features) | 1 |
| Package and release | Project Launcher / Build Profiles / export presets / – | Makes a shippable build | One command | Staged release, roll back | 1 |

### B8. Often forgotten

| Plain name | Unreal / Unity / Godot / Bevy | Why it matters | First version | State of the art | When |
|---|---|---|---|---|---|
| Languages | [Localization](https://dev.epicgames.com/documentation/en-us/unreal-engine/localizing-content-in-unreal-engine) / [Localization](https://docs.unity3d.com/Packages/com.unity.localization@1.5/manual/index.html) / [translations](https://docs.godotengine.org/en/stable/tutorials/i18n/internationalizing_games.html) / – | Text in code is costly to remove later | All text has an id; plural rules ([Fluent](https://projectfluent.org/)) | Fake-language tests, voice, fonts per script | 1 |
| Accessibility | [Screen readers](https://dev.epicgames.com/documentation/en-us/unreal-engine/supporting-screen-readers-in-unreal-engine) / [mobile accessibility](https://docs.unity3d.com/6000.0/Documentation/Manual/mobile-accessibility.html) / AccessKit † / [accessibility](https://docs.rs/bevy_a11y/latest/bevy_a11y/) | More people can play | Captions, text size, rebinding, no colour-only signals | [Xbox guidelines](https://learn.microsoft.com/en-us/gaming/accessibility/guidelines) as a checklist | 1 |
| Quality settings | [Scalability](https://dev.epicgames.com/documentation/en-us/unreal-engine/scalability-reference-for-unreal-engine) / [Quality](https://docs.unity3d.com/Manual/class-QualitySettings.html) / [feature tags](https://docs.godotengine.org/en/stable/tutorials/export/feature_tags.html) / – | Phones and desktops differ | Three tiers, auto pick | Live adjustment to hold frame rate | 1 |
| Crash and error reports | [Crash reporting](https://dev.epicgames.com/documentation/en-us/unreal-engine/crash-reporting-in-unreal-engine) / Diagnostics / – / – | Web crashes are silent | Build id, logs, GPU info ([Sentry for Rust](https://docs.sentry.io/platforms/rust/)) | Attached replay, grouping | 1 |
| Usage data | Analytics / Analytics / – / – | Know what players do | A few typed events, opt out | Funnels, balance data. [Roblox includes it](https://create.roblox.com/docs/production/analytics) | 2 |
| Replays | [Replay system](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-the-replay-system-in-unreal-engine) / – / – / – | Bug proof, sharing, cheats | Record inputs and seeds | Seek, share by link, use as a test | 1 |
| Console and cheats | Console, CheatManager / – / – / – | Fast testing | Same commands for people and agents; server permission | Recorded and searchable | 1 |
| Mods | Game Features / – / PCK / – | Long life for a game | Data packs only | Safe WebAssembly code packs | 3 |
| Live changes | [Game Features](https://dev.epicgames.com/documentation/en-us/unreal-engine/game-features-and-modular-gameplay-in-unreal-engine) / [Remote Config](https://docs.unity.com/ugs/en-us/manual/remote-config/manual/WhatsRemoteConfig) / – / – | Fix without a release | Typed flags with an owner and an end date | Gradual release, automatic stop | 2 |
| Player safety | – / Vivox moderation / – / – | Required once players can talk or build | Mute, block, report, rate limits | [Filtered chat](https://create.roblox.com/docs/chat/in-experience-text-chat), review queue | Before chat |
| Privacy and age | – / – / – / – | US child privacy rules were [tightened, in force from 22 Apr 2026](https://www.davispolk.com/insights/client-update/ftc-prioritizes-coppa-enforcement-new-compliance-obligations-take-effect) | Collect little; delete on request | Age checks, region rules | 2 |
| Online safety law | – / – / – / – | UK duties apply to [services where users interact](https://www.gov.uk/government/publications/online-safety-act-explainer/online-safety-act-explainer) | Written risk check before chat | Logs and appeals | Before chat |
| Asset licences | – / – / – / – | One bad file can block a release | Licence and source for every asset | Automatic credits page, AI record | 1 |
| Store and payments | Online Services / IAP / – / – | Income | Interface only; no card data | Refunds, receipts checked on server | 3 |
| Photo mode | – / – / – / – | Free marketing; also useful to agents | Free camera, pause, hide UI | Filters, poses, share link | 2 |
| Watching and streaming | [Spectate and replay streams](https://dev.epicgames.com/documentation/en-us/unreal-engine/demonetdriver-and-streamers-in-unreal-engine) / – / – / – | Events and moderation | Follow a player | Delay, director camera | 3 |
| Repeatable builds | – / – / – / – | [Same source gives the same bytes](https://reproducible-builds.org/docs/definition/) | Pinned tools, hashed outputs | [Signed build history](https://slsa.dev/spec/v1.1/) | 1 |
| Server security | – / – / – / – | Clients lie | Check all input, limits, fuzz tests | Cheat scoring, [proxy in front](https://github.com/googleforgames/quilkin) | 1 |
| Hosting cost | – / – / – / – | Traffic can cost more than machines | Cost per player-hour on a dashboard | Placement by price and delay | 2 |
| Data recovery | – / – / – / – | Players do not forgive lost progress | Backups with a tested restore | Roll back one player or region | 2 |
| Engine updates | Upgrade notes / API updater / [migration guide](https://godotengine.org/releases/4.8/) / migration guides | Churn loses users | Automatic code and data changes | Old games tested on every change | 2 |

**Hosting cost, worked example (our arithmetic).** Take 100 players at 100 kbit/s each. That is 10 Mbit/s, or about 3.2 TB in a full month. Some hosts include this: Hetzner lists [unlimited traffic on 1 Gbit dedicated servers](https://docs.hetzner.com/robot/general/traffic/). AWS charges [per GB after a free allowance](https://aws.amazon.com/ec2/pricing/on-demand/); its exact price was not confirmed. So traffic per player is a design number, not only an operations number.

## C. Data-driven practice

### How others do it

| Who | How content is defined | What works | What hurts |
|---|---|---|---|
| Unreal | [Data assets](https://dev.epicgames.com/documentation/en-us/unreal-engine/data-assets-in-unreal-engine), [registries over tables](https://dev.epicgames.com/documentation/en-us/unreal-engine/data-registries-in-unreal-engine), [validation rules](https://dev.epicgames.com/documentation/en-us/unreal-engine/data-validation-in-unreal-engine) | Typed references, checks in the build | Mostly binary, so text diffs are poor † |
| Unity | [ScriptableObjects](https://docs.unity3d.com/6000.6/Documentation/Manual/script-serialization-best-practices.html) | Simple shared data | Text files [cannot hold comments](https://docs.unity3d.com/Manual/UnityYAML.html), and hand edits are [described as risky](https://unity.com/blog/engine-platform/understanding-unitys-serialization-language-yaml) |
| Godot | [Resources](https://docs.godotengine.org/en/stable/tutorials/scripting/resources.html) and [text scenes](https://docs.godotengine.org/en/stable/engine_details/file_formats/tscn.html) | Readable, defaults left out, stable ids | Comments lost on save |
| Bevy | [BSN](https://bevy.org/news/bevy-0-19/): each expression is a patch | Layers and inheritance are the same idea | Only in code so far |
| id (Doom 3) | [Typed text declarations](https://iddevnet.dhewm3.org/doom3/declfiles.html) with [`inherit`](https://iddevnet.dhewm3.org/doom3/entitydefs.html) | Reload only what changed; a missing entry gets a default | Defaults can hide mistakes. Newer formats are **unverified** |
| Factorio | [Prototypes](https://lua-api.factorio.com/latest/auxiliary/data-lifecycle.html), built in three stages, then locked | Clear split between load time and play time; [machine-readable docs](https://lua-api.factorio.com/latest/auxiliary/json-docs-prototype.html) | Load order between mods matters |
| Minecraft | [Data packs](https://minecraft.wiki/w/Data_pack): folder path gives the id | Names are easy to guess; tags group things | Later packs replace whole files |
| Bethesda | [Records with ids](https://www.nexusmods.com/news/14888); the last one loaded wins | Huge modding scene | Whole-record overrides clash, so players built [conflict tools](https://tes5edit.github.io/docs/) |
| Larian | [Text entries with `using`](https://bg3.wiki/wiki/Modding:Editing_Equipment.txt) (community source) | Short variants | Deep chains are hard to follow (our judgement) |
| Paradox | Text scripts; [same name overwrites](https://forum.paradoxplaza.com/forum/threads/semi-psa-regarding-the-use-of-on_actions.935102) | Designers can do a lot | It [grew into a language](https://forum.paradoxplaza.com/forum/threads/eu4-development-diary-17th-of-october-2017.1050634/post-23407841). Players had to build [the checker](https://github.com/cwtools/cwtools) |
| The Machinery | [Objects, properties and typed ids](https://ruby0x1.github.io/machinery_blog_archive/post/the-story-behind-the-truth-designing-a-data-model/index.html) | Undo, live sharing and overrides from one model | Engine was [cancelled](https://www.pcgamer.com/alternative-game-engine-the-machinery-has-been-cancelled-with-devs-told-to-delete-all-trace-of-it/) |

### File formats

| Format | Comments | Nesting | Schema tools | Keeps comments when a tool edits | Agent familiarity (our view) | Verdict |
|---|---|---|---|---|---|---|
| **TOML** | [Yes](https://toml.io/en/v1.1.0) | Weak when deep | [Taplo checks against JSON Schema](https://taplo.tamasfe.dev/) | Yes, with `toml_edit` † | High | **Recommended** |
| **RON** | [Yes](https://github.com/ron-rs/ron) | Good; matches Rust types | Few | Weak † | Medium | Second choice |
| **JSON5** | [Yes](https://json5.org) | Good | Can reuse JSON Schema † | Varies † | High | Fair |
| **JSON** | No | Good | Best | Not relevant | Highest | Use for tool output |
| **YAML** | Yes † | Good | Good † | Varies † | High | Avoid: silent type surprises † |
| **KDL** | [Yes](https://github.com/kdl-org/kdl) | Very good | Has its own schema language | [Yes](https://github.com/kdl-org/kdl) | Low | Elegant, but less known |
| **Custom** | Your choice | Your choice | You build it all | You build it | None | Avoid |

Evidence on agents and formats is thin. One [small blog test](https://www.improvingagents.com/blog/best-nested-data-format) found different winners for different models. So do not choose on that basis. Choose for comments, line diffs and tools.

### Recommended rules

1. **One format for hand-written content: TOML.** Tool output is JSON. Built content is binary.
2. **One thing per file.** Unreal moved to [one file per placed object](https://dev.epicgames.com/documentation/en-us/unreal-engine/one-file-per-actor-in-unreal-engine) for this reason.
3. **Keep files shallow.** If data nests more than three levels, split the file or make it a definition of its own.
4. **Names are ids.** Use `game:item/iron_sword`, taken from the path. Add a short permanent id so a rename does not break saves.
5. **References have types.** `item:iron_sword` in an "enemy" field is an error. Older engines suffered when [references looked like plain text](https://ruby0x1.github.io/machinery_blog_archive/post/the-story-behind-the-truth-designing-a-data-model/index.html).
6. **One parent, field-level changes.** No multiple parents. Lists need explicit add, remove or replace.
7. **A tool can always print the final result**, with the source file and line for each value.
8. **Unknown fields and missing references are errors.** Never fill in a default silently.
9. **Rust types are the source.** Make the schema from them, for example with [schemars](https://github.com/GREsau/schemars).
10. **Tools keep comments and order** when they rewrite a file.
11. **Large placed sets are not hand-written.** Ten thousand trees go in a table made by a tool.

### Keeping logic out of data

A well-known essay describes the trap: settings become rules, rules become a language, and you end up [hard coding everything again in a worse language](http://mikehadlow.blogspot.com/2012/05/configuration-complexity-clock.html).

| Allowed in data | Not allowed in data |
|---|---|
| Numbers, text, choices, references, tags | Variables, loops, functions |
| A named behaviour written in Rust, with settings | Free-form expressions |
| A flat list of conditions, all of which must be true | Nested "if" trees |
| Curves and tables | Text that is run as code |

If a game needs more, write Rust. If mods later need code, use WebAssembly or an existing language. Remedy [replaced its own script language with Luau](https://www.remedygames.com/article/how-northlight-makes-alan-wake-2-shine).

## D. Asset pipeline

### Shape

```text
source file + settings file + licence file
        |  import and check
        v
   build step (key = hash of every input)
        |
        v
   built files, named by their hash  ->  shared cache  ->  game download
        |
        v
   manifest: readable name -> hash, size, licence
```

### Decisions

| Topic | Evidence | Recommendation |
|---|---|---|
| Source and built files | Unreal [converts source to platform formats](https://dev.epicgames.com/documentation/en-us/unreal-engine/cooking-content-in-unreal-engine) | Keep them apart. Never commit built files |
| glTF or USD | The glTF specification says it is a delivery format and ["not an authoring format"](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html). USD's [core specification 1.0](https://www.linuxfoundation.org/press/alliance-for-openusd-announces-core-specification-1.0-the-universal-language-for-building-3d-worlds) covers composition, not materials or animation | Import glTF. Build to our own binary format. Skip USD until a real art team asks |
| Textures | [KTX2 with Basis](https://github.com/KhronosGroup/3D-Formats-Guidelines/blob/main/KTXArtistGuide.md) converts on load to what the device supports | Small mode for colour, high-quality mode for normals |
| Meshes | [meshoptimizer](https://github.com/zeux/meshoptimizer) handles order, size and detail levels | Use it in the build tool |
| Build only what changed | Unity lists [undeclared inputs among the causes of unstable results](https://docs.unity3d.com/Manual/accelerator-caching.html) | Key = source hash + settings + tool version + target. The build step may only read declared inputs |
| Shared cache | [Unreal's derived data cache](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-derived-data-cache-in-unreal-engine), [Zen](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-zen-storage-server-as-cooked-output-store-for-unreal-engine), [Unity Accelerator](https://docs.unity3d.com/Manual/accelerator-caching.html) | Local folder first, then object storage with the same keys. Require a login; [Zen's server is documented](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-zen-storage-server-as-cooked-output-store-for-unreal-engine) as having none |
| Trust in the cache | Users [report trouble](https://forums.unrealengine.com/t/zenstore-incremental-cook-feedback/2544985) with partial builds in Unreal | A nightly full build must match the partial build byte for byte |
| Import settings | – | Folder presets, then per-file changes. Checks for size, scale, up axis and texture limits |

### Large files

| Option | Good | Bad | Use when |
|---|---|---|---|
| Plain git | Nothing to set up | Slow with big files | Under about 1 GB (our estimate) |
| [Git LFS](https://github.com/git-lfs/git-lfs) | Common, supported by hosts | One study puts [about 100 GB as the practical limit](https://codenote.net/en/posts/github-large-binaries-git-lfs-alternatives/) and shows costs rising | Small to medium |
| **List in git, files in object storage** | Small clones; [no download fee on R2](https://developers.cloudflare.com/r2/pricing/) | We write the sync tool and must handle access | **Recommended.** It is the same store as the build cache |
| [Git large object promisors](https://git-scm.com/docs/large-object-promisors) | Part of git itself | Still developing | Watch |
| [Lore](https://github.com/EpicGames/lore) | Built for game content; Rust | Not yet 1.0; formats may change | Watch |
| [Xet](https://huggingface.co/docs/xet/index), [Oxen](https://docs.oxen.ai/), [DVC](https://doc.dvc.org/) | Strong with large data sets | Made for machine learning | Only if needed |

### Licence and origin

- Every source asset has a small sidecar file. It holds author, source link, licence, date and how it was made. The [REUSE specification](https://reuse.software/spec-3.3/) already defines such a file, so adopt it.
- The build fails without it. The build also writes the credits page.
- Record AI use per asset. Steam asks developers to [disclose AI content that players see](https://partner.steamgames.com/doc/gettingstarted/contentsurvey).
- [C2PA](https://c2pa.org/) can carry signed origin data. It is optional for now.

## E. Names

### Rules for names

1. **Keep a common term when it is precise and widely known.** Agents and developers already know it. New words cost documentation and cause mistakes.
2. **Change a term when it is slang, or when engines disagree about its meaning.** "Archetype", "resource" and "blueprint" each mean different things in different engines.
3. **One word per idea, and one idea per word**, in code, data, tools and docs.
4. **Search for the old word should still work.** `help replicate` should answer "we call this sync".

Rule 1 is reasoned from two findings: agents write better code for less common libraries when they [can look up documentation](https://arxiv.org/abs/2503.15231), and OpenAI's team found well-known technology [easier for agents to model](https://openai.com/index/harness-engineering/). Whether plain names beat familiar jargon has not been tested. A cheap test: give agents the same tasks with both sets of names, and compare success and wrong guesses.

### Glossary

| # | Idea | Terms others use | Use | Keep or change | Why |
|---|---|---|---|---|---|
| 1 | A thing in the world | entity, actor, GameObject, node | **entity** | Keep | Standard in ECS |
| 2 | Data on an entity | component | **component** | Keep | Standard. Data only, no behaviour |
| 3 | Logic over many entities | system | **system** | Keep | Standard |
| 4 | Search for entities | query, view, filter | **query** | Keep | Clear |
| 5 | Group with the same components | archetype | **archetype**, internal only | Keep, hide | [Precise in ECS](https://docs.unity3d.com/Packages/com.unity.entities@6.5/manual/concepts-archetypes.html). Game authors should never need it |
| 6 | One-off world data | resource, singleton | **global** | Change | "Resource" means an asset in Godot and wood or ore in games |
| 7 | Label with no data | tag, marker | **tag** | Keep | Short and known |
| 8 | Link between entities | relation, parent | **link**; **parent** for hierarchy | Change | "Relation" sounds like a database |
| 9 | Delayed world change | commands, command buffer | **commands** | Keep | Used by Bevy and Unity |
| 10 | Order of systems | schedule, tick group | **schedule**, with **stages** | Keep | Clear |
| 11 | Package of features | plugin, module, crate | **module** | Change | "Plugin" suggests optional outside code |
| 12 | The running game state | world | **world** | Keep | Standard |
| 13 | Saved set of entities | scene, level, map | **scene** | Keep | Known. Do not also use "level" |
| 14 | Reusable entity template | prefab, blueprint, packed scene | **prefab** | Keep | Widely known. "Template" is too general |
| 15 | Changed value on a copy | override, patch | **override** | Keep | Clear |
| 16 | Facts about a kind of thing | data asset, ScriptableObject, prototype, record, decl | **definition** | Change | Every engine differs. "Item definition" is plain |
| 17 | Set of definitions | registry, data table | **registry** | Keep | Clear |
| 18 | Visual scripting | blueprint, visual script | none | Drop | We do not plan it |
| 19 | Any content file | asset | **asset** | Keep | Standard |
| 20 | File an author edits | source asset, raw | **source asset** | Keep | Clear |
| 21 | File the game loads | cooked asset, artifact | **built asset** | Change | Plain |
| 22 | Turn source into built | cook, process, import | **build assets** | Change | "Cook" is slang |
| 23 | Work out slow results early | bake | **bake** | Keep, narrow | Only for light, paths and similar. Not for all asset work |
| 24 | Name by hash | content-addressed, DDC | **content hash** | Change | Says what it is |
| 25 | Store of built results | derived data cache | **build cache** | Change | Plain |
| 26 | List of what ships | manifest, catalog | **manifest** | Keep | Known |
| 27 | Download group | pak, bundle, chunk | **bundle** | Keep | Known on the web |
| 28 | Change while running | hot reload, live coding | **hot reload** | Keep | Known |
| 29 | One simulation step | tick, fixed update | **tick** | Keep | Short and standard |
| 30 | One drawn picture | frame | **frame** | Keep | Never use it for a tick |
| 31 | Send state to clients | replicate, network, mirror | **sync** | Change | Plain. Searching "replicate" must find it |
| 32 | State at one tick | snapshot | **snapshot** | Keep | Clear |
| 33 | Only what changed | delta | **delta** | Keep | Short and known |
| 34 | Who decides truth | server authority | **server authority** | Keep | Standard |
| 35 | Client acts early | prediction | **prediction** | Keep | Standard |
| 36 | Fix a wrong guess | reconciliation, rollback, resimulation | **correction** | Change | One word for the whole step |
| 37 | Return to an old tick | rollback, rewind | **rollback** | Keep, narrow | Only this meaning |
| 38 | Smooth between updates | interpolation | **interpolation** | Keep | Precise |
| 39 | Guess past the last update | extrapolation, dead reckoning | **extrapolation** | Keep | Precise |
| 40 | Judge hits in the past | lag compensation | **lag compensation** | Keep | Standard |
| 41 | Choose who gets what | interest management, relevancy | **relevance** | Change | Shorter; near Unreal's word |
| 42 | Entity from the server | ghost, replicated actor, proxy | **synced entity** | Change | "Ghost" is confusing |
| 43 | Client asks the server | RPC, server call | **request** | Change | Says who decides |
| 44 | Server tells clients | RPC, multicast | **event** | Change | Same word as in local code |
| 45 | Player's controls for a tick | command, input | **input** | Change | "Command" is used in row 9 |
| 46 | One running match | session, room, shard, realm | **match** or **region** | Change | Pick by game type |
| 47 | Same inputs, same result | deterministic | **deterministic** | Keep | Precise |
| 48 | Shape made of triangles | mesh | **mesh** | Keep | Standard |
| 49 | How a surface looks | material | **material** | Keep | Standard |
| 50 | GPU program | shader | **shader** | Keep | Standard |
| 51 | Image on a surface | texture | **texture** | Keep | Standard |
| 52 | Cheaper versions by distance | LOD, HLOD | **LOD** ("detail level" in text) | Keep | Everyone knows it |
| 53 | Plan of drawing steps | frame graph, render graph, RDG | **render graph** | Keep | Most common form |
| 54 | One drawing step | render pass | **pass** | Keep | Standard |
| 55 | Skip what is not seen | culling | **culling** | Keep | Standard |
| 56 | Draw many copies | instancing | **instancing** | Keep | Standard |
| 57 | Indirect light | global illumination, GI | **bounced light** in tools; **GI** in code | Change | Plain for people |
| 58 | Final image steps | post-processing | **post-processing** | Keep | Known |
| 59 | Higher resolution by guess | TSR, DLSS, upscaling | **upscaling** | Keep | Not a brand name |
| 60 | Bones for a mesh | rig, skeleton, armature | **skeleton** | Change | "Rig" also means animator controls |
| 61 | Attach mesh to bones | skinning | **skinning** | Keep | Standard |
| 62 | One recorded movement | clip, sequence | **clip** | Keep | Clear |
| 63 | Mix of clips | blend tree, blend space, animation graph | **animation graph** | Keep | Covers all of them |
| 64 | Set of states | state machine | **state machine** | Keep | Standard |
| 65 | Pose from a target | IK | **IK** ("reach" in text) | Keep | Known |
| 66 | Shape for collisions | collider, collision shape | **collider** | Keep | Known |
| 67 | Line test in the world | raycast, trace | **raycast** | Keep | Most common |
| 68 | Walkable surface | navmesh | **navmesh** | Keep | Known |
| 69 | Decision structure | behaviour tree, StateTree | **behaviour** | Change | Do not name the method |
| 70 | Temporary change to a stat | buff, gameplay effect, modifier | **effect** | Change | Visual effects are then **particles** |
| 71 | Player action with a cost | ability, skill, spell | **ability** | Keep | General |
| 72 | Loading near the player | world partition, streaming | **world streaming** | Change | Plain |
| 73 | Square of the world | cell, chunk, tile | **chunk** | Keep | Known from voxel games |
| 74 | Text shown to players | string table, locale key | **text id** | Change | Plain |
| 75 | Runtime setting | cvar, console variable | **setting** | Change | One system for players, developers and agents |
| 76 | Remote switch | feature flag, remote config | **flag** | Keep | Known |
| 77 | Recorded play | demo, replay | **replay** | Keep | Plain |
| 78 | Run without a screen | headless | **headless** | Keep | Known by agents |
| 79 | Server program | dedicated server | **server** | Change | There is only one kind |
| 80 | Upgrade old data | migration, versioning | **migration** | Keep | Known |

Most changes affect words that authors see. Common graphics and networking words stay.

## F. Why new engines fail

### What happened

| Case | What happened | Lesson |
|---|---|---|
| **Amazon Lumberyard** | Built on an engine that ["wasn't built for the kind of multiplayer titles Amazon wanted"](https://www.videogameschronicle.com/news/amazon-game-studios-struggling-with-lumberyard-engine/). Later [released as O3DE](https://en.wikipedia.org/wiki/Amazon_Lumberyard) | Choose the kind of game first. Build multiplayer first |
| **Halo Infinite, Slipspace** | The studio built ["a tech stack that was supposed to set us up for the future, and games at the same time"](https://news.xbox.com/en-us/2024/10/06/halo-studios-unreal-engine-interview/). Parts were almost 25 years old, and new staff took time to learn it | Build only what the current game needs. Being well documented is a feature |
| **CD Projekt** | Its engine work was ["one project at a time"](https://www.pcgamer.com/games/the-witcher/cd-projekts-switch-to-unreal-wasnt-motivated-by-cyberpunk-2077s-rough-launch-or-a-this-is-so-bad-we-need-to-switch-situation-says-senior-dev/). Sharing technology between projects was hard | A second game must run on the same engine version early |
| **Frostbite at BioWare** | [Lighting builds took 24 hours, and small fixes could take a week](https://kotaku.com/how-biowares-anthem-went-wrong-1833731964) | Slow iteration ruins games. Set time budgets |
| **Improbable SpatialOS** | [Updates broke customers' code. It had one live game, £1.22m revenue and a £39.2m loss](https://au.finance.yahoo.com/news/softbank-backed-effort-revolutionize-gaming-060025319.html). One game was called too costly to run | Do not sell scale before a fun game. Watch cost per player |
| **Google Stadia studios** | [Closed in under two years](https://www.videogameschronicle.com/features/opinion/by-closing-its-game-studios-google-also-killed-stadias-future/) | Games take longer than platform patience |
| **Crayta** (Stadia-era web creation tool) | Closed in 2023. Creators [lost their work and had no export](https://www.gamedeveloper.com/business/crayta-to-shut-down-after-launch-platform-stadia-bites-the-dust) | Keep everything in the user's own files |
| **The Machinery** | Well regarded by developers, then [cancelled without a clear reason](https://www.pcgamer.com/alternative-game-engine-the-machinery-has-been-cancelled-with-devs-told-to-delete-all-trace-of-it/) | Good architecture alone does not keep an engine alive |
| **Unreal's first web export** | Dropped from the main engine and [handed to the community](https://github.com/UnrealEngineHTML5/Documentation) | Web as an extra target dies. Web must be the main target |
| **Ambient** | [Paused](https://github.com/AmbientRun/Ambient). The team moved to an AI product | The nearest thing to our plan. Technology was not enough |
| **Hytopia** | Went from creator platform to [one game](https://farworlds.com/facts.md) | Game first |
| **A studio leaving Bevy** | Cited [breaking changes, slow gameplay work, no modding story, and AI models that knew Unity better](https://deadmoney.gg/news/articles/migrating-away-from-rust) | Stable interfaces and strong examples matter more for agents, not less |
| **A studio leaving Rust** | Cited [compile times, weak hot reload, and Rust slowing experiments](https://loglog.games/blog/leaving-rust-gamedev/) | Treat iteration speed as the top technical risk |

### Patterns

1. **No game in charge.** The engine team guesses what matters.
2. **Too many customers too soon.** Each pulls in a different direction.
3. **Slow loops.** Slow builds lower quality everywhere.
4. **Late multiplayer or late web.** Both change the whole design.
5. **Breaking changes without automatic upgrades.**
6. **A platform before a hit.** Editors, stores and creator funds do not make a game fun.

### Order of work for a tiny team with many agents

Agents make code cheap. They do not make focus, taste or integration cheap. So limit the number of open fronts, not the number of agents.

Each gate must pass before the next begins.

| Gate | Build | Passes when |
|---|---|---|
| **0. Proof of the loop** | Shared Rust simulation, headless server, browser client drawing boxes, command line, screenshots, one recorded and replayed session | An agent can change a rule, run it, see it and prove it. The time for each step is recorded |
| **1. Tiny real game** | 4–16 players in one arena. Movement, one weapon or tool, score, restart. Prediction and correction. Simulated bad network | People choose to play a second round. A saved session replays to the same result |
| **2. Vertical slice** | One small place at target quality. Real lighting, animation, sound, interface, asset build, three quality tiers | It holds frame rate on a named mid-range laptop and phone, and looks right to a human reviewer |
| **3. Outside players** | Accounts, saves with migrations, error reports, flags, privacy, safety, backups, cost dashboard | A week of real players with no lost data and a known cost per hour |
| **4. Second, different game** | Only what the second game needs. Streaming, crowds or building, as required | Both games build from the same engine version on every change |
| **5. Share the engine** | Docs, stable interfaces, mods, templates | An outside person and an outside agent build something without our help |

**Do not build before gate 4:** a general editor, visual scripting, a marketplace, console ports, our own physics for every case, one world over many servers, or USD support.

**One exception.** If a 1,000-player world is a firm goal, run a throwaway load test during gate 1. It should use fake players and measure server time, traffic and relevance. It may change the sync design, so it cannot wait.

**Use real games to steer.** id's team says it is important to prove techniques [in a commercially released game](https://developer.nvidia.com/blog/how-id-software-used-neural-rendering-and-path-tracing-in-doom-the-dark-ages). Rare built automated gameplay tests [from the start](https://www.gamedeveloper.com/production/-i-sea-of-thieves-i-devs-share-automated-testing-tips-at-gdc-2019) for Sea of Thieves.

## G. Dependencies

### What serious projects do

Projects disagree, and both sides have a case.

- **Almost none.** TigerBeetle has a ["zero dependencies" policy](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md) apart from its toolchain. It names supply chain attacks, safety, performance and slow installs.
- **Many, but checked.** Embark used [many shared Rust libraries](https://github.com/EmbarkStudios/rust-ecosystem) and built [cargo-deny](https://embarkstudios.github.io/cargo-deny/) to police them. Mozilla built [cargo-vet](https://mozilla.github.io/cargo-vet/) to record audits.
- **Agents shift the balance a little.** OpenAI's team found it [sometimes cheaper to have the agent write a small piece](https://openai.com/index/harness-engineering/) than to fight an outside library. That was for small helpers, not for encryption.

### Measured size

We measured these on 2026-12-14 with `cargo tree` (cargo 1.100.1) and the newest published versions. "Shipped" leaves out build-time and macro libraries. Counts include the named libraries themselves.

| Set | Shipped | Shipped plus build-time |
|---|---|---|
| Browser client: wgpu (WebGPU only), wasm-bindgen, web-sys, js-sys, libm, glam | 36 | 49 |
| Same, plus text shaping (HarfRust) | 43 | 59 |
| Server: wtransport, tokio, SQLite, zstd, libm, glam, blake3, serde, serde_json | 118 | 145 |
| Same, with plain QUIC (quinn) in place of WebTransport | 68 | 83 |
| Asset tools: toml_edit, schemars, png, meshopt, blake3, zstd, gltf, basis-universal | 54 | 74 |
| For comparison: Bevy 0.20 with default features | 344 | 405 |

The WebTransport library adds about 50 shipped libraries. It is the first place to look for savings. Browser download size was not measured.

### Library by library

| Need | Common choice | Case for using it | Case for writing it | Recommendation |
|---|---|---|---|---|
| Encryption (TLS) | [rustls](https://github.com/rustls/rustls) | Mistakes are severe. It is widely used in production | None | **Use. Never write** |
| QUIC | [quinn](https://github.com/quinn-rs/quinn) | Large standard, hostile input | None | **Use** |
| WebTransport | [wtransport](https://github.com/BiagioFesta/wtransport) | Works today | Thin layer; large tree; its own page says it is not fully production-ready | **Use behind our interface. Review at gate 3** |
| Browser bindings | [wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/contributing/team.html), web-sys | Standard way. It [changed homes in 2025](https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org/) and has maintainers | Small hand-written glue is possible | **Use** |
| Graphics | [wgpu and naga](https://github.com/gfx-rs/wgpu) | Same code for browser and native test runs; used in Firefox | Calling the browser directly could be smaller | **Use.** Measure size at gate 0. Write the renderer on top ourselves |
| Shader modules | [WESL](https://github.com/wgsl-tooling-wg/wesl-rs) | Bevy [adopted it](https://bevy.org/news/bevy-0-20/) | Simple includes are easy | Try it. Decide at gate 0 |
| Vector maths | glam | Fast, known to agents, no further libraries (measured) | Easy to write | **Use** |
| Repeatable maths | [libm](https://github.com/rust-lang/compiler-builtins/tree/main/libm) | Rust's own docs say results of functions like `sin` [vary by platform and version](https://doc.rust-lang.org/std/primitive.f64.html) | Tables are possible | **Use, exact version, simulation only** |
| Physics | [Rapier](https://rapier.rs/docs/user_guides/rust/determinism) | Has a cross-platform repeatable mode | Our movement and queries need close control | **Decision needed.** Write character movement and queries. Test Rapier for loose bodies. If "no engines" also rules out physics engines, write a small one and accept fewer features |
| Path finding | [Recast](https://github.com/recastnavigation/recastnavigation) (C++) | Proven | We need it to work with streaming chunks | Write a small one; use Recast as the known-good comparison |
| Serialisation | [serde](https://github.com/serde-rs/serde) | Universal at the edges | Network and snapshot packing must be ours | **Use for files and tools only** |
| TOML | toml_edit | Keeps comments † | Fiddly | **Use in tools only** |
| Compression | zstd; [ruzstd](https://github.com/KillingSpark/zstd-rs) | Defined format, hostile input. Browsers can [decode some formats themselves](https://developer.mozilla.org/en-US/docs/Web/API/DecompressionStream) | None | **Use** |
| Images | png; [image](https://github.com/image-rs/image) | Defined formats, hostile input | None | Use `png` (10 libraries, counting build-time ones) before `image` (90). Tools only |
| Texture and mesh tools | [Basis](https://github.com/BinomialLLC/basis_universal), [meshoptimizer](https://github.com/zeux/meshoptimizer) | Years of tuning | None early | **Use in tools.** The small decoder ships |
| Audio decoding | Browser; [Symphonia](https://github.com/pdeljanov/Symphonia) in tools | Browser does it | The mixer is ours | **Use** |
| Text | Browser; [HarfRust](https://github.com/harfbuzz/harfrust), [Parley](https://github.com/linebender/parley) | [Correct text is very hard](https://harfbuzz.github.io/why-do-i-need-a-shaping-engine.html) | None | Browser text first. HarfRust for in-world text |
| Storage | [SQLite](https://sqlite.org/lts.html) through [rusqlite](https://github.com/rusqlite/rusqlite) | Support planned to 2050. Its tests are [about 590 times the size of its code](https://sqlite.org/testing.html) | None | **Use** |
| Async runtime | tokio | Needed by the network libraries | – | Use at the network edge. Never in the simulation |
| Hashing | blake3 | Small and fast † | None | **Use** |
| ECS, sync, renderer, data, asset build, tools, animation, audio mixer, UI | Various | – | This is our product | **Write** |

### Proposed rule

> **Dependency rule**
>
> 1. We write what makes this engine different: the ECS, sync, renderer, data system, asset build and tools.
> 2. We never add an engine, a game framework or a library that wants to own the main loop.
> 3. We use a library when at least one of these is true:
>    - a mistake would be a security hole;
>    - it reads hostile or complex files defined by a standard;
>    - its correctness rests on a test collection we could not rebuild.
> 4. If the browser already does the job well, the client uses the browser.
> 5. Each library sits behind one module of ours. No outside type appears in a public interface. Exceptions, such as vector maths, are listed by name.
> 6. Each has a short record: why, what else was considered, size of its tree, licence, owner, and how we would remove it.
> 7. Versions are locked. Automatic checks cover licence, known security holes, source and duplicates. New versions are reviewed.
> 8. Client, server and tools have separate limits. The build fails if a limit is passed. Starting limits: 45 shipped libraries for the client, 120 for the server.
> 9. Simulation code may use only libraries on a short approved list, because results must repeat exactly.
> 10. Under about 300 lines, with no rule 3 reason: write it.

The limits in point 8 come from the measurements above. The 300-line figure is a judgement.

## Gaps and unverified items

| Item | State |
|---|---|
| Web search | The shared allowance ran out twice. Later facts come from known addresses only. Newer events may be missing |
| Anvil (Ubisoft) | No primary source found |
| Newer id Tech data files | Only Doom 3 era documentation was read |
| Unity WebGPU status | Unity's 6.7 manual keeps WebGL2 as default. A [secondary report](https://app.cinevva.com/news/2026-09-01-unity-6-6-webgpu-production) says WebGPU is fully supported in 6.6. Not confirmed with Unity |
| Why Hytopia and Ambient changed course | Neither gives a reason |
| UK safety rules for game chat | Only the government overview was read. Get legal advice before adding chat |
| European accessibility law and games | Whether it applies was not confirmed |
| AWS traffic price | Exact figure not confirmed |
| Browser download size of wgpu | Not measured. Measure at gate 0 |
| Agents and file formats | Only small tests exist |
| WebTransport standard | Still a draft, according to the [library we would use](https://github.com/BiagioFesta/wtransport) |
| Items marked † | General knowledge, not checked today |
| Company statements | Vendor posts and interviews are self-reported. Treat numbers in them as claims |
