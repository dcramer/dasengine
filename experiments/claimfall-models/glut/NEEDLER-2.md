# Needler 2 · a hunting pitcher

Separate design and pack. The accepted Needler is a read-only scale companion. I used botanical and animal studies only, with no game reference pictures. Observations from the illustrations and photographs on the Nepenthes, N. veitchii, Slug, Lamprey, Sea anemone, Eunice aphroditois and Cactus pages informed the rolled lip, vertical folds, staggered blades, broad pedal sole and sensory fringe. No source images go into geometry or textures.

## Engine rounds

1. 8,751,350 source triangles, 843,948 packed. Tapered both ends of the foot after the black silhouette check. The three half-metre views showed a zigzag at the lip and interfering spines, straight parallel veins on a flat lid, and a blunt hook over a skirt like a stack of straps. Too little tint overhead at 16.48%. The crawling sole held contact even at L6.
2. 10,369,550 source, 938,252 packed. Broader sole, a smaller dark rolled rim with separate ribs, branches and scraps on the lid, counter-hooks and tendons. 17.93% tint. The lid vessels end abruptly, the top of the foot has a bald patch and the first volley moves as one long spear. The distant clumper put consecutive weights on nearby vertices out of phase and five L6 edges exceeded 2× during crawl. L0 peaked at 1.782×.
3. 11,724,600 source, 948,934 packed. Nine opening valves, seven separate releases with aim frozen at launch, wider gill field, leading pedal shields and hooked grips. At L6, rebinding the pads from the reduced coordinates took the maximum crawl extension from 2.396× to 1.603×. Overall worst 1.830×. All four hooks within 0.016 mm during launch. The back feelers can pierce the plate, the rings underneath read thin and the plate veins still end in straight lines. The burp is too close to the idle animation.
4. 12,958,850 source, 961,418 packed. Moved the fringe out of the hinge arc. Raised vessels fork from the same parent, with a central ridge and a scrap of rib cage. Added a swallow, recoil and spittle to the burp. Broadened the stalk. Overhead tint fell back to 17.95%.
5. 13,177,850 source, 968,264 packed. The gills now extend over the leading mantle. Tint rose to 19.90% from above, 15.15% three-quarter and 12.43% in profile. The smaller branches settle into the lid. The three half-metre frames show the rack, the meal on the lid and the low hook. The rib scrap still looks quite clean, the leading skin catches a broad highlight and the short ribs are rather evenly spaced. The last reduction threw seven edges over 2× in crawl. Restoring the longitudinal interpolation at 350 L6 vertices brought the peak on that level from 2.899× to 1.576×. No smoothing or geometry changes were needed.


## Rebuilding

On the Linux Ryzen AI MAX+ 395, cores 16–23 at nice 10. The live Blender workspace used 5.2.6 with CPU affinity and niceness set before generating the grids. Engine pictures used the Radeon through the render group. This is an offline inspection, without game frame rate measurements. The release renderer uses the same libraries as `cargo das shot`. From the repository root, with the accepted pack present for the comparison, run the following in order. These commands replace the trial outputs.

```zsh
A=experiments/claimfall-models/glut
T=target/glut
n=needler-2
nice -n 10 taskset -c 16-23 zsh $A/portion.zsh $n master 5 971000
nice -n 10 taskset -c 16-23 zsh $A/pitcher.zsh 5
nice -n 10 taskset -c 16-23 zsh $A/portion.zsh $n group 5
nice -n 10 taskset -c 16-23 zsh $A/portion.zsh $n film films
nice -n 10 taskset -c 16-23 zsh $A/portion.zsh $n levels levels
nice -n 10 taskset -c 16-23 zsh $A/pitcher-review.zsh 5
nice -n 10 taskset -c 16-23 zsh $A/sides.zsh skins nest needler-2
```

For a different budget, use `reduce` in place of `master`, a new round folder and the desired triangle count. The external master is `~/.local/share/claimfall-models/needler-2/needler-2.blend`. Each round also has a separate compressed `round-N.blend` in that directory. The Blender project stores anatomical grids, material keys, control locations and the bind order. The script assigns textures and animation on export.

The trial uses the existing Glut lofts and shared finishes. Added an optional weighting callback to the grid exporter. The same GPU review utility now compares two Needlers in one scene. `stretch.rs` measures contact drift at 120 Hz and tests the four hook tips through launch. As before it checks every edge on every take at 60 Hz, using the packed bone indices, byte weights and engine interpolation. The tests cover sampled extension and ground contact. They cannot rule out every possible intersection between moving surfaces.

## Motion

* `idle` tastes the air around the lip with 14 separately pivoting feelers. The hinge sector stays open.
* `slow` at 0.94 m/s and `crawl` at 6.5 m/s move a pedal wave through 25 stations. The sole, edging, wrinkles and leading shields use the same linear interpolation along the foot. A station moves back relative to the animal by exactly the distance the animal travels while touching the plane, then lifts and recovers. The contact test tracks all vertices of the flat sole during continuous contact with the ground, in world coordinates at each visible level.
* `shoot` braces the four hooks, swallows, opens nine folds and fires seven spines at intervals of four 30 Hz frames. Reserve spines rise from a second row during the action. The lid claps and opens again. The flying quills carry the aim at release. They are visual motion in a one-shot take, independent of gameplay damage and collision. The game still owns projectile behaviour.
* `burp` hunches the stalk and opens the throat, with an arc of spittle returning to the mouth. `fall` tips the stalk sideways and folds the lid.


## Final pack and checks

`target/glut/needler-2.pack` is 33.3 MB. The bounding box at rest is 1.584 × 2.266 × 2.268 m. The 632 master objects reduce to 968,264 triangles at L0 and 78 bones. The dense regions are the rolling edge of the sole, the rim and its moving fringe, the folded throat and the two rows of long quills. The 13 skins match the Nest at every packed size, including the compressed normals. Zero new skins. Importer densities in pixels/m range from 922 on the broad side field through 2,033 on armour, 2,835 on the lip, 3,686 on teeth and 5,721 on talons. The earlier Needler pack had the same SHA-256 before and after this work, `63c0984e27430fd5a4b9182a640e8ddecf72c3279720d9214449668104076a4f`.

| Level | Triangles | Begins at |
|---|---:|---:|
| 0 | 968,264 | 0 m |
| 1 | 387,305 | 0.966 m |
| 2 | 154,922 | 2.662 m |
| 3 | 61,968 | 5.897 m |
| 4 | 24,786 | 13.106 m |
| 5 | 13,635 | 22.302 m |
| 6 | 5,425 | 110.054 m |

The last level needs the trial's extra binding step. A fresh import on its own does not pass. `pitcher.zsh` keeps the first report as `5.stretch.raw` if a fix is needed, runs `distant.rs` on the affected levels only and repeats the complete check. The pack here includes this correction.

All 42 combinations passed. Maximum extension was 1.82842× on L0 in crawl at 10/60 s on the edging between pads 2 and 3 (0.499 to 0.913 mm). Slow peaked at 1.35992×, idle, shoot, burp and fall at 1.00015× each. During continuous contact, maximum sole drift was 0.00024 mm slow and 0.00072 mm at speed. There were at least 498 vertices on the ground at speed on L0 and two on L6. Maximum hook error was 0.01532 mm during launch at L0. See `target/glut/needler-2/5.stretch` for each worst edge.

I compared both sides of every switch in stills and in crawl at 0.32 s. Fine grain changes on the nearest cut. The fringe thins at distance. I saw no large shift in the profile or tear along the foot in the paired images. At the last switch the animal is down to a few pixels.

## Seven looks

The final pictures are under `target/glut/needler-2/5/`.

1. In `black.png` the lid sticks out beyond the mouth on a thick bent neck, over a flat creeping foot. The large gap under the plate is clearest in profile.
2. In `grey.png` the stalk and throat form the dark core. Most contrast sits around the weapon and plate. The short mantle ribs make a busier stripe than I wanted.
3. At 60 m in `tints.png`, blue, red, turquoise and yellow separate on the lid. The body reads as one dark mass below it, with little left of the hooks. At 40 m in `range.png` the pitcher shape is clearer than individual teeth or the wave in the sole.
4. `piece.png` isolates the worn, mottled ivory against a red socket. The horn finish belongs with the other Glut, though the crop alone could be from any of several of them.
5. `detail0.png`, `detail1.png` and `detail2.png` are 0.5 m from the rack, the scraps on the lid and the near hook respectively. The rib ends and skin beneath them look more regular than the weathered quills. Some vessels look laid on top at this distance.
6. `old-new.png` shows the accepted Needler on the left and the trial on the right. Both wear the same brown horn, damp red skin and aged ivory. The new animal carries the weight lower and wider.
7. I count four differences under **Far enough**, judging against the accepted design and the written brief. The outline, the eyeless feeding opening, the dominant hinged plate and rack, and the visible pitcher on a slug foot are new. The colours and materials deliberately stay with the family. I did not use pictures of the old game.

I checked the side, rear and overhead frame sheets for all six actions and individual frames of the volley, burp, crawl and fall. The lid obscures the reloading row overhead. The side view shows the launches better. The spittle follows a conspicuously neat return arc. The shot is a single volley with a visible second row, and has no transition from the end of that volley into another one. The creature falls onto its side while the broad foot stays upright. The films use tracking cameras with metre marks moving under the two crawls.

`target/glut/needler-2/movements.mp4` plays all three angles together at 30 fps for 12.6 s. The two crawls repeat so the wave can be followed. The 18 original films and frame sheets are in `target/glut/needler-2/films/`.
