# Roadmap

Updated 2026-12-24. This is the only list that says what comes next. [Status](status.md) says what exists, [gaps](gaps.md) describes each gap by its number, and the [plan](plan.md) holds the goals and the rules.

**Where we are.** Milestones 0 to 4 of the plan are built and work in the samples. A real game is being built on the engine now, outdoors, with people on foot, vehicles and a commander. What it needs next decides the order here. It was Lowlight and Claimfall before: Lowlight was a demo and is finished, and Claimfall is parked.

**How something gets onto this list:**
- The game needs it, and a second, very different game would want it too. Everything else is a rule of the game and stays in `games/`.
- It says when it is done, in something one can measure or see.
- It is done when a second sample uses it. The old samples are good for that, also when nobody works on them otherwise.

## Next, in this order

| | What | There already | Done when | Gaps |
|---|---|---|---|---|
| 1 | **A commander's view over real land.** Look from above, select, give orders | Lowlight has one of its own, for a flat floor, and an order reaches one body in each tick | It is a part. The pointer meets hills, roofs and vehicles. One order moves 75 bodies of three sizes, takes the server 2 ms at most, and all of them walk within half a second | E7, E2 |
| 2 | **Fair hits on moving vehicles** | Straight shots are judged by what the shooter saw, and that holds for whatever has the layer `BODY`. No test does it with a vehicle that drives | At 100 ms of delay, a tank that drives over hills is hit where the shooter saw it. `Hurt` says where and from which side, so that no game has to work out armour by itself. A shot can home in on its target | E1 |
| 3 | **Flying** | Wings, drag and thin air work for ships that players build. Seats and controls are code of Farreach. The computer steers no flyers, and flocks of birds are scenery | Somebody flies a helicopter in their browser without corrections in open air. The computer flies one around hills, houses and other flyers | E4, E6 |
| 4 | **Water** | People swim, loose things float, and there are coasts and waterfalls | A boat with a crew floats, turns and lands people on a beach, and its driver's browser guesses it. Something dives, and those above do not learn where it is | E4, E11 |

## Beside it, small and soon

| What | Done when | Gaps |
|---|---|---|
| **The first start on Linux.** It takes 26 s until the first picture in Rooms, on a Radeon 8060S. More cores do not help, so one step holds up the others | It is known which step it is, and the picture is there within 9 s | E16 |
| **Vehicles that come round a corner** may look coarse for a moment, because models arrive in pieces. Nobody has measured it | Nobody notices at 50 Mbit/s | B4 |

## When the game gets there

These wait for a reason, and the reason is in the table. Doing them sooner is a guess about what the game will need.

| What | When | Gaps |
|---|---|---|
| Room for textures that follows the card's memory | The numbers on the screen (F3) show models that are too soft | A6 |
| A store for models outside of git | Finished models replace the placeholders | E15 |
| High ground that hides, and a map of what was seen | The commander should not see everything | E9 |
| A tree of things to build and learn, for each side | There is more to build than fits into one menu | E12 |
| One text and one model make a new unit | Adding a unit takes longer than designing it | E13 |
| A picture as sharp from fewer pixels, and light that gets cheaper in steps | It runs too slowly on a card of a typical player | B1, A3 |

## Before strangers play it

- People on real connections, with vehicles. All loads so far were bots.
- A typical gaming PC: an RTX 3060 at 1440p. Only an RTX 3080 Ti and a Radeon 8060S were ever measured.
- The full `cargo das check` with its budgets, on a quiet machine.
- A week with real players at a known cost, which is milestone 5.
- The first crates that are more than `draft`. [What that takes](fundamentals.md).

## Not now

- More parts for one game only. Conversations, cutscenes, residents and the like stay as they are until a second game asks ([gaps](gaps.md), section C).
- Templates and interfaces that never change again, which is milestone 6. First a real game has to show which ones are right.
- A general editor, visual scripting, a marketplace, consoles, phones, browsers other than Chrome, and VR.
