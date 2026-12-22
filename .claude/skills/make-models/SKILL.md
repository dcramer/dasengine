---
name: make-models
description: Makes detailed models with Blender from short Python scripts - props, machines, weapons, suits, creatures - with bevels, bolts, cut-outs, cloth folds, worn paint and dirt, and puts them into a game. Use when asked for better models, a new prop, weapon, vehicle, building or character, or when something looks too simple, too smooth or like a toy. Not for land and plants, and not for scans that already exist.
---

# Make models with Blender

A model is a script in `games/<name>/client/art/`. Blender runs without a window. What you write is the fine version, with as much as you like in it. The tool makes a light version, paints everything fine onto it, and packs it with its levels of detail.

All functions are in `tools/art/blender/das_art.py`. Read its first page and the `def` lines before you write.

## Steps

1. **Collect what it is made of.** Write down the real thing first: size in metres, 3 to 5 large forms, how it is held together, what a hand touches, where it wears. Things look like toys when this is missing.
2. **Start from the nearest one.**

   | You want | Copy |
   |---|---|
   | A box, machine or furniture | `games/farreach/client/art/crate.py` |
   | Heavy industry: a furnace, a belt with rubble, stacked bars | `games/lowlight/client/art/smelter.py`, with `das_works.py` |
   | Shelves, pallets, counters, machine tools | `games/lowlight/client/art/stock.py`, with `das_stores.py` |
   | Something held in front of the eyes, with moving parts | `games/lowlight/client/art/rifle.py` |
   | Somebody in a suit or a uniform | `games/farreach/client/art/suit.py` |
   | People in ordinary clothes: coats, jackets, scarfs, shoes, hair | `games/square/client/art/folk.py` |
   | The front of a house: windows, shutters, doors, shops | `games/square/client/art/fronts.py` |
   | A head with a face that moves | `games/gallery/client/art/woman.py`, with `person` from `tools/art/blender/das_people.py` |
   | A soldier with armour, and arms alone for the player's own view | `games/lowlight/client/art/warden.py` |
   | An animal with fur, or a monster | `games/farreach/client/art/grazer.py`, `games/lowlight/client/art/brute.py` |

3. **Look early:** `cargo das art look path/to/a.py` makes two pictures. Read both.
4. **Large forms first.** Get the outline right against a real photo in your mind before any bolt. Then parts, then small things.
5. **Check:** `cargo das art check path/to/a.py`. It takes seconds and says which parts hang in the air, which sides are flat and empty, and which skins will be soft. Do not bake before nothing of a hand's size is loose.
6. **Bake:** `cargo das art games/<name>/client/assets/<pack>.pack games/<name>/client/art/*.py`. It takes minutes for each new script, and nothing for those that did not change. Name every script of the pack, or the others are gone from it.
7. **Look in the engine:** `cargo das shot pack=a.pack shape=name`. Read the close one: seams, holes, lumps, missing sides. For a face or a hand, go there: `at=0.3,1.72,-0.5 to=0,1.72,0`, and `level=1` for the next coarser one.
8. **Put it into the game:** `models.pack("pack")` and `loaded.wear(&pack, "name")` for something with a `.model` text, or `pack.mesh(name, far)`.
9. **Look at it there** with the `see-it-running` skill.

## What makes it look real

- **No sharp edges.** `round=` on everything. 2 mm on a tool, 5 to 20 mm on a crate.
- **Three sizes of detail:** large forms, parts of a hand's size, and small ones such as bolts and seams. Leave some sides quiet.
- **No bare box.** Look at the back, the sides and the top as well: people walk around things. `recess`, `louvres` and `corner` turn a plain side into a hatch, a vent or a panel.
- **Living things have muscles.** Give the `.model` text shoulders, haunches and joints that bend the right way before any fur. `games/farreach/client/models/grazer.model` shows how.
- **Things are assembled.** Panels have gaps, plates have bolts, hoses end in fittings.
- **Judge it from one metre away, in even light,** with `cargo das shot pack=… shape=…`, not in a dark room from five metres. Everything looks fine there.
- **Large flat sides are dented:** `rough_up(thing, 0.010, 0.6, seed=1, levels=2, detail=2)`. A slab becomes a frame of beams with machines hung into it.
- **Large things need most care.** One skin has 1024 pixels, so a machine of 5 metres gets about 100 on a metre. Give its frame, its body and its small parts a skin each.
- **No outline of a bare box.** Something sticks out: `cage`, `bag`, `insulator` and `valve` from `tools/art/blender/das_gear.py`, a ladder, cans in a rack.
- **Nothing on a shelf is a plain box.** Take sacks, cartons, cases, cans and coils from `das_stores.py`, turn each a few degrees, and pull straps over loads with `strapped`.
- **No leg is a tube with balls at its joints.** Take `segment`, `folds` and `thorns` from `tools/art/blender/das_insects.py` for hard legs. They swell where the muscle is.
- **Organs, trunks and roots are wound of strands**: `surface`, `muscles`, `veins` and `blisters` from `tools/art/blender/das_growth.py`.
- **Two or three materials, not one.** Dark and light, rough and smooth, next to each other.
- **Wear says how large it is.** Call `wear_size(0.3)` for what is held in a hand, 0.5 for a person, 1 for a crate, 3 for a building.
- **Living things** come from `sculpt`, `horn` and `carapace`, with the materials `hide`, `fur`, `chitin` and `tusk`. Hard plates over soft skin look better than either alone.
- **A colour from the game goes on some parts only.** Put `keeps(...)` around straps, rubber, cloth and glass, or a team colour makes everything look like one piece of plastic.
- **What lies on cloth is `bone("soft")`**: lapels, pockets, buttons. It then bends as the largest piece under it does. With a bone of its own it tears off or sinks in when an arm goes down. Look with `cargo das shot pack=a.pack shape=NAME bend="arm.r:0,0,55;arm.l:0,0,-55" at=0,1.5,-1 to=0,1.4,0` too, not only at rest.
- **Armour and shells are `shell` from `das_armour.py`,** never boxes melted onto a limb. A shell follows the limb, has a rim, and leaves a gap to the next plate. Two that overlap look better than one.
- **A face gets angular first.** Put `matters(...)` around a skull, eyes or a grip, and the baker takes its triangles from elsewhere.
- **Large things get soft from close by.** Put `up_close(..., "rock")` around the material of what is larger than about 5 metres, and of every wall: players stand with their nose against walls.
- **Cloth needs `fold`.** Without folds it looks like plastic. Thick cloth has few large ones: `voxel=0.0105` in `merge`, then `stiff=3, smooth=8`. Many small ones look like foam.
- **What lies on cloth needs `lay`:** lapels, pockets, buttons, the edge where a coat closes. It follows what is under it.

## Budgets

| Thing | Triangles | Skins |
|---|---|---|
| Held in front of the eyes | 15,000 | 3 or 4 |
| Person | 35,000. In armour up to 65,000 | 4 or 5 |
| Prop as large as a table | 6,000 | 1 or 2 |
| Small prop | 1,500 | 1 |
| Large monster | 30,000 | 4 |

Read what the bake prints. More than 5 mm off, or any part of the surface not painted: allow more triangles. For the size of the file, add `pixels=400` for what is never right before the eyes, and `pixels.name=1500` for what is.

What has `on=` costs no triangles. Use it for bolts, seams, letters and welds. What stands against the sky must be real.

## Rules

- Only your own work or CC0. No copies of things from other games, and no brand names.
- Directions are those of the engine: X right, Y up, front to -Z.
- Hair on heads is not modelled. `roots` writes where it grows, and `das_motion::Hair` makes it hang and swing. See "Hair" in `docs/guides/looks-and-sound.md`.
- For something that moves, take the bones from the `.model` text with `skeleton`, and never change a bone's name.
- `.blend` files that a person made work too. Each collection becomes a model.
- Whether it is beautiful is for a person to say. Show them the picture.
