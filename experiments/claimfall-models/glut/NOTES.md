# The Glut · nipper

The driver runs from the repository root on Linux. It keeps Blender at eight threads and the entire build on logical CPUs 16–23. Workstation here is a Ryzen AI MAX+ 395 with 125 GiB of RAM and Blender 5.2.6. No game or browser measurements.

```sh
A=experiments/claimfall-models/glut
taskset -c 16-23 zsh "$A/build.zsh" sculpt 340000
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

