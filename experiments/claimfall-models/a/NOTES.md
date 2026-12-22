# Claimfall · A

Original geometry and procedural materials, made here. The working axes are metres, Y up and the nose at negative Z.

## Grey rebuild after the contest

These studies in `outline/` supersede the shapes in the contest for review. The original contest section below records a different pack. I compared the forms against the supplied unit and family sheets and opened the individual pictures locally. No reference images go into the build. Everything here is geometry with flat grey material values and a bright visor. No UVs, surface skins, bake, wear, lettering, facial detail or animation pass.

### Roughneck

1. Against the finished poses, the big shoulders and two-handed grip were there, but he stood at attention, the visor was a ragged slit and the high stock crowded his arm.
2. The lower dome, wider stance and flat rifle across the waist now read as powered armour. The lower leg shells fought each other along their edges, the chest looked pinched and the hands looked too small.
3. Broader gauntlets, a narrower gap between collar and domes and a clearer knee silhouette keep the body top-heavy. At 40 m the visor and long box show, but the far arm disappears behind the gun.

The 17 warden pivots are unchanged. Two-link solves put the arms ahead of the breastplate. The gloves were built at the two grips and rotated back into bind space. In `carry` the engine turns both upper arms and both forearms to meet a stationary rifle. Its origin is the firing grip, with the other grip 324 mm forward. This demonstrates one pose. The chest supports the shoulders, the gloves are closed masses and the wide-legged stance puts the centres of the shins outside the original joint line. Walking, reaching across the body and clearance through an entire reload remain untested.

### Nipper

1. The arched scythes and the fin cluster read first as in the unit pictures. The blunt face, pale patches through the forehead and skinny straight lower legs weakened the lunge.
2. The long wedge, hooked tips and armoured hocks give it a lower, more predatory profile. In profile the near hook almost touched the snout, and the small fins merged at 40 m.
3. The staggered limbs now leave daylight in front of the snout. The cluster sweeps back like a closed fan. The individual tips still disappear at a distance.

Both tooth rows grow from the inner edge of the lower gums and turn inward. The side fangs spring from the cheeks. The split jaw is open in the static mesh. The exported back ridge is 0.800 m high under the fins and the forward hooks reach 1.124 m. The untailed length is fitted to 1.30 m before adding the tail.

### Anvil

1. The paired muzzles, swinging corner pods and high fork changed the outline. The exposed ends of the hull looked like a plank, the wheels crowded each other and the engine ground hid the lowered feet.
2. The shortened armoured nose, paired counterweights, heavier rail ends and wider pod clearance distinguish the two forms. The planted form has a clear silhouette at 100 m. The side view still superimposes the rails.

The whole track, wheels, fender and wheel guard move as one pod. Sliding sockets carry their pivots 362 mm toward the ends and 86 mm out, then the pods turn 33 degrees. The belly and turret drop 313 mm. The upright pads turn horizontal, the knees swing out on telescopic booms and the paired rams extend. The big gun travels inside the centre tunnel between the cheeks of the turret. Three overlapping lengths per rail nest back to the breech. The cassette slides clear, the two halves spread, the cross shaft elevates 51 degrees and the rails extend. The two short guns fold up with the carrier and slide 313 mm back in their sleeves. Both variants use the same parts and dimensions. The sleeves and rail housings are solid envelopes in this study. The endpoints do not demonstrate collision-free travel.

Each chain has 34 shoes. A tangent has ten of the same chords as the two seven-shoe ends. Each shoe carries a pin through both edges of the joint. The drive wheel and teeth share a continuous profile. A slot in each shoe accepts the tooth between adjacent pins. The return run, pads and wheels are static.

### Sizes and reproduction

Measured on Linux, Ryzen AI MAX+ 395, Blender 5.2.6 with four threads per job. Roughly 30 minutes elapsed for the set including the shared compiler queue and CPU renders. The engine makes its own coarser meshes. Counts below are the finest in the pack. The study stops before the final triangle and material budgets.

| Shape | Triangles | Loose pieces in art check |
| --- | ---: | ---: |
| roughneck | 58,180 | 0 of 51 |
| roughneck-rifle | 3,176 | 0 of 10 |
| nipper | 31,444 | 0 of 63 |
| anvil | 135,028 | 0 of 693 |
| anvil-planted | 135,028 | 0 of 693 |

The tank is 8.00 × 3.60 × 3.00 m in travel, 9.65 × 7.21 × 6.88 m planted (length × width × height). The rifle is 1.30 m long. The checker's hypothetical single-skin estimates warn about softness on the suit and both tank forms. No skins ship in the grey pack.

Run from the repository root. The local grey exporter keeps the tool's rig and materials and skips its UV, reduction and texture passes. There are no changes under `tools/art`.

```sh
A=experiments/claimfall-models/a
T=target/rework
mkdir -p "$T/outline"
printf '%s\n' '#!/bin/sh' 'exec "$HOME/.local/bin/blender" -t 4 "$@"' > "$T/blender"
chmod +x "$T/blender"
export DAS_BLENDER="$PWD/$T/blender" LP_NUM_THREADS=4 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=4
for name in worker nipper anvil; do
    taskset -c 8-11 cargo das art check "$A/outline/$name.py"
done
taskset -c 8-11 cargo das art "$T/outline.pack" most=150000 "$A/outline/worker.py" most=70000 "$A/outline/nipper.py" most=300000 "$A/outline/anvil.py"
taskset -c 8-11 cargo das art "$T/review.pack" most=150000 "$A/outline/carry.py" most=85000 "$A/outline/runner_scale.py" most=300000 "$A/outline/tank_scale.py"
taskset -c 8-15 env SELECT='front side back grips chain 40m 100m' python3 "$A/views.py"
```

`outline.pack` contains just the five requested shapes. `review.pack` adds the two-hand demonstration, the standing 1.90 m scale figures and a parent pivot used only for photography. The engine ground cuts 4% into the bounds by default. Opposite rotations around two pivots raise the model that distance without changing its scale or stance. Camera-side sunlight stays fixed as the subject turns. Distance shots use the finest mesh at the indicated range, with empty sky and ground cropped at native pixel size. The armed roughneck is the scale view for the suit and its rifle.

### Still weak

The Nipper loses the most at distance. Shell, hooks and tail survive, but the smaller fins, near legs and fangs can merge. The roughneck is very upright, and the dark ends of the wrist armour can obscure the grip. The Anvil has the clearest change at range. Its rails can look like two independent guns head on. These are silhouette checks only. The next pass still has to solve the previous canvas, face and lamp problems, the mouth tissue and eyelids, and the tank's mud, chip distribution and lettering.

---

# Original contest entry

## Roughneck · shift 39

The 1.9 m silhouette hangs from a pressure collar above a short breastplate. The tank sits close against the spine. Load goes through webbing to the waist. He catches the toe caps on grating, rubs the cuffs on rock and keeps the lamp together with tape.

1. The first sheet read as a suited person, but the long unbroken arm and thigh contours, mitten ends, low belt cutting through the hip, unsupported shins and blank tank looked like a doll. Moved the belt, pinned and simulated cloth around the joints, split fingers, added joint seals, straps and a vented pack in rails.
2. Open visor exposed a staring, bare head in a bright yellow void. The waist, pack sides, shins and boots had little to look at. Added shadowed fabric liner, scuff lines, lid and cheek adjustments, tool loop, cutters, spare lead, close-fitting repair patches with stitches, serials, sockets, heel cleats and pack plumbing.
3. The scuffs looked too evenly combed, the canvas too light and the lid correction too small. Varied the two sides, darkened the waxed cloth and moved the upper lids. Moved the belt fittings onto the face sheet to share the texels. Check found 0 loose of 529 pieces and 0% flat and empty.

The first engine render exposed an encoding mistake in the local baker. Fixed the linear-to-sRGB conversion and rebaked. Inspected the engine sheet, face, front and a bent-arm and leg pose. **149,363 triangles** in the pack, 6 skins at 433–726 px/m, 17 warden bones, 3 rounds, about 33 min including tooling. Source mesh in round 3 was about 646k triangles.

Still below the bar. The visor suggests clarity with a dark perimeter and scratches across an open centre. It has no transparent refracting surface. The face is visible but shadowed, the lower lids and brows too sharp, the stare stiff. The forearm webbing stands proud, a few straps read as hoops and the pouches lack compressive folds. The lamp is unlit. Fabric and stitches lose definition below 1,000 px/m. The bent pose holds together, but weight blending is no substitute for sliding cloth or a tested animation.

### Method and reproduction

The machine is a Ryzen AI MAX+ 395 on Linux. Commands use logical CPUs 8–11, one job at a time, Blender 5.2.6 with four threads. Elapsed times include inspection, tooling and retries. Nothing downloaded. No changes under tools/art.

The inspection sheets use six orthographic angles plus two perspective cameras 0.5 m from their targets. They show source geometry under Cycles lighting. The first two stages were successive edits. The checked-in scripts describe the last revision. To take fresh inspection pictures from the repository root, set `A=experiments/claimfall-models/a`, `T=target/contest/a`, create `$T` and run the following, substituting the script name.

```sh
taskset -c 8-11 env ROUND=3 DAS_ART_QUICK=1 DAS_ART_OUT="$PWD/$T" ~/.local/bin/blender -t 4 -b --factory-startup --python-exit-code 3 -P tools/art/blender/run.py -- "$A/roughneck.py"
```

The stock Cycles bake spent 254 seconds just on the bib, so I interrupted it and built a local CPU baker. The normal art pipeline still assembles, checks, culls, reduces, unwraps, rigs and exports each asset. `_patina.py` replaces the texture pass for these scripts. It samples the fine surface nearest each UV sample, casts onto attached details, evaluates short-range occlusion at mesh vertices and paints the material recipes procedurally in metres. The high normals and the height field contribute to a tangent-space map. Each map is sampled at 2048² with two samples of boundary padding, filled with the art library and reduced in the engine. This baker uses its own response to the material parameters. In particular preview colour, deep dirt, grain and chipped edges can differ substantially. The engine pictures are authoritative.

## Nipper · split jaw

A 1.3 m sprinter, 0.8 m at the shoulders including bone points. The front load path runs from tall scapulae to broad fists with curling claws. High heels store the next stride. The two mandibles sweep outward from separate hinges and the muscle bellies bunch behind the cheek folds.

1. Readable lunge, but the jaws read as two loose tentacles. Forearms were sausages, hocks featureless, feet blunt. Remeshed the insertions with the muscle volumes. Grew teeth from scalloped gums and spanned the jaw corners with folds.
2. Orange ball in the throat, orderly picket teeth, no dorsal pattern. Broke up the opening with wet throat folds, varied the tooth profiles and breaks, added forked tongue, vascular branches, stripes and chipped bony knobs with soft collars.
3. Saw a fine bridge between forearm and belly and unnaturally parallel bands over the throat. Shortened the rib and vein paths, varied the throat spacing and fitted the mesh and pivots to the full reach of the brief.

The engine sheet, side and jaw pictures show **69,886 triangles**, 2 surface skins plus a third for glow (396 and 502 px/m on the surfaces), 20 bones, 3 rounds, about 10 min. Check found 0 loose of 243 and 0% flat and empty. The third source had about 708k triangles. The small creature ceiling of 70k limits how far this one can go beyond 64k.

Still below the bar. The dark fissures can look marbled. Pigment, relief and branching capillaries suggest thinness without real light transport. The inside of the jaw is too uniformly red and smooth. The upper eyelid has a square end. The gaps around the tongue reveal too much daylight from some angles. The back feet read weakly in shadow. Joint pivots are present but skin sliding, saliva and cheek deformation are untested in motion.

## Anvil · quarry breaker

Four independent tread runs around a low central tub, rear rotating bed and a blunt breaker gun with two external recoil rods. Crew reach the roof from the port ladder. The jack cylinders push the four folding arms outward and the frame settles 75 mm as the barrel swings up 23 degrees. The tracks keep their ground plane.

1. The stowed arms disappeared through the end plates, the inner road wheels overlapped and the profile had one long, blank stripe down either side. Cut back the chassis, set the pins forward of it, reset the wheel spacing and made individual shoes, guide lugs and sprocket teeth.
2. The mechanisms read better but the roof, underside, pivot covers and glacis remained bare. The close camera hit the inside of the trunnion. Added crew hatches and optics, guard rails, folding chair, chain, spare shoe, ladder, storage, exhaust, weld beads, warning stencils, belly plates, service bolts, soil, wet grease and the close-range worn pattern. Moved the camera outside.
3. The new close view caught bolt heads sinking into the angled cheek. Raised and nested the trunnion caps and reset the circle of bolts. Sized the travel envelope including fittings. Both high meshes were checked separately. For the game mesh, the planted pose uses the same painted geometry, with rigid transforms for the articulated parts so chips stay on the same shoes and cylinders. Occlusion stays baked in the driving pose.

Attachment locations are named joints in the pack. The script gives `driver`, `gunner`, `exhaust`, `muzzle`, and `foot.front.l`, `foot.front.r`, `foot.back.l`, `foot.back.r`. The pack importer has no model-text spot table. The four foot anchors are at ground contact on the planted pads.

Inspected both engine sheets plus the deck, raised gun, drive wheel and front jack. **296,519 triangles per form**, 12 skins per form, 28 joints, three rounds including both poses, about 20 min. Driving envelope 8.00 × 3.60 × 3.00 m (length × width × height). Deployed 8.00 × 4.21 × 3.82 m. Check found 0 loose of 2,216 and 0% flat and empty per form. Both meshes retain the eight named joints. The last inspection sources were about 426k triangles apiece.

Still below the bar. Ten atlas estimates trigger softness warnings. Actual averages of 95–265 px/m miss 600 even though all twelve use the worn close-up overlay. Half a metre exposes facets on the wheel and blocky mud on the brace. Roof chips are too uniformly scattered. Some lettering and welds go soft, and a few equipment cases and the folded chair are too plain. The shot ground hides part of the planted pads and bottom tread. Tracks, springs and hoses have static detail only. Neither rolling nor clearance through the whole deployment arc is verified. Coarsest LOD error is high (373–388 mm).

## Final pack and inspection

Run from the repository root. The wrapper passes the four-thread limit through the art tool. The explicit import ceiling matters because the importer otherwise stops at 60k. Each script has its own contest limit.

```sh
A=experiments/claimfall-models/a
T=target/contest/a
mkdir -p "$T"
printf '%s\n' '#!/bin/sh' 'exec "$HOME/.local/bin/blender" -t 4 "$@"' > "$T/blender"
chmod +x "$T/blender"
export DAS_BLENDER="$PWD/$T/blender" OMP_NUM_THREADS=4 OPENBLAS_NUM_THREADS=1
for model in roughneck nipper anvil; do
    taskset -c 8-11 cargo das art check "$A/$model.py"
done
taskset -c 8-11 cargo das art "$T/models.pack" most=300000 pixels=2000 "$A/roughneck.py" "$A/nipper.py" "$A/anvil.py"
for model in roughneck nipper anvil anvil-planted; do
    taskset -c 8-11 cargo das shot "pack=$T/models.pack" "shape=$model" "name=contest-a-$model"
    mv "target/reports/contest-a-$model.png" "$T/$model.png"
done
```

The final file is `target/contest/a/models.pack` (58.2 MB). The same folder contains the engine sheets `roughneck.png`, `nipper.png`, `anvil.png`, `anvil-planted.png`. Under the same names with suffixes there are additional views.

| Shape | Additional PNG suffixes |
| --- | --- |
| roughneck | -front, -face, -bend |
| nipper | -side, -jaw |
| anvil | -deck, -wheel |
| anvil-planted | anvil-front.png, anvil-leg.png |

The sheets and detail shots were taken with cargo das shot during each model's hand-in. Later builds reused those meshes. In the combined pack I also checked all four at 60 m, at 1,080 pixels high with level 2 on the small bodies and level 1 on the vehicles. `60m.png` is the strip of native-scale crops in that order. Tank stance reads clearly. The worker and crouching animal are distinguishable, though the split jaw is too small to resolve reliably. No game, browser or animation performance tests were run.
