# Target games: what the engine must be able to carry

The owner's goal, 2026-12-14: **super high fidelity games with advanced capabilities**, like Space Engineers 2, or something as ambitious as No Man's Sky. **Star Citizen is a style of game the owner would love to build on this engine.** Never blocky. The first demo is still the shooter and strategy game.

These games show how far the engine must reach. The engine itself is general, and nothing in it is only for space or building games. A small puzzle game must not pay for planets.

We take needs from these games, not their designs. Facts marked [S] come from search summaries. We have not read the pages themselves.

## What they do

| Game | What it asks of an engine | What we know about how |
|---|---|---|
| **Space Engineers 2** | Large machines that players build, fly, walk around in and break. Planets that can be dug. Water | Planets use a height map at about 1 m detail, with hidden voxels added for overhangs and boulders [S] ([dev diary](https://blog.marekrosa.org/2025/08/mareks-dev-diary-august-21-2025/)). Its engine has used Havok, an outside physics engine [S] ([dev diary](https://blog.marekrosa.org/2026/03/mareks-dev-diary-march-5-2026/)) |
| **No Man's Sky** | Whole planets made from rules. Space to ground with no loading screen. Ships with a crew walking inside | The world is made as you approach: hidden voxels, then a surface, then textures, then plants and creatures [S] ([talk](https://gdcvault.com/play/1024265/)) |

| **Star Citizen** | Walking, fighting and flying in one continuous universe. Ships with a crew inside. Cities and planets. Many servers sharing one universe | Players inside a ship are moved relative to the ship [S] ([wiki](https://starcitizen.tools/User:DocAndy/Sandbox/p04)). Splitting one universe over servers is from memory, and must be read up on before we design ours |

**Player counts are the open gap.** Space Engineers 2's public multiplayer test is for 2 to 4 players [S] ([playtest](https://2.spaceengineersgame.com/public-multiplayer-playtest/)). We want hundreds. We found nobody who has both, so this has to be measured.

## Places

A **place** is anything you can be inside or on that has its own motion: a planet, a ship, a lift, a turning room. Others call it a reference frame or physics grid. Star Citizen describes a similar idea [S] ([wiki](https://starcitizen.tools/User:DocAndy/Sandbox/p04)). The design below is ours, and is not yet tested.

| Part | Rule |
|---|---|
| **Position** | On the server and in the browser: which place, plus a 64-bit position inside it. On the network: an area and a small offset. On the graphics card: measured from the camera. Ordinary 32-bit positions are only exact to 8 mm at 100 km, and 6 cm at 1,000 km |
| **Nesting** | Places can hold places, such as a lift in a ship. Each has a speed and a spin |
| **Turning** | A place's rotation is sent more exactly than a player's. A small error in angle moves the far end of a ship by centimetres |
| **Gravity** | Worked out from the place and where you are in it. On a planet, down points to the centre. Two bodies in one room can also have different "up", such as two wall-runners |
| **Walking inside** | Moving, shooting and guessing happen inside the place, as if it stood still |
| **Crossing over** | Stepping from ground to ship happens on one agreed tick. The ship you see is slightly in the past, so the browser works out where it will be. **This is the hardest part** |
| **Hits** | Past positions are stored with their place, and both are wound back to check a shot |
| **Light** | Stored light belongs to a place, or a turning ship would relight itself every frame |

**A place is not the unit for splitting a world over several servers.** Two ships in a fight cannot be separated. That unit would be a group of places that cannot soon affect each other.

## Many servers, one universe

Built, see [the guide](guides/run-a-server.md). It rests on these rules:

- **Ids belong to one server.** What arrives gets new ones, and links inside it are changed to match.
- **Any entity can be saved, sent and continued elsewhere,** with its place, its parts and everyone inside.
- **Rules never assume they can see the whole universe.** They ask for what is near.
- **A player's connection is separate from the world they are in,** so they can move to another server without reloading the page.

## Player-built machines

- **One entity per machine,** with its parts in a compact list. One entity per part would be too slow to simulate, send and draw.
- **Parts sit in blocks.** Changing one part sends and redraws one block, not the ship.
- **Working parts,** such as doors, turrets and containers, are linked entities of their own. Plates and beams stay in the list.
- **Every part can still be named,** read and changed by tools. Part ids are never reused.
- **Breaking in two** is one event on one tick. Crew, shots and past positions all move together.

## Worlds made from rules

- **The same rules and seed on both sides.** Only changes are saved and sent.
- **Anything you can touch is made on the processor,** by the same Rust code on both sides, and must match exactly. The graphics card may add detail for looks only, because its results differ between cards.
- **The rules are public,** since the browser runs them. Hidden things stay on the server until found.

## When

| Milestone 0 | Milestone 1 | Later |
|---|---|---|
| Positions, nesting, gravity, ids, change tracking inside lists, areas in three dimensions | Walking, shooting and crossing over in moving places. 100 bots aboard one ship | Machines (M3), planets, flight, weather and water (M4), several servers (after M4) |
