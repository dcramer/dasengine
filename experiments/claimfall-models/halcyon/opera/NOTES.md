# Two Halcyon auditions

These have separate names, working files and packs. No game definitions change. The old and new columns of `target/halcyon/opera/compare.jpg` use the same camera, light, tint and world scale **within** each row. The ground is at zero. The two rows have different scales. Only the previous Claimfall cast appears in the left column.

Construction studies were a cello's floating bridge and paired bouts, the asymmetrical neck, pin bank and diagonal soundbox of a pedal harp, curved ironwork, the radiating chambers of a shell, a performer's fan, porcelain repairs and the way velvet gathers at a pin. The geometry and finish maps are generated. Nothing in the workshop reads a photograph. Gold is confined to small wire, fixings and repairs. Only the diamond veneer and folded pile accept side colour.

## Duelist 2

The stance, face and costume were drawn around two different weapons. The left shoulder carries the train and the hand curls back under it. The leading foil has room to extend past the guard. Every win leaves another join on the smooth mask. The colour on the collar is cut separately from the ivory leaves. Each socket, branch of the crown and drop between the wires has its own thickness.

Every round has a shape sheet and a three-by-three inspection sheet in `target/halcyon/duelist-2/rN/`. The latter centres the mask, bridge and the back of the right heel at 2.62, 0.873 and 0.19 m frame widths. The last lens is 0.5 m from its mark. In each row the wide view keeps the body centred.

| Pass | Finding and change |
|---|---|
| 1 | The hem ran the wrong way in the first fitting. Reversed the fastening and lowered the pelvis for the step. The first pack still had a plain bridge, a heel dipping about 2 mm into the floor and just 7.8% side colour at 60 m. |
| 2 | Fitted a pierced bridge and strings, extended the velvet to the shoulder caps and set the sole on the measured ground. The high collar read frontally, its back looked bare and a distant cloth edge reached 2.063 times its length. |
| 3 | Reduced the bend between cloth joints. Added a basque, sleeve jewellery and a stitched train. Peak stretch fell to 1.160. The foil angle wandered and the falling body rested against its point. |
| 4 | Turned both blades out before contact and restored the point. Added eyelid chasing, heel pins, crossed wire and high openwork. From the back, white ribs dominated the fan. At the end of the fall the cape still stood up. |
| 5 | Set peacock eyes and marquetry in the reverse and let the cloth turn down after impact. The face, string bridge and heel now reveal three different crafts at hand scale. |

The 22-joint pack contains idle, walk, run, lunge, bow and fall. The slow walk travels at 1.48 m/s and the run at 6.5 m/s. Testing packed foot vertices at keys and halfway between gave a maximum planted drift of 0.001 mm rounded and lifts of 181 and 334 mm respectively. The greatest edge ratio over all movements and levels was 1.3481 on the train at level 8 in the run. The hand-width pictures show real relief, crackle, pin heads and the flower under the heel guard. On the largest individual pieces, the mask glaze has 4,003 px/m, satin 2,230, veneer 2,091 and pile 2,657.

The dark silhouette reads as a ruff, long legs and crossed points. A dark core holds between the white shin pieces and basque. The four colours survive most clearly at the train and sleeve. The projected colour fractions are 16.9% at 60 m from above and 18.3% at 8.4 m oblique. The mask, fan, cello waist, ivory, rose light and court dress change all six comparisons with the earlier fighter. The foil, pointed stance and long curves keep the family connection.

## Spindle 2

The bronze pillar and arched soundbox meet in a shoe above a fixed bearing. The shoe, pins, diagonal string rail and open scrolls turn together. There are seven pedals. The light strings and their fine bronze cores use separate sets of fifteen joints. Weights fall to zero at both ends of a vibrating string. The counterweight hangs forward on its own pivot. String five comes late on the back of the turn.

The three rows of `target/halcyon/spindle-2/rN/study.jpg` inspect the volute on the crown, one tuning pin and the rear bearing stamp. Frame widths are 13.75, 4.583 and 0.19 m. The last camera stands half a metre off each detail.

| Pass | Finding and change |
|---|---|
| 1 | The asymmetrical top and open triangle worked. The side hid the string plane, the caps streaked and colour measured 6.4% from above. The importer mistook the moving string ends for feet. |
| 2 | Opened the outer braces, set in the keys and mapped each cap in its own plane. A 778,464 triangle export initially hit the four-repeat limit on the broadest cut end. Limiting the diameter in UV space and resampling the saved master fixed the import. The stationary root suppresses the accidental pace. Projected colour reached 21%. The shell had pink bands like a planet. |
| 3 | A lower pierced cup, curled buttresses and side galleries carry the pearl. A nacre finish gives it a cloudy blush. Extra cameras along the flank found buried veneer and a crowded crown. |
| 4 | The belly now carries a separate closed sheet following the curve of the soundbox, with its own edges and studs. Seated the rosettes, cut pin surrounds and chased the maker's stamp. The underside of the arch still creased and the projected colour had fallen to 14.4%. |
| 5 | Cut paired strips around the ivory spine and conformed the marquetry to the changing radius of the arch. Replaced the bands around the foot of the diagonal with round castings, anchored the stud backs and increased the resolution of the pearl. |

## Repeating the work

Use a disposable empty Blender scene. The generator clears that scene, saves the dense pieces and the bone table as a compressed copy, then samples the working pieces once for the GLB. The masters store the formed shapes with simple display materials. The exporter applies the procedural surfaces, UVs, rig and takes. To sample again with a different budget, open a **copy** of the master in a fresh session and run only the import and shipping lines below. The `edition` value names an archive. Git history holds the earlier designs.

From the repository root, in Blender Python with the process and threads on CPUs 24 through 29 at nice 10, run one of the trials at a time.

```python
import sys
sys.path.insert(0, 'experiments/claimfall-models/halcyon/opera')
import stage
print(stage.build('duelist-2', 5))
print(stage.ship_trial(998000))
```

For the instrument use `spindle-2` and budget 999500. The pack and pictures use the release importer and the local review binary from the parent workshop. The latter uses the engine renderer, sampler and reader. Its default is level zero. The renderer runs in the render group on the GPU. Set the six-CPU affinity and priority once in the shell.

```zsh
nice -n 10 taskset -c 24-29 zsh
export OMP_NUM_THREADS=6 OPENBLAS_NUM_THREADS=1 CARGO_BUILD_JOBS=6 RAYON_NUM_THREADS=6 PYTHONDONTWRITEBYTECODE=1
h=experiments/claimfall-models/halcyon
t=target/halcyon
mkdir -p $t/opera
cargo build --release -p das_import
cargo build --release --manifest-path $h/review/Cargo.toml --target-dir $t/build
cp $t/build/release/review $t/review
for n in duelist-2 spindle-2; do
    zsh $h/opera/round.zsh $n 5
    python3 $h/opera/show.py $n 5 lobby films strings
done
python3 $h/opera/programme.py
python3 $h/levels.py duelist strider bulwark kite threshold votive sanctum spindle still duelist-2 spindle-2
```

The comparison requires the existing Claimfall packs in the same target directory. In Blender Python run the parent `proof.py` with arguments `-- NAME r5` and `contact.py` with `-- duelist-2`. The colour proof counts the pixels of visible faces with no keeps flag in a projection with flat pigments. Density uses UV area over the largest connected piece for each finish. The edge test reads the compressed pack and checks every level at 60 Hz. The four-angle sheets sample each movie at eighths. The viewing reel repeats the shorter takes at normal speed. The tracking film follows the long strings during the turn.
