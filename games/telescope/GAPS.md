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

- [x] **7. Interactive House & Backyard Immersion Parity (DONE — Wave 12)**
  - **Gap**: Original `telescope-simulator` had interactive living details that made the house feel magical and worth exploring:
    - **Sittable Furniture & Observing Chair** (`E` to sit on the Denver observing chair on the patio, sofa, armchair, kitchen stools, or lie on the bedroom bed looking up at **glow-in-the-dark ceiling stars**!).
    - **Drawable Curtains** in living room, bedroom, and den (blocking indoor white light spill out into the yard by 85% when closed — a real backyard astronomer trick!).
    - **Kitchen Fridge Door** (opening spills bright cool-white fridge light into the kitchen & shows handwritten astronomy fridge notes/magnets!), **Bathroom Rubber Duck** (spring-damped squash & synthesized squeak!), **Wandering Backyard Garden Gnome** (quietly relocates to new yard spots only when unseen for `>= 45 s` and `>= 3.5 m` away!), and **Occasional Neighbor Motion-Sensor Floodlight** (briefly flashes on for 7 s with a click & glare, temporarily degrading dark adaptation!).
    - **Binoculars** on the living room coffee table (`E` to pick up / pocket, `B` to raise/lower upright `10×50` wide-field `6.5°` sky view with twin circular field stop!).

- [x] **8. Full Mechanic-Simulator Immersion Polish (DONE — Waves 12–13)**
  - **Implemented**:
    - **3 Physical Rear Primary Mirror Collimation Knobs (`workshop.pack::collim_knob`)** wired live on the rear cell of `Big Tub 8` (`0°, 120°, 240°`, individually raycastable & cyan-highlighted; `E` CW / `X` CCW by `1/8` turn with tactile ratchet clicks, live 3D spin/thread motion, and direct 120°-vector primary mirror collimation!).
    - **Physical 90° Star Diagonal (`workshop.pack::star_diagonal`)** mountable on `Larkspur 80`, `Burrow 127`, and `Meridian 8`, accurately distinguishing upright mirror-flipped views (`diagonal = true`) from straight-through 180° inverted views (`diagonal = false`)!

---

## P2 — Core Game Expansion (Workbench Repair Shop, Full Gear Catalogue & Sites)

- [x] **9. Shed Workbench Repair, Disassembly & Laser Collimation Loop (DONE — Wave 13)**
  - Exported & registered `repair_sim::WorkshopState` with 8 curated customer repair tickets, 3 rear mirror-cell retaining bolts, primary mirror removal/cleaning/clip-pinch relief, focuser/worm/finder servicing, physical `workshop.pack::laser_collimator` on the shed workbench & inside the bench tube focuser, dedicated `VIEW_WORKBENCH` with live SVG primary center donut + 45° bullseye target readout driven by 120° 3-screw/3-knob steering, patio night star-test verification, next-day credit payouts, and two-tree Workshop & Observatory Gear shop in the Field Guide `Shop` tab.

- [x] **10. Expanded Bespoke Gear Catalogue (DONE — Wave 13)**
  - Loaded `burrow.pack`, `observatory_gear.pack`, and `workshop.pack` live with full physical `GearItem`s and optical specs for **Burrow 127** (127 mm f/11.8 Mak-Cass, `1500 mm` FL), **Meridian 8** (203 mm f/10 SCT, `2032 mm` FL), **Alt-Az Tripod Head** (mounts on tripod top `(0, 0.920, 0)` with Vixen saddle `(0, 0.200, 0)`), **`40 mm`, `20 mm`, `13 mm`, `6 mm` Eyepieces** (true magnification, AFOV & exit-pupil scaling across all 4 tubes), **90° Star Diagonal**, and **Cooled CMOS/IR Camera**.

- [x] **11. Astrophotography, Infrared / Narrowband Cameras & Multi-Site Observatory (DONE — Wave 13)**
  - Exported & registered `astro_cam::ObservatoryProgress` with `VIEW_CAMERA` astronomer-red Cooled CMOS/IR Live-Stack Console (`+6°C → -10°C` TEC cooler ramp cutting dark current `8×`, `RGB / H-α 656 nm / O-III 501 nm / Near-IR 850 nm` live spectral rendering & seeing improvement, `2s / 5s / 15s / 30s` live-stacking SNR & `Bronze / Silver / Gold / APOD` grading), 4 dark-sky sites (`BackyardPatio` Bortle 4 → `FoothillsOverlook` Bortle 3 → `HighDesertMesa` Bortle 1 → `MountainObservatory` Bortle 1 Domed `0.65″` seeing) wired directly into `SkyState` & `optics_sim`, and all 8 auto-evaluating Astronomy Club quests in the Field Guide `Club` tab.
