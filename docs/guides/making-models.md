# Making models

You write what a thing is made of, and Blender builds, wears and paints it. The game gets a light model that looks like the heavy one.

You need [Blender 5.2](https://download.blender.org/release/Blender5.2/). `cargo das art` looks for it in the `PATH`, in `~/.local/bin`, and where `DAS_BLENDER` says.

## A first one

Write `games/mine/client/art/box.py`:

```python
from das_art import *

with asset("box", triangles=2000):
    body = box((0.6, 0.4, 0.4), at=(0, 0.2, 0), round=0.012, stuff=paint((0.1, 0.25, 0.4), wear=0.6))
    cut(body, box((0.44, 0.24, 0.04), at=(0, 0.2, -0.2), round=0.01))
    bolts([(x, y, -0.2) for x in (-0.26, 0.26) for y in (0.04, 0.36)], facing=(0, 0, -1), on=body, size=0.008)
```

Metres, and X is right, Y is up, and the front looks along -Z, as everywhere in the engine.

```
cargo das art look games/mine/client/art/box.py
cargo das art games/mine/client/assets/props.pack games/mine/client/art/box.py
cargo das shot pack=games/mine/client/assets/props.pack shape=box
```

Before you bake, let the tool look for what makes models look cheap:

```
cargo das art check games/mine/client/art/box.py
```

| It finds | Do this |
|---|---|
| Parts in the air, and where | Give them a bracket, or move them until they touch. Things that hang from a ceiling have their top at 0 |
| Large sides that are flat and empty | Put on them what the real thing has there: a hatch, ribs, a pipe with clamps, a label, a patch |
| Skins with few pixels for a metre | Split what is large with `skin(...)`, or put `up_close` around its material. Under 250 is soft for whoever stands before it |

The first makes two pictures in a few seconds. The second bakes, which takes minutes, and remembers it. The third shows it as players will see it.

## What there is

| For | Functions |
|---|---|
| Forms | `box`, `plate`, `tube`, `lathe`, `ball`, `limb`, `ring`, `band`, `hose` |
| Changing them | `cut`, `join`, `copy`, `mirror`, `rough_up` |
| Cabinets and machines | `recess` presses a field with a plate into a side, `louvres` lays slats over an opening, `corner` guards a corner. The cabinets in `games/lowlight/client/art/station.py` use all three |
| Soft things | `merge` melts forms together, `fold` lets cloth fall into folds |
| People | `press` pushes and pulls a skin as if it were clay, stroke after stroke. `hang` says which bone moves which part of it, as in a face. The material is `flesh` |
| A whole head | `from das_people import *`, then `person(age=0.1, strong=0.0, tone=…, hair="../models/NAME.hair")`. It has eyes, lids, brows, teeth and lips that `das_motion::Face` moves. `games/gallery/client/art/woman.py` is a short example. For people in a crowd, `grown(face, where, high, stuff)` makes hair that grows out of the head as one form, with `short_hair` or `full_hair` for `where`: see `hair` in `games/square/client/art/folk.py` |
| Clothes | `fold` lets cloth fall over a body, and `lay` puts lapels, pockets and labels on it. `games/square/client/art/folk.py` has four outfits |
| Animals and monsters | `sculpt` starts from the forms of a model text, `horn` makes claws, teeth and spines, `carapace` makes plates that overlap |
| Armour, helmets, guards | `from das_armour import *`: `shell` is a plate that wraps around a limb, with rows that say how wide it is and how far it goes around. `grown` gives the same plate further out, for a second one over it. `games/lowlight/client/art/warden.py` is dressed in them |
| Legs of insects, spiders and crabs | `from das_insects import *`: `segment` for a hard piece with a keel and a collar, `folds` for the soft skin of a joint, `thorns` and `bristles`. See `games/lowlight/client/art/skitter.py` |
| What lies on shelves and pallets | `from das_stores import *`: `sack`, `carton`, `moulded` for a hard case, `can`, `coil` of hose, and `strapped`, which pulls a strap over whatever lies there. `games/lowlight/client/art/stock.py` uses all of them |
| Industry and mines | `from das_works import *`: `rock` is a broken lump, `shard` a piece with flat faces such as ice, `gear` a wheel with teeth, `motor` has ribs and a fan, `crust` is what freezes on a melt. `games/lowlight/client/art/smelter.py` uses all of them |
| Painted on, without triangles | `bolts`, `groove`, `weld`, `words`, or any form with `on=` |
| Materials | `paint`, `bare`, `plastic`, `cloth`, `glass`, `light`, `stone`, and for what lives `hide`, `fur`, `chitin`, `tusk` |
| Sharper pictures | `with skin("name"):` gives the parts in it 1024 by 1024 pixels of their own |
| Stones from space | `merge` some lumps, then `crater(stone, way, wide, deep=0.28, worn=0.3)` for each old hit, as in `games/farreach/client/art/rocks.py` |
| What keeps its own colour | `keeps(plastic(...))`. When a game gives the body a `tint`, such as the colour of a team, the rest takes it and this does not |
| What is larger than its pictures | `up_close(stone(), "rock")`. From close by, the engine's own pattern of rock, bark, concrete or another material lies on it, so it stays sharp. All parts of a skin need the same one, and none may glow |
| Things that move | `skeleton("../models/a.model")`, then `with bone("clip"):` |

Materials wear at edges and gather dirt in corners by themselves. `wear_size(0.3)` makes all of that finer, for something small.

`pixels=400` in the `art` command leaves out what is finer than 400 pixels on a metre, which makes a file much smaller. Without it 700 are kept. Use `pixels.arms=1500` for one model that is seen from very close. The command says how many each skin has.

`triangles=` is how many a model may have. The tool takes them away where it is seen least, and says how many millimetres the result is off. Everything finer is painted on, so the parts themselves may be as fine as you like. If it is more than 5 mm off, allow more triangles.

`games/lowlight/client/art` has a rifle, a soldier and three monsters to copy from. `games/farreach/client/art/deck.py` has equipment: tanks, a dish, lights and railings.

## In the game

A model text keeps its bones and spots, and wears the better shape once that has arrived. Until then players see the simple one.

```rust games/farreach/client/src/people.rs
let mut loaded = models.add(include_str!("../models/suit.model")).map_err(wrong)?;
let better = models.pack("people");
loaded.wear(&better, "suit");
```

`Loaded::show` draws it with the bones of the text, so everything that moved the old one moves the new one.

## Made by hand

A `.blend` file works in place of a script. Each collection in it becomes a model with that name, and those that begin with `_` stay out. It keeps pictures and plain colours, but not materials that Blender works out while drawing: bake those first.
