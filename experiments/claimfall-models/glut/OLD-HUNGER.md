# The Glut · Old Hunger

## Engine review

Each pass includes the 30 m view and half-metre shots of the face, teeth, greave, foot, blade and shell. I compared them to the private side and overhead studies, the low-angle battle paintings and the family sheet. Every pose and view uses the engine. Proofs use the same sculpt controls at lower sampling rates and temporarily combine texture sheets.

1. At 7.0 m high, the first proof had 7,762,286 source triangles and 314,385 exported. The upper blades obscured the small head, the brow buried the eye, and the shell ran almost level with the back. The walk and independent blades already worked. Clocked packed heel and toe points at 120 Hz. The fastest planted drift over one stance was 0.64 mm, with 415 mm of lift. The walk covers 2.78 m in 2.4 s.
2. Widened and raised the short blades, cut back the brow, raised the vault and added a crushed door, street sign and battered pauldron. 14,504,942 source triangles, 430,563 exported. The eye and upper pair now read at player height. Beside the two small Glut the scale works. The four overhead fields cover 17.35% but the shell breaks through and they look inflated. The foot and blade close-ups have too little grain or history for this size. The pauldron disappears behind the knee, and the car door looks newly washed.

3. Four pleated fields now cover 18% from above. Growth layers, split ivory, dried mud, lice and damaged wrecks went into the 22,611,872 triangle study. At 619,246 triangles, the blade and greave close-ups show angular facets where small high ridges collapsed. The cutting edge twists sharply as each hook turns back. The sign looks like a badge with its post buried. The four-view Blender study on a reduced copy confirmed the hook twist. The GLB and packed motion checks passed.

4. Smoothed the relief used for reduction, keeping all of it on the projection source. Changed the section axes along the tusk arcs. At 37,041,572 source and 855,217 shipped, with 75 surface skins at 1024, the jagged facets are largely gone. The blade crop still looks like striped wood, the sign is tipped down and its post is lost, and the hide below the rear greave has almost no structure. Checked all three take sheets and the films at 20 fps against the ground. Expanded the contact tests to the corners of each foot. All four feet reach zero and the worst drift on the walk is now 0.76 mm including those outer points.

5. Added paired ivory lips to old impact cuts, lessened the lengthwise striping and darkened the protected outer wall of the blade. Cut in nostrils, a scar at the orbit and stepped folds under the shin. Bent the signpost further down the shaft, gave each claw its own sheet and split the front legs again at the ankle and elbow. The full compressed sculpt has 111,643,610 triangles.

## Rebuild

From the root of the worktree with the toolchain described in [the nipper notes](NOTES.md). The camera and movement scripts use the render group on this workstation. The colour and scale checks use previously built nipper and needler packs and GLBs in the same directory.

```sh
A=experiments/claimfall-models/glut
export GLUT_MODEL=old-hunger
taskset -c 16-23 zsh "$A/build.zsh" old-hunger sculpt 995000
taskset -c 16-23 python3 -B "$A/views.py" 5
taskset -c 16-23 blender -t 8 -b --factory-startup --python-exit-code 3 -P "$A/check_glut.py" -- 5
taskset -c 16-23 zsh "$A/sides.zsh" 5
taskset -c 16-23 zsh "$A/motion.zsh"
```

Leave out `sculpt` to bake directly from `~/.local/share/claimfall-models/old-hunger/old-hunger.blend`. Change the last number for a different reduction. The rest master stores the coloured and displaced geometry in metres, its joint tree, named assignments and the length coordinates of the blades. The weight functions, animation curves and bind transforms live in `hunger_rig.py`. The smaller study grades use `HUNGER_SCALE` below one and write to `target/glut/old-hunger/study.blend`, leaving the master untouched.

## Foot contact

`views.py` calls `cargo das shot` with `take=stand`, `take=walk` and `take=sweep` for eight poses each, plus a single timed strike. The importer extracts travel from the walk. For the moving pictures, `sides.rs` loads the level-zero mesh and plays the packed takes with the same engine renderer. It restores travel at the imported pace against stationary ground marks a metre apart. The camera stays fixed. Each loop of the walk film resets the animal to its starting position.

The torso rocks over a four-beat gait. The feet follow fixed world contacts for two thirds of a stride and match floor speed at both ends of swing. Each knee is solved between the moving hip and the prescribed ankle, with front and rear knees bending opposite ways. The GLB check verifies full foot weights below 75 mm. The engine check transforms heel and toe points and four outer corners at ground level at 120 Hz, measures their displacement over each uninterrupted stance and checks their height relative to the floor.


## Sculpt and tools

All changes are in this experiment. `old_hunger.py` fuses the rib cage, legs, skull and gums in separate volumes at 6.1, 3.9, 2.6 and 2.25 mm respectively. Independent claws, teeth, sockets, plates, membranes, parasites and wrecks follow the joints. The four tusks have 1,632 stations of 640 points each before reduction. `weather.py` displaces the shared Glut horn finish along the grain and across old injuries. It also records the difference between the full relief and a smoothed version along and around each growth axis. The reducer uses that difference to keep the volume of the large ridges while the normal baker captures the splinters from the full sculpt. `wreck.py` distorts the metal panels and wears through their paint. The door is about 1.27 m wide, the sign about 0.77 m across the flats and the shoulder plate about 0.46 m wide.

The scripts split each blade along its growth coordinate and preserve continuous vertex normals across atlas cuts. `layout.py` gives exposed islands more space. Density below uses exposed UV area divided by corresponding surface area, square rooted and scaled by 1024. It is a sheet average over faces with priority above 0.82. It does not describe every texel on an object.

The importer accepts `most` up to 1,000,000. `tools/import/src/gltf.rs` reports “one file can have 160 skins at most, and one with holes or glow counts twice”. Material numbers start at 64 and a new material must start below 223. With the glowing eyes earlier in the list there are 159 usable slots, including their extra layer. The baker checks the allocation before projection. Also, `keeps` takes precedence over a named `close` pattern in the importer. This model uses `keeps`, baked colour and normals and the renderer's default fine grain. No change to the engine, budgets or tests.

## Final measurements

The pack is `target/glut/old-hunger.pack`. The final stills are in `target/glut/old-hunger/5/` and the 20 fps films, individual frames and review sheets are in `target/glut/old-hunger/motion/`. The compressed master is 3,129,395,531 bytes, the GLB 526,863,240 bytes and the pack 243,527,900 bytes. The 995,000 triangle request leaves room for smooth large hooks, overlapping greaves and individual claws, teeth and parasites. Levels contain 994,014, 397,604, 159,040 and 97,542 triangles. Size is 8.45 m wide, 7.00 m high and 12.25 m long. The rig has 29 bones including the unweighted base.

The 156 skins have colour, surface properties and projected normals, plus one eye emission map, for 469 embedded 1024-square images. They use 157 importer slots. Four neutral membrane materials take the side colour. Every other material uses `keeps`. The GLB checks cover those assignments, image sizes, weights, normal maps, finite attributes, clips and sole contact. Blender's art check found zero loose pieces, reported 0% flat and empty and flagged 14 soft skin estimates. Its density estimates include surfaces that are obscured.

| Exposed region | Pixels per metre |
| --- | ---: |
| Eyes | 1,138 |
| Teeth | 1,136–1,276 |
| Face and brows | 414–500 |
| Great and small blades | 351–790 and 399–706 |
| Toe claws | 876–1,088 |
| Greaves | 436–503 |
| Fore and hind leg skin | 301–498 and 220–379 |
| Knee armour | 191–235 |
| Vault and membrane | 256–376 and 214–229 |
| Parasites | 1,524–1,765 |
| Wreckage | 428–1,090 |
| Belly | 94 |

All four foot pads touch zero. The bottom 5 mm spans at least 1.38 m across and 1.46 m fore to aft per foot. The walk moves 2.78 m per cycle at 1.15833 m/s. With travel restored, maximum planted drift across six sample points per foot was 0.482 mm in stand (3.2 s), 0.755 mm in walk (2.4 s), and 1.491 mm in sweep (1.8 s). Worst signed height during the sweep was −1.254 mm. Swing lifts the foot 415 mm. At 30 Hz in the authoring poses, the reduced tusk vertices stayed at least 297 mm above the ground. The minimum transverse gap between left and right blades of a pair was 114 mm in the sweep. These tests do not check every possible contact between overlapping plates.

On the Ryzen AI MAX+ 395, Linux, logical CPUs 16–23, Blender 5.2.6 with eight threads, the full sculpt and save took 116.2 s. Reduction, projection and GLB export took 570.2 s. Import took 95.5 s wall time. The exporter warned about shared texture samplers. No size error at these settings. The 28 GPU shots through `sg render` took 74.5 s including the 1,616 × 960 take sheets. The three motion films took 34.0 s together. No browser or game performance claim.

## Seven style checks

1. **Black silhouettes.** The three shapes in `black.png` separate by height, the vault, the gap between heavy legs and the low returning blades. In exact profile the far blades tuck behind the near ones.
2. **Grey.** The dark core reads under the raised shoulders. The face and blades carry most of the contrast. The horn retains broad quiet areas. The upper back is busier than the seven-tenths target.
3. **Side colour.** Blue, red, teal and yellow separate overhead at 60 m in `sides.png`. Projected coverage from the matching overhead direction is 17.62%. It drops to 6–9% down near ground level. The sign, door and pauldron keep their paint.
4. **Fragment.** The crop in `piece.png` has a hooked claw, dark chipped casing and wet red skin from one parasite. A crop taken from the middle of a large blade alone is less distinctive.
5. **Half a metre.** `head.png`, `scar.png`, `bite.png`, `weapon.png`, `tip.png` and `under.png` show the eye, wound, tooth roots, impacts, cutting edge and the back of a greave. The cuts read better than before. Some of the outer ivory still looks like wood grain. The deepest leg folds, belly and upper plates are soft, and there are short straight edges at the lower lid and gum margins. This falls short of uniform half-metre detail.
6. **Family.** In `family.png` the eye, shell, bone and raised neutral membranes sit beside the revised nipper and needler at actual scale. The plated shoulders have a heavier, drier finish.
7. **Reference comparison.** The low head, hooked pairs, weight over the forelegs and lifted, spiked dome recall the private studies from 30 m. The folded dorsal fields, hooked parasites and debris belong to this animal. The bent signpost is now visible down to the plate that caught it. A broken window frame, torn door skin and a vented shoulder plate establish scale in `door.png`, `armour.png` and `player.png`. No reference imagery is in the build.

## Dry horn and charge revision

This supersedes the earlier measurements. The compressed master retains 111,643,610 triangles. The new pack is 237.5 MB, with 993,994 / 397,597 / 159,038 / 89,217 triangles. Broad horn has a dusty, rougher finish (target 0.45–0.60), with narrow polished edges and wet recesses. Reduced the continuous grain of the ivory, added root stains and short crosswise cracks. Some growth lines are still long near the turn of the tusk.

At 0.5 m the unique maps on the left in `target/glut/old-hunger/compare-{weapon,leg,fold,foot}.jpg` retain impact wear and local shadows. The trial on the right uses three shared sets of pigment, normal and surface maps on the large areas plus the close shell and flesh patterns. The shell pattern leaves a dark polygon mesh across the ivory and the hide loses relief. The importer's named close pattern and keeps flag also compete for the same field, so the diagnostic was shot without side tint. Kept the unique maps at 156 surfaces plus eye glow (157 slots of the screen's 192 sharp skins). The trial took 37 plus glow (38 slots, 66.0 MB). See `dry/` and `shared/`. To repeat the trial after the full bake run

```sh
taskset -c 16-23 blender -t 8 -b --factory-startup --python-exit-code 3 -P "$A/shared.py"
taskset -c 16-23 cargo das import target/glut/shared.pack most=995000 old-hunger=target/glut/shared.glb
```

The 0.8 s charge covers 6.8 m at 8.5 m/s. The vault rolls over the supporting legs and the tusks trail the shoulders. The 1.15833 m/s walk, stand and sweep remain. The first charge test showed 14.5 mm of drift between keys. The final export puts the solved feet directly under the travel bone to remove interpolated knee arcs. In the imported clips, contact probes at 120 Hz showed at most 0.001 mm planted drift and 684 mm charge lift. This measures the rigid sole, not every vertex of the ankle. Use `GLUT_MODEL=old-hunger taskset -c 16-23 zsh "$A/motion.zsh" films` to reproduce the new moving camera films from the pack. The `fast/` directory holds take sheets.
