# Models, materials and sound

**Astra makes the models. An agent of this repository briefs, checks and brings them in. You judge how they look.**

## What Astra is here

GPT-6.3-Astra, by way of Codex, which is signed in on this machine. It makes models by writing Python for Blender, [as others report](https://starterloot.com/guides/how-to-use-astra-with-blender-for-3d-models-and-animation/). That is exactly what `cargo das art` takes: every model in Lowlight is such a script. So its work needs no new way into the engine, stays text in git, and can be changed later by anybody.

We have not tried it yet. The first step is a contest, not a commitment:

| | |
|---|---|
| **What** | A roughneck, a nipper and an Anvil |
| **Who** | Astra with our helpers (`das_art`, `das_armour`, `das_insects`). Astra with plain Blender and glTF. Claude with our helpers |
| **Same for all** | One brief, three rounds of corrections, the same light in the picture |
| **You see** | Nine pictures without names, in a review page |
| **We write down** | `cargo das art check`, triangles, skins, minutes and cost |

## The way of one model

| # | Step | Who | Done when |
|---|---|---|---|
| 1 | **Brief**: size, bones, spots for muzzles and seats, triangles, pixels, what it does, what it must not look like | Claude | It fits on one page |
| 2 | **Grey form** next to a person and its neighbours, `cargo das art look` | Astra | One knows it by its outline at 60 metres |
| 3 | **Judge the outline** | You, ten at a time | Yes, or one sentence |
| 4 | **Detail**: edges, plates, wear, materials | Astra | `cargo das art check` finds nothing |
| 5 | **Bake** and look from two metres and from sixty | Astra | Pixels and triangles are inside the budget |
| 6 | **Bones and motion**: `cargo das shot model=… walk=…` | Claude | Feet stay planted, nothing cuts through itself |
| 7 | **In the game**, with its sound, in the light of the map | Claude | A picture from the real browser |
| 8 | **Verdict** in a list like Lowlight's [VISUALS](../lowlight/VISUALS.md) | You | Good, or what is left |

Each family of models gets one thread for Astra, so that it remembers what the others look like. It gets the brief, the guide [Making models](../../docs/guides/making-models.md) and two finished scripts to read. It never gets the names of the reference: see [why](REFERENCE.md).

## What each faction looks like

| | The Outfit | The Glut | The Halcyon |
|---|---|---|---|
| **Outline** | Boxes on boxes, wider than high, things bolted on | Low, leaning forward, mouth first | Tall, thin, balanced on points |
| **Materials** | Chipped yellow paint, bare steel, rubber, canvas | Wet skin, bone, gristle, thin glowing sacs | Pale stone, brushed brass, glass |
| **Light** | Warm work lamps, hazard strips | From inside, through skin | Thin cold lines, always in one plane |
| **Damage** | Panels come off, sparks, tape over holes | Tears and drips, then closes | Cracks of light |
| **Side colour** | Painted panels | Stripes on the back | The lines of light |
| **Never** | Huge round shoulders on people, blue suits of armour | Purple carpets, scythe arms, hooded snake heads | Gold with blue crystals, long heads with nerve cords |

The last row keeps us away from the look of the reference. Three more rules for reading a fight: each unit has one outline that no other has, the part that shoots is the brightest, and the side colour covers a fifth of a body.

## How many

| | Outfit | Glut | Halcyon | Sum |
|---|---|---|---|---|
| Units | 18 | 17 | 19 | 54 |
| Second forms: planted, walking, dug in, open | 7 | 3 | 2 | 12 |
| Buildings | 17 | 19 | 16 | 52 |
| Insides of halls | 4 | 3 | 4 | 11 |
| What you hold or see of yourself in first person | 7 | 7 | 7 | 21 |
| Eggs, cocoons, pods, swifts, shells | 4 | 7 | 4 | 15 |
| **Sum** | **57** | **56** | **52** | **165** |

And about 60 for the first map: cliffs, rocks, ore, vents, wrecks, signs. **225 in all.** Lowlight has about 120.

## Budgets

| | Budget | Why |
|---|---|---|
| Full skins of a faction | 74: two for each unit, one and a half for each building, eight in the hands | The card holds 192 in full. Two factions make 148, and 44 stay for the map |
| Triangles of a body like a person | 30,000 | The skitter has 34,000, the warden 64,000. Here 250 are about |
| Of a vehicle or small ship | 45,000 | |
| Of a huge one, or a hall with its inside | 90,000 | Seen from inside and from close by |
| Pixels on a metre | 700 in the hand, 400 for bodies, 170 for buildings, with `up_close` | As in Lowlight |
| Download of a faction | 60 MB, of which 3 MB before the first picture | Lowlight weighs 250 MB, and all of it in git |

**Two things stand in the way,** and are in [gaps](../../docs/gaps.md): models arrive whole and not in parts (B4), and packs lie in a public repository that has more than a gigabyte already (E15). At Lowlight's weight for each model this game would add about 470 MB, and again for each time that a pack changes.

## Free materials and models

| Source | Licence | In this public repository? | Use it for |
|---|---|---|---|
| [Poly Haven](https://polyhaven.com/license) | CC0 | Yes | Ground, rock, metal, skies |
| ambientCG | Said to be CC0. **Check its page first** | If confirmed | Surfaces |
| [Quaternius animation library](https://quaternius.com/packs/universalanimationlibrary.html) | CC0 | Yes, after reading the text in the download | Movements of people. Closes most of B5 |
| **Fab**, listings under CC BY | CC BY | Yes, with credit | Whatever fits |
| **Fab**, Standard Licence, also free ones | Fab's own | **No** | Rocks, scans, clutter, from a private store |

**What we know about Fab.** We could read the [summary](https://www.fab.com/eula), which is not binding, and not the full text:

- It allows other engines: "usage is not limited to Unreal Engine".
- It forbids to "resell or redistribute the asset for free on a standalone basis". A file in a public repository is just that. Sharing with people who work on the project "via a private repository" is allowed.
- The cheaper *Personal* price is for whoever made [no more than $100,000](https://dev.epicgames.com/documentation/en-us/fab/licenses-and-pricing-in-fab) in the last twelve months.
- Some carry the mark *NoAI*: they must not be used for generative AI data collection.
- Older listings may say that they are for Unreal only. Those we leave.

**So these rules hold until a lawyer says otherwise:**

1. Files from Fab never go into this repository, neither as they came nor in a `.pack`.
2. Each one is written down when it is fetched: link, licence as shown that day, who fetched it, price.
3. Nothing with *NoAI* or *Unreal only* is used. Nothing from Fab under the Standard Licence is given to Astra or another model to work on, until the full text is read. Scripts do the conversion.
4. **Ask Epic before the first public release** whether a `.pack` that a browser downloads counts as handing out the asset. We found no answer.

You download from Fab yourself, since it needs your account. An agent makes the list of what to look for.

## Movement

- People and whatever has two legs: recorded movements, fitted by `das_motion`. The rest of their life comes from the engine: aim, limp falls, looking about.
- The Glut: planted feet for any number of legs, as the skitter has them. No recordings.
- Machines: wheels and rotors from `das_machines`. Legs of Overtimes, Bulwarks and Pilgrims are planned feet, slow and heavy, with a sound for each step.
- Wings: new. Only small birds have them so far.

## Sound

All of it is text for `das_sound`, with recordings under CC0 as layers. Each unit needs six: moves, fires, is hit, dies, uses its ability, and one line when made. That is about 330. **Nobody has judged a sound of this engine by ear yet** ([gaps](../../docs/gaps.md), D), so the first slice needs an hour of your ears.

**Voices** are open: nobody here records people. Until you decide, factions speak in noises with captions, which suits the Glut and the Halcyon anyway.

## What is missing on this machine

- Blender 5.2, which `cargo das art` asks for. It is not installed.
- A way to see the game in a browser: `cargo das browser` only knows Chrome on Windows (E16). `cargo das shot` works without a browser.
