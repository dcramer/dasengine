# Nipper · Left behind

The new animal is a stray with the Nipper's low centre of gravity, two raised weapons, splayed running toes, thin hocks and swept fins. A miner's pick replaces its right blade. The back of the eye in the forging is wedged and riveted. Skin has grown over the grain of the handle. The long muzzle, nostrils, cheek ribs, eyes, skull and mandible are new. The split shell of a hard hat has a shoe for a missing lamp. An extended band and its punched holes survive from an earlier owner.

## Engine reviews

Each round has the four black shapes, views from front three-quarter, side, rear and overhead, four tints and a sheet each of 40 m, 5 m and half-metre views. The near cameras use a ray into the exported triangles. The films and rehearsal frames are engine renders. The source pictures were consulted only for proportions and distinctness.

1. 935,790 triangles. The pick reaches clear of the surviving natural blade in profile but is foreshortened from the front. The cap crown looks black, the tip scarcely catches a glint, and the back patch reads as two square plugs. The projected side field is 17.37% above. The imported walk, run and attack pass at level zero. The new scratch pulls the tissue at the pelvis to 5.18× and the fall reaches 3.70×. The importer also infers a walk from the splaying feet of the fall.
2. 937,631 triangles. Flipped the helmet crown normals, formed a pressed plate across the saddle, opened the gums and spaced out the worn fasteners. From the other front quarter the pick is clear. At 5 m the helmet is too cleanly complete, the upper arm graft looks like fingers around the haft and the end of the cutting edge still reads dark. The broad patch reduces overhead tint to 14.98%. Unloading the skin of the rump progressively onto the pelvis and femur before adjusting the byte weights brought all 45 movement and level combinations below 2×. Worst 1.98306×. Coarse reduction still lifts toes by up to 45 mm.
3. 951,220 triangles. The cut edge of the helmet sinks into the temple, a longer polished point separates from the dark forging, and the shoulder and back show more colour (16.81% overhead). The ankle correction brings the planted toes back to the floor. All 45 combinations pass, max 1.99069×. Three issues remain in these views. The chin passes 33 mm below the floor in the strike, the tail passes 110 mm below it in the fall, and the upper shoulder still catches too much light. The narrow frontal view hides the handle. Keep an oblique view as well.
4. 955,450 triangles. The skin between the shortened shoulder flutes and at the bases of the vanes brings the overhead colour field to 18.62%. The new bite timing leaves the jaw clear, with the blade at its lowest at frame seven and the pick at ten. The tail clears too. The new near-side flute, however, sinks 17.36 mm in the last frames. In idle the toes crowd the collar buckle and in the one near view of the graft the broken horn tips look too evenly spaced.
5. 955,450 triangles. Folded the arm in so the new ridge supports the fallen weight. The low point on the whole animal at level zero is now a rear toe 0.10 mm through the floor during the collapse. Shifted the raised paw 23 mm outward during the scratch and varied the fracture above the haft. In the small black views the bent ends separate in profile. From straight ahead the grip is still easily hidden. The chin and cheek read best from the pick side. In the rear view the repair is visible between the taller fins. The new skin in the shoulder reads in strips in the side view and some plates crowd one another at the bend. Side area by projection is 9.05% front, 17.20% side, 15.96% rear, 18.62% above.

## Accepted clean version

The low four-footed runner, swept ridge and two high weapons are familiar. Against the two private stance pictures the outline, hound head and largest weapon are different. A straight wooden handle with a steel pick on the end and the pressed helmet change both the silhouette and the material. At 40 m the strap, eyes and tin disc disappear. The pick identifies the swap most clearly at an angle. This is my reading of the five-second check, pending an independent viewer.

The compressed master is 18,205,758 triangles including 5,288,250 in new surfaces, 569 mesh objects and 37 bind points. The 102,380,031 byte pack has 955,450 / 382,179 / 152,870 / 86,381 / 34,207 / 13,594 / 5,371 / 2,100 / 822 triangles. The level-zero envelope is 1.33 × 1.43 × 2.06 m including the raised poll and the tail. The compressed skin comparison counts 56 skins, 36 identical to the previous Nipper and 20 new. The new tile repeats raise the importer's estimates to 3,009 pixels/m for the shaft, 4,992 for the helmet and 5,403 for the muzzle. The surviving blade has 1,752 and the front legs 1,424–1,436. These are UV densities, not unique painted pixels.

Measured on the Ryzen AI MAX+ 395 workstation, CPUs 16–23. Cached round five import took 29.5 s. In the packed output all 45 level and take combinations pass the 60 Hz edge test including the midpoints of the 30 Hz keys. Rigid edges with identical weights cannot grow. The rest are checked explicitly. The highest ratios were 1.95683 idle, 1.92702 walk, 1.92989 run, 1.72636 attack and 1.96335 fall. In the last case a 4.834 mm edge becomes 9.490 mm. These are samples, not a continuous-time proof.

At 120 Hz over the planted intervals on all levels the worst contact displacement was 0.00012 mm walking, 0.00024 mm running and 0.00000 mm attacking. The scratch transitions have 0.43020 mm of motion on the lifting foot near contact. The other three feet hold. The feet spread in the fall. The blade reaches its low point on frame 7 and the pick on frame 10, 100 ms later. Attack uses 14 intervals at 30 Hz (0.467 s against the 0.45 s weapon interval). The earlier walk and run travel at 0.56 and 9 m/s. `5.stretch`, `5.measure`, `5.log`, `5.weights` and `skins.txt` live under `target/glut/nipper-2/`.

## Reproduce the worn version

Run from the repository root with the release libraries that mbx builds for `cargo das import` and `cargo das shot`. The input is the accepted `target/glut/nipper.glb` with the walk and run from `locomotion.py`. The accepted pack is read only for the comparison. Run the following commands one at a time.

```zsh
A=experiments/claimfall-models/glut
D=target/glut/nipper-2
nice -n 10 taskset -c 16-23 zsh $A/stray.zsh 8 build 828000
nice -n 10 taskset -c 16-23 zsh $A/sides.zsh skins nipper-2-clean nipper-2
nice -n 10 taskset -c 16-23 zsh $A/portion.zsh nipper-2 levels levels
nice -n 10 taskset -c 16-23 zsh $A/portion.zsh nipper-2 film films
nice -n 10 taskset -c 16-23 zsh $A/stray-review.zsh 8
```

Keep a copy named `target/glut/nipper-2-clean.pack` before the first worn build. This supplies the left column of the comparison. The clean version can also be rebuilt at commit `2117d70` with `stray.zsh 5 build 960000`.

The last number on the build line is the total triangle target. The accepted reduction stays fixed. `graft.py` spends the balance on the new sculpt and saves full resolution grids as well. `stray_body.py` applies the same cuts, compression and tuck to the accepted sculpt and its UV reduction. The latter keeps the baked maps, so the stretched and cut patches have the original tangent detail. `stock.zsh` builds a private copy of the importer with a local cache of encoded skins. No change to engine code or file formats. The pack needs the final pass in `distant.rs` after each import. It removes false forward travel inferred from the collapse, restores toe heights and rebinds the stretching joints. Use `stray.zsh 8 render` to repeat just the photographs. The renderer in `portion.rs` uses the engine on the GPU under the render group with a floor at zero.

For the sculpt, copy the accepted `nipper/nipper.blend` to `nipper-2/source.blend` under `~/.local/share/claimfall-models/`. In that copy run the following in Blender from the worktree with eight threads, CPUs 16–23, nice 10 and bytecode disabled.

```python
import runpy
runpy.run_path("experiments/claimfall-models/glut/stray_master.py")["save"]()
```

The compressed sculpt carries the bind coordinates and the new packed finishes. The five animated takes and the byte weights are built at export. In an empty Blender session run `study()` from that script to export the approved grey outline to the trial folder. Then use `nice -n 10 taskset -c 16-23 zsh $A/stray-review.zsh history` for the matching cameras.

## Clean review files

Under `target/glut/nipper-2/` the fifth pass is in `5/`. The original history sheet, levels and movies are archived in `5/accepted/`. See `5/quarter.png`, `5/back.png`, `5/graft.png`, `5/close.jpg`, `5/teams.jpg` and `history.jpg`. The last uses the approved grey outline with engine tint, then the accepted model, then this trial at the same scale, camera and light. `movements.mp4` is 334 frames at 30 Hz with side, detail, rear and overhead views. The second camera shows the paw against the collar and looks along the gap between the two weapons for the strike. The pick stays raised off the floor on the folded arm in the last pose.

The transition sheets in `levels/` straddle 1.219, 4.527, 13.803, 29.603, 49.339, 79.020, 97.011 and 113.269 m, standing and running. No obvious jumps in the body at those distances in this render. At the last transitions the whole unit is only a few pixels tall. The sheets cannot establish the state of the tiny joints there, hence the separate packed mesh checks.

## After 25 years

The accepted version through round 5 is preserved in `target/glut/nipper-2-clean.pack` (SHA-256 `f4aa590867cf50529888865ff9e1b6ad50218218fe6a1fc5da4d4562a9b1944a`) and a separate clean master. The builds below supersede it in place.

6. The first worn pass is 805,036 triangles, 41 skins and 78,384,331 bytes. At 10 m the pick now reads from the front and the broken side of the fan is clear. The new camera on the paw shows clearance under the shortened plates. The shelf of shell is duller and the eye and mouth still catch light. At 0.5 m the raised double scar looks like a band around the leg, the opposite ear folds back on itself and the bite in the tail has a lifted rim. The outward carry also raised the pick's strike to 251 mm. The side field covers 19.82% overhead. All 45 edge checks passed at 60 Hz.

7. The second worn pass replaces the two floating rims with continuous wounds. The flank skin puckers towards the diagonal seam and the tail has a pinched and discoloured bite. Tension is baked across the UV islands and carried into the master as point pigment. At 10 m the tall vane on the far shoulder now peeks out behind the sheared one. The 19.66% overhead field holds. The side and scratch frames show ribs but the lowest one clips by 1.38 mm during the fall. The unbroken hook still has a long clean upper edge, and the collar fibres are hidden under the cheek. Inward roll brings the point to 193 mm on frame ten. All 40 combinations pass across eight levels, worst 1.96093×.

8. Final wear pass. The remaining blade has a spalled edge where the blow glanced off, with abrasion along the split. The elbows have shorter parallel scrapes. Lost stitches at the two rub points let fibres escape the edge of the collar, beside an oval blue buckle and the square original. The half-metre helmet view exposed a bug in the first export of this pass. The modeller returned the working surface after storing a separate copy. Later cuts to the brim and nicks in the adze end went missing. The grid now stays editable through export. Rebuilt and photographed the corrected version, verified it in the master and added a regression test.

### Results for the worn Nipper

* The 488,898,861 byte compressed master has 19,159,858 triangles in 611 objects, including 6,242,350 triangles of new work. There are 37 controls and five takes. The game pack has 823,488 / 329,395 / 131,758 / 82,814 / 32,800 / 13,089 / 5,222 / 2,042 / 811 triangles, with a 1.53 × 1.42 × 2.06 m envelope. The wider carry changes the span. The original 0.8 m back ridge stays in place.
* 78,772,563 bytes against 102,380,031 for the clean pack, down 23.1%. The 36 original body maps occupy 30 skins after gathering eight less exposed maps on two sheets. The 20 kit finishes occupy 11 skins after gathering twelve on three sheets. Total 41 against 56. Three packed skins are identical to clean. Drying the original materials changes their encoded data, so 38 count as new when both versions load at once. The two packs use 94 distinct skins together. Keep clean for comparison. The finished model only needs its own pack. No engine changes.
* In the final import the ash shaft measures 3,436 pixels/m, the helmet 4,990, face 5,516, natural blade 1,752 and tail 1,206. These are densities of the UVs including repeats. The colour mask measures 19.69% overhead, 18.12% from the side, 15.86% from the rear and 9.34% from the front. The pickshaft, split crown and profile of the broken fan are the clearest changes at 10 m.
* 45 movement and level combinations passed, across all nine levels. Worst edges by take at 60 Hz were 1.96020× idle, 1.92847× walk, 1.92979× run, 1.87483× attack and 1.96120× fall. The last stretches an 18.569 mm edge to 36.418 mm. The 144 planted contact checks sampled at 120 Hz gave 0.00000 mm drift for idle and attack, 0.00012 mm walking and 0.00024 mm running. The scratch lift and return are keyed within the raised interval. The horn reaches its low point at frame seven, the pick at ten. During collapse the rib clears and one rear toe misses the plane by −0.01 mm.
* Reviewed level transitions standing and running at 1.655, 5.870, 21.263, 37.659, 65.737, 86.481, 107.797 and 131.757 m. I could see no distracting jump in the near pairs. Small changes to the last few levels are hard to judge at the size rendered. Cached import took 19.1 seconds on the Ryzen AI MAX+ 395. Scripts ran at nice 10 on CPUs 16–23 and used the render group for engine shots.
* Remaining faults. The wire turns are quite regular. The notch on the aft fin is angular in extreme close-up. The horn obscures much of the original crack in the helmet. At 10 m the smaller mends disappear and straight ahead the body shows relatively little side colour. The scratching leg now passes below the shortened plates but still hides part of the buckle in the middle of the rub.

The live pack is `target/glut/nipper-2.pack`. The master is `~/.local/share/claimfall-models/nipper-2/nipper-2.blend`. In `target/glut/nipper-2/`, see `8/comparison.jpg` and `8/ten-pair.jpg` with clean on the left. `lineage.jpg` shows the original, clean and worn versions. See also `8/quarter.png`, `8/back.png`, `8/lid.png`, `8/binding.png`, `8/damage.jpg`, `8/scratch.jpg`, `8/teams.jpg` and `movements.mp4`. See [WEAR.md](WEAR.md) for the shared tools and six tests.
