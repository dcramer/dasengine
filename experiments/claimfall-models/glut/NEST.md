# The Glut · Nest

The visible hall and its two chambers are one skinned shape, `nest`. The same pack contains a separate `nest-hull` for walking and shooting. Select the visible shape explicitly. The second shape has the same pivot order and takes, so it can follow the closing jaw, breathing body and beating works. Use its first level for collision. It includes the floor, walls, arch, jaw halves, load-bearing ribs, cover, counter, blind partition and heart. It omits surface relief, teeth, eggs and the other small details. No invisible floor spans the roof aperture.

## Files and reproduction

* Compressed editable master at `~/.local/share/claimfall-models/nest/nest.blend`, 180,125,170 bytes. 1,074 surfaces, 17,032,450 triangles counting two per quad. Colour swatches and the surface grids live in Blender. The export step supplies the finish maps, reduction and animation. Keep each grid's vertex order and dimensions when editing it.
* `target/glut/nest.pack` is 47,270,895 bytes. The 985,000 triangle target yields 962,197 visible triangles and 6,027 on the walking shape. Grid spacing is rounded per surface and the exporter discards collapsed faces. Visible detail levels have 962,197, 384,877, 153,950 and 69,877 triangles. The last three have importer errors of 28, 81 and 184 mm. Visible bounds are 29.94 m wide, 29.92 m deep and 12.00 m high, including 43 mm sunk into the soil. The peak of inhalation lifts the crown another 27 cm.
* Pictures in `target/glut/nest/7/`, including `family.png` and `scale.png`. The five Glut are shown at unit scale with the 1.90 m Roughneck from `target/outfit/roughneck.pack`. Its source pack comes from the local Outfit worktree. No reference imagery enters any output.
* `target/glut/nest/films/walk.mp4` is a 12 s eye-height tracking shot at Y = 1.70 m and 24 fps. In the same folder `breathe-*`, `chew-*` and `gate-*` each have front, above and rear movies at 15 fps. There are also close movies of the roof teeth and the moving jaw. The scripts retain all source frames and sheets. Movement is sampled by the game at 30 Hz.
* Ryzen AI MAX+ 395, 125 GiB RAM, Linux, Blender 5.2.6, cores 16–23, eight Blender threads. Release libraries built by mbx. The last import took 21.9 s. These are offline model and engine renderer checks. No browser or match performance measurements.

Run from the root after building the release tools with `cargo das shot`. The wrappers use the render group for the GPU.

```zsh
A=experiments/claimfall-models/glut
taskset -c 16-23 zsh $A/nest.zsh sculpt 985000
# Or, from an existing compressed master at a different budget
taskset -c 16-23 zsh $A/nest.zsh 500000
```

After building the desired version, with the other four exports in `target/glut/` for the comparisons, run

```zsh
taskset -c 16-23 zsh $A/sides.zsh hall 7
HALL=family taskset -c 16-23 zsh $A/sides.zsh hall 7
taskset -c 16-23 zsh $A/hall_films.zsh
taskset -c 16-23 blender -t 8 -b --factory-startup --python-exit-code 3 -P $A/hall_check.py
GLUT_MODEL=nest taskset -c 16-23 blender -t 8 -b --factory-startup --python-exit-code 3 -P $A/check_glut.py -- 7
taskset -c 16-23 zsh $A/sides.zsh stretch nipper needler old-hunger skimmer nest
```

## Construction

`nest.py` turns a single radial profile from the root skirt over the mound, through the open air shaft and down inside the vault. The gate cuts through both sides of that profile. Eight ribs spiral out from the throat. `nest_details.py` adds overlapping plates, hard rims, root shields, ocelli, folded tendons, egg calyces, coronary vessels and spreading mulch. `nest_bake.py` follows the original sculpt sections to reduce them and writes the GLBs directly. This keeps the direction of growth consistent around the sweeps and avoids a unique UV atlas for either room. An inspection copy of the fifth sculpt was reduced with `study.py`, viewed from four sides in the Blender extension and closed.

18 materials use 19 skin slots, including the second slot for glow. There are 55 embedded 1024-square PNGs. The repeated finishes combine colour, normals and roughness with relief in the underlying geometry. The lamp map also drives emission. The counter and heart use local egg, gristle, heart and nerve finishes. Importer densities range from 998 to 1,244 pixels/m on the main tiled materials, 820 on teeth, 499 on long horn and 315 on the side membrane before the close overlay. These are estimates over a material, not minima. UV steps automatically wrap in the importer. Each triangle must stay within its four-repeat reach.

The neutral membranes use the engine's close flesh detail. All other textured materials set `extras.keeps`, including the glow. In `tools/import/src/gltf.rs` the keep flag and a named close overlay use the same byte and keep wins. For the protected surfaces the fine detail is in the shared maps themselves. `hall.rs` loads the shipped shapes through the same renderer as the shot tool. It uses floor zero, the faded look, 40 settling frames on stills, four for film and two warm local lights, at the heart and above the counter. Emission is in the pack. The two lights belong to the review scene. No engine or importer changes.

## Review rounds

I compared each set to the private mound references, including level zero on approach at 25 m, above at 60 m, and close to the jaw, an egg and the floor. The first four were studies of the same surface generators. The last three came from compressed masters.

| Round | Findings and changes |
|---|---|
| 1 | The roof over the gate stretched into a flat lip, the tusks disappeared behind the ribs and the colour fields looked inflated. Changed the profile, swept the horns up and out and tightened the scute edges. Raised the gate pivots to stop the importer treating them as walking feet. |
| 2 | The brow was bare, the cups looked like lamps on a slab and a cover mound missed the proposed walk by only 4 cm. Built a keel with biting shields, gave the cups clasps and hooks and shifted cover. |
| 3 | The open valve projected through the wall, the sides were bare under the spots and repeated root colour cut bands across the threshold. Curved the fold into a cheek pocket, grew flutes and vents, and separated tiled horn from the root gradient. |
| 4 | Tint occupied 12.86% overhead, tooth attachments stretched when the gate closed and the floor ended abruptly. Widened four fields, moved small structures with the jaw and extended the mat into rootlets. |
| 5 | The new mulch pinched the opening to 4.21 m at the ankles. The broad brow still lacked wear, and four buried valve edges exceeded 2×. Pressed the mulch flat in the lane, added hooked cheek scales and introduced intermediate hinge joints. |
| 6 | One 1.44 mm valve edge still stretched past 2×. The nominal half-metre cameras missed their actual surfaces by up to 18 cm, and the back view needed light on the camera side. Increased hinge resolution again, placed cameras from surface rays and relit the rear views. |
| 7 | Rechecked gate travel, approach, room, side and rear, roof, close views, four colours and the family. The three remaining visual issues are the repeating floor finish, the smooth broad cheek sections and the tight view of the works behind the ribs. |


## Inside and motion

A thick arch carries the upper teeth. Two muscular valves close behind those teeth, with the dark centre seam framed by hooks. The binding uses sixteen intervals across the width of each valve. A single 3.31 m hinge would move a vertex by 13 mm for a one-byte step in its weight. With sixteen intervals a step moves it 0.81 mm. Both shapes have 45 joints. The gate is open at bind, closes from 0.4 s to 3.05 s, remains closed until 4.77 s and opens again by 7.62 s of an eight-second cycle. Hold its middle pose for a shut gate. The four-second chew drives two bites and the roof teeth. The six-second breath lifts the crown and pumps the heart. The importer reported zero travel for all three. I reviewed the frame sheets from the front, behind and overhead, including the extra close views. The rear rise is subtle and the crown teeth are much easier to see in the close film. Several opposing teeth clip into one another at full closure. The edge test cannot detect this.

The opening in the visible model measures 6.75, 6.95, 6.99 and 6.28 m across at heights of 0.30, 1.70, 2.40 and 3.90 m. Its middle is higher than its toothed sides. The air hole has just over a metre of clear radius at rest. In front of the egg cups the central floor is open. A wide blind septum forces a turn around either end before reaching the beating organ. From both the entrance and roof, test rays to its front meet the septum first.

The review camera passes to the right in model coordinates (+X), skirting the cover and turning back towards the heart. The closest sampled horizontal clearance along its cubic path is 0.84 m on the visible mesh, with at least 5.16 m from ground to ceiling. The walking hull gives 1.14 m and 5.12 m respectively. These are ray probes on the exported rest triangles. They do not exercise the game's movement solver, projectiles or climbing. The pack provides the shapes. Gameplay still has to select the hull, play the same pose on it, and enforce the outside damage rule. See [the full motion audit](MOVEMENT.md) for every take and the hull results.

## Seven checks

1. In `black.png` the mound and six recurved horns are distinct from the walker, the sickles, the snake and the spread wings. The air shaft disappears in that small silhouette.
2. In `grey.png` the dark shell separates the bright hooks, four membrane fields and deep arch. The broad horn and flanks are quiet. The brow and roof have the densest layering. The seven-tenths judgement is visual.
3. The four `leader-*` pictures at 60 m keep the fields recognisable in blue, red, teal and yellow. Orthographic coverage of visible pixels is 16.48% at 53° elevation and 131° yaw, a little below a fifth. Lower views show roughly 9–13%. Stains within each membrane take its tint.
4. `piece.png` isolates the root of a curved tooth in dark wet tissue. The material alone is less distinctive on the flat parts of the floor.
5. `outside.png`, `inside.png`, `heart.png` and `low.png` check a tooth, an egg, the heart wall and a floor seam. Centre rays to those four surfaces measured 500.4, 500.7, 500.1 and 499.6 mm respectively. The long horn still shows some longitudinal streaks. Hard intersections remain where the inner hooks enter the heart sac, and the ribs obscure part of the glow.
6. `family.png` places the Nest behind Old Hunger, the skimmer, needler and nipper. The tusks and rolled crowns belong together. The creature skins have more individual variations in age and wear than the tiled hall. `scale.png` shows the gate from the height of the smaller bodies with a Roughneck for scale.
7. The private views suggested radial growth, a folded central opening, long horns and light wells in the flesh. The chewing arch, nursery, protected second chamber and toothed roof aperture are the Nest's own forms. The lower apron is more regular than the spreading lobes in the references. The threshold still reads as a raised tongue from some angles.
