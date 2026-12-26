# Telescope Simulator: Game Design

A first-person backyard astronomy simulator built on Dasengine. One small house, its backyard, a walk-in gear shed, real telescopes and mounts, and an honest night sky from dusk to dawn.

You walk through the house turning off light-polluting lamps, choose your equipment in the shed, carry it out to the paved observing pad, assemble and align it in the real mechanical order, and look through finders and eyepieces at a true sky.

## Core Principles

1. **Real steps, friendly hands.** Every step matches what a real observer does, in the real order, taking seconds rather than twenty minutes.
2. **The sky is honest.** Stars, planets, lunar phase/libration, deep-sky objects, and twilight sit where they really are for the site (`40.015° N, 105.2705° W`) and date. Every optical view (`1×`, red dot, bullseye, `8×50` finder, polar scope, every eyepiece) shares the exact physical optical axis and true angular magnification.
3. **Mistakes are physical.** Nothing pops up a "wrong" dialog. Skip counterweights and the tube flops over; brush a tripod and polar alignment shifts; leave the dust cap on and the view is black; leave porch lights on and faint stars and nebulae vanish.
4. **Realistic visual fidelity — no stylized cartoon look.** The yard, patio, shed, workbench, house, and furniture use **real scanned PBR surfaces** (albedo, normal, and roughness maps from `telescope-simulator`) and detailed Blender/glTF meshes — never Dasengine's built-in stylized procedural box materials (`PAVING`, `WOOD`, `BRICK`, `GRASS`). Lighting is readable yet genuinely nocturnal, lit by real moonlight, house lamps, and shed white/red fixtures.
5. **Natural, real audio.** Surface-specific recorded footsteps (grass, stone, concrete, wood, deck, tile, rug), real mechanical/material handling foley (metal, wood, foam, glass, clicks, latches, switches, doors), and a layered backyard night soundscape (crickets, leaves, wind gusts, distant owl/dog/car/train, indoor room tone and fridge hum).
6. **Minimal HUD + clear interactive highlights.**
   - Allowed on screen: a **crisp depth-tested interactive highlight/rim glow** on whatever usable or pickable object you aim at (occluded by your hands and walls), one clean **`Press [E] to ...`** prompt line, a tiny aiming dot, and compact key hints in the bottom-left corner.
   - Everything else lives on real in-world objects: wristwatch with compass ring, handheld compass, tripod bubble level, shed whiteboard & Polaris sketch, countdown clock over the shed door, hand controller, and pocket Field Guide.
7. **Natural first-person arms & body.** Authored underhand Blender animations with smooth transitions and character walk-to-stance positioning. Never twist or stretch joints procedurally to reach targets. Nothing clips through walls, doorways, or gear.
8. **Offline & self-contained.** Zero external runtime network calls. Every star catalogue tile, deep-sky map, planetary texture, 3D model, and audio clip ships locally with full licence credits.

## The Gameplay Loop

`House lights out` → `Choose gear in the shed` → `Carry & assemble on the patio` → `Level, balance & polar align` → `Pick target` → `Find, focus & observe` → `Log in Field Guide` → `Swap gear or try another night`

## World & Locations

### 1. The Observing Patio & Backyard (Clean — No Clutter/Grill)
- **Paved observing pad** (`4.6 m × 4.6 m`): scanned realistic flagstone paving (`pave` PBR maps), chamfered stone curb, inlaid brass north arrow pointing to true north (`-Z`). Completely clear for setting up tripods and Dobsonian bases (no random boxes or grill-like cases on the patio).
- **Yard & grounds**: realistic dark soil/lawn texture (no bright spotlight lawn pools), stepping stones connecting patio to shed and house deck, cedar perimeter fence, shrubs/bushes, surrounding treeline with low SW gap for observing, distant rolling hills, neighbour silhouettes, motion-sensor floodlight, and a distant red-lit radio mast for daytime/twilight finder alignment.

### 2. The Walk-In Gear Shed (High Detail)
All telescope equipment lives in the walk-in shed east of the patio (`x ∈ [6.0, 11.2], z ∈ [-3.2, 1.8]`):
- **Architecture**: concrete slab floor (`slab`), exposed timber stud framing & plank siding (`oak`/`deck`), hinged double doors standing open (`1.90 m` clear opening), open-rafter pitched roof (`roof` shingles), countdown clock mounted over the doorway.
- **Lighting & 3-way switch**: switch plate just inside the door cycles **Off / Red / White**. Overhead white fluorescent tubes illuminate the room brightly (hurting dark adaptation if left on); red LED strips run around the walls and workbench so you can work without spoiling night vision.
- **Workbench & storage**:
  - Long timber workbench along the east wall holding the optical tubes (resting on padded supports) and the **open hard equipment case** with custom foam cutouts for all eyepieces, Barlow, diagonal, filters, and finders.
  - Under the bench: counterweights (`5 lb` and `10 lb`).
  - Floor & crates: mounts on wooden crates (`dobBase`, `altaz`, `eq`, `heavyEq`) and tripods (`tripod`, `heavyTripod`) standing on the floor.
  - Overhead shelf with realistic astronomy workshop odds and ends (tins, boxes, collimation tools), plus a metal workshop stool.
  - Small shelf & hook beside the light switch holding the **headlamp**, **red flashlight**, **handheld compass**, and **GoTo hand controller**.
- **Wall references**:
  - **Gear notes whiteboard**: real tube weights, mount capacities, counterweight guidance, and yard latitude (`40° N`).
  - **Polaris finder chart**: generated from the real star catalogue with Polaris circled and pointer stars marked.
  - **`RED LIGHTS ONLY`** poster beside the doorway.

### 3. The House (Walkable Interior & Light Switches)
Five walkable rooms north of the raised cedar back deck: **living room, kitchen, bedroom, bathroom, and den**.
- Real scanned furniture (`sofa_02`, armchairs, coffee table, desk lamp, potted plants, books, clock, stool) and detailed Blender kitchen (`kitchen.glb`) and bathroom (`bath.glb`) fittings with working doors, drawers, taps, oven, fridge, and blinds/curtains.
- **Every room light has a physical switch** (porch lights, patio string lights, living room, kitchen, den, bedroom, bathroom). Leaving white lights on adds directly to sky brightness (`night_light`) and degrades dark adaptation.
- Interactive house toys & Easter eggs (rocket lift & musical chimes on the den workbench, cuckoo clock, record player, garden gnome, rubber duck, moon rock, glowing ceiling stars, sit in chairs).

## Equipment Catalogue (All 33 Blender Models)

### Telescopes (6)
| Name | Type | Aperture / Focal Length | Role |
|---|---|---|---|
| **Big Tub 8** | 8" Dobsonian | 203 mm / 1200 mm | Bright, simple manual nudging |
| **Larkspur 80** | 80 mm ED Refractor | 80 mm / 600 mm | Crisp, light, wide fields |
| **Heron 150** | 150 mm f/5 Newtonian | 150 mm / 750 mm | Fast wide-field reflector |
| **Burrow 127** | 127 mm Maksutov | 127 mm / 1500 mm | Compact high-power lunar & planetary |
| **Meridian 8** | 8" Schmidt-Cassegrain | 203 mm / 2032 mm | Versatile all-rounder |
| **Meridian 14** | 14" Schmidt-Cassegrain | 356 mm / 3910 mm | Heavy deep-sky light bucket (requires Heavy EQ) |

### Mounts & Tripods (6)
- **Dobsonian base** (`dobBase`, manual alt-az ground mount for Big Tub 8)
- **Standard Tripod** (`tripod`) & **Heavy Tripod** (`heavyTripod`, with real bubble level and leg trim)
- **Alt-Az Head** (`altaz`)
- **German Equatorial Mount** (`eq`, up to 14 kg payload, counterweights, polar scope, GoTo)
- **Heavy Equatorial Mount** (`heavyEq`, 3 large weights, supports Meridian 14)

### Optics, Accessories & Field Tools (21)
- **Eyepieces**: 40 mm (2", 68°), 32 mm Plössl (50°), 20 mm (68°), 13 mm (82°), 9 mm (60°), 6 mm (82°), plus **2× Barlow** and **90° Star Diagonal**.
- **Finders**: **8×50 straight-through finder** (inverted, 7° field), **Red Dot**, **Bullseye** (0.5° / 2° / 4° rings, scroll wheel brightness).
- **Filters & Focus**: **Moon filter**, **UHC nebula filter** (screw into eyepiece while holding both), **Bahtinov focus mask**.
- **Weights & Tools**: 5 lb & 10 lb counterweights, headlamp (off/red/white), red flashlight, handheld compass, GoTo hand controller, wristwatch (time + compass ring), green laser pointer (`T`).

## Sky & Optics Simulation

- **Live advancing night**: Starts at dusk, progresses through astronomical twilight to full dark and dawn (`12×` clock on foot, `6×` working at mount/tracking, `1×` hand-guiding). Selectable season/Moon nights plus live current night.
- **Unified brightness model (`night_light`)**: Combines starlight, suburban glow (Bortle 4, `SQM ~21.1`), Krisciunas & Schaefer lunar scatter, twilight, and every active house/shed white lamp into one SQM figure driving sky color, limiting magnitude, Milky Way visibility, nebula contrast, and yard illumination.
- **Dark adaptation**: White light (lit rooms, white shed light, white headlamp, porch/string lights) resets dark adaptation; stars fade back in over ~60 seconds with no artificial screen blur/fog. Red light preserves night vision.
- **Catalogue & deep sky**:
  - 45,310 bright HYG/Tycho stars + full Tycho-2 sky tiles (`~2.2M` stars) + Gaia faint fields around 82 targets.
  - NASA Milky Way panorama & toggleable constellation lines (`N`).
  - Realistic bright-star dynamic range (bright stars pop cleanly without giant glowing balls; Airy/seeing shimmer at high power; defocus rings when out of focus; Bahtinov 3-spike diffraction pattern).
  - Detailed Moon (NASA LRO color/slope/shadow maps, true angular size, live libration & phase, earthshine matching sky glow), planets (Jupiter with bands & Galilean moons/shadows, Saturn with rings & moons, Mars, Venus, Uranus, Neptune), Comet NEOWISE (July 2020), satellites/meteors.
  - 65+ Messier & NGC nebulae, galaxies, and clusters from real survey maps.

## Handling, Controls & Lessons

- **Controls**: `WASD` walk/aim, Mouse look/aim, `Shift` fine aim, `E` use/pick up/fit/switch optic, `Q` put down/drop/step away, `V` 1× sight along tube / check watch, `Scroll` focus / red-dot brightness, `C` crouch, `Right-click` zoom inspect, `N` constellation lines, `L` headlamp, `F` flashlight, `T` laser, `Tab` Field Guide.
- **Lessons (5)**:
  1. *Your first night* (Big Tub 8 Dobsonian + Moon: assemble, point, focus, swap eyepieces)
  2. *Small telescope on a tripod* (Larkspur 80 + Alt-Az: diagonal, finder alignment, tracking Saturn by hand)
  3. *A mount that follows the stars* (Equatorial mount: level, weights, balance, lock screws, rough + polar alignment, GoTo)
  4. *Clusters and nebulae* (Lights out, dark adaptation, UHC filter, deep-sky observing)
  5. *Free play* (Any gear, any date, 32-target logbook)
