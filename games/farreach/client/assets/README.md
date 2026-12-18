# Where these come from

`nature.pack` was made from scans by [Poly Haven](https://polyhaven.com), which are free of any rights (CC0):
boulder_01, namaqualand_boulder_03, namaqualand_boulder_04, namaqualand_boulder_06, tree_stump_01 and dead_tree_trunk,
each as glTF with 1K pictures. To make it again:

```
cargo das import games/farreach/client/assets/nature.pack \
  solid=games/farreach/shared/ground/nature.solids most=16000 boulder=boulder_01/model.gltf \
  boulder_flat=namaqualand_boulder_03/model.gltf boulder_tall=namaqualand_boulder_04/model.gltf \
  boulder_small=namaqualand_boulder_06/model.gltf stump=tree_stump_01/model.gltf log=dead_tree_trunk/model.gltf
```

`people.pack`, `props.pack`, `ship.pack`, `hull.pack`, `fittings.pack`, `rooms.pack` and `animals.pack` are our own work, made with Blender from the scripts in `../art`:

```
cargo das art games/farreach/client/assets/people.pack pixels.suit-open=350 pixels.keeper-head=2200 games/farreach/client/art/suit.py games/farreach/client/art/keeper.py
cargo das art games/farreach/client/assets/props.pack games/farreach/client/art/crate.py
cargo das art games/farreach/client/assets/ship.pack pixels=400 games/farreach/client/art/ship.py games/farreach/client/art/wheel.py
cargo das art games/farreach/client/assets/hull.pack pixels=350 games/farreach/client/art/hull.py
cargo das art games/farreach/client/assets/fittings.pack pixels=500 games/farreach/client/art/fittings.py
cargo das art games/farreach/client/assets/rooms.pack pixels=400 games/farreach/client/art/door.py
cargo das art games/farreach/client/assets/animals.pack games/farreach/client/art/grazer.py games/farreach/client/art/hunter.py games/farreach/client/art/flyer.py
```
