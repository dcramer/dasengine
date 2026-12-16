# Looks and sound

## The simplest picture

Everything with a `Shape` is drawn, and every `Lamp` gives light. That is enough to build a whole game and find out if it is fun. `Surroundings` on a place sets the sun and the air.

## Models

| You have | Do | Look at it |
|---|---|---|
| Nothing yet | Write a `.model` text, such as `games/lowlight/client/models/warden.model` | `cargo das shot model=path/to/a.model` |
| A glTF file | `cargo das import games/NAME/client/assets/things.pack chair=chair.gltf` | `cargo das shot pack=things.pack shape=chair` |

- One pack is one download, and arrives while people play already. Keep it small: `most=16000` limits the triangles of each shape.
- Bones and recorded movements come along. `das_motion::Player` lets one flow into the next.
- What people bump into is the `Collider`, not the picture. For something larger, such as a rock or a ruin, add `solid=games/NAME/shared/things.solids` to the import. It fills each model with up to 24 boxes (`boxes=40` for more) and says how far off they are. `das_physics::Shapes` reads that file on both sides, and `placed` gives the boxes for a place's list of `Solid`s. `prepare` in `games/rooms/shared/src/lib.rs` shows how. For stones that grow on a planet, give the same file to `das_ground::Scans`, as `games/farreach/shared/src/lib.rs` does where it registers its components.
- Check the licence of what you bring in, and write it beside the pack.

## Sounds

Sounds are text as well, so they need no download:

```text
sound gather vary 0.04
ring for 0.4 loud 0.25 fade 10 from 880
ring at 0.07 for 0.5 loud 0.2 fade 8 from 1320
```

Each line is a layer. `crates/sound/src/lib.rs` lists all words. The view loads them once and plays them by name:

```rust games/blank/client/src/lib.rs
page.play("gather", Heard { pitch, ..Heard::from(eye.turn.inverse().turn(at)) });
```

For what goes on, such as an engine, write `loop` after the name in the text: `sound hum loop`. Then call `page.keep_playing(id, "hum", heard)` in every picture for as long as it should be heard. The `id` is any number that tells two engines apart.

## The page

Words, bars and menus are HTML and CSS in `client/page/page.html`. You write no JavaScript. The game gives values names with `page.set`, and the page uses them:

| In the page | Does |
|---|---|
| `data-text="ammo"` | Shows the value |
| `data-show="dead"` | Is there while the value is not empty and not 0. `data-show="menu=shop"` while it is `shop` |
| `data-style="--health:health"` | Puts it into a CSS property, for a bar |
| `data-mark="mood"` | Puts it into `data-is`, for CSS such as `[data-is="hurt"]` |
| `data-list="board"` | Repeats its `<template>` for each row |
| `data-do="buy 4"` | A button that tells the game `buy 4` |
| `data-keep="volume"` | A slider that tells the game its value, and remembers it |
| `data-do="invite"` | Copies a link that brings friends to the same world |
| `data-do="forget-me"` | Deletes the player's account |

Call `page.free_mouse(true)` while a menu is open.

## Is it fast enough?

`cargo das browser NAME try` says how long each part of a picture took on the graphics card. A game that wants 60 pictures a second has 16 ms for all of it. On a slow card the engine draws fewer points by itself and says so.
