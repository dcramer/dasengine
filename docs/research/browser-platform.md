# Browser client: what shape should it take?

Date read: 2026-12-14, for every link unless a row says otherwise.

## How to read this report

- **Linked** claims come from the page linked.
- **Measured here** means I ran a small test on 2026-12-14. Method and limits are in [Appendix 1](#appendix-1-what-i-measured-here).
- **Judgement** means my engineering opinion.
- **Unverified** means I could not confirm it.
- Web search ran out part way through. After that I only read pages whose address I already knew. Gaps are listed in [What I could not verify](#what-i-could-not-verify).
- An earlier Bevy game (71 MB of wasm, one thread, 7-18 fps) is not used as evidence. It is one weak implementation and says little about any client shape.

### Terms

| Term | Meaning |
|---|---|
| wasm | WebAssembly. A compact binary code format that browsers run. Rust and C++ can compile to it. |
| WebGPU | The modern browser graphics API. It gives access to compute shaders. |
| Glue | JavaScript that sits between wasm and browser APIs. |
| wasm-bindgen | The usual Rust tool that writes that glue. |
| wgpu | A Rust graphics library. In browsers it calls WebGPU through glue. |
| Worker | A background thread in a web page. |
| SharedArrayBuffer | Memory that several workers can use at once. Wasm threads need it. |
| Cross-origin isolation | A locked-down page mode, switched on by the COOP and COEP response headers. Browsers require it for SharedArrayBuffer. |
| GC | Garbage collection. The browser pauses code to free unused JavaScript objects. |
| Prediction | The client runs the player's movement at once, then corrects it when the server replies. |
| Draw call | One instruction to the GPU to draw something. |
| Brotli, zstd | Compression formats for downloads. |

---

## 1. Short answer

**Recommendation: shape 2, in a mixed form.**

- TypeScript owns boot, streaming, input, UI and WebGPU calls.
- Small Rust wasm modules own the code shared with the server (movement prediction, protocol decoding) and heavy number work (decompression, culling, animation).
- The renderer is GPU-driven. The GPU decides what to draw, so the CPU makes few calls per frame.
- Do not build on pixel streaming.

**Confidence: medium.** The evidence does not show that TypeScript renders faster than Rust, or the reverse. Both reach WebGPU through JavaScript, and the cost difference is small. The choice rests on iteration speed, load time and tooling.

**One question can flip it.** If you want a native desktop client, or want the same renderer to run outside a browser, choose shape 1 (Rust with wgpu). That is why Figma, Unity, Unreal and Google Earth use wasm: they had one codebase to carry across platforms.

---

## 2. The three shapes compared

| Topic | 1. Rust wasm for simulation and rendering | 2. TypeScript client, small Rust modules | 3. Pixel streaming |
|---|---|---|---|
| Download | Can be small or huge. Depends on discipline. | Smallest. Loads in pieces. | Tiny |
| Startup | One large file must arrive first, unless split | Start with little, add later | Wait for a server GPU |
| WebGPU call cost | Slightly higher | Lowest | None in browser |
| GC pauses | Lower risk, not zero | Highest risk. Needs discipline. | None |
| Threads | Needs nightly Rust and isolation headers | Workers on stable tools. Shared memory still needs isolation headers. | Not needed |
| Sharing prediction with server | Direct | Direct, through a small wasm module | Not needed. Input delay cannot be hidden. |
| Edit and see | Slowest | Fastest | Server rebuild |
| Debugging | Weakest | Best | Native tools on the server |
| Cost to host | Files on a CDN | Files on a CDN | A GPU share per player |
| Native client later | Easy | Needs a second renderer | Not needed |

### 2.1 Download size

| Product | Shape | Raw | Brotli | Source |
|---|---|---|---|---|
| Rerun viewer 0.46.1 (Rust, wgpu, egui) | 1 | 74.7 MB | 12.1 MB | [npm file](https://unpkg.com/@rerun-io/web-viewer/re_viewer_bg.wasm), measured here |
| Smallest wgpu page, WebGPU only | 1 | 96 KB wasm + 43 KB JS | 32 KB + 7.5 KB | Measured here |
| Rapier physics 0.21, SIMD build | Rust module | 3.3 MB | 836 KB | [npm file](https://unpkg.com/@dimforge/rapier3d-simd/rapier_wasm3d_bg.wasm), measured here |
| Small movement module (Rust, glam) | Rust module | 22 KB | 8.6 KB | Measured here |
| Rive WebGL2 runtime (C++) | wasm module | 2.2 MB | 648 KB | [Rive sizes, January 2026](https://rive.app/docs/runtimes/runtime-sizes.md) |
| PlayCanvas, whole engine in one file | 2 | 2.9 MB | 584 KB | [npm file](https://unpkg.com/playcanvas/build/playcanvas.min.mjs), measured here |
| Empty PlayCanvas project | 2 | | 300 KB | [Poki engine guide](https://developers.poki.com/guide/web-game-engines) |
| Empty Three.js project | 2 | | 122 KB | [Poki engine guide](https://developers.poki.com/guide/web-game-engines) |
| Empty Babylon.js project | 2 | | 132 KB | [Poki engine guide](https://developers.poki.com/guide/web-game-engines) |
| Empty Godot project | C++ wasm | | 10 MB | [Poki engine guide](https://developers.poki.com/guide/web-game-engines) |
| Empty Unity project, not optimised | C++ wasm | | about 11 MB | [Poki engine guide](https://developers.poki.com/guide/web-game-engines) |

The Poki guide has no date. Its compression methods may differ between rows.

What this shows:

- Rust and wgpu are not large by themselves. A bare page is about 40 KB.
- Large Rust apps do grow large. Rerun is a well-run project and still ships 12 MB.
- So size is a matter of what you link in, not of the language.

### 2.2 Startup

- Chrome compiles wasm functions [lazily, on first call](https://v8.dev/docs/wasm-compilation-pipeline).
- Measured here: Chrome 159 compiled the 74.7 MB Rerun file in about 0.3 s on a desktop. Download time matters far more than compile time there. I did not test a phone.
- The first call to each function still pays a compile cost. That can cause hitches. I did not measure it.
- Chrome caches compiled code only for [`compileStreaming` and `instantiateStreaming`](https://v8.dev/blog/wasm-code-caching), and only for files of 128 KB or more.
- A changed wasm file [needs a complete recompile](https://v8.dev/blog/wasm-code-caching). So keep stable code and fast-changing code in separate files.
- Poki says Unity and Godot suffer because [one large wasm file must download in full](https://poki.com/blog/building-web-browser-games-2026) before play. It says web-native engines avoid this.

### 2.3 Frame-time cost of calling WebGPU

Wasm cannot call WebGPU directly. Mozilla said in February 2026 that wasm [has no direct access to Web APIs](https://hacks.mozilla.org/2026/02/making-webassembly-a-first-class-language-on-the-web/).

I found no published test of wgpu against plain JavaScript, so I ran one.

**Measured here.** 10,000 draws, three WebGPU calls each. Chrome 159, i7-10700K, software GPU. CPU time to record the commands:

| Method | Typical (ms) | Best (ms) |
|---|---|---|
| TypeScript or JavaScript | 1.7-2.3 | 1.6-2.2 |
| Wasm, object looked up in a JS table (hand-written glue) | 2.3-3.0 | 2.2-2.3 |
| Wasm, object passed as `externref` (a direct JS object reference) | 2.6-3.1 | 2.5 |
| Rust with wgpu 31 | 3.0-3.9 | 2.9-3.1 |
| Pre-recorded render bundle | 0.01 | 0.01 |

| Single call | Nanoseconds |
|---|---|
| JavaScript into wasm | 3-12 |
| Wasm into JavaScript | 10-15 |

What this shows:

- wgpu cost about 1 to 1.5 ms more than JavaScript for 10,000 draws. At 1,000 draws that is near 0.1 ms.
- `externref` was not faster than a lookup table.
- Fewer calls beat faster calls. A render bundle (a recorded list of draws that is replayed) removed almost all the cost.
- So call cost should not decide the client shape.

Other evidence:

- Figma uses Emscripten's glue, but [wrote its own bindings where the built-in ones were too slow](https://www.figma.com/blog/figma-rendering-powered-by-webgpu/).
- Mozilla's test, which skipped glue for DOM changes, [cut time by 45%](https://hacks.mozilla.org/2026/02/making-webassembly-a-first-class-language-on-the-web/). That was a 2020 test of page elements, not graphics.

### 2.4 Garbage collection

- Wasm does not remove this problem. WebGPU objects are JavaScript objects whoever makes them.
- A team running Unreal 5.8 in the browser reported [about 100 ms GC freezes](https://forums.unrealengine.com/t/running-ue-5-8-natively-in-the-browser-via-webassembly-webgpu-game-animation-sample/2838620). The cause was making new bind groups (sets of GPU resources) every frame. Caching them fixed it.
- TypeScript adds a second source: game objects, vectors and closures. The usual cure is typed arrays and object pools. **Judgement.**
- I found no current pause figures for WebGPU apps. Experiment 2 covers this.

### 2.5 Threads

- Both shapes can use workers. Rendering can also run in a worker.
- Rust wasm threads need nightly Rust and a rebuilt standard library. The [Rust tracking issue](https://github.com/rust-lang/rust/issues/77839) is still open, and the [wasm-bindgen guide](https://github.com/wasm-bindgen/wasm-bindgen/blob/main/guide/src/examples/raytrace.md) still says so.
- Several workers can each run their own copy of a wasm module with private memory. That works on stable Rust, but data must be copied or handed over.
- Bevy tasks still run [on a single thread on wasm](https://github.com/bevyengine/bevy/blob/main/crates/bevy_tasks/README.md).
- Unity runs C++ and Burst jobs on threads, but [not ordinary C# code](https://docs.unity.com/en-us/engine/current/manual/platform-specific/webgl/intro/technical-overview).
- Godot [exports single-threaded by default](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html), because isolation blocks ads and third-party embeds.

### 2.6 Sharing prediction code

- Both shape 1 and shape 2 can compile the same Rust crate for server and browser.
- [Voxelize](https://docs.rs/crate/voxelize/latest) already works this way: Rust server, TypeScript client, and the server's mesher compiled to wasm for the client.
- Measured here: one movement step against 256 rocks took 0.47 microseconds, including the call from JavaScript. Replaying 20 steps would cost about 0.01 ms.
- Wasm arithmetic is repeatable, [apart from NaN bit patterns, shared memory and relaxed SIMD](https://github.com/WebAssembly/design/blob/main/Nondeterminism.md). Do not use relaxed SIMD in shared simulation.
- Whether a native server matches wasm bit for bit is **unverified**. Maths functions such as `sin` are a known risk. Experiment 5 covers this.

### 2.7 Iteration, debugging, profiling

| Topic | Rust wasm | TypeScript |
|---|---|---|
| Hot reload | [Subsecond](https://docs.rs/subsecond/latest/subsecond/) lists wasm32 as supported. [Dioxus calls it available on the web](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.0). | Standard in every dev server |
| Bevy hot patching in browsers | [Bevy 0.19 skips the connection on wasm](https://docs.rs/crate/bevy_app/0.19.0/source/src/hotpatch.rs) | Not relevant |
| Hot reload with wasm threads | **Unverified** | Works per worker, with your own code |
| Source debugging | Chrome offers a [DWARF extension, documented for C and C++](https://developer.chrome.com/docs/devtools/wasm). Rust use is **unverified**. | Built in |
| Profiling | Chrome [runs slower code while DevTools is open](https://developer.chrome.com/docs/devtools/wasm). Use the Performance panel. | Performance panel |
| GPU debugging | A native build can use native GPU tools | Browser only |

Shader files can hot reload in either shape.

### 2.8 Pixel streaming

| Item | Figure | Source |
|---|---|---|
| Price per stream-hour, low tier | $0.4982 (`gen4n_high`, Oregon) | [AWS GameLift Streams](https://aws.amazon.com/gamelift/streams/pricing/) |
| Price per stream-hour, high tier | $1.82 (`gen6n_ultra_win2022`, Oregon) | [AWS GameLift Streams](https://aws.amazon.com/gamelift/streams/pricing/) |
| 1,000 players online all month | About $359,000 at the low tier | 1,000 x 720 hours x $0.4982 |
| Bandwidth needed | 15 Mbps for 720p60, 25 Mbps for 1080p60 | [GeForce NOW](https://www.nvidia.com/en-us/geforce-now/system-reqs/) |
| Network delay limit | Under 80 ms to the data centre | [GeForce NOW](https://www.nvidia.com/en-us/geforce-now/system-reqs/) |
| Compared with a normal online game | 10-20 Mbps against 0.1-0.2 Mbps | [Lyu et al., 2024](https://arxiv.org/abs/2401.06366) |

- Its one strong point is reach. It gives high quality on weak devices.
- It could serve trailers or a "try it now" page later. It should not shape the engine.
- I found no reliable 2025-2026 measurement of full input-to-screen delay.

---

## 3. What shipped products chose, and why

| Product | Choice | Reason |
|---|---|---|
| Figma | C++ to wasm, WebGPU with WebGL fallback | [The same C++ runs in the browser and on servers](https://www.figma.com/blog/figma-rendering-powered-by-webgpu/) |
| Google Earth | C++ to wasm | [Existing desktop code, reused across platforms](https://web.dev/case-studies/earth-webassembly) |
| Unity Web | C++ and C# to wasm | Existing engine. WebGPU is [reported production-ready in 6.6](https://alternativeto.net/news/2026/9/unity-6-6-adds-webgpu-build-analysis-and-coreclr-prep/) (secondary source); [WebGL2 stays the default](https://docs.unity3d.com/6000.6/Documentation/Manual/WebGPU.html). |
| Unreal 5.9 | C++ to wasm, WebGPU, experimental | [Same editor and content as other platforms](https://forums.unrealengine.com/t/web-platform-experimental/2852880). Code projects only for now. |
| Godot | C++ to wasm, WebGL2 only | [No WebGPU support yet](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html) |
| Bevy | Rust to wasm | Existing engine. Mesh shaders are [not supported on web](https://bevy.org/news/bevy-0-20/). |
| Rive | C++ core to wasm | [One core behind many runtimes](https://rive.app/docs/runtimes/web/faq.md) |
| PlayCanvas | JavaScript engine, wasm for codecs | Built for the web. [Avoids the one-large-file problem](https://poki.com/blog/building-web-browser-games-2026), says Poki. |
| Babylon.js, Three.js | TypeScript or JavaScript | Built for the web |
| Voxelize | Rust server, TypeScript client, shared wasm mesher | [Same geometry rules on both sides](https://docs.rs/crate/voxelize/latest) |
| HYTOPIA (Roblox-like) | Own client and server, TypeScript SDK | [Many creators already know the language](https://gamesbeat.com/hytopias-post-minecraft-pivot-aims-to-give-ugc-developers-more-control/). Its renderer is **unverified**. |
| .io games | Often Three.js, Babylon.js or PlayCanvas | [Venge.io uses PlayCanvas](https://developers.poki.com/guide/web-game-engines). For Krunker and Shell Shockers I found only forum posts. Reasons are **unverified**. |

**Pattern:** teams with an existing native codebase use wasm for everything. Engines built for the web use JavaScript or TypeScript, with wasm for heavy parts. We have no existing codebase.

**Counter-evidence:** Unreal in a browser shows that a large wasm engine can deliver rich graphics. The team above ran [180-370 draw calls and up to 650,000 triangles](https://forums.unrealengine.com/t/running-ue-5-8-natively-in-the-browser-via-webassembly-webgpu-game-animation-sample/2838620) on an integrated GPU. Those are their own figures. They gave no frame rate for that laptop.

---

## 4. Wasm in browsers today (question A)

Current stable versions: Chrome 159, Firefox 162, Safari 27.2 ([MDN data, 2026-12-10](https://unpkg.com/@mdn/browser-compat-data/data.json)). Feature rows come from the [WebAssembly project's own table](https://github.com/WebAssembly/website/blob/main/features.json) unless linked otherwise.

| Feature | Chrome | Firefox | Safari | Use it? |
|---|---|---|---|---|
| SIMD (fixed width) | 91 | 89 | 16.4 | Yes |
| Relaxed SIMD | 114 | 145 | Behind a flag | No |
| Threads | 74 | 79 | 14.1 | Yes, with isolation headers |
| Exceptions (final form) | 137 | 131 | 18.4 | Yes |
| Tail calls | 112 | 121 | 18.2 | Yes |
| Wasm GC | 119 | 120 | 18.2 | Not needed for Rust |
| JS string builtins | 130 | 134 | 26.2 | Optional |
| JSPI (wasm can wait for a JS promise) | 137 | 153 | 27 | Yes, newest browsers only |
| Memory64 (over 4 GB) | 133 | 134 | 27.3 beta ([MDN](https://unpkg.com/@mdn/browser-compat-data/data.json)) | No |
| Multiple memories | 120 | 125 | 27.3 beta ([MDN](https://unpkg.com/@mdn/browser-compat-data/data.json)) | No |
| Branch hints | 137 | Behind a flag | 16 | Harmless hint |
| Importing wasm as a JS module | Not listed | [Being built](https://hacks.mozilla.org/2026/02/making-webassembly-a-first-class-language-on-the-web/) | Not listed | No. Bundlers cover it. |
| Component model (typed modules that could call browser APIs directly) | None | None | None | No. It is at phase 1 of 5. |

The component model [needs two browser engines before version 1.0](https://bytecodealliance.org/articles/the-road-to-component-model-1-0). Do not plan around it.

### Isolation headers

| Method | Chrome | Firefox | Safari |
|---|---|---|---|
| COOP + COEP `require-corp` | 83 | 79 | 15.2 |
| COEP `credentialless` (easier for third-party files) | 96 | 119 | No |
| Document-Isolation-Policy (isolates one frame) | 137 | No | No |

Source: [MDN data](https://unpkg.com/@mdn/browser-compat-data/data.json).

- On our own domain this is easy. Serve everything with the right headers.
- Inside a game portal's frame it depends on the portal. So keep a mode that works without shared memory.

### Rust tooling

| Topic | State |
|---|---|
| wasm-bindgen ownership | [Moved to its own organisation with new maintainers](https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org/) after the July 2025 announcement |
| wasm-bindgen activity | Healthy. [Version 0.2.130 on 2026-10-30](https://github.com/wasm-bindgen/wasm-bindgen/releases), with near-monthly releases |
| Threads | Nightly and `build-std` only. [A 2025 change](https://github.com/rust-lang/rust/pull/147225) means old build recipes need extra linker flags. |
| Silent failure | Old recipes can [build without threads and show no error](https://garrett-build.pages.dev/posts/silent-regressions-wasm-threads). Check the output file in CI. |
| Catching panics (`panic=unwind`) | [Nightly and `build-std` only](https://github.com/wasm-bindgen/wasm-bindgen/blob/main/guide/src/reference/catch-unwind.md) on this target. The default is abort, which kills the module. |
| Code splitting | [Leptos](https://book.leptos.dev/deployment/binary_size.html) and [Dioxus](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.0) both support it. No published size savings found. |
| Dynamic linking | Emscripten supports it but [says static linking is faster](https://emscripten.org/docs/compiling/Dynamic-Linking.html) |
| wasm-opt trap | Measured here: `wasm-opt -all` produced a file Chrome 159 rejects. List features by name. |

Size practice, mostly **judgement**:

- Set a size limit per module in CI.
- Use link-time optimisation, one codegen unit, `panic=abort`, then `wasm-opt`.
- Avoid heavy generics at module edges. Leptos also [advises concrete inner functions](https://book.leptos.dev/deployment/binary_size.html).
- Hand-write glue for the few hot calls. Use wasm-bindgen for the rest.

---

## 5. Page layout (question B)

**Judgement**, built on the support data below:

```
Main thread     DOM, UI, input events, gamepad, audio start
Render worker   OffscreenCanvas, WebGPU, frame loop, prediction module
Job workers     decompress, decode, mesh, physics queries
AudioWorklet    audio mixing
Network worker  WebTransport or WebSocket, message decode
```

Start with rendering on the main thread behind an interface that also fits a worker. Move it once experiment 4 shows a gain.

| Capability | Chrome | Firefox | Safari | Note |
|---|---|---|---|---|
| WebGPU | 113 (Linux 144, newer Intel GPUs only) | 141 (no Linux, Android or Intel Mac) | 26 | |
| WebGPU in a worker | Same | Same | 26 | |
| OffscreenCanvas | 69 | 105 | 16.4 | |
| Frame callback in a worker | 69 | 99 | 16.4 | Not in nested workers in Chrome |
| Raw mouse input (`unadjustedMovement`) | 88, not Linux | 152 | 18.4 desktop | Games [use raw mouse data for camera control](https://web.dev/articles/disable-mouse-acceleration) |
| `getCoalescedEvents` (all mouse samples since last frame) | 58 | 59 | 18.2 | |
| `pointerrawupdate` (earliest mouse event) | 77 | 148 | No | |
| Gamepad | Main thread only | Main thread only | Main thread only | No worker entry in MDN data |
| WebTransport | 97 | 114 | 26.4 | |

Source: [MDN data](https://unpkg.com/@mdn/browser-compat-data/data.json).

**WebGPU reach**

- [86.7% of global users, plus 3.3% partial](https://github.com/Fyrd/caniuse/blob/main/data.json) by caniuse data of 2026-12-11.
- Poki saw only [about 68% of its players](https://poki.com/blog/building-web-browser-games-2026) in June 2026. A casual audience has older devices.
- Chrome now offers an opt-in [compatibility mode for older hardware](https://developer.chrome.com/blog/new-in-webgpu-146), starting on Android.

**Background tabs**

- Frame callbacks [stop in hidden tabs](https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame).
- Chrome slows page timers to [once a minute after five minutes](https://developer.chrome.com/blog/timer-throttling-in-chrome-88), with exceptions for audio and WebRTC.
- The server must treat a hidden client as idle. The client must resync on return, not replay.
- **Done:** a hidden page speaks twice a second from a timer in its worker, stands still and draws nothing.

**Memory**

- Ordinary wasm is limited to 4 GB.
- WebGPU's default limits are [256 MiB per buffer and 128 MiB per storage binding](https://www.w3.org/TR/webgpu/). You can request more if the device has it.
- Apple publishes no per-tab limit that I found. A Unity engineer has [wished for more than 1 GB on iOS](https://discussions.unity.com/t/wasm64-and-multithreading/1735527).
- **Judgement:** plan for under 1 GB total on phones until we test.

**Device loss**

- The GPU connection can drop at any time, for example [after a driver crash or memory pressure](https://toji.dev/webgpu-best-practices/device-loss).
- Every GPU resource must be rebuildable from CPU data or cache. Design this in from the start.
- Figma added [a mid-session fallback to WebGL](https://www.figma.com/blog/figma-rendering-powered-by-webgpu/) for this reason.

**Battery**

- Chrome's Energy Saver [lowers the refresh rate](https://developer.chrome.com/blog/memory-and-energy-saver-mode). Never tie game speed to frame rate.
- Offer a frame cap and scale quality by measured frame time.

---

## 6. Asset streaming (question C)

### Formats

| Data | Use | Why |
|---|---|---|
| Meshes | meshopt codec plus quantised (reduced-precision) vertices | Decodes at [about 1 GB/s in wasm](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_meshopt_compression/README.md). Decoder is 7 KB (measured here). |
| Clusters for GPU culling | meshoptimizer's [meshlet codec](https://github.com/zeux/meshoptimizer/releases), added in v1.2 | Fits a GPU-driven renderer |
| Meshes, smallest size | Draco | One game cut models from [3.88 MB to 387 KB](https://poki.com/blog/how-we-made-cannon-clash-load-fast-and-boosted-conversion). Decode speed not compared here. |
| Colour textures | KTX2 with Basis Universal | One file works on all GPUs. Transcoder is 204 KB (measured here). |
| New option | [XUBC7](https://github.com/BinomialLLC/basis_universal), lossy at about 0.8-3.5 bits per pixel | Plain BC7 is 8. New in 2026, so test first. |
| HDR textures | UASTC HDR 4x4 or 6x6 | [Converts to BC6H](https://github.com/BinomialLLC/basis_universal) |
| Highest quality | BC7 for desktop and ASTC for mobile, zstd inside | No transcoding, two builds |
| Animation | [ACL](https://github.com/nfrechette/acl) | Tested on wasm with SIMD |
| Neural textures | Do not use yet | No browser evidence found. **Unverified.** |

WebGPU guarantees [either BC, or both ETC2 and ASTC](https://www.w3.org/TR/webgpu/). So two texture builds cover every device.

### Delivery

| Topic | State | Advice |
|---|---|---|
| zstd as `Content-Encoding` | [Chrome 123, Firefox 126, Safari 26.3](https://unpkg.com/@mdn/browser-compat-data/data.json) | Use for code and JSON, with Brotli fallback |
| zstd in `DecompressionStream` | [No browser by default](https://unpkg.com/@mdn/browser-compat-data/data.json) | Ship a small wasm decoder |
| Brotli in `DecompressionStream` | [Firefox 147, Safari 18.4, not Chrome](https://unpkg.com/@mdn/browser-compat-data/data.json) | Same |
| Dictionary compression (send only changes) | [Chrome 130, Firefox 161, not Safari](https://unpkg.com/@mdn/browser-compat-data/data.json) | Good for code updates |
| HTTP `Priority` header | [Chrome 124, Firefox 128, not Safari](https://unpkg.com/@mdn/browser-compat-data/data.json) | A hint only. Run our own request queue. |
| Range requests | Cloudflare [serves them from cache](https://developers.cloudflare.com/cache/concepts/default-cache-behavior/). Behaviour depends on content encoding. | Compress chunks inside the pack. Do not also encode the pack. |
| Largest cached file | [512 MB on Cloudflare Free, Pro and Business](https://developers.cloudflare.com/cache/concepts/default-cache-behavior/) | Keep packs far smaller |
| wasm compression at the edge | Cloudflare [compresses `application/wasm`](https://developers.cloudflare.com/speed/optimization/content/compression/) | Set the right content type |

**Judgement on packing:**

- Many tiny files slow loading. CrazyGames [caps games at 1,500 files](https://docs.crazygames.com/requirements/technical/).
- One huge file updates badly.
- Aim for packs of roughly 1-8 MB, grouped by world area and detail level. Test the size.
- Name every file by its content hash and cache it for ever. Only a small manifest changes.
- Stream coarse detail first. Never block the frame on a load.

### Storage

| Browser | Limit per site | Eviction |
|---|---|---|
| Chrome | [60% of disk](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria) | When space is low |
| Firefox | [10% of disk or 10 GiB, whichever is smaller](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria) | When space is low |
| Safari | [60% of disk](https://webkit.org/blog/14403/updates-to-storage-policy/) | Also after [7 days of browser use without a visit](https://webkit.org/tracking-prevention/) |

- Home-screen web apps are [exempt from Safari's 7-day rule](https://webkit.org/tracking-prevention/).
- Treat all local data as a cache. Never keep the only copy of anything there.
- Use OPFS (a private file system for the site) for packs. Use the HTTP cache for code. **Judgement.**
- A service worker is optional. Add one only for offline use or install.

### Size and time targets

| Source | Figure |
|---|---|
| [Poki engine guide](https://developers.poki.com/guide/web-game-engines) | 5 MB initial, 8 MB total |
| [Poki requirements](https://sdk.poki.com/new-requirements) | Players tend to leave after 10 seconds |
| [Poki engineer, June 2026](https://poki.com/blog/building-web-browser-games-2026) | Each extra MB loses "a couple percent of players" |
| [Cannon Clash](https://poki.com/blog/how-we-made-cannon-clash-load-fast-and-boosted-conversion) | 2.4 MB, 76 requests, 81% of visitors started playing |
| [CrazyGames](https://docs.crazygames.com/requirements/technical/) | 50 MB initial at most, 20 MB for the mobile home page |
| [CrazyGames, externally hosted](https://docs.crazygames.com/requirements/technical/) | Playable within 20 seconds |

**Proposed budget (judgement):**

| Stage | Budget, compressed |
|---|---|
| Code to first frame | 1.5 MB |
| Everything to playable | 8 MB target, 15 MB limit |
| Time to playable at 20 Mbps | Under 10 seconds |
| After that | Stream without limit, in the background |

At 20 Mbps, 8 MB takes about 3.2 seconds and 15 MB about 6 seconds.

---

## 7. TypeScript tooling (question D)

| Tool | State | Verdict |
|---|---|---|
| TypeScript | [7.0, the native compiler, stable since July 2026](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/). It has no plugin API yet; one is due in 7.1. | Use for type checking |
| WebGPU types | [Built in from TypeScript 6.0.4](https://github.com/gpuweb/types/blob/main/README.md) | No extra package needed |
| Vite 8 | [Stable since March 2026, built on Rolldown](https://vite.dev/blog/announcing-vite8) | Use for dev server and builds |
| Rolldown | [1.5.0](https://registry.npmjs.org/rolldown) | Comes with Vite. Works alone too. |
| esbuild | [0.28.2, August 2026](https://registry.npmjs.org/esbuild) | Good fallback. Still below 1.0. |
| Node running `.ts` files | [Stable in 24.12 and 25.2](https://nodejs.org/api/typescript.html) | Use for build scripts |
| Bun | [Has its own bundler](https://bun.sh/docs/bundler) | Not needed |
| Deno | Not researched | **Unverified** |

Advice:

- Turn on `erasableSyntaxOnly` and use plain modules. Then any of these tools can replace another.
- Generate TypeScript types for protocol messages and GPU structs from Rust. Do not write them twice.

---

## 8. Experiments that would settle the open points

Run 1, 2 and 5 first. They decide the shape.

| # | Question | Build | Measure | Decision rule |
|---|---|---|---|---|
| 1 | TypeScript or Rust renderer? | One scene, built twice: 10,000 objects, GPU culling, shadows, 500 draws, 30 compute passes. One in TypeScript, one in Rust with wgpu. | CPU frame time (median and 99th percentile), compressed size, URL to first frame, edit to visible change. On a mid laptop, an iPhone and a mid Android. | Rust if it is at least 1.5 ms better at the 99th percentile. Rust if a native client is required. Otherwise TypeScript. |
| 2 | Can TypeScript avoid GC hitches? | The TypeScript build above, with cached bind groups and pooled objects, for 10 minutes of flying through a streamed world | GC pauses from a Chrome trace; frames over budget | Pass if no pause exceeds 4 ms on the phone. If it fails, move scene data into wasm memory and repeat. If it still fails, pick Rust. |
| 3 | Are wasm threads worth nightly Rust? | Decode 200 MB of meshes and textures two ways: separate workers with private memory, and shared wasm memory | Total time, main-thread stalls | Shared memory only if at least 25% faster |
| 4 | Render in a worker? | The same scene on the main thread and in a worker, with a busy UI | Frame time spread; input-to-screen delay with a high-speed camera | Worker if the 99th percentile improves and median delay grows by less than 2 ms |
| 5 | Does prediction match the server? | One movement crate. Replay one million recorded inputs on the native server, and in Chrome, Firefox and Safari. | A state hash per tick | Identical: rely on it. Different: use tolerances and correction, which we need anyway. |
| 6 | Which texture route? | The same 200 textures as UASTC, XUBC7, and BC7/ASTC with zstd | Size, decode time on a phone, visual error | Smallest that decodes under 5 ms per 1024-pixel tile |
| 7 | Phone memory limit? | A page that allocates GPU and wasm memory in steps | Size at which the tab dies, by device | Sets the mobile budget |

Experiment 1 needs the most work. Keep it to the render core with no game code.

---

## 9. Recommendation

**Build shape 2, mixed.**

1. **TypeScript** for boot, streaming queue, input, UI and all WebGPU calls. No framework.
2. **Rust wasm modules**, each small and loaded when needed:
   - `predict`: shared movement and collision. Budget 200 KB compressed.
   - `codec`: meshopt, zstd, texture transcoding. Runs in job workers.
   - `anim` and `cull`: only if profiling asks for them.
3. **One Rust workspace** for the server and those modules. Rust definitions generate the TypeScript types.
4. **GPU-driven rendering** and render bundles, so the number of CPU calls stays low.
5. **Stable Rust first.** Give each worker private wasm memory. Adopt shared memory only if experiment 3 earns it.
6. **Send isolation headers from day one**, but keep the engine working without shared memory.
7. **WebGPU only at first.** Accept the lost reach, and revisit compatibility mode later.
8. **No pixel streaming** in the engine design.

**Why this over shape 1**

- The speed difference at the WebGPU boundary is small.
- TypeScript reloads faster, debugs better and loads in pieces.
- Prediction sharing works equally well in both.
- It matches the owner's description: a streaming JavaScript layer with a Rust server.

**What would change my mind**

- You want a native client, or server-side rendering with the same renderer.
- Experiment 2 fails after a serious attempt.
- Experiment 1 shows a clear Rust win on phones.

**What we give up**

- Two languages on the client, and a boundary to maintain.
- No native renderer build, so no native GPU debuggers.
- GC discipline becomes a permanent rule in render code.

### Main risks

| Risk | Guard |
|---|---|
| GC hitches | Experiment 2; a CI test that fails on per-frame allocation |
| WebGPU missing for up to a third of casual players | Clear message page; compatibility mode later |
| iOS memory kills the tab | Experiment 7; strict budgets |
| Safari clears the cache | Fast cold start; no important local data |
| Isolation headers block portals or ads | Fallback without shared memory |
| Wasm modules grow | Size limits in CI |
| The Rust and TypeScript boundary spreads | Few, coarse calls; generated types |

---

## What I could not verify

- Frame rates, GC pauses and first-call compile hitches for real WebGPU games. No public figures found.
- Compile time on phones.
- Input-to-screen delay for worker rendering, or for cloud gaming in 2025-2026.
- iOS memory limits. No official figure found.
- Whether Rust debugging works well with Chrome's DWARF extension.
- Whether Subsecond works with wasm threads.
- Download size of Unreal 5.9 web builds.
- Why individual .io games chose their engines.
- HYTOPIA's renderer.
- Neural texture formats, and Deno.
- Unity 6.6's WebGPU status from Unity itself. I have only a secondary report.

## Appendix 1: what I measured here

Machine: Intel i7-10700K, Linux under WSL2. Chrome 159.0.8154.58, headless. Rust 1.100.1, wgpu 31.0.1, wasm-bindgen 0.2.130.

**WebGPU call test**

- 10,000 draws into a 4x4 pixel target. Each draw made three calls: `setBindGroup` with an offset, `setVertexBuffer`, `drawIndexed`.
- 45 samples per run after warm-up, with several runs per method. Tables show the range of run medians and run minimums from the final session.
- An earlier session, before wgpu was added, had noisier medians: up to 3.2 ms for JavaScript and 4.6 ms for `externref`. The best times were in line with the table.
- The GPU was software (SwiftShader). The test times command recording on the CPU only.
- It does not measure GPU time, frame pacing, GC, phones, Firefox or Safari.
- JavaScript slowed slightly once wgpu had run on the same page.

**File sizes**

- Taken from public npm packages. Compressed with Node's Brotli at its default top quality.

**Compile test**

- `WebAssembly.compile` on files already in memory, five runs each. Rerun took 284-348 ms, Rive 17-28 ms, wgpu about 1 ms.

**Movement module**

- One body, one height field, 256 spheres, 200,000 steps after warm-up. A stand-in, not real game code.

The test code was throwaway and is not in this repository. Experiment 1 should replace it.
