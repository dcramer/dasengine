---
name: add-asset
description: Adds or changes a model, a scan or glTF file, a sound, a creature's motion, or a ground with plants. Use when asked to bring in art, make something look better, or make a planet or landscape.
---

# Add an asset

## Pick the kind

| You want | Make | Look at it with |
|---|---|---|
| A detailed prop, machine, weapon or person | A Blender script: the `make-models` skill | `cargo das art look a.py` |
| A simple stand-in, or the bones and spots of something | A `.model` text in `client/models` | `cargo das shot model=path/to/a.model` |
| A scan or a model from another program | `cargo das import games/<name>/client/assets/<pack>.pack name=path/model.gltf` | `cargo das shot pack=a.pack shape=name` |
| A creature or person with recorded motion | The same import. Then `pack.moving(name)` and `das_motion::Player` | `cargo das shot pack=a.pack shape=name take=Run` |
| Land, seas, plants, weather | A `.ground` text in `shared/ground` | `cargo das shot ground=a.ground`, add `pack=a.pack` for its scans |
| One kind of plant | A `plant` line in the `.ground` | `cargo das shot plants=a.ground which=1` |
| A recording | `cargo das import a.clips source="who, where, licence" step_1=a.wav`, then a `recorded step` layer: `docs/guides/looks-and-sound.md` | The same as for a sound |
| A sound | A `.sounds` text in `client/sounds`. Kinds that follow how things sound: `docs/guides/looks-and-sound.md` | `cargo das hear` draws it and makes a page. Then hear it in the game with `listen` and `heard`, see the skill see-it-running |

Copy the nearest existing file and change it. An unknown word gives an error that lists the known ones.

## Rules

- **Licence first.** Only CC0 or our own work, unless the owner says yes. Write source and licence in the `README.md` beside the pack.
- **No bought packs and no art made by AI** unless the owner says yes.
- Models use metres. An imported one keeps its own size. Say `size=0.01` before it if it was made in centimetres.
- One pack is one download. `most=16000` limits the triangles of each shape. Say how large the pack got.
- Holes and glow come along from glTF: `alphaMode` `MASK` or `BLEND`, and an `emissiveTexture`. Such a skin takes twice the memory, and holes take longer to draw. Leaves need `doubleSided`, or they are gone from behind.
- What people bump into comes from the recipe, a `Collider`, or the boxes that `solid=games/<name>/shared/a.solids` makes, not from the picture. Check that both have the same size.

## Look, then look again

1. Take pictures from close, from far, and with the light from the side.
2. Read the pictures yourself. Look for floating feet, wrong size, seams, and one repeated shape.
3. Check it in the real game: the `see-it-running` skill.
4. Run `cargo das check`.

Whether it is beautiful is for a person to say. Show them the picture.
