# Where these come from

`yard.pack` holds boulder_01, a scan by [Poly Haven](https://polyhaven.com) that is free of any rights (CC0), as glTF with
1K pictures. The same command makes the boxes that people bump into, `games/rooms/shared/yard.solids`:

```
cargo das import games/rooms/client/assets/yard.pack solid=games/rooms/shared/yard.solids boxes=40 most=12000 \
  rock=boulder_01/model.gltf
```

`folk.pack` is that of Square, made by `games/square/client/art/folk.py`.
