# The Glut · skimmer

## Engine rounds

Compared the bat shape, head, curled tail and backlit silhouette with the private flight studies, paintings and Glut sheet. Each numbered folder in `target/glut/skimmer/` contains level-zero engine pictures at 25 m, from below, around the creature, at the eye, mouth, tail, back, finger and membrane from 0.5 m and in the three poses. The first four studies use the same controls at lower sample densities. The private pictures stay outside the worktree.

1. 6,970,530 sculpt triangles, 299,686 exported. The profile reads, but the outer fingers disappear behind the thumbs from the front. The otherwise convincing teeth grow from two heavy rolls with a vertical cut at centre. The line where red meets the side colour has sharp saw cuts and the wing has a gap at the tip. The topology check found 38 open edges. In the next proof I raised the tips, replaced the rolls with thin continuous sockets and sampled both wing faces on the same grid. The importer also estimated walking speeds of 1.5 and 7.6 m/s during hover and throw. It treats the lowest moving end joint as a foot, in this case the launcher. Added a stationary clearance marker under the flight envelope to keep the two stationary clips in place.

2. 10,400,220 sculpt triangles, 394,763 exported. Reviewed a separate reduced Blender copy from four sides, the engine poses and every movie frame on contact sheets. The closed wings passed (103,806 edges, none open) but stretched as much as 55.7% across one edge longer than a centimetre. The side boundary still sawed across diagonal triangles. The throw looked like a grasp and the wing fingers looked evenly combed. Moved the pivots toward mid-chord, widened their influence, switched the material decision to whole quads, spread the fingers aft and grew hooked scales over the wrist. Broadened the thin field from the 15.9% overhead proof. Gave the dart its own motion and the launch valves smaller barbs. Both stationary clips now import at 0 m/s.
3. 17,312,096 sculpt triangles, 492,756 exported. In the new films the dart remains seated to within 0.272 mm through frame 24, then clears the launcher by 4.486 m at frame 30. Peak stretch was down to 27.4%. The tint edge is smooth. At 25 m several upstrokes hide the fields behind the wrist. From below the two wings read but the free edges look thick and the tip ends abruptly. At 0.5 m the dart looks pale and soft and the bent feathers could be strips of skin. Lowered the trailing edge and drew out the tip, added light variation with distance from the ribs, split the vane along its barbs and brought the four spines together at a stained ivory point.

4. 28,599,936 sculpt triangles, 569,141 exported. The sky view and second four-way Blender study show the new wing outline. The skin test initially reported openings because adding vertex offsets to 16-bit indices wrapped at 65,536. Widening the checker's indices gave 137,748 closed edges on the same export. The left tusk pierced two vane tips, the membrane still lost too much colour near the wrists (17.14% total overhead) and the underside of the tail between launcher and shoulder was almost bare. Pulled the feathers between the fangs and added a triangle overlap test over the whole jaw cycle. Grew smaller plates on the inside of the curl and under the shoulder, and widened the neutral fields. Shifted more of the upstroke to the shoulder to soften the tightest outer bend.

5. First full master, 64,847,640 triangles and 643,280 exported. No feather and fang intersections in the three takes, and no open edges on either membrane. The hunt camera caught a straight joint through the spar, the shoulder still looked round and wet and an upstroke left the wingtip outside the low camera. Reframed the low view. Replaced three sections with one shaft from the socket to the end, covered the wrist with staggered scales and grew three tendons out of each breast into the leading arm. Reduced the shine on the stretched skin over those muscles.

6. The continuous spar removes the crosswise join and the shoulder plates slide over a drier breast. Checked the finished pack against the private pictures again from below, 25 m away and at the new elbow and wrist cameras as well as the original close views. The three weakest areas are the low pixel density on the spar, the hard change of colour near the trailing side of the membrane and the way a fast downstroke hides the side colour at shallow angles. See the checks below.

## Rebuild and inspect

Use the same Linux workstation and toolchain as [the nipper](NOTES.md). Run these from the root, one at a time. For the scale checks the other three Glut packs and GLBs must exist under `target/glut/`. The drawing scripts use `sg render` and pin their renderer to 16–23.

```sh
A=experiments/claimfall-models/glut
export GLUT_MODEL=skimmer
taskset -c 16-23 zsh "$A/build.zsh" skimmer sculpt 648000
taskset -c 16-23 python3 -B "$A/views.py" 6
taskset -c 16-23 blender -t 8 -b --factory-startup --python-exit-code 3 -P "$A/check_glut.py" -- 6
taskset -c 16-23 zsh "$A/sides.zsh" 6
taskset -c 16-23 zsh "$A/motion.zsh" films
```

To reduce the saved sculpt to a new count use e.g. `taskset -c 16-23 zsh "$A/build.zsh" skimmer 420000`. The compressed master in `~/.local/share/claimfall-models/skimmer/skimmer.blend` stores the volumes, displaced surfaces, pigment, film, rig definition and named bindings. The bake builds the weighted armature and clips. For smaller proofs, `SKIMMER_SCALE` below one writes a separate study in the target directory. The Blender extension reviews used reduced copies and were closed afterwards.

## Rig and tools

The thorax and jaw fuse at 1.48 and 1.19 mm. The 1.44 mm whip follows twelve tail links. Teeth and eyes use the same growth, enamel and orbital functions as the other Glut. Each wing has six joints, a hooked thumb and five rib fingers. Two faces close around the ragged edge. The same span weights drive the fingers, little wrist plates and the membrane. The shape of the trailing edge, local thickness, folds and branching vessels are in the source mesh. Light through thin skin is suggested by the colour and relief on both faces. The renderer uses opaque surfaces, so there is no true transmission against a moving sun.

The baker samples matching stations from the two faces, closes the perimeter, then separates whole panels for colour. The other parts use the Glut reducer and surface projection. The check welds exact copies across UV and material cuts, counts the faces sharing every membrane edge and compares weights at duplicated vertices. It also applies each authored pose to the exported membrane and checks fang triangles against feathers. This covers the rest topology and the authored keys, without proving that every overlapping plate is clear at every possible interpolated pose or coarser level.

The 33 joints include an unweighted travel root and a stationary clearance reference. Hover takes 22 frames, flight 14 and throw 38 at 30 Hz. Flight travels 16⅓ m per beat. The launcher draws back through the root of the tail, curls forward, opens the two valves and releases the dart on frame 24. Throw is a single action. Replaying it seats a fresh dart on the first frame. Its short visible trajectory is part of the pack. Hits, bounces and bird AI are outside the model. Frayed flight feathers held in the open jaws show what the skimmer just swallowed.

The films in `target/glut/skimmer/films/` are GIFs made from the engine's 960 × 644 PNG frames. The frame sheets include all cycles shown. `flock.png` uses six separately phased poses and one loaded set of materials. It deliberately uses the finest meshes for inspection. The four-colour distance and family checks let the engine choose the level.

## Final figures

The master has 68,345,228 triangles in 274 parts and takes 1,668,197,516 bytes compressed. The 648,000 request leaves enough geometry for both faces of the wings, the edge tears, fangs and feather barbs. The resulting `target/glut/skimmer.pack` takes 74,181,115 bytes. Levels have 643,364 / 257,344 / 114,456 triangles. The rest pose is 6.22 m across, 2.96 m high and 3.14 m long. The art check found no loose pieces and reported 0% flat and empty. The GLB contains 97 images at 1024 square, with 32 sets of colour, projected normals and surface properties plus the eyes' emission map. Six bodies use the same 33 slots. Old Hunger and skimmer alone could use 190 of the 192 sharp slots if all their surfaces were needed at once.

Exposed UV area gives the following averages in pixels per metre, calculated as for [Old Hunger](OLD-HUNGER.md).

| Area | Pixels/m |
| --- | ---: |
| Eyes, feathers | 1,882 and 1,854 |
| Teeth, gums, throat | 1,213 / 1,400 / 990 |
| Brow and cheeks | 998–1,317 |
| Dart, outer valves | 1,115 and 681–779 |
| Claws, tail plates | 585 and 531–880 |
| Wing field, surrounding skin | 403–406 and 311–314 |
| Fingers and leading arm | 330–334 and 225–227 |
| Breast and dorsal plates | 317 and 298 |

The membrane test found 177,108 edges with exactly two faces each. Coincident copies had matching weights. Across all authored keys, the largest elongation of an edge longer than 10 mm was 29.5% for hover, 17.9% for flight and 29.3% for throw. The shortest compressed to 59% of rest length. No feather crossed either side fang. The engine read 0 / 35 / 0 m/s in hover, flight and throw. Before release the dart stayed within 0.272 mm of the socket in the pack. At frame 30 it was 4.486 m clear.

On Linux, Ryzen AI MAX+ 395, 125 GiB, cores 16–23, Blender 5.2.6 at eight threads, sculpt and save took 79.9 s, bake and export 143.6 s and import 24.5 s. The 21 engine shots took 25.7 s and the three films 31.2 s. No size or pack errors at these settings. No engine code, budgets or pass marks changed. These are offline render times. They do not measure the game's frame rate.

## Seven style checks

In `target/glut/skimmer/6/` I checked the following.

1. **Silhouette.** The span, hanging hook and launcher in `black.png` separate it from the ground fighters at once. In exact side view one wing hides the other. In `sky.png` the torn bat outline is strongest and the tail crosses the chest.
2. **Grey.** In `grey.png` a dark body connects the broad quiet sails and the light accents on the face and projectile. The hands and head carry the dense detail. The small scales make the shoulder busier than the rest.
3. **Side colour.** Blue, red, teal and yellow are distinct overhead at 60 m in `sides.png`. Two neutral fields cover 19.32% from that direction, 24.21% looking up at 75° and only 6.52% at one low rear angle. Only the two web materials take tint. This includes their vessels. Everything else uses keeps. In `flock.png` the arms hide much of the colour at some points in the beat.
4. **Fragment.** The split along aged ivory against the dark core in `piece.png` suggests the Glut. The hooked scale in `backplate.png` is a stronger identifier.
5. **Half a metre.** `eye.png`, `plume.png` and `mouth.png` show the slit iris, individual tooth sockets and the remains of a meal. `tail.png` shows the barbs over a dark root. `digit.png` and `skin.png` show thin tears and branching vessels. The wing's colour transition is smooth in outline but abrupt. The backs of the arms, deep folds, some tips of the ripped skin and the wrist remain soft or angular up close. The quality is uneven at this distance.
6. **Family.** In `family.png` the horn, warm eyes, yellow claws and red-brown tissue belong with the other three. The absence of feet and the height of the hooked tail in flight distinguish it from a small needler.
7. **Private comparison.** The front, rise, throw and 25 m pictures retain the bat silhouette, open face and curled launch posture. The scalloped skin, staggered leading scales, four-part dart and torn feathers are specific to this creature. No reference picture was traced or used as texture.
