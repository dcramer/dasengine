# High-end graphics and large worlds: what the best engines published, and what we can reuse

Read and written: 2026-12-14. Every link was read or listed on that date unless marked.

**Question.** What do the best high-end engines do in graphics and large worlds, by their own account? Which of it can run in a browser on WebGPU?

**Scope.** This note covers what named engines and studios published. The general WebGPU survey is [rendering.md](rendering.md). Facts about WebGPU limits here come from that note. Streaming of simulation, teams and tools is in [high-end-simulation-and-production.md](high-end-simulation-and-production.md).

**Labels.**

| Label | Meaning |
|---|---|
| [P] | Primary. The studio's own slides, paper, docs or blog, which we read |
| [L] | Listing only. We saw a talk page or abstract, not the content |
| [S] | Secondary. A news site, a wiki, a search summary, or a study by an outsider |
| [J] | Our own judgement or estimate |

**Sources we did not touch.** No leaked source code. No Unreal Engine source. Unreal facts come from Epic's talks and public docs.

**About the timings.** They are the studios' own numbers, on their scenes. They do not compare directly. PS4 is 2013 hardware. PS5 is 2020 hardware. "Async" means the pass ran beside other GPU work, so its true cost is lower than its length. WebGPU has no async compute, so we would pay in full.

## 1. Short version

1. **The best-looking games do not depend on ray tracing hardware.** Red Dead Redemption 2 shipped its whole sky, cloud and fog system in about 3.2 ms on a PS4 [P][rdr2atm]. Ghost of Tsushima relit its whole world's bounced light in about 0.25 ms on a PS4 [P][got]. Both are compute shaders and textures. Both can run in a browser.
2. **Their biggest wins come from the server and the build machine, not the GPU.** They bake, merge, pack and place content before play. Roblox cut one scene from 59.4 million to 4.7 million triangles this way, and to 1.1 million on a phone [P][slim].
3. **GPU culling with small triangle clusters is proven outside Nanite.** Capcom saved about 7 ms of GPU time on PS5 with it, and kept artist-made detail levels [P][re]. Remedy did the same in Alan Wake 2 [P][aw2]. We can too.
4. **Skip the full copies of Nanite, Lumen, MegaLights and virtual shadow maps for now.** They rest on ray tracing hardware, 64-bit atomics or very large teams.
5. **Fixed budgets are the common habit.** Call of Duty caps shadow updates at 2 ms [P][codshadow]. Its newest ray tracer has a fixed number of rays per frame [P][mw4]. Roblox gives each device a triangle budget [P][slim]. We should build budgets into every system from the start.
6. **Half of the look is not rendering.** It is sky and light direction, material reference, dense placement, animation, and one person's colour taste. Section 6 turns that into rules that agents can check.
7. **A good first target is Ghost of Tsushima, not GTA VI.** A stylised, natural, windy world with strong light is within reach. Dense cities with ray-traced glass are not [J].

## 2. Words used here

| Word | Meaning |
|---|---|
| Draw call | One command that tells the GPU to draw something |
| Triangle cluster, meshlet | A small group of about 64 to 128 triangles, handled as one unit |
| Culling | Skipping things that cannot be seen |
| Hi-Z | A stack of smaller and smaller depth images. It lets the GPU ask "is this box hidden?" quickly |
| LOD | Level of detail. A simpler version of a model for far away |
| Forward, deferred | Forward: light each surface as it is drawn. Deferred: store surface facts in images first (a G-buffer), then light the image |
| Visibility buffer | An image that stores only which triangle is at each pixel. Materials are worked out later |
| Global illumination (GI) | Light that has bounced off something |
| Probe | A stored point that knows the light, or the open sky, around it |
| Radiance cache | A store of light leaving surfaces, so rays do not redo the work |
| Distance field | A grid that stores how far the nearest surface is. Rays can step through it quickly without ray tracing hardware |
| BVH | The tree of boxes that ray tracing hardware walks |
| Froxel | A 3D pixel: a small cell of the camera's view. Used for fog |
| Shadow cascade | One of several sun shadow maps. Near ones are sharp, far ones cover more |
| Atlas | One big texture shared by many small images |
| SSR | Screen-space reflections. They reuse what is already on screen |
| Temporal upscaling | Draw fewer pixels and rebuild detail from earlier frames |
| Pipeline (PSO) | A compiled bundle of shaders and settings. Making one during play causes a stutter |
| Bindless | Shaders can reach any texture by number |
| 64-bit atomics | Safe writes of 64-bit values by many GPU threads. Nanite uses them for its own triangle drawing |

## 3. What WebGPU gives us, in one table

These facts are from [rendering.md](rendering.md), sections A2 to A5, where each has its source.

| Engines rely on | In WebGPU today | Effect |
|---|---|---|
| Compute shaders, indirect draws, 3D textures, timers | Yes | Most of this note is possible |
| Many draws from one command | Not in the standard | Merge visible triangles into one buffer per pipeline |
| Bindless textures | Preview only | Texture arrays, grouped by size and format |
| 64-bit atomics | Chrome only, new, min and max only. Not on phones | No Nanite-style drawing as a base feature |
| Mesh shaders | No | Read vertices from buffers by hand |
| Ray tracing hardware | No, and not planned soon | Distance fields, probes and screen space only |
| Async compute | No | Pay the full cost of every pass |
| Sparse textures | No | A page table of our own over a normal texture |

## 4. Techniques, by topic

Each row has the problem and the method first. "Effort" is our judgement [J]: low, medium, high or very high. "Simpler choice" is what gives most of the gain [J].

### 4.1 Geometry and culling

| Technique | Shipped in | Published cost or gain | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Cluster culling in two passes.** Problem: the GPU draws things nobody sees. First draw what was visible last frame. Build Hi-Z from it. Test the rest, then draw what turned up | RE Engine: Dragon's Dogma 2, Monster Hunter Wilds. Alan Wake 2 (2023). Assassin's Creed Shadows has a similar path | Dragon's Dogma 2, PS5: GPU 27.05 to 19.90 ms, CPU 5.50 to 3.89 ms, memory 6.82 to 5.96 GB. Monster Hunter Wilds: 34.2 to 27.6 ms [P][re]. Alan Wake 2: 225,000 clusters loaded, about 5,000 visible [P][aw2] | Compute, indirect draws. Mesh shaders help but are optional | **Yes, with changes.** Merge into one indirect draw per pipeline. No mesh shaders | High | Cull whole objects in compute |
| **Merged index buffers.** Problem: thousands of small draws. A compute shader writes visible triangles of many models into one index list | Doom Eternal (2020) | Up to 15,000 models in view. Up to 5 ms of GPU time saved in dense scenes [P][doome] | Few, large shaders. Bindless | **Yes, with changes.** Texture arrays replace bindless | Medium | Plain instancing |
| **Virtual geometry (Nanite).** Problem: choosing detail by hand. Clusters form a tree. The GPU picks clusters so that error stays under a pixel. Tiny triangles are drawn by a compute shader | Unreal Engine 5: Fortnite, Matrix Awakens and more | PS5, about 1404p average: about 2.5 ms for visibility and 2 ms for materials. 1 million triangles take about 10.9 MB on disk [P][nanite] | 64-bit atomics, fast streaming | **Yes, with changes,** at lower quality. A demo exists, see [rendering.md](rendering.md) B3 | Very high | Clusters plus 4 to 8 fixed LODs |
| **Merge far objects.** Problem: a city of small parts. A build step merges parts, removes hidden faces, and makes LODs for the group. Each client picks a level that fits its budget | Roblox SLIM (2026). Unreal HLOD | 59.4 million triangles to 4.7 million (desktop), 2.4 (tablet), 1.1 (phone). Draw calls down up to 74% [P][slim] | Nothing special | **Yes** | Medium | Picture cards (impostors) for trees |

What to notice:

- **Capcom has no automatic LOD.** It tested sizes and chose clusters of 128 vertices and 128 triangles [P][re]. Remedy also uses fixed LODs, partly so that ray tracing sees the same shape [P][aw2].
- **Plants are the weak case.** Capcom says so [P][reqa]. Plants are full of holes, so they hide little.
- **Few materials help more than few triangles.** Remedy's Control shipped with 14 base materials and used one draw per pipeline state [P][aw2].
- Call of Duty culls in steps of 64: batches, models, clusters, triangles. Finding hidden triangles from a triangle-number image took 0.21 ms, against over 1 ms for testing each one against Hi-Z [P][codgeo].
- Space Marine 2 culls 100,000 boxes in about 0.5 ms, with a GTX 1060 as its lowest PC card [P][sm2].

### 4.2 Forward, deferred or visibility buffer

There is no single winner among shipped games.

| Choice | Who | Evidence |
|---|---|---|
| Forward with light lists | Doom Eternal. Half-Life: Alyx and Counter-Strike 2 | [P][doome], frame study [S][doomstudy], community wiki [S][valve] |
| Deferred | Red Dead Redemption 2, GTA V, Ghost of Tsushima, The Last of Us Part II | [S][rdr2study], [S][gta5], [P][got], [P][tlou2] |
| Visibility buffer, then materials | Unreal with Nanite, RE Engine | [P][nanite], [P][re] |
| "Deferred texturing" for plants only | Horizon Forbidden West | [L][hfwdtex] |

**When a visibility buffer pays.** GPUs shade in blocks of 2 by 2 pixels. Tiny triangles waste most of each block. In one test with triangles of about one pixel, forward took 10.55 ms, deferred 7.01 and visibility buffer 4.72. With large triangles the order reversed: 2.19, 2.41 and 2.95 [P][hable].

**For WebGPU [J].** It can run. Store cluster and triangle numbers in one or two 32-bit values per pixel. But phone GPUs are a poor fit [P][hype23], and materials need bindless-style access. Keep forward for now, as [rendering.md](rendering.md) recommends. Activision's plan to choose per screen tile is a good later idea [P][codgeo].

### 4.3 Materials and layers

| Technique | Shipped in | Published cost or gain | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Layered materials from a shared library.** Problem: every surface is unique work. The ground is a stack of simple materials. Masks, height and slope blend them. Decals read the surface below as one more layer | The Last of Us Part II (2020), Far Cry 5 | About 48,000 lines of shader code. Artists paid for the many versions in CPU time and memory [P][tlou2] | Many textures per surface | **Yes, with changes.** At most 2 to 4 layers, one shader, options as data | Medium | Two layers plus decals |
| **Terrain drawn into a texture cache.** Problem: blending many ground layers for every pixel, every frame. Blend once into cached pages, then read those | Call of Duty: Black Ops Cold War (2020) | PS5 at 4k: 1.52 ms plain, 0.45 ms with the cache, 0.37 ms with the cache and deferred. 180 MB fixed [P][codterr21] | A page table | **Yes, with changes.** A small cache of our own | High | One material number per ground point, up to 4 blended |
| **One material number per ground point.** Problem: a mask image per layer. Store a single 8-bit map of material numbers | Far Cry 5, Black Ops Cold War | Unlimited layers from one map. Borders look sharper [P][codterr21] | Nothing | **Yes** | Low | It is the simple choice |
| **Free mixing of physical layers (Substrate).** Problem: car paint, wet skin, dusty glass | Unreal Engine 5 | 80 bytes per pixel by default. A four-layer example needs 108, or 28 with simple blending. The full format is for current consoles and desktop PCs [P][substrate] | Large G-buffer | **Yes, but skip** | Very high | One standard material plus a clear coat, cloth and skin |

**Copy these two habits [P][tlou2].** One wetness number drives everything from damp to standing water. A height image is kept in the frame, so blood, puddles and small shadows follow the detail of the ground.

### 4.4 Many lights

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Tile and cluster lists.** Problem: testing every light at every pixel. Split the view into cells and list the lights in each. Doom Eternal keeps two lists and uses the shorter one | Doom Eternal | Budget under 0.5 ms [P][doome] | Compute | **Yes** | Medium | A coarse grid only |
| **Random light choice per tile.** Problem: too many lights per cell. Pick a few lights for each screen tile, in proportion to their effect. Smooth the noise over time | HypeHype (2025, work in progress) | One sample adds 0.66 ms on a $99 phone (Adreno 610), 0.35 ms on an RTX 4070. No ray tracing [P][hyper] | Shadow atlas, good temporal filter | **Yes** | High | A limit of 4 to 8 lights per cell |
| **Random light choice per pixel (MegaLights).** Each pixel picks a few lights and traces a shadow ray to them. A denoiser cleans up | Unreal Engine 5 | PS5, 1080p, 941 area lights: 5.51 ms for all direct light and shadows [P][mega] | Ray tracing hardware | **No.** Epic does not support it on phones or Switch either [P][megadoc] | Very high | The row above |

Epic itself advises normal lighting for the sun, and MegaLights for softer lights [P][megadoc].

### 4.5 Shadows

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Cached shadow atlas with a budget.** Problem: redrawing shadows for lights that did not change. Keep a map of static things. Copy it, then draw moving things on top. Size each map by its size on screen | Doom Eternal, Indiana Jones, Call of Duty: Black Ops Cold War | Cold War: 128 to 256 MB, maps from 16 to 2,048 pixels, 12 to 24 updates a frame, capped at 2 ms. No artist control over size [P][codshadow] | Nothing special | **Yes** | Medium | It is the simple choice |
| **Cached sun cascades.** Redraw a cascade only after the player moves far enough. Redraw moving things less often in far cascades | Indiana Jones (2024), 60 fps on all consoles | Four cascades. Moving things every third frame, except in the nearest [P][indy] | Nothing special | **Yes** | Medium | Three plain cascades |
| **Virtual shadow maps.** Problem: blurry or blocky shadows. Pretend to have a 16,384 by 16,384 map. Draw only the 128 by 128 pages that the screen needs, and cache them | Unreal Engine 5 | No fixed price in the docs. Models outside Nanite cost much more [P][vsm] | Nanite in practice; 64-bit atomics | **Not yet.** Page lists are possible. Fast drawing into pages is not | Very high | The two rows above plus short screen-space shadows |
| **Far shadows without drawing models.** March through the height map, or a distance field, for distant sun shadows | Red Dead Redemption 2 for terrain in fog; RE Engine for the far field | RDR2 uses a 128 by 128 terrain map and a 768 by 768 cloud map; cloud map 0.156 ms on PS4 [P][rdr2atm] | Compute | **Yes** | Low | It is the simple choice |

Capcom found another cheap win. It skips shadow casters whose shadows cannot fall on anything visible. That cut 13.54 million triangles to 7.93 million, and 6.71 ms to 4.83 ms [P][re].

### 4.6 Global illumination

This is where the published answers differ most, and where our choice matters most.

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Relit sky-visibility probes.** Problem: day, night and weather change, so stored light goes stale. Store how much sky each point sees, and what colour bounces when the sky is white. At run time, multiply by the current sky, sun and cloud shadow | Ghost of Tsushima (2020) | Base PS4: 0.06 ms for the sky, 0.06 ms for about 5,000 town probes, 0.12 ms for 73 grid tiles. Grid every 12.5 m, finer in towns [P][got] | Offline bake | **Yes** | Medium | It is the simple choice |
| **Baked key frames.** Bake light for several times of day and blend | Far Cry 5. Assassin's Creed since Unity | Shadows (non-ray-traced mode): 256 km2, probes every 0.5 to 2 m, 33 key frames, 5 days to bake, 10 GB [P][acsrt] | Large bake and download | **Yes, but the download is too big** | Medium | The row above |
| **Baked probes that know about walls.** Each probe also stores distance, which stops light leaking | Overwatch 2 | Whole maps in 1.4 to 16.5 MB [P][ow2] | Offline bake | **Yes** | Medium | Tag probes "inside" or "outside", as Tsushima did |
| **Layered light caches (id Tech 8).** Put direct light in a world grid. Trace rays from probes into a cache of lit surfaces. For each pixel, one ray that only looks things up | Doom: The Dark Ages (2025), early version in Indiana Jones | About 2 ms on every console: Series S at 900p 2.11, PS5 at 1440p 2.05. Caches about 110 MB [P][idt8] | Ray tracing hardware | **No as it is.** The cache design carries over if a distance field does the tracing | Very high | Probes that refresh slowly |
| **Lumen, software mode.** Trace distance fields. Store lit surface images around each object | Unreal Engine 5 | PS5, 1080p inside, High: 2.77 and 4.29 ms in two scenes. Epic setting: 4.63 and 8.70 [P][lumen] | Large memory; compute only | **Yes, with changes.** Use only its merged world distance field | Very high | Probes traced through one coarse distance field |
| **Surfels (GIBS).** Stick small discs to surfaces and gather light there | EA skate. and College Football 25 | Series X, 1440p: 2.5 ms after tuning, 100 MB [P][gibs] | Ray tracing hardware | **No** | Very high | Probes |
| **Per-pixel ray-traced GI** | Avatar: Frontiers of Pandora [P][snowdrop], Assassin's Creed Shadows | Shadows at quarter resolution, 1440p: PS5 7.12 ms, PS5 Pro 3.25, RTX 4070 2.65. BVH 320 MB [P][acsrt] | Ray tracing hardware | **No** | Very high | Probes plus screen-space occlusion |

**Red Dead Redemption 2** shows no use of ray tracing hardware in anything we read. Its light comes from four parts. Sky light probes every 256 m, with clouds included, for about 0.22 ms on PS4 [P][rdr2atm]. The other three come from an outside study of the PC game: a top-down map of bounced light, large baked shading plus screen-space occlusion, and reflection cubes that are relit through the day [S][rdr2study].

**Why studios leave baking.** Id says that baked light maps for The Dark Ages would have needed 44 to 110 GB on disk and 27 to 68 days to rebuild all levels [P][idt8]. Massive says ray tracing gave artists instant results and removed long bakes [P][snowdrop].

**What it means for us [J].** Use one probe format with two ways to fill it.

1. Bake sky visibility on the server for each world tile. Relight in the browser. This is the Tsushima method.
2. Near changes made during play, refresh probes by tracing a coarse distance field in compute. This is the plan in [rendering.md](rendering.md).

Step 1 is cheap and proven on weaker hardware than ours. Step 2 is not proven in a browser. If step 2 fails, step 1 still ships. Unity's probe volumes also store sky occlusion for run-time changes and support streaming [S][unity]. So the idea is not a one-off.

Tsushima's stated limits: the bake is static, and lamps give no bounced light [P][got].

### 4.7 Reflections

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Relit reflection cubes.** Store colour, direction and depth, not light. Relight one cube per frame | Ghost of Tsushima; Red Dead Redemption 2 interiors | PS4: 0.70 ms for one cube, async. Up to 128 kept lit [P][got] [S][rdr2study] | Texture compression in compute, or accept more memory | **Yes** | Medium | It is the simple choice |
| **SSR, then cubes** | Nearly everyone | Not split out | Depth and colour of the frame | **Yes** | Medium | Cubes only, on phones |
| **Live low-detail cube around the camera** | GTA V, Red Dead Redemption 2 | GTA V: about 30 draw calls a face. No cars or people in it [S][gta5] | Nothing | **Yes** | Low | One cube refreshed slowly |
| **Mirrors drawn a second time** | Red Dead Redemption 2 mirrors; GTA V water at 240 by 120 | GTA V water: 650 draws [S][gta5] | Nothing | **Yes,** for one flat surface | Low | SSR |
| **Ray-traced reflections** | Spider-Man 2, Assassin's Creed Shadows | Half resolution: PS5 Pro 3.77 ms, RTX 4070 3.22 [P][acsrt]. Id turned them off on consoles [P][idt8] | Ray tracing hardware | **No** | Very high | SSR plus cubes |

One trick to copy from id: scale the old cube by the ratio of light now to light when it was captured [P][idt8].

### 4.8 Sky, fog, clouds and weather

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **One system for clouds, fog and light shafts (RDR2).** Problem: they are lit differently and do not match. Everything is one kind of matter with one light model. A 512 by 512 cloud map covers about 32 by 32 km. A fog map covers about 8 by 8 km. Near the camera it uses froxels, 160 by 88 by 64, out to 160 m. Beyond that it steps rays at half resolution | Red Dead Redemption 2 (2018) | PS4: about 2.6 ms for the main view. About 3.2 ms with sky probes, reflections and water [P][rdr2atm] | Compute, 3D textures, temporal filter | **Yes** | High | Froxel fog near, height fog far |
| **Voxel clouds (Nubis Cubed).** Problem: flying through clouds. Shape is a 512 by 512 by 64 grid. A distance field lets rays skip empty air. Light is cached in a second grid | Horizon: Burning Shores (2023) | PS5 at 960 by 540: 2.2 ms from the ground, about 4 ms inside clouds. About 25 MB of shape data, by our sum [P][nubis3] | Compute, 3D textures | **Yes** | High | The 2D map version |
| **Cloud maps with height profiles (first Nubis)** | Horizon Zero Dawn (2017) | From 20 ms to 2 ms by spreading work over 16 frames, on PS4 [P][nubis3] | Same | **Yes** | Medium | A slow-changing sky image |
| **Froxel haze that does not shimmer.** Store light divided by thickness, then multiply back at full resolution | Ghost of Tsushima | PS4: about 0.5 ms for 128 by 64 by 64, async. Smooth filter 0.67 ms at 1080p [P][got] | Compute | **Yes** | Low | It is the simple choice |
| **Smoke and fire as lit particles in volume** | 007 First Light (2026) | We found no clear number in the slides [P][smolder] | Compute | **Likely yes** | High | Soft particles in the froxel grid |

Points worth copying:

- **Fog cells: 16 by 16 pixels is enough.** On PS4 at 900p, Frostbite went from 2.95 ms with 8 by 8 cells to 0.83 ms with 16 by 16 [P][fbvol].
- **Weather is one story.** Ubisoft links rain, wind, clouds and drying puddles in one system [P][anvilweather].
- **Artists aim the light.** Sucker Punch lets artists place "god ray targets", spots where a gap in the clouds is more likely [P][yotei].
- **Sky colour needs care.** Tsushima used special colour primaries for sky scattering. This reduced a green tint at dusk [P][got].

### 4.9 Plants, grass and wind

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Placement on the GPU from painted maps.** Problem: nobody can place a million plants. Artists paint maps and write rules. The GPU turns them into plants near the player. The same place always gives the same plants | Horizon Zero Dawn (2017). Space Marine 2 | PS4: over 100,000 objects, 500 types, about 0.25 ms average. About 4 MB of maps per km2 [P][hzdplace]. Space Marine 2: over 200,000 instances, under 0.5 ms async [P][sm2] | Compute | **Yes** | Medium | The same rules, run in a worker |
| **Single grass blades made by the GPU.** Problem: grass cards look flat. Each blade is a curve with its own bend and tint. Blades form clumps | Ghost of Tsushima | About 83,000 blades in 2.5 ms is often quoted. We could not confirm it [S][gotgrass2]. Talk: [L][gotgrass] | Compute, indirect draws | **Yes** | Medium | Clumps of 5 to 10 blades as one mesh |
| **A wind field around the player.** Problem: plants wiggle but do not react. A 32 by 32 by 16 m grid holds wind at 1 m steps. Weapons and gusts push it. Plants, fur and particles read it | God of War (2018) | Not given in the slides we read [P][gowwind] | Compute, 3D texture | **Yes** | Medium | A 2D scrolling gust texture, plus a few push spheres |
| **Bones in plants, moved on the GPU** | Alan Wake 2 (2023) | About 300,000 plant bones a frame [P][aw2blog] | Compute | **Yes, with fewer bones** | High | Bend by height in the vertex shader |
| **Nanite Foliage.** Trees built from repeated parts. Far away they turn into small voxels | Unreal, still marked Experimental | Example tree: 3.5 GB to about 29 MB on disk [P][nanfol] | Nanite | **No** | Very high | LODs, then picture cards |

**Density comes from culling hard.** In one Ghost of Yotei view, distant mountains hold over a million trees, rocks and bushes. The GPU cuts them to about 60,000 before drawing. The mountains' own detail is baked into textures [P][yotei].

### 4.10 Terrain, snow, mud and sand

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Quadtree terrain.** Split squares near the camera. Load only the squares needed | Call of Duty, Far Cry 5 | 27 MB of shape data for a big map. Paged height data: 32 MB down to 1.2 MB [P][codterr23] | Nothing special | **Yes** | Medium | It is the simple choice |
| **Adaptive triangles for planets.** Split and merge triangles in compute | Intel research (2024), not a game | Under 0.2 ms on PS5-class hardware, 7 MB [P][cbt] | Compute | **Likely yes** | High | Quadtree |
| **Trails by faked depth.** A top-down image stores ruts and footprints. The shader shifts the texture so that it looks deep. No new triangles | Red Dead Redemption 2 mud: 2,048 by 2,048 image [S][rdr2study]. The Last of Us Part II snow [P][tlou2] | Not given | One extra depth write | **Yes** | Low | It is the simple choice |
| **Trails by real shape.** Swap in a detailed snow patch near the player and push its points down | Indiana Jones (2024). Ghost of Yotei uses tessellation | Not given [P][indy] [P][yotei] | A dense patch. No tessellation hardware needed in Indiana Jones | **Yes** | Medium | The row above |

Naughty Dog's version also writes the new depth, so feet meet snow correctly. Blood pools gather inside footprints. Tracks reveal mud below. The team says "it's all systemic so we get things like this for free" [P][tlou2].

### 4.11 Water

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Baked breaking waves.** Problem: real fluid is too slow. Simulate one wave offline. Store its cross-section over time in a texture. Bend it along lines that artists draw on the shore | Horizon Forbidden West (2022) | Not given. Needs dense triangles [P][hfwwater] | Compute | **Yes** | High | Sine waves plus shore foam |
| **Baked river motion.** Eddies and falls as small looping shape volumes, 128 layers | Horizon Forbidden West | Not given [P][hfwwater] | 3D textures | **Yes** | High | Two scrolling flow maps, cross-faded |
| **Water drawn before lighting.** Write water into the scene data early so that SSR works on it | Far Cry 5 (2018) | Not given [P][fc5] | Extra depth copy | **Yes, with changes.** In forward, draw water after opaque and run SSR in its shader | Medium | It is the simple choice |

The lesson from Guerrilla: do not simulate what you can bake, then let artists aim it.

### 4.12 Characters: skin, hair, eyes and cloth

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Skin blur in screen space.** Problem: skin looks like plastic. Light that enters skin leaves nearby. Blur the light, not the texture, in two passes | Activision research; widely used | 0.489 ms at 1080p on a Radeon HD 7970, a 2012 card [S][sss] | A separate light image | **Yes, with changes.** Forward needs a second output for skin | Medium | A tinted wrap of light around the edge |
| **Strand hair.** Problem: hair cards look flat and take long to make. Draw every hair as a thin curve in a compute shader | Indiana Jones (2024). Dragon Age: The Veilguard | Indiana Jones: 1.6 to 2.4 ms on consoles. 131 MB, plus 10 to 30 MB per style [P][indyhair]. Dragon Age: 6.5 ms at 30 fps settings [P][veil] | Compute drawing | **Yes, with changes.** Desktop, one or two heroes | Very high | Hair cards |
| **Eyes as a small optical model.** The lens bends light onto the iris. Lids and lashes cast tiny screen shadows. Two surface directions: one for the wet layer, one below | The Last of Us Part II | Not given [P][tlou2] | Forward pass | **Yes** | Low | It is the simple choice |

- Hair shadow on skin matters as much as hair. Indiana Jones steps through a 48-cell grid for about 0.3 ms on Series S [P][indyhair].
- **Cloth is a gap in the public record.** Santa Monica says its cloth did not get the upgrade in 2018, and that adding wind exposed problems [P][gowwind].

### 4.13 Effects and transparency

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Effects at mixed resolution.** Draw smoke small and sparks at full size | Call of Duty | 5 ms at full size, 2.4 ms all at half, 2.8 ms mixed with no visible loss. The slide names no console [P][codvrs] | Hardware-specific method there | **Yes, with changes.** Two layers, half and full | Low | It is the simple choice |
| **Shade fewer pixels where detail is low.** Decide in software per small tile | Call of Duty: Modern Warfare | PS4 1080p: 1 to 2 ms off a 16 ms frame [P][codvrs] | Multisample tricks | **Partly.** Easier in compute passes | High | Dynamic resolution |
| **Correct order for glass and smoke.** Store fading light in a coarse 3D grid | Activision talk, 2025 | 66.5 MB of buffers in one setup [P][avboit] | Compute, much memory | **Yes, but skip** | High | Sort by distance; split by layer |

### 4.14 Anti-aliasing and upscaling

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Temporal upscaling (TSR and similar)** | Unreal Engine 5; nearly every new console game has some form | From 1080p to 4k it about halves total GPU time. About 1.5 ms net in Fortnite on PS5 and Series X [P][tsr] | Motion vectors for everything that moves | **Yes** | High | Port a published phone upscaler |
| **Learned upscaling (PSSR, DLSS)** | PS5 Pro; NVIDIA cards | The PSSR talk explains the model, not its cost [P][pssr] | Matrix hardware | **No** | Very high | The row above |

At half resolution and 60 fps, each pixel needs four frames, or 66.6 ms, to collect one full sample [P][tsr]. So **30 fps upscaling looks worse than 60 fps upscaling**. This favours a steady 60.

### 4.15 Exposure and colour

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Exposure from light, not from the picture.** Problem: dark materials make the camera brighten, so artists darken them more. Measure light falling on surfaces instead | Ghost of Tsushima | Not given [P][got] | Light stored apart from colour | **Yes, with changes** | Medium | Histogram exposure with firm limits per area |
| **Local tone mapping.** Problem: a bright sky and a dark hut in one view. Lower contrast between large areas and keep small detail | Ghost of Tsushima | PS4 1080p: about 0.25 ms [P][got] | Compute | **Yes** | Medium | One global curve |
| **Remap the measured exposure with a curve.** Night stays dark and noon stays bright | Far Cry 5 | Nearly free [P][fc5] | Nothing | **Yes** | Low | It is the simple choice |
| **Colour graded by people, in HDR** | Alan Wake 2 | Human time [P][aw2blog] | An HDR frame inside the engine | **Yes** | Low | One look-up table per area |

Sucker Punch's art director kept grading in Photoshop with a small colour table [P][got]. The tool can be simple. The taste cannot be skipped.

### 4.16 Streaming textures and models

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Three layers of textures.** Small sizes always stay in memory. Middle sizes stream. The biggest are paged | 4A Engine (Metro Exodus and later) | Always loaded; 256 to 1k; 2k to 8k [P][4a] | A page table for the top layer | **Yes** for two layers. Skip the paged layer | Medium | It is the simple choice |
| **Automatic packing.** Problem: loading one place needs hundreds of small reads. A tool studies which assets are used together and groups them. It stores some data twice to save reads | Horizon Forbidden West | No number in the abstract we read [P][hfwpack] | A build step | **Yes.** Reads become web requests, which cost more | Medium | One pack per world tile, plus shared packs |
| **Keep the source, rebuild the rest.** Content is named by its hash. Every device version is made on demand and cached | Roblox | 27,000 texture and 24,000 mesh jobs a minute [P][slim] | Server work | **Yes** | Medium | Three fixed device versions |

**Do not copy feedback streaming alone.** It loads a texture after it is seen. Id used it for years, then dropped it. An outside study says the reason is plain: once a texture is on screen, it is already late [S][doomstudy]. In a browser, every load also crosses a network. So load by distance and by direction of travel, and keep small versions of everything.

### 4.17 Splitting and streaming a huge world

| Technique | Shipped in | Published cost | Needs | WebGPU today | Effort | Simpler choice |
|---|---|---|---|---|---|---|
| **Grid cells around the player.** Load and unload squares by distance. One file per placed object keeps edits separate. Layers switch things on by story state | Unreal World Partition [P][wp] | None published | Nothing | **Yes** | Medium | It is the simple choice |
| **Merged far versions of each cell** | Unreal HLOD, Roblox SLIM, Ghost of Yotei's mountains [P][wp] [P][slim] [P][yotei] | See 4.1 | A build step | **Yes** | Medium | Terrain plus tree cards only |
| **Everything per tile.** Light probes, waves, plants maps and heights are all cut on the same tile grid and stream together | Ghost of Tsushima (200 m tiles), Horizon games [P][got] [P][hfwwater] [P][hzdplace] | 4 MB per km2 for plant maps | A build step | **Yes** | Low if done first, high if done later | It is the simple choice |

**Missing number.** We found no published download budget per square kilometre for a streamed game. Set ours from the tile test in section 10.

### 4.18 Shader stutter

A stutter happens when a pipeline is compiled during play. Everyone fights it.

| Who | Answer |
|---|---|
| Unreal | Find every pipeline an object could need as it loads. Compile in the background. Hold the object back, or show a plain material, until ready [P][pso] |
| Anvil | Record every pipeline during test play. Merge the lists on one machine. Warm them on the loading thread [P][anvil] |
| Far Cry 6 | Never wait. Skip the draw, or fall back to the version without optional effects such as wetness, burning and wind. Rules say which model may use which shader [P][dunia] |
| HypeHype | Build all pipelines at load. Keep few of them [P][hype23] |

Scale matters. Space Marine 2 has about 27,000 pipelines [P][sm2]. Alan Wake 2 has about 2,500 shaders and tries to keep that number flat [P][aw2]. We should aim for under 200 [J]. The browser cannot save a driver cache for us in a way that we control.

**WebGPU: yes.** Create pipelines asynchronously, from a list made at build time. Fail the build if a pipeline is missing from the list.

### 4.19 Frame graph and threads

A **frame graph** is a list of passes, with what each reads and writes. The engine works out order and memory from it.

- Activision wrote its graph because hand-written ordering broke constantly. One person could lose a day a week to it. The graph also gives every pass a GPU timer for free [P][taskgraph].
- Its graph took 5 to 10 ms of CPU time to run per frame. It moved from one thread to many [P][taskgraph]. Keep ours small.
- Anvil keeps part of the order explicit, by choice. A "platform manager" sets the quality of each pass per device [P][anvil]. We should copy that table.
- Space Marine 2 needed two frames of delay to read culling results on the CPU. GPU instancing removed part of that path [P][sm2]. In a browser, reading back is slower still, so never wait for it.
- WebGPU has one queue and records from one thread at a time in practice. So the gain from threads is small. Move work to the GPU instead [J].

**WebGPU: yes. Effort: medium.** The browser already handles memory barriers. We keep the graph for clarity, memory reuse, timers and quality settings.

### 4.20 Debug and profiling views

| View | Who has it | Why agents need it |
|---|---|---|
| Step through one placement rule and see its map | Horizon Zero Dawn [P][hzdplace] | Shows why a tree is, or is not, there |
| Colour each pixel by material cost | Unreal Substrate [P][substrate] | Finds the one bad material |
| Colour by cluster, triangle size, overdraw | Unreal, Alan Wake 2 [P][nanitedoc] [P][aw2blog] | Finds wasted geometry |
| A slow "true" image to compare with | The Last of Us Part II [P][tlou2] | Tells a bug from a style choice |
| Automatic bug reports for a wrong model and shader pair | Far Cry [P][dunia] | Agents can act on it with no person involved |
| A weekly performance review | Indiana Jones [P][indy] | Drift is caught early |

For agents, each view should also give numbers, not only a picture [J].

### 4.21 Art-direction workflow

| Practice | Evidence |
|---|---|
| Pick named references first | Rockstar's sky team lists Bierstadt, Durand and Church, American landscape painters [P][rdr2atm] |
| Let art lead the renderer | Media Molecule threw away three renderers. The art director then argued for one that looks like brush strokes in 3D. That shipped [P][dreams] |
| Measure materials | Sucker Punch made a chart of real surface colours after its materials drifted too dark [P][got] |
| Shoot your own photos | Naughty Dog photographed real eyes under known light and matched them [P][tlou2] |
| Give aims, not switches | God ray targets, wave lines, density maps, wetness numbers (see above) |
| Find the cause, not the request | Ubisoft: when an artist asks to darken the sun, find what is really wrong [P][fc5] |
| Break realism on purpose | Avatar's nights were too dark to play, so light was added [P][snowdrop] |

A conflict to note. The RDR2 slides name painters as inspiration. A news site quotes Rockstar's art director saying that the team did not look to film or art [S][garbut]. The two may refer to different teams. The slides are the better source for the sky.

## 5. Studio by studio

| Studio or engine | Best public material | Quality of what we found |
|---|---|---|
| Rockstar, RDR2 | [Sky talk, 2019][rdr2atm] | Strong for sky. Everything else is an outside study of the PC game |
| Rockstar, GTA V | [Frame study, 2015][gta5] | Good, but old and from outside |
| Rockstar, GTA VI | Nothing from Rockstar | **Very thin.** Released 2026-11-19. See below |
| Epic, Unreal 5 | Talks and [docs for 5.9][nanitedoc] | Strong |
| Epic, Unreal 6 | [Announcement][ue6] | **Thin.** Plans for tools and language. We found nothing on new rendering |
| Guerrilla, Decima | [Clouds][nubis3], [water][hfwwater], [placement][hzdplace] | Strong. Death Stranding 2: only press coverage |
| EA Frostbite and SEED | [GIBS][gibs], [fog][fbvol], [ORCA][orca] | Strong. Its hair pages show a date of November 2026, but the text talks about a 2020 event. They are old |
| id Tech 7 and 8, MachineGames | [Eternal][doome], [GI][idt8], [60 fps][indy], [hair][indyhair] | Strong |
| Capcom, RE Engine | [Meshlets][re] | Strong on geometry, little else read |
| Massive, Snowdrop | [Article][snowdrop] | Medium. The GDC 2024 talks were not open to us |
| Ubisoft, Anvil and Dunia | [Ray tracing][acsrt], [engine][anvil], [shaders][dunia] | Strong. The 2026 tiny-triangle talk is not public [L][mpoly] |
| Remedy, Northlight | [Geometry][aw2] | Strong |
| CD Projekt | [Witcher 4 demo][witcher] | **Thin.** Claims 60 fps with ray tracing on a base PS5. No timings. No clear public reason, in technical terms, for leaving REDengine. A 2024 talk covers Cyberpunk path tracing [L][cprt] |
| Naughty Dog | [Tech art][tlou2] | Strong on materials |
| Insomniac | GDC 2019 talk [L][spider] | **Thin.** Known: ray tracing is on in every Spider-Man 2 mode [S][spider2] |
| Santa Monica | [Wind][gowwind] | Medium. Its 2023 rendering slides would not open for us |
| Sucker Punch | [Light and colour][got], [Yotei][yotei] | Strong |
| Call of Duty studios, Activision | [Ray budget][mw4], [geometry][codgeo], [shadows][codshadow], [terrain][codterr23] | Strong |
| Unity HDRP | Docs | **Thin** on cost. Useful for the sky-occlusion idea |
| Valve, Source 2 | Community wiki [S][valve] | **Thin.** Forward for Alyx and Counter-Strike 2; light is baked with GPU rays |
| Embark | Press [S][embark]; an open test renderer, no longer maintained [P][kajiya] | **Thin.** Arc Raiders is reported to run without Nanite and Lumen |
| Keen, Holistic | Press only | **Very thin.** Voxel world on Vulkan. No technical talk found |
| Hello Games | [World talk, 2017][nms] [L] | **Thin.** Patch notes report a new voxel mesher that uses fewer points [S][nmsw] |
| Media Molecule | [Failed renderers, 2015][dreams] | Strong and honest |
| Also read | Roblox, HypeHype, Saber, BioWare, 4A, Blizzard | The most useful for a browser were Roblox and HypeHype |

**GTA VI.** Treat all of this as unverified. Press reports of Digital Foundry's tests give 30 fps only, about 1440p inside, and dips to 23 fps on the base PS5 [S][gta6]. They also report ray-traced bounced light and reflections [S][gta6rt]. Reports disagree about its upscaler. We could not open these articles in full. The game is under four weeks old.

## 6. What makes these games look good that is not rendering

A perfect renderer with random assets looks like a tech demo. This part must be designed as carefully as the shaders. The "check" column is our proposal [J]. It lets agents test their own work.

| What | Evidence | Rule for us | Check an agent can run |
|---|---|---|---|
| **The sky is the main light** | RDR2 and Tsushima built light around the sky [P][rdr2atm] [P][got] | Choose the time of day for each scene. Prefer low sun. Avoid flat noon as a default | Histogram: a clear dark, middle and bright group. Sun height between 10 and 35 degrees in key shots |
| **One written style** | "Stylized realism" at Sucker Punch [P][got]. "Painterly" at Media Molecule [P][dreams] | One page of rules and 10 reference images before any asset | Compare each new shot with the reference set. A person approves the set once |
| **Honest material colours** | Dark materials and auto exposure chased each other down [P][got] | A chart of allowed colour and roughness per material type | Reject textures outside the range |
| **Same detail everywhere** | One shared material library at Naughty Dog [P][tlou2] | Few materials, used often. A fixed number of texture pixels per metre | Measure pixels per metre on every asset. Flag anything twice or half the target |
| **Density with order** | 500 plant types placed by rule. Clearings, edges, roads and water change the rules [P][hzdplace] | Place by reason: slope, water, shade, footpath. Never scatter evenly | Count objects per square metre by zone. Flag even spacing |
| **Things meet the ground** | Blended model bases, decals, blood in snow [P][codterr21] [P][tlou2] | No hard line where a rock meets soil | Find objects with no blend, decal or plant at the base |
| **Everything moves, slowly** | Yotei wants everything on screen to move [P][yotei]. God of War ties wind to play [P][gowwind] | One wind drives grass, cloth, smoke, water and clouds | Compare two frames one second apart. Flag still plants |
| **Weather leaves traces** | Rain, puddles and drying are linked [P][anvilweather] | Wetness changes over minutes | Same view in dry, rain and after rain |
| **Nothing pops or flickers** | "Beware of discontinuities." They steal attention like a mosquito in the ear [P][tlou2] | Fix popping before adding features | Fly a fixed path. Flag sudden pixel jumps |
| **Weight and animation** | Not a rendering topic. See [high-end-simulation-and-production.md](high-end-simulation-and-production.md) sections 3.3 and 8 | Feet plant. Turns have lean. Idle people shift | Foot-slide measure |
| **Colour is one person's choice** | Remedy used human colourists [P][aw2blog]. Sucker Punch's art director graded by hand [P][got] | One named owner of colour. Few colours per area. One accent | Palette size per area. The owner signs off |
| **Framing** | Artists place god ray targets [P][yotei] | Each area has a view worth stopping for | List the planned views. Render each one nightly |

**What agents can and cannot do here [J].** Agents can hold a style steady, measure it, and keep density and colour in range. They are weak at choosing the style and at knowing when a picture is dull. So a person should choose the references, approve the key views and own the colour. That is a few hours a week, not a team.

**A budget rule.** Naughty Dog has about eight full-time technical artists, plus a dozen artists who sometimes write code [P][tlou2]. We replace that with checks. If the checks are missing, quality will drift.

## 7. The 15 techniques most worth adopting

Ranked by gain in the picture, or in speed, for the effort. "Expected cost" is **our estimate [J]** for an RTX 3060 at the sizes in [rendering.md](rendering.md) E2. It is scaled by feel from the published numbers and is not measured.

| # | Technique | Why | Expected cost | Main source |
|---|---|---|---|---|
| 1 | Two-pass cluster culling with fixed LODs | The base for density. Proven without mesh shaders or automatic LOD | 0.5 to 1 ms GPU; saves more | [RE Engine][re], [Alan Wake 2][aw2] |
| 2 | Server build step: merge, simplify, pack per device | The largest gain of all. Costs the player nothing | 0 ms. Server time and storage | [Roblox][slim] |
| 3 | Sky-visibility probes, relit live | Believable outdoor light at any hour and weather | 0.1 to 0.3 ms | [Tsushima][got] |
| 4 | Sky, froxel haze and height fog as one light model | Depth, scale and mood | 0.6 to 1 ms | [RDR2][rdr2atm], [Tsushima][got] |
| 5 | Cached shadow cascades and atlas with a hard cap | Stable cost with many lights | 1 to 2 ms, capped | [Cold War][codshadow], [Indiana Jones][indy] |
| 6 | Temporal upscaling with dynamic resolution | Pays for all the rest | 0.8 to 1.2 ms | [TSR][tsr] |
| 7 | Rule-based plant placement on tiles | Dense worlds from tiny downloads | Under 0.3 ms when moving | [Horizon][hzdplace] |
| 8 | GPU grass in clumps, moved by a wind field | The strongest sign of life outdoors | 1 to 2 ms | [Yotei][yotei], [God of War][gowwind] |
| 9 | Few layered materials with wetness and height | Rich ground from a small library. Few pipelines | Inside main shading | [The Last of Us][tlou2] |
| 10 | Full pipeline list and fallback material | No stutter | Load time only | [Far Cry][dunia], [Unreal][pso] |
| 11 | Exposure from light, plus local tone mapping | Bright sky and dark hut both read well | 0.2 to 0.4 ms | [Tsushima][got] |
| 12 | Relit reflection cubes with SSR | Good metal and water without ray tracing | 0.3 to 1 ms | [Tsushima][got], [id][idt8] |
| 13 | Trails by faked depth | Footprints for almost nothing | 0.1 to 0.3 ms | [The Last of Us][tlou2] |
| 14 | Map-based clouds, spread over frames | Large skies, cloud shadows | 0.5 to 1 ms | [Nubis][nubis3], [RDR2][rdr2atm] |
| 15 | Skin blur and two-layer eyes | Faces hold up in close shots | 0.2 to 0.4 ms near faces | [Paper][sss], [The Last of Us][tlou2] |

Close behind: random light choice per tile [P][hyper], baked waves [P][hfwwater], terrain texture cache [P][codterr21].

Together the estimates add up to about 5 to 11 ms. At the high end, that leaves too little time for drawing and shading inside 16.6 ms. So the caps and dynamic resolution are not optional.

## 8. Attractive, but skip

| Technique | Why it tempts | Why to skip it |
|---|---|---|
| Full Nanite copy | No LOD work, endless detail | 64-bit atomics are missing on phones, Safari and Firefox. Large downloads: about 10.9 MB per million triangles [P][nanite]. Server-made LODs give most of it |
| Full Lumen copy | Live light with no bake | 2.8 to 4.3 ms on PS5 even in High software mode [P][lumen]. Built and tuned by experts over years |
| MegaLights and other ray-traced light | Hundreds of shadowed lights | No ray tracing in WebGPU |
| Virtual shadow maps | Sharp everywhere | Needs Nanite-style drawing to be cheap [P][vsm] |
| Path tracing, even sparse | The best light | EA's test took 38.4 ms on a PS5 Pro for the path tracing part [P][orca]. Call of Duty found little visual gain over its tuned renderer in one game [P][mw4] |
| Substrate-like materials | Any surface | 80 or more bytes per pixel [P][substrate] |
| Strand hair for everyone | Best hair | 1.6 to 6.5 ms for a few heads [P][indyhair] [P][veil]. Use it later, for heroes on desktop |
| Voxel clouds | Fly through them | About 4 ms on PS5 inside clouds [P][nubis3]. Only if the game has flight |
| Baked time-of-day light | Best quality per GPU ms | 10 GB for one world [P][acsrt] |
| Feedback-only texture paging | Endless texture detail | Always late [S][doomstudy], and worse over a network |
| Order-independent transparency | Correct glass | Tens of MB and many passes [P][avboit] |
| Nanite Foliage | The best forests | Still experimental in Unreal itself [P][nanfol] |
| Visibility buffer first | Fashionable | Slower with large triangles [P][hable], poor on phones [P][hype23]. Test it later |

## 9. Where a browser can match these games

This section is judgement [J], based on the numbers above.

| Area | Today | Against which game |
|---|---|---|
| Sky, fog, time of day | **Match** | RDR2, Tsushima on PS4 |
| Natural outdoor bounced light | **Match,** if baked per tile | Tsushima |
| Grass, wind, plants at mid range | **Close** | Tsushima, Horizon Zero Dawn |
| Tone, exposure, colour | **Match.** Only taste limits us | Any |
| Sun and lamp shadows | **Close,** less sharp far away | PS4-era games |
| Ground detail, snow, mud | **Close** | RDR2, The Last of Us Part II |
| Water | **Close** for rivers and lakes. Below for breaking waves | Horizon Forbidden West |
| Faces and hair | **Below.** Skin and eyes close; hair cards look older | Any recent hero |
| Texture sharpness | **Below.** Download size is the limit, not the GPU | Any 100 GB game |
| Wet cities, glass, mirrors | **Cannot** match | GTA VI, Spider-Man 2, Cyberpunk |
| Micro detail in every rock | **Cannot** match widely | Unreal 5 showpieces |
| Interiors with changing light | **Below,** until live probes are proven | The Dark Ages |
| Phones at this level | **Cannot.** Aim for the same art with less density | - |

**Aim for this.** A natural, stylised-realistic world with the light of Tsushima and the air of RDR2. Hold 60 fps at 1440p output on an RTX 3060. Hold 60 fps at 1080p on a laptop. On phones, keep the same style at lower density. Do not promise "GTA VI in a browser".

**Why the art style matters for speed.** Tsushima's style favours large clean shapes, strong colour and moving grass over tiny surface detail. That suits small downloads and few materials.

## 10. Decisions needed

| # | Decision | Recommendation | How sure | Smallest test |
|---|---|---|---|---|
| 1 | Visual target | Tsushima light and RDR2 air, stylised realism, nature first | High | One 200 m tile built to a finished look. A person judges it beside the references |
| 2 | Bounced light | One probe format. Bake sky visibility on the server now. Add live refresh near changes later | High for the bake. Low for live | The probe test in [rendering.md](rendering.md) E5, plus the same tile with baked probes only |
| 3 | Geometry | Clusters with fixed LODs made on the server. No Nanite copy | High | Dense tile on an RTX 3060, a laptop and a phone |
| 4 | Build service | Treat the server build step as part of the renderer. Name content by hash. Three device versions at first | High | Build one tile. Record size, time and triangles for each device |
| 5 | Tile size | One grid for heights, probes, plants and packs. Start near 200 m, as Tsushima did, and split into smaller streaming cells | Medium | Run across the world on a 25 Mbit/s link. Count late loads |
| 6 | Hard budgets | Each system has a cap and drops quality on its own | High | A stress scene with 200 shadowed lights must hold its cap |
| 7 | Who owns the look | One person picks references, approves key views and owns colour | High | None. It is a choice |

[high-end-simulation-and-production.md](high-end-simulation-and-production.md) uses 32 m cells for the simulation. A 200 m art tile does not divide evenly by 32. Choose 192 or 256 m instead [J].

## 11. Risks and gaps

**Risks.**

| Risk | What to do |
|---|---|
| Published numbers come from consoles with async compute and tuned shaders. Ours will be slower | Treat every cost here as a best case. Time each pass from day one |
| Download size, not GPU speed, limits quality | Set a budget in MB per tile before making assets |
| Baked probes go wrong when players change the world | Mark changed areas. Fade to live probes or to sky only |
| Agents produce correct but dull pictures | Section 6 checks, plus one human owner |
| Many "yes" answers here are reasoning, not tests | Run the tests in section 10 first |

**Gaps.**

- **No WebGPU timing in this note is measured.** Each "yes" means that the needed features exist.
- GTA VI, Unreal 6 rendering, Insomniac, Keen, Hello Games, Valve, Embark, Unity costs, CD Projekt and Death Stranding 2 are thin. See section 5.
- Several GDC Vault talks need a paid pass: Horizon's deferred texturing, Tsushima's grass, Snowdrop's ray tracing.
- Digital Foundry and some news sites could not be opened. Their claims came through search summaries. They are marked [S].
- We found no Chips and Cheese frame study of these games in our searches.
- Cloth, crowds and character shading have few public timings.
- We did not search for patents on rendering methods. Ask for advice before copying a named method closely.
- Slides were read as extracted text and speaker notes. We did not study most images and videos. Some numbers in charts may be missing.

## 12. Method

We took slides and papers from studio and conference sites and read their text. We searched for each thin studio at least once. A shared search budget ran out early and later returned, so the thin studios had one or two searches each. No slide files were kept.

<!-- Link list -->
[idt8]: https://www.advances.realtimerendering.com/s2025/content/SOUSA_SIGGRAPH_2025_Final.pdf
[acsrt]: https://www.advances.realtimerendering.com/s2025/content/Advances%202025%20-%20Raytracing%20the%20world%20of%20Assassin's%20Creed%20Shadows.pdf
[anvil]: https://enginearchitecture.org/downloads/REAC_2025_Anvil.pdf
[anvilweather]: https://news.ubisoft.com/en-gb/article/6u0kflsdY20YlnZks7rUeG/inside-anvil-the-technology-powering-assassins-creed-shadows
[mpoly]: https://schedule.gdconf.com/session/micropolygon-rendering-in-anvil/917310
[mega]: https://www.advances.realtimerendering.com/s2025/content/MegaLights_Stochastic_Direct_Lighting_2025.pdf
[megadoc]: https://dev.epicgames.com/documentation/en-us/unreal-engine/megalights-in-unreal-engine
[hyper]: https://www.advances.realtimerendering.com/s2025/content/s2025_stb_lighting_v1.1_notes.pdf
[hype23]: https://www.advances.realtimerendering.com/s2023/AaltonenHypeHypeAdvances2023.pdf
[re]: https://enginearchitecture.org/downloads/REAC_2025_Capcom.pdf
[reqa]: https://enginearchitecture.org/downloads/REAC_2025_Capcom_QA.pdf
[nanite]: https://www.advances.realtimerendering.com/s2021/Karis_Nanite_SIGGRAPH_Advances_2021_final.pdf
[nanitedoc]: https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-virtualized-geometry-in-unreal-engine
[nanfol]: https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-foliage
[lumen]: https://www.advances.realtimerendering.com/s2022/SIGGRAPH2022-Advances-Lumen-Wright%20et%20al.pdf
[gibs]: https://www.advances.realtimerendering.com/s2024/content/EA-GIBS2/Apers_Advances-s2024_Shipping-Dynamic-GI.pdf
[indy]: https://enginearchitecture.org/downloads/REAC_2025_Indy.pdf
[indyhair]: https://www.advances.realtimerendering.com/s2025/content/Strand%20Hair%20in%20IJGC%20-%20Final%20Slides%20(Post-Conference).pdf
[nubis3]: https://www.advances.realtimerendering.com/s2023/Nubis%20Cubed%20(Advances%202023).pdf
[doome]: https://www.advances.realtimerendering.com/s2020/RenderingDoomEternal.pdf
[doomstudy]: https://simoncoenen.com/blog/programming/graphics/DoomEternalStudy
[cbt]: https://www.advances.realtimerendering.com/s2024/content/Intel/large_scale_cbt_slides_siggraph_advances_2024.pdf
[codterr23]: https://advances.realtimerendering.com/s2023/Etienne(ATVI)-Large%20Scale%20Terrain%20Rendering%20with%20notes%20(Advances%202023).pdf
[codterr21]: https://www.activision.com/cdn/research/GDC21_Terrain_of_CoD.pptx
[codgeo]: https://www.activision.com/cdn/research/reac2021_geometry_pipeline_rendering_architecture_final.pptx
[codshadow]: https://www.activision.com/cdn/research/CWS.pptx
[codvrs]: https://www.advances.realtimerendering.com/s2020/Drobot-SIGGRAPH_2020_VRS_Final.pptx
[mw4]: https://www.advances.realtimerendering.com/s2026/content/SIGGRAPH2026%20-%20Micha%C5%82%20Olejnik%20-%20Variable%20Rate%20Ray%20Tracing%20in%20COD%20MW4.pdf
[ow2]: https://enginearchitecture.org/downloads/REAC_2025_Overwatch.pdf
[veil]: https://enginearchitecture.org/downloads/REAC_2025_Bioware.pdf
[sm2]: https://enginearchitecture.org/downloads/REAC_2025_Saber.pdf
[4a]: https://enginearchitecture.org/downloads/REAC_2024_4A.pdf
[smolder]: https://www.advances.realtimerendering.com/s2026/content/AlexanderMueller_Smolder_Siggraph26.pdf
[rdr2atm]: https://www.advances.realtimerendering.com/s2019/slides_public_release.pptx
[rdr2study]: https://imgeself.github.io/posts/2020-06-19-graphics-study-rdr2/
[yotei]: https://blog.playstation.com/?p=411201
[aw2]: https://enginearchitecture.org/downloads/REAC_2024_Remedy.pdf
[aw2blog]: https://www.remedygames.com/article/how-northlight-makes-alan-wake-2-shine
[tlou2]: https://www.advances.realtimerendering.com/s2020/NaughtyDog_TechArt_TLOU2-final.pptx
[hfwwater]: https://www.advances.realtimerendering.com/s2022/SIGGRAPH2022-Advances-Water-Malan.pdf
[hfwpack]: https://www.guerrilla-games.com/read/space-efficient-content-packaging-for-horizon-forbidden-west
[hfwdtex]: https://gdcvault.com/play/1028035/
[hzdplace]: https://www.guerrilla-games.com/media/News/Files/GDC2017_VanMuijden_GPUBasedProceduralPlacementInHorizonZeroDawn.pdf
[got]: https://www.advances.realtimerendering.com/s2021/jpatry_advances2021.pdf
[gotgrass]: https://gdcvault.com/play/1027214
[gotgrass2]: https://hashnode.com/posts/what-we-can-learn-from-grass-in-ghost-of-tsushima-renders/69e130b2ffbb787634eb9ef4
[fc5]: https://www.advances.realtimerendering.com/s2018/The%20Challenges%20of%20Rendering%20an%20Open%20World%20in%20Far%20Cry%205%20(With%20Notes).pdf
[gowwind]: https://www.advances.realtimerendering.com/s2019/Feeley-Advances_in_RTR-Interactive_Wind_in_God_of_War-web.pptx
[slim]: https://www.advances.realtimerendering.com/s2026/content/SMAK_SIG26_SLIM-Scaling_User-Generated_3D_Worlds_on_Roblox_8_Aug_2026.pdf
[tsr]: https://dev.epicgames.com/documentation/en-us/unreal-engine/temporal-super-resolution-in-unreal-engine
[vsm]: https://dev.epicgames.com/documentation/en-us/unreal-engine/virtual-shadow-maps-in-unreal-engine
[substrate]: https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-substrate-materials-in-unreal-engine
[pso]: https://dev.epicgames.com/documentation/en-us/unreal-engine/pso-precaching-for-unreal-engine
[wp]: https://dev.epicgames.com/documentation/en-us/unreal-engine/world-partition-in-unreal-engine
[ue6]: https://www.epicgames.com/site/news/unreal-fest-chicago-the-road-to-unreal-engine-6
[fbvol]: https://www.advances.realtimerendering.com/s2015/Frostbite%20PB%20and%20unified%20volumetrics.pptx
[orca]: https://www.advances.realtimerendering.com/s2026/content/ORCA%20Siggraph%20r3.4_%20Advances.pptx
[dunia]: https://enginearchitecture.org/downloads/reac2023_dunia_shader_pipeline.pdf
[taskgraph]: https://enginearchitecture.org/downloads/reac2023_task_graph_renderer.pdf
[snowdrop]: https://www.massive.se/article/snowdrops-ray-tracing-shines-a-light-on-pandora/
[gta5]: https://www.adriancourreges.com/blog/2015/11/02/gta-v-graphics-study/
[gta6]: https://pushsquare.com/news/2026/11/gta-6-base-ps5-performance-suffers-minor-and-sustained-frame-rate-drops-but-its-unwavering-on-ps5-pro
[gta6rt]: https://wccftech.com/grand-theft-auto-vi-ray-tracing-global-illumination/
[garbut]: https://www.playstationlifestyle.net/?p=711927
[hable]: https://www.advances.realtimerendering.com/s2024/content/Hable/Advances_SIGGRAPH_2024_VisibilityVRS-SIGGRAPH_Advances_2024.pptx
[sss]: https://www.activision.com/cdn/research/Separable_Subsurface_Scattering_Expanded_Technical_Report_NEW.pdf
[dreams]: https://www.advances.realtimerendering.com/s2015/mmalex_siggraph2015_hires_final.pdf
[pssr]: https://www.advances.realtimerendering.com/s2026/content/siggraph2026_advances_dcraig_v1_0_publish.pdf
[avboit]: https://www.advances.realtimerendering.com/s2025/content/AVBOIT_SIG2025_MDROBOT-final.pdf
[witcher]: https://press.cdprojektred.com/news/1778/cd-projekt-red-and-epic-games-present-the-witcher-4-unreal-engine-5-tech-demo-at-the-state-of-unreal-2025
[cprt]: https://www.nvidia.cn/on-demand/session/gdc24-gdc1002
[spider]: https://gdcvault.com/play/1026496
[spider2]: https://techpowerup.com/313758/spider-man-2s-ray-tracing-feature-always-on
[valve]: https://developer.valvesoftware.com/wiki/Source_2
[embark]: https://automaton-media.com/articles/newsjp/arc-raiders-20251031-364385/
[kajiya]: https://github.com/EmbarkStudios/kajiya
[nms]: https://gdcvault.com/play/1024265/
[nmsw]: https://comicbook.com/gaming/news/no-mans-sky-nms-worlds-update-patch-notes/
[unity]: https://docs.unity3d.com/Packages/com.unity.render-pipelines.high-definition@17.2/manual/whats-new-17.html

## Changing the level of a model without a jump

Looked up on 2026-12-20, after models were seen to swap.

| Technique | Who | For us |
|---|---|---|
| Keep a level until the distance is well past its end | Usual | Done: `Pack::mesh_after`. It stops going back and forth, but each change is still a jump |
| Draw both levels for a moment, each on its own share of the pixels, with noise that changes in every picture. Smoothing over time blends them | [NVIDIA, stochastic level of detail](https://developer.nvidia.com/blog/implementing-stochastic-lod-with-microsoft-dxr), Unreal's dithered change, [Cesium](https://cesium.com/blog/2022/10/20/smoother-lod-transitions-in-cesium-for-unreal/) | Done: `Body::fades` and `faded` in `copies.rs`. We smooth over time already |
| Blend both as see-through things | [Scherzer and Wimmer](https://www.cg.tuwien.ac.at/research/publications/2008/SCHERZER-2008-FSR/SCHERZER-2008-FSR-draft.pdf) | No: it costs more, and needs sorting |

The number of layers in a texture array is a [limit to ask the card for](https://developer.chrome.com/blog/new-in-webgpu-126). `Gpu` asks for 384.
