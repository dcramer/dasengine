# The contest

Three models, two ways to make them, one bar. It decides how all others are made.

**The contest is over.** The briefs below are what both ways were given. For new work they are replaced by [LOOKS](LOOKS.md), above all their lines "Never" and rule 5.

## The result

**2026-12-21: the owner chose way A,** our helpers with `cargo das art`, from pictures without names, "and rework its faults first". The same day they asked that units look somewhat like what they pay homage to, which these briefs had forbidden. So all three are remade.

| Model | What was wrong with A's, seen in close pictures |
|---|---|
| `roughneck` | Reads as a diver, not as a soldier in powered armour. Canvas on the upper arm like lumpy clay. Staring eyes, brows of a few straight strokes. Lamp flat and dull |
| `nipper` | No blades, no shell. Jaw halves like smooth red plastic, teeth that sit outside on the jaw, a flat orange disc in the throat, eyelids like cut strips |
| `anvil` | One gun where two should be when it drives. Teeth of the drive wheels float beside the wheel, mud like cut card, paint chips scattered evenly, soft letters |

| | A | B |
|---|---|---|
| Pack | 58.2 MB | 53.7 MB |
| Triangles: roughneck, nipper, anvil | 149,363, 69,886, 296,519 | In its `NOTES.md` |

Way B's scripts stay on their branch and do not come to `main`.

| | Way A | Way B |
|---|---|---|
| **Made by** | Astra | Astra |
| **With** | Our helpers: `das_art`, `das_armour`, `das_insects`, and new ones if they are missing | Plain Blender 5.2: sculpting, modifiers, geometry nodes, its own bake. Then glTF |
| **Comes in by** | `cargo das art` | `cargo das import` |
| **Files** | `experiments/claimfall-models/a/` | `experiments/claimfall-models/b/` |

## Rules

1. [The bar](ART.md#the-bar) counts, every line of it. The [budgets](ART.md#budgets) are for the finest level.
2. **Three rounds** for each model. After each one: look at it from all sides and from half a metre, write down what fails the bar, mend that. Never hand in a round that nobody looked at.
3. **Outline first.** Do not start on detail before the outline can be known at 60 metres.
4. Everything is made here. No downloaded models. Materials may use CC0 pictures, with their source written down.
5. The design is original. Do not make it look like any existing game, film or toy, and do not open `REFERENCE.md`.
6. Scripts go into git. Packs, `.blend` files and pictures do not: they stay in `target/contest/a` or `b`.
7. At the end, a file `NOTES.md` beside the scripts: triangles, skins, minutes and rounds for each model, what the tools could not do, and what still fails the bar. **Say plainly what is not good.**

## What is judged

Only what the game would show: the finished pack, drawn by `cargo das shot pack=… shape=…`, both ways in the same light, without saying which is which. The owner judges.

## Model 1: `roughneck`

A mine worker who was handed a rifle. A person of 1.9 m in a pressure suit that the firm has patched too often.

- **Outline:** heavy boots and gloves, narrow waist, a wide collar ring around a round helmet, a flat air pack like a rucksack. Shoulders no wider than the hips by more than a third.
- **Suit:** thick canvas with rubber at the joints, real folds behind knees and elbows, sewn patches, a tool belt with things that were used.
- **Hard parts:** scuffed yellow plates on chest, shins and forearms, held by straps and buckles that one can follow. Rivets, dents, old paint below the new one.
- **Helmet:** a scratched visor through which one sees a tired face. A lamp on one side only, held on with tape.
- **Side colour:** a painted plate on one arm and a band on the helmet.
- **Pose:** arms a little away from the body, ready for bones. Use the bones of `games/lowlight/client/models/warden.model`.
- **Never:** huge round shoulders, a blue suit of armour, a skull, a cigar.

## Model 2: `nipper`

Hunger on four legs. 0.8 m high and 1.3 m long, as fast as a dog.

- **Outline:** low, leaning forward, mouth first. A jaw that is too large for the head and opens sideways as well as down. Thin hind legs like a hare, strong forelegs with hooks for climbing. No tail.
- **Skin:** wet, pink to grey, thin enough to see veins at the belly, thick and cracked on the back. Muscles that pull on real bones.
- **Hard parts:** bone that grows out of the skin, chipped, with a soft rim where it comes out. Teeth of different age, some broken.
- **Light:** faint, from the throat only.
- **Side colour:** stripes on the back, as if grown.
- **Never:** scythe arms, wings, insect shells, a long crest, purple.

## Model 3: `anvil`

A tank that sits down to shoot. 8 m long, 3.6 m wide, 3 m high. Built in a mine, from parts of mining machines.

- **Outline:** a low, wide body on two pairs of tracks, a turret far back, one thick short gun. Four folded legs at the corners that hold it to the ground when it plants.
- **Parts that work:** track links with pins and guides, sprung wheels, a drive wheel with teeth, a turret ring, a gun with a cradle and recoil pistons, legs with hydraulic pistons and hoses.
- **Surface:** cast steel with its grain, welded plates with real seams, yellow paint worn to primer and metal where boots and rock touch, oil below the joints, dried mud on the tracks.
- **Life:** hatches with handles, a ladder, stowed chains, a spare link, stencilled warnings, a folding chair.
- **Spots:** muzzle, driver, gunner, exhaust, four feet.
- **Two forms:** driving, and planted with the legs down and the gun raised.
- **Never:** two barrels side by side, a gun longer than the body.
