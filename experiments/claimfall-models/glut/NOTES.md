# The Glut · nipper

The driver runs from the repository root on Linux. It keeps Blender at eight threads and the entire build on logical CPUs 16–23. Workstation here is a Ryzen AI MAX+ 395 with 125 GiB of RAM and Blender 5.2.6. No game or browser measurements.

```sh
A=experiments/claimfall-models/glut
taskset -c 16-23 zsh "$A/build.zsh" sculpt 390000
taskset -c 16-23 python3 -B "$A/views.py" review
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

