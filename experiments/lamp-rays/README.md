# Would shadow rays to a few chosen lamps (ReSTIR) beat our shadow maps?

**No, not without ray tracing hardware. But the test found 2 ms to save in mirrors.** Measured 2026-12-21 in Lowlight, in Chrome at 1920 by 1080 on an RTX 3080 Ti, with about 150 lamps. Other programs used 30 to 60% of the card, so only differences within one run count.

ReSTIR picks a few lamps for each point, shares good picks between neighbours and pictures, and follows one shadow ray to each. It pays when shadows are expensive. Ours are not: maps are kept, and only what changed is drawn again.

| Milliseconds | Player's view | Large hall |
|---|---|---|
| Keeping the shadow maps of all lamps up to date | 0.06 | 0.07 |
| Light of all lamps on all surfaces, with shadows. The most that could be saved | about 1.0 | about 0.4 |
| One shadow ray for one point of any four, without smoothing | 0.7 | 1.6 |
| The same for every point, worked out from that | about 2.8 | about 6.3 |

Picking one lamp and asking its shadow map, without rays, saved 0.4 ms or less, before anything against the noise.

## What it found
Each ray of a mirror asked every lamp of the world where it ended. Now the world around the eye is cut into blocks of 4 metres, and each has a list of the lamps that reach it. The light is the same. Three pairs each in one match:

| Milliseconds for the whole picture | Every lamp | Lists | No lamps in mirrors |
|---|---|---|---|
| Player's view | 14.1 | **12.2** | 12.0 |
| Large hall | 17.2 | **14.8** | 14.5 |

## What it does not show
- How good ReSTIR looks. We built the choice and the ray, not the sharing between points, because the ray alone costs too much.
- Large lamps with soft shadows, where maps are weak and rays are strong.
- Other cards.

Try again when browsers can use ray tracing hardware. `try.patch` has the versions, and applies to commit 59ec689.
