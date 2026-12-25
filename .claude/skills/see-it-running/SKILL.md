---
name: see-it-running
description: Runs a game in a real browser on this machine with no window and no sound, plays it with keys and mouse, and takes pictures and speed numbers. Use to check a change in the real game, to reproduce what a player reports, or to measure frames per second.
---

# See it running

```
cargo das browser <game> <name> '<query>' '<first command>' '<steps>'
```

It builds, starts a server, plays the steps, and writes `target/reports/<name>*.png` and the page's console.

| Step | It does |
|---|---|
| `click` | Takes the mouse. Needed before `look` |
| `wait 2` | Seconds |
| `press KeyE`, `down KeyW`, `up KeyW` | Keys by their place on the keyboard. `Mouse0` is the left button |
| `look 300 0` | Turns the head: points to the right, points down |
| `point 900 300` | Moves a free mouse to there, in points of the page |
| `wheel -3` | Turns the wheel by three notches, where the mouse is. Less than 0 is away from the hand |
| `do buy 4` | What a button with `data-do` would say, even if the page has none. In every game `do camera at -43 2 36 to -52 2 41` looks from one point to another. For paths and more see "Film it" in `docs/guides/looks-and-sound.md` |
| `record` … `recorded trip` | Films the page with its sound, as one MP4. It lets go of the mouse, so click again after it |
| `roll`, `cut`, `title 3 Hello` | For films with cuts and words. See `cargo das film` in "Film it" |
| `bare`, `bare off` | Takes away all that the page lays over the picture |
| `size 1200 800` | Pulls the window to another size |
| `script path/to/a.js` | Runs a file in the page, such as one that plays by itself |
| `fill year=1990` | Writes into an input with that `name` or `data-keep`. For a checkbox 1 or 0 |
| `reload` | Loads the page again, as the next visit |
| `go /map` | Opens another page of the same server |
| `early` | Only as the first step: begins before the game's first picture |
| `tell look with Spot` | Asks the running game, and prints the answer |
| `away 30` | Puts another tab in front for 30 seconds, and comes back |
| `busy 4` | Watches for 4 seconds, and names the functions that took the most time |
| `shot hall` | A picture, and how bright it is. `?look=heat`, `lamps`, `bounced`, `mirrored` or `air` as the query shows where the light comes from |
| `film jump 8 0.08` | 8 pictures, 0.08 seconds apart, side by side in one file |
| `watch` … `watched run` | Follows the eye in every picture in between. Names hangs, jerks and swings of the view that no mouse asked for, jolts, a leaning head, shaking, and how soon a key did something |
| `listen` … `heard fight` | Records what the loudspeakers would get, in silence. Says how loud it is, what covers what, and what a player would complain about, and draws it |

Put quotes around `''` for what you leave out.

On one computer everything arrives at once. `net=50,40` in the query puts a line of 50 Mbit/s and 40 ms there and back before the server, to see what players see while models arrive. The numbers say how many megabytes were fetched. `reload` as the first step leaves out the shaders, which the browser then has already.

On Linux it needs Chrome and the right to use the graphics card, and says so if one is missing.

## While it runs

- `cargo das help` lists what a running game answers. `DAS_PORT` picks which one.
- The real mouse does not move the test browser. Only `look` and `point` do.
- Set things up with `tell edit`, instead of walking there: `tell edit me Spot.at=0,2,0`.
- Always read the picture. A quiet console does not mean that anything can be seen.
- Always read the console. A run fails if a thread of the page crashed, but a shader can compile in our own tests and be refused by Chrome.

## Numbers

- They count only for the machine they came from. Name it.
- Wait 3 seconds after a jump to a new spot. Ground and models are still loading before that.
- Nothing else may be building at the same time.

## Never

- Never play sound out loud, and never open a window. The command takes care of both. Do not start Chrome yourself.
- Stop only what you started.

## Judge what moves and what is steered

Single pictures and tests hide bad motion and bad controls. After a change to either:

1. Look at a whole stride: `cargo das shot model=a.model walk=4.5`, also `walk=1.5`, `walk=6.6`, `walk=3,90` (to the right), `fall=3` (how it falls over) and `walk=3,180` (back). Heels should land first, toes leave last, and nobody's knees or hips should jump. Add `pack=a.pack shape=name` to see the Blender model and not the rough one, and `arms=aim` or `arms=low` for a gun in its hands.
2. Play every body of every side with keys. `do camera with me from 3.6 1 0 to 0 0.9 0` puts the eye beside your own body, and `do camera off` ends it.
3. Put `watch` before and `watched NAME` after, and explain every PROBLEM. A death looks down by itself, and that is right. A view that turns on a wall is not.
4. Press what a player would press: one button after the other, both at once, let go in the middle, switch and switch back, near walls and at home.
5. Ask what other games of the kind do. A test that fixes an odd control in place makes it worse, so write down why it should be so.

## Judge what is heard

One sound alone says nothing about the mix. After a change to any sound, record the same few moments before and after: standing still, walking, one shot, a fight.

- Standing still should be at least 8 LUFS softer than a fight, or it covers steps and reloads. In the picture each step should stand out from the band at the bottom.
- A fight near -24 to -18 LUFS is as loud as other games.
- Guns, steps and claws need something above 2,000 Hz. If all of it is below 200 Hz, small loudspeakers play nothing.
