# Roadmap

Updated 2026-12-24. This is the only list that says what comes next. [Status](status.md) says what exists, [gaps](gaps.md) describes each gap by its number, and the [plan](plan.md) holds the goals and the rules.

**Where we are.** Milestones 0 to 4 of the plan are built and work in the samples. A real game is being built on the engine now, outdoors, with people on foot, vehicles and a commander. What it needs next decides the order here. It was Lowlight and Claimfall before: Lowlight was a demo and is finished, and Claimfall is parked.

**What belongs in the engine:** core capabilities, and nothing else. Before anything is built here, ask:
- Would a game of a very different kind want it exactly as it is? If one has to imagine that game, the answer is no.
- Is it a capability, or a rule? "A thing can float" is a capability. "A submarine is hidden" is a rule, and rules stay in `games/`.
- When in doubt it begins in the game. It moves when a second game asks for it, and then only the piece that both need.

It is done when a second sample uses it, and when one can measure or see what the table says.

## Next, in this order

| | What the game needs | The engine gets | Stays in the game | The engine's piece is done when | Gaps |
|---|---|---|---|---|---|
| 1 | **A commander's view over real land** | What a pointer meets on hills, roofs and vehicles, seen from above. Ways for many bodies of different widths at once | Selecting, orders and their kinds, groups, the commander's seat, what a commander may see | The pointer meets what is drawn there. 75 bodies of three sizes get their ways in 2 ms at most, and all walk within half a second | E7, E2 |
| 2 | **Fair hits on moving vehicles** | A hit says where it was and from which side. Straight shots are judged by what the shooter saw already, for whatever has the layer `BODY`, but no test does it with a vehicle that drives | Armour, what hurts what, shots that home in | At 100 ms of delay, a vehicle that drives over hills is hit where the shooter saw it, and on the side they saw | E1 |
| 3 | **Flying** | A vehicle in one piece that flies and that its pilot's browser guesses. Ways through the air around hills and houses. Wings, drag and thin air are there, for ships that players build | Which flyers there are, how they handle, weapons, what shoots them down, how the computer fights with them | Nothing to correct in open air. Flyers of the computer touch no hill, no house and not each other | E4, E6 |
| 4 | **Water** | A vehicle in one piece that floats, turns and carries people, and that its driver's browser guesses. Loose things float already | Kinds of boats, landing, diving and who may know of it | It lies level with a crew, goes up a beach and stops there, and there is nothing to correct on open water | E4 |

## Beside it, small and soon

| What | Done when | Gaps |
|---|---|---|
| **The first start on Linux.** It takes 26 s until the first picture in Rooms, on a Radeon 8060S. More cores do not help, so one step holds up the others | It is known which step it is, and the picture is there within 9 s | E16 |
| **Vehicles that come round a corner** may look coarse for a moment, because models arrive in pieces. Nobody has measured it | Nobody notices at 50 Mbit/s | B4 |
| **Presses that come a little early.** A jump just before landing and a shot just before the weapon is ready are forgotten | Both count if they came up to about 0.1 s early, and older ones do not. The browser guesses the same as the server. Tests just inside and just outside of that time | A7 |
| **Less motion for those who asked their system for it.** Nothing in the engine reads that setting | It decides how much the camera shakes on a first visit, and the player can still change it | A8 |
| **A short skill for how a game feels.** None of the six covers it. One sentence for what the game wants to feel like, response before effects, one number at a time, `watch` to measure, and then what a person should try. Our own words, one page, not a copy of [Second Nature](https://secondnature.sunilpai.dev/), where the idea is from | A person approved it, and the [agent tasks](../tasks/README.md) are solved no worse with it | |

## When the game gets there

These wait for a reason, and the reason is in the table. Doing them sooner is a guess about what the game will need.

| What | When | Gaps |
|---|---|---|
| Room for textures that follows the card's memory | The numbers on the screen (F3) show models that are too soft | A6 |
| A store for models outside of git | Finished models replace the placeholders | E15 |
| Sight that hills block, measured outdoors. The map of what a side has seen stays in the game | Somebody should not see everything | E9 |
| A picture as sharp from fewer pixels, and light that gets cheaper in steps | It runs too slowly on a card of a typical player | B1, A3 |

## Before strangers play it

- People on real connections, with vehicles. All loads so far were bots.
- A typical gaming PC: an RTX 3060 at 1440p. Only an RTX 3080 Ti and a Radeon 8060S were ever measured.
- The full `cargo das check` with its budgets, on a quiet machine.
- A week with real players at a known cost, which is milestone 5.
- The first crates that are more than `draft`. [What that takes](fundamentals.md).

## Not now

- Trees of things to learn, units and buildings as texts, bots that lead a war (E12 to E14). They are written down as gaps, but they are one kind of game. They stay there until a second one asks.
- More parts for one game only. Conversations, cutscenes, residents and the like stay as they are until a second game asks ([gaps](gaps.md), section C).
- Templates and interfaces that never change again, which is milestone 6. First a real game has to show which ones are right.
- A general editor, visual scripting, a marketplace, consoles, phones, browsers other than Chrome, and VR.
