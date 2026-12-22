# The Glut · needler

The controls are in millimetres in the engine frame, facing −Z. The compressed master in `~/.local/share/claimfall-models/needler/needler.blend` is in metres in Blender's frame. It stores the joint tree, displaced forms, pigment and surface response. The bake reads this file and builds the weighted rig and maps on the reduced mesh. Rebuilding the pack does not resculpt the creature.

From the repository root on the Linux workstation, with the nipper pack and GLB under `target/glut/` for comparison, run

```sh
A=experiments/claimfall-models/glut
export GLUT_MODEL=needler
taskset -c 16-23 zsh "$A/build.zsh" needler sculpt 556000
taskset -c 16-23 python3 -B "$A/views.py" review
taskset -c 16-23 blender -t 8 -b --factory-startup --python-exit-code 3 -P "$A/check_glut.py" -- review
taskset -c 16-23 zsh "$A/sides.zsh" review
```

Omit `sculpt` to use the saved master. The number is the requested triangle budget and the importer's `most`. The actual count can come in a little under. The local toolchain and MIT meshoptimizer source in the Cargo cache are described in [the nipper notes](NOTES.md). `sides.zsh` links the renderer from the mbx build used by the shots.

## Structure

* A flattened coil carries a rising line of vertebrae, ribs and paired muscles running up and forward into the skull. The scapula, upper arm, elbow and wrist share the main voxel surface at 1.46 mm. The jaw and two gum beds fuse separately at 1.1 and 0.88 mm. The skin is displaced after merging. Rigid teeth, layered horn and the quill mechanisms need independent movement.
* Each half of the hood is a curved valve with its own hinge. The biting edges meet along a recessed midline, with small opposing teeth under the rim. Each shoulder has a separate gate and two staggered ranks of six quills. Thirteen coil bones follow the actual curve in the floor plane. The arms have different elbow and wrist heights and reaches.
* The nipper and needler share the cutting edge, tooth, cornea, eyelid, shell and soft tissue tools. Each projecting surface gets a tangent normal from its own sculpt. The underside of the tail and the treads share a sheet. Paired costal hooks share a sheet. The tip of the longer blade fits beside the small catch claws. The bake reduces area for buried islands and keeps separate wear at the working ends of both arms.
* The Blender extension timed out after 60 s trying to show the whole first sculpt from four directions. `study.py` makes a small geometry study on a disposable copy at `target/glut/needler/look.blend`. The script checks the path before saving. The master remains the source for every bake.

## Engine rounds

The cameras use level 0 and the same ground compensation as the nipper. The five near views target the head, blade, contact scales, shoulder and hood at 0.5 m. The three whole-body views and shooting pose show the outline and articulation. Rounds 1 and 2 use `SMALL=1` for 67% dimensions with unchanged cameras. The private pictures stay outside the worktree.

1. Compared with the raised profile, face and shoulder studies, the brow swallowed the eye, the coil looked like a smooth red tube between isolated scales and the quills bunched up over a round sac. Recessed the orbit, moved the eye forward and built a bony floor. Wrapped overlapping dorsal scutes and treads down the flanks, raised the long flexors and confined the waist folds to bends. Spread the quills and braced the sac with tapering plates. Also gave the hood seam a separate atlas and moved the shooting camera to reveal the shoulder. The first sculpt had 27,303,322 triangles and the first export had 510,274 on 36 surface skins. Nine shots took 299 s under shared load.

2. The eye, hook profile and spread of the quills read against the reference studies. The overhead side area was 21.06% and the four colours separated well at 60 m. The upper hood was a swollen, smooth dome, the core broke through several tail scutes and the shooting arm crossed the raised quills. Put a fan of supporting ribs beneath each hood field, drew a horn finger up the outer edge and lowered the centre of the silhouette. Corrected the transverse and vertical axes on the coil and extended the grip around the outside of each bend. Changed the sweep of the blade tips, lowered the near arm during recoil and rotated the quills towards the target. The 28,162,918 triangle source yielded 509,951 triangles on 37 surface skins. The eye region went from 810 to 1,721 px/m. Split the secondary claws and the belly bands out for the next round.
3. The hood ridges picked up the light, the teeth held against the dark slit and the tail closed up. Compared with the private three-quarter and side views, the near blade still covered the belly bands, the shoulder showed a shiny round patch behind the plates, and the contact scales lost definition in the close view. Turned the right forearm and hook out and down about the elbow with a blended transition on the continuous body. The hook pivot moves with the wrist. Built a nuchal flange and a collar around the back of the quill sac and dulled the triceps. Gave the larger caudal scutes more independent atlas space and more triangles along the tread. The third version used 28,514,312 source and 532,903 exported triangles on 40 surface skins. The overhead side field was 18.70%. Nine full-size shots took 294 s.
4. Reviewed all eleven level-0 pictures and the six style checks. The lowered arm uncovered the bands, but the oblique view of the shoulder showed bare ends on the quill roots, the side camera hid too much of the far forearm and the tail scales had much the same finish above and below. Added soft individual follicles at the roots, lowered and extended the far wrist with its own pivot and cut travel marks into the outside of the coil with a darker, dirtier edge near the ground. The fourth master was 28,988,008 triangles. The export had 553,852 triangles, 44 surface skins, 18.30% side area overhead. Eleven shots took 284 s.
