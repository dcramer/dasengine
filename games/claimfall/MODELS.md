# All models, in order

111 models: 54 units, 52 buildings and 5 second forms that are another shape. What each looks like is in [LOOKS](LOOKS.md), how they fit together in [STYLE](STYLE.md), how one is made in [ART](ART.md).

- **All three races go on side by side,** each in a thread of its own that remembers its models.
- **The set that decides comes first,** and the owner judges it. The groups after it can still change places.
- Inside a group, what a match needs first comes first. [The order of the game](PLAN.md) stays: rules begin with the Outfit and the Glut on foot.
- **Later:** what one sees of oneself in first person (21), insides of halls (11), eggs, pods, swifts and shells (15), dug-in and other small second forms, wrecks, and the first map (about 60).

## The Outfit: 38

| Group | Models |
|---|---|
| **The set that decides** | Roughneck, Anvil, Anvil planted, Breaker, Medlift, Muster Hall |
| **The first base** | Site Office, Rigger, Bunkhouse, Gas Rig, Pillbox, Workshop, Double Shift, Fitting Shop |
| **People and small things** | Skipjack, Auditor, Clause, Loaner, Flak Post, Listening Mast |
| **Wheels and legs** | Scorcher, Stoker, Lasso, Motor Works, Proving Shop, Overtime |
| **In the air** | Turncoat, Turncoat walking, Nightshift, Tinker, Picket, Picket spread, Lift Pad |
| **The last word** | Uplink Office, Fortified Office, Audit Bureau, Reactor Hall, Chairman |

## The Glut: 37

| Group | Models |
|---|---|
| **The set that decides** | Nipper, Needler, Old Hunger, Skimmer, Nest |
| **The first base** | Nibbler, Drifter, Matron, Popper, Wallow, Siphon, Churn, Bloat Pit, Needle Den, Lash, Mulch Bulb |
| **What crawls** | Gritback, Lobber, Underbite, Underbite dug in, Sower, Meddler, Grit Den, Undercroft, Meddling Pit, Puffer |
| **What flies** | Clinger, Downpour, Yanker, Gawker, Roost, High Roost |
| **The last word** | Deep Nest, Great Nest, Gullet, Mouth, Hunger Pit |

## The Halcyon: 36

| Group | Models |
|---|---|
| **The set that decides** | Duelist, Strider, Bulwark, Kite, Threshold |
| **The first base** | Sanctum, Spindle, Votive, Still, Open Threshold, Scriptorium, Reliquary, Vigil, Font |
| **Those who walk** | Canopy, Echo, Cantor, Unseen, Confluence, Conclave, Choir, Blind Chapel |
| **Machines** | Pilgrim, Bellringer, Witness, Lantern, Lantern open, Foundry, Pattern Loft |
| **In the air** | Lens, Augur, Longbow, Sky Arch, High Observatory |
| **The last word** | Cathedral, Paragon |

## How a group goes

The owner accepted the look of all three races on 2026-12-22. From here a race is made in portions of about four models, in the order of its groups.

1. **Design first.** Its line in [LOOKS](LOOKS.md), pictures of the real things it is made from, its size in `buildings.toml` or its size and speed in `UNITS.md` and `numbers.toml`, and the lessons in [STYLE](STYLE.md).
2. **Outline in the engine,** beside the last accepted models of its race and a roughneck. It goes on when it is known small and black.
3. **Full detail, two rounds or more.** Things as large as a hall three or more. A small thing may be quick, but not simple.
4. **Movements.** Whoever walks: `idle`, a slow walk, a run at its `speed`, its attack or work, and `fall`. Flyers: hover, flight, attack, fall. Buildings: whatever they do all day, and their gate if they have one. No edge gets longer than twice its length at rest, and somebody looks at the films from the side, behind and above.
5. **Halls one can enter** follow [the rules for halls](RULES.md#6-halls-from-inside): rooms, a gate, a second way in, works, and a coarse shape for walking and shooting, named `NAME-solid`.
6. **Skins are scarcer than triangles.** The engine has room for 3,008 small pictures and 192 full ones, and the first fifteen wear about 570. Use the finishes that the race has already, unchanged to the last byte, wherever they look as good from half a metre. New pictures are for faces, weapons and what only this model has. Say how many are new.
7. **The seven checks** of STYLE, one picture of the portion side by side, whether each is [far enough](LOOKS.md#far-enough), and a line on each fault that is left.

A portion comes back to the thread that leads, which sends models back or takes them over. The owner sees each group when it is whole.

## Where we are

| Model | State | Since |
|---|---|---|
| Roughneck, Breaker, Anvil, Anvil planted, Medlift, Muster Hall | Accepted. The Medlift's windscreen waits for glass in the engine | 2026-12-22 |
| Nipper, Needler, Old Hunger, Skimmer, Nest | Accepted | 2026-12-22 |
| Duelist, Strider, Bulwark, Kite, Threshold | Accepted | 2026-12-22 |
| Open Threshold | Finished as the state `open` of the Threshold, waits for the owner | 2026-12-22 |
| Rigger, Site Office, Gas Rig, Nibbler, Drifter, Matron, Popper, Votive, Still | Finished, wait for the owner. Small faults are below | 2026-12-22 |
| Bunkhouse, Sanctum, Spindle | Finished once, go back: see below | 2026-12-22 |
| **The trials: Roughneck 2, Needler 2, Duelist 2, Spindle 2** | Accepted. They replace the first four | 2026-12-22 |
| **Left behind: Roughneck 3, Nipper 2, Duelist 3** | Accepted by the owner, with more wear, which they have now. The Roughneck gets one more round on his paint | 2026-12-22 |
| Rigger, Breaker, Bunkhouse, Site Office, Nibbler, Popper, Matron, Nest, Votive, Strider, Spindle, Sanctum | Stopped: the theme is now [Rejects and has-beens](REJECTS.md), and one model in its style comes first. Begun work is kept | 2026-12-22 |
| bucket, pantomime, tubes | Put aside unfinished with their theme | 2026-12-22 |

**On 2026-12-22 the owner asked for more variety, and more detail for the Halcyon.** [LOOKS](LOOKS.md#far-enough) and [STYLE](STYLE.md#the-halcyon-again) say what that means. Before anything else is made or redone, four trials show it: **Roughneck, Needler, Duelist and Spindle**, each beside the one from before. **The owner chose the new ones,** and [Patched](PATCHED.md) as the theme. That page says for each finished model whether it stays (4), is rebuilt (10) or is made anew (15, counting second forms). The owner then did not accept that page. [No budget](NO-BUDGET.md) after it was not accepted either. The theme is now [Left behind](LEFT-BEHIND.md). Its first three, Roughneck, Nipper and Duelist, come before anything else. The faults below still count for what is rebuilt:

| Model | What has to change |
|---|---|
| Bunkhouse | A plain box. It needs the low, sloped body on a broad foot plate, and the round fans standing up on the roof |
| Sanctum | The roof is one large smooth tent. It needs heavy stepped plates that overlap, and the claws have to grip the body |
| Spindle | Too slim. A wider crystal, and fewer, broader petals that hold it like a cup |
| Site Office | Lighter steel, and lamps that are really lit at the ramp |
| Drifter | The sacs look like a pumpkin. Darker, towards aubergine and wet, with the light from within |
| Gas Rig, Still | Vapour is no part of a model: it looks like ice. Take it out and mark the place for the engine's smoke |

Then the rest of the first base: Pillbox, Workshop, Double Shift, Fitting Shop. Siphon, Wallow, Churn, Bloat Pit, Needle Den, Lash, Mulch Bulb. Scriptorium, Reliquary, Vigil, Font.

No line means not begun. *Accepted* is a word only the owner writes.

## What the finished ones weigh

At the finest level, before anything is made lighter. Twelve of them were measured in a battle of 270, see `experiments/claimfall-battle`: 60 pictures a second at 2560 by 1440 on a Radeon 8060S, outside the browser and on bare ground.

| Model | Triangles | Skins of 1024 | Pack | What its maker still finds wrong |
|---|---|---|---|---|
| Roughneck | 879,000, and 154,000 for the rifle | 24 and 9 | 42 MB | Run and sprint look alike, he falls too stiffly, a stiff face, boot scratches too straight, primer takes a little of the side's colour |
| Nipper | 474,000 | 45 | 80 MB | Shoulder round and glossy, both hooks lie over each other from the side |
| Duelist | 515,000 | 22 | 30 MB | Fingers a little round |
| Anvil | 976,000 in each form | 29, shared by both | 87 MB for both | Mud stiff, tracks do not run and springs do not work yet |
| Needler | 554,000 | 44 | 81 MB | Scales on the ground soft, hood cloudy, quill tips in bunches |
| Strider | 653,000 | 13 | 20 MB | Plume too regular, its largest fields softer than the others |
| Breaker | 982,000 | 40 | 42 MB | The shoulder hides the helmet from the side, vents at the back shallow |
| Old Hunger | 994,000 | 156 | 238 MB | Belly and upper legs soft up close. With shared skins it needs 37, and hide and ivory look worse |
| Bulwark | 935,000 | 13 | 14 MB | Grille hidden from the side, stone streaky up close |
| Medlift | 975,000 | 36 | 30 MB | The windscreen has holes in place of glass, some wear repeats |
| Muster Hall | 973,000 | 38 | 37 MB | Air intakes at the front too large, floor soft up close |
| Skimmer | 643,000 | 32 | 74 MB | Arms softer than the face, no light through the wing |
| Kite | 940,000 | 15 | 18 MB | Yellow as the side's colour comes close to the gold frames |
| Nest | 965,000 | 34 | 64 MB | The side's colour covers an eighth from above and not a fifth, some teeth touch when it bites, the young in the eggs look alike |
| Rigger | 677,000 | 23, one of them new | 18 MB | The visor's reflection stands still, the fall ends stiffly |
| Site Office | 958,000 | 24, none new | 32 MB | Floors too clean, windows flat |
| Bunkhouse | 631,000 | 23, none new | 17 MB | A plain outline |
| Gas Rig | 850,000 | 26, none new | 22 MB | Vapour like ice |
| Nibbler | 384,000 | 15, 3 new | 27 MB | Claws can overlap while it folds |
| Drifter | 597,000 | 15, 4 new | 29 MB | The same supper in both sacs |
| Matron | 919,000 | 18, 2 new | 35 MB | Arms overlap from the side |
| Popper | 530,000 | 14, 2 new | 25 MB | Some bubbles look like pits, pieces sink into the ground when it bursts |
| Votive | 578,000 | 17, none new | 17 MB | Its ray does not follow the ground |
| Sanctum | 998,000 | 17, none new | 34 MB | Roof and crystal soft up close |
| Spindle | 463,000 | 14, 2 new | 15 MB | Cracks in the crystal have no depth |
| Still | 958,000 | 13, none new | 22 MB | Vapour like ice, glasses not clear |
| Roughneck 2 | 868,000 | 28, 5 new | 27 MB | Quilt too regular, stiff in the shoulders |
| Needler 2 | 968,000 | 13, none new | 33 MB | Ribs and vessels too regular, one sees no reloading from above |
| Duelist 2 | 988,000 | 16, all new: the kit of the race | 27 MB | The side's colour is 17% from above, falls a little stiffly |
| Spindle 2 | 975,000 | 13, 2 new | 22 MB | The side's colour is 15% from above, strings vanish from the edge |
| Roughneck 3 | 990,000 | 38, 10 new | 37 MB | Paint chips look stuck on, the pump and the rear greaves look too new |
| Nipper 2 | 823,000 | 41 | 79 MB | Coils of wire too regular, the notch in the fin is angular up close |
| Duelist 3 | 962,000 | 25, 6 new | 38 MB | Darning thread heavy up close, the hand passes through the curtain a little in idle |
| Threshold | 983,000 | 19 | 34 MB | Some large walls soft up close, a little less of the side's colour than planned |
