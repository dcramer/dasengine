# The Glut in motion

From the repository root on the Ryzen AI MAX+ 395, Linux, Blender 5.2.6, cores 16–23. The movement scripts use the release libraries built for `cargo das shot`. No browser timings. The pack files are under `target/glut/`. For each of the four mobile bodies, `films/`, `above/` and `rear/` contain GIFs, 30 Hz source frames and contact sheets. See [Nest](NEST.md) for the hall movies.

```zsh
A=experiments/claimfall-models/glut
taskset -c 16-23 zsh $A/sides.zsh stretch nipper needler old-hunger skimmer nest
for model in nipper needler old-hunger skimmer; do
    for view in films rear above; do
        GLUT_MODEL=$model DECK=${view:#films} taskset -c 16-23 zsh $A/motion.zsh $view
    done
done
```

## Longest relative extension

The stretch tool unpacks the shipped shapes, including generated detail levels and quantised weights. It tests each distinct triangle edge at all keys, halfway between keys and at the end (60 samples/s). Equal weights on both ends can only preserve or shorten an edge under a blend of rigid transforms. The program skins every other edge with the engine's interpolated pose, prints vertex numbers, bind coordinates, materials, joints and the worst tick for each level and exits with failure for anything over 2×. The combined results are in `target/glut/stretch.log`. All 61 combinations of shape, take and level passed. The importer generated four levels for the revised Nest hull, down from five on the original. The audit still checks every level in both shapes. The check is sampled. It cannot rule out intersections, compression, or a maximum between samples.

| Take | Old L0 | New worst across levels | Rest → moved, mm | Tick / 60 |
|---|---:|---:|---:|---:|
| Nipper walk | 5.891 | 1.93131 | 2.644 → 5.107 | 18 |
| Nipper run | 21.604 | 1.96273 | 15.737 → 30.887 | 12 |
| Needler crawl | 223.223 | 1.94106 | 16.306 → 31.651 | 2 |
| Needler slither | 230.121 | 1.90410 | 16.306 → 31.049 | 0 |
| Old Hunger stand | 1.117 | 1.06940 | 181.006 → 193.568 | 0 |
| Old Hunger walk | 1.736 | 1.42919 | 23.172 → 33.117 | 32 |
| Old Hunger sweep | 1.429 | 1.42462 | 64.368 → 91.699 | 74 |
| Old Hunger charge | 2.499 | 1.72883 | 22.458 → 38.826 | 20 |
| Skimmer hover | 3.511 | 1.80181 | 0.389 → 0.701 | 18 |
| Skimmer flight | 3.692 | 1.37344 | 0.389 → 0.534 | 12 |
| Skimmer throw | 3.516 | 1.79824 | 0.389 → 0.699 | 14 |
| Nest breathe | — | 1.83402 | 2.044 → 3.748 | 180 |
| Nest chew | — | 1.83402 | 2.044 → 3.748 | 60 |
| Nest gate | — | 1.83402 | 2.044 → 3.748 | 60 |
| Nest hull breathe | — | 1.20154 | 718.794 → 863.660 | 60 |
| Nest hull chew | — | 1.20154 | 718.794 → 863.660 | 60 |
| Nest hull gate | — | 1.31116 | 430.273 → 564.157 | 191 |

Stand peaked at L1, run tied L1 and L0, the visible gate peaked at L3 and all others peaked at L0. The L0 gate reached 1.58067× (22.475 to 35.525 mm). No exemptions. For the four mobile bodies I reused the reduced meshes and baked maps, recalculated their bindings with the source functions used by `build.zsh`, replaced the ground movement channels and reimported. Rebuild from the existing compressed masters with the usual scripts.

* **Needler.** The original XZ projection jumped from coil0 to coil12 on the abdomen. A 15.291 mm edge became 3.5188 m. The new projection separates the returning tip by its envelope, blends local stations in three dimensions and distributes the inner turn over adjacent joints. The lumbar transition starts above the coil so that four influences suffice. Same geometry. See `needler/before.png` and `after.png` at slither 0.4 s. In the rear and overhead views the wave travels cleanly down the free tail at 0.85 and 6.5 m/s.
* **Nipper.** A fixed knee bend direction prevents the solve flipping. The feet, wrists and hocks interpolate relative to travel, and a wider knee blend stops the legs pulling the muzzle. The 9 m/s bound has a shorter planted interval (one 30 Hz interval per foot) and 96.9 mm lift. The 0.56 m/s walk lifts 64 mm. World-space foot probes at 120 Hz measured 0.000 mm planted drift to displayed precision. The new run has less vertical reach in the recovery. Rear and top views show the pelvis rocking without a jump at the hock.
* **Old Hunger.** Broader transitions from thigh to shin and shin to foot. In the rear view the weight transfers across the vault. From above the blades lag the shoulders on the sweep. The 1.158 m/s walk and 8.5 m/s charge reach 415 and 684.1 mm lift, respectively. Maximum displayed drift across the contact probes was 0.001 mm.
* **Skimmer.** Smooth projection along the curled tail and adjusted finger blend widths at tiny edges whose ends rounded to different bytes. The wings fold together with their fingers in hover, 35 m/s flight and throw. The overhead view separates the departing dart from the tail. The dart stays within 0.272 mm through frame 24 and travels 4.486 m from the socket by frame 30.
