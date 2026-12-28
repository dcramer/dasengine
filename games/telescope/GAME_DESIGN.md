# Telescope Simulator: Game Design

A first-person backyard astronomy simulator built on Dasengine. One small house, its backyard, a walk-in gear shed, real telescopes and mounts, and an honest night sky from dusk to dawn.

You walk through the house turning off light-polluting lamps, choose your equipment in the shed, carry it out to the paved observing pad, assemble and align it in the real mechanical order, and look through finders and eyepieces at a true sky.

## Core Principles

1. **Hands-on tactile simulation ("Car Mechanic Simulator" for astronomy).** You physically perform every real step yourself in the real order — carrying parts out of the shed, levelling tripod legs against a real liquid bubble level, tightening all four under-mount lock screws one by one, sliding individual counterweights along the rod while testing real torque balance, removing dust caps, aligning by watch compass and latitude scale, centring Polaris with fine bolts, clipping on a Bahtinov focus mask, and screwing filters into eyepieces. Each step takes seconds rather than twenty minutes, with zero menus replacing physical work.
2. **The sky is honest.** Stars, planets, lunar phase/libration, deep-sky objects, and twilight sit where they really are for the site (`40.015° N, 105.2705° W`) and date. Every optical view (`1×`, red dot, bullseye, `8×50` finder, polar scope, every eyepiece) shares the exact physical optical axis and true angular magnification.
3. **Mistakes are physical.** Nothing pops up a "wrong" dialog. Skip counterweights and the tube flops over; brush a tripod and polar alignment shifts; leave the dust cap on and the view is black; leave porch lights on and faint stars and nebulae vanish.
4. **Cohesive, bespoke Blender-authored 3D models + real scanned PBR materials (no mismatched CC0 model packs, no stylized cartoon look).** All 3D props, furniture, telescopes, architecture, and foliage are authored directly in **Blender** using a reference-first workflow (generate/study reference renders → model bespoke cohesive geometry in Blender → inspect close-up renders → iterate) so every room and prop shares one unified visual style rather than mixing mismatched third-party CC0 model packs. Real scanned PBR material maps (wood, fabric, plaster, stone, metal albedo/normal/roughness), shaders, and character rigs may be sourced externally so surfaces look authentically photorealistic. Lighting is readable yet genuinely nocturnal, lit by real moonlight, house lamps, and shed white/red fixtures.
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

### 3. The House (Walkable Interior, Light Switches, Toys & Secrets)
Five walkable rooms north of the raised cedar back deck: **living room, kitchen, bedroom, bathroom, and den** (you start indoors so turning off house lights is naturally part of the setup).
- **Detailed Blender fittings & scanned props**: `kitchen.glb` (77k tris, 30 moving parts: shaker cabinets, drawers, fridge/freezer with food inside, 5-knob gas stove & oven with racks, recessed undermount steel sink & gooseneck tap, stone island + stools, kettle, toaster lever, chopping board, oranges) and `bath.glb` (32k tris, 9 moving parts: curved tub & wall taps, vanity drawers & vessel basin, toilet seat/lid/flush, towel rail), working bathroom mirror, plus 16 scanned props (`sofa_02`, armchairs, coffee table, desk lamp, potted plants, books, bedside clock, stool, binoculars, moon rock, garden gnome, rubber duck, throw pillows).
- **Working light switches & blinds**: physical switches for **porch lights**, **patio string lights**, **living room**, **kitchen**, **den**, **bedroom**, and **bathroom** — plus pull-down kitchen blind and room curtains (closing the kitchen blind lets you leave the kitchen light on without spoiling the yard!). Every active unshielded white light feeds directly into `night_light` and resets dark adaptation.
- **18 interactive house toys & 4 hidden secrets** (spatial audio + animation, zero lesson credit, pure charm):
  - **Living room**: working record player (original music + gradual slowdown coast-to-stop), jingling keys, desk bell, record cabinet, scarf, wall art, sit on sofa/chairs, glowing ceiling stars.
  - **Kitchen**: coffee grinder, ticking kitchen timer, biscuit tin (secret: look closely inside!), game-time cuckoo clock (secret: call the cuckoo 3 times!), fridge notes, spice shelf.
  - **Bedroom**: snow globe (shake), Saturn music box (wind), rocking robot, hinged Titan wall picture above blanket chest (secret: swing it open!), game-time bedside clock, draped quilt, sit/lie on bed.
  - **Bathroom**: wind-up tugboat, squeaky whale, rubber duck, flickable toothbrushes in cup.
  - **Den**: workbench with **5 playable musical chimes & model rocket lift** (secret: play chimes **3, 1, 4, 2** from left matching the colour score on the rail to launch the rocket!), **telegraph** (secret: tap 3 times quickly and wait for a reply!), Newton's cradle, spinning globe, desktop computer, desk lamp.

## In-Universe Parody Brand Bible

All display names, Field Guide gear copy, HUD badges, and future hardware follow one consistent, hyphen-free parody manufacturer table (keeping a hyphen **only** in **Cloud-Watcher**; internal `.pack` asset IDs such as `eq_head`, `harmonic_head`, `cw5`, `larkspur80`, `meridian8` remain unchanged):

| Manufacturer | Product Lineup |
|---|---|
| **ZKO** | `ZKO HM5` Harmonic Mount · `ZKI533` Cooled CMOS/IR Camera · future `ZKOAir` iPad app & `ZKO SkySeer 50` Smart Scope |
| **Solestron** | `Solestron Meridian 8″` f/10 SCT (and future `Solestron Meridian 14″` f/11 SCT) |
| **Cloud-Watcher** | `Cloud-Watcher EQ5` German Equatorial Mount + Counterweight Kit (`5 / 2.5 / 1.5 kg`), `Cloud-Watcher Burrow 127` Mak-Cass, `Cloud-Watcher AZ5` Alt-Az Mount, `Cloud-Watcher` Steel Tripod & GoTo Hand Controller |
| **Wilson Optics** | `Wilson Optics Larkspur 80` f/7.5 Refractor |
| **Borealis** | `Borealis Big Tub 8″` f/6 Dobsonian + Rocker Base |
| **TeleVew** | `TeleVew` 40 / 32 / 20 / 13 82° / 9 / 6 mm eyepieces, `TeleVew` 2× Barlow, `TeleVew` 90° Star Diagonal |
| **OptoWide** | `OptoWide` ND25 Moon, UHC Nebula, and future Solar filters |

## Equipment Catalogue (All 33 Blender Models)

### Telescopes (6)
| Name | Type | Aperture / Focal Length | Role |
|---|---|---|---|
| **Borealis Big Tub 8″** | 8″ f/6 Dobsonian | 203 mm / 1200 mm | Bright, simple manual nudging |
| **Wilson Optics Larkspur 80** | 80 mm f/7.5 ED Refractor | 80 mm / 600 mm | Crisp, light, wide fields |
| **Heron 150** | 150 mm f/5 Newtonian | 150 mm / 750 mm | Fast wide-field reflector |
| **Cloud-Watcher Burrow 127** | 127 mm f/11.8 Mak-Cass | 127 mm / 1500 mm | Compact high-power lunar & planetary |
| **Solestron Meridian 8″** | 8″ f/10 Schmidt-Cassegrain | 203 mm / 2032 mm | Versatile all-rounder |
| **Solestron Meridian 14″** | 14″ f/11 Schmidt-Cassegrain | 356 mm / 3910 mm | Heavy deep-sky light bucket (requires Heavy EQ) |

### Mounts & Tripods (7)
- **Borealis Dobsonian base** (`dobBase`, manual alt-az ground mount for Borealis Big Tub 8″)
- **Cloud-Watcher Steel Tripod** (`tripod`) & **Heavy Tripod** (`heavyTripod`, with real bubble level and leg trim)
- **Cloud-Watcher AZ5 Alt-Az Mount** (`altaz_head`)
- **Cloud-Watcher EQ5 German Equatorial Mount** (`eq_head`, 7.5 kg payload, 4-disc `5 / 5 / 2.5 / 1.5 kg` counterweight kit, polar scope, GoTo)
- **ZKO HM5 Harmonic Mount** (`harmonic_head`, 13.5 kg strain-wave harmonic equatorial drive, zero counterweight needed, 24°/s GoTo)
- **Heavy Equatorial Mount** (`heavyEq`, 3 large weights, supports Solestron Meridian 14″)

### Optics, Accessories & Field Tools (22)
- **TeleVew Eyepieces & Optics**: 40 mm, 32 mm Plössl (50°), 20 mm Plössl (52°), 13 mm 82° ultra-wide, 9 mm (60°), 6 mm (58°), plus **TeleVew 2× Barlow** and **TeleVew 90° Star Diagonal**.
- **Imaging & Smart Systems**: **ZKO ZKI533 Cooled CMOS/IR Camera**, future **ZKOAir** iPad hub, and future **ZKO SkySeer 50** Smart Scope.
- **Finders**: **8×50 straight-through finder** (inverted, 7° field), **Red-Dot** reflex finder, **Bullseye** (0.5° / 2° / 4° rings, scroll wheel brightness).
- **OptoWide Filters & Focus**: **OptoWide ND25 Moon filter**, **OptoWide UHC Nebula filter** (screw into eyepiece while holding both), future **OptoWide Solar filter**, **Bahtinov focus mask**.
- **Weights & Tools**: **Cloud-Watcher** `5 / 2.5 / 1.5 kg` counterweight kit, headlamp (off/red/white), red flashlight, handheld compass, GoTo hand controller, wristwatch (time + compass ring), green laser pointer (`T`).

## Sky & Optics Simulation

- **Live advancing night**: Starts at dusk, progresses through astronomical twilight to full dark and dawn (`12×` clock on foot, `6×` working at mount/tracking, `1×` hand-guiding). Selectable season/Moon nights plus live current night.
- **Unified brightness model (`night_light`)**: Combines starlight, suburban glow (Bortle 4, `SQM ~21.1`), Krisciunas & Schaefer lunar scatter, twilight, and every active house/shed white lamp into one SQM figure driving sky color, limiting magnitude, Milky Way visibility, nebula contrast, and yard illumination.
- **Dark adaptation**: White light (lit rooms, white shed light, white headlamp, porch/string lights) resets dark adaptation; stars fade back in over ~60 seconds with no artificial screen blur/fog. Red light preserves night vision.
- **Catalogue & deep sky (115 Field Guide targets)**:
  - **Bundled offline baseline**: HYG Database v4.1 (`stars.bin`, bright stars with proper names and Bayer/Flamsteed designations) + cropped Tycho-2 sky tiles (`sky_tiles.bin`, 1.9M stars down to mag 12.2) so offline builds and zero-setup play work immediately.
  - **Optional cached deep catalogue (Gaia DR4 + HYG)**: For realistic high-aperture visual observing (mag 13–15) and astrophotography (mag 16–18+), support an optional one-time cached download on the server pulling **Gaia DR4 (ESA/Gaia/DPAC)** and **HYG** into a local server cache directory when absent (never re-downloaded on subsequent boots, never bloating git), streaming tiled faint fields to clients on demand (unresolved cluster glow fades cleanly as aperture resolves individual stars).
  - NASA Milky Way panorama & toggleable constellation lines (`N`).
  - Realistic bright-star dynamic range (bright stars pop cleanly without giant glowing balls; Airy/seeing shimmer at high power; defocus rings when out of focus; Bahtinov 3-spike diffraction pattern; 4 orbital double stars — Castor, Porrima, Achird, 61 Cygni — plus Trapezium resolving at 100×+).
  - Detailed Moon (NASA LRO color/slope/shadow maps, true angular size, live libration & phase, lunar eclipses, earthshine matching sky glow), planets (Jupiter with bands, drifting Red Spot, Galilean moons & transit shadows; Saturn with rings & 5 moons; Mars, Venus, Uranus, Neptune), zodiacal light, 5 variable stars, Comet NEOWISE (July 2020), satellites/aeroplanes/meteors.
  - **115 deep-sky & solar-system Field Guide targets** backed by 65+ calibrated Pan-STARRS/survey nebula & galaxy maps (`M1`–`M109`, M42/M43, Horsehead, Flame, North America, both Veil halves, Rosette, Helix, Leo Triplet, 8 Virgo galaxies, NGC 253/891/4565, etc.).

## Handling, Controls & Lessons

- **Controls**: `WASD` walk/aim, Mouse look/aim, `Shift` fine aim, `E` use/pick up/fit/switch optic, `Q` put down/drop/step away, `V` 1× sight along tube / check watch, `Scroll` focus / red-dot brightness, `C` crouch, `Right-click` zoom inspect, `N` constellation lines, `L` headlamp, `F` flashlight, `T` laser, `Tab` Field Guide.
- **Lessons (5)**:
  1. *Your first night* (Big Tub 8 Dobsonian + Moon: assemble, point, focus, swap eyepieces)
  2. *Small telescope on a tripod* (Larkspur 80 + Alt-Az: diagonal, finder alignment, tracking Saturn by hand)
  3. *A mount that follows the stars* (Equatorial mount: level, weights, balance, lock screws, rough + polar alignment, GoTo)
  4. *Clusters and nebulae* (Lights out, dark adaptation, UHC filter, deep-sky observing)
  5. *Free play* (Any gear, any date, 115-target logbook)

## Current Focus: High-Bar Sandbox Baseline

Right now the priority is **depth and polish on a focused set of key components** (acting as a sandbox to test and perfect every core mechanic) rather than rushing every single telescope and eyepiece in at once:
1. **Visual & audio bar**: realistic scanned PBR world (no cartoon procedural boxes), high-detail walk-in shed, clean patio (no grill), real recorded soundscape, crisp interactive highlights/rim glows.
2. **Living sky**: moving night (dusk → dark → dawn), vivid stars, Milky Way, constellations, planets + rings, detailed Moon, and real deep-sky targets.
3. **Key hands-on mechanics**: prove out the core tactile loop deeply on a small set of representative gear first (manual Dobsonian + one tripod/equatorial setup, focus/Bahtinov, balance, polar alignment, free drop/pick-up, shed & house lights) before rolling out the full catalogue.

## Future Expansion & Architectural Readiness

All future expansion depends on making the core physical/optical/environmental loop genuinely excellent first. Once the core sandbox is rock-solid, every system is structured cleanly to support:

- **Realistic Sky Easter Eggs & High-End Sightings**: International Space Station (ISS) overhead passes and high-magnification lunar/solar transits (resolving the H-shaped solar array silhouette in large-aperture scopes), passing satellites/Starlink trains, seasonal meteor showers (e.g., Orionids in late October), high-altitude aircraft navigation lights, comets, lunar occultations, and Jovian moon shadow transits.
- **Extensible Modular Shed & Workshop**: Purpose-built modular storage bays (multi-tier optical tube racks, marked floor mount bays, modular Pelican foam cases, counterweight racks, tool pegboards, multi-wall astronomy references) designed to scale cleanly from the initial sandbox kits to 33+ optical/imaging pieces.
- **Workbench Telescope Repair, Disassembly & Laser Collimation (*Car Mechanic Simulator*-Style Core Economy Loop)**:
  - **The Progression Loop**: Local astronomers and club members drop off telescopes and mounts needing repair or tuning (e.g. knocked-out collimation, dirty/pinched primary mirror, sticky Crayford focuser, slipping EQ worm gear, loose finder bracket). You repair them on the **shed workbench**, take the repaired rig **out to the patio at night to star-test and verify it**, and return it the next day to get paid and build reputation.
  - **Two Intertwined Upgrade Trees**: Spend your earnings on (1) **workshop tools & diagnostic gear** (1.25″ laser collimator, Cheshire sight tube, optical cleaning kit, precision hex drivers, mount backlash/belt tools) that unlock trickier, higher-paying telescope archetypes (SCTs, refractors, motorized EQ & electronic/astrophotography rigs), and (2) **your own personal observing gear** (larger apertures, eyepieces, filters, cameras, dark-sky travel sites, and eventually a domed observatory).
  - **Hands-on Bench Servicing**: Visually target and unscrew individual bolts/knobs one by one: back out rear primary-mirror locking bolts and spring-loaded collimation screws to pull/clean/re-seat mirror cells; insert a physical **1.25″ Laser Collimator** into the focuser and live-align the **3 secondary spider-vane tilt screws** (centering the dot in the primary's center donut) and **3 rear primary collimation knobs** (centering the return beam on the collimator's 45° bullseye); re-tension focusers, tune EQ worm backlash/belts, and validate repairs under the real night sky.
- **Astronomy Club Quests & Progression**: Alongside repair commissions, local astronomy club observing challenges reward reputation, unlocks, and specialty gear.
- **Multiple Observing Locations & Observatory Access**: Data-driven site definitions (`latitude`, `longitude`, `elevation`, `Bortle` light-pollution class, local horizon silhouette, local scenery/weather/ambience) — from the suburban Boulder backyard (Bortle 4) to dark-sky mountain overlooks, desert star parties, southern-hemisphere sites, and eventually **unlocking access to a real domed observatory** (rotating slit dome, pier-mounted research reflector, cooled imaging).
- **Advanced, Infrared & Futuristic Optics**: Electronic/smart telescopes, cooled CMOS astrophotography cameras, **infrared / narrowband (H-alpha / OIII / near-IR)** cameras revealing dusty nebulae and faint galaxies, adaptive-optics/futuristic experimental rigs, guiding & live stacking, solar observing (with real solar filter safety), dew/cloud/weather systems, and multiplayer star parties on Dasengine's authoritative server.
