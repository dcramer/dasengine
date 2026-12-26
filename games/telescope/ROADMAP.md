# Telescope Simulator — Dasengine Parity & Polish Roadmap

Living coordinator tracker comparing `games/telescope` against the original `telescope-simulator` reference (`ba17116`), the remodelled 33-piece Blender gear library (`fa67487` / `c6be09c`), and the 134-clip underhand hand rig (`89e5399` / `65e3440`).

Every wave is built by parallel Astra (`gpt-6.3-astra`) subthreads, independently reviewed, verified in Chrome at `1728×1050 DPR 2`, pushed directly to `main`, and reloaded live on Tailscale (`:7444`).

## Wave 1 — Foundation & First-Observation Polish (Done on `main` @ `c498a11`)
- [x] Shared sky/optics projection (`1×` / `8×50` / `32 mm` Plössl verified at `1728×1050 DPR 2`)
- [x] Engine `PuffKind::Point` + stationary camera-cut history/jitter/exposure reset (preserving live specks)
- [x] Spatial 3D-cell star indexing (99.1% fewer Plössl candidates) & `Optic::limit` pupil bounds
- [x] Smooth `Rig::protect` lateral sliding, azimuth-relative fitting stances, safe `Q` slew exit, minimalist HUD

## Wave 2 — Visual Fidelity, Audio, High-Detail Shed, Highlights & Real Sky (In Progress)
Directly addresses playtest feedback: realistic scanned PBR look (no cartoon procedural boxes), kill the random patio "grill", bring back the high-detail walk-in shed, real recorded audio, glowing interactive item highlights, and a vivid moving night sky.

- [ ] **2A — Engine Interactive Highlight / Rim Glow** (`crates/render` + `games/rooms` 2nd user)
  - `highlight: Vec3` on `Body` and `Item`, depth-tested Fresnel rim glow + subtle lift occluded by hands/walls, promise test, planted fault, `trust.toml` / `interface.txt` / `noticed.txt` / `docs/changes.md`.
- [ ] **2B — Real Recorded Audio Soundscape** (`telescope.clips`, `telescope.sounds`, `audio.rs`, `AUDIO_CREDITS.md`)
  - Import all real CC0/CC-BY-SA recordings (`fx.mp3` surface footsteps & foley, `crickets`, `crickets2`, `leaves`, `gusts`, `owl`, `far`, `fridge`, `room`, `tube`) via `cargo das import`.
  - Wire surface-aware footsteps, layered night ambience, and tactile handling/switch foley.
- [ ] **2C — Kill Patio Grill + Scanned PBR Yard, Patio & High-Detail Walk-In Shed** (`yard.pack`, `yard_models.py`, `yard.rs`)
  - Replace procedural `Item` boxes with scanned PBR glTF meshes (`pave`, `slab`, `deck`, `oak`, `walnut`, `roof`, `stone`, `soil`, `plaster` albedo/normal/roughness maps).
  - Clean patio (no grill box, no moonlight lawn spotlight circle); detailed walk-in shed with open hard case on workbench, 3-way off/red/white light switch + overhead white tubes + red wall strips, whiteboard (`40° N`), Polaris chart, `RED LIGHTS ONLY` poster, countdown clock, switch shelf/hook, overhead shelf + tins, metal stool (`metal_stool_02.glb`), crates, realistic fence/deck/house exterior, distant hills & radio mast.
- [ ] **2D — Dynamic Simulated Night Sky** (`sky.rs`, `catalogue.rs`, `sky.pack`, star tiles)
  - Live advancing night clock (dusk → dark → dawn, real-time sidereal rotation, refraction, live `night_light` & dark adaptation).
  - Crisp bright-star dynamic range (constellations & Polaris pop naturally without giant glowing balls), NASA Milky Way dome, toggleable constellation lines (`N`), Jupiter/Saturn+rings/Mars discs, dynamic Moon matching sky luminance, expanded full-sky Tycho-2 tile coverage.
- [ ] **2E — Integration & Playtest Pass**: Wire 2A+2B+2C+2D together (move finder/eyepiece into shed workbench case, hook up 3-way shed switch, interactive highlights, real audio, live night sky), independent review, Chrome `1728×1050 DPR 2` check, push to `main`, reload Tailscale.

## Wave 3 — Full Equipment, 134-Clip Hands, Focus & Free Handling
- [ ] Import all 33 Blender gear models (`fa67487` / `c6be09c`) and full 134-clip underhand arm rig (`89e5399` / `65e3440`) + dedicated socket-fitting poses where needed.
- [ ] Free pickup/drop (`Q`), reverse-order disassembly, carry rules (two-hand heavy vs one-hand small), crouch (`C`), right-click inspect zoom.
- [ ] Real focusing (scroll wheel coarse/fine, defocus star rings, Bahtinov mask 3-spike diffraction).
- [ ] Eyepiece & finder swapping (all 6 eyepieces, 2× Barlow, diagonal, Moon/UHC filters, Red Dot & Bullseye with scroll brightness).
- [ ] Second mount & full mechanical setup: Tripod + Alt-Az + German EQ + Heavy EQ, bubble level, 4 hand lock screws, counterweights & torque/balance physics, tube flops/knocks/collimation, polar scope & alignment, GoTo hand controller, watch/compass, headlamp, red flashlight, green laser (`T`).

## Wave 4 — Walkable House Interior, Deep-Sky Survey, Lessons & Field Guide
- [ ] Walkable 5-room house interior: import `kitchen.glb`, `bath.glb`, and all 16 furniture/prop GLBs (`sofa_02`, chairs, tables, lamps, plants, gnome, duck, moon rock, clock, books) with scanned PBR walls/floors/ceilings & full collider audit.
- [ ] Working house light switches (porch, strings, living, kitchen, den, bedroom, bathroom) coupled to `night_light` & dark adaptation, plus blinds/curtains, doors, and interactive toys/Easter eggs.
- [ ] Deep-sky atlas: all 65+ Messier/NGC nebulae & galaxies (`public/data/deep/`) + 82 Gaia faint fields + double-star orbits + meteors/satellites + Comet NEOWISE.
- [ ] Pocket Field Guide (`Tab`): all 5 guided lessons, real-time target list grouped by altitude/type, 32-target observation logbook, gear notes, and night/season/Moon selector.
