# Telescope Simulator audio credits

## Dark-sky score

**Cedar** and **Glass** were generated for Telescope Simulator through
[fal](https://fal.ai/) in the project's Fal Lab. Each source is a 45-second
44.1 kHz stereo WAV. Use of the generated stems is subject to the terms
of the originating Fal account and model. The supplied files do not identify
the model or include a separate redistribution licence.

Both arrangements include a quiet, slowed and filtered layer of **Wind in
the Trees** by Joseph Sardin, BigSoundBank, from `leaves.mp3`. The CC0 1.0
credit in their pack metadata applies only to that field recording.

| Packed mix | Source interval | Stem gain | Packed length | Decoded LUFS | True peak |
|---|---|---:|---:|---:|---:|
| `score_cedar` | `cedar.wav` 6–39.50 s | 0 dB | 29.50 s | −25.40 | −11.73 dBTP |
| `score_glass` | `glass.wav` 1–30.75 s | −9 dB | 25.75 s | −25.45 | −11.94 dBTP |

[The score builder](client/tools/score.rs) overlaps four seconds of each
mix with equal-power sine and cosine curves, then rotates the loop to a
zero crossing. It uses the engine's ADPCM encoder directly to preserve
the relative levels. The engine overlaps another 250 ms for playback.
[The mixer](client/src/audio.rs) applies a common playback trim and fades
Glass in at the eyepiece or camera after dark. **M** toggles the score
during play. The GoTo controller keeps M for its menu.

## Foley and environmental recordings

- The fastener and optical detents combine a short synthesized metal ring
  with Sardin's **Instamatic, winder #1** (`thread`). The shed uses his
  **Creaking metallic door** (`creak`) and **Opening and Closing Light Door**
  with Kenney's latch. These cuts come from `fx.mp3`.
- The refrigerator seal layers Kenney's soft impacts and leather sounds
  with rubberduck's glass, filtered air and Sardin's refrigerator ambience.
  The import also equalizes the grass, stone and wooden footsteps, small
  metal impacts and FunnyDude's switch recordings.
- The Dobsonian slide, Cloud-Watcher EQ5 stepper and ZKO HM5 motor layers
  are synthesized in the client. The EQ5 also uses the existing transformer
  and rattle recordings. These sounds simulate the mechanisms.

The table preserves the full [original recording credits](https://github.com/dcramer/telescope-simulator/blob/9ea996b325ed7095ad75fd3d13b00747de0c0198/docs/AUDIO_CREDITS.md),
including sources for effects reserved for later scenes. The original project cut, filtered
and mixed the recordings into MP3 files. [The import script](client/tools/audio.py) slices
selected takes, shortens ambient loops, converts to mono and packs them as ADPCM in
`client/assets/telescope.clips`. The car and train use 21 kHz audio played at the original
speed. All other recordings use 24 kHz.

**Great Horned Owl, XC450919** by Michael & Katie LaTour is the only recording under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The adapted `owl` clip
from [owl.mp3](https://github.com/dcramer/telescope-simulator/blob/9ea996b325ed7095ad75fd3d13b00747de0c0198/public/audio/owl.mp3)
remains under that licence. The import preserves the entire call and changes its format
and level. The pack stores it separately from the other sounds.

All other recordings in the table are [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
See [BigSoundBank's licence page](https://bigsoundbank.com/licenses.html) and the
individual OpenGameArt and Kenney pages below.

| Recording | Author | Source | Licence |
|---|---|---|---|
| Steps in the short grass | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/steps-in-the-short-grass-s0854.html) | CC0 1.0 |
| Step, Shoe on Stone Staircase | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/step-shoe-on-stone-staircase-s0606.html) | CC0 1.0 |
| Fast Steps on Concrete | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/fast-steps-on-concrete-s1318.html) | CC0 1.0 |
| Steps on a Wooden Floor #1 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/steps-on-a-wooden-floor-1-s1515.html) | CC0 1.0 |
| Walk on Pontoon | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/walk-on-pontoon-s1845.html) | CC0 1.0 |
| Steps (slipper on tiling) | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/steps-slipper-on-tiling-s0179.html) | CC0 1.0 |
| Feet (slipper on floor) | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/feet-slipper-on-floor-s0373.html) | CC0 1.0 |
| Impact Sounds | Kenney | [kenney.nl](https://kenney.nl/assets/impact-sounds) | CC0 1.0 |
| 100 CC0 SFX #2 | rubberduck | [opengameart.org](https://opengameart.org/content/100-cc0-sfx-2) | CC0 1.0 |
| 100 CC0 SFX | rubberduck | [opengameart.org](https://opengameart.org/content/100-cc0-sfx) | CC0 1.0 |
| Mechanical Sounds: lightclunk1 | BMacZero | [opengameart.org](https://opengameart.org/content/mechanical-sounds) | CC0 1.0 |
| Light Switch Turn On And Off SFX | FunnyDude | [opengameart.org](https://opengameart.org/content/light-switch-turn-on-and-off-sfx-0) | CC0 1.0 |
| Industrial switch #1 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/industrial-switch-1-s3061.html) | CC0 1.0 |
| Opening and Closing Light Door | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/opening-and-closing-light-door-s0377.html) | CC0 1.0 |
| 10 Book Page Flips | StarNinjas | [opengameart.org](https://opengameart.org/content/10-book-page-flips) | CC0 1.0 |
| Pencil #2 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/pencil-2-s3233.html) | CC0 1.0 |
| Pencil, signature #1 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/pencil-signature-1-s3236.html) | CC0 1.0 |
| 50 RPG sound effects | Kenney | [opengameart.org](https://opengameart.org/content/50-rpg-sound-effects) | CC0 1.0 |
| Mechanical Sounds: lightclunk2 | BMacZero | [opengameart.org](https://opengameart.org/content/mechanical-sounds) | CC0 1.0 |
| Mechanical Sounds: squeakyclick1 | BMacZero | [opengameart.org](https://opengameart.org/content/mechanical-sounds) | CC0 1.0 |
| Mechanical Sounds: squeakyclick2 | BMacZero | [opengameart.org](https://opengameart.org/content/mechanical-sounds) | CC0 1.0 |
| Instamatic, winder #1 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/instamatic-winder-1-s2817.html) | CC0 1.0 |
| Instamatic, winder #2 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/instamatic-winder-2-s2818.html) | CC0 1.0 |
| Mechanical Sounds: rattle1 | BMacZero | [opengameart.org](https://opengameart.org/content/mechanical-sounds) | CC0 1.0 |
| 100 CC0 metal and wood SFX | rubberduck | [opengameart.org](https://opengameart.org/content/100-cc0-metal-and-wood-sfx) | CC0 1.0 |
| Falling sheet steel bar #3 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/falling-sheet-steel-bar-3-s1773.html) | CC0 1.0 |
| Falling sheet steel bar #4 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/falling-sheet-steel-bar-4-s1774.html) | CC0 1.0 |
| 202 More Sound Effects | OwlishMedia | [opengameart.org](https://opengameart.org/content/202-more-sound-effects) | CC0 1.0 |
| Creaking metallic door | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/creaking-metallic-door-s0616.html) | CC0 1.0 |
| Great Horned Owl, XC450919 (cut, filtered and given distance) | Michael & Katie LaTour | [commons.wikimedia.org](https://commons.wikimedia.org/wiki/File:Bubo_virginianus_-_Great_Horned_Owl_XC450919.mp3) | CC BY-SA 4.0 |
| Old dog barking #1 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/old-dog-barking-1-s2352.html) | CC0 1.0 |
| Small dog barking | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/small-dog-barking-s0612.html) | CC0 1.0 |
| Car passing 50km/h #11 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/car-passing-50km-h-11-s2995.html) | CC0 1.0 |
| Freight train crossing | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/freight-train-crossing-s3341.html) | CC0 1.0 |
| Train Horn #2 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/train-horn-2-s2846.html) | CC0 1.0 |
| Campaign at Night #4 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/campaign-at-night-4-s1880.html) | CC0 1.0 |
| Wind in the Trees | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/forest-wind-in-the-trees-s0904.html) | CC0 1.0 |
| Wind and tree squeaks | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/wind-and-tree-squeaks-s1051.html) | CC0 1.0 |
| Fridge | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/fridge-s1157.html) | CC0 1.0 |
| Neon or transformer #1 | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/neon-or-transformer-1-s2118.html) | CC0 1.0 |
| Sound Atmosphere in a House | Joseph Sardin, BigSoundBank | [bigsoundbank.com](https://bigsoundbank.com/sound-atmosphere-in-a-house-s2458.html) | CC0 1.0 |
