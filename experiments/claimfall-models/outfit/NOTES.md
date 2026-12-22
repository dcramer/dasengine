# Outfit · Roughneck

## Delivery

Production pack `target/outfit/roughneck.pack` (39,173,031 bytes). Inspection assembly `target/outfit/review.pack` (35,839,796 bytes). Level 0 pictures in `target/outfit/roughneck/`. The assembly combines both field meshes for the posed pictures. The separate weapon and standing figure use the production pack.

| Shape | Width × height × depth | Master triangles | Control triangles | Packed at level 0 | 1024 skins | Imported px/m |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| roughneck | 1.39 × 1.90 × 0.83 m | 15,986,602 | 1,218,240 | 783,983 | 24 | 1,189–4,083 |
| roughneck-rifle | 0.24 × 0.49 × 1.30 m | 2,328,016 | 149,744 | 148,602 | 9 | 1,523–3,240 |

The master counts include two live levels of simple subdivision and pore displacement on top of the formed control geometry. The control counts give a better idea of how much geometry was formed by hand. The compressed suit and rifle files are 22,913,599 and 2,119,393 bytes respectively. The suit goes beyond the starting numbers to keep the face and eyelids, repeated mechanical joints, full returns under the pressings and the articulated glove shapes. Each large pressing gets space for its own impact marks. Small hardware shares metric projections of seven stock finishes on the suit and five on the rifle. The combined review asset reuses identical maps.

The importer counts the inside wall of a casting. Measured on the exposed sides using the square root of the texture area to surface area ratio, the shoulders get 1,546 px/m, breastplate 1,813, pack 1,910, bracers 1,799–1,924, thighs 2,588, shins 2,161, toes 2,391 and barrel channels 2,358. The portrait measures 2,793 overall and the shackle 4,083. The two receiver side maps are 1,523 and 1,528 overall. The visor gets 4,955 px/m outside and the skids get 3,351. Each shape also has one 4 × 4 neutral normal map. The inspection GLB has 28 full-size sets of albedo, material and normal maps plus one neutral normal. All five tintable materials and only those five lack the keeps flag in its material table.

`cargo das art check` found 0 loose of 4,479 suit pieces and 0 of 434 weapon pieces, with 0% flat and empty by its test. The independent triangle intersection check on the two-hand hold found no crossing of either bracer with the rifle or chest, or of rifle with chest. Both gloves meet the grips with a little compression. The check covers that pose only. The face and eyelids are set in one expression, with all the facial geometry on head to keep the 17 warden bones.

## Proportion study

Compared with 02 and 06, the low head, foot spread, wide barrel, heavy fists and long receiver now read together. The shell looks thin at the skirt, the rear pack has no plumbing and the side view loses most of the head. Add a doubled lower rim, bring the face and light forward and give the exhausts a visible feed.

## Detailed reviews

1. The front reads like 02 and the shell sits lower than in 06, but the legs and gloves are blank compared with the shoulders. The lower lids protrude, and the stock and shroud enter the raised cuffs. Build up the lower armour and knuckles, recess the lids and move both elbow and wrist targets.

2. The revolved coupling, cage lamp and shift stencil distinguish the same heavy figure as 02 and 06. The wear is freckled across the drum, the rubber wrists look like rigid rods and the toes end in exposed studs. Concentrate wear on particular impacts, pleat the seals, add a kick strip and give the shroud and cuffs real fittings.

3. Beside 02 and 06 the helmet now sits well down inside the shoulder line, the pack stacks break the outline, and the vent and shift number read at a glance. The chest backing cuts through the blue pressing, the knee damage repeats and the knuckle pins disappear into the fingers. Recess the backing, stagger the impacts, lengthen the pins and add the port seal and tow shackle.

4. Against 02 and 06 the heavy rounded stance and the long two-hand gun read clearly. At 0.5 m the eyes show too much white, both rear pistons sink into their shields, and the elbow hubs are partly buried. Raise the lower lids, put the rams outboard on saddles and seat the hubs on bosses. Increase shoulder sampling, add toe fasteners and use a lower camera-side sun on the helmet.

5. The hand, gun and high shoulders have the weight of 02. Beside 06 the suit reads as one blue casting. The eye opening looks startling and young, and the wear has a bright orange halo with an even bumpy finish. Give the shoulders a replaceable wall skid and a service throat, the bib a shutoff, the greaves bleed ports and the cuffs split guards. Lower the gaze and lids, sculpt and paint tired cheeks, add stubble, sweat and coal. Replace the all-over blue with the five side fields. Keep abrasion on contact edges, strikes and bolt seats.

The red helmet test after round five showed clean skin and hardware colour separation. The upper trim stood off the glass and the fold below the eye made a hard line in the light. Seat the rail against the exact curve of the raised shield and relax that fold. The shield is up so the face is visible. Its pane is reflective and opaque.

6. Compared to 02 and 06, the low head, two wing-like shoulders and slab rifle still carry the outline. Five coloured fields make the side clear without swallowing the hardware. In the 0.5 m portrait a sliver of each iris comes through the lower lid. The receiver and upper legs merge into shadow in grey. The tow bow is faceted and has no eyes on the cross pin. Keep the lower lid clear of the cornea, brighten the steel where it rubs and form the shackle around its pin with a burnished seat. Narrow the rust tracks on the toes. The sixth round blue/red pair showed 18% team colour by visible pixel area including the held weapon.

7. Beside 02 and 06, the weight now sits high over the open stance. The short stacks, raised visor, pit lamp, shackle and service covers give the suit its own job. The eye no longer breaks through the lower lid, the cross pin now carries a smooth bow, and the receiver and thigh have a better light edge. The weakest three are still the stiff mouth and regular brows, the very straight toe scores, and the uniformly clean little fittings beside the worn large steel. I would not call the face indistinguishable from a current cinematic game close-up.

## Style check

* `silhouette.png` projects the posed triangles in black on white. The broad yoke and long rifle survive at this size. The grey conversion of the engine front view in `grey.png` keeps the dark joint core and the main plates distinct. The thighs fall deep into the gun's shadow. The areas between clusters of fittings stay quiet.
* `front.png`, `red.png` and `neutral.png` show the same pose. In the blue and red pair, 18.0% of the projected figure including rifle changes by more than 10 out of 255 in the red channel, 17.1% at 20. This is an image estimate, dependent on view and lighting. I used a projected triangle mask to exclude the floor and sky.
* The four `*-60m.png` pictures are native-size centre crops from level 0, 44 degrees above, 60 m from the aim point. Blue, teal, red and yellow are distinct in the shoulders. Yellow comes closest to the permanent mine paint. The gun remains visible. From that angle the head mostly disappears between the shoulders.
* The cuff, split skid, inset hatch, ribbed seals and bored shackle carry the Outfit shapes in isolation. In `shackle.png` the yellow wears through where a cable would run. At 0.5 m on the weapon the scale, thumb switch, gripped handles, steel edge and socket heads read well. The visor catches light but its wipe scratches are subtle. The face reads tired and glances to the side. No blinking, lip motion or dynamic suspension is authored here.
* There is no previously accepted detailed Outfit neighbour for the side-by-side tests yet. The family comparison, actual movement, map lighting and battle performance remain untested. The Blender extension tools were unavailable, so I used local Blender 5.2.6 and the engine's processor render.
* One proportion study and seven detail rounds for suit and gun together. About 148 minutes from the start of this pass to the last shot, including builds, the tint tool, machine contention and reviews. The last cycle alone took 25 minutes 22 seconds from check to final picture. Front and red at 736 × 736 took 114.88 and 93.79 seconds, helmet at 920 × 736 took 44.26 and shoulder at 956 × 736 took 155.79. The 207 × 1440 distance renders took 19.60–55.24 seconds each before inspection as 140 × 120 crops.

## Tool limits

* The first 643,890 triangle carry export at `most=1200000` failed with `FAILED most=1200000 should be a number of triangles, such as most=20000`. The importer accepts up to 1,000,000. Used that value. The 424 px high level-zero views took 16.4–85.04 seconds each under varying CPU load.
* At 933,354 triangles in the third review assembly, 700 × 560 took 119.72 seconds for the helmet. The importer took 59.7 seconds for the 32.6 MB inspection pack with 512 px test maps. These are elapsed times on a shared Ryzen AI MAX+ 395 using CPUs 8–15. The renderer used the processor.
* `cargo das art` defaults to `pixels=700`, which took a 1,191 px/m shoulder down to 596 and a 2,798 px/m face down to 700. The original rifle stock also measured zero because a converted curve left a second UV set on the joined mesh. Now each part has one UV layer and the pack uses `pixels=6000` to keep every 1024 map. The corrected rifle stock measured 3,240 px/m. The fourth 47.1 MB pack took 61.1 seconds to import after Blender. At level 0 in round four the 1,081 × 832 shoulder view took 159.55 seconds and the 1,031 × 832 boot took 161.36 seconds. No changes to `tools/art`.
* In round six the production import took 47.1 seconds. The 932,628 triangle review assembly took 81.2 seconds to import. In round seven it took 72.6 seconds for the production pack and 55.0 for the 932,585 triangle inspection assembly.
* I added `tint=r,g,b` to `cargo das shot pack=…` for static copies, posed bodies and takes. It accepts three sRGB fractions in 0–1. The two `das_shot` release tests passed. The glTF importer reads `keeps` only for materials with a texture. Fixed-colour fittings and optics share a neutral 4 × 4 normal texture for that reason. Shoulder, breast and greave maps are the only ones without `keeps`. The shader exempts metal samples including exposed chips. Dirt and the thin nonmetal primer on top of team paint still take tint, including where mip filtering blends paint and steel.

* Blender warned `Mesh part.057 is not valid, and may be exported wrongly` during a separate 300,000-triangle unpainted reduction test. Decimation can collapse a thin part onto itself, especially the whiskers. Blender's glTF exporter already removes the duplicate faces by calling mesh validation. The checked-in script now calls that same validation explicitly and checks the result again before export. Repeated geometry-only tests at goals 300,000 / 90,000 and 785,000 / 170,000 removed 2,688 and 272 duplicate suit faces respectively. The smaller GLBs contain 297,261 / 89,990 triangles. The smaller suit was byte-identical to the one exported with automatic cleanup. The delivered packs and scripts embedded in the masters predate this validation diagnostic. The counts above for delivery are from the importer, after its own cleanup. The smaller test was for geometry only and has no reviewed textures or pictures.

## Rebuild

From the repository root, set `DAS_BLENDER` to a wrapper for `~/.local/bin/blender -t 8 "$@"` and set `OMP_NUM_THREADS=8`. My local wrapper is `target/outfit/blender`. Use one command at a time. The 60 m crops use ImageMagick’s `convert`. The grey and silhouette checks are separate from the engine shots.

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
export DAS_BLENDER="$PWD/$T/blender" OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=8
taskset -c 8-15 cargo das art check "$A/roughneck.py"
taskset -c 8-15 cargo das art "$T/roughneck.pack" pixels=6000 most=1000000 "$A/roughneck.py"
taskset -c 8-15 cargo das import "$T/review.pack" most=1000000 carry="$T/carry.glb"
SIZE=736 taskset -c 8-15 python3 "$A/views.py" front red helmet shoulder
SIZE=640 taskset -c 8-15 python3 "$A/views.py" side back hand boot shackle
SIZE=544 taskset -c 8-15 python3 "$A/views.py" neutral idle rifle muzzle grip
taskset -c 8-15 python3 "$A/views.py" blue-60m teal-60m red-60m yellow-60m
```

`roughneck.py` writes compressed masters into `~/.local/share/claimfall-models/roughneck/`. If the art cache already has the GLBs, it skips the Blender run. To recreate the masters on a different machine, run the Blender command below with `roughneck.py` in place of `reduce.py` and no counts.

To derive another weight directly from the saved masters, pass suit and rifle triangle targets in that order. These are approximate counts, capped at the authored control meshes. Lower targets preserve more of the finger, brow and rolled rim geometry than the dense cheek and scalp surfaces. By default the paint program runs on every export and projects each displaced outer casting onto the reduced surface. Metal fasteners and seals share tiled finishes. The face has a separate front projection. Material previews in the working files show the base coatings.

```sh
mkdir -p "$T/lighter"
DAS_ART_OUT="$PWD/$T/lighter" taskset -c 8-15 "$HOME/.local/bin/blender" -b -t 8 --factory-startup \
  -P tools/art/blender/run.py -- "$A/reduce.py" 300000 90000
taskset -c 8-15 cargo das import "$T/lighter.pack" most=1000000 \
  roughneck="$T/lighter/roughneck.glb" roughneck-rifle="$T/lighter/roughneck-rifle.glb"
```

The production shapes are separate. The rifle origin is on the firing grip, the second grip 324 mm forward. `_miner.reach` uses the warden shoulder and elbow pivots to solve both arms. The inspection assembly rigidly mounts the gun to hips and uses the same suit geometry with real arm bends from `views.py`. The review-only parent lifts the soles above the preview ground plane.

## Anvil

The master is one crawler with one rig. The two shapes in the pack have different bind poses. On the road the three nested sections of each blasting rail run down the open centre of the turret between the two crew stations. The battery travels forwards through the mantlet before it can elevate. Both short barrels slide back on the same yoke and point up alongside it. No part changes size or disappears. Each truck swings about a vertical bearing on a moving saddle. The two outriggers unfold between the trucks. Their hinged pads level out as the tub drops 256 mm on the posts.

### Inspections

1. Against the two finished views the division into four pods and the low double gun already read. The rail tips merged in perspective, the roof and turret flanks were blank, and the swing cranks fouled the inner return. Changed the rails and framing, made the doors, hatches and roller tray, and moved the posts inboard. Eight engine pictures including the halfway pose and sprocket. The first pass was unpainted and the shot tinted the entire machine.
2. The open stance and two rails now read very clearly. Three problems stood out beside the references. The tubes were long plain bars, there was very little side colour from above and the rear deck felt empty. Added guide keys, separate muzzle shoes, coloured door returns and the crew's stowage. The first arm close-up looked through a gap at the ram instead of at its bearing. Moved the camera to the post. Thirteen pictures including all three intermediate positions. Used 256-square working maps for this trial.
3. With the taller shoes the split gun and the deployed stance are unmistakable. The guards now read as part of the pod instead of a flat lid, but they crossed the upper run. The rim mud looked like separate rocks and the ladder ran through the back of the hull. Hung the guards clear on small bridges, drew one tapered bank of mud against the lip, moved the ladder aft, and changed the washers and wear on the hatches. Shortened the ram stages so the nested tubes do not have to go through the mounting shafts. The worn door numbers have separate paintings left and right. Twelve views at 512, including recoil and the rear rack.

4. The squat double gun and the deployed cross with its split barrel match the two stances in 02 and 01. The exposed wheels, yellow excavator legs, hose fittings, grease rings, diamond-cut doors and shift stencils belong to this quarry. The dark core and quiet roof hold in grey. Beside the roughneck the metal, small yellow accents and door paint belong together. The black driving silhouette loses the gap between the two guns at this angle. In the engine the two states separate clearly at 100 m. All four sides read at 60 m, with less colour on the driving machine because the turret hides the opposite fenders. The final art check found 0 loose of 7,683 pieces and 0% flat and empty.

### Picture review

About 69 minutes for this rework, including the shot changes, four review rounds and the renders. The 20 main level-zero engine shots in `target/outfit/anvil/` took 512 seconds total at 704 high on this machine. The ten distance checks are centre crops from 354 × 1440. The summary sheets combine those pictures without changing the materials. The black silhouettes are separate orthographic mesh projections. The roughneck comparisons are at different scales.

- `drive.png`, `side.png`, `back.png`, `planted.png`, `planted-side.png`, `top.png`. The three steps are `stroke25.png`, `stroke50.png`, `stroke75.png` and the sheet is `movement.png`.
- `wheel.png`, `arm.png`, `ram.png`, `mantlet.png`, `pivot.png`, `hatch.png`, `shoe.png` are half-metre inspections. See also `chair.png` for the deck rack and `recoil.png` for the short guns.
- `grey.png`, `neutral.png`, `red.png`, `shapes.png`, `family.png`, `sides-60m.png`, `both-100m.png`.

Weakest at half a metre is the inner crank. It is in deep shadow with too little staining at the swivel and some visible changes in the direction of the projected metal grain. The mud is now banked inside the sprocket lip but it breaks off stiffly. The shoes repeat their packed dirt and the small pin heads and tangs still have visible facets in places. The small hatch mark is sharper than the big sprayed 47. Dirt and primer on a tintable panel can take a trace of its side colour. Fresh metal in a chip keeps its own colour.

### Two steel reviews

1. In the neutral pictures from 20 m the roof, barrels and sponsons merged. Used #6d7174 on the main surfaces with a matt protective coat and polished areas. The yellow trim is unchanged. Made separate inner arm maps with worn lips, grime below and oil under the pins. The first scratches were too regular.
2. Broke up the scoring and reduced the large dark spots. The guns and turret now separate even in neutral. The lower arm stays in shade. Dirt on the post reads better than the clean hydraulic eye. See `steel.png` for the two states at 20 m before and after, and `arm.png` and `ram.png` for the revised close views. Rebuilt the pack and master and retook the pictures on the GPU. The field data below is for this revision.

### Field data

Built with Blender 5.2.6 on the Ryzen AI MAX+ 395, cores 8–15. Compressed master `~/.local/share/claimfall-models/anvil/anvil.blend` (23,807,828 bytes). The 205 rigid meshes have 1,893,228 triangles before the live relief stack and 24,109,728 evaluated at render subdivision. Each pin shoe gets one level of simple subdivision, the rest two. The figure includes those subdivisions. The control meshes carry all hard detail. The viewport has subdivision turned down. The file stores base finishes, the animation, and the scripts as text. Field export drops the live modifiers, reduces those controls and builds its own metric normal, colour and roughness maps. The source displacement itself is not baked into the field meshes.

`target/outfit/anvil.pack` is 82,329,059 bytes. Both shapes come from the same 984,758-triangle reduction of the master. The extra geometry above 700k protects the pin chains, spring seats, rolled channels and turret hardware. The importer made three levels for each in 65.3 seconds. Its upper limit on `most` is 1,000,000.

| Shape | Width × height × depth | Triangles at levels 0 / 1 / 2 | Clips |
| --- | --- | --- | --- |
| anvil | 3.64 × 3.00 × 8.00 m | 976,442 / 390,576 / 236,800 | deploy 4 s, recoil 0.47 s |
| anvil-planted | 6.94 × 7.70 × 10.14 m | 976,394 / 390,556 / 237,024 | stow 4 s |

Each GLB has 38 materials sharing the same finishes across both poses. There are 33 sets of 1024-square images (99 pictures) and five flat 4 × 4 normal maps for fixed-factor materials. The nine areas of map space that accept team colour all have the brushed close-up overlay. The other 29 materials have keeps. Area-based import readings run from 859 px/m on the arm maps to 2,124 on the hatch. Fenders give 980–987, turret doors 1,015, the upper returns 1,458, the sprocket dish 957 and the castings 1,675. The art check estimates coverage before the metric projections and flags several soft skins. Those estimates assume all the repeated links share one unique unwrap.

### What was tested

The 14-tooth sprockets and 34-link loops use the same chord pitch, including the last pin. Each truck, wheel, link, outrigger, ram stage and moving part of the gun has a rigid bone. There are 206 bones including base. Fittings move with the part they are mounted to. Springs and tread circulation have no independent driving animation here. The importer reports a walking speed for the spreading pods even though the base stays put.

The master contact check uses triangle trees across separate bones at 0, 25, 50, 75 and 100 percent. Wheel contacts within a rigid truck are tested once. The remaining overlaps are deliberate seats, axle ends, guide pads and sliding receivers, including the feet on their shafts. No guard hits a link in the final check. This is a sample of control geometry, not continuous collision detection. No dynamic load test or arbitrary turret sweep. In the two GLBs the 206 joint centres agree within 0.002 mm comparing deployment with reverse stowing at those five times relative to their first key. Only the short barrels move in the recoil clip, by 156 mm.

The small shot-tool changes let `floor=0` show the entire stance and `take=deploy time=2` pose a single level-zero shot at a chosen second, including a camera-facing root turn. Without an explicit time a take still gets the eight-view sheet. The three release tests for das_shot passed.

### Rebuilding

Use the 8-thread Blender wrapper from the roughneck build. The engine art tool caches by script content. On a fresh machine with a warm art cache, rebuild a missing master with the direct Blender invocation below, substituting `anvil.py` for `anvil_reduce.py` and omitting the count.

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
mkdir -p "$T/anvil" "$T/lighter"
printf '%s\n' '#!/bin/sh' 'exec "$HOME/.local/bin/blender" -t 8 "$@"' > "$T/blender"
chmod +x "$T/blender"
export DAS_BLENDER="$PWD/$T/blender" OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=8
taskset -c 8-15 cargo das art check "$A/anvil.py"
taskset -c 8-15 cargo das art "$T/anvil.pack" most=1000000 pixels=6000 "$A/anvil.py"
DAS_ART_OUT="$PWD/$T/anvil" OUTLINES=1 CAMERA=1 taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup \
  -P tools/art/blender/run.py -- "$A/anvil_check.py"
taskset -c 8-15 python3 "$A/anvil_views.py"

DAS_ART_OUT="$PWD/$T/lighter" taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup \
  -P tools/art/blender/run.py -- "$A/anvil_reduce.py" 700000
taskset -c 8-15 cargo das import "$T/lighter-anvil.pack" most=1000000 pixels=6000 \
  "$T/lighter/anvil.glb" "$T/lighter/anvil-planted.glb"
```

Reduction takes a target per shape. The third round used this path at 897,000 before the final mechanical changes. The two clips that move the gun are on the driving rig. In Blender unmute recoil and mute deploy to inspect recoil alone. The field script reuses the saved vertex groups. Keep the matching scripts with the master when changing the rig.

## Breaker

The 2.3 m pressure suit uses the warden's 17 joint names with new centres. The chest carries both halves of an old air duct. The outboard impellers are static behind the guards. The elbow drives the rock drill casing, with the hand joint on its sliding bit. The operator is behind sealed smoked glass with external optical pickups. There is no face mesh inside.

### Engine reviews

Each pass used level zero, a floor at zero, a 20 m crop and half-metre close views, against the private pictures. The numbered folders are studies. Only the last pack is for use.

1. In 01 the pack and hanging bores are clear even small. My first pair of sockets looked like blunt bottles, the ankles were light and the power pack disappeared. Cut separate carbide shoes, built knee locks and enlarged the vents and tanks.
2. Against 02 the bores and deep elbows read. The visor was a dead slot, the duct looked like a smooth toy and the ankle had no working return. Added a camera pair, lift rings and split guards, a heel jack and flexible return lines.
3. In 03 the mask and the arm machines take the eye. Here the shell stencil was blurred, the shoes looked new and the solid housing obstructed the slide. Split the UVs over the largest pressings, added machined surfaces and bored the receiver through.
4. Against 01 the stacks finally cleared the drums, but overshot height by 12 cm. The inner rails touched the advancing knee and the front collar met the packing at peak recoil. Lowered the pack, opened the shoulder during the step and relieved the stop.
5. 01 and 02 both have clear air between the tips and the legs. At 2.30 m the knees cleared but the left return touched the duct, the right tip clipped the oil rod and the bit still needed a dirty edge. Lowered the elbows, shifted the rods under the saddle and gave the tips their own worn metal maps. A follow-up contact test caught the back of the raised saddle against the guard, so I shortened its trailing edge and reduced muzzle rise.
6. The wide stance and sealed head are close to 01. In the close views a blue strip came through each access lid, the boots were too clean and the bare chest coupling got lost against its plate. Put a gasket bed under the doors, packed clay around the boot edges, added bumper hinges and picked out the air fitting in yellow.
7. Against 01 at 20 m the two low bores, short visor and wide upper mass read together. At 0.5 m the new hatch beds clear the covers. The rear tank louvers are shallow, the heel return ends abruptly and the sight still reads more as a machine than as a person behind glass.

### Rebuild

From the repository root with the 8-thread Blender wrapper described above, and with DRAFT, MAP_SIZE and TARGET unset for delivery.

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
export DAS_BLENDER="$PWD/$T/blender"
export OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1 LP_NUM_THREADS=8
taskset -c 8-15 cargo das art check "$A/breaker.py"
taskset -c 8-15 cargo das art "$T/breaker.pack" most=1000000 pixels=6000 "$A/breaker.py"
sg render -c "SIZE=944 taskset -c 8-15 python3 $A/breaker_views.py"
sg render -c "SIZE=432 taskset -c 8-15 python3 $A/breaker_views.py loop fire"
export DAS_ART_OUT="$PWD/$T/breaker"
CONTACT=1 STEP=2 taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 \
  -P tools/art/blender/run.py -- "$A/breaker_check.py"
export DAS_ART_OUT="$PWD/$T/reduction"
taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 \
  -P tools/art/blender/run.py -- "$A/breaker_reduce.py" 650000
taskset -c 8-15 python3 "$A/breaker_contact.py" "$DAS_ART_OUT/breaker.glb"
```

`breaker_reduce.py` takes an approximate triangle target, limited to the control geometry. A separate 650,000 test produced a 649,960-triangle GLB with all 17 joints, three actions and matching foot positions. I checked its data only. All pictures below use the full field pack. The direct Blender invocation with `breaker.py` instead and no count regenerates the master if the art cache already has a GLB. The shot script accepts view names as arguments. The walk contact script reads a GLB, including the forward travel which the importer factors out for the game. In Blender mute stand and unmute walk or shot to view another track.

### Measurements

On the AMD Ryzen AI MAX+ 395 with cores 8–15 and Blender 5.2.6, the final control meshes have 1,043,016 triangles and 16,329,120 evaluated at render settings. The compressed master in `~/.local/share/claimfall-models/breaker/breaker.blend` is 19,004,125 bytes. The surface count includes two live simple subdivisions and fine displacement. The shop file carries the rig, source texts, panel coordinates and base colours. The field model uses the control forms with a separate procedural colour, roughness, metal and normal pass. It does not project the high-frequency master displacement. The controls already hold the louvers, bit inserts, gas filters and hose fittings.

The final Blender pass took 36 s and import took 33.5 s. The 982,000 target keeps the socket radii, rolled lips, fan guards, lamp grille and eight separate shoes on each chuck. The GLB has 981,990 triangles. `target/outfit/breaker.pack` is 36,366,327 bytes with 981,990 / 392,796 / 157,118 triangles over three levels. Rest bounds are 2.09 × 2.30 × 1.34 m. No engine changes. Art check reported zero loose of 2,382 pieces (12 mm tolerance), 32 grouped parts, 0% flat and empty.

The GLB has 40 sets of three 1024-square maps plus two 4 × 4 normals for the lights. Eleven materials make the four side fields including the rolled returns. The other 31 carry `keeps`. The importer reports 1,865–4,050 pixels a metre, 1,968–2,042 on the duct shells and 2,620 on the jaws. These are area averages using the final UVs. Art check runs before that mapping and assumes a single unwrap for all stock in each group.

Stand is 3 s. Walk is 1.60 s over 1.36 m, or 0.85 m/s. The soles use a 28-frame contact phase on a 48-frame loop. In the GLB the heel and toe samples move less than 0.001 mm step to step in stance at 30 Hz. Including interpolated samples at 120 Hz, worst movement or vertical error was 0.322 mm, including 0.321 mm below the floor. This measures source keys and interpolation, without the engine's animation compression. Play the in-place take at the matching forward speed. Shot is 1.50 s with the right slide shortening from 362 mm to 248 mm by frame 20.

The mesh contact check sampled the master at 24 positions through walk and 12 through shot. No hits between the moving drills and the knees, guards or sliding hardware. It skips parts on the same bone and adjoining joint seats except the slide. Overlaps remain inside the helmet collar and at the thigh and waist. This check does not cover every instant or arbitrary blends between actions.

### Seven checks

About 29 minutes for the Breaker including setup, checks and review on this machine. Final pictures in `target/outfit/breaker/`. The sheets collect engine shots. The black silhouettes come from projecting our own meshes. I also opened a copy of the third master in the Blender extension and checked it from four angles and through the walk, then closed it.

1. `outline.png` separates the wide twin drums and hanging tools from the Roughneck's single long gun. At this angle the nearer tool partly merges into the leg. In pure profile one barrel hides the other.
2. `grey.png` retains the deep elbow and waist gaps. The steel reads even without tint. Broad uninterrupted areas are on the legs, chest and upper covers. The helmet gets crowded where the inboard lip of the drum meets the air line.
3. `colours.png` shows four unscaled 60 m crops. All four read. Yellow is closest to the fittings. The 32° three-quarter projection of the control surfaces gave 19.89% team area, 1.86% yellow fittings and 0.04% luminous surfaces. That excludes texture-only hazard stripes and chips. On both shades in `field.png` exposed metal and primer stay largely independent of tint. The engine uses the metallic bit to exempt both, so the primer is more reflective than a real undercoat. Faint dirt blended into the paint, the stencil and filtered boundaries still take some tint.
4. `detail.png` is a crop through the outboard hub. The cut socket, nested rings, yellow flange and clamp identify the Outfit. The casting could carry more grease at the joint.
5. `inspection.png` covers the optics, bore, bit, shoulder, impeller and heel at half a metre. The heel and hidden side of the pack are weakest. The heel hose sinks into the boot, the rear vanes almost disappear and the controls inside the rim use repeating metal finishes. The optical pickups and lamp are the only light colour. The face stays hidden.
6. `family.png` uses the same light, with both suits at the same camera distance. The steel is closer to the revised Anvil than to the Roughneck's darker core. Both suits share the shift stencil, cast hubs, air fittings and seams.
7. The shoulders up by the head, doubled downward launchers and short backpack stacks pick up 01. The actual duct guards, drill shoes, split clamps and oil return come from the quarry. The ventilation drums dominate the side view more than the sloping armour in the pictures.

See `walk.png` for the engine's take sheet, `gait.png` for eight moments from a single camera, `stroke.png` for firing positions, and `loop.gif` and `fire.gif` for playback. The plane is fixed under the in-place walk. These are engine frames, with no effects or weapon projectile.

## Metal and movement revision

This revision supersedes the two earlier field packs above. Rebuilt on the same Ryzen AI MAX+ 395 with Blender 5.2.6 on cores 8–15. Pictures are level zero from the GPU. The Roughneck remains unchanged.

1. Reduced previews. The cast skin of the turret now picks up the sky and the pod and mantle separate at 20 m. The Breaker's slide had too hard a highlight and the head and elbow had similar shine. The jaw and mask held their darker recesses.
2. Widened the highlight on the castings and sheets and kept it tight on the turned stock. Narrow rolled edges use bright steel. Dark oil sits by the hatch fittings, air connection and hinge dogs with a shorter brown wash below them. Some dark fittings in the shaded arms still disappear. The hatch trails are easier to see close by than the ones between the smaller parts.

The Anvil pack is 87,314,995 bytes with 976,442 and 976,394 triangles as before. The Breaker pack is 41,522,240 bytes with 981,990 at level zero. Each shape uses one more 1024 set for polished edges. This pass took two rounds. The comparison is in `target/outfit/breaker/family.png`.

The Breaker keeps the walk. Run travels 3.36 m in 16 frames at 30 Hz. Four frames on each sole and four in flight per step. The pelvis drops at impact. The shoulder pitch follows with a delay of about 46 ms. A first check showed the return rods catching the swinging boot and one inner rail entering the guard. Shifted the swing into the elbow and shortened the shoulder stroke. No contact with the drills at the 16 sampled run positions.

The first run also dipped 13.5 mm between keys. Both foot bones now follow the pelvis directly and get the same IK targets as the leg solver. The 17 names are unchanged, the foot parenting differs from the Warden. That lets the ankle piston absorb the error of interpolating two separate joint arcs. The final walk and run give less than 0.001 mm stance error in the exported GLB at both 30 Hz and 120 Hz, before game compression. The importer reports 6.3 m/s. `breaker_contact.py` checks both clips. Use the view script with `sprint` for the GIF and `run0` through `run7` for fixed times.

## Medlift • works bus 18

### Build and replay

From the worktree root with Blender 5.2.6. My local `DAS_BLENDER` wrapper runs `~/.local/bin/blender -t 8 "$@"`. The numbered view rounds use the same sources, with a smaller field cut and texture size for the first four. The `das_shot` binary is the release build. `medlift_views.py` accepts individual view names.

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
export DAS_BLENDER="$PWD/$T/blender" OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1
taskset -c 8-15 cargo das art check "$A/medlift.py"
taskset -c 8-15 cargo das art "$T/medlift.pack" most=1000000 pixels=6000 "$A/medlift.py"
sg render -c "taskset -c 8-15 env SIZE=868 python3 $A/medlift_views.py"
sg render -c "taskset -c 8-15 env SIZE=456 python3 $A/medlift_views.py swivel ramp-cycle gear breathe boarding ray"
export DAS_ART_OUT="$PWD/$T/medlift"
taskset -c 8-15 env RIDERS=1 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 \
  -P tools/art/blender/run.py -- "$A/medlift_check.py"
taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 \
  -P tools/art/blender/run.py -- "$A/medlift_reduce.py" 650000
```

The last command makes a lighter GLB from the saved master. The number is an approximate target for the control meshes before splitting the largest polygons for UV repetition. Use the same command with `medlift.py` and no number to regenerate the master on an art cache hit. The fitting test with RIDERS needs the Breaker master beside the Medlift folder.

### Engine rounds

Each pass included the 25 m view, the shadow against the sky and half-metre inspections. All five private references informed the proportions, engine orientation and read against the sky. No part of those pictures is in the asset.

1. 287,630 triangles. The broad front, pods and split tail read like 01. Too much overlap underneath from that angle, a plain belly and an empty pilot station. Lowered the sky camera, added keel panels, cockpit controls, auxiliary compressors and recessed stators. Reconnected handholds, pilot armrests and intake collars.
2. 542,182. The warm exhausts and fork show up as in 02 and 03, with a much heavier boarding end. The cowling, wing roots and gear needed work. The first seated-suit test caught the wing roots in the front pair and the door at the back. Moved the roots out and rows forward, reset the seat pans and retracted the harnesses. Moved the gear stop clear of the keel.
3. 608,708. The downward wings and fat central mass hold at 25 m. From 04 the beam should read as light. A solid pole, undressed gate and loose rings and instruments were the worst. Split the beam into converging rays with a moving focus, fitted crash rails and hinges and reworked the intake, gauges and seat welds.
4. 820,486. The banks of seats, ramp and latches held up. The paired intakes were less legible than 01. The front bulkhead was bare, the underside rails went 28 mm into the ground and the new shoe brackets touched the deck. Added demister intakes and a first-response cabinet, shortened the rails and reset the gear. Checked the four sides and four boarding frames in the Blender extension on a copy of this master, then closed it.
5. 995,366. The front sweep and twin exhausts survive as a black silhouette. Against 03 the gap between the booms closes too soon. The half-metre seat belt was flat, the hub lacked oil at the bolts and the gate number was reversed. Recut the inlay and added woven webbing and a dedicated bearing finish. Narrowing the cabinet kick plate missed the actual source of two boot contacts. Recessed the low hinges and moved them higher.
6. 995,586. Closest to 01 in flight, with the fork and twin outlets of 03 visible against the sky. The latches and oily bolt seats catch the light at 0.5 m. A darker core through the cockpit would help. Still short of the reference in the gap between the booms, the brilliance of the exhausts and the softness of the healing light. The unclipped rear shot confirms the number reads 18.

### Fit and movement

The heads of the seat bones are at x = ±1.853, y = 1.81 m. Seat pitch is 2.13 m. The whole articulated Breaker control mesh in the fitting pose measures 2.089 m across. This gives 41 mm between neighbouring suits and about 1.90 m clear between the opposing toe tips. The boarding gap is 2.92 m inside the guide strips. The deck is 1.218 m above ground. The ramp swings a little under 113 degrees from vertical. There is no simulated rider, seatbelt fastening or walkable collision hull in this art pack. Those need game code and the rider's own seated take. The fit test treats riders already in their seats and says nothing about turning a fully loaded suit in a crowded aisle.

The control mesh audit samples nine positions per fan, leg and ramp stroke against the fixed body. It ignores the drive mounts, light shaft and contacts between moving pieces. The hinge barrels bed into the sill and the top strut castings into the deck. The other parts must clear. It cannot rule out contact between samples or while blending actions.

The importer sees the lowest landing shoes as walking feet. It reports 0.6 m/s on gear and tilt takes with no forward translation. Play those by time. Cruise has actual forward travel of 56 m in two seconds, which import removes for playback in place at 28 m/s. Hover uses a 3 s loop with 93 mm of vertical travel each way. Board uses 4 s to swing the pods, drop the feet, settle and open up. Open and close are 1.8 s each. Lift and lower are 1.5 s each. Heal is a 2 s extension and return. The hot strands and terminal rings are emissive geometry with a fixed reach, so the game would need to aim and scale the effect to a patient. The cab is open between the mullions. Transparency in the engine is per item, so I left the aperture open to show the controls and pilot seat.


### Measurements

Ryzen AI MAX+ 395, cores 8–15, Blender 5.2.6, GPU engine pictures. The compressed master is `~/.local/share/claimfall-models/medlift/medlift.blend`, 14,964,741 bytes. 979,188 triangles in the control meshes, 15,278,880 evaluated at render settings, including two live SIMPLE subdivision levels and fine displacement. Render levels stay on and viewport subdivision is off. The master stores the rig, source scripts and base materials. The exporter builds fresh PBR maps on the control geometry. High-frequency master displacement does not get baked into these.

39 s for the final Blender pass, 20.6 s for import. The 998,528-triangle GLB produced `target/outfit/medlift.pack` at 22,232,318 bytes, with 995,586 / 398,234 / 248,586 triangles. The count keeps the turned compressor housings, separate vanes, instrument bezels and eight complete seat assemblies. Rest dimensions are 14.01 m long, 12.98 m wide and 6.58 m tall. 22 bones including eight seat markers and the pilot, ten takes.

21 materials. 18 sets of three 1024-square maps shared across the whole bus and three 4 × 4 normals for the lights. The importer gives 797 px/m at the cast bearing, 1,076 on side paint, 1,115–1,281 on the big metal and tread fields and 1,785 on the belts. A brushed close-up overlay covers the sheet, deck, castings and paint. Art check assumes one square per construction group before the finish pass and flags soft groups. The numbers above are after the actual UV mapping. The first large tiled faces failed import with `a picture repeats more than 4 times across one triangle. Cut the triangle up`. The local finish script now splits long faces on a grid at 3.94 repeats. No changes to tools/art.

### Seven checks

1. `outline.png` shows both views beside the two suits and the Anvil. The wing leading edges and separated engines give direction. The tail aperture is distinctive in plan and becomes a slit under perspective.
2. `grey.png` keeps the intake throats and cabin dark. The central deck, wing sheets and nacelle sides stay quiet. The ribs and vents crowd the area above the pilot. At near-vertical sun the spine reflects enough light to lose some of its shape.
3. `colours.png` contains native 60 m crops. Blue, red, teal and yellow read. The two wing fields and two pods dominate. Only the grey-white livery takes tint. All other materials carry `keeps`. The clear-coat scuffs still take tint. The bearing oil, bare hardware and seals stay fixed. The control-mesh projection gives 18.2% side colour from above at 44 degrees and 4.0% directly below.
4. `detail.png` isolates a recessed hex and concentric steel lips. These say mine machinery, but a crop of the webbing alone could be from any bus.
5. `inspection.png` covers the inlet, swivel, harness, shoe, cockpit and ramp at half a metre. The plain gauge and rubber sole are the weakest. Wear repeats on the long members and the cab still needs glazing.
6. `family.png` compares finishes with Roughneck, Breaker and Anvil in the same light, vehicles reduced to fit. The alloys and yellow hardware belong together. The bus has less grime on the travelling surfaces and less yellow than the two suits.
7. The swept front, two rotating pods, low screen and joined booms carry the recognition. The boarding end, brake shoes, numbered webbing seats, quarry warning plate and demister arrangement belong to this airframe. The central body is deeper and more rectangular to clear the armoured passengers.

### Verification and playback

About 32 minutes on the same machine for the bus, including pictures, films, fit and reduction tests. Final art check gave 0 loose of 3,454 pieces in 30 groups and 0% flat and empty. No seated-body contacts at any of the eight stations in the final master test. The ramp tip stopped 0.19 mm above the floor. The nine-position sweeps only found the hinge and strut seating contacts described above. The 650,000 test produced 683,254 triangles after cuts with all 22 joints and ten movements. I checked the reduced GLB data only. Pictures and films use the full pack.

See `target/outfit/medlift/portrait.png`, `inside.png`, `inspection.png`, `motion.png` and the individual level-zero shots in that folder. `boarding.gif` shows the combined take. `swivel.gif`, `gear.gif` and `ramp-cycle.gif` reverse the outward frames for the return. `breathe.gif` shows hover and `ray.gif` shows healing. I checked sampled frames of all six. The landing and deployment GIFs hold their end positions briefly. `target/outfit/anvil/deploy.gif` uses 33 samples of deploy over four seconds from the revised steel pack. The Breaker films in `target/outfit/breaker/` are `sprint.gif`, `loop.gif` and `fire.gif`. The newer stills and `review.png` in the Anvil directory supersede the earlier steel sheets.

## Medlift revision and Outfit edge audit

Two passes on the same Ryzen AI MAX+ 395, GPU shots on cores 8–15. First, replaced cloud modulation with quiet off-white sprayed skins over bare edges and reduced alloy variation. The livery, lamp bodies and seals stay separate. The floor gets boot-shaped tread wear, the intake bearing has an oil map centred on the bolt circle and the rear exhaust collars are blackened. Added four belly lamps. In the first pictures the yellow sill got lost, the return paint was hard to see below the wings and the cab looked empty. Second, extended the colour, lowered the sill and added straps on the pilot chair. The dark underside still swallows some blue against the sky. Under-wing paint went from 4% to 10.8% of a bottom projection. Team area from above is 18.7%. See `medlift/below.png`, `belly.png`, `glass.png`, `aisle.png` and `family.png` under target/outfit.

The revised pack has 23 finishes. Import reports 669 pixels/m on the windshield, 797 on the bearing, and 1,066–1,785 on the other surfaces. The new master is 15,114,831 bytes. The two pairs of thin panes use a cutout with edge marks, wiper arcs and reflected bands. At 0.5 m the bands look too hard and can pick up tint. The glTF importer reports “the material windscreen can be seen through a little. It gets holes instead, where it is less than half there. For glass, set Item::clear in the game”. Body::clear affects the whole mesh. The pack needs per-material transmission with a clear reflection to show real glass and opaque cabin fittings together. The extra byte in the packed vertex also selects just one of holes, keeps and the close pattern. The exporter requests both keeps and the close overlay on fixed panels, but import gives keeps priority. On the livery the close pattern survives. The older overlay claims above describe authoring intent.

987,628 control triangles, 15,408,320 evaluated, 977,797 GLB, 974,766 / 389,910 / 256,610 packed. 21,668,955 bytes. 0 loose of 3,475 pieces. No new hits on the eight seated suits or the gear sweep. The Medlift pictures and films have been replaced.

### Check the packed motions

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
taskset -c 8-15 sh "$A/review.sh"
taskset -c 8-15 "$T/review/out/release/yard" edges "$T"/{roughneck,breaker,anvil,medlift}.pack
sg render -c "taskset -c 8-15 python3 $A/films.py fleet"
```

The standalone review program uses the repository's own asset reader, pose evaluation and renderer. Its manifest and build go in target. Every packed level, every triangle edge including shared edges, after import. A pair attached entirely to one bone has length ratio 1 by rigid motion for every time. All other pairs are measured at 120 Hz including end frames. This is a sampled check between keys. I inspected rear and overhead frames for all takes in the sheets `sweep.jpg` next to the paired films in each model's `checks/` folder. No pulled wedges.

- Roughneck and rifle have rigid edges and no embedded takes.
- Breaker stand, walk, run and shot each peak at 1.000000. Both Anvil forms including deploy, stow and recoil also give 1.000000.
- Medlift hover 1.000002, cruise 1.000003, flight, land, open, close, lift, lower and board 1.000000. Heal peaks at 30.262644 on the light shaft between base and projector, intentionally extending from 0.19205 to 5.81205 m. Its solid parts remain at 1.000000. Full report in `target/outfit/edges.log`.

## Muster Hall 17

The front is the negative Z face. The two rising blocks carry a roof fan apiece, a working shutter under each lift engine and a pair of pinned legs. A bridge folds over the closed main door. One camera can go all the way up the bridge, through the issue room and around the end of the screen to the reactor. No cut or change of scene. The gate slides sideways into pockets. A second way in climbs six steps on the positive X side under the engine fairing. The shift sign belongs to this quarry, as do the drawer numbers, the sign-out ledger, the tethered pencil and the air bottles. Two drying suits hang between shut locker doors. A rifle from the Roughneck tooling lies across the counter in yellow rests.

### What changed in the pictures

Engine level zero throughout. I compared the three supplied views with the street, roof and close views. My main cues were the forward pair of overhangs, the raised vents at the back and the pads showing beyond the body.

1. At 164,140 triangles the massing and band lights read. The vent caps looked solid, the side door was low and the counter was empty. Cut louvres, raised the door and built up the issue room.
2. At 307,728, the row of lockers, sign and bypass gave the building a scale. The sliding leaves ran into their pockets, the tower came into the press bay and roof colour showed through the ceiling. Changed the door returns, narrowed the bridge and reshaped the underside of the blocks.
3. At 759,088, the fin pair read from above but 17 was inverted, the benches and weapon rest lacked support and the core could be seen from the side. The old screen missed 1 of 57 front rays and 40 of 57 side rays. Turned the plate, added feet, lengthened the screen and shifted the bench out of the walking line.
4. At 874,774, all four pads and the folded bridge held together in profile. The ignition ring came away from its nozzle, four rings lacked backing and the new screen hid the works from the camera. Replaced the moving light with fixed luminous sectors behind a rotary shutter, seated the bosses and brought the camera into the room.
5. At 971,194, the vents read well in the distance and the office was lit through the gate. The breast blank was a featureless lump, the die stopped too high and the upper service lids were nearly buried in the paint. The swept contact test also caught the end of a foot against a stair rail and a press rod through the ceiling during preflight. Reduced front travel to 33 degrees, retained 54 at the rear, and matched the rod and sleeve to a 691 mm stroke.

6. The press now closes on the turned collar of a two-piece chest over a mandrel. The recessed service doors, paint returns, drain slots and light on the rear of each fin break up the two roofs. Above, this comes closest to the stance of 01. The front has to be more open to admit a squad. From the rear the grille bays look too alike.

### Assets and build

Ryzen AI MAX+ 395 on cores 8–15, Blender 5.2.6 with eight threads, GPU for the level-zero engine shots. The compressed master at `~/.local/share/claimfall-models/muster-hall/muster-hall.blend` is 15,629,857 bytes. 1,016,044 control triangles, 15,820,944 evaluated at render settings with live subdivision and shallow displacement. The detail count includes subdivision of flat stock. The builder keeps viewport subdivision off, packs the source texts, reloads the saved controls, reduces those, then generates the maps. The displaced finish is procedural in the master. The field version uses fresh normal and material maps without a bake of the displaced mesh.

- Final 53 s Blender export, 20.2 s import. 915,000 target before cuts for texture repetition, 974,846 GLB triangles, 971,536 and 388,614 packed. 21,213,473 bytes for both shapes in `target/outfit/muster-hall.pack`. I kept the individual shutters, studs, fittings, rifle, lettering and work spaces at this size. No change to the engine or its limits.
- 23 finishes. 21 sets of 1024 colour, roughness/metal and normal with two 4-pixel lamp normals. The counter book has its own projection, ring and clip dirt. The importer reports 1,045–1,192 pixels/m on shared materials and 1,923 on the book. The art checker estimates a single non-repeating unwrap per group before export, as low as 20 pixels/m. These materials use metre-based repeats after that check. The same overlay limitation as the Medlift applies. Only the livery takes side colour. The letters, bolts, seams and hazard bands are separate surfaces.
- The visible shape measures 21.999 × 17.995 × 12 m at rest including the deployed apron. Two rooms share a deck 1.10 m above grade. 4.74 m floor to slab, with lamps and pipework below it. The main opening is 7.2 m across and about 4.1 m clear. The stair door is 1.50 × 2.40 m. The rear screen leaves a walk-round gap of about 2.46 m on the stair side.
- The `muster-hall-walk` shape in the pack has 780 triangles. Floors, steps, stairs, pockets, walls, cover, machinery, feet, bridge and door leaves share the same origin, 16 bones and six takes. The coarse envelope spans 20.85 × 17.44 × 11.32 m. It leaves out small projections, fills the turnstile bay, simplifies the feet and treats lockers and machinery as solid. The bypass stays open. This is a separate shape for game code to select. These art scripts do not implement movement, hit tests, lights, the alarm or damage rules in the game.

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
D=$T/muster-hall
mkdir -p "$D"
export DAS_BLENDER="$PWD/$T/blender" DAS_ART_OUT="$PWD/$D"
taskset -c 8-15 cargo das art check "$A/muster-hall.py"
taskset -c 8-15 cargo das art check "$A/muster-hall-walk.py"
taskset -c 8-15 cargo das art "$D.pack" most=1000000 pixels=6000 "$A/muster-hall.py" "$A/muster-hall-walk.py"
taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 -P tools/art/blender/run.py -- "$A/hall_check.py"
taskset -c 8-15 env WALK=1 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 -P tools/art/blender/run.py -- "$A/hall_check.py"
taskset -c 8-15 sh "$A/review.sh"
taskset -c 8-15 "$T/review/out/release/yard" edges "$D.pack"
sg render -c "taskset -c 8-15 env SIZE=868 python3 $A/muster-hall_views.py"
sg render -c "taskset -c 8-15 python3 $A/films.py yard hall tour"
taskset -c 8-15 python3 "$A/hall_sheets.py"
```

The Blender wrapper runs `~/.local/bin/blender -t 8` with the supplied arguments. Use `hall_reduce.py 650000` in place of `hall_check.py` to export a lighter GLB from the existing master. The yard run needs the four other Outfit packs in target/outfit. The sheet script uses Pillow, DejaVu Sans Mono and the earlier Outfit silhouette images. The stills driver needs Roughneck beside the hall. The engine lights in the issue room and works are review scene lights placed at the model's fixtures. They must be placed by the game for the same look.

### Looking at the set

1. On the small black sheet the wide stance, front apron and double fins separate this from the two free-standing vehicles and the troops. The rear legs merge with the body at a high angle.
2. In neutral grey there is a dark well between the two light caps. The caps, vent sides and ramp give the eye a rest. The seven tenths is a visual judgement. The air return on the back is too repetitive.
3. Blue, red, teal and yellow are legible at 60 m. The two roof fairings and fin accents occupy 19.0% of a front high orthographic projection. Yellow is closest to the fixed safety paint.
4. The yellow rifle cradle, rolled edges and recessed steel fasteners look like mining equipment even in isolation. On the broadest brushed pieces the grain starts to look crosshatched.
5. Half a metre from the weapon on its rest, turnstile, register, suit, press, roof grille and outside hinge, the lamp fittings and steel read better than the soft parts. The two unoccupied shells are much simpler than a Roughneck. The repeated signatures and very clean locker doors betray the procedural work.
6. The yard groups all five at true scale including both tank forms. The 1.9 m Roughneck is the scale figure. The bus is lighter than the hall and the two share lamp colour, castings, dark gaps and livery. The troops have much finer edge damage than the building.
7. Beside the private images the raised backs, squat foreparts, two fins and illuminated brows are the strongest match. The side steps, numbered shift, civilian queue, open bypass, mine fittings and the cut through to the counter belong to this hall. The back and the undersides still look too new.

### Checks on movement and access

Eight roof bolts sat beyond the edges of the yellow mounting strips on the first assembly in round six. Reseated them and rebuilt. Final art check reports 0 loose of 3,802 pieces and 0% flat and empty. The walking shape has 0 loose of 65 and 16% flat and empty, deliberately plain.

The door takes run for 2.5 seconds. Launch folds the ramp before the feet tuck, opens the two eight-sector shutters, rises 2.35 m and draws the pads in level. Dock reverses that in four seconds. The suit press cycles in 2.8 seconds. The turnstile advances a third of a turn in 1.6 seconds. These are separate clips. The sliding doors are shut for lift and landing. The light comes from behind mechanical shutters, with no stretching flame mesh.

- In `target/outfit/muster-hall/edges.log`, every packed edge belongs to a single bone at every level of both shapes. Open, close, launch, dock, press and pass all peak at 1.000000. 2,914,608 edge visits on the finest visible level, 1,165,842 on the next and 2,340 on the walk shape.
- Thirteen sampled positions per forward stroke in the saved control meshes. Remaining contacts are at the ramp threshold, the sliding rod inside the press head, shutter rings inside the nacelles and leg bearings in their housings and feet. The coarse shapes also overlap inside the gate pockets. Rear and overhead shots complement this test. These checks cannot rule out contact between samples.
- Tested 131 positions from the apron round the screen, plus 56 on the side approach, at four heights with a 0.39 m radius up to 2.30 m. The first end position missed that allowance by 22 mm on the square reactor proxy. Moved the endpoint out 165 mm. Both paths now clear in both shapes. The side route approximates foot height on each tread. Of 57 rays per opening aimed at the core from eye level, the frame stops all 57 at both entrances in both models. These are path and sight samples. A game test with actual players, arbitrary firing angles and crowding remains to be done.

### Pictures and playback

About 40 minutes for the hall including the two full film runs. See `target/outfit/muster-hall/`. The standard level-zero shot is `standard.png`. The yard renderer supplies additional cameras, lights and multiple models in one exposure. See `yard.png`, `portrait.png`, `street.png`, `inside.png`, `inspection.png`, `neighbours.png`, `grey.png`, `colours.png`, `detail.png` and `proxy.png`. At 25 m the open mouth loses the counter unless the room lights are on.

I inspected sampled frames in all seven final films and the rear and overhead pairs for each take. The 11-second walk at 1.70 m above the ramp and deck is `walk.gif`. It follows the free lane around the unused turnstile. `gate.gif` plays the opening and reverses it. `checks/close.gif` plays the closing clip itself. `ignition.gif` shows the shutter uncovering the lights, which are small in `lift.gif`. `landing.gif` shows the feet returning to the ground. `mill.gif` and `turnstile.gif` show the two indoor mechanisms. See `checks/` for all paired films, `sweep.jpg` for three samples of each. The gate's rear camera is inside the hall. The roof hides the leaves in the overhead view. For the press the high camera looks down at 65 degrees to see past the ram.

## Second shift at Hall 17

The first yard shot showed how badly the smooth boxes lost scale beside the Medlift. Changed the exterior in three rounds, on the same Ryzen AI MAX+ 395 using cores 8–15. The street, 25 m, high view, sides, rear, underside and close views are engine pictures.

1. At 907,068 packed triangles the two raised vents, illuminated brows and skinny rear fins still read against the three supplied pictures. Breaking the long light bars into little glazed bays, adding the access stair and a roof walk with 1.05 m handrails gave the front a human measure. The front intake tags were loose, the stair stringers dipped below grade, the back of the coolers looked blank and the rain had yet to touch anything. The cable drum sits under the intake opposite the new stair. One of the two bumper channels is pushed back and down at the corner.
2. At 961,622, the bolted hatches, cooling units, louvres, ladder and twin pipe runs under the keel gave the walls the smaller rhythm of the supplied views. The small steps, work signs, two sealed 2.4 m service leaves and the open stair entrance make it a pit building. Reattached the labels and lifted the stringers. The locker suits have split breast armour, a vent, a caged visor, mine lamp, flared shoulders and armoured cuffs. In the pictures the centre lane was almost black with reflections, the rain repeated on even the small metal faces and the entire floor shared one soft texture.
3. Matched the traffic map to six separate floor regions. The walked lane and ramp still pick up boot dirt, with less mirror shine. The maps use the filmed route, the path to the stair and the turn along the counter. A dust line follows the skirting and machine footings. The counter rail is worn through along the top. Split out small exposed metal faces on the side-coloured casings, varied the lintel streaks and reduced their contrast. The upper panels have a paler coat. Foot grime stops at a common height and the nozzle blackens towards the outlet.

The importer caps `most=` at 1,000,000. The hall field target before UV cuts is now 897,000. The new surfaces share maps between similar pressings with UVs registered to each separate part after reduction. The rain is an approximation of drainage from the lip and common fastener stations. It does not follow every actual bolt. Most of the steel keeps its colour, including the individual exposed bevel faces. Fine scratches and chips within tinted paint maps still receive the team's colour. The engine's packed material flags have the limitations described above.

### Revised hall figures and checks

- `target/outfit/muster-hall.pack` is 36,736,978 bytes. 1,168,608 control triangles, 18,251,344 evaluated in the compressed 17,971,889-byte master, 976,706 GLB and 972,570 / 389,028 packed. The 780-triangle walk model and animation timings are unchanged. 128 s in Blender, 36 s to import. Dimensions are still 22 × 18 × 12 m including apron.
- 38 finishes including two lamps. 108 maps of 1024 plus two 4-pixel lamp normals. Import reports 1,044–1,200 pixels/m on most shared stock, 1,923 on the book, 896 on the counter rail, 468–528 on the weathered team panels and 180–181 on the floor. The floor is softer up close than the surrounding fittings. The maps on the roof and flanks rely on the close overlay for fine relief.
- Art check on the revised assembly gives 0 loose of 4,705 pieces and 0% flat and empty. Unchanged contacts on the 13-step sweep. The 131 gate and 56 side approach samples cleared again. No open eye-level rays to the core from either entrance. All six takes give 1.000000 at every packed level on both shapes. See `muster-hall/edges.log` and `audit.log` in target/outfit.
- The silhouette still shows the two stacks, fins and ramp beside the other four. In grey the dark central passage survives, though the rear towers still have large clean areas. The roof reads in all four colours at 60 m. The team field measured 18.65% on the high projection of the controls. The yellow gun rest and steel edges still identify the maker in the small crop. At half a metre the register, fan guard, hinge, tool rest and helmet hold up better than the counter scratches, which stretch along the rail. From 25 m the ladder, stair and lights help most. The roof and ramp give a clearer indication of scale than the front intakes, which still feel oversized. The lighter Medlift and darker hall have the same metal fittings and colour breaks. The overhanging pair of housings and bank of lights carry the resemblance to the reference. The stair, reel, pipe runs and public entrance give the building its own purpose.
- See `maintenance.png`, `wear.png`, `inside.png` and `colours.png` in `target/outfit/muster-hall/`. The new closed maintenance leaves and roof ladder are scenery. The actual secondary entrance is still the open stair door. The coarse shape omits the new exterior service fittings.

## Medlift after a shift

Two paint passes on the same Ryzen AI MAX+ 395 with Blender 5.2.6. The first put scuffing on the boarding door and yellow guides, chips on the leading edges, dust behind belly ribs, carbon on the rotating outlet and a wash under the tail. The rescue livery stayed light. The engine pictures showed large triangular chips on the turbines and repeated long runs on the sides. On the second pass I limited the individual metal chips to small bevel faces, cut back the secondary rain streaks, softened the grime around the exhaust collar and narrowed the bright marks on the windscreen. The door still has the most obvious damage.

**Glass.** The build reports “the material windscreen can be seen through a little. It gets holes instead, where it is less than half there.” In `tools/import/src/gltf.rs` a textured glTF BLEND material gets a 0.5 alpha cutoff. The game can set transparency on the whole item, which would include the cabin and hull. The importer and renderer need to preserve a per-material blend mode and draw the glass with partial transmission and view-dependent reflection over opaque seats and controls. Today the seat shows through cutouts. The bright bands and wiper arcs are fixed to the pane and break into dots close up. See `medlift/glass.png`.

### Figures and checks

- Compressed Medlift master 15,175,245 bytes. 987,628 control triangles, 15,408,320 evaluated, 977,797 GLB, 974,766 / 389,910 / 254,304 packed. 12.98 m wide × 6.58 high × 14.01 long. 22 bones, ten takes. Blender took 35 seconds and import 25.6 seconds. `target/outfit/medlift.pack` is 29,728,430 bytes.
- 36 finishes including the cutout, with 97 maps of 1024 and three of 4 × 4. The importer reports 442–685 pixels/m on exposed ivory panels, 619–632 on livery, 631 on the door, 310–672 under the belly and 282 on the tail wash. The bearing has 797, the straps 1,774–1,785 and the ramp guide 2,041. Only the three livery materials take the side colour. The fixed surfaces rely on their maps where the keeps flag takes precedence over the overlay.
- Art check reports 0 loose of 3,475 pieces and 0% flat and empty. The nine-position sweep finds the through-pin and the four strut sockets. The ramp tip finishes 0.19 mm above ground. No rider intersections reported at the eight stations. These are sampled fits with a posed Breaker.
- Rechecked all five packs with the edge test. See `target/outfit/edges.log`. The largest solid ratio is 1.000003 during Medlift cruise. Hover is 1.000002, boarding 1.000001 and all other solid ratios round to 1.000000 on this ship. The extending healing beam deliberately reaches 30.262644 times its stowed length. The hall and walk shape peak at 1.000000.

1. In the black line-up the wide nose, two drums and open tail distinguish the bus from below.
2. In grey the light hull holds together over the dark cab, joints and nozzles. The roof has room to rest the eye.
3. All four tints read at 60 m on the engine shells, fins and nose wings. The control projection has 18.67% side colour above, 10.79% below. The underside still loses colour in shadow.
4. The hex recess and bright machined ring look like the yard hardware, though the small bearing crop could belong to another industrial vehicle.
5. At half a metre the scratched yellow guide and door have much stronger material contrast than the soft dust under the hull. The glass is the weakest surface. Some scuffs repeat on the paired roof housings.
6. In `muster-hall/yard.png` the pale bus stands out from the gunmetal vehicles while the intake lips, lamps and paint breaks go together.
7. The broad front, high tail and swivelling engines still carry the resemblance in the supplied view. The work-bus interior, worn threshold and eight numbered seats are what sets this one apart.

### Playback of the revised pair

Rebuilt the family view, the 13 main films and the 16 paired views. I checked samples of all of them. In the walk the boot trail is clearer on the approach than at the turn past the open bypass. In the launch view the stair below the front service door stays down as the hall lifts. It is fixed to the frame. The leg motion is clearer from behind and the shutter lights need the close view. I saw no new stretched faces or jumps in the samples. In flight the scuffs turn with the engine shells. The gear movement and the hover are subtle in the wide views.

Use the view commands above, then run these after building the yard renderer. The intake source is now separate from the combined wear sheet. See `wear.png`, `sweep.jpg` and `checks/` in both output folders. The tour is `target/outfit/muster-hall/walk.gif` and the approach and ramp sequence is `target/outfit/medlift/boarding.gif`.

```sh
sg render -c "taskset -c 8-15 python3 $A/films.py yard bus hall tour"
taskset -c 8-15 python3 "$A/hall_sheets.py" bus
taskset -c 8-15 "$T/review/out/release/yard" edges "$T"/{roughneck,breaker,anvil,medlift,muster-hall}.pack
```

## Roughneck on the move

Use `target/outfit/roughneck.pack`. Play `roughneck` and `roughneck-rifle` at the **same origin, yaw, take and time**. The rifle already follows the wearer. Parenting it to a hand would apply that motion twice. Drive the wearer forward by the packed pace. The importer removes that travel from both shapes. The paired rig with NLA tracks is in `~/.local/share/claimfall-models/roughneck/drill.blend`, beside the two compressed modelling masters. This is an asset and playback test. Game code is unchanged.

| Take | Seconds | What to look for |
|---|---:|---|
| idle | 4 | Two breaths over one slow transfer of weight |
| walk | 1.2 | 1.35 m/s, 21 frames of support per boot in 36 |
| run | 0.533 | 6.5 m/s, 3 in 16, lift the rear heel to clear the ground |
| sprint | 0.467 | 8.775 m/s, 2 in 14, more forward lean and higher carry |
| aim | 0.8 | Turn into the stock. Hold the end pose for standing aim |
| fire | 0.1 | 47 mm rifle stroke first, then shoulder and hips |
| reload | 1.2 | Roll the gun out. The magazine clears the well by travelling 285 mm down and 31 mm back on nested slides, then seats again |
| fall | 1.5 | Buckle at the knees, land on the pack, rebound and settle |

`numbers.toml` gives one speed, 6.5, and the 0.1 and 1.2 second weapon timings. I used that speed for the run per STYLE, chose the slow walk and used 135% from RULES §12 for the sprint. The reload uses the same captive magazine throughout. Both gloves follow a common carrier. The arm slides in its shoulder bearing and the shoulder cap trails the arm swing by about 62 ms. The 17 Warden names remain, with adjusted pivots and parenting, a root, a carrier and two independent shells. The gun has six bones including a ground marker so the fall does not give it a walking speed.

### Five film rounds

I examined successive front, side, rear and overhead frames from the engine. The first four sets are in `target/outfit/drill/r1` through `r4`, with reduced geometry and no finish bake. The fifth is in `target/outfit/roughneck/drill/`, in colour at level zero. The ground marks are 0.5 m apart.

1. The muzzle left the frame, armour crossed at the shoulders, and greaves dipped 34 mm below the floor. The reload pulled a glove 1.53 mm off its grip.
2. Widened the view, lowered the bearings, changed the socket and put both gloves on the carrier and the boots on the moving root. The shoulders cleared. The high knee still caught the hand, the bracer touched the chest and the sprint dipped 13.6 mm.
3. Raised the carry, tucked the knee, lifted the heel and turned the torso 63 degrees into aim. The knee cleared. A bracer still brushed the armour and the shin dipped about 5 mm.
4. Pushed the running carry forward, compressed the heel ram on roll and delayed the caps. The key poses cleared. From the side the landing needed to settle onto the pack. The standalone gun also picked up spurious travel during the fall.
5. Adjusted the impact and added the gun's ground marker. Repeated the checks on the packed meshes between keys. The close view in `feed.gif` shows the full stroke. `cycle.gif` shows aim, five shots, reload, two more shots and lowering at real speed. `fire.gif` slows the shot to one sixth speed.

**Weak points.** The run and sprint are similar in outline and ground contact in the sprint is very short. Aim is offset from the eye. Recoil is clearer in slow motion. The boots stay flat through the fall and the gun remains high over the body, so the landing still looks braced. The old combined `carry` export is only for the earlier static study. Its old forearm pose clips the revised bearings. The initial build log counted 62 and 41 triangle contacts there. I changed `_fit.py` to test the actual first idle frame and rechecked the reduction. Only the intended grip contacts remain in that test.

### Measurements

Shared Ryzen AI MAX+ 395 on cores 8–15, Blender 5.2.6, engine GPU playback. The suit has 1,218,240 control and 15,986,602 evaluated triangles. The rifle has 154,788 and 2,402,896. Art check found no loose parts among 4,479 suit and 445 rifle pieces, both 0% flat and empty. See `art.log` and `check.log` beside the films.

- The engine supplied transforms at 120 Hz. Maximum planted displacement on the controls and finest packed mesh was 0.0004 mm, grip centre error 0.0107 mm. No floor penetration to 0.001 mm.
- Tested both caps against chest and head at 120 Hz for all eight takes on all eight packed suit levels. All 64 sweeps cleared. At level zero also tested bracers against chest, receiver, caps and shins, gloves against shins, and receiver against chest and head at each 30 Hz key. These samples cover authored takes. Arbitrary blends between takes are untested.
- Across all 15 suit and rifle levels every edge has both vertices rigidly bound to one bone. Maximum length ratio 1.000000 across all eight takes. Across all five packs the largest solid ratio was 1.000003. The Medlift's extending healing light still stretches beyond 2. See `target/outfit/edges.log`.

### Level changes across the Outfit

Rebuilt from the new Roughneck export and the other four accepted GLB sets with the importer on `633c3e0`. The Medlift windscreen is unchanged. Sizes in bytes under `target/outfit/` are 41,936,334 for roughneck.pack, 43,941,354 for breaker.pack, 95,228,201 for anvil.pack, 32,863,896 for medlift.pack and 41,815,718 for muster-hall.pack.

I compared 49 pairs across 57 levels. See `target/outfit/range/NAME.jpg`. Each row shows both meshes at the same nominal level boundary in metres, first blue, then black. I forced each level in the engine to avoid the runtime hysteresis. The black view overrides the vertex colour in a separate display mesh and thresholds the result. The near views widen to fit. Distant shots use a centre crop from the equivalent of a 1440-line view at 0.9 rad vertical angle. The last value per shape in the raw `.ranges` files is the visibility limit.

| Shape | Triangles first → last | Change distances in metres | What changes |
|---|---:|---|---|
| roughneck | 879,252 → 2,207 | 1.07, 4.92, 10.54, 34.19, 54.10, 84.18, 96.55 | Face and stack highlights shift first. The gap at the arm narrows. The exhaust holes and small marks go before the shoulder domes and long gun. |
| roughneck-rifle | 153,646 → 627 | 0.90, 3.54, 12.89, 24.74, 46.19, 59.33 | The slots and sight lose glints. The muzzle and grips persist in black until the last few pixels. |
| breaker | 981,990 → 3,905 | 1.66, 8.91, 34.65, 57.65, 97.10, 101.64 | Little change in the first two beyond the rim and fasteners. The lifting hoop closes and the drill ends merge with the fists. The two blue drums stay distinct. |
| anvil | 976,442 → 843 | 9.84, 24.46, 64.58, 134.61, 182.11, 311.40, 416.88, 581.78 | The first pairs are very close. Bars on the pods disappear, track openings close, the short barrels merge into the turret. The last outline is a wedge. |
| anvil-planted | 976,394 → 836 | 9.84, 24.43, 69.94, 137.42, 186.30, 328.42, 484.68, 558.05 | Wheel gaps and brace rods thin out and the split muzzle fills. The spread pods and raised gun keep it distinct from driving at the final change. |
| medlift | 974,766 → 2,388 | 4.76, 12.65, 71.07, 172.62, 274.55, 523.37, 782.77 | The underside blue is weak even on the first pair. Fan vanes flatten, the discs change brightness and the tips lose paint. Both drums and the tail stay readable. |
| muster-hall | 972,570 → 1,426 | 17.79, 87.46, 234.25, 484.48, 687.59, 1,206.82, 1,732.62 | Roof rails fade before the stacks. The light band on the ramp changes near 484 m and the nearest foot loses definition. Two blue patches and the stacks last longest. |
| muster-hall-walk | 780 | none | Single level for the walk surface. |

### Repeating the review

Use the Blender wrapper described above. The remaining packs use the same `most=1000000 pixels=6000` options on `cargo das import` with each shape's GLB.

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
D=$T/roughneck/drill
Y=$T/review/out/release/yard
mkdir -p "$D"
taskset -c 8-15 cargo das art check "$A/roughneck.py"
taskset -c 8-15 cargo das art "$T/roughneck.pack" most=1000000 pixels=6000 "$A/roughneck.py"
taskset -c 8-15 sh "$A/review.sh"
taskset -c 8-15 "$Y" edges "$T"/{roughneck,breaker,anvil,medlift,muster-hall}.pack >"$T/edges.log"
taskset -c 8-15 "$Y" poses "$T/roughneck.pack" "$D" >"$D/pose"
DAS_ART_OUT=$PWD/$D taskset -c 8-15 "$T/blender" -b --factory-startup --python-exit-code 3 -P tools/art/blender/run.py -- "$A/drill_check.py"
sg render -c "taskset -c 8-15 env SETTLE=6 python3 $A/drill_views.py"
sg render -c "taskset -c 8-15 env SETTLE=7 python3 $A/range_drill.py"
sg render -c "taskset -c 8-15 python3 $A/range_views.py roughneck breaker medlift muster-hall anvil"
```

## First base

Built on e8dbfb0 on the shared Ryzen AI MAX+ 395, Blender 5.2.6 and engine GPU renderer, cores 8–15. See `target/outfit/NAME/r0` for the outline, numbered folders for the detail passes, `films/` for four simultaneous views and `edges` for all packed levels. Ground lines are half a metre apart. I reviewed frames of each clip including side, rear and overhead. The review driver compares all compressed mip bytes in pack order against Roughneck, Breaker, Anvil, Medlift, Muster Hall and then this group in build order. The counts include light materials. Only the private folder under `~/.local/share/claimfall-models/first-base/` holds comparison pictures.

### Rigger 63

- 2.81 × 2.61 × 2.54 m in XYZ. 678,676 control, 10,579,936 evaluated, 677,396 packed. 17,935,756 bytes. 23 skins, 22 exact reuses, one new opaque windscreen reflection. Art check found 0 loose among 2,555 pieces and 0% flat and empty.
- Outline beside the two soldiers showed twin towers and the long nippers, but the tools covered the feet and the intakes faced down. Widened the stance and tipped the intakes back. The first detail film caught a 188 mm penetration on landing and daylight in the torch. Raised the fall stop, lengthened the insert, added wear hardware to the exposed rear, suspension, grab and roof. On the second pass the cab stops 3.7 mm clear and the bit comes within 3.6 mm of the ground.
- Seven checks. The two stacks and open claw separate it in black from both soldiers. In grey the window is dark and the two arm sleeves mid-light. All four colours read at 60 m, weakest in yellow. The screw flange reads as mine hardware on its own. At half a metre the cutter, visor and tally board hold up, though the reflection stays fixed and mud is heavy on the twin toes. The hub and hatch work matches the Breaker. The loader proportions recall the supplied pictures. The guarded pit lamp, rear lunch tin and zero-day sign belong here.
- Seven takes. Idle, walk and carry at 1.08 m/s for the moving pair, run at 6, build, dig and fall. Loop dig twice per six-second job. The carry sample uses a small captive ore lump, stowed inside the body in other clips. It does not spawn a dropped game object. The walking soles stay level on the swing, the small torch is harder to see from overhead, and the fall still ends with feet planted. Sampled packed support drift below 0.001 mm at 120 Hz. Maximum packed edge ratio 1.000000.

### Site Office 06

`_office.office` builds both versions from the same coordinates. The permanent claims room, rear plant, stair, counter, 7.6 m sliding gate, launch ramp and four jacks stay in place when a different roof or shell function is supplied. Those hooks are for the Uplink and Fortified upgrades. The two sealed leaves on the front are service cupboards. The open door up the rear stair is the second way in, 1.84 × 2.4 m. Both rooms have 4.99 m headroom before services. Play open and close for the gate, launch and dock for flying, work for the turning cage with the gate open. The interior review uses warm point lights under the ceiling fixtures.

The outline showed the domed centre, squat corner feet and ramp beside the Muster Hall but the rear was blank. The first detail pass added jack boots, lamps, a time clock and counter. It showed a rib inside the rear room and too much bare steel on the brow. The second pass moved that rib out, extended the rear blast return and added window bays, maintenance hatches and the deposit slots. I stopped a build after more than four minutes assembling the controls and batched independent parts in `_pit.section`. The third pass seated the time card and floor strips, brought the outer walls clear of the internal panels, lowered the roof skin and added the switchgear and paperwork. Blender took 113 s for the detailed export. The master has 1,053,428 controls and 16,544,384 evaluated triangles. The shared steel and walkway read at roughly 1,100–1,200 pixels/m. The biggest weathered team fields are softer at 301–363 before the brushed overlay.

26.00 × 25.99 m, 14.00 m high, 958,122 triangles plus 924 in `site-office-solid`. 32,461,081 bytes, 24 slots, 23 unique skins, zero new. 0 loose of 4,970 pieces and 0 of 49 in the solid. Both meshes cleared 161 samples on the filmed walk and 194 on the rear route. The walls blocked all 984 eye-level test rays from each entrance on both meshes. These samples do not cover every possible shot. All five movements on each shape had maximum edge ratio 1.000000. See also `walk.gif`, `works.gif` and `motors.gif` in the films folder.

Seven checks. In black the dome, four feet and ramp separate it from the paired stacks. In grey the shiny forehead competes with the dark gate. At 60 m all four roof colours and the fan pair survive. The time punch is recognisable yard hardware by itself. At half a metre I like the punch, counter and cage latches better than the flat window lights. Compared with the Muster Hall it has matching windows and ironwork but much cleaner traffic lanes. The private comparison shows much of the same shoulder and roof mass, with smaller feet and a more rectangular brow. The counter and clock give this one a purpose. The rear stair stays out in flight, and the motor light looks flat from directly beneath. The coarse shell excludes small service steps and outboard trim.

### Bunkhouse 08

The fixed curb has retracting lock tongues. One moving deck carries the sleeping room, bolsters, drum covers, roof and both fan pivots. The two rotors counterrotate. Sink and rise each take 2.5 s, including the release and seating stops. Idle turns the fans. The front openings have safety bars and no transparent panes. There are four double bunks. This is scenery behind the window, with a closed staff door at the rear. The Bunkhouse has no playable interior per buildings.toml.

The outline beside the taller hall had too much side paint on the roof. After the first detail pass the bunks read through the opening but two deck skins flickered and the fan shafts needed support. Set the treads into the road plates and attached the impellers to bearing posts. In the second pass the roof reached grade but its end fasteners crossed the inner curb line by 4.2 mm. Moved both curb rails out and brought the end panels forward on the third pass. The crossing film uses the Roughneck walk and the measured 1.35 m/s, with a ground plane 35 mm below grade so it cannot obscure the gratings. It illustrates the route. Runtime pathfinding, the enemy occupancy rule and ground cutouts are game work.

The third pass left the side strips 20 mm inside the curb and some bolts unsupported. I inset the strips and brought the bolts together. On pass four the roof stops at 0.000 m. Minimum clearances are 32.96 mm laterally and 53.83 mm at the ends (`road_check.py`). 10 × 8 × 5 m. 617,668 control, 9,592,992 evaluated, 631,168 packed triangles, 16,884,856 bytes. 23 slots, 22 unique skins, zero new. No loose pieces of 2,483, 0% flat and empty, worst edge ratio 1.000000.

Seven checks. In black this low box is less distinct than the others. In grey the brow holds up but the opening and side hub go very dark. Both fans show from above in all four colours, with yellow merging into the curb. The side hub could fit on the Muster Hall. Up close the 08, ladders and straps read, but blankets are stiff, grille rods thick and the mud repeats. The end cases repeat more obviously than on the Site Office. Compared with the supplied view this is squarer and lower, with a flat road over two real stacks of beds.

### Gas Rig 19

In outline beside the Muster Hall, the flare of the mouth and the high tanks made it easy to identify. The pipe missed one neck, the centre casting lacked a foot and the wisps looked like wires. The first detail pass added the pilot, notice, shutter guides, rear controls, gauges and a condensate bay behind the gate. The three door leaves have their own tracks. I caught six unsupported flange assemblies, excess width across the service lockers, a ladder hidden in the frame and too little depth between the gate leaves. On the second pass I put reducing collars under the flanges, recessed the lockers, moved the ladder to the rear walk, opened up the gate pocket, added shut-off wheels, a push-button station and a removable hood. A preflight check caught two more unsupported light strips inside the bay. I set them into the walls.

This is a vent attachment with a loading bay. There is no playable hall. Run idle at the well and play open then close for a collection. In each take the pilot flutters beside the warning and the plume turns in the stack. Both use opaque emissive mesh. The review counts distinct pictures by their actual bytes, so a different lighting factor on the same flat normal costs no new image.

The third pass added sliding shoes to the upper and lower leaves and recessed the handwheels. On the fourth I narrowed the foot and seated the bolt heads inside the footprint. The packed gap between pairs of leaves is 18.86 and 16.48 mm respectively, with 3.306 m clear above the sill when open. The two-second motion and its reverse use translation only. 12 × 12 × 11 m, 835,946 controls, 12,979,568 evaluated, 850,488 packed triangles. 21,794,191 bytes, 26 slots, 23 unique skins, zero new. 120 s in Blender and 213.3 s importing on a busy machine. No loose pieces of 3,593, 0% flat and empty, maximum edge ratio 1.000000.

Seven checks. In black the stack and high separators are distinct beside the Muster Hall. In grey the centre holds up and the lamp bars lead to the gate. The three coloured roofs read at 60 m, although the pale green core competes with teal. The yellow gauge bezel reads like a part from the Anvil. At half a metre I like the sight glass, battered notice and recessed screws. The push buttons look too fresh. The tank crowns use the same steel and access covers as the rest of the yard. The private comparison shows the broad mouth and paired high cases, with a wider ramp and much larger forward tanks. The notice beside the burner is the best local touch. The plume looks too solid, especially from above. The effect is more like small gas jets than drifting vapour.

The art checker estimates pixels per metre for whole unwrapped groups before the custom export. It warns about softness, particularly on buildings. The final import reports 1,093 pixels/m on rolled steel here and 533–677 on the large weathered team panels before the close overlay. The Bunkhouse roof is 692, its ground splash only 310. The Rigger windscreen is 1,904. The only new image across the four packs was that windscreen.
### Rebuilding the first base

Run from the worktree root. The wrapper is the same eight-thread launcher used above. `TARGET` controls the cage reduction before UV splitting and import. For the Office include the solid as a second script in the same pack. The shared review room needs Roughneck, Breaker and Muster Hall packs, and skin counting also needs Anvil and Medlift.

```sh
A=experiments/claimfall-models/outfit
T=target/outfit
export DAS_BLENDER="$PWD/$T/blender" OMP_NUM_THREADS=8 OPENBLAS_NUM_THREADS=1
taskset -c 8-15 sh "$A/review.sh"
Y=$T/review/out/release/yard
for n in rigger site-office bunkhouse gas-rig
do
    export TARGET=855000
    set -- "$A/$n.py"
    if [ "$n" = site-office ]; then
        export TARGET=821000
        set -- "$@" "$A/site-office-solid.py"
    fi
    export CHECK="$PWD/$T/$n/review"
    mkdir -p "$CHECK"
    taskset -c 8-15 cargo das art check "$@"
    taskset -c 8-15 cargo das art "$T/$n.pack" most=1000000 pixels=6000 "$@"
    taskset -c 8-15 "$Y" edges "$T/$n.pack"
    taskset -c 8-15 "$Y" poses "$T/$n.pack" "$CHECK" >"$CHECK/poses"
    taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 -P "$A/claim_check.py"
    sg render -c "taskset -c 8-15 python3 $A/claim_views.py $n review"
    sg render -c "taskset -c 8-15 python3 $A/claim_films.py $n films"
done
sg render -c "taskset -c 8-15 python3 $A/office_views.py films"
sg render -c "taskset -c 8-15 python3 $A/road.py"
sg render -c "taskset -c 8-15 python3 $A/claim_yard.py"
taskset -c 8-15 "$Y" skins "$T"/{roughneck,breaker,anvil,medlift,muster-hall,rigger,site-office,bunkhouse,gas-rig}.pack
DAS_ART_OUT="$PWD/$T/lighter" taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 -P tools/art/blender/run.py -- "$A/claim_reduce.py" rigger 390000
```

The review commands run on the engine's renderer. For manual checks of the Bunkhouse set `CHECK` to the folder with its poses and run `road_check.py` in Blender like `claim_check.py`. For the Office run `office_check.py` with the art runner. Local comparison sheets need the private picture folder and are deliberately separate from the build.
