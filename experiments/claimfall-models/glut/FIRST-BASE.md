# First base, the next four Glut

Built and inspected locally on Linux, Ryzen AI MAX+ 395 cores 16–23, Blender 5.2.6 with eight threads, Radeon through the render group. The pictures use the engine renderer and motion sampler linked from the release build used by `cargo das shot`. No browser or frame rate measurement.

## Repeating the work

From the repository root, after building the shot and import tools, with the Nipper and Outfit Roughneck packs present, use zsh. Each run overwrites the pack. Substitute the other names, directories and budgets from the table. The numbered directories are iterations.

```zsh
A=experiments/claimfall-models/glut
T=target/glut
n=matron
taskset -c 16-23 zsh $A/portion.zsh $n outline
taskset -c 16-23 zsh $A/portion.zsh $n study 1
taskset -c 16-23 zsh $A/portion.zsh $n master 3 925000
taskset -c 16-23 zsh $A/portion.zsh $n film films
taskset -c 16-23 zsh $A/portion.zsh drifter group group
names=(nipper needler old-hunger skimmer nest nibbler drifter matron popper)
for n in $names; do taskset -c 16-23 zsh $A/portion.zsh $n levels levels; done
taskset -c 16-23 zsh $A/sides.zsh skins $names
taskset -c 16-23 zsh $A/sides.zsh stretch $names
```

The master is a compressed Blender file in `~/.local/share/claimfall-models/NAME/NAME.blend`. To derive another mesh from those exact surfaces substitute `reduce` for `master`, a new directory for the round and a new target triangle count. The script samples the anatomical grids in both directions. The bind locations are saved with them. Motion is authored in the corresponding Python module and evaluated at export. The importer's limit in this script is a million. Run the final reduction again after testing a lighter one.

Inside `target/glut` look for `NAME.pack`, `NAME/ROUND/` for stills, `NAME/outline/scale.png` for early proportions, `NAME/films/TAKE-{side,rear,above}.mp4` and adjacent frame sheets, and `NAME/levels/steps.jpg` for the switches. The six-body picture is `drifter/group/first-base.png`. The four comparisons together are in `~/.local/share/claimfall-models/portion/four.jpg`. The comparison pairs stay private in `~/.local/share/claimfall-models/portion/NAME.jpg`. No original picture enters generation.

## What shipped locally

| Model | Final round | Master triangles | Reduction goal | Packed L0 | Bones | Skins | New | Overhead tint | MB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Nibbler | 4 | 6,833,016 | 393,000 | 383,822 | 21 | 15 | 3 | 19.21% | 26.5 |
| Drifter | 3 | 9,362,400 | 608,000 | 596,886 | 23 | 15 | 4 | 24.57% | 29.2 |
| Matron | 3 | 11,961,950 | 925,000 | 919,415 | 40 | 18 | 2 | 21.09% | 35.1 |
| Popper | 4 | 11,428,056 | 542,000 | 530,260 | 44 | 14 | 2 | 19.52% | 25.3 |

Reopened all four masters in Blender and resampled their grids at the tabulated targets to check the counts. The extra geometry carries the Matron's toes, hooks, jaws, eight articulated legs and nursery. Tops above the rest plane in bind pose are 0.892, 9.023, 3.137 and 1.045 m respectively. The Drifter hovers with its lowest hooks at 0.566 m before any additional lift.

Skins count the pack entries, including separate holes and glow. `skins.rs` compares the bytes of both compressed channels at every packed size in order of introduction. The older imports have 46, 45, 157, 33 and 34 entries respectively. This counts 156 surfaces plus eye glow for the Old Hunger. There are 315 distinct entries before this portion and 326 afterwards. Of the 62 entries across the four new packs, 51 match earlier entries exactly. The 11 additions cover ore and lit eyes, the meal and cornea, ichor and foaming acid. See `target/glut/portion/skins.log`. This counts identical content. It does not establish GPU residency or frame rate for a combined battle.

Tools added under this experiment only. `brood.py` supplies sculpted lofts, eyes, jaws, horn and rig export. `sap.py` grows the new finishes. `nest_bake.py` accepts callbacks so that the four models can use the established Nest finishes. `portion_check.py` measures projected colour and places close cameras. `portion.rs` and `portion.zsh` capture engine pictures, film and distance pairs. `stretch.rs` also checks the Popper's ground clearance. No changes to the engine, importer or limits.

## Seven checks

The same sequence for all four. Read three black projections, then grey, four colours at 60 m with distance selection, the 190 px crop, three or four close views, the family line and the private pair. Close cameras are placed 0.50 m along a ray from the first triangle hit. The overhead percentage counts the nearer of tintable and fixed triangles at each covered pixel of the bind silhouette in a high three-quarter projection. It excludes floor and shadows. Only neutral membrane takes tint. The other textured materials carry `keeps`.

### Nibbler

1. Round suspended shield, two great pincers and short hanging legs. The crop and most legs disappear before the shield at range.
2. The dark hoops divide two quiet gill fields. Ivory at the front draws the eye.
3. Four rounds. After the first, separated the folding fans. Their exposure swung from 10.18% to 26.24% and settled at 19.21%. All four colours show but the entire worker is tiny at 60 m.
4. A hooked brow, wet amber eye and grit lodged in the cheek.
5. Cheek, pincer and shell base. Ore still has a rounded outline despite its facets. Some hoops sink into the membrane.
6. The Nipper is more angular and stands on its toes. The shell rims, tusks and joints belong together.
7. The private pair keeps the floating crab. The broken ore in both distended cheeks and folding seed lobes are ours.

### Drifter

1. The two lobes make one great floating mass above the little grafted head and hanging graspers.
2. Quiet light wall, darker keel and hooks. The belly shadow has less contrast than the armature.
3. Three rounds, 24.57% overhead in the last. The divided cap reads in all four colours. From below the cap is mostly hidden.
4. Recessed slit pupil, fleshy lower lid and torn edge.
5. Eye, digestive wall and hanging hook. The second round added vessel relief. The last adjusted the silhouette under the membrane. A swallowed swimmer shows through by a depth-dependent baked shadow. It stays fixed and repeats in both chambers. There is no transmission or parallax. The huge wall is softer than the eye.
6. The jaws and ridged claws borrow the Nipper's shapes. The skull and hooks hang free of the ground.
7. The gas bladder and small face survive the comparison. The swallowed animal and its spine belong to this specimen. The head has its own graft and bones for a later Gawker.

### Matron

1. Eight spreading legs under the high paired hooks, with the nursery in between. The crown was hard to see behind the arms in the outline. The hooks are now staggered at elbow and wrist. Seen exactly side-on, the arms still partly overlap.
2. Quiet raised blades and the pale abdomen behind a dark articulated neck. The apron is busy, especially where it meets the neck.
3. The outline had 14.6% side colour. Extra membrane on either side of the dorsal plates brought it to 23.10%, then 21.52% and finally 21.09%. The four colours also show on the upper legs.
4. A cornea under a grown brow beside the second eye.
5. Face, apron, toes and throwing claw. Changed the blunt feet, matching larval heads and exposed roots in round two, then recessed the prominent gum line and opened the arms farther. The big abdomen has about 766 pixels per metre and less close detail than the eyes or claw. Its glow is pale in sunlight. Some of the heel spurs look alike.
6. Tall where the Nipper crouches, with the same recurved tusks, cutting horn and smaller tending hands.
7. The great hooks, crown and trailing abdomen read against the private pair. The larvae wriggle with the apron as a group. They have no separate take.

### Popper

1. Four splayed feet under a gas hump, with the face wedged under the first rib. In flight through a roll it becomes a ball with two rows of shell along the equator.
2. The dark saddle separates the four main tint lobes. The smaller yellow-green sacs sit fore and aft.
3. First detailed version failed. A wrong Blender axis conversion during fitting drove the toes 164 mm below ground and ruined the silhouette. Corrected with the actual art transform. The corrected model had 15.76% side colour, then 19.39% after enlarging the middle bladders, then 19.52% in round four. Tiny in all four colours at 60 m.
4. The hooked tooth under a fleshy brow identifies the family.
5. Face, flank, dorsal rib and gas bladder. Deepened the bubbles, opened the mouth and varied the tooth rows. Some bubble rings still read as pits. The bubbles are in the finish, fixed in the skin.
6. Shorter than a Nipper at full reach. The limbs and horns use the same palette but fold flush.
7. The low body behind the swollen sacs is in the pair. It hiccups, rolls and throws out its contents.

## Movement

The final packs were filmed at level 0 from the side, behind and above, including the samples at the clip ends. Reviewed the frame sheets for all 22 new takes. The camera travels with the body. Lines on the floor pass at one metre intervals. These are model takes. No game attack, damage, spawning or replacement logic changed.

* Nibbler has `idle`, `float` at 6 m/s, `gnaw`, `build` and `fall`. Gnawing closes the claws on the work point. They can overlap the cheek or each other when folding. Build ends with the swollen seed lobes. The game supplies the adult building.
* Drifter has `hover`, `flight` at 6 m/s, `feed` and `fall`. With no weapon in the unit data, feed is the action. The graspers overlap the folds at full contraction.
* Matron has `idle`, `walk` at 1.15 m/s, `run` at 4 m/s, `strike`, `nurse` and `fall`. Two-link legs follow alternating groups of planted targets over 44 frames for walk and 18 for run. Both toe and heel probes on each of the eight feet at 120 Hz stayed within 0.0005 mm of their mark during stance. This measures the foot transforms on a level plane. The forelegs and raised claws can cross in profile during the strike. The fall is a low collapse and the legs still support some weight.
* Popper has `idle`, `walk` at 0.94 m/s, `curl`, `roll` at 12 m/s, `uncurl`, `burst` and `fall`. Use curl before roll and either uncurl or burst at the revolution boundary. Each turn takes eight 30 Hz frames at a radius of 3.2 / 2π metres. The bones share a rolling axis in the folded pose to avoid a separate chord for each rib between keys. The four foot probes drifted at most 0.0001 mm in stance. At 120 Hz the lowest packed vertex was between −0.008 and +0.130 mm during the roll. Curl and uncurl hop about 62 mm. During the fall the shell rocks through the plane by up to 5.1 mm. The burst ejects whole lobes, limbs and droplets which pass through the floor at the end. There is no fluid simulation.

## Reimporting the older five

On the accepted GLBs with the importer at `e8dbfb0`, use the following before the distance and stretch commands above. These are separate local packs. Keep the Nest's existing animated hull.

```zsh
for n in nipper needler old-hunger skimmer; do
    taskset -c 16-23 cargo das import $T/$n.pack most=1000000 $n=$T/$n.glb
done
taskset -c 16-23 cargo das import $T/nest.pack most=1000000 nest=$T/nest.glb nest-hull=$T/nest-hull.glb
taskset -c 16-23 zsh $A/sides.zsh distant nipper:3,4,5 needler:3,4,5,6 old-hunger:5 skimmer:3 nest:4
```

The new distant levels introduced 18 failing take and level combinations in ten levels. The worst was a Nipper wrist at L3, from 1.199 to 4.464 mm. `distant.rs` is a post-import pass for these packs. At both ends of an offending edge it moves the four byte weights a quarter of the way towards the neighbour, requantises, updates seam copies together and checks all affected edges again. Repair aims for 1.985× with a hard stop if it fails to converge. The independent check still rejects any edge above 2×. Adjusted 76 Nipper, 77 Needler, 9 Old Hunger, 3 Skimmer and 6 Nest vertices. No level-zero weights, geometry, animations or skins edited. A fresh import needs this pass again.

The independent `stretch.rs` check reads packed data after writing. Worst length ratio across **262 combinations** of shape, level and take at 60 Hz, covering all nine packs and the Nest hull, was **1.98395×** on the Nipper L4 walk at 28/60 s. All 152 new combinations have a bound of 1×. Each grid has one rigid influence throughout. The check bounds extension of an edge. It cannot detect two different grids intersecting or a gap between them. The old blended meshes can also have extrema between samples. See `target/glut/portion/{before,adjust,stretch}.log`.

| Older shape | Worst before | Final worst by take across all levels |
|---|---:|---|
| Nipper | 3.72260 | Walk 1.98395, run 1.96273 |
| Needler | 3.45156 | Crawl 1.94106, slither 1.90410 |
| Old Hunger | 2.74819 | Stand 1.09026, walk 1.47207, sweep 1.42462, charge 1.87354 |
| Skimmer | 2.16942 | Hover 1.81267, flight 1.71658, throw 1.80838 |
| Nest | 2.01456 | Breathe and chew 1.83402, gate 1.87826 |
| Nest hull | 1.31116 | Breathe and chew 1.20154, gate 1.31116 |

## Distance checks

Studied both sides of all 55 visible level boundaries, at rest and with one active take per body. The camera is at 99.9% and 100.1% of each threshold, forcing adjacent levels to see both regardless of hysteresis. See `NAME/levels/{steps,moving}.jpg`, the individual PNGs and `target/glut/portion/levels/NAME.dist`. These distances use the renderer's thresholds from this import. There is no judgement of the walking hull by appearance.

| Model | Switches in metres | What changes |
|---|---|---|
| Nipper | 3.62, 11.10, 28.68, 49.14, 65.12, 92.61, 110.34, 133.08 | Hooks hold up close. Fins flicker as the body shrinks to a few pixels. |
| Needler | 5.60, 17.58, 45.50, 90.14, 137.66, 137.66 | Tail stays separate in slither. Last two thresholds coincide to three decimals. Hood tint drops out in the last few pixels. |
| Old Hunger | 7.04, 28.79, 77.66, 175.99, 421.40 | Some horn highlight movement in the first pair. The four tusks merge at the far end. |
| Skimmer | 6.68, 22.66, 68.52, 125.66, 150.04, 221.97, 246.64, 273.82 | Fine wing tips and tint are lost first in the throw. |
| Nest | 31.29, 113.53, 243.64, 1071.02 | The large pipes and gate persist through the middle pair. The final level is too small to judge the gate. |
| Nibbler | 1.10, 2.81, 6.73, 16.46, 34.28, 68.86, 89.69 | The claws last longer than the ore. Tint changes shape around 69 m. |
| Drifter | 5.15, 13.77, 31.75, 71.57, 94.92, 409.34 | Some vein glints change at the first switch. The top field survives after losing the head. |
| Matron | 1.47, 3.56, 8.22, 17.82, 43.13, 85.84 | Close switches are subtle. Toe spurs and individual legs merge before the great arms. |
| Popper | 1.17, 2.76, 6.43, 13.57, 33.71 | The roll stays round. The sacs lose fine separation at the final switch. |

The floor square visible at the longest distances is the edge of the 500 m review floor.
