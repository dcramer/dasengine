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

## Wave 5 — Core Craft & Tactile Mastery (Done on `main` @ `a50ed048`)
- [x] **5A & 5.5B — First-Person Hands, Curled Grips & Extended Sleeves** (`arms.pack`, `hands.py`, `grips.rs`, `gear.rs`): curled grips for finder, eyepieces, Barlow, Bahtinov rim, dust cap, Dobsonian, Tripod & EQ head; 0 mm mesh transfer jumps; 180 ms smooth arm raise/lower; 24 mm shoulder clearance across all pitches
- [x] **5B & 5.5C — Extensible Modular Shed, Hand-Drawn Whiteboard & Multi-Wall Art** (`yard_models.py`, `yard.pack`): hand-drawn dry-erase marker strokes, single Polaris chart + lunar map + Messier list + optics diagram + pegboard, marked floor bays, 4 tube cradles, 18 visible recessed accessory pockets
- [x] **5C & 5.5D — Hands-On Grab & Rough-Aim (`VIEW_GRAB`), Direct Part Observing, Crouch (`C`) & Inspect Zoom**
- [x] **5D & 5F — Tactile Equatorial Setup (`eq_sim.rs`)**: tripod bubble level, sliding 5 kg counterweight torque & unlocked gravity flop, RA/Dec lock clutches, polar scope
- [x] **5G — Bespoke Blender Mid-Century House Furniture** (`house_furniture.py`, `house_props.pack`): all 8 furniture sets modeled directly in Blender with shared scanned walnut/oak/linen/brass PBR maps, 0 overlaps, 0.013 mm support accuracy
- [x] **5.5A — Engine Fresnel `pow(-eps, 5)` NaN Fix** (`crates/render/src/shaders/light.wgsl`): eliminated 99.91% headlamp speckle corruption on RTX 5090 Chrome (Visual Critic #6: **SHIP — 8.5/10**)

## Wave 6 — Tactile HUD, Start Menu, Engine Pause-on-Disconnect & Full Mirror Character (Done on `main` @ `40d28619`)
- [x] **Engine `Rules::PAUSE_WHEN_EMPTY`** (`crates/server` + `games/rooms` + `games/telescope`): pauses idle worlds cleanly with 0 wasted ticks, preserves multiplayer, planted fault `empty_world_keeps_ticking` verified caught
- [x] **HUD Overhaul, Start Menu (`#title`) & Physical Two-Page Graph-Paper Field Guide Notebook** (`page.html`, `client/src/lib.rs`): warm cream ↔ red-shift `<kbd>` prompts, hot aiming dot, stacked `#corner` legend, 4-tab graph-paper notebook (`Sky`, `Gear`, `Nights`, `Keys`), Saturn SVG favicon, `Restart World`
- [x] **Full Animated Rocketbox Character (`body.pack`)** in bathroom/bedroom mirrors, shadows & multiplayer (`hidden: true, casts: true`) + gentle upright `Q` ground-mount set-down

## Wave 7 — Beyond-Parity Physics, Optics, Living Sky & Field Accessories (Done on `main`)
- [x] **7A & 7G — Living Sky, Zoom-In Magnitudes, Double Stars & Nebulosity** (`sky_events.rs`, `catalogue.rs`): verified mag progression (`Eye 6.14 → Finder 10.03 → 32 mm 13.34 → 9 mm 14.04 → Barlow 14.16`), 7 resolved visual/orbital double stars, UHC (`2.6×` emission boost) & ND25 Moon (`0.25×`) filter optics, airmass seeing & collimation coma, **ISS pass & resolved H-wing Lunar Transit**, **Oct 21–22 Orionid meteors**, **4 LEO satellites**, distant aircraft strobes, and **Comet C/2020 M3 (ATLAS)**
- [x] **7B — Live Guided Lesson Checklists** (`lessons.rs`): 8-step Dobsonian & 8-step Equatorial real-world checklists with automatic crimson `✓` stamps on the Field Guide Left Page
- [x] **7C & 7F — Beyond-Parity Observatory Physics (`optics_sim.rs`)**: multi-stage rough (`42°/9°`) + fine polar alignment with **real 3D Polaris** in the polar scope (zero fake CSS dot), 4 physical under-mount lock screws + loose-screw slip, 2-axis RA counterweight + DEC dovetail slide balance, tripod leg clash guard & walk bump, `R+WASD` finder alignment & Newtonian mirror collimation, thermal mirror cooldown & dew haze, GoTo `8°/s` slew (`G`), New Moon dark-sky toggle
- [x] **7D — Bespoke Machined Field Accessories (`accessories.pack`, 0 overlaps)**: Red-Dot finder, Moon ND25 filter, UHC Nebula filter, GoTo hand controller, and handheld Red LED flashlight (`F`)
- [x] **7E & 7F — Mirror Character Polish, Raised 3D Watch Arm (`V`) & Critic #7 Fixes**: crisp mirror hands & synced carry pose, firm Tripod/EQ carry grips, `Gear::set_watch_raised` lifting the left wristwatch arm on `V`, `Restart World` packed wire fix, non-overlapping `#top-hud` vertical stack, high-contrast red notebook, sticky `Keys` footer

## Wave 8 — Deep Realism, Human Scale, Articulated EQ & Physical Gear (Done on `main` @ `129beb9d1`)
- [x] **Optical signatures** (`catalogue.rs`): 4-vane Newtonian spider diffraction spikes (Big Tub 8 only), f/7.5 achromat violet secondary fringe (Larkspur 80 only), low-altitude atmospheric dispersion, M45 Pleiades dark-sky Merope/Maia sapphire reflection nebulosity & striated dust lanes, open-center Telrad `0.5°/2°/4°` finder reticle
- [x] **Bespoke patio observing kit** (`patio_props.pack`, Blender 5.2.6, 0 overlaps): Denver wooden observing chair, folding camp chart table (open Pocket Sky Atlas, stainless thermos & lid, glowing red chart lamp, aluminum eyepiece case), cedar deck planters, `6°C / 68% RH` weather post, porch moths & dusk fireflies
- [x] **Door-coupled spatial acoustics & rich observing logbook** (`audio.rs`, `logbook.rs`): back/shed door ambience muffling, spatialized GoTo stepper-motor hum, screw/bolt/filter/watch/clash micro-sounds, structured per-target `ObservingLog`, physical `28 mm` focuser drawtube travel, auto-fading micro-vernier focus strip, dark-room switch pilots
- [x] **Human scale (`1.54 m` eyes / `66°` FOV), 100% physical shed accessories (read-only Field Guide), articulated 3-part EQ mount sag (`eq_head` + `eq_ra` + `eq_saddle`) & 6× Earth rotation / rock-steady EQ tracking**

## Wave 9 — Vivid Magnified Sky & Mechanic-Simulator Individual Fasteners (In Progress)
- [x] **9A — Vivid logarithmic star size hierarchy, genuinely resolved calm-seeing Airy rings, M42 Trapezium quartet, Saturn's 4 moons (`Titan`, `Rhea`, `Dione`, `Tethys`), Galilean spectral colors & M57 central star** (`catalogue.rs`)
- [x] **9B & 9C — Individual machined 3D fasteners (`fasteners.pack`) & targeting/spin physics (`fasteners.rs`)**: 4 EQ pier bolts, 2 gold Vixen saddle knobs, RA/DEC clutch levers, CW shaft lock knob, brass focuser screws
- [ ] **9D — Live fastener integration, glass-smooth sub-frame sky/tracking interpolation & universal Right-Click inspect zoom (`22°`)**

## Wave 10+ — Future Expansion (Workbench Repair & Collimation, 33-Model Catalogue, Astrophotography, Quests & Observatory)
- [ ] **Workbench Telescope Repair, Disassembly & Laser Collimation**: place tubes/mounts on the shed workbench, unscrew primary/secondary mirror cells bolt-by-bolt, clean/replace optics, insert a physical **1.25″ Laser Collimator** into the focuser and align primary & secondary mirrors live on the bench, service focusers & EQ worm gears
- [ ] Remaining telescopes/mounts from the 33-model library, **infrared / narrowband / cooled CMOS astrophotography cameras**, adaptive-optics/futuristic rigs
- [ ] Starter scope → astronomy club quests → daytime jobs / gear shop economy → dark-sky sites & **domed observatory access**

## Next Up — Hardware Expansion & Digital Observing
- [x] **Standard Multi-Weight Counterweight Kit & Mount Payload Ratings**: `Cloud-Watcher EQ5` (`7.5 kg` rated) + `1.5 kg`, `2.5 kg`, and `5 kg × 2` counterweight discs, `Cloud-Watcher AZ5` (`6.5 kg`), `Borealis` Dobsonian (`12.0 kg`), and `ZKO HM5` (`13.5 kg`) payload ratings so `Wilson Optics Larkspur 80`, `Cloud-Watcher Burrow 127`, and `Solestron Meridian 8″` balance accurately
- [x] **Expanded Mount Roster & Strain-Wave Harmonic Equatorial Mount**: `Cloud-Watcher AZ5` Alt-Az, `Cloud-Watcher EQ5` GEM, and compact high-payload **`ZKO HM5` Harmonic Mount** (`13.5 kg` zero-counterweight harmonic drive with crisp `24°/s` electronic GoTo slewing)
- [x] **In-Universe Parody Brand Bible Rollout (Wave 20C)**: unified hyphen-free manufacturer names across `GAME_DESIGN.md`, `ROADMAP.md`, `shared/`, `client/`, and Field Guide (`ZKO`, `Solestron`, `Cloud-Watcher`, `Wilson Optics`, `Borealis`, `TeleVew`, `OptoWide`), exact `-0.00 N·m` / `-0.0` rounding guard, and persistent short-input latching across 60 Hz frames vs 20 Hz ticks
- [ ] **Observing iPad (`ZKOAir` Advanced Digital Field Guide) & Future `ZKO SkySeer 50` Smart Scope**: dedicated tablet hub for `ZKI533` astrophotography, live stacking, plate-solving, and controlling the **`ZKO SkySeer 50`** smart scope, while preserving the tactile paper Field Guide for classic visual observing
