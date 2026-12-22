# The Glut · nipper

See [the next four Glut and current distance checks](FIRST-BASE.md) for the latest packs and the post-import weight correction. Earlier results are in [movement and stretch tests](MOVEMENT.md) and [the Nest](NEST.md).

See also [the needler](NEEDLER.md) for the coiled fighter and the shared build options, and [Old Hunger](OLD-HUNGER.md) for the giant walker including its charge. [Skimmer](SKIMMER.md) covers the flyer, wing checks and four-creature lineup.

The final pictures are in `target/glut/nipper/8/` and the pack is at `target/glut/nipper.pack`. The driver runs from the repository root on Linux. It keeps Blender at eight threads and the entire build on logical CPUs 16–23. Workstation here is a Ryzen AI MAX+ 395 with 125 GiB of RAM and Blender 5.2.6. No game or browser measurements.

```sh
A=experiments/claimfall-models/glut
taskset -c 16-23 zsh "$A/build.zsh" sculpt 475000
taskset -c 16-23 python3 -B "$A/views.py" review
taskset -c 16-23 blender -t 8 -b --factory-startup --python-exit-code 3 -P "$A/check_glut.py" -- review
taskset -c 16-23 zsh "$A/sides.zsh" review
```

Omit `sculpt` to reduce and rebake directly from `~/.local/share/claimfall-models/nipper/nipper.blend`. For instance, `taskset -c 16-23 zsh "$A/build.zsh" 180000` replaces the local GLB and pack with a lighter version. The argument sets both the target for the reduction and the importer's `most`. Pictures under `target/glut/nipper/` are grouped by the first argument to views.py. Further arguments select views by name.

## Making it

* The controls in nipper.py are millimetres in the engine frame. The saved master is in metres, transformed into Blender's Z-up frame with the art tool's transform. Its scene property `skeleton` records the joint tree in the control frame. Its meshes carry two point attributes, `pigment` for linear colour and `film` for roughness, metallic and eye emission.
* The torso, skull, shoulders, haunches, toes and lower arms melt together at 1.35 mm. The jaw halves fuse independently at 1 mm. Projected clay strokes, stretched folds and vascular relief displace the skin. The thick plates, teeth and cutting edges have their own finer growth coordinates and displacement.
* The local tool uses the simplifier from meshoptimizer 1.3 (Arseny Kapoulkine, MIT, in the cached meshopt 0.7.0 crate). It reduces millions of triangles in a single pass per surface without building the art tool's ladder of copies. Only the workstation needs these sources and g++. No dependency enters the engine or pack.
* The projection code builds a bounding volume hierarchy on one high surface at a time. It returns triangle and barycentric coordinates for each texel. The baker interpolates displaced normals, pigment and film, computes tangent space in the UV frame and integrates short-range occlusion on the receivers. Rasterization and occlusion helpers are from the A study. The standard art tool supplies rigging and glTF materials. The engine importer makes the coarser levels.
* The camera uses the outline study's paired parent rotations to recover the 4% of the bounding box hidden by the shot ground plane. Each close camera sits 0.5 m from its target. Every shot sets level 0. The 40 m picture is a native-size crop.

## Engine rounds

1. The front, side and rear establish the two high scythes, low head, hocks and swept fin cluster. Compared with the private pictures, the three biggest faults were regular transverse bands over every hard surface, cut ends and plastic-looking lips above the teeth, and a wall of pink between the hooks and hips. Replaced the rings with irregular ribs and chipped laminae. Fused the upper gingiva and socket bulges, folded the lower eyelid into the face, recessed the nostrils and added broken folds to both jaws. Slimmed the vanes and limited the coloured field to the recessed parts. Also splayed the toes, ran extensors onto the knuckles and recovered space on buried UV islands.

   The first compressed master was 13,093,248 triangles. The first pack held 338,914 at level 0, 22 surface skins plus eye glow, 365–1,671 px/m. Projection and GLB export took 210.5 s. Import took 96.1 s for 44.8 MB. Seven level-0 CPU shots (776 × 600 to 1,064 × 720) took 301 s in series under shared load. The material encoder switches to metal at 0.5, so the first sculpt's 0.18–0.39 metallic range all became dielectric. The later shell uses colour and roughness for the purple sheen.

2. Inspected the seven pictures with the render, frontal painting and side battle picture. The darker, more separated vanes and the new gumline work better. The abrupt scythe sockets, broad plain haunches and rubbery exposed ends of the jaw stand out next. Added layers running from the scythe spine around the base of its cutter, a raised carpal spur, haunch armour and a tarsal blade. Made each jaw tip more tapered and enclosed its outer margin in a cuticle. Added local cuts, dust held by hollows, contrast at the skin pores and material detail at millimetre scale.

   Round 2 used 338,707 triangles and 27 base skins plus eye glow. The visible part of each blade reached 1,762 and 1,815 px/m. Brow and ridge remained below 1,200 on exposed faces. Gave the smaller side laminae separate space in round 3. Both middle inspections used SMALL=1 (67% width and height, same camera) to save CPU time. Under load the second seven still took 341 s.

3. Compared all seven pictures plus the bent pose. Exposed skin ran in broad strips down the centre of the back. The proximal scythe lost surface detail where several layers shared the map. In the running pose the hooks and planted feet overlapped in projection. Added paired swept flanges and vascular branches, moved the layered hook armour and shoulder guards to their own skins, and separated the foreleg swings and the raised hooks. Narrowed the transition in the skin weights between front and hind legs so the leading knee stays with its hock.

   14,790,118 sculpt triangles, 370,482 in the engine. A Blender validation warning during glTF export corresponded to a drop of 1,176 faces between reduction and glTF. The next export removes coincident triangles immediately after simplification and validates before the UV pass. The 31 surface maps plus glow cost 62.1 MB for the pack including all mesh levels. Import took 33.4 s and eight shots 120 s. The processor was shared throughout, and time varied considerably.

4. Rechecked the seven full-size views, running pose and 40 m silhouette against the private side and family references. The hooks now separated in the run, but the far forefoot went below the ground. The lifting joint had a round exposed bulge and the forehead plate showed as a small dark triangle on the nose. Rebalanced the elbow, wrist and pastern turns, narrowed the lift muscle and extended two overlapping scapular guards over its attachment. Buried the plate root behind a fuller nasal bridge. Also varied the lip folds and tissue colour to break up the regular furrows on the upper jaw.

   The mesh counted 388,427 triangles both before export and after import. The Blender mesh warning was gone. The fourth pack used 38 surface maps plus glow. At 74.0 MB it took 30.7 s to import and 559 s to photograph in nine CPU views. The 40 m crop shows the two hooks, a crest of points and the tail. The small teeth and individual tips of the side fangs disappear.

5. Compared the nine pictures with the side view, the low frontal painting and the family sheet. The first thing to fix was the thick, bright rim around the mouth. The second was an eye like a patch of orange. Third were the bands across the shoulder, made worse by saturated red skin and magenta patches. The forehead was also too high from the side. Rebuilt the teeth, sockets and thin gingivae inside the jaw. Brought the forks closer together at the tip. Tapered the head through the skin, eye and projecting horn together. Replaced the eye with a convex cornea over a rayed iris and slit pupil and rolled the lid margins back into the cheek. Gave the shoulder, hamstring and scythe lifters their own fans of muscle narrowing into cords, with narrow crossing folds at the flexures. Replaced the pink paint with separately surfaced neutral webs.

   Round 5 used 16,297,466 sculpt triangles, 388,432 at level 0 and 39 surface skins plus glow. The bake took 459 s. Import took 58.2 s for 76.1 MB. This was the last pack before the team fields.

6. Checked the seven close and overview views, run, 40 m crop, black shapes, grey value view and the four-side test. In the face the gums were finally thin and the pupil visible. The three biggest remaining problems were a very even grin with broad teeth, bare muscle crossing through the leg membranes, and ragged, bright, opaque-looking boundaries on the back. Narrowed and recurved the enamel, staggered the two tooth ranks, deepened the amber and raised the cornea. Cut back the exposed balls of the shoulders and haunches, broadened their guards and worked the muscles around onto the front of the limbs. Ran the tendons over the toes. Cut troughs in the shell, grew a lip around each trough, shaded the membrane as it dives underneath, and widened the fields over the fins and spine. Separated the bare foreleg skins.

   Round 6 used 16,900,196 sculpt triangles and 423,348 at level 0. The 44 surface skins plus eye glow gave 80.9 MB in the pack. Reduction and bake took 225 s, import 42.3 s, nine level-0 shots 606 s, and the additional two colour inspections with linking took 86 s. The fields covered 16.16% of the projected outline from 53 degrees above. The 60 m shot used the automatic third level at 95,449 triangles. Blue, red, teal and yellow were visible in the four copies. The upper arms were still too red in the grey-white inspection.

7. Inspected the neutral and teal three-quarter views, profile, rear, four 0.5 m details, running pose, two distance tests, silhouettes, grey and fragment against the private pictures. In order of importance the clean red flesh looked painted, the two ranks of teeth still lined up, and the many high-contrast membrane vessels read like mineral veins. The large pits were also spread too evenly down the scythe shell. Kept the wedge, sockets and dorsal silhouette. Reworked the dry and wet regions of the skin around the Glut swatches, with grey-brown patches in worn areas and mud around the feet. Changed the lengths and inclinations on each jaw separately. Added gaps, broken stumps, dark root staining and a pleated mouth floor to close the sightline through the open forks. It blends between the head and both jaw bones. Reduced vessel contrast and branch count, with a broader profile near the rim. Clustered large pits on the striking knuckle and outside of the socket.

   The seventh sculpt had 16,988,384 triangles. 473,508 at level 0, 45 surface skins plus glow and 81.7 MB in the pack. Bake 327 s, import 173.1 s, nine shots 772 s plus 153 s for the extra viewer. The neutral webs reached 21.17% of the outline from above and 20.35% in profile.

8. Final review against the Glut column of STYLE and the private pictures. Inspected all 14 outputs. The ground no longer shows through the mouth, the sockets have darker roots and the teeth include distinct gaps and broad breaks. Large impacts collect around the socket, leaving the shaft quieter. The neutral fields have fewer, softer vessels and the skin goes brown and grey on the muzzle, across the shoulder and down to the feet. Stopped here at the requested handoff.

   The three largest remaining visual issues are the round, glossy part of the deltoid in the front views, the softness of fine surface detail on the collar and haunch, and the way the two hooks merge in a strict black profile. The whole character is expensive at this fidelity. Performance with a swarm has not been measured.

## Style and movement checks

* The little black views keep the sickle, fan and curling tail. The grey front shows a dark centre, bright hard tips and quieter expanses along the long horn. The face and working edges carry the detail. The piece crop shows the recurved, layered teeth behind the blade. The 40 m view loses the finer side fangs. Compared with the private references the shorter weapon arms and heavy plating give the nipper a stockier outline. The secondary read is the sideways opening of the jaw.
* The overhead web fraction measured on level 0 was 21.11% at 53° elevation, with 20.33% in profile. The fin pairs, dorsal strips and joint membranes take the tint. The GLB has 136 embedded 1,024 × 1,024 images. Only the five web materials omit `keeps` and only the eyes emit. No visible spill onto horn, chips or dirt. All four sides were distinguishable in the small 60 m crop with automatic level selection, though individual anatomy is hard to read there. The full-size teal picture uses the same engine shader.
* The 0.5 m cameras inspect the head, scythe, foot including claw sockets, and the protected interlocking plates down the spine. The raised hooks stay apart in the bent pose. The feet, lifted foreleg, forked jaw and tail held together in that pose. Checked finite positions, normals and weights, normalised weight sums and valid joint indices. Of 37 bones, 35 carry vertices and two are review parents. The pack contains no animation clips. One running pose cannot establish clearance throughout a whole cycle.
* There is no accepted Glut neighbour for the lineup or same-hand comparison yet. The Blender extension was unavailable. The master was built with command-line Blender, and the engine pictures were used for review.

## Tools for the family

* `carve.py` builds horn layers on a sequence of sections, accepts a local frame for a muscle fan, and grows individual teeth with their sockets. Call `tooth` once for each point on the inside of a jaw. Merge the returned roots with the gum sweep and displace the result. The tooth and gum can then follow the same bone. The orbital surface and rolled lids are in `orbit.py`.
* Each web in `sweep` specifies the atlas suffix, angular centre and spread in radians, and start and stop along the plate. The vessels are raised. The edges return underneath the hard shell, leaving all chipped and worn horn on another material. The bake wraps every surface other than a web in `art.keeps`.
* `check_glut.py` reads the GLB, checks material flags, finite attributes and skin weights and rasterises projected area with a depth buffer. Its black silhouettes come from that geometry. The grey check and isolated piece use the unaltered colour views as input.
* `cargo das shot` uses white for a pack and has no tint argument in this checkout. The extra viewer in `sides.rs` uses the engine's pack loader, `Copied` tints, normal distance selection, faded look and 40-frame settling. Rendered at 384 × 1,440 with a 0.9 radian vertical field of view, cropped in the middle at native scale. The shell wrapper links against the local release libraries from mbx.

## Final build and measurements

The production command above accepts the triangle count independently of the saved sculpture. The script always reserves a receiver for each piece before passing the requested ceiling to the importer. A lower triangle target alone will not reduce the number of skins.

* Master at `~/.local/share/claimfall-models/nipper/nipper.blend`, 17,096,712 triangles, 189 objects, 389 MiB compressed. The anatomy was fused from 57 volumes. The Z fit is 0.964 in the engine frame before saving. Voxel spacing was 1.35 mm on the common body, 1 mm for each mandibular fork and 0.76 mm for the gums.
* At a target of 475,000 the GLB and imported level 0 both have 473,713 triangles. Lower levels are 189,484 and 102,376. The importer reports 2.42 and 7.40 mm error respectively. The 80.1 MB pack has 45 surface skins of 1,024 × 1,024 with colour, material properties and tangent normals from the sculpt, plus one glow map for the eyes. Five surface skins take the side tint. The importer measures 801–1,970 px/m over whole surfaces. Generating the compressed master took 101 s, reduction through GLB 320 s, and import with `most=475000` another 100.6 s on the shared workstation.
* The art library's checker on the receivers found 0 loose of 200 pieces at its 12 mm threshold and 0% flat and empty. Bounds in the rest pose before import were 1.29949 m long without the tail, 0.80416 m to the ridge and 1.12710 m to the hooks. Lowest point 1.75 mm.
* The UV tool weights islands by openness to a 76 mm hemisphere, with less for the underside of the shields. The exposed figure below uses triangles above 0.82 in that weight and computes 1,024 times the square root of total UV area divided by surface area in square metres. The importer reports the whole skin including surfaces under other plates. The two measurements are different.

| Exposed region | px/m |
| --- | ---: |
| Muzzle, brow, eyes | 2,259 / 1,592 / 1,923 |
| Bite, chin, cheek | 1,927 / 1,467 / 1,420 |
| Long cutting edges | 1,732–1,804 |
| Hook socket armour | 1,671–1,702 |
| Hook shafts and guards at the lift | 1,333–1,432 |
| Foreleg shields | 1,711–1,780 |
| Forefeet and rear feet together by side | 1,477–1,489 |
| Haunch skin | 953 |
| Inner and outer fin webs | 1,203 / 1,589–1,624 |
| Dorsal and joint webs | 1,231 / 1,821 |
| Foreleg skin below the plates | 1,472–1,516 |
| Collar, ridge, saddle | 1,289 / 1,417 / 1,607 |

Nine final level-0 `cargo das shot` views took 532 s on the shared Ryzen using software Vulkan. The head alone at 960 × 720 took 44.4 s. The largest full view was 1,136 × 852. The narrow 40 m camera rendered at 256 × 1,440. The separate four-tint and teal views including linking took 84.8 s. No size rejection from the importer, pack or renderer at the final settings. Blender 5.2 warned that the glTF sampler uses the first image node for combined channels. The colour, packed material and normal maps all exported.

The extra geometry preserves the thin hook tips, layered shoulders, narrow corneal edges, rolled membrane margins and fine changes of direction in the gum sockets. Separate left and right layouts keep the wear asymmetric. Sharing one set across the vanes had given only 365 px/m. Larger plates also need an underside when the rig moves. The cost is high for a unit expected in numbers. The collar, bare haunches and thick parts of the scythes fall short of 1,500 px/m.

All rounds used `cargo das import` and `cargo das shot` through mbx. With the compiler queue backed up, I invoked the installed commands from the contest A checkout in the earlier rounds and the status review checkout in the later ones after comparing their Cargo, engine, tools and parts sources to this branch. Inputs and packs were absolute paths here and I moved only my shots back from the corresponding reports folders. No engine or art library changes. The references and sheet were viewed locally and are absent from the scripts and outputs. There is no hand painting. The two distance crops, isolated fragment and grey diagnostic are the only edits to engine pictures.

## Mouth revision

The single shared finish pass after the first six models is in `target/glut/nipper/rim/`. The new outer rim follows the surface facing away from the tongue, with a worn brown pigment and higher roughness. The inward surface retains wet tissue. Rebuilt the master and the pack at 473,713 triangles and reviewed nine GPU shots, including the bent pose, at floor zero. New shots use the render group and need no parent compensation.

## Travel revision

The current nipper pack is 80.2 MB with 473,713 triangles at level zero and 37 joints. A one-second walk (0.56 m/s) and a 10-frame bound (9 m/s at 30 Hz) now come from `locomotion.py`. The bind pose remains available. The two-link solve drives the heels and wrists from the moving shoulders and hips. Foot transforms are stored relative to the travel bone. In the packed walk and run, contact probes at 120 Hz report zero drift to 0.001 mm while planted, with 64 and 96.9 mm of lift. See `target/glut/nipper/films/` for the current sheets and tracking camera views. Use `GLUT_MODEL=nipper taskset -c 16-23 zsh "$A/motion.zsh" films`. All four creatures use the engine's imported pace and a tracking camera with ground stripes a metre apart. The PNGs give every 30 Hz frame before GIF quantisation.
