# Roughneck 82

A separate trial. No change to the old miner, his rifle or any existing finish. The comparison uses the local Roughneck pack. I used no game reference images for this design. I worked from the construction of bell helmets, fire reels, mine rescue packs, quilted oversuits and pneumatic tools. The numbers refer to this worktree on the shared Ryzen AI MAX+ 395, with Blender 5.2.6 and the engine's GPU renderer. Each pass has its own compressed file in `~/.local/share/claimfall-models/roughneck-2/rN.blend` and a review in `target/outfit/roughneck-2/rN`.

## Round 1

145,894 control, 2,283,696 evaluated, 145,230 packed triangles. Temporary 512 maps. In the front silhouette the mast, overhung reel and lamp side cut away under the helmet distinguish it from the old double shoulder. The raised carry and deeper forward lean separate sprint from run. The front glass is dead, the reel looks solid, the jacket and boots look like pipes. From the side the fall leaves the gun too close to the left leg. Work on the three windows, real hose layers, the suit and the landing next.

## Round 2

395,838 control, 6,216,592 evaluated, 391,052 packed. 0 loose of 820. The bias seams read in profile and the two hose layers show through the spokes. The lamp side is flat enough. Four team colours hold at 40 m. The front reflection and eyes register up close, though a bar crowds the eye line and the highlights stare. The tool, square lunch tin and back are still blank. In the packed audit I found the first pack sank 121 mm, now 11 mm. I will put skids on it and adjust the stop. Boots have less than .001 mm measured planted drift through walk, run and sprint.

## Round 3

684,514 control, 10,776,304 evaluated, 677,850 packed. No loose pieces of 1,868. The bit, drum, gloves, heavy boots and shift lettering now read. On the landing the gun comes free and the fingers open. The bottom of the pack still passes about 10 mm below grade. From the left, the reel crank crowds the side window. The canary is dark against the inside of its cage. The elbows and knees are too smooth between quilted sleeves and metal boots. Next pass gives clearance around the bell, opens the sightline to the bird, finishes the bearings and adds wear where the tools and boots hit.

## Round 4

826,606 control, 12,985,968 evaluated, 815,172 packed. 0 loose of 2,501. The pack skids and drill now settle within 1 mm of ground. I moved the two boards back, reversed the crank, shifted the grips, opened the hands and adjusted the ankle roll. I could see the outline and eye of the bird from the back. The beak is obscured. The working end of the drill and its flutes look good. The close view down the bit caught puffs of cloth emerging through two cuff bands. The textile is too even and the opaque eyes pick up too much light at some angles. One more pass on the material and the seats of the bands.

## Round 5

I compressed the quilt under the bands, aligned stitching with the diamond seams and subdued the face behind the centre port. I checked four detail views at 0.545 m and the grips, knees and cuffs from the working side. I can now follow the cuff edge all the way across the visible sleeve. The transition into hard metal still feels abrupt. The diamonds are regular and the cage can hide the beak of the little bird. Both bird and face are fixed. The windows use a painted reflection on opaque glass.

In the black comparison the lamp and open reel flank a high bell. The flat rack nearly disappears head on. From above I aimed for a fifth of the visible area in side colour, mainly the lid of the pack, reel, arms and chest. At 40 m the pack lid carries the colour best in all four tints. In grey the lamp, copper rim, hose and turned hub separate well. See `r5/compare.jpg` for both suits, new at left, `teams.jpg` for the overhead check and `inspect.jpg` for the extra details and poses.

### Build and movement checks

* 879,406 control triangles, 13,828,208 evaluated on the master, 867,972 in the pack at level zero. Seven levels down to 5,750. 1.60 m wide, 2.26 m high including the mast, 1.83 m deep with the drill. 22 bones. 26,595,880 bytes. Blender took 181 s and import took 51.7 s.
* 29 skin slots at 1024, 28 distinct by packed mip data. Five new against the other nine Outfit packs, for copper, red brass, front glass, side glass and canvas. The build reports 1,060 pixels/m for copper, 1,352 for canvas, 3,100 and 4,713 for the windows, 2,340–3,453 for the weathered side panels.
* Art check found zero loose pieces of 2,501 and 0% flat and empty. The packed edge check reports a maximum ratio of 1.000000 over eight takes and seven levels. At 120 Hz the largest sampled drift during a foot plant was 0.00028 mm. These checks do not rule out every possible contact between parts.
* Four cameras per take in `films/`. I used 1.35 m/s for walk, 6.5 for run and the previous 1.35 multiplier for sprint at 8.775. The sprint tips the body forward and raises the bit. The shoulders stay fairly rigid under the air gear. The captive drum lowers, indexes and reseats. See `mechanism.gif` for three 0.10 s shots and the reload at quarter speed. The hands open in the fall. The drum finishes 0.13 mm above ground, the pack 0.80 mm. The pack props the miner up at the end.

### Rebuild

From the repository root, with the local Blender wrapper that invokes Blender 5.2.6 with `-t 8`, and the original Roughneck pack available for comparison.

```sh
A=experiments/claimfall-models/outfit
export PYTHONDONTWRITEBYTECODE=1 ROUND=5 TARGET=932000 MAP_SIZE=1024
export DAS_BLENDER="$PWD/target/outfit/blender"
nice -n 10 taskset -c 8-15 cargo das art check "$A/roughneck-2.py"
nice -n 10 taskset -c 8-15 cargo das art target/outfit/roughneck-2.pack most=1000000 pixels=9000 "$A/roughneck-2.py"
nice -n 10 taskset -c 8-15 sh "$A/review.sh"
sg render -c "nice -n 10 taskset -c 8-15 python3 $A/shaft_views.py r5"
sg render -c "nice -n 10 taskset -c 8-15 python3 $A/shaft_probe.py r5"
sg render -c "nice -n 10 taskset -c 8-15 python3 $A/shaft_views.py films motion"
sg render -c "nice -n 10 taskset -c 8-15 python3 $A/shaft_actions.py films"
```
