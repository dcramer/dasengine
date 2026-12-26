# Telescope Simulator — Dasengine Parity & Polish Roadmap

Living coordinator tracker comparing `games/telescope` against the original `telescope-simulator` reference (`ba17116`), the remodelled 33-piece Blender gear library (`fa67487` / `c6be09c`), and the 134-clip underhand hand rig (`89e5399` / `65e3440`).

Every wave is built by parallel Astra (`gpt-6.3-astra`) subthreads, independently reviewed, verified in Chrome at `1728×1050 DPR 2`, pushed directly to `main`, and reloaded live on Tailscale (`:7444`).

## Wave 1 — Foundation & First-Observation Polish (Done on `main` @ `c498a11`)
- [x] Shared sky/optics projection (`1×` / `8×50` / `32 mm` Plössl verified at `1728×1050 DPR 2`)
- [x] Engine `PuffKind::Point` + stationary camera-cut history/jitter/exposure reset (preserving live specks)
- [x] Spatial 3D-cell star indexing (99.1% fewer Plössl candidates) & `Optic::limit` pupil bounds
- [x] Smooth `Rig::protect` lateral sliding, azimuth-relative fitting stances, safe `Q` slew exit, minimalist HUD

## Wave 2 — Visual Fidelity, Audio, High-Detail Shed, Highlights & Real Sky (Done on `main` @ `4fb5f8f`)
- [x] **2A — Engine Interactive Highlight / Rim Glow** (`crates/render` + `games/rooms` 2nd user)
- [x] **2B — Real Recorded Audio Soundscape** (`telescope.clips`, 68 CC0/CC-BY-SA recordings, 5 surface footsteps, night ambience, foley)
- [x] **2C — Kill Patio Grill + Scanned PBR Yard, Patio & High-Detail Walk-In Shed** (`yard.pack`, open hard case, 3-way switch, stool, countdown clock)
- [x] **2D — Dynamic Simulated Night Sky** (`SkyState::at`, 1.9M Tycho-2/HYG stars, NASA Milky Way dome, 743 constellation lines, Jupiter/Saturn+rings/Mars)
- [x] **2E — End-to-End Integration** (RTX 5090 visual audit #1: 6.5/10 -> drove Wave 2.5 overhaul)

## Wave 2.5 — Environment & Sky Realism Overhaul (Done on `main` @ `189484a`)
- [x] **2.5A** — Refined grazing rim highlight & streamlined DOM sync
- [x] **2.5B** — Connected Blender trees, bushes & 90k 3D grass blades (`foliage.pack`), zero detached canopies
- [x] **2.5C** — Rebuilt house exterior, 36 cm raised cedar deck, 45 festoon bulbs, fire pit, Adirondack chairs, terracotta pots, gnome, matte stepping stones, sealed shed eaves, contoured charcoal foam & workshop props
- [x] **2.5D** — Sky occlusion behind horizon hills, earthshine Moon, Jupiter's 4 Galilean moons, deep-red pulsing mast beacon, open-centre 16 px finder reticle, carry inertia (RTX 5090 visual audit #2: 7.7/10)

## Wave 3 & 3.5 — Free-Form Physics Simulator, Walk-In House, Doors, Toys, Focus & Polish (Done on `main`)
- [x] **Engine Diagnostics & Rendering (`3A`, `3.5A`)** — Deterministic coplanar overlap (Z-fighting) check in `das_asset` / `cargo das art check`, true 2 px depth-tested screen-space silhouette outline (0.00 interior panel washout), full-scene 64-sample circular optical `Look::blur` in `crates/render` (2nd user: `games/rooms`)
- [x] **Free-Form `das_forces` Physics Gear (`3D`, `3E`)** — Shed-start Dobsonian rocker base, pick up ANY gear in ANY order, drop anywhere (`Q`) with real gravity/bounce/sleep, place base anywhere flat, reverse disassembly (`X`) & put-back (`E`), real scroll-wheel/`[ ]` focuser blurring stars + Moon + Jupiter + Saturn together, genuine `e9` 9 mm planetary eyepiece (133×) + `32 mm` Plössl (37.5×) in labelled foam wells
- [x] **Walk-In 5-Room House, Light Pollution & Easter Eggs (`3C`, `3E`)** — Spawn inside living room with all 7 house/yard lights + shed white light ON, 7 interactive hinged doors (shed, glazed back doors, bed/bath/den), unified `night_light` & 60 s dark-adaptation simulation, 7 interactive house Easter egg toys (vinyl turntable, brass bell, keys, coffee grinder, timer, biscuit tin with gnome hat, cuckoo clock), hand-drawn dry-erase whiteboard, natural moonlit lawn, airy broadleaf trees clearing all neighbour roofs, zero jamb/rug Z-fighting (RTX 5090 visual audit #4: **8.6/10**, Optics **9.3/10**, 55 FPS @ `3456×2100`)

## Wave 4 — Deep-Sky Atlas, Gaia Cache, Field Guide, Real House GLBs & Second Archetype (Done on `main` @ `fd10e0a0`)
- [x] Optional one-time cached server download of **Gaia DR4 (ESA/Gaia/DPAC) + HYG** deep star tiles (`star_cache.rs`) with bundled offline HYG+Tycho-2 fallback
- [x] In-game **Field Guide (`Tab`)** (36-target live Alt/Az logbook, red-light night mode, `+15m/+1h/+3h` time skip), **Pocket Watch (`V`)**, wearable **Headlamp (`L`)**, and **Green Laser Pointer (`T`)**
- [x] **66 calibrated Deep-Sky Objects** (`deep.pack`) + **90 Gaia faint star fields** (`gaia_fields.bin`, 194,201 stars) + Vogel-spiral bokeh blur (`lens.wgsl`)
- [x] **16 real scanned Poly Haven GLB house models** (`house_props.pack`: `kitchen.glb`, `bath.glb`, sofa, armchairs, coffee table, plants, props) + 5 framed vintage planet prints
- [x] **Removable Big Tub 8 Dust Cap**, **`2× Barlow`** (`75×`/`266×`), **Bahtinov Focus Mask** (3-spike diffraction focusing), **Equatorial Tripod + EQ Mount + 5 kg CW + Larkspur 80 mm ED Refractor** (`eq_gear.pack`)
- [x] Smooth 60 FPS doors/drops + 220 ms gear placement tweens + `1.65 m` arm's reach + strict 1-to-1 OBB highlight invariant

## Wave 5 — Core Craft & Tactile Mastery (In Progress)
- [ ] **5A — First-Person Hands & Curled Grips Overhaul** (`arms.pack`, `hands.py`, `grips.rs`): realistic curled grips for finder scope, eyepieces, Barlow, dust cap, and heavy tubes/mounts
- [ ] **5B — Extensible Modular Shed, Fine Handwritten Whiteboard & Multi-Wall Art** (`yard_models.py`, `yard.pack`): modular tube racks, marked floor mount bays, accessory/CW storage scaling to 33+ parts; fine-tip natural dry-erase whiteboard; remove duplicate Polaris chart and dress all 4 walls
- [ ] **5C — Hands-On Grab & Rough-Aim From Outside + Direct Part Observing + Crouch (`C`) & Right-Click Inspect Zoom**
- [ ] **5D — Tactile Equatorial Mechanics** (`eq_sim.rs`): tripod 2-axis bubble leveling, sliding counterweight torque & flops, RA/Dec clutches, polar-scope alignment governing sidereal drift

## Wave 6 — Realistic Sky Easter Eggs, Full Catalogue, Infrared/Futuristic Optics & Observatory Progression
- [ ] Realistic sky Easter eggs: **ISS passes & high-power lunar transits**, satellites, meteor showers (Orionids), comets, Jovian shadow transits
- [ ] Remaining scopes/mounts/filters/finders from the 33-model library, **infrared / narrowband / astrophotography cameras**, futuristic/adaptive-optics rigs
- [ ] Starter scope → astronomy club quests → daytime jobs / gear shop economy → dark-sky sites & **domed observatory access**
