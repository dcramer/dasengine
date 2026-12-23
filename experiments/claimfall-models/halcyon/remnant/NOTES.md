# The third Duelist

## Fitting 1

At 40 m the tilted knee shield and two unequal lights survive in outline. All four sides read well in colour, a little too strongly at 24.2% viewed from 48° above. The back of the mantle shows through the curtain. The diamonds on the thighs still belong to the previous costume. The replacement shard is pink like a lip and the straps look like loose coils at half a metre. The pointing wrist misses the hem. Contact passed but the finger and front hem stretched in motion and the low detail torso stretched in the fall. The worst edge on the idle was 11.65 times its length.

## Fitting 2

The outline still shows the fallen machine's shield. The satin fields read clearly in blue, red, yellow and teal at 20.0% overhead. The cheek is visibly a different glaze. The front hem follows the hand. The new buckles are visible from the outside but the projecting slots on the old emitter interrupt the second belt. The break in the shins and the cut line on the left are hard to find. The lit eye slits are lifting off the mask near the temples. The one remaining edge over the limit is in the waist at level 6 during the bow, 2.103. The knees and blade go through the floor by about 15 cm in the fall.

## Fitting 3

The crest and cut-down greave now read from behind. The shield still has a large uninterrupted green area. The chips in the knees and at the breast read as small gilded repairs, strongest on the knee. In black the light blades differ sharply in length. Colour coverage is 20.1%. All eight levels passed at 60 Hz, with a maximum ratio of 1.9633. The knee settled 0.73 mm above ground and the long light stayed at least 55 mm clear. The idle elbow comes up over the hand, the short arm runs through the train and the back hem is too regular.

## Fitting 4

The wrist now tugs the front tab into position and the arm clears more of the train in the run. The side projects to 20%. The knee, both lights and the cloth clear the floor. At level 5 the twist at the chest stretched one edge just over the limit, to 2.001747 at frame 19.5. On a cold build Blender renamed the head wires because the first donor had already supplied other wires. That lost the three old gold seams in the close shot. A fifth build will load all three donor sets into separate caches before assembly and check those seams by name. The run camera also trims a toe as the foot comes forward.

## Fitting 5

The gold seams returned in the mask close-up and the three staples are visible from above. The shield reads first in black, the crescent of blue beside it reads from behind. Restoring those meshes changed the coarse simplification. At level 6 a 6.1 mm edge across the hidden waist stretched to 20.5 mm in the fall. The two folded ends of the undersuit will now slide under one another at each hinge, inside the shell.

## Fitting 6

The split undersuit held through the bow, the kneel and both attacks. From 40 m the missing shoulder and tilted shield break the symmetry of the original. The side view behind the shield hides part of the face. From behind, a small metal tip still shows through the top of the curtain. The stitches are coarser than the weave and the folds swing together in the fall. The short emitter is easiest to read from outside the arm. The hand and front tab overlap during the idle pull. There is no simulated contact between cloth and fingers.

Measured on the shared Ryzen AI Max+ 395 with Radeon 8060S under Linux, cores 24–29. The compressed master contains 13,046,804 triangles in 832 parts. The pack measures 2.34 × 2.20 × 1.42 m including the lights. The release import took 32.5 s for 29.5 MB. Levels run from 988,700 through 395,480, 158,192, 87,288, 34,639, 13,666, 5,428 to 2,102 triangles. There are 15 finishes with 19 unique packed skins, 18 matching earlier packs byte for byte. The celadon repair adds one. The largest patches of ivory, cast bronze, enamel and velvet measure 3,822, 3,193, 2,657 and 2,602 px/m respectively. Only velvet and enamel accept tint, covering 20.1% in the elevated 60 m test.

The 48 bones carry idle, walk at 1.24 m/s, run at 6.5 m/s, attack with two strokes per 0.9 s, bow and fall to a knee in 1.4 s. All 48 combinations of take and level passed the 60 Hz edge test. Peak stretch was 1.322214 at level 3 in the run. Planted drift rounded to 0.000 mm. The right knee finished 0.8 mm clear and the blade stayed at least 55 mm clear in the fall. The four-view H.264 film has 402 frames at 30 fps. The comparison uses one engine camera, with the first Duelist on the left, this one in the middle and the second on the right. All earlier packs and the three donor masters passed their original SHA-256 checks.

## Rebuilding

Use Blender 5.2 in a clean scratch scene from the repository root with six threads, nice 10, affinity 24–29. The original compressed masters must be installed at `~/.local/share/claimfall-models/{duelist,strider,duelist-2}/`, each named for its folder. Loading a stored copy of the third master skips the extraction and forming steps. Use a disposable copy since export consumes the working geometry.

```python
import sys
from pathlib import Path
sys.path.insert(0, str(Path("experiments/claimfall-models/halcyon/remnant").resolve()))
import trial
trial.master()  # omit if starting from the formed master
trial.export(998000)
```

With the release importer and the Halcyon review helper from the parent notes, run the following in order. The picture scripts invoke `sg render` for the engine. Use `trial.verify()` in Blender after importing the pack.

```zsh
h=experiments/claimfall-models/halcyon/remnant
nice -n 10 taskset -c 24-29 zsh $h/round.zsh 9
nice -n 10 taskset -c 24-29 python3 -B $h/cameras.py 9 lineage
nice -n 10 taskset -c 24-29 python3 -B $h/cameras.py 9 compare
nice -n 10 taskset -c 24-29 python3 -B $h/cameras.py 9 gallery
nice -n 10 taskset -c 24-29 python3 -B $h/show.py 9
```

The film uses four views at 30 Hz. The pack carries ground speed separately so the tracking views keep the root in frame. The contacts test adds that travel back to the toe positions before measuring drift. The pack edge test covers all detail levels at 60 Hz. The ground test checks level zero with the quantised weights at the same rate.

## Wear pass 1, fitting 7

The accepted pack was copied intact to `target/halcyon/duelist-3-clean.pack` and checked against fitting 6. At 10 m the open breast and unmatched knees read, and in black the right toe is visibly smaller. The four tints cover 20.9% in the overhead proof. The upper thigh is still too clean, the three sewn patches look laid on top, and the back of the trousers ends in a bare joint. The original rear shoulder trim has been removed. The gilded shatter is clearer on the knee than on the enamel. All seven levels passed with a peak of 1.404.

## Wear pass 2, fitting 8

Back and sides now have laced and strapped quilting. Real openings interrupt the silhouette at the hem and the upper repairs have visible warp and weft going through the return. At 10 m the breast reads too much like parallel bars. The upper strap buckle intersects the lining at the waist. The exposed foot still comes to the same point as the other toes. From 48 degrees above, 21.2% takes tint. The figure is distinct in all four colours and the mask keeps a clean bright centre. The movement test peaked at 1.664 in the falling hem.

## Wear pass 3, fitting 9

At 10 m the cut in the white breast, the dark crossed lattice, the unequal knees and the missing toe read together. The cloth leg has the carved back of a chair clamped to the hip. On the other leg the exposed enamel and knee are each four solid shards. From the rear the largest changes are the light through the hem and the quilting drawn tight across the legs. The metal tip is gone. The mask and surviving breast shell keep the good glaze. At 40 m the Strider shoulder and the curtain still distinguish the two sides in silhouette. In the blue, red, teal and yellow views the same fields take tint, covering 21.1% at 48° and 19.3% at 28° elevation.

On the same Ryzen AI Max+ 395 and Radeon 8060S Linux machine, the final release import took 34.6 seconds for 38.0 MB. The compressed rest master has 21,001,004 triangles in 1,420 meshes. The 2.20 m figure uses 48 bones. The pack levels have 962,276, 384,910, 153,964, 72,728, 29,074, 11,595, 4,605 and 1,761 triangles. Of 25 unique packed skins, six are new across the Halcyon packs. The largest connected pieces of faded velvet, enamel, aged porcelain, rubbed bronze, quilting and walnut measure 2,779, 2,733, 3,512, 3,036, 3,604 and 4,908 px/m. See [WEAR.md](WEAR.md) for fitting those finishes and the reusable geometry to another model.

The first fall stretched a 0.332 mm edge at a darn to 0.670 mm, with six samples over the limit. Reducing the twist while keeping a time offset between folds brought the maximum to 1.690159. Lowering the hips to seat the repaired knee overshot the floor by 0.388 mm. Raising them 0.9 mm gave 0.792 mm clearance at frame 30, with the blade at least 38.678 mm clear. All six takes passed at all eight levels at 60 Hz. The level zero foot test including 1.24 m/s walk and 6.5 m/s run measured planted drift of 0.000 mm rounded. The original packs, donor masters, clean pack and fitting 6 master passed the saved checksums.

The four-view film has 402 frames over 13.4 seconds at 30 Hz. The curtain lags and rolls through the fall. The front tab and the hand still overlap during the idle tug, and deep hip bends can bury the lower furniture fitting in the velvet or push the quilt into the belt. At half a metre the darning thread is heavy beside the weave. Fine glaze cracks disappear in flat light. At 10 m the bright replacement knee and the torn lower outline carry more of the story than the rivets do.

Review the clean fighter on the left and this one on the right in `r9/clean-tattered.png` and `r9/clean-rear.png`. Both share one camera at 10 m. The first, third and second Duelists stand together in that order in `r9/lineage.png`. The close shots of the rivets and the curtain repairs are in `r9/wear.jpg` and `r9/repairs.jpg`.
