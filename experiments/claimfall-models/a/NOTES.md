# Claimfall · A

Original geometry and procedural materials, made here. The working axes are metres, Y up and the nose at negative Z.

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
