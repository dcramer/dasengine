# Telescope Simulator — Master Gap Audit & Completion Tracker

Brutally honest gap inventory comparing the current live `dasengine` build (`056514a72`) against **original `telescope-simulator` parity**, **real-world amateur astronomy realism**, and our **Car-Mechanic-Simulator repair & observatory vision**.

---

## P0 — Core Usability & Broken Loops (Fix First!)

- [x] **1. Real 3-Stage Polar Alignment Workflow (DONE — Wave 10)**
  - **Gap**: Currently `PART_EQ_HEAD` spawns `42°` off North and `9°` off latitude, forcing players to blindly fish inside a `6°` polar scope where Polaris isn't even in view.
  - **Fix**:
    - Physical brushed-brass **Pocket Magnetic Compass** (`compass` + live glowing `compass_needle` in `accessories.pack`, shed bench pickup `E`, hand toggle `K`, auto-raised in `VIEW_EQ_AIM`) + Watch compass (`V`).
    - **Stage 1 (`VIEW_EQ_AIM` — Rough North)**: Aim at EQ azimuth base (`E`) to stand behind the mount looking north over the polar housing with live brass compass, swinging the whole EQ head (`A/D`, `Shift` fine) toward True North (`000°`) with real Polaris visible overhead.
    - **Stage 2 (`VIEW_EQ_TILT` — Set Latitude)**: Split `eq_head` at `PIVOT` into stationary pier base + pitching **`eq_cradle`** with crisp engraved `0°–70°` latitude scale & red pointer needle. Aim at side latitude scale (`E`) and crank `W/S` to physically pitch the entire 3D mount (`eq_cradle` + `eq_ra` + `eq_saddle` + `cw5` + `larkspur80` + fasteners) from `31°` → Boulder's `40.0°`.
    - **Stage 3 (`VIEW_EQ_POLAR` — Fine Polar Scope)**: Aim at rear polar finder (`E`) — Polaris is now inside the reticle — and fine-tune with realistic `±14°` azimuth tangent bolt stops (`WASD`, `Shift` micro) to center real 3D Polaris in the calibrated `0.74°` ring.

- [x] **2. High-Power Dobsonian 4-Frame Drift Cadence (`30–33%` velocity CV, lag-4 = `0.93`)**
  - **Gap**: Critic #13 measured rock-steady locked EQ tracking (`0.97–0.98 px` peak-to-peak at 133×), but Dobsonian 6× drift at `133×` / `267×` still exhibits a periodic 4-frame velocity hitch (`lag-4 = 0.93`) even with the centered PLL.
  - **Fix**: Diagnose the exact 4-frame cadence source (`show()` vs `camera()` `dt` / `self.before`, `das_render` 4-frame temporal/Halton jitter on moving puffs in static-camera optics, or `f32` precision in `lights.elapsed` / `SkyState::at`) and achieve `< 5%` step-size CV at `267×`.

---

## P1 — Core Mechanics, Optics & Tactile Parity Gaps

- [x] **3. Interactive Optical Finder & Alignment on Both Telescopes (DONE — Wave 11)**
  - **Gap**: `Larkspur 80` currently has no finder shoe (`Finder Align: N/A`) and `Red-Dot` finder (`red_dot` in `accessories.pack`) is still static on the shed bench rather than a mountable 1× reflex sight (`34°` FOV, adjustable red-dot brightness via scroll wheel).
  - **Fix**: Make `Red-Dot` (`PART_RED_DOT`) a full physical `GearItem` mountable on BOTH `Big Tub 8` and `Larkspur 80` (with real 1× reflex view + scroll brightness), and add a finder dovetail shoe to `Larkspur 80` so players can mount either `8×50` or `Red-Dot`!

- [x] **4. Physical GoTo Hand Controller Interface (`VIEW_PAD` + 1-Star / 2-Star Alignment) (DONE — Wave 11)**
  - **Gap**: Currently pressing `G` slews directly to the Field Guide target without needing real GoTo star alignment, and the plugged-in hand controller doesn't have an interactive backlit LCD keypad view (`pad.ts` in `telescope-ref`).
  - **Fix**: Aiming at the plugged-in GoTo hand controller (`E`) or pressing `G` brings up a crisp red-backlit **Hand Controller LCD** (matching the physical `hand_pad` buttons) requiring a quick **1-Star / 2-Star Alignment** on bright stars (e.g. Vega, Capella, Altair) before GoTo slews accurately to all 36+ targets — with meridian-flip prompts when a tripod leg blocks the slew!

- [x] **5. Realistic Close-Double & Deep-Sky Visual Fidelity (DONE — Wave 11)**
  - **Gap (Critic #12 / #13)**:
    - `ε Lyrae` (`2.29″`) uses an artificial `2.55 px` minimum separation floor at `133×` (so doubling magnification `133× → 267×` doesn't double pixel gap).
    - `M42 Trapezium` stars A & B blend at `37.5×` (acceptable at low power, verify clean diamond at `133×`/`267×`).
    - `M57 Ring Nebula` (`52/53/54` with UHC) still renders predominantly grey rather than delicate emerald-teal `[O III]`.
    - `Jupiter`'s Galilean moons (`Europa` vs `Callisto`) could have clearer color/brightness differentiation, plus real **Jovian moon shadow transits** on Jupiter's cloud bands!
    - `M45 Merope` dust streaks look slightly mechanically parallel — add organic wispy variation.

- [x] **6. Additional Nights, Seasons & Real Tonight Sky (DONE — Wave 11)**
  - **Gap**: Currently only **Oct 21, 2020 (Half Moon)** and **New Moon Dark Sky** exist on the `Nights` tab. Original `telescope-simulator` had 4 seasonal showcase nights (**Autumn: Moon & Planets**, **Winter: Jupiter & Orion**, **Spring: Galaxies**, **Summer: Milky Way**), **Full / Half / No Moon** selector, and **Real Tonight** (`Date.now()`).
  - **Fix**: Wire seasonal night presets + Moon phase choice (`No Moon / Half Moon / Full Moon`) + live real-world date/time option into `SkyState` and the Field Guide `Nights` tab!

- [ ] **7. Interactive House & Backyard Immersion Parity (Easter Eggs & Lived-In World)**
  - **Gap**: Original `telescope-simulator` had interactive living details that made the house feel magical and worth exploring:
    - **Sittable Furniture & Observing Chair** (`E` to sit on the Denver observing chair on the patio, sofa, armchair, kitchen stools, or lie on the bedroom bed looking up at **glow-in-the-dark ceiling stars**!).
    - **Drawable Curtains** in living room, bedroom, and den (blocking indoor white light spill out into the yard when closed — a real backyard astronomer trick!).
    - **Kitchen Fridge Door** (opening spills bright cool-white fridge light into the kitchen & shows astronomy fridge notes/magnets!), **Bathroom Rubber Duck** (squeaks & squashes!), **Wandering Backyard Garden Gnome** (quietly relocates to new yard spots when you aren't looking!), and **Occasional Neighbor Motion-Sensor Floodlight** (briefly flashes on for 7 s with a click, ruining dark adaptation unless you wait it out!).
    - **Binoculars** on the living room coffee table (pick up & look through 10×50 wide-field binoculars!).

- [ ] **8. Full Mechanic-Simulator Immersion Polish**
  - **Gap**: Wave 9 added 11 individual 3D fasteners (`pier_bolt` ×4, `saddle_knob` ×2, `clutch_knob` ×2, `cw_knob`, `focuser_screw` ×2). Still missing:
    - **Hold-to-turn tactile option + animated 3D altitude/azimuth tangent knobs** physically spinning during `VIEW_EQ_AIM`, `VIEW_EQ_TILT`, and `VIEW_EQ_POLAR`.
    - **Eyepiece diagonal (`90° star diagonal`)** as a separate physical part required on refractors/SCTs (explaining mirror-flipped vs inverted views!).
    - **3 Physical Rear Primary Mirror Collimation Knobs & Locking Screws** on `Big Tub 8` (targetable right on the back of the Dobsonian tube instead of only `R+WASD` inside the eyepiece!).
    - **Smooth Headed Chrome Pointer-Lock & 60 FPS Pacing**: Verify headed Windows Chrome pointer-lock fallback (no `pointerlockerror` retries) and check why RTX 5090 headless Chrome paced at `55.3 FPS` vs `60.0 FPS`.

---

## P2 — Core Game Expansion (Workbench Repair Shop, Full Gear Catalogue & Sites)

- [ ] **9. Shed Workbench Repair, Disassembly & Laser Collimation Loop (Core Economy)**
  - Customer drop-off repair orders with realistic optical/mechanical faults (knocked-out collimation, pinched/dusty primary mirror, sticky focuser tension, EQ worm backlash, broken finder crosshair).
  - Place tubes/mounts onto the **shed workbench cradle**, unscrew primary/secondary mirror cells bolt-by-bolt, clean/replace optics, insert a **physical 1.25″ Laser Collimator** into the focuser and live-align secondary & primary mirrors to the 45° bullseye target, then **star-test on the patio at night** to verify & get paid the next day!
  - Two upgrade trees: **Workshop & Diagnostic Tools** + **Personal Observatory Gear**.

- [ ] **10. Expanded Bespoke Gear Catalogue (Remaining Archetypes)**
  - Telescopes: **Burrow 127** (Maksutov-Cassegrain planetary), **Heron 150** (6″ Newtonian on EQ), **Meridian 8** (8″ SCT), **Meridian 14** (14″ heavy SCT).
  - Mounts: **Alt-Az Tripod Head**, **Heavy EQ Mount** + **10 kg Counterweights** (`×3`).
  - Eyepieces & Accessories: `40 mm` wide-field, `20 mm`, `13 mm` ultra-wide, `6 mm` planetary, **Bullseye Finder**, **90° Star Diagonal**, **Solar Safety Filter**.

- [ ] **11. Astrophotography, Infrared / Narrowband Cameras & Multi-Site Observatory**
  - Cooled CMOS cameras, live guiding & stacking, **infrared / H-alpha / OIII narrowband imaging** revealing dusty nebulae and faint galaxies, futuristic/adaptive-optics rigs.
  - Astronomy club quest chains, dark-sky mountain/desert travel sites, and **domed observatory access**.
