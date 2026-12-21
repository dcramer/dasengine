# Rendering in the browser with WebGPU: what is possible, and what to build

- All sources were read on 2026-12-14 unless a line says otherwise.
- "Unverified" means I found no source I trust for that point.
- "Estimate" means the number is my own judgement, not a measurement.
- "Measured here" means I ran it on one desktop PC. The method is in the appendix.
- What the large native engines published is covered in `high-end-graphics.md`. This file covers what a browser can do and which renderer to build for it.

## Short answer

1. **WebGPU is ready to be the only graphics API.** Chrome, Edge, Safari 26 or later and Firefox on Windows and Mac ship it. About 88% of web users have a browser with full or partial support ([caniuse](https://caniuse.com/webgpu)). The weak spots are Linux, older Android phones and Firefox on Android.
2. **Three things that native engines lean on are missing from the standard:** drawing many objects from one command (multi-draw indirect), free access to thousands of textures (bindless), and ray tracing hardware. The first two have workarounds. The third means global lighting must be done in ordinary compute shaders.
3. **The GPU should decide what to draw.** Split meshes into small clusters. Cull them in compute shaders. Draw what is left with a few indirect draws. This is proven in browsers by several public demos.
4. **Recommended renderer:** clustered forward+ shading, a thin pre-pass, temporal upscaling, cached shadow cascades, and light probes that follow edits to the world. The tiers use the same method and differ in how much they refresh. A visibility buffer comes later, on the high tier, if tests justify it.
5. **Recommended API layer:** the Rust library wgpu, built with only its browser backend. It adds about 23 KB compressed over raw bindings (measured here), and the same renderer can then run in native tests. This differs from `browser-platform.md`, which leans towards TypeScript for WebGPU calls. See B7.

---

## A. WebGPU today

WebGPU is the browser API for modern GPUs. It gives web pages compute shaders (general programs that run on the GPU) and lower-cost drawing than WebGL. Its shader language is WGSL.

### A1. Browser and system support

Current stable versions are Chrome 160, Firefox 162 ([Mozilla version list](https://product-details.mozilla.org/1.0/firefox_versions.json)) and Safari 27.3 ([WebKit](https://webkit.org/blog/18661/webkit-features-for-safari-27-3/)).

| Browser and system | State | Since |
|---|---|---|
| Chrome/Edge on Windows x86, macOS, ChromeOS | On by default | 113 |
| Chrome on Android 12+, Arm, Qualcomm and Intel GPUs | On by default | 121 |
| Chrome on Android 16+, Imagination GPUs | On by default | 139 |
| Chrome on Android, Samsung Xclipse GPUs | Not decided | - |
| Chrome on Linux, Intel Gen12+ | On by default | 144 |
| Chrome on Linux, NVIDIA (driver 535.183.01+, Wayland) | On by default | 147 |
| Chrome on Linux, other GPUs, including AMD | Behind a flag | - |
| Chrome on Windows Arm64 | Behind a flag | - |
| Safari on macOS, iOS, iPadOS, visionOS | On by default | 26 |
| Firefox on Windows | On by default | 141 |
| Firefox on Apple Silicon Macs | On by default | 145 (macOS 26), 147 (all) |
| Firefox on Intel Macs and Linux | Nightly only | - |
| Firefox on Android | Behind a flag | - |

Source: [WebGPU implementation status](https://github.com/gpuweb/gpuweb/wiki/Implementation-Status), last edited in May 2026. I checked the oldest rows again. The Firefox Linux bug is still open ([bug 2006676](https://bugzilla.mozilla.org/show_bug.cgi?id=2006676)). [Mozilla's compatibility data](https://github.com/mdn/browser-compat-data/blob/main/api/GPU.json) still lists no Firefox support on Linux or Android. Whether Chrome turned on AMD Linux after May 2026 is unverified.

**Support on paper is not the same as a working GPU.** [Web3DSurvey](https://web3dsurvey.com/webgpu) counts visitors whose browser returned a usable WebGPU adapter. The site does not state its sample size, and its visitors are not typical players. Treat it as a guide.

| Group | Working WebGPU |
|---|---|
| All | 82.0% |
| ChromeOS | 93.5% |
| macOS | 91.3% |
| Windows | 87.0% |
| iOS | 86.5% |
| Android | 75.4% |
| Linux | 14.5% |

**What this means.** Plan for nearly one visitor in five (18%) having no working WebGPU today. Show those visitors a clear message. Do not build a second renderer for them.

**Safari needs its own test plan.** Safari 27.2 fixed a severe frame drop when render bundles used indirect draws ([27.2 notes](https://webkit.org/blog/18515/webkit-features-for-safari-27-2/)). Safari 27.3 shipped today. It fixes a GPU hang from repeated indirect draws that use the same buffer, a device loss with render bundles, and stalls during background pipeline creation ([27.3 notes](https://webkit.org/blog/18661/webkit-features-for-safari-27-3/)). A GPU-driven renderer uses exactly these features. Make 27.3 the minimum Safari for the medium and high tiers.

### A2. Optional features

A feature is optional when a page must ask for it and some GPUs refuse. The percentages are the share of working WebGPU browsers that offer it, from the [Web3DSurvey feature pages](https://web3dsurvey.com/webgpu).

| Feature | What it gives | All | Windows | macOS | iOS | Android | Use it? |
|---|---|---|---|---|---|---|---|
| [indirect-first-instance](https://web3dsurvey.com/webgpu/features/indirect-first-instance) | A GPU-written draw can say which object it is | 99.98 | ~100 | ~100 | ~100 | ~100 | Require |
| [rg11b10ufloat-renderable](https://web3dsurvey.com/webgpu/features/rg11b10ufloat-renderable) | Small HDR colour target | 99.98 | ~100 | ~100 | ~100 | ~100 | Require |
| [timestamp-query](https://web3dsurvey.com/webgpu/features/timestamp-query) | GPU timing per pass | 98.8 | 99.9 | 96.1 | 100 | 97.4 | Use if present |
| [shader-f16](https://web3dsurvey.com/webgpu/features/shader-f16) | 16-bit maths, faster on phones | 93.7 | 90.7 | 99.8 | ~100 | 87.2 | Use if present |
| [float32-filterable](https://web3dsurvey.com/webgpu/features/float32-filterable) | Smooth sampling of 32-bit textures | 91.6 | 99.9 | 88.7 | 58.9 | 72.7 | Avoid needing it |
| [float32-blendable](https://web3dsurvey.com/webgpu/features/float32-blendable) | Blending into 32-bit targets | 94.0 | 98.9 | 99.3 | ~100 | 54.4 | Avoid needing it |
| [texture-formats-tier1](https://web3dsurvey.com/webgpu/features/texture-formats-tier1) | More formats that shaders can write | 93.4 | n/a | n/a | n/a | n/a | Use if present; Firefox 1.3% |
| [primitive-index](https://web3dsurvey.com/webgpu/features/primitive-index) | Triangle number in the pixel shader | 87.7 | 90.4 | 78.8 | 75.4 | 97.7 | Avoid; Firefox 1% |
| [clip-distances](https://web3dsurvey.com/webgpu/features/clip-distances) | Cutting geometry at a plane | 83.7 | 91.8 | 87.2 | 75.5 | 35.1 | Optional |
| [dual-source-blending](https://web3dsurvey.com/webgpu/features/dual-source-blending) | Coloured transparency in one pass | 82.2 | 99.1 | 72.1 | 0.3 | 69.7 | Avoid; Safari lacks it |
| [subgroups](https://web3dsurvey.com/webgpu/features/subgroups) | GPU threads share values quickly | 69.1 | 78.7 | 63.2 | 4.5 | 83.4 | Faster path only |
| [texture-compression-bc](https://web3dsurvey.com/webgpu/features/texture-compression-bc) | Desktop texture compression | 87.2 | ~100 | 89.0 | 58.9 | 35.5 | Ship |
| [texture-compression-astc](https://web3dsurvey.com/webgpu/features/texture-compression-astc) | Phone and Apple compression | 45.3 | 0.04 | 95.6 | 99.9 | 99.9 | Ship |
| [texture-compression-etc2](https://web3dsurvey.com/webgpu/features/texture-compression-etc2) | Older phone compression | 45.5 | 0.04 | 95.6 | 99.9 | 99.9 | Skip; ASTC covers it |

Notes:

- **Subgroups on Safari** arrived in 27.3, released today ([notes](https://webkit.org/blog/18661/webkit-features-for-safari-27-3/)). The iOS and macOS shares should rise. Firefox had 0.07% in the survey.
- **Texture compression** needs two sets. BC covers desktops. ASTC covers phones and Apple chips. The KTX2 file format with Basis encoding can store one file and convert it on load ([Khronos talk, July 2026](https://www.khronos.org/developers/linkto/webgl-and-webgpu-sigg26)).

These features are not ready, or are only starting:

| Feature | State | Workaround |
|---|---|---|
| Multi-draw indirect: many draws from one command | Not in the standard. The [change request](https://github.com/gpuweb/gpuweb/pull/2315) has been open since 2021. Chrome has an experimental version on Vulkan and Direct3D 12 only ([discussion](https://github.com/gpuweb/gpuweb/issues/1354)). 0.12% in the survey. | One indirect draw per material group, with the instance count set to the number of visible clusters |
| Bindless: shaders pick from a huge texture table | Chrome preview behind a flag on Windows, Linux and Android. Up to 65,536 slots are proposed. No date. ([Brandon Jones, Oct 2026](https://toji.dev/2026/10/06/webgpu-bindless.html), [proposal](https://github.com/gpuweb/gpuweb/blob/main/proposals/bindless.md)) | Texture arrays grouped by size and format |
| Sized binding arrays | [Draft only](https://github.com/gpuweb/gpuweb/tree/main/proposals) | Same as bindless |
| Texel buffers | [Draft only](https://github.com/gpuweb/gpuweb/tree/main/proposals) | Storage buffers with manual packing |
| 64-bit atomics: many threads safely write one 64-bit value | Agreed as [`atomic-vec2u-min-max`](https://github.com/gpuweb/gpuweb/blob/main/proposals/atomic-64-min-max.md), min and max only. [Chrome's tracker](https://chromestatus.com/feature/4882016087703552) lists version 157. [Chrome 160's source](https://dawn.googlesource.com/dawn/+/180f72c21685e3f33bf2e7448b028d5f7a3254c2/src/dawn/native/Features.cpp) needs no flag, but needs Shader Model 6.6, Vulkan 64-bit atomics, or an M2/A17 Pro or later. Not in Safari or Firefox. That it works in stable Chrome is inferred from source, not tested. | Two 32-bit passes, or packed 16-bit depth |
| Immediates: tiny per-draw constants, called push constants in Vulkan | Shipped in [Chrome 150](https://developer.chrome.com/blog/new-in-webgpu-149-150). 64 bytes by default. Other browsers unverified. | The instance index plus a storage buffer |
| Compatibility mode | Shipped on Android in [Chrome 146](https://developer.chrome.com/blog/new-in-webgpu-146) | See A4 |

### A3. Default limits that shape the renderer

Every core WebGPU device must meet the defaults. A page can ask for more if the GPU allows it. Defaults are from the [specification](https://gpuweb.github.io/gpuweb/#limits). The last column is from [Web3DSurvey](https://web3dsurvey.com/webgpu).

| Limit | Default | What it forces | How many devices allow more |
|---|---|---|---|
| Storage buffers per shader stage | 8 | Pack scene data into a few big buffers | 10 on 99%, 16 on 83% |
| Bind groups (sets of resources bound together) | 4 | Frame, pass, material, object | 7 on only 20% |
| Sampled textures per stage | 16 | Texture arrays, not loose textures | 48 on 78% |
| Storage textures per stage | 4 | Split big compute passes | 8 on 94% |
| Storage buffer binding size | 128 MiB | Split geometry into pages | 256 MiB on 98%, about 1.25 GB on 79% |
| Buffer size | 256 MiB | Same | 512 MiB on all tested, 2 GB on 78% |
| Compute threads per workgroup | 256 | Use 8x8 or 64-wide groups | 512 on 93% |
| Workgroup shared memory | 16 KiB | Small tile-local lists | 32 KB on 99% |
| Colour target bytes per pixel | 32 | Thin G-buffer only | 64 on 99% |
| Dispatch size per axis | 65,535 | Use 2D dispatches for large lists | - |
| 2D texture size | 8,192 | Shadow atlas of 8,192 at most | - |
| Immediates | 64 bytes | An object index and a few flags | - |

**Rule for the engine:** write the renderer for 8 storage buffers, 4 bind groups and 128 MiB bindings. Raise the limits only for optional high-tier passes.

### A4. Compatibility mode

Compatibility mode is a reduced WebGPU that runs on older OpenGL ES 3.1 phones. About 23% of Android users lack Vulkan 1.1, which full WebGPU needs ([WebGPU Fundamentals](https://webgpufundamentals.org/webgpu/lessons/webgpu-compatibility-mode.html)).

The cost is high. By default it allows no storage buffers in vertex shaders. It has no cube map arrays. It cannot bind different mip levels of a texture as separate views in one draw. It cannot read depth textures by texel ([proposal](https://github.com/gpuweb/gpuweb/blob/main/proposals/compatibility-mode.md)). The first item alone breaks the cluster drawing recommended below.

**Recommendation:** do not support it. Look again only if low-end Android becomes a business need.

### A5. What is missing compared with Vulkan and DirectX 12

| Missing | Why engines use it | Workaround | Cost |
|---|---|---|---|
| Mesh shaders: GPU programs that emit small batches of triangles | Drawing clusters | Vertex pulling: the vertex shader reads its data from a storage buffer. One instance per cluster. | Some wasted vertices for part-filled clusters |
| Ray tracing hardware | Shadows, reflections, global light | Trace distance fields, voxels or a software triangle tree in compute | Lower detail, more GPU time |
| Async compute: a second queue that runs beside drawing | Fills idle GPU time | None. Order passes with care. | WebGPU exposes [one queue per device](https://gpuweb.github.io/gpuweb/#gpuqueue) |
| Sparse textures: only part of a texture is in memory | Huge terrain textures, virtual shadows | Virtual texturing: a small table maps pages into one atlas | An extra lookup and border handling |
| Bindless | One draw for all materials | Texture arrays by size class | More draws, stricter content rules |
| Pipeline cache files | No repeat compile | The browser may cache; a page cannot control it (unverified per browser) | First-visit warm-up |

The Khronos working group calls bindless a prerequisite for ray tracing, and said it "still won't be looking at that very soon" ([July 2026](https://www.khronos.org/developers/linkto/webgl-and-webgpu-sigg26)). Do not plan on ray tracing hardware.

---

## B. Renderer architecture that fits WebGPU

### B1. Let the GPU choose what to draw

In an older renderer the CPU loops over objects and issues a draw for each. In a GPU-driven renderer the scene lives in GPU buffers. A compute shader tests what is visible and writes the draw commands itself. These are called indirect draws, because the GPU reads the arguments from a buffer.

This suits browsers for two reasons. The CPU side of a page is one main thread plus workers. And a frame then needs hundreds of API calls, not tens of thousands.

Evidence that it works in a browser:

| Project | What it shows |
|---|---|
| [Shade](https://discourse.threejs.org/t/shade-webgpu-graphics/66969?page=9), a from-scratch WebGPU engine | 300 to 500 GPU commands a frame. About 1 ms of CPU time in typical scenes, 4 ms with many materials. A test with 786,655 animated meshes. Author's own figures. |
| [three.js meshlet pipelines](https://github.com/mrdoob/three.js/tree/master/examples/jsm/pipelines) (merged Oct 2026), [city demo](https://threejs.org/examples/webgpu_meshlets_city.html) | Clusters of 64 triangles, detail levels chosen in compute, one indirect draw per geometry and material |
| [Scthe/nanite-webgpu](https://github.com/Scthe/nanite-webgpu) | Scenes of 640 million and 1.7 billion source triangles, using instancing |
| [Bevy 0.19](https://bevy.org/news/bevy-0-19/) (native figures) | 1.6 million cubes went from 49.5 ms to 18.8 ms a frame |

**The frame, step by step:**

1. The CPU uploads only what changed: moved objects, new objects, camera, lights.
2. A compute pass picks a detail level for each object or cluster.
3. A compute pass drops clusters outside the view or behind what was visible last frame.
4. The survivors are drawn into depth.
5. That depth is reduced into a Hi-Z pyramid: smaller and smaller copies, each keeping the farthest depth.
6. The dropped clusters are tested again against the new pyramid. Newly visible ones are drawn. This is two-pass occlusion culling. It avoids objects popping in late.

**One rule matters more than the rest: put all indirect arguments in one buffer.** Chrome must check each indirect buffer before use. In one test, 412 draws from separate buffers cost about 3 ms of checking. With one shared buffer it cost about 10 microseconds. GPU timers do not show this cost ([Brandon Jones](https://toji.dev/webgpu-best-practices/indirect-draws)).

### B2. Visibility buffer, forward+ or deferred

- **Forward+ (clustered forward):** each pixel is shaded as its triangle is drawn. The view is split into 3D cells called clusters, each with a short list of nearby lights.
- **Deferred:** triangles write surface facts (colour, normal, roughness) into textures called a G-buffer. Lighting runs later, once per pixel.
- **Visibility buffer:** triangles write only an ID per pixel. A later pass fetches the triangle and does all material work once per visible pixel.

| | Clustered forward+ | Deferred | Visibility buffer |
|---|---|---|---|
| Memory traffic | Low | High, bad for phones | Low when drawing |
| Tiny triangles | Slow: GPUs shade in 2x2 blocks | Medium | Fast |
| Overlapping foliage | Needs a depth pre-pass | Medium | Best |
| See-through surfaces | Same shader as solid ones | Needs a second path | Needs a second path |
| Hair, skin, cloth | Easy, one shader each | Hard to fit | Fine, one pass each |
| Fit with WebGPU's lack of bindless | Good: textures bind per draw | Good | Awkward: one full-screen pass per material group |
| Amount to build | Least | Medium | Most |

This table is engineering judgement. I found no public browser test that compares all three on the same scene. Two native reports collected in `high-end-graphics.md` point the same way: HypeHype calls the visibility buffer a poor fit for phone GPUs, and Capcom gained about 7 ms on PS5 from meshlets, a visibility buffer and two-pass occlusion together.

**Recommendation:** clustered forward+ with a thin pre-pass (depth, normal, roughness, motion) on every tier. It is one path for solid, transparent, hair and skin. Keep material code and lighting code in separate shader modules. Then a visibility buffer can replace the pre-pass on the high tier later without rewriting materials. Move only if tests on real scenes show a clear gain. I suggest 1.5 ms or more on the RTX 3060 class.

### B3. Meshlets and virtual geometry

A meshlet is a cluster of about 64 to 128 triangles that can be culled on its own. Virtual geometry (Epic calls theirs Nanite) also builds a tree of simpler clusters, so detail changes smoothly inside one mesh.

| Implementation | On the web? | Limits |
|---|---|---|
| [Scthe/nanite-webgpu](https://github.com/Scthe/nanite-webgpu) | Yes | No streaming, no two-pass occlusion, no visibility buffer. About 98% of triangles in the biggest scene were drawn by a compute shader. With no 64-bit atomics at the time, it packed depth into 16 bits. |
| [three.js](https://github.com/mrdoob/three.js/tree/master/examples/jsm/pipelines) | Yes | Its visibility-buffer version draws triangles of 8 pixels or less in compute. It uses two 32-bit buffers with 16-bit and 15-bit depth. |
| [Bevy meshlets](https://jms55.github.io/posts/2025-03-27-virtual-geometry-bevy-0-16/) | No | [Needs 64-bit texture atomics](https://github.com/bevyengine/bevy/blob/v0.20.0/crates/bevy_pbr/src/meshlet/mod.rs), which WebGPU does not have |

**Recommendation:** build clusters offline with [meshoptimizer](https://github.com/zeux/meshoptimizer) from the first day. Use them for culling. Start with separate detail levels per object and a dithered fade. Add the cluster tree when scans or dense art need it. Leave compute-shader triangle drawing to last. It needs 64-bit atomics to be clean, and those are only in Chrome so far.

### B4. Pipeline compile stutter

A pipeline is a compiled shader plus its fixed settings. The first use can freeze a game while the driver compiles. Mozilla has a report of compiles taking several seconds to tens of seconds on Windows ([bug 1969093](https://bugzilla.mozilla.org/show_bug.cgi?id=1969093), an older case).

How to avoid it:

- Keep the pipeline count low. Aim for under 150 in total (estimate). Use a few large material shaders with settings in buffers, not one shader per material.
- Create every pipeline with [`createRenderPipelineAsync`](https://developer.mozilla.org/docs/Web/API/GPUDevice/createRenderPipelineAsync), which does not block.
- Record the pipelines a level needs at build time. Compile them behind the loading screen.
- If a pipeline is late, draw with a simple fallback material. Never wait.
- Test on Safari 27.3 or later. Earlier versions could stall during async creation ([notes](https://webkit.org/blog/18661/webkit-features-for-safari-27-3/)).
- Fail the build if a pipeline is created during play in the automated test run.

### B5. Render bundles

A render bundle is a recorded list of draws that can be replayed. It saves CPU time only. It cannot set the viewport, and it must set all its own state ([Brandon Jones](https://toji.dev/webgpu-best-practices/render-bundles)). A bundle can hold indirect draws, so the GPU can still change what is drawn ([Chrome guide](https://developer.chrome.com/docs/modern-web-guidance/guides/performance/large-scene-rendering)). The browser still processes each draw in it.

With a few hundred draws a frame, bundles save little. Safari has also had bugs here (see A1). **Recommendation:** leave them out at first. Add them only if profiling shows a CPU problem.

### B6. The cost of calls: JavaScript, raw Rust bindings, wgpu

I found no published numbers, so I ran a small test. It recorded 20,000 pairs of "set bind group, draw" in headless Chrome 159 on an i7-10700K, with a software GPU. It counts recording time only, not the browser's later checking or GPU work.

| Caller | Time per pair (three runs) |
|---|---|
| JavaScript | 155 to 205 ns |
| Rust to wasm, raw bindings (web-sys) | 190 to 205 ns |
| Rust to wasm, wgpu 31 | 185 ns |

A second test, in `browser-platform.md`, used three calls per draw. It found wgpu 1 to 1.5 ms slower than JavaScript over 10,000 draws.

**At our draw counts the caller's language does not matter.** At 500 draws a frame, recording takes about 0.1 ms in all three. The real costs are the browser's checks, the driver, and compute passes: a separate study measured 24 to 36 microseconds per compute dispatch on Vulkan and 32 to 71 on Metal ([paper](https://arxiv.org/abs/2604.02344)). So batch work into fewer, larger dispatches.

### B7. wgpu or direct browser calls

wgpu is a Rust library with the shape of WebGPU. Natively it runs on Vulkan, Metal and DirectX 12. In a browser it calls the browser's own WebGPU. naga is its shader compiler.

Download size for a one-triangle app (measured here):

| Build | wasm | wasm, brotli | Glue JS, brotli | Total sent |
|---|---|---|---|---|
| Raw web-sys bindings | 26.7 KB | 9.9 KB | 3.1 KB | 13 KB |
| wgpu 31, browser backend only | 83.3 KB | 29.5 KB | 6.4 KB | 36 KB |
| wgpu 31 with WebGL fallback | 2,055 KB | 611 KB | 12.8 KB | 624 KB |

The fallback is what makes wgpu large. It pulls in naga and the whole native core. Do not enable it.

What native runs would gain:

- Renderer tests that run in CI with no browser, on a software Vulkan driver.
- Culling and lighting shaders tested as plain functions: known input, checked output.
- Native GPU profilers and debuggers.
- The same renderer for tools and thumbnails on the server.

What wgpu costs:

- **Breaking releases about every three months** ([policy](https://github.com/gfx-rs/wgpu#msrv-policy), [releases](https://github.com/gfx-rs/wgpu/releases)).
- **It lags the browser.** In 31.0.1, the browser backend [panics on immediates](https://github.com/gfx-rs/wgpu/blob/v31.0.1/wgpu/src/backend/webgpu.rs). It turns a multi-draw call into a loop of single draws. I found no support for the new 64-bit atomic feature. `as_webgpu` gives access to the raw browser object when needed ([changelog](https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md)).
- **Native results are not browser results.** Native uses naga. Chrome uses Tint, its own compiler. Browser tests are still needed.

**Recommendation:** use wgpu, browser backend only, behind a thin module of our own. Only that module may name wgpu types. That keeps upgrades small, and leaves the door open to raw calls. Confidence: medium.

**This must be decided together with the client shape.** `browser-platform.md` recommends that TypeScript owns the WebGPU calls, for faster iteration. Speed does not settle it, because both are fast enough. What settles it is whether you want the whole renderer to run outside a browser.

| If you choose | Then |
|---|---|
| Rust owns the renderer | wgpu, as above |
| TypeScript owns the renderer | Call WebGPU directly. Still load the same WGSL into native wgpu tests. You keep shader tests, but lose native tests of the frame code. |

The rest of this design is the same either way. Most of it is WGSL and buffer layouts.

### B8. Shader language and modules

WGSL has no imports. Something must join files.

| Tool | What it does | State | Verdict |
|---|---|---|---|
| [WESL](https://wesl-lang.dev/) ([wesl-rs](https://github.com/webgpu-tools/wesl-rs)) | WGSL plus imports and conditional code, compiled at build time | Active, 0.6 in Oct 2026. [Bevy 0.20 depends on it](https://github.com/bevyengine/bevy/blob/v0.20.0/crates/bevy_shader/Cargo.toml). | **Use** |
| [naga_oil](https://github.com/bevyengine/naga_oil) | Similar, Bevy's older tool | Maintained | Skip |
| [Slang to WGSL](https://docs.shader-slang.org/en/latest/external/slang/docs/user-guide/a2-03-wgsl-target-specific.html) | A richer language with generics | Active, but its docs list no subgroup operations and only 32-bit atomics for WGSL | Look again later |
| Tint | Chrome's compiler | Ships in Chrome | Test against it in CI |
| [wgsl_to_wgpu](https://github.com/ScanMountGoat/wgsl_to_wgpu) | Makes typed Rust structs from shaders | Active | Use, or write our own small version |

Compile shaders at build time and ship plain WGSL. Check every variant with naga in the build and with Chrome in CI.

---

## C. Features: state of the art, and what fits at 60 fps

At 60 frames a second a frame has 16.6 ms. The three reference devices are:

- **Phone:** a recent phone, for example one from the last two years.
- **Laptop:** an integrated GPU, sharing memory with the CPU.
- **Desktop:** an RTX 3060-class card.

**How far apart are they?** The same ambient occlusion pass at 1080p took 0.56 ms on an RTX 2060 and 2.39 ms on an Intel i7-1195G7 laptop GPU ([XeGTAO](https://github.com/GameTechDev/XeGTAO)). That is 4.3 times slower. So the laptop must draw far fewer pixels, not only cheaper ones.

**Phones are limited by memory traffic.** A $99 phone has about 15 GB/s of peak bandwidth. High-end phones reach about 85 GB/s. A PS5 Pro has over 500 GB/s. Phones also have no fan, so heavy traffic soon slows them down ([HypeHype, SIGGRAPH 2025](https://advances.realtimerendering.com/s2025/content/s2025_stb_lighting_v1.1_notes.pdf)). Every full-screen pass costs more there.

In the tables below, "Yes", "Reduced" and "No" are my judgement. The linked numbers are the evidence. Most come from native engines, because browser projects rarely publish GPU timings.

### C1. Lighting and shadows

| Feature | Evidence | Phone | Laptop | Desktop |
|---|---|---|---|---|
| **Cascaded shadow maps:** several sun shadow textures, sharp near and coarse far | Standard; [three.js example](https://threejs.org/examples/?q=csm) | 2 cascades, far one updated rarely | 3, cached | 4, cached |
| **Virtual shadow maps:** one huge shadow texture, only visible pages filled | Unreal uses 16k x 16k with 128 x 128 pages, and caches them ([Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/virtual-shadow-maps-in-unreal-engine)) | No | No | Later |
| **Contact shadows:** short screen-space rays for small gaps | In [Bevy 0.19](https://bevy.org/news/bevy-0-19/) | No | Reduced | Yes |
| **Many local lights:** clustered light lists | HypeHype's tile method: 50 lights add about 1.5 ms on a $99 phone GPU, and about 0.5 ms on high-end devices ([talk](https://advances.realtimerendering.com/s2025/content/s2025_stb_lighting_v1.1_notes.pdf)). three.js shows 1,024 point and 512 spot lights in a browser ([examples](https://threejs.org/examples/?q=clustered)). | About 50 lights | About 200 | 1,000 or more |
| **Many shadowed lights by random sampling** | MegaLights: 5.5 ms on PS5 for 941 lights, needs ray tracing hardware ([talk](https://advances.realtimerendering.com/s2025/content/MegaLights_Stochastic_Direct_Lighting_2025.pdf)) | No | No | No |

**Choice:** cached cascades first. Cache still objects. Redraw only moving ones. Far cascades update every few frames. Local light shadows share one atlas with a fixed update budget per frame.

### C2. Global illumination

Global illumination (GI) is light that bounces off surfaces before it reaches the eye. A probe is a point in space that stores the light arriving from all directions.

| Method | Evidence | Phone | Laptop | Desktop |
|---|---|---|---|---|
| **Baked** probes or lightmaps, made offline | Standard. Cheapest at run time. Wrong as soon as a player digs or builds. | Fixed places only | Fixed places only | Fixed places only |
| **DDGI:** a grid of probes refreshed by a few rays each | 2.6 ms on an RTX 2080 Ti for 8,192 probes with 64 rays each, using ray tracing hardware ([paper](https://jcgt.org/published/0008/02/01/)) | Only when the world changes | Slow refresh | Yes |
| **Distance field tracing:** step through a 3D map of distance to the nearest surface | Lumen's software mode uses it. Lumen's budget is 4 ms at 60 fps, 1080p, on consoles ([Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/lumen-performance-guide-for-unreal-engine)). AMD's [Brixelizer](https://gpuopen.com/fidelityfx-brixelizer/) builds such fields live in compute, without ray tracing hardware. | Coarse grid, few rays | Reduced | Yes |
| **Voxel cone tracing:** sample a blurred 3D grid of lit voxels | [three.js browser demo](https://threejs.org/examples/webgpu_vxgi_sponza.html), Aug 2026. No timings published. | No | No | Possible |
| **Radiance cascades:** many near probes with few rays, few far probes with many rays | Screen-space version in Path of Exile 2: 3 ms on a GTX 1050. World-space 2D: 12 to 30 ms on a GTX 3060 ([paper](https://github.com/Raikiri/RadianceCascadesPaper)). Full 3D is still research. | No | Screen-space only | Screen-space only |
| **Surface cache:** lit copies of nearby surfaces that rays can read | Part of Lumen. idTech 8 spends 1.7 to 2.1 ms on GI with a 64 MB cache, but needs ray tracing hardware ([talk](https://advances.realtimerendering.com/s2025/content/SOUSA_SIGGRAPH_2025_Final.pdf)). | No | No | A simple voxel version |
| **Screen-space GI:** bounce from what is on screen | Full settings cost 1.2 to 2.9 ms at 1080p ([paper](https://arxiv.org/abs/2301.11376), GPU not noted) | No | Half size | Yes |

**Choice:** one method on all tiers. A grid of probes surrounds the camera. A compute pass refreshes some of them each frame, by tracing rays through a coarse distance field of the world. The tier sets only how many rays and probes are refreshed per frame. Low refreshes only what an edit or the sun changed. High refreshes constantly and adds screen-space GI for detail.

Why not bake? The two example games both let players dig and build (`customer-terra.md`, `customer-terra-cube.md`). Baked light would be wrong after the first edit. Editable cells also make the distance field cheap to update, because only the changed region is rebuilt (judgement, not measured).

**This is the least proven part of the plan.** I found no published browser timing for it. Test it early (see E5).

### C3. Reflections and ambient occlusion

| Feature | Evidence | Phone | Laptop | Desktop |
|---|---|---|---|---|
| **Reflection probes:** stored surroundings | Standard | Yes | Yes | Yes |
| **Screen-space reflections** | In [three.js](https://threejs.org/examples/?q=ssr) and Bevy. On Series S, Epic saves about 1 ms by using them in place of Lumen reflections ([Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/lumen-performance-guide-for-unreal-engine)). | No | Water only | Half size |
| **GTAO:** darkens corners by looking for the horizon in the depth image | High setting at 1080p: 0.56 ms on RTX 2060, 2.39 ms on a laptop GPU. Medium costs about two thirds of that ([XeGTAO](https://github.com/GameTechDev/XeGTAO)). | No, use probe occlusion | Half size | Yes |
| **Visibility bitmask:** same idea, but handles thin objects | 0.51 to 1.13 ms, against 0.49 to 1.12 for GTAO ([paper](https://arxiv.org/abs/2301.11376)) | No | Half size | Yes |

**Choice:** visibility bitmask. It costs about the same as GTAO, and the same pass can return bounced light.

### C4. Anti-aliasing and upscaling

TAA blends each frame with earlier ones to smooth edges. A temporal upscaler does the same while drawing fewer pixels. **This is the most important performance feature in the design.** It turns a fixed frame budget into detail.

- FSR 2 costs 0.5 to 0.6 ms at 1080p, and 0.9 to 1.2 ms at 1440p, on RX 5700 XT to 6700 XT cards. On an RX 590 it takes 1.3 ms at 1080p ([AMD](https://gpuopen.com/manuals/fsr_sdk/techniques/super-resolution-temporal/)).
- I found no WebGPU port of FSR 2 or 3, [Arm ASR](https://github.com/arm/accuracy-super-resolution) or [Snapdragon GSR](https://github.com/SnapdragonGameStudios/snapdragon-gsr). Two of these target phones. Their source is public. Check the licences before porting (unverified).
- Temporal upscaling does work in browsers. A Shade test went from 16 to 24 fps on an RDNA 2 laptop GPU at 0.6 scale ([thread](https://discourse.threejs.org/t/temporal-upscaling-webgpu/89989)). three.js has [an example](https://threejs.org/examples/webgpu_upscaling_taau.html).
- DLSS and other vendor upscalers cannot be reached from a page.

| | Phone | Laptop | Desktop |
|---|---|---|---|
| Method | Small temporal upscaler | Own temporal upscaler | Same, more history checks |
| Scale per axis | 0.6 to 0.7 | 0.5 to 0.6 | 0.67 |

**Rule:** every moving thing must write correct motion vectors from the first day. Adding them later is painful.

### C5. Sky, fog, clouds and water

| Feature | Evidence | Phone | Laptop | Desktop |
|---|---|---|---|---|
| **Hillaire sky:** physical sky from small lookup textures | 0.31 ms at 720p on a GTX 1080; about 1 ms on an iPhone 6s ([paper](https://sebh.github.io/publications/egsr2020.pdf)). There is a [WebGPU version](https://github.com/JolifantoBambla/webgpu-sky-atmosphere). | Yes | Yes | Yes |
| **Volumetric fog:** light in a 3D grid lined up with the view | About 1.1 ms on 2014 consoles ([Ubisoft talk](https://bartwronski.com/wp-content/uploads/2014/08/bwronski_volumetric_fog_siggraph2014.pdf)) | Small grid, or height fog | Yes | Yes |
| **Volumetric clouds** | Horizon Zero Dawn: about 2 ms and 20 MB, after spreading work over frames. Untuned it was about 20 ms ([talk](https://advances.realtimerendering.com/s2015/The%20Real-time%20Volumetric%20Cloudscapes%20of%20Horizon%20-%20Zero%20Dawn%20-%20ARTR.pdf)). | Sky image | Quarter size, slow update | Quarter size |
| **Water:** wave simulation, refraction, reflection | [three.js ocean](https://threejs.org/examples/?q=ocean). No measured browser timings found. | Simple waves | Waves and screen reflections | Same, plus foam |

### C6. Terrain and plants

| Feature | Evidence | Verdict |
|---|---|---|
| **Geometry clipmaps:** nested grids around the camera | 90 fps with 20 billion height samples in 355 MB, on 2005 hardware ([GPU Gems 2](https://developer.nvidia.com/gpugems/gpugems2/part-i-geometric-complexity/chapter-2-terrain-rendering-using-gpu-based-geometry)) | Cheap on every tier |
| **CDLOD:** a quadtree of patches that blend between levels | Well known. Timings unverified. | First choice for far ground. It fits GPU culling. |
| **Voxel terrain:** caves and digging | Turn each chunk of cells into mesh clusters, in a worker or in compute. Then draw it with the normal cluster path. Timings unverified. | **Needed near the player.** Both example games dig. Use CDLOD beyond the editable range. |
| **Grass** | Ghost of Tsushima makes each blade on the GPU ([GDC 2021](https://gdcvault.com/play/1027214/Advanced-Graphics-Summit-Procedural-Grass)). A three.js author reports 60 fps at 1440p on an M1 Mac ([thread](https://discourse.threejs.org/t/migrating-my-grass-system-to-webgpu-and-making-a-robust-grass-plugin/92893)). | Make blades in compute near the camera, cards farther out, ground colour beyond |
| **Trees** | Roblox cut a scene from 59.4 million triangles to 4.7 million on desktop and 1.1 million on phones, with 74% fewer draws ([SIGGRAPH 2026](https://advances.realtimerendering.com/s2026/index.html)) | Clusters near, flat pictures (impostors) far |

Blade budgets (estimates): 30,000 on phones, 150,000 on laptops, 500,000 on desktops.

### C7. Characters, decals and particles

| Feature | Evidence | Phone | Laptop | Desktop |
|---|---|---|---|---|
| **Hair strands** | Indiana Jones: 1.6 to 2.4 ms on consoles, up to 11 ms in close-ups ([talk](https://advances.realtimerendering.com/s2025/content/Strand%20Hair%20in%20IJGC%20-%20Final%20Slides%20(Post-Conference).pdf)). A [WebGPU demo](https://github.com/Scthe/frostbitten-hair-webgpu) runs a full frame under 10 ms on an RTX 3060. | Hair cards | Hair cards | Cards; strands for one hero |
| **Skin** | Pre-computed scattering texture is nearly free. Screen-space blur costs a pass. No browser timings found. | Lookup | Lookup | Blur for close-ups |
| **Cloth shading** | A separate shading formula, as in [Filament](https://google.github.io/filament/Filament.md.html) | Yes | Yes | Yes |
| **Decals:** marks projected on surfaces | Use the same clustered lists as lights. Textures from one atlas. | Few | Yes | Yes |
| **GPU particles** | About 100,000 simulated fluid particles on integrated GPUs, 300,000 on better ones, in a browser ([WebGPU-Ocean](https://github.com/matsuoka-601/WebGPU-Ocean)) | 10,000 | 50,000 | 250,000 |

Particle budgets in the last row are estimates for effects, not fluids.

### C8. Colour, exposure and HDR

- **Tone mapping** squeezes bright scene values into what a screen can show. [Tony McMapface](https://github.com/h3r2tic/tony-mc-mapface) is a neutral lookup table that adds no contrast. [AgX](https://github.com/sobotka/AgX) has a more filmic look. [Khronos PBR Neutral](https://github.com/KhronosGroup/ToneMapping/blob/main/PBR_Neutral/README.md) keeps product colours true. All cost almost nothing. **Choice:** Tony McMapface plus a colour grading table. Allow a swap per project.
- **Exposure:** build a brightness histogram in compute and adapt over time. Well under 0.2 ms (estimate). Offer a locked mode for tests.
- **HDR output:** Chrome 129 and later can show brighter-than-white canvases with a 16-bit float format ([Chrome](https://developer.chrome.com/blog/new-in-webgpu-129)). WebKit [added code for it in 2024](https://lists.webkit.org/pipermail/webkit-changes/2024-October/308038.html), but whether it works on current Macs is unverified. The WebGPU group has HDR work on the back burner ([Khronos](https://www.khronos.org/developers/linkto/webgl-and-webgpu-sigg26)). **Choice:** render in linear HDR inside. Ship normal output first. Add HDR as an option.
- **Colour:** use linear Rec. 709 for lighting. Output sRGB, with Display P3 as an option.

### C9. Gaussian splats

A splat scene is a cloud of soft coloured blobs made from photos. It looks real, but its lighting is fixed.

| Result | Source |
|---|---|
| 35 million splats: 13 to 76 fps on an M4 Max after moving to WebGPU | [PlayCanvas](https://blog.playcanvas.com/new-in-supersplat-webgpu-and-streaming-bring-huge-performance-wins/) |
| iPhone 13 Pro Max: 1 million at 78 fps, 4 million at 42 fps | [PlayCanvas](https://blog.playcanvas.com/new-in-supersplat-webgpu-and-streaming-bring-huge-performance-wins/) |
| 5.8 million: 9.5 ms on an RTX 3070, 151 ms on an Intel mini PC | [WebSplatter](https://arxiv.org/html/2602.03207) |
| Streaming scene limited to 3.5 million on desktop, 1.4 million on phones | [PlayCanvas](https://blog.playcanvas.com/building-the-grace-cathedral-experience/) |

**Choice:** not in the core. Splats do not take shadows or moving lights well. Leave a slot after solid drawing where a splat pass could go.

---

## D. Best web examples today

| Example | What it achieves | What to learn |
|---|---|---|
| [Shade](https://discourse.threejs.org/t/shade-webgpu-graphics/66969?page=10) | The closest match to this plan: GPU-driven, live probe lighting with compute ray tracing, own upscaler. Combines variable shading and upscaling so that about 25% of the native pixels are shaded. | One person built it. Live GI is off by default on weak GPUs. |
| [three.js r187](https://threejs.org/examples/webgpu_meshlets_city.html) | Meshlets, visibility buffer, [voxel GI](https://threejs.org/examples/webgpu_vxgi_sponza.html), [upscaling](https://threejs.org/examples/webgpu_upscaling_taau.html), all as open examples | The best source of working browser code to read |
| [Babylon.js 9](https://blogs.windows.com/windowsdeveloper/2026/03/26/announcing-babylon-js-9-0/) | Clustered lights, volumetric light, large worlds. Its frame graph saves 40% or more GPU memory in some cases. | Build a frame graph early |
| [PlayCanvas](https://blog.playcanvas.com/building-the-grace-cathedral-experience/) | Best splat streaming on phones, with a WebGL fallback | Strict budgets per device |
| [Unity 6.6](https://discussions.unity.com/t/webgpu-out-of-experimental-in-unity-6-6/1734694) | WebGPU out of experimental in Sept 2026. GPU culling, upscaling, probe volumes. WebGL 2 is still the default. | Even Unity [lists limits](https://docs.unity.com/en-us/engine/current/manual/platform-specific/webgl/develop/graphics/web-gpu/limitations) such as no async compute |
| [Bevy](https://docs.rs/crate/bevy/0.20.0/source/docs/cargo_features.md) | Runs on the web through wgpu. Its newest features (mesh shaders, ray tracing, meshlets) are native only ([0.20](https://bevy.org/news/bevy-0-20/)). | A renderer designed for native loses its best parts on the web. Design for the web first. |
| [Bruno Simon's site](https://bruno-simon.com/) | A polished driving game in a page, using the three.js WebGPU renderer ([source](https://github.com/brunosimon/folio-2025/blob/main/sources/Game/Rendering.js)) | Art direction and baked light can matter more than technique |
| [Unreal Pixel Streaming](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-pixel-streaming-in-unreal-engine) | Full Unreal quality, but it is video. A remote machine renders every frame. | Needs server GPUs for active players and adds network delay. Not a fit for a game with many players. |
| Unreal compiled to wasm | A team ran Unreal 5.8 in a page with up to 650,000 triangles, and Epic lists the web as experimental in 5.9. Taken from `browser-platform.md`; I did not check it. | A sign that large engines now see the web as a target |

I found no browser game with full high-end visuals (live GI, dense plants, high-detail characters) that also publishes timings for phones. **That is a gap in the market, and a warning.**

---

## E. Recommendation

### E1. The design

One renderer, one content format, three settings.

| Part | Choice |
|---|---|
| API | WebGPU core only. No WebGL. No compatibility mode. |
| Rust layer | wgpu with the browser backend only, behind our own thin module |
| Shaders | WGSL with WESL imports, compiled and checked at build time |
| Passes | A frame graph: a list of passes and what each reads and writes. It orders them and reuses memory. |
| Scene data | A few large storage buffers, in pages of 128 MiB or less |
| Geometry | 64-triangle clusters, built offline, read by vertex pulling |
| Culling | Compute, two-pass Hi-Z, one shared indirect buffer |
| Materials | Under 12 material shaders. Textures in arrays grouped by size and format. |
| Opaque | Thin pre-pass, then clustered forward+ |
| Transparent | Same shaders, sorted, same light lists |
| Shadows | Cached cascades, one atlas for local lights, contact shadows |
| Global light | Probe grid refreshed by tracing a distance field in compute |
| Occlusion | Visibility bitmask |
| Resolution | Own temporal upscaler, plus dynamic resolution to hold frame rate |
| Air | Hillaire sky, grid fog, low-resolution clouds |
| Output | Histogram exposure, bloom, Tony McMapface, sRGB or P3 |

**Leave room for change.** Put draw submission and texture lookup behind small interfaces. When multi-draw, bindless or 64-bit atomics become standard, only those parts change.

### E2. Quality ladder

| | Low (recent phone) | Medium (laptop GPU) | High (RTX 3060) |
|---|---|---|---|
| Output size | 720p class | 1080p | 1440p |
| Drawn size | about 0.7 per axis | about 0.6 per axis | about 0.67 per axis |
| Visible triangles | 0.5 to 1 million | 1 to 2 million | 4 to 8 million |
| Sun shadows | 2 cascades, 1024 | 3 cascades, 2048 | 4 cascades, 2048, plus contact |
| Shadowed local lights | 0 to 2 | 4 | 16 |
| Lights in view | 50 | 200 | 1,000 |
| Global light | Probes, refreshed on change | Probes, slow refresh | Probes, constant refresh, plus screen-space |
| Occlusion | From probes | Half size | Half or full size |
| Reflections | Probes | Probes; screen-space on water | Probes and screen-space |
| Fog | Height fog or tiny grid | Grid | Fine grid |
| Clouds | Sky image | Slow, quarter size | Quarter size |
| Grass blades | 30,000 | 150,000 | 500,000 |
| Textures in memory | 300 MB | 800 MB | 2 GB |
| Frame rate goal | 60, falling to 30 when hot | 60 | 60, more if possible |

All values are starting estimates. Choose the tier by a short GPU test at first load, not by device name. Then let dynamic resolution adjust.

### E3. Frame budget

These are **my estimates**, to be replaced by measurements. They leave 3 to 6 ms free. The browser needs some of that for its own work, and phones need it to stay cool.

| GPU pass (ms) | Low | Medium | High |
|---|---|---|---|
| Scene update and culling | 0.7 | 0.8 | 0.7 |
| Pre-pass | 1.2 | 2.4 | 1.8 |
| Shadows | 1.5 | 1.8 | 1.7 |
| Occlusion and screen-space GI | 0 | 0.8 | 0.7 |
| Probe updates | 0.3 | 0.6 | 1.5 |
| Screen-space reflections | 0 | 0.4 | 0.8 |
| Main shading | 4.0 | 2.4 | 2.0 |
| Sky, fog, clouds | 0.5 | 0.9 | 1.2 |
| Transparent, water, particles | 0.8 | 0.9 | 1.0 |
| Upscaling | 0.9 | 1.2 | 1.0 |
| Bloom, exposure, tone map, UI | 0.6 | 0.7 | 0.5 |
| **Total GPU** | **10.5** | **12.9** | **12.9** |
| Free, out of 16.6 | 6.1 | 3.7 | 3.7 |

| CPU, busiest thread (ms) | Low | Medium | High |
|---|---|---|---|
| Game logic, input, network | 4 | 3 | 3 |
| Animation and scene changes | 2 | 1.5 | 1.5 |
| Building the frame and WebGPU calls | 1.5 | 1 | 1 |
| **Total CPU** | **7.5** | **5.5** | **5.5** |

Run rendering in a worker, a background thread, so page work cannot stall it. Building terrain meshes and unpacking files belong in other workers, never in this budget.

### E4. Build order

Each step ends with something to look at and a saved timing. The order puts the largest visual gain first, once the base exists.

| Step | Build | Why now |
|---|---|---|
| 0 | wgpu module, frame graph, shader build, GPU timers, image tests in CI | Everything after depends on it |
| 1 | Clusters, compute culling, indirect draws, vertex pulling | Changing this later means rewriting everything |
| 2 | Physically based materials, HDR, sun, image lighting, exposure, tone mapping | The first big jump: surfaces look real |
| 3 | Motion vectors, temporal upscaler, dynamic resolution | Pays for all later steps |
| 4 | Cached cascaded shadows | Grounds objects in the scene |
| 5 | Probe grid with a coarse distance field, slow refresh; visibility bitmask | The second big jump: rooms, caves and shade look right |
| 6 | Hillaire sky and grid fog | Scale and mood for low cost |
| 7 | Clustered local lights, decals, transparent surfaces, particles | Night scenes, effects |
| 8 | Editable terrain, far terrain, grass, trees, water | Outdoor worlds. Move this up if the first game needs it to be playable. |
| 9 | Skin, hair cards, cloth | Characters hold up close |
| 10 | Constant probe refresh, screen-space GI, screen-space reflections | High tier; reduced on medium |
| 11 | Clouds, HDR output | Polish |
| 12 | Cluster trees, visibility buffer, virtual shadows, compute-drawn triangles | Only if measurements call for them |

### E5. Small experiments that settle the open choices

Run the first three before building on these choices.

| Question | Smallest test | It passes if |
|---|---|---|
| Does the cluster path work everywhere? | Steps 0 and 1 with a dense scene, on an iPhone, a mid-range Android phone, an Intel laptop and an RTX 3060, in Chrome, Safari and Firefox | Correct picture on all. Culling plus pre-pass within the E3 budget. 10 minutes with no device loss. |
| Can we afford live probes? | A 32 x 8 x 32 probe grid tracing a 128-cell-wide distance field, with one wall being removed | Under 1.5 ms on the RTX 3060 and 0.6 ms on the laptop. Light settles within a second. |
| Is the upscaler good enough? | Port one published phone upscaler to WGSL. Compare at 0.6 scale against full size on moving foliage. | Under 1.2 ms on the laptop. No ghosting that a tester notices. |
| Do we stutter? | Load a level with all pipelines on a clean browser profile | No pipeline made during play. No frame over 33 ms. |
| Is a visibility buffer worth it? | Same foliage scene, both ways, on the RTX 3060 | At least 1.5 ms saved |

These need a browser with a real GPU. A software GPU can check that pictures are correct, but not speed.

### E6. Risks

| Risk | How likely | What to do |
|---|---|---|
| Safari or Firefox bugs in indirect draws or bundles | High | Test each release on real devices. Require Safari 27.3. Skip bundles. |
| Phones overheat and slow down | High | 30 fps mode, dynamic resolution, 10-minute heat test |
| Multi-draw and bindless stay out of the standard for a long time | High | The design does not need them |
| Building everything ourselves takes too long | High | Follow the build order. Do not start step 10 until the earlier steps hold their budgets. |
| Compile stutter on first visit | Medium | Pipeline list, async creation, fallback material |
| Live probe light is too slow in browsers | Medium | Test early (E5). Fall back to fewer probes, or to sky visibility only. |
| The estimates here are wrong | Medium | Real timings from step 0. Update the table at each step. |
| Upscaler quality falls short | Medium | Port a published phone upscaler rather than invent one |
| Memory limits on phones | Medium | Texture streaming with a hard cap. Exact Safari page limits are unverified. |
| Linux players cannot join | Low to medium | Clear message, recheck each quarter |
| wgpu changes break us | Medium | One module touches it. Upgrade twice a year. |

---

## Appendix: method and gaps

**My size test.** One-triangle app. Rust 1.100.1, size-optimised, full link-time optimisation, then `wasm-opt -Os`. wgpu 31.0.1. Brotli at default quality. I compiled and measured it. I did not run it in a browser.

**My call-cost test.** Headless Chrome 159 on Linux, i7-10700K, SwiftShader software GPU. 20,000 pairs per run, 25 runs, first 5 dropped, middle value kept. Repeated three times. A real GPU may shift the absolute times, because Chrome's checks depend on its backend.

**Not found or not verified:**

- Browser GPU timings for probe GI, distance fields, clouds, water, terrain or skin.
- Phone GPU timings beyond the HypeHype talk and the splat tests.
- A WebGPU port of any vendor upscaler.
- HDR canvas behaviour in current Safari.
- Whether browsers keep compiled pipelines between visits.
- Sample size behind Web3DSurvey's figures.

**Limits of this research.** Search access ran out partway through, then came back near the end. Most late findings came from opening known primary pages directly.

## Following rays in a shader without hardware for it (2026-12-21)

Lowlight's mirrors took 14 ms on an RTX 3080 Ti, and still 11 ms with a single copy in the scene. So it was not the scene. The search was written as functions that call each other: two trees, two sides of each node, and two lists of triangles. A shader has no real calls, so the compiler put the whole search into the program eight times.

- One loop with one list of what is left to do, and one place where triangles are tested, took 1.5 ms for 2.4 times as many points. That is the form that Aila and Laine describe in "Understanding the Efficiency of Ray Traversal on GPUs" (2009).
- How it was found: leave out one suspect at a time, and also try the smallest scene. If the smallest scene is as slow as the full one, look at the code and not at the data.
- `which_models_are_slow_in_mirrors` in `crates/render/src/rays.rs` counts what a ray has to look at in each model of a pack.
- Maps of the sun's shadows take turns: every picture, every second, fourth and eighth. In Lowlight that took 1.0 ms in place of 2.4.
