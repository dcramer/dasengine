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

## Wave 3 — Key Tactile Mechanics & Second Setup (Focused Sandbox Depth)
Focus deeply on proving out the core hands-on components on a couple of key setups first (Big Tub 8 Dobsonian + one equatorial tripod setup with 2–3 eyepieces/finders) before scaling to all 33 models:
- [ ] Core Rust physics & Field Guide modules (`specs.rs`, `rig_sim.rs`, `lessons.rs`, `guide.rs` — already in progress with Neon 3A & 3B).
- [ ] Free pickup/drop (`Q`), reverse-order disassembly, carry rules (two-hand heavy vs one-hand small), crouch (`C`), right-click inspect zoom.
- [ ] Real focusing (scroll wheel coarse/fine, defocus star rings, Bahtinov mask 3-spike diffraction) & eyepiece/finder swapping (e.g., 32 mm + 9 mm eyepieces, 8×50 + Red Dot finder).
- [ ] One full equatorial setup (Tripod + EQ head + counterweights + tube) with bubble level, 4 hand lock screws, torque/balance & flops, polar scope & alignment, watch/compass, headlamp & red flashlight.

## Wave 4 — Walkable House Interior, Deep-Sky Objects & Field Guide UI
- [ ] Walkable 5-room house interior (`kitchen.glb`, `bath.glb`, scanned furniture/props) with working light switches coupled to `night_light` & dark adaptation, blinds/curtains, doors, and interactive toys/secrets.
- [ ] Deep-sky atlas (calibrated Messier/NGC nebula & galaxy maps + Gaia faint fields) and in-game Field Guide (`Tab`) + logbook.

## Wave 5 — Full Catalogue, Club Quests, Economy & Multiple Sites
- [ ] Remaining telescopes/mounts/accessories from the 33-model library, electronic/smart telescopes, astrophotography, starter scope → astronomy club quests → daytime jobs / gear shop economy, and multiple observing locations.
