# Models, materials and sound

**Astra makes the models. An agent of this repository briefs, checks and brings them in. You judge how they look.**

## What Astra is here

GPT-6.3-Astra, by way of Codex, which is signed in on this machine. It makes models by writing Python for Blender, [as others report](https://starterloot.com/guides/how-to-use-astra-with-blender-for-3d-models-and-animation/). That is exactly what `cargo das art` takes: every model in Lowlight is such a script. So its work needs no new way into the engine, stays text in git, and can be changed later by anybody.

It began with [a contest](CONTEST.md): the same three models, made in two ways. **Our own helpers and `cargo das art` won.** All models are made that way.

## The bar

**The owner's word, 2026-12-21: extraordinarily high fidelity, nothing blocky.** A model is finished when it stands beside one from a current big-budget game, in the same light and from half a metre, and nobody can say which had the smaller team.

| | What that means | Fails when |
|---|---|---|
| **Form** | Sculpted or built at full detail first, millions of triangles where it helps, then baked onto the model that ships | One can name the box, tube or ball it was made from |
| **Outline** | Round things are round from half a metre. Every hard edge has a bevel that catches light | A corner can be seen in a curve, or an edge is a line without width |
| **Three sizes of detail** | Large forms, then parts and seams, then pores, stitches, scratches, casting marks | Any palm-sized spot has nothing in it |
| **It would work** | Hinges have pins, hoses lead somewhere, plates leave room for the joint, muscles pull on bones | Something floats, or cuts through its neighbour when it moves |
| **Materials** | At least five that answer light differently. Wear, dirt and wet where use would put them | Everything shines alike, or scratches are spread evenly |
| **No copying** | Left and right differ in wear and in small things | It looks mirrored |
| **In motion** | Cloth folds at the joint, skin slides, tracks and springs move | It bends like rubber |

A model that fails one line goes back, whoever made it. There is no "good for now".

## The way of one model

| # | Step | Who | Done when |
|---|---|---|---|
| 1 | **Brief**: size, bones, spots for muzzles and seats, triangles, pixels, what it does, and its two lines from [LOOKS](LOOKS.md): what it is known by, what is ours | Claude | It fits on one page |
| 2 | **Grey form** next to a person and its neighbours, `cargo das art look` | Astra | One knows it by its outline at 60 metres, and whom it winks at |
| 3 | **Check the outline** beside the pictures. The owner does not judge grey forms: they look unfinished, and are | Claude | Whom it winks at is plain |
| 4 | **Detail**: edges, plates, wear, materials | Astra | `cargo das art check` finds nothing |
| 5 | **Bake** and look from two metres and from sixty | Astra | Pixels and triangles are inside the budget |
| 6 | **Bones and motion**: `cargo das shot model=… walk=…` | Claude | Feet stay planted, nothing cuts through itself |
| 7 | **In the game**, with its sound, in the light of the map | Claude | A picture from the real browser |
| 8 | **Verdict** on finished models, in a list like Lowlight's [VISUALS](../lowlight/VISUALS.md) | You | Good, or what is left |

Each family of models gets one thread for Astra, so that it remembers what the others look like. It gets the brief, [STYLE](STYLE.md), [LOOKS](LOOKS.md), the guide [Making models](../../docs/guides/making-models.md) and two finished scripts to read. It also gets [the pictures](LOOKS.md#the-pictures) of the old units, for style and stance.

## What each faction looks like

[STYLE](STYLE.md) says it for all models: shapes, colours, materials, how detail is spread, and the check for each model. [LOOKS](LOOKS.md) says it for each single one, [MODELS](MODELS.md) in which order they are made. Damage is the one thing that is only here:

| | The Outfit | The Glut | The Halcyon |
|---|---|---|---|
| **Damage** | Panels come off, sparks, tape over holes | Tears and drips, then closes | Cracks of light |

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

**Quality first. The owner's word, 2026-12-21:** get really high quality in triangles, then reduce as needed, or improve the engine as needed. So these numbers are where a model starts, **not a ceiling**. In this order:

1. **Make it as good as the bar asks,** whatever that takes. Keep the full sculpt as the master, outside of git, in `~/.local/share/claimfall-models/`.
2. **Measure it in the game,** in a battle, on a card of the middle. No reducing on a guess.
3. **Improve the engine** where the measurement says it is slow: see the gaps below.
4. **Only then make a lighter version** from the master, by a script that takes the number of triangles. Nothing is modelled again.

The numbers are for the finest level, seen from close by. The engine makes the coarser ones itself and shows the one that is off by less than a pixel, so 250 bodies do not cost 250 times this.

| | Triangles | Skins of 1024 by 1024 | Pixels on a metre |
|---|---|---|---|
| In the hand, first person | 150,000 to 200,000 | 4 to 6 | 2,500 |
| A person, or a creature like one | 200,000 to 300,000 | 6 to 8 | 1,500 |
| A small creature | 150,000 to 200,000 | 4 to 6 | 1,500 |
| A vehicle, walker or small ship | 500,000 to 700,000 | 12 to 16 | 800, and `up_close` on large plates |
| A huge ship, or a hall with its inside | 700,000 to 1,000,000 | 12, and `up_close` on every large side | 250, and sharp by its pattern |

**Raised on 2026-12-21,** after the owner found the shapes far too low in polygons, for the second time. Measured on 2026-12-22 with twelve finished models: [a battle of 270](../../experiments/claimfall-battle/README.md) holds 60 pictures a second on bare ground, outside the browser.

**The sculpt that a model is baked from** has at least 5 million triangles for a body and 10 million for a vehicle. The tool and the packs set no limit of their own, `most=` has to be given.

For comparison: the finest model in the samples so far is Lowlight's warden, with 64,000. The battle of [step 0](PLAN.md) says what a card can carry. **If something has to give, it is first how far away the finest level is kept, then the number of different things in view, and the finest level itself last.**

**What stands in the way,** in [gaps](../../docs/gaps.md):

| Gap | Why it matters now |
|---|---|
| A6 | The card keeps 192 skins in full. Forty bodies near you would want about 200 |
| B2 | A whole model changes its level at once. For a ship of 60 metres that is all or nothing |
| B4 | A pack arrives whole. The first roughneck at full detail takes 47 MB with its rifle, the nipper 74 MB with 39 skins. 111 units and buildings like that are 5 to 8 GB, so a match has to begin with coarse sizes |
| E15 | None of that belongs into a public git repository |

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

- Its graphics card works since 2026-12-21. A session that began before that needs `sg render -c "cargo das shot …"`. One picture of the duelist takes 4 seconds there, and took 30 to 160 on the processor.
- A way to see the game in a browser: `cargo das browser` only knows Chrome on Windows (E16). `cargo das shot` works without a browser.
