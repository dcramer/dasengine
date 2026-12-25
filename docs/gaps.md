# Gaps to close before a real game

Started 2026-12-21. [Status](status.md) says what exists. This page says what is not good enough yet, how we know, and when it counts as closed. The [roadmap](roadmap.md) says what comes next. Claimfall, which many rows name, is parked since 2026-12-24.

**Rule for flaws:** say first whose they are. An engine flaw is shown without any game's code, fixed in `crates/` or `parts/`, and gets a test. What only a sample does wrong is fixed in the sample.

## A. Flaws that players see

| # | Gap | How we know | Closed when |
|---|---|---|---|
| A1 | Lamps past the 40th shone through walls, and came and went | Engine test: 0.1 to 30.7 of 255 on a floor behind a wall with one more lamp. In a Lowlight match about 150 lamps asked, and up to 30 a second lost their place | **Fixed 2026-12-21**, with tests. In a match with 148 to 162 lamps, none lost its place and none stayed dark, in five readings |
| A2 | Each change of the picture's size threw away all smoothed light | Read in the code, and a planted fault that a test catches | **Fixed 2026-12-21**, with a test: 1.6 of 255 at most. Still to do: film a change in a match |
| A3 | On a slow card traced light goes off all at once, and mirrors and light change their look | Seen in Chrome on 2026-12-21, while another program used the card too | It gets cheaper in steps, and no step changes the light in a room by more than a few parts in a hundred |
| A4 | Nothing fails when a live match flickers. Tests used still eyes and empty rooms | A1 was missed that way | A film of a match with bots is measured, lamps that turn or blink on purpose are left out, and too much fails |
| A5 | Single pictures need more time on the processor than the 16.7 ms there are at 60 a second | Lowlight in Chrome. Without a bake beside it the slowest took 15 to 19, of which "prepare" was 10 to 15. Other programs used a quarter of the card | On a quiet machine the slowest of a minute stays under 16 |
| A6 | **Blocks Claimfall.** Its first models at full detail wear 29 and 39 skins of 1024 each, so five kinds of body fill the room. Its largest creature, 7 m, wears 156 alone and is still soft in places. In a test battle twelve kinds wore 466 skins, and 25 were too soft at 2560 by 1440. Lowlight wears 207 skins. Since finer sizes are only fetched when they are needed, its first view has 125 of 192 in full and none too soft. Claimfall was not measured again | The numbers on the screen (F3) | The room for them follows the card's memory, and a skin that needs 512 points takes no room for 1024 |
| A7 | A press that comes a little early is forgotten. A jump still works 0.1 s after an edge, but not before a landing | Throwaway tests on 2026-12-25 with `das_movement` and `das_combat`. A tap of 50 ms was lost if it began 33 ms or more before landing. A weapon that is not `automatic` did not fire if the trigger was pressed 17 ms before it was ready, even when held for half a second. No game has such a weapon yet. An automatic one fires if one keeps holding | Both count up to about 0.1 s early, on the server and as the browser's guess |
| A8 | Whoever asked their system for less motion gets all of the shaking | Searched the code: nothing reads `prefers-reduced-motion`. `Shake::turn` takes a strength, and each game has to think of a setting itself | The system's setting is where a game's own begins |

## B. What other modern engines have and we do not

| # | Gap | Now | Closed when |
|---|---|---|---|
| B1 | A sharp picture from fewer pixels, built up over time | Edges are steadied over time, but a smaller picture is only stretched | Half of the pixels look nearly like all of them, by a measure and by eye |
| B2 | Detail that changes in small pieces of a model instead of the whole model. **Claimfall needs the answer**: bodies from 200,000 triangles, vehicles from 500,000, ships and halls up to a million, where one stands at one end and sees the other. The owner wants the quality first and the engine to follow | Up to twelve whole levels for each model, down to a few hundred triangles or a few thousand. 270 of Claimfall's bodies take 13.0 ms at 2560 by 1440 on a Radeon 8060S, outside the browser, see `experiments/claimfall-battle`. Between about 5 and 50 metres many still wear far more triangles than one sees. No clusters, though the plan asks for them | A test with a large model shows whether it is worth it in a browser. If not, that is written down |
| B3 | Sound that is above, below or behind | Left and right, walls, doorways and echo. No filter for the shape of a head | It is there, can be turned off, and a test tells front from back |
| B4 | Models that arrive in parts | Closed on 2026-12-24, but for two things. A page fetches a small file with everything coarse, and finer levels and pictures one by one when somebody is near. The game that is being built fetches 33 MB for its first view and not 70, and the page needs 73 MB of memory and not 399. Lowlight, with the most models, fetches 57 MB and not 250, and needs 170 MB and not 1005. At 50 Mbit/s, with nothing kept from before but the shaders, the view of Lowlight is there in full after about 20 s, of which the shaders take 12. Missing: a level is asked for only once it is needed, so whoever runs into a new place sees it coarse for a moment, and how long was not measured. `.clips` still arrive whole | Nobody notices in a match of the game that is being built, at 50 Mbit/s, with tanks that come round a corner |
| B5 | An animation set good enough for people | Clips, matching and planted feet work. There is no library of recorded people that we may ship | A person walks, turns, stops and climbs, and holds up in a film from close by |

Tried and left out: [shadow rays to a few chosen lamps](../experiments/lamp-rays/README.md) (ReSTIR). Without ray tracing hardware they cost more than our shadow maps.

## C. Parts that only one game has used

Our rule: a second sample uses it before it counts as done.

| Only in | Parts |
|---|---|
| Lowlight | `combat`, `sight`, `dark`, `calls` |
| Farreach | `items`, `machines`, `machine_view`, `fire`, `rooms`, `stories`, `scenes`, `residents`, `bonuses`, `treks` |

Most needed for a real game: `combat`, `items`, `sight`.

## D. What nobody has proven

- People on real connections. All loads were bots.
- Any graphics card but an RTX 3080 Ti. The plan's target is an RTX 3060 at 1440p. A machine with an AMD Radeon 8060S is there since 2026-12-21. `cargo das browser` measures there since 2026-12-24 (E16).
- Real gamepads and touch screens.
- Sound and music, judged by ear.
- Every crate and part is still `draft`.

## E. What a large game of armies and bases needs

Found on 2026-12-21 by reading the code against [the design of Claimfall](../games/claimfall/README.md): outdoors, 48 players and up to 200 bodies of the AI, vehicles, flyers, three factions. Nothing here was run. **Whoever hits a new limit adds a line on the same day,** with the way around it if there is one.

| # | Gap | Now | Closed when | Where |
|---|---|---|---|---|
| E1 | Weapons against vehicles, and fights on open land | No sample uses `combat` with `machines` or with `ground`. `blast` finds no machine. `Hurt` says neither where nor from which side. Straight shots are judged by what the shooter saw, for whatever has the layer `BODY`. A vehicle in one piece can have it, a machine built of cells is judged where it is now. No test does it with something that drives. No homing shots. Shots are told to 90 m, explosions to 140 m | A tank with armour by side is hit fairly at 100 ms of delay, on hills, and a second game uses it | `parts/combat`, `crates/physics` |
| E2 | Ways for hundreds, and for wide bodies | At most 8 ways over land are looked for in a tick. The rough map does not know how wide a body is. No shared way for a group, no formation. New buildings are only noticed within 30 m | An order to 75 bodies of three sizes takes 2 ms at most, and all walk within half a second | `parts/treks`, `parts/paths` |
| E3 | Maps that somebody drew | [Five maps are written as text and measured](../games/claimfall/MAPS.md), and the engine cannot read them. Land comes from noise, with one round flat layer. No plateau, ramp, cliff line, mirror or marked place | A map for two equal sides is one text, and a check compares their walks | `parts/ground`, `xtask` |
| E4 | Vehicles as a kit | Wheels work, on machines built of cells. Seats and flight are code of Farreach. No tracks, no hovering, no turret that is guessed in the browser. A guess stops as soon as the machine touches something | A tank with driver and gunner, and scraping a wall does not make it jump | `parts/`, `crates/forces` |
| E5 | Proof of a battle outdoors | All numbers for crowds are from indoors | 250 bodies and 20 machines on hills, the slowest 1 in 100 steps under 8 ms, 60 pictures a second | `experiments/`, then wherever it is slow |
| E6 | Flyers that the AI steers | None. `birds` are scenery | Fighters, dropships and slow giants fly around hills and each other | A new part |
| E7 | A view from above on real land | Only in Lowlight, and there the pointer meets a flat floor at height 0. One order reaches one body in each tick. No groups, queues or attack on the way | The pointer meets hills and roofs, and 75 bodies get their ways at once (E2). Selecting and orders stay in the game until a second one asks | `crates/physics`, `parts/treks` |
| E8 | Walkers of 10 to 16 m that are solid | Feet are planted for the picture only. The server knows one shape | One can shoot a leg and walk between them | `parts/`, `crates/motion` |
| E9 | Seeing outdoors | One range for all, 60 m unless a game says otherwise. No height, no detectors, no map of what was seen. Not measured outdoors | High ground hides, each kind sees as far as it should, 250 against 250 in 2 ms | `parts/sight` |
| E10 | A surface that spreads and that rules can ask about | Lowlight's nest is a picture. `fire` spreads on the server | 40 sources on hills in 0.2 ms, and "is this spot covered?" is one question | A new part |
| E11 | States: shields that fill, hidden, dug in, changed form, loaded | Lowlight has a cocoon of its own. `KeptSecret` can hide a thing. Nothing else | Each is a component, and the browser of the enemy never learns what it must not | `parts/` |
| E12 | A tree of things to build and learn | Lowlight's holds 31 steps for all sides together, and it is full. One at a time, one effect each, and no step can ask for a building | 100 steps for each side, several at once, buildings as conditions, queues. A second sample uses it too | A new part |
| E13 | Bodies and buildings as texts | Weapons are. Bodies and buildings are lists in code, and each new one needs changes in about a dozen places of the client | One text and one model make a new unit that can be seen, heard and played | `crates/client`, `parts/figures` |
| E14 | Bots for a whole war | Squads and leader are Lowlight's own, for two sides, rooms and three kinds of buildings | Squads are a part. A leader follows an opening from a text, for any number of sides | `parts/` |
| E15 | Where models live | Lowlight's packs are 250 MB, in a public repository of more than 1 GB. Claimfall would add 5 to 8 GB, by the 47 and 74 MB that its first two models at full detail took, and again for each change | Packs come from a store by their content, and git holds only their list. Files that may not be public can lie there | `xtask` |
| E16 | Working on Linux | `cargo das browser` plays in Chrome on Linux since 2026-12-24, with every step. Rooms takes 3.3 ms on the graphics card of a Radeon 8060S, and Lowlight about 19 ms, of which bounced light takes 13. The first picture of a first visit takes 26 s in Rooms and 33 s in Lowlight, where 9 s is the limit, and 9 s on a second visit. With an RTX 3080 Ti and Windows it is 4 s in Rooms and 16 s in Lowlight. Four cores or twelve make no difference, so one step holds up all others, and which one is not known. | The first picture is there within 9 s | `crates/render`, `xtask` |
| E17 | Something that only one side may know | A component goes to nobody, to its owner, or to everybody near. `may_know` decides about whole things. So a hall that both sides see cannot show its queue to its own side only | A fourth word for components, and a test with two browsers | `crates/net` |
| E18 | Glass in models that come from Blender | A material that one sees through a little gets holes in place of glass. `Item::clear` makes a whole thing clear, not one of its panes. So one looks into the first flyer through dots | A windscreen with seats behind it lets light through, mirrors the sky and keeps its scratches, in a picture test | `tools/import`, `crates/render` |
| E19 | Shapes for far away that bend well and keep the colour of a side | `das_asset::clump` puts a corner where another one was, but it keeps its own bones. 18 of 262 movements and levels of the Glut had an edge more than twice as long as at rest, at worst 1.2 mm that became 4.5. A script of the experiment repairs its own packs. The coarsest shapes of the Halcyon lose some of the side's colour, the Kite most | A corner takes the bones of the place where it stands. A test bends a limb at every level, and one compares how much of the side's colour is seen | `crates/asset`, `tools/import` |

This game would also be the second user of `combat`, `sight`, `calls`, `machines`, `machine_view` and `treks`, which closes most of C.

## Order

The [roadmap](roadmap.md) says which gaps come next, and which piece of each belongs in the engine. Where a row here asks for more than that, the roadmap counts. A gap that is not on it waits until a game needs it closed.
