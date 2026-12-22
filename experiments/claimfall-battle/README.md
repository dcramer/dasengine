# How many of Claimfall's finished models can the engine draw at once?

**A full battle of 270 at 60 pictures a second, after models got simpler shapes for far away. Before that, no.** Measured 2026-12-22 at 2560 by 1440 on a Radeon 8060S (Ryzen AI Max+ 395, Linux), outside the browser. 60 pictures a second leave 16.7 ms.

Twelve finished models of 400,000 to a million triangles each stand and move in one picture, in a mix like that of a match. The middle of the milliseconds on the graphics card:

| Scene | Before | Now | Now, at 67% width | Million triangles, before and now |
|---|---|---|---|---|
| Nobody | | 4.6 | 2.5 | 0 |
| 6 eye to eye | 8.9 | 8.8 | 5.3 | 0.8, 0.8 |
| 40 nippers within 16 m | 15.9 | 14.9 | 9.9 | 4.3, 4.0 |
| 30 within 45 m | 11.0 | 10.9 | 7.8 | 3.1, 2.8 |
| 24 against 24, with their machines: 68 within 90 m | 11.7 | 9.4 | 6.6 | 6.1, 2.8 |
| 270 within 150 m | 24.2 | **13.0** | 10.2 | 23.7, 6.1 |

The slowest 5 of 100 pictures of the largest battle took 14.1 ms or more, and the processor 2 ms. With every body at its finest, that battle has 146 million triangles and takes 97 ms.

## What it found
- **Simpler shapes stopped too early.** These models have thousands of bolts, plates and scales that touch nothing. Our simplifier keeps each of them, so it gave up at about 100,000 triangles, however far away. Now `das_asset::clump` goes on from there: all points in a small box become one. A nipper ends at 370 triangles.
- **One does not see it.** In the largest battle 11 of 10,000 pixels changed by more than 24 of 255, and 6 of 10,000 with 24 against 24. The first try showed dark linings through blue shoulders from afar. Now the outermost layer is kept.
- **Skins are the next limit.** Twelve kinds wear 466, and 192 fit in full. In the largest battle 25 were softer than they should be. At 67% width none were. All 54 kinds will wear far more.
- **The middle distance still costs too much.** Between the last careful shape and the first simple one lies a large step, so from about 5 to 50 metres many bodies wear 80,000 to 150,000 triangles. Detail that changes in small pieces of a model (gap B2) would help there.

## What it does not show
- The browser, which adds its own cost. That is the number that counts, and nobody has it yet.
- Land, plants, buildings, lamps, shots, smoke and explosions. The ground here is flat and bare.
- The server, which has to move all of them.
- Other cards.

## Run it
The models are not in the repository. With their packs in a folder:

`cd experiments/claimfall-battle && cargo build --release`, then from the top `target/release/claimfall-battle FOLDER target/reports`. The word `finest` at the end also measures everybody at full detail.

`target/release/lineup` places finished models in one picture. It says how when it is called without words.
