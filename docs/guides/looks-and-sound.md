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

**Make models as fine as they need to be up close.** Every model gets coarser levels by itself, and the engine draws the one
that is off by less than a pixel. So there is no distance to choose, and a level that changes cannot be seen. `cargo das shot
model=...` lists the levels, and `?report=1` on a page says how many triangles a picture has.

## Materials in layers

A `paint` line of a model can name a pattern, such as `concrete`, or a material in layers, such as `hull` or `mossy`. In those,
paint rubs off at sharp edges, dirt gathers in hollows, and snow, moss or dust lies on whatever is up at the moment. Bricks and
cobbles really go in. The engine finds edges and hollows by itself when it makes the model.

```text
paint plate 0.66 0.68 0.66 rough 0.45 material hull
```

`crates/model/materials/standard.materials` has all of them, and explains at the top what each line does. A new one is two or
three lines. `cargo das shot materials=all` draws every one on the same shape, and `materials=hull,mossy` only some.

## Marks on surfaces

Holes, soot, blood, cracks, leaks, tracks and painted signs go into `scene.marks`. A mark is a box, and every surface in that box
wears it, around corners and over steps. It has its own relief and shine, and the surface still shows through.

```rust games/lowlight/client/src/effects.rs
scene.marks.extend(self.marks.iter().map(|mark| das_render::Mark {
    kind: mark.kind,
    at: (mark.at - eye).narrow(),
    size: [mark.size; 2],
    deep: mark.size.max(0.08),
    color: mark.color,
    alpha: mark.alpha * ((50.0 - mark.age) * 0.2).min(1.0),
    way: mark.way,
    turn: mark.turn,
    seed: mark.seed,
    ..das_render::Mark::default()
}));
```

`at` is on the surface and seen from the eye, and `way` is where the surface faces. `cargo das shot marks=all` draws every kind.

## The mood of the picture

The engine finishes every picture like a camera would: it evens out bright and dark parts, adds small shadows where things
touch, and lets what moves leave a trace. Nothing has to be switched on.

A **look** changes the mood. In `View::show`, `scene.look.wear("film")` is all it takes. There is plain, film, golden, cold,
night, faded, harsh, dream and grey.

- **Try one without changing the game:** add `?look=night` to the address of the page, or `look=night` to `cargo das shot`.
- **Make your own:** write lines like those in `crates/render/looks/standard.looks`, read them with `Look::read`, and use
  `scene.look.put_on(&look)`. `Look::between` goes slowly from one to another.
- **Focus:** `scene.look.soft = 12.0` and `scene.look.focus = 3.0` keep what is 3 metres away sharp and blur the rest. That
  is for menus, portraits and films. In a fight it is in the way.
- **Some people get sick from traces.** Give them a setting that makes `scene.look.trace` 0.

| Line | What it does | Plain |
|---|---|---|
| `even 0.3` | Brings bright and dark parts together, from 0 to 1 | 0.3 |
| `contrast 1.2` | More than 1 makes dark parts darker and bright ones brighter | 1 |
| `warm 0.5` | From -1, ice, to 1, candle light | 0 |
| `tint`, `dark`, `bright` | Red, green and blue of everything, of the dark parts, and of the bright ones | 1 1 1 |
| `colour 0.6` | How strong colours are. 0 is grey | 1.05 |
| `glow`, `corners`, `grain`, `sharp` | Light around bright things, darker corners, film grain, sharpness | 0.05, 0.35, 0.012, 0.12 |
| `trace 0.3` | How long the shutter is open. What moves gets soft | 0.3 |
| `focus 3`, `soft 12` | Metres to what is sharp, and how soft the rest is | everything is sharp |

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
