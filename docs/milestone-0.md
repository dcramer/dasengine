# Milestone 0: the foundation

Small steps in order. Each ends with something to see or check. One agent builds steps 0 to 5. After that, up to three can work side by side.

| Step | What | Ends with |
|---|---|---|
| **0** | First commit, tools, AGENTS.md, build limits | The checks pass in a fresh copy of the project |
| **1** | One toy rule on a bare server and page | 20 timed edits. Server and browser give identical results |
| **2** | The server moves a shape and the browser draws it | **You open a link and see it** |
| **3** | Two tabs walk around. First agent commands: `look`, `edit`, `time`, `check` | An agent's edit is read back from the live game |
| **4** | Record, replay, fingerprints, save and load by component | A planted fault is caught |
| **5** | A moving, turning room, 100,000 km from the centre | **Two people walk inside without shaking** |
| **6** | The real entity core replaces the simple one | The replays from step 4 still match. Speed compared with flecs |
| **7** | 500 bots, 200 in one room, with stand-ins for shooting and sight | The step rate is chosen. **200 moving bodies on screen** |
| **8** | Trust checks on entities and sync | Both are Solid, or there is a list of what is missing |
| **9** | A fresh agent does 20 small tasks with hidden tests | We know how often it says "done" when it is not |

You review steps, not single changes.

## How far we are

Measured on this PC (i7-10700K, RTX 3080 Ti) unless it says otherwise. Updated 2026-12-14.

| Step | State | Measured |
|---|---|---|
| **0** | Done, except the first commit | |
| **1** | Done in Chrome. Firefox is not installed | A million inputs, identical |
| **2** | Done | |
| **3** | Works. Two real browsers met in one match of Lowlight on 2026-12-15 | |
| **4** | Done | 1,500 ticks played again, identical |
| **5** | Done in tests and in Chrome. Not on a real network | No wrong guesses at 0, 100 and 250 ms of delay |
| **6** | Done. Compared with Bevy's entity crate instead of flecs, which needs a download | Level with it or faster in [five jobs](../experiments/entity-speed/README.md) |
| **7** | Done, with simple shapes in place of animated bodies | See below. **We keep 60 ticks a second** |
| **8** | Under way. A second agent, who has not seen the tests, is planting bugs | |
| **9** | Not started | |

**Step 7, the server.** 500 players, 200 of them in one room. Collision, sight and shots are stand-ins.

| | Mark | Measured |
|---|---|---|
| Slow step | under 8 ms | 3.2 ms with this PC quiet, 5.6 ms in a noisier run. Up to 8 threads |
| Nearest 20 | 20 updates a second | 19.9 |
| Everyone else in the room | at least 10 | 10.0, and 9.9 for the unluckiest |
| Sent to each player | up to 512 kbit/s | 511 |

There is no room left in the 512 kbit/s. Real characters will need more data than these, so sight must decide who is sent at all, and the packing must get tighter.

**Step 7, the browser.** 200 walking capsules at 1584 by 805: 1.0 ms of processor time and 1.3 ms on the graphics card for a typical picture, against marks of 2 and 3 ms. The slowest took 2.7 and 5.5 ms while other programs were busy. Animated bodies will cost more, and are measured in milestone 1.

## Fixed here, because changing them later is expensive

- **Positions.** Place, plus a 64-bit position inside it. See [target games](target-games.md).
- **Down and up.** Gravity comes from the place and where you are in it. A body can also have its own "up", for running on walls.
- **Ids** that are never reused, for entities and for parts of machines.
- **Change tracking** that can see inside a long list, so one broken part does not resend a whole ship.
- **Areas in three dimensions** for deciding who is sent what.
- **Maths rules** that give identical results on server and browser.
- **Browser threads:** page, render, helpers, sound.
- **Private by default** for all data.
- **World snapshots** that can go back in time.

## Tests that decide something

The server test machine is this one: an 8-core i7-10700K. "Slow step" means the slowest 1 in 100.

| Question | Test | Pass mark | If it fails |
|---|---|---|---|
| Is Rust quick enough to edit? **Yes, up to about 6,000 lines a crate** ([result](../experiments/rule-edits/README.md)) | 20 rule edits with 200 bots running. Five of them change the shape of the data | 19 of 20 are live within 3 s, and the world survives | More behaviour moves into data |
| Do server and browser agree? | A million inputs, on the server and in Chrome, Edge and Firefox | Identical, bit for bit | Find the cause. No tolerance for made ground. For movement, 99% of corrections under 5 cm |
| Can one server hold hundreds? | 500 bots, 200 in one room, with collision, shots, sight and real sending | Slow step under 8 ms. In the room, the nearest 20 get 20 updates a second and nobody gets fewer than 10 | 30 steps a second, before splitting the world |
| Can a browser show the crowd? | 200 animated bodies, one screen | Under 2 ms of processor time and 3 ms of graphics time on this PC | Fewer bones and lower update rates far away |
| Do places work? | Walk in a room turning 30 degrees a second, with 100 ms of delay | No more corrections than in a still room | Redesign before anything is built on it |

**Alongside, after step 5.** These decide milestone 2, not this one:

| Question | Pass mark | If it fails |
|---|---|---|
| Does cluster drawing hold up in a dense indoor scene? | Right picture in Chrome, Edge and Firefox. 10 minutes without failure. Under 7 ms of graphics time on this PC | Simpler culling, fewer triangles |
| Can we afford live bounced light? Two rooms, a thin wall, a lamp and a wall that can go | Under 0.7 ms on this PC, settles within a second, close to a slow exact picture | Store each lamp group's bounce and scale it live |
| Does finer, continuous detail beat fixed levels? | Better picture at the same cost and download | Keep fixed levels |

The 7 ms and 0.7 ms marks stand in for 16.6 ms and 1.5 ms on an RTX 3060. The ratio is an estimate. Pass marks are starting points, and change only with a written reason.

## What we cannot test here

- **Safari, phones and Macs.** Chrome can imitate a phone's screen and touch, but not its speed. We claim nothing about them.
- **Linux on a real graphics card.** Linux Chrome under WSL draws in software here, which is good for checking correctness only.
- **Firefox** must first be installed on Windows. Edge and Chrome share an engine, so they count as one for correctness.
