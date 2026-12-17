# Where we are

Updated 2026-12-17. This page says what exists, how it was checked, and what is missing. The [plan](plan.md) says where it goes.

**Nothing is Trusted yet.** Every crate is still `draft`, because outside players and a second game studio have not used any of it. "Works" below means: tests pass, planted bugs are caught, and it was looked at in Chrome on Windows with an RTX 3080 Ti.

## The samples
| Game | What it shows | Play it |
|---|---|---|
| **Lowlight** | Shooter with a commander's view: wardens against a wall-climbing brood, buildings, resources, bots | `cargo das play lowlight` |
| **Farreach** | A station with a crane, lifts to ride and a wheel that all run. Build a ship, fly it to two planets, dig, fell trees, swim, weather, herds and flocks of flyers, saving | `cargo das play farreach` |
| **Gallery** | A hall to look at things in: mirrors, metal from smooth to rough, lamps, and every model made with Blender | `cargo das play gallery` |
| **Valley** | Nature to look at and walk through: a meadow with grazing herds and a pack that hunts them, flocks of birds, a waterfall, a coast, a wood and mountains with snow, at every hour of the day. People see each other | `cargo das play valley` |
| **Square** | An evening on a square with 250 people who stroll, look at things and make way for each other, chat and laugh, around a fountain with jets of water. 57 pictures a second in Chrome with nearly all of them in view, 12 to 13 ms of it on the graphics card (RTX 3080 Ti, 1584 by 805, one reading). `cargo das edit` changes how many they are | `cargo das play square` |
| **Rooms** | Walk inside moving rooms, 500 bots | `cargo das play rooms` |
| **Rounds** | What the first guide builds: Blank with a clock and a winner | `cargo das play rounds` |
| **Blank** | The start of a new game: walk about and gather orbs. `cargo das new <name>` copies it | `cargo das play blank` |

## By milestone
| # | Works | Missing |
|---|---|---|
| **0** Foundation | Entities, sync, prediction, connections where a [lost packet holds nothing up](guides/run-a-server.md#no-waiting-for-lost-packets), places, pause and step back, agent commands, planted bugs | Firefox. The [20 agent tasks](../tasks/README.md) are there, but no agent has done them yet |
| **1a** Movement | Walk, jump, stairs, walls and ceilings, floating, swimming, inside moving ships, riding | Nothing known |
| **1b** Fighting | Fair hits, projectiles, explosions, bots, paths, menus, and a check of the whole map: what nobody can reach, how far each walk is, who sees too far (`cargo das ask map`), and why somebody did something, also as a page (`/why`). A [page to judge a change](guides/reviews.md) with pictures, proof and room for an answer | Outside players |
| **1c** Motion and sound | Planted feet, clips, limp bodies, [cloth](guides/looks-and-sound.md) that hangs, blows and folds, faces that look at you, blink, speak and show moods (one so far, the keeper in Farreach), sounds as text that follow how things really sound (struck, falling, blasts, throats) with several takes, echoes that fit the room, walls that muffle, sound that comes through doorways, late and dull far sounds, a page to listen to them, music as a score that follows how tense the game is, captions, other languages (names of keys stay English) | Motion matching. Nobody has judged the sound or the music by ear |
| **1d** Crowd | 500 real fighters, each with a connection of their own | A step takes 4.4 ms, with 20 updates a second for each at 507 kbit/s. The slowest 1 in 100 take 6.6 ms of the 8 allowed when other programs use under 1 core, and 8 to 27 ms when they use 2 to 15 (i7-10700K, 2026-12-16, seven runs). The slow steps are others in each run: with the best of four runs for each step, the slowest 1 in 100 take 5.1 ms. So it needs a machine of its own. The test measures again if a run was slow while other programs used over half a core. With 500 bots it is 3.2 and 5.9 ms. Earlier numbers were higher because the test let the server find paths for its stand-ins for people. In Chrome on an RTX 3080 Ti a crowd of about 200 in one room takes about 6 ms on the card at 60 pictures a second. Not tried on a weaker card |
| **2a, 2b** Light | Materials, lamps, sun and lamp shadows, bounced light, reflections that follow real rays, also to what is behind the player and to the player's own body, smoothing over time, smaller pictures on a slow card, [looks](guides/looks-and-sound.md) with a name, focus, traces of what moves, bright and dark parts brought together, small shadows where things touch | Nothing known |
| **2c** Fine detail | Sparks, dust and embers by the hundred thousand, written as text and moved by the graphics card. Marks that wrap around surfaces: holes, soot, blood, cracks, leaks, tracks and signs. Materials in layers, and a game's own beside them: worn edges, dirt in hollows, snow or moss on what is up, bricks and cobbles that go in, lacquer, cloth and skin, two or three lines of text each. Levels of detail that every model gets by itself and that are chosen by how many pixels they are off, thousands of copies chosen on the graphics card, glTF models with their textures, holes, glow, bones and movements, which arrive while you play. Leaves glow when the sun or a lamp is behind them, and a wood is lit through its crowns |
| **3a** Game rules | A full Lowlight match. [Bags, making things, trading, bonuses, tasks and conversations](guides/items-and-tasks.md), with two tasks in Farreach. Only the owner is told what is in a bag. Keys that players choose, gamepads, touch, and a camera from behind | Gamepads and touch were only tried with stand-ins, not with real ones |
| **3b** Machines | Build, fly, crash and split ships, ships with their own gravity, pistons and rotors that move whatever is built on them, air that slows ships and gets thinner with height, wings that carry and stall. The pilot's browser guesses a ship together with its pistons and rotors, so it answers at once | 5,000 parts with a crew were measured in one test only |
| **4a** Planets | Ground from a seed, digging, caves, forests, grass, sea, rivers that find their own way to it, lakes and waterfalls. Sea, rivers and lakes are also seen from below. Water runs into what people dig, and out through a broken bank. A river rises behind a dam and runs dry below it, until it gets over. Water also fills caves and tunnels | Water does not push air away. Caves that a recipe makes below the level of the sea are full of it |
| **4b** Sky | Air from ground to space, day and night, clouds, rain, saving, herds that graze and flee, packs that hunt them, people with daily routines and bodies that need no recorded movements, flocks of birds that flee and can be hit, the same for everybody, and a world that ran for a week of game time without piling anything up | Nothing known |
| **5** Operation | Simple accounts, restart without losing anyone, deleting an account, several worlds on one server with invitations, people meet others who are about as good, updates without a break, one world over several servers with ships that go between them, busy servers that give parts of the world to others, what a player costs in an hour, a question about age before anything is sent | A week with real players. Servers that [share their work](guides/run-a-server.md#one-world-over-several-servers) by themselves were only tried with small worlds and made-up load |
| **6** For others | A template for a new game, [guides](guides/README.md) whose code is checked against the samples, `cargo das release` for a folder that runs on a server | An interface that is fixed for good: until the first release names may change, but only with [a line that says what to do](changes.md), which the check asks for. An agent that had never seen the engine followed the guides and built a lava pit, a lift and a hidden trap with them. No person has |

## Decisions that changed
| Planned | Now | Why |
|---|---|---|
| Transvoxel joins near and far ground | Surface nets, with skirts at the edges | One point in each cell gives smoother ground with fewer triangles, and edges stay sharp. Skirts hide the gaps, which are smaller than a pixel |
| Hidden things are skipped on the graphics card | They are drawn into the depth of the picture, but never lit | With 200 fighters behind walls, 1.9 million triangles, a picture of Lowlight took 8.3 ms on the graphics card, and 6.2 to 7.0 ms with nobody there (RTX 3080 Ti, 2026-12-17, one reading each, and not of the same view). So it saves 1 to 2 ms, and waits until we make things faster |
| Whole ground stored as voxels | Heights and caves from a seed, voxels only while a piece is made, and a list of what players dug | A planet is a few hundred bytes to download |
| Art from free libraries | Three ways: models that agents write as [scripts for Blender](guides/making-models.md), models, plants, surfaces and sounds written as text, and scans for what is seen from close by. Recordings of guns, steps and nature play as [layers of the same texts](guides/looks-and-sound.md#recordings) | Text loads at once and agents can edit it. Six scans are a 17.5 MB download, so they arrive after the game has started |

## Known flaws
- With 200 fighters in one hall in view, Lowlight holds 60 pictures a second in Chrome on an RTX 3080 Ti, but works them out at 75% to 87% of their full width at 1584 by 805. In a frozen battle a picture takes 12 to 14 ms on the card, 9 to 11 of them for surfaces and 0.2 for smoothing reflections. Bodies in rough mirrors are made of round parts there, which took 5 ms off. Another program used the card at times.
- Metal that is half rough still sparkles a little in reflections of very bright things. What it mirrors is smoothed over its neighbours and up to 20 pictures, but the bumps of the metal itself are not.
- Lowlight is only balanced for bots: in 144 matches with 4 to 24 on each side, the wardens won 68, the brood 75, and one did not end within 25 minutes. Nobody knows yet how it is for people.
- If one of several servers goes back to an older copy of its world, ships that left it since then exist twice.
- A kept world ends after 828 days, when its count of ticks is full. The server warns two months before.
- A place that comes down does not stop for people under it. A game's rule has to, as in Rooms.
- Clouds are a little soft inside, and bark is soft from close by.
- The first picture takes about 8 to 10 seconds in a browser that never ran the game (Lowlight, RTX 3080 Ti, with other work on the computer), and a loading screen says what happens. Four of them go into preparing shaders. Reflections of what is not in the picture come about 12 seconds later, because their shaders take that long. `cargo das browser` says so if a start takes more than 10 seconds.
- What people bump into of an imported stone is made of boxes, up to about 13 cm off from what they see on the largest scans. Grass still keeps away from such stones as from a round post.
- Whoever is pushed by others in a door that swings past can be up to a metre from where their browser thought, about once in 30 such walks of 40 s. It is smoothed, so nobody is seen to jump.
- Mirrors show the 512 nearest trees and other copies, but no grass or pebbles unless the picture shows them anyway. Things further than 90 m from a mirror do not either. Water shows them in plain colours, without the patterns of their surfaces. Marks on surfaces are not in mirrors, and marks themselves mirror only what the picture shows.
- Reflections that follow rays were only measured on an RTX 3080 Ti: 5 to 6 ms for all surfaces in Lowlight's hall. Not tried on a weaker card.
- Light bounces off copies such as trees as if they were rough boxes in one mean colour.
- Shadows of the sun reach 1,200 m. Those further than 160 m are coarse and are drawn again only every eighth picture. Beyond that there are none.
- One picture takes about 0.1 s some 5 seconds after the start of Lowlight, and one about 40 ms when its menu closes for the first time.
- For about a second after somebody lands far away, a thin gap can show between two pieces of land.
- Imported models have room for 160 skins of 1024 by 1024 at a time. A shape takes its room when it is first shown and keeps it until the page closes. One that finds none is left out, and the page says so. Lowlight and the gallery are the largest so far.
- Puddles jump at the few places on a planet where the axes under them change.
- An asteroid with diggable ground that moves is not handled yet.
