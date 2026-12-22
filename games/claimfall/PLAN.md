# Order of work

**Measure first, then on foot, then wheels and wings, then one faction after the other.** Each step ends with something that you can play. A step that misses its mark is not followed by the next one.

What the engine lacks is kept in [gaps](../../docs/gaps.md), section E, with a number for each. Whoever hits a new limit adds a line there on the same day, also if they found a way around it. **Each step is broken into packages of work in [BUILD](BUILD.md#7-packages-of-work).**

## Step 0: Will it hold?

Five small tests in `experiments/`, side by side with the art contest. They can change the design, so they come before any of it is built.

| Test | Pass mark | If it fails |
|---|---|---|
| **A battle outdoors.** 250 bodies on open land with hills, 48 of them connected players, 20 machines, everybody shooting. **Drawn with the finished roughneck, nipper and anvil at their full detail,** since quality comes first and this shows what the engine has to learn | Slowest 1 in 100 steps under 8 ms. 60 pictures a second on the RTX 3080 Ti, and a written number for the AMD card in this machine | Too slow to draw: engine first (B2, A6 in [gaps](../../docs/gaps.md)), then lighter models from the masters. Too slow on the server: 40 bodies in each army, not 67. The 48 players stay |
| **An order to 75 bodies,** three sizes, with walls that come and go | All walk within half a second. 2 ms at most | Squads walk as one body with places in it |
| **A tank in a fight.** Driver and gunner, 100 ms of delay, armour by side | 99 of 100 shots hit what the shooter saw. No jump when it scrapes a wall | Machines are guessed only while nobody is near |
| **Mulch** that spreads over hills and that rules can ask about | 40 bulbs, under 0.2 ms, looks grown and not painted | Rings around bulbs, without shape |
| **A map from a text:** plateau, ramp, cliff, both halves the same | The engine builds all five maps from `maps.toml`, and walks in it are within 3% of [what the script measured](MAPS-CHECKED.md) | Land from noise with ramps of rock on top |

**And to get ready:** `cargo das browser` for Chrome on Linux, the right to use the graphics card (`sudo usermod -aG render $USER`, then log in again), a store for packs outside of git, and the [art contest](ART.md#what-astra-is-here).

## Step 1: On foot

*The Outfit against the Glut, 24 against 24, most of them bots. Its ten units, their weapons and its sixteen buildings have finished models.* Grey forms are only for trying rules on the way there, and no step closes with one in it. Eleven units need nothing new from the engine, and most of them are in these two factions. The drifter is the exception: it hangs above its Nest until flyers exist. Two factions from the first day also stop us from building everything for one.

| In it | |
|---|---|
| Units | Rigger, roughneck, breaker, skipjack. Nibbler, drifter that only hangs there, matron without mulch, nipper, popper, needler |
| Buildings | Site Office, Bunkhouse, Muster Hall with its inside, Workshop, Double Shift, Fitting Shop, Pillbox, Gas Rig. Nest, Deep Nest, Wallow, Siphon, Churn, Bloat Pit, Needle Den, Lash |
| Rules | Workers that carry, both purses, supply, building, falling, winning |
| Leading | View from above, selection, queues, the four jobs, votes |
| AI | One opening each, *On foot* and *Wet feet*, Hold, Strike, Raid, Fall back, stand-ins |
| Map | Dry Quarry |

**Mark:** you play three matches with bots, one of them from above, and want a fourth. Ten matches of bots end by themselves. *If it is not fun here, tanks will not save it.*

## Step 2: Wheels and wings

*The whole Outfit.* All vehicles, ships, second forms, calls, and its 31 steps of study. The table of pairs. Four openings.

**Mark:** the Outfit against itself, 24 against 24, runs for 30 minutes at 60 pictures a second, and you can say what each vehicle is for after one evening.

## Step 3: The whole Glut

Mulch, grubs for all, burrowing, tunnels, growing into others, flyers.

**Mark:** in 100 matches each side wins between 40 and 60. Most of the units are used.

## Step 4: The Halcyon

Shields, fields, sending, blink, shades, merging, the three great ships.

**Mark:** six pairings, each between 45 and 55 in 100. All 54 units are used.

## Step 5: A whole game

The other four [maps](MAPS.md), final models and sounds, the first ten minutes, the lesson for leaders, levels of the AI, menus, a trailer from `cargo das film`.

**Mark:** the list [When it is good](DESIGN.md#when-it-is-good), except for people from outside.

## Step 6: Other people

Strangers at real distances, first a few among bots, then 48. Then a week without us touching it.

**Mark:** what `docs/gaps.md` calls "what nobody has proven" is proven.

## What the engine gets out of it

The rule says that a part needs a second game before it counts as done. This one is that second game for `combat`, `sight`, `calls`, `incidents` and `placing` from Lowlight, and for `machines`, `machine_view` and `treks` from Farreach. It asks for new parts that other games want too: a view from above, a tree of things to learn, seats, ways for groups, pilots, squads. They go into `parts/`, and Lowlight moves over to the tree and the view from above, so that nothing is there twice.

## Risks

| Risk | What we do |
|---|---|
| **Too much.** 54 units, 52 buildings, 225 models. Firestorm took volunteers [seven years](https://totemarts.games/games/firestorm/press/) | Steps that are games by themselves. After step 2 there is a game with one faction, even if nothing follows |
| It is work to look at, and only you can say if it looks right | Agents check outlines beside the pictures. You judge finished models, a few at a time |
| Too many bodies for the server or for a card of the middle | Step 0. The army is a number, not a promise |
| Two roles, one of them boring | People from above and below play the same evening, and say what bored them |
| It looks too much like the other game, or not enough | [LOOKS](LOOKS.md) says for each what one must recognise and what is ours, and both questions are asked at each verdict |
| The engine bends towards one game | `cargo das check` keeps names of games out of `crates/` and `parts/`, and a second sample has to use each new part |

## What you decide

| # | Question | We suggest |
|---|---|---|
| 1 | Our own names and looks, or closer to the other game? | **Decided 2026-12-21: our own names, and looks that one recognises.** See [LOOKS](LOOKS.md). A lawyer before the first public release |
| 2 | How large is a match? | **Decided 2026-12-21: as in Firestorm, 24 against 24** |
| 3 | Where do models and Fab files live? | **A private store**, with only their list in git |
| 4 | Is the first slice the Outfit against the Glut on foot? | **Yes** |
| 5 | May the contest with Astra begin? | **Decided 2026-12-21: yes, and with extraordinarily high fidelity.** See [the bar](ART.md#the-bar). **Way A won,** see [the result](CONTEST.md#the-result) |
| 6 | How do several GB of models reach a player? | **Open, on purpose.** Two ways named by the owner on 2026-12-21: a mode of the engine outside of the browser, with everything installed, or models that stream in when they are needed (B4 in [gaps](../../docs/gaps.md)). [The plan](../../docs/plan.md) says that a desktop version stays possible. **First we prove that we can make the models we want** |
