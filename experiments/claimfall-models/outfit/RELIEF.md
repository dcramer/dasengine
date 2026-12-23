# Relief watch

The final repair passes and pack measurements are under [Twenty-five years in service](#twenty-five-years-in-service). Rounds 1–4 cover the accepted clean suit.

Third Roughneck. Left behind. The files in each rN under `target/outfit/roughneck-3/` are GPU pictures of the pack. The range sheets use 5 m and crops from 40 m. Close views use 0.502 m from the aim point. In the three-way comparison the first design is left, the second centre and this one right.

## Round 1

The stance, squared rifle and bell work together in black. At 40 m the left plate makes a distinct high corner. About 19% of the overhead view takes the tint, including the leg paint. At 5 m the plate looks like an ordinary replacement marked R 17. It needs the face of a road sign and visible welded brackets. At half a metre the wear breaks into square islands, the seal hides under the helmet and too little of the air circuit shows. No tally yet.

## Round 2

The oversize arrow and bright painted elbow separate the left side at 5 m, the black silhouette has a broken shoulder line, and the overhead red to blue difference is 21%. From the rear at 40 m most colour hides. At 0.5 m the brush edge has saw teeth, the tally strokes look inked and the right end crowds its bolt. The pump is 8.9 mm below ground on landing. In the two-camera motion sheet the magazine cycles and the sign trails the arm, but I lost the muzzle in the aiming view.

## Round 3

The silhouette still reads in profile at 40 m and the width of the cut-down shell is right. The repainted sign and pump circuit hold up in the rear quarter. From above about 19.8% takes the tint. The pump lands 0.73 mm above the ground. At half a metre the blue on the old armour looks too fresh beside the replacement, the sign has three little scratches like birds and the new pipe looks almost factory fresh. At 5 m the shade of the rear grille is still heavy.

## Round 4

I projected the new scars onto the original shoulder, shin and chest pressings and marked the pipe near the clamps. The left silhouette still has the high corner at 40 m. The arrow and the letters on the sign become clear at 5 m. The rear grille and pump distinguish the two sides from behind. In the additional close views I can pick out the hose corrugations, wood and binding of the spade, seal catches, scratches and plant tin. Yellow has the weakest contrast with the sign's original yellow facing. The white arrow still shows. The last four-colour sheets are `medium.jpg`, `farther.jpg`, `swap.jpg` and `teams.jpg`. The estimate of 19.7% measures pixels within the black silhouette changing by at least 36 red-channel steps between red and blue at 60° elevation.

I used the stance and the two grips from the old powered suit, and fitted the second bell at 74.6% of its previous size. The rifle and wearer share one rig. The air line feeds a fixed adapter at the moving seal. The compressed master has the live detail stack with its viewport level lowered. The left shoulder is a bent haul-road marker on a pair of welded supports. The other is an original shell cut down and closed with a straight return. I chose a succulent that would survive missed watering. The individual keeps track of 38 days on the front plate.

My judgement against the brief is that it reads as a rifleman. Beside the private stance reference I count the bell, outline and different construction of the biggest shoulder as distinct. The original source of the sign and spade needs a closer view. The old helmet's glass uses an opaque painted reflection. It can catch so much sky that the face is lost. The small plant is static, and the scratches across the shoulder and sign look a little sharp under direct light.

### Measurements

On the shared Ryzen AI MAX+ 395 with Blender 5.2.6 and the GPU engine review driver. Round four took 82 s in Blender and 79.5 s in the importer. 1,184,394 control triangles, 18,615,984 evaluated. Packed levels from near to far are 985,694 / 394,277 / 157,710 / 63,029 / 24,976 / 9,788. 25 bones. The idle mesh including lamp and rifle is 1.61 m wide, 2.04 m high and 1.31 m deep. The importer reports the bind bounds with the rifle still at the origin. The paint on the armour is about 1,642 pixels per metre, the sign 1,743–1,763, the copper 1,061 and the main window 4,156.

Art check counted 0 loose of 3,461 pieces. The packed edge test found no non-rigid edges, maximum ratio 1.000000 across all six levels and eight actions. At 120 Hz the planted foot samples drifted at most 0.00029 mm and grip samples 0.01296 mm. The lowest point of the pump assembly finishes 0.73 mm above ground. The intersection check sampled the helmet against both shoulder assemblies, each shoulder against its forearm, the replaced forearm against the chest and weapon and the weapon against the chest and helmet every 0.1 s and at the endpoints. No intersection was reported for those pairs. It does not test every possible pair or every moment.

The pack is 30,622,288 bytes. Of 33 skin slots, 32 are distinct by mip data, 10 new against the two Roughneck packs. I checked the two-camera film sheet and decoded frames from the 487-frame, 30 fps MP4. Idle, walk, run, sprint, aim, fire, reload and fall use the first rig's durations. Walk is 1.35 m/s, run 6.5 m/s, sprint 8.775 m/s. The right-hand view now contains the muzzle through aim and fire. The shoulders follow the stride and turn with added lag. The magazine runs down on a captive slide. Both hands stay on the rifle during the fall, which leaves it high across the chest.

### Rebuild

Use the first two masters in `~/.local/share/claimfall-models/`, including the first rifle. Keep the accepted third pack at `target/outfit/roughneck-3-clean.pack` for the comparison. The earlier packs are read only. The existing local Blender launcher runs the installed executable with `-t 8`. The art script writes the new master. The separate `relief_reduce.py` accepts a triangle count after its script name in the Blender art runner for another field reduction.

```sh
A=experiments/claimfall-models/outfit
D=target/outfit/roughneck-3
Y=target/outfit/review/out/release/yard
export CHECK="$PWD/$D/w3" STEP=12
export DAS_BLENDER="$PWD/target/outfit/blender" MAP_SIZE=1024 TARGET=996000
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=8
mkdir -p "$CHECK"
nice -n 10 taskset -c 8-15 sh "$A/review.sh"
nice -n 10 taskset -c 8-15 cargo das art "$D.pack" most=1000000 pixels=9000 "$A/roughneck-3.py"
nice -n 10 taskset -c 8-15 cargo das art check "$A/roughneck-3.py"
nice -n 10 taskset -c 8-15 "$Y" edges "$D.pack"
nice -n 10 taskset -c 8-15 "$Y" poses "$D.pack" "$CHECK" > "$CHECK/poses"
nice -n 10 taskset -c 8-15 "$DAS_BLENDER" -b --factory-startup --python-exit-code 3 -P "$A/relief_check.py"
sg render -c "nice -n 10 taskset -c 8-15 python3 $A/relief_views.py w3"
sg render -c "nice -n 10 taskset -c 8-15 python3 $A/relief_film.py films"
```

## Twenty-five years in service

The owner chose the third design. I kept its accepted pack as
`target/outfit/roughneck-3-clean.pack` before rebuilding, with the corresponding
master still at `~/.local/share/claimfall-models/roughneck-3/r4.blend`. The
measurements above describe that version. For the work below I used the same
GPU review driver, shared Ryzen AI MAX+ 395 and Blender 5.2.6. Each wN directory
has a separate comparison from the same camera, with clean on the left.

### Wear pass 1

At 10 m I could see the missing shoulder corner, repaired knee and two dark
holes. At 40 m it still read as the infantryman. The face came through even
under the direct highlight. From above the side colour covered 18.1%. At 0.5 m
the primer outlined each scrape too neatly. A scrape bridged one hole, the
copper stretched over the window boss, and the dark liner came up through the
dented knee. During the fall the support fist stayed shut and the forearm hit
the thigh on the way out. I saved this attempt separately as `w1.blend`.

### Reusing the repair tools

`_field_repairs.py` takes local fitting coordinates in metres. `form` changes an
assembly in a chosen frame. Run the same `beat` calls on the shell and anything
fixed to it, then `grind` the damaged corner before fitting the new edge. Use
`punch` on the stacked sheets before joining, with the shop Z axis down the
bore. Fit the backing on the inner face. `projection` gives a contact surface
for `rub` and `strip` on a pressing. Supply actual paths in the plane of the
pressing, such as a tool's travel across a lip. `darn` accepts a curved surface
in patch coordinates, `fray` works around a cylindrical cuff, and `twist`
follows a path with laid wire or cord. `daylight` registers the lower and upper
exposure heights for `weathered`. Keep undercoat and metal on their own fixed
materials. The placements and movement belong to the wearer in `_relief_wear.py`,
`roughneck-3.py` and `_relief.py`.

### Wear pass 2

The hand now opens at the thumb and the row of knuckles, pulls clear and
swings wide. Both the thigh and gun cleared the pipe in the sampled fall, but
the pipe stopped about 26 mm above ground. The mended bellows, worn toe, wire
and stitching showed at 0.5 m. The pale scrapes were still too reflective on
the damaged shoulder. The liner stayed behind the knee this time. In the four
tints the marker and shoulder still read from the front and the upper quarter,
with the yellow weakest over the old sign. The overhead estimate fell to
17.6%. I chose to brush the top cover of the rifle with the same paint pot as
the sleeve for the last round. The full control mesh for this pass is in
`w2.blend`.

### Wear pass 3, final

In `target/outfit/roughneck-3/w3/before-after.jpg` and `ten.jpg` the ground
shoulder corner, exposed metal, welded knee strap, dinged boots and the band on
the rifle carry the change. The forearm casing, front and top views keep the
side colour visible. I measured 19.7% overhead by the red/blue difference
method above. The boots and shoulder stay distinct in black. At 40 m I can
identify the unit and sign silhouette but lose individual repairs. In the
half-metre views I can pick out the two backed bores, missing bolt, rope on
the tool lamp, air hose sleeve, wire twists, fraying and the stitches on the
bellows. The new visor leaves the eyes in view under the frontal light.

The weakest area is the rear. The pump and the backs of the greaves look
younger than the rest of the suit. The big paint chips still have quite
distinct boundaries up close and the wire partly sinks into the toe cap.
Yellow over ochre still has less contrast than the other three tints. The
glass has a fixed face and reflection. The four fingers of the support glove
open together, with a separate thumb. The palm intersects the grip while it
holds the rifle and clears it by 0.30 s in the fall.

The final master is `~/.local/share/claimfall-models/roughneck-3/roughneck-3.blend`
and matches `w3.blend`. It has 1,541,604 control triangles and 24,235,136
evaluated triangles. Blender took 56 seconds and the importer 57.9 seconds.
The pack `target/outfit/roughneck-3.pack` is 36,799,120 bytes. Its seven levels
are 990,476 / 396,190 / 194,512 / 77,227 / 30,642 / 12,026 / 4,721 triangles.
Of 39 slots, 38 skins are distinct and 10 new when compared by mip data with
the three earlier packs. The importer measured 1,083 pixels per metre on the
repainted armour, 1,746 on the brush coat, 1,058 on the bell, 4,157 on the
front window and about 1,700 on the exposed layers.

Art check reported zero loose pieces out of 3,848 and 0% flat and empty.
All 56 movement and level combinations had an edge ratio of 1.000000. At
120 Hz maximum sampled planted foot drift was 0.00029 mm and held palm
drift was 0.01025 mm. The sole minima were 0.008 mm below grade after
packing. The pump landed 0.73 mm above grade and the released forearm came
within 1.77 mm. The pipe cleared the thigh and rifle in the release samples.
The collision checks cover selected pairs and times only.

I checked the two-camera contact sheet, the close release sequence and decoded
frames of the 487-frame, 30 fps film at `target/outfit/roughneck-3/films/roughneck-3.mp4`.
It covers all eight takes with the original speeds. The two new glove bones
bring the total to 27. The previous reel is under `clean-films/`.
