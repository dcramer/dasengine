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
