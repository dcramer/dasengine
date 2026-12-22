# Gaps to close before a real game

Started 2026-12-21. The order of work: find what keeps the engine from being state of the art, close it, then design a real game. [Status](status.md) says what exists. This page says what is not good enough yet, how we know, and when it counts as closed.

**Rule for flaws:** say first whose they are. An engine flaw is shown without any game's code, fixed in `crates/` or `parts/`, and gets a test. What only a sample does wrong is fixed in the sample.

## A. Flaws that players see

| # | Gap | How we know | Closed when |
|---|---|---|---|
| A1 | Lamps past the 40th shone through walls, and came and went | Engine test: 0.1 to 30.7 of 255 on a floor behind a wall with one more lamp. In a Lowlight match about 150 lamps asked, and up to 30 a second lost their place | **Fixed 2026-12-21**, with tests. In a match with 148 to 162 lamps, none lost its place and none stayed dark, in five readings |
| A2 | Each change of the picture's size threw away all smoothed light | Read in the code, and a planted fault that a test catches | **Fixed 2026-12-21**, with a test: 1.6 of 255 at most. Still to do: film a change in a match |
| A3 | On a slow card traced light goes off all at once, and mirrors and light change their look | Seen in Chrome on 2026-12-21, while another program used the card too | It gets cheaper in steps, and no step changes the light in a room by more than a few parts in a hundred |
| A4 | Nothing fails when a live match flickers. Tests used still eyes and empty rooms | A1 was missed that way | A film of a match with bots is measured, lamps that turn or blink on purpose are left out, and too much fails |
| A5 | Single pictures need more time on the processor than the 16.7 ms there are at 60 a second | Lowlight in Chrome. Without a bake beside it the slowest took 15 to 19, of which "prepare" was 10 to 15. Other programs used a quarter of the card | On a quiet machine the slowest of a minute stays under 16 |
| A6 | Lowlight wears 207 skins and 192 fit in full. Up to 36 were softer than they should be | The numbers on the screen (F3) | The room for them follows the card's memory, and sizes stream one by one |

## B. What other modern engines have and we do not

| # | Gap | Now | Closed when |
|---|---|---|---|
| B1 | A sharp picture from fewer pixels, built up over time | Edges are steadied over time, but a smaller picture is only stretched | Half of the pixels look nearly like all of them, by a measure and by eye |
| B2 | Detail that changes in small pieces of a model instead of the whole model | Two to five whole levels for each model. No clusters, though the plan asks for them | A test with a large model shows whether it is worth it in a browser. If not, that is written down |
| B3 | Sound that is above, below or behind | Left and right, walls, doorways and echo. No filter for the shape of a head | It is there, can be turned off, and a test tells front from back |
| B4 | Models that arrive in parts | A pack arrives whole, with its finest pictures | The first picture needs only the coarse sizes, and the time to it is measured |
| B5 | An animation set good enough for people | Clips, matching and planted feet work. There is no library of recorded people that we may ship | A person walks, turns, stops and climbs, and holds up in a film from close by |

## C. Parts that only one game has used

Our rule: a second sample uses it before it counts as done.

| Only in | Parts |
|---|---|
| Lowlight | `combat`, `sight`, `dark`, `calls` |
| Farreach | `items`, `machines`, `machine_view`, `fire`, `rooms`, `stories`, `scenes`, `residents`, `bonuses`, `treks` |

Most needed for a real game: `combat`, `items`, `sight`.

## D. What nobody has proven

- People on real connections. All loads were bots.
- Any graphics card but an RTX 3080 Ti. The plan's target is an RTX 3060 at 1440p.
- Real gamepads and touch screens.
- Sound and music, judged by ear.
- Every crate and part is still `draft`.

## Order
1. A1 to A4: what flickers, and a check that keeps it away.
2. A5 and A6: every picture in time, every surface sharp.
3. B1: it also gives slow cards the room that A3 needs.
4. C: a second use for `combat`, `items` and `sight`.
5. B2 to B5, as the real game needs them.
