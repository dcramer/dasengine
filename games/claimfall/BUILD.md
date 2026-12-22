# What has to be built

Everything between this design and the finished game: data, components, crates, parts, client, tools, tests, and 82 packages of work with what each one needs. Six more, J1 to J6, are in [the comedy](JOKES.md#how-it-is-built). Written 2026-12-21, from the design and from reading the engine's code. No sizes in days: nobody has built any of it, so we would be guessing.

| | |
|---|---|
| [1. Files of data](#1-files-of-data) | One place for each number |
| [2. Crates](#2-crates) | What lies where, below 6,000 lines each |
| [3. Components](#3-components) | What exists in the world, and who may know it |
| [4. A tick](#4-a-tick) | In which order, and what it may cost |
| [5. What the browser guesses](#5-what-the-browser-guesses) | |
| [6. New parts of the engine](#6-new-parts-of-the-engine) | What other games get out of it |
| [7. Packages of work](#7-packages-of-work) | The list to work through |
| [8. Models, pictures, sounds](#8-models-pictures-sounds) | Counted |
| [9. Tests](#9-tests) | What proves that it works |
| [10. Where each rule ends up](#10-where-each-rule-ends-up) | So that nothing is forgotten |

## 1. Files of data

The game reads the same files as the scripts. A price stands in one place.

| File | Holds | Who reads it |
|---|---|---|
| `numbers.toml` | 54 units, and 3 second forms | Rules, AI, client (prices, texts), script |
| `buildings.toml` | 52 buildings | The same |
| `studies.toml` | 58 studies with 88 steps | The same. **The effect is a sentence today.** Package D3 turns each into `change = { who, what, by }` with the sentence made from it |
| `abilities.toml` | 104 abilities and calls | The same. Each has a function in code with the same name. A test fails if one of both is missing |
| `rules.toml` | What holds for the whole game | Rules, AI, script |
| `openings.toml` | 12 openings of the AI, and 2 for step 1 | AI, script |
| `maps.toml` | 5 maps | The map builder, AI (names, claims, ways), script |
| `pairs.toml` | Who beats whom, made by matches in the engine | AI, *"what beats it"* in the client. Not there yet |
| `bodies/*.body` | For each unit: model, sizes for hits, where weapons sit, steps, sounds, how it dies | Client, and the server for sizes. Not there yet, gap E13 |
| `halls/*.hall` | For each of the 10 halls: inside, gate, counter, works, second way in | Rules, client. Not there yet |
| `minds/*.rules` | How each unit's mind differs | `das_behaviours`. Not there yet |
| `words/en.toml` | All text on screens and of voices | Client. Not there yet |

All of them reload while a match runs, except `maps.toml`, which needs a new match.

## 2. Crates

A rules crate stays below 6,000 lines, so that an edit is live in 3 seconds. Lowlight has 15,000 lines in all for two sides and one map, so this game needs more crates, not larger ones.

| Crate | Holds |
|---|---|
| `shared` | Components, input, reading the data, what the browser guesses (moving, aiming, own weapon) |
| `bases` | Placing, growing, mending, falling, fields, mulch, halls from inside, charges |
| `money` | Workers, claims, treasury, pay, supply, queues, grubs, studies |
| `fights` | Harm, weapons, states such as held or jammed, shields, energy |
| `abilities` | One function for each entry of `abilities.toml` |
| `crews` | Seats, vehicles, ships, second forms, growing, merging |
| `leaders` | Orders, tasks, votes, bands |
| `minds` | AI leader, squads, units, stand-ins |
| `server` | Puts them together: match, joining, leaving, `may_know` |
| `client` | Bodies, buildings, effects |
| `client_above` | The view from above |
| `client_screens` | HUD, tree, shop, board, lessons |

They know each other only downwards in this list, never sideways, except through components.

## 3. Components

The word is what the engine calls it: *none* is for the server only, `nearby`, `owner`, `predicted`. **"Our side"** is not a word that the engine has. It needs one, see gap E17 and package N1: `may_know` decides about whole things, and here one side may know a component of a thing that both sides see.

### Bodies

| Component | Fields | Who may know |
|---|---|---|
| `Side` | number | `nearby` |
| `Kind` | which unit, form | `nearby` |
| `Health` | health, most | `nearby`. Exact numbers only to our side, the enemy gets quarters |
| `Shield` | shield, most, tick of the last hit | `nearby`, the same |
| `Energy` | energy | Our side |
| `Armour` | base, from studies, softened until | None. The client works it out from studies that it may know |
| `Weapon` | which, loaded, next shot at | `predicted` |
| `Waits` | for up to 4 abilities: ready at | `owner` |
| `State` | slowed by, held, frozen, lifted, jammed, borrowed until, free from until | `nearby` |
| `Hidden` | kind, since, shown until | None. The thing is `KeptSecret` for the others |
| `Shimmer` | a place that is off by half a metre | A thing of its own, only for enemies within 5 m |
| `Copy` | of whom, until | Our side |
| `Changing` | into what, ready at | `nearby` |
| `Order` | row of up to 8, squad | None. To the leader as a list |
| `Bandmate` | of whom | Our side |
| `Loaded` | who is inside | Our side. The enemy sees nothing |
| `Carries` | ore, vapour, a charge | `nearby` |
| `Mind` | what it wants, whom it remembers, seed | None |
| `Report` | harm given by whom, for pay | None |
| `Bought` | by whom, what was paid, locked until. Not on free bodies | Our side |
| `Seats` | up to 4: who sits there, person or bot | `nearby` |
| `Clip` | shots left, loaded at | `predicted` |
| `Area` | storm, cloud, dome, wall of force, trap, circle, ring of bile: kind, reach, until, whose, health | `nearby`. Traps are `KeptSecret` for the others |
| `Flight` | shell, bile, missile, ball: from, to, lands at, whose, who stood there when it was fired | `nearby` |
| `Light` | from whom, on what, since | `nearby` |
| `Summoned` | turret, seedling, drip, swift: whose, until | `nearby` |

### Buildings and land

| Component | Fields | Who may know |
|---|---|---|
| `Building` | kind, part that is done, burning, dark, falling since | `nearby` |
| `Works` | charges: whose, when. Its health is the hall's | `nearby`, inside only |
| `Lost` | harm to a hall in this second, so that it stays under its most | None |
| `Queue` | five places: what, ready at | Our side |
| `Benches` | four: what, for whom, ready at | Our side |
| `Post` | whose, taken since | `Everywhere` |
| `Study` | what, ready at, waiting | Our side |
| `Rally` | place | Our side |
| `Grubs` | how many, next at | `nearby` as a picture, exact for our side |
| `AddOn` | of which hall | `nearby` |
| `Field` | reach | `nearby` |
| `Mulch` | cells of 1 m, how far grown, as a list component | `nearby` |
| `Claim` | ore, vapour, whose | `nearby`. Amount to whoever holds it |
| `Vein`, `Vent` | left, worker at it | `nearby` |
| `Rock` | health, open | `Everywhere` |
| `Ruin`, `Scrap`, `Load` | until, worth | `nearby` |
| `LastSeen` | building, place, when | Our side, for the map |

### Sides, people, the match

| Component | Fields | Who may know |
|---|---|---|
| `Treasury` | ore, vapour, held back | Our side |
| `Supply` | used, room | Our side |
| `Known` | studies, as bits, with levels | Our side. The enemy after seeing the building that learns it |
| `Spent` | list: what, who, when | Our side |
| `Wish` | person, what | Our side |
| `Task` | what, where, pay, until, who | Our side |
| `Vote` | about what, yes, no, until | Our side |
| `Player` | body, name, place to come back, leads | `Everywhere`: name and side. The rest our side |
| `Purse` | pay | `owner`, and the leader |
| `Belief` | what the AI thinks the enemy has | None. `world.note` shows it to whoever tests |
| `Match` | state, tick of the last call, seed | `Everywhere` |

## 4. A tick

30 a second. 8 ms at most for the slowest 1 in 100, with 250 bodies, 48 of them people, 40 buildings, outdoors. That is the plan for it, not a measurement.

| # | Step | At most |
|---|---|---|
| 1 | Keys and orders come in | 0.2 ms |
| 2 | Minds: 134 bodies, up to 47 stand-ins, leaders, squads, ways | 2.0 |
| 3 | Moving, vehicles, ships, being thrown | 1.6 |
| 4 | Fields, mulch | 0.2 |
| 5 | Seeing: the sides, and 48 pairs of own eyes | 1.0 |
| 6 | Shooting and flights, then queues, studies and buildings that are ready | 0.4 |
| 7 | Harm, states, dying, workers, money | 0.7 |
| 8 | Match, tasks, votes, pay | 0.1 |
| 9 | Telling 48 browsers | 1.2 |
| | Room for what we forgot | 0.6 |

Sent to each player: 600 kbit/s on average, 1,200 in the largest fight.

## 5. What the browser guesses

| It guesses | It waits for the server |
|---|---|
| Walking, running, jumping, jets, climbing | Harm, health, dying |
| Driving and flying one's own machine, the turret | What stops others |
| One's own shot leaves the gun | Whether it hit |
| Blink, Lunge, shadow step: the jump itself | If it was not allowed, one is put back, with a sound |
| Digging in, standing up, planting: that it begins | When it is done |
| Placing a building: the ghost is green | Whether it stands |
| Being held, jammed, thrown: nothing. It comes from the server | |

Moving another's machine as a passenger is not guessed, only smoothed.

## 6. New parts of the engine

By the rule of this repository a part counts as done when a second game uses it. Lowlight and Farreach are that second game.

| Part | What it does | Closes | Also for |
|---|---|---|---|
| `vehicles` | Wheels, tracks, hovering, turret, seats, guessed at contact, armour by side | E1, E4 | Farreach |
| `pilots` | Flyers steered by the AI, on hills and around each other | E6 | Farreach's ships |
| `walkers` | Large legged bodies that are solid | E8 | Gallery, Valley |
| `flows` | One field of ways for a group, three widths, changes when walls come and go | E2 | Lowlight's brood |
| `drawn_land` | Land from a text such as `maps.toml`: steps, ramps, cliffs, tunnels, two halves | E3 | Valley |
| `above` | View from above on real land, choosing, groups, rows of orders | E7 | Lowlight |
| `states` | Hidden, held, slowed, shields, energy, second form, loaded | E11 | Lowlight's cocoon |
| `spreads` | A surface that grows, and that rules can ask about | E10 | Lowlight's nest, fire |
| `trees` | Things to build and learn with conditions, several at once, queues | E12 | Lowlight |
| `squads` | Plays, orders, places in a group, sums before a fight | E14 | Lowlight |
| `sight`, more of it | Reach for each kind, high ground, detectors, grass, last seen | E9 | Lowlight |
| `combat`, more of it | Classes, armour, splash with a falling edge, hits on machines, homing | E1 | Lowlight |
| `net`, more of it | A component for one side only | E17 | Every game with sides |

## 7. Packages of work

Each one can be done by one agent, ends with a test, and leaves the game running. *After* says what has to be there first. The steps are those of the [plan](PLAN.md).

### Step 0: will it hold, and tools

| # | Package | After | Done when |
|---|---|---|---|
| 0.1 | Test: battle outdoors with 250 bodies, 48 connections, 20 machines, 36 things that hang in the air, and 48 pairs of own eyes against 125 enemies | - | The numbers stand in `experiments/`, and the size of the army is decided |
| 0.2 | Test: an order to 75 bodies on hills | - | All walk in 0.5 s, 2 ms |
| 0.3 | Test: tank with driver and gunner at 100 ms | - | 99 of 100 hits are what the shooter saw |
| 0.4 | Test: mulch from 40 bulbs | - | 0.2 ms |
| 0.5 | `cargo das browser` and `film` on Linux (E16) | - | The same script plays a match on both |
| 0.6 | A store for packs outside of git (E15) | - | A clone without packs starts, and says what is missing |
| 0.7 | The contest for models. **Way A won, 2026-12-21.** Left: its three models, remade after [LOOKS](LOOKS.md) | - | The owner has chosen the way, and says yes to the three |
| 0.8 | `drawn_land` reads `maps.toml` (E3) | - | Walks in the engine are within 3% of `MAPS-CHECKED.md`, for all five |

### Data and network

| # | Package | After | Done when |
|---|---|---|---|
| D1 | Read all `.toml` files, reload them, errors with file and line | - | A wrong name in any file is told in words, and the match goes on with the old one |
| D2 | `numbers.py` and the engine use the same sum for harm | D1 | 200 hits out of a list are equal in both |
| D3 | Studies as data: who, what, by how much | D1 | No study has a line of its own in the code, except those that open an ability |
| D4 | One text and one model make a new unit (E13) | D1 | An agent adds a 55th unit without touching code |
| N1 | Components for one side only (E17) | - | A test with two browsers: the enemy's world does not have it |
| N2 | What a tick may send, when 48 people see 200 bodies | 0.1 | 1,200 kbit/s at most |

### Step 1: on foot

| # | Package | After | Done when |
|---|---|---|---|
| 1.1 | Match: gathering, playing, last call, after | D1 | 1,000 empty matches end as in RULES 1 |
| 1.2 | Sides, filling with bots, joining, leaving, rejoining | 1.1 | Each row of RULES 18 is a test |
| 1.3 | Walking, running, crouching, climbing, falling | 0.8 | All of RULES 12 on Dry Quarry |
| 1.4 | Harm, classes, armour, splash | D2 | Order of the sum as in RULES 9 |
| 1.5 | Weapons of 10 units, with loading and spread | 1.4 | Seconds until dead as in NUMBERS, within 5% |
| 1.6 | `states`: shields, slowed, held | 1.4 | RULES 10 and 12, and no body stopped twice in a row |
| 1.7 | Workers and claims | 0.8, D1 | 300 ore a minute from a full claim, within 3% |
| 1.8 | Treasury, pay, purses, scrap | 1.7 | Each kind of pay is a test. No match makes money from nothing |
| 1.9 | Supply and queues, grubs | 1.7 | RULES 4 and 7, also when a hall falls |
| 1.10 | Placing, growing, mending, burning, falling. Until 3.1 a circle of 40 m around each Nest counts as mulch | 1.7 | All reasons for red. No match in which a side has shut itself in |
| 1.11 | Four halls from inside, charges, the most a hall may lose | 1.10 | Three people with a charge each bring down a Muster Hall that nobody defends. 24 at a wall need 40 s |
| 1.12 | `trees`: what is open, studies, wishes | D3, 1.9 | Lowlight uses it too. TREE.md comes out of the data |
| 1.13 | Coming back, buying, benches, taking over a bot | 1.9 | RULES 2. Nobody can turn a free body into money or supply, and nobody gets to the front without the way |
| 1.14 | Seeing: own eyes, and what the side knows by reach, height and grass (E9) | 0.8 | 250 bodies in 1 ms. Two worlds that differ in something unseen send the same. Nobody pops up in plain view at 150 ms |
| 1.15 | `above`: view, choosing, orders, groups (E7) | 0.2 | Lowlight uses it too |
| 1.16 | Leading: jobs, tasks, votes, bands | 1.15 | RULES 16 |
| 1.17 | `flows` (E2) | 0.2 | An order to 75 bodies |
| 1.18 | Minds of 10 units | 1.5 | None stands about for more than 3% of its time |
| 1.19 | `squads`: Hold, Strike, Raid, Fall back (E14) | 1.17 | Lowlight uses it too |
| 1.20 | AI leader: workers, buildings, one opening each | 1.12 | Openings within 15% of the times in NUMBERS |
| 1.21 | Stand-ins for players | 1.13, 1.18 | One person and 47 bots play a match to its end |
| 1.22 | Screens on foot, shop, tree, coming back | 1.12, 1.13 | Somebody who has never played buys a body without asking |
| 1.23 | Alarms, marks, calls | 1.22 | The table of alarms |
| 1.24 | 10 bodies, 16 buildings, with finished models | 0.7 | The owner says yes to each |
| 1.25 | Dry Quarry, passes 2 to 5 | 0.8 | No line above 180 m, no way without cover |
| 1.26 | What a match writes down, and playing it again | 1.1 | The same seed gives the same end, on another machine as well |

### Step 2: wheels and wings, the Outfit

| # | Package | After | Done when |
|---|---|---|---|
| 2.1 | `vehicles`: wheels and tracks, turret, seats (E4) | 0.3 | Scraping a wall does not make it jump |
| 2.2 | Hits on vehicles, by side, wound back (E1) | 2.1 | 99 of 100 |
| 2.3 | Scorcher, Stoker, Lasso, Anvil, clause | 2.2 | Each does what UNITS says |
| 2.4 | The planted Anvil: map from above, flight, circles | 2.3 | Cannot hit what the side does not see |
| 2.5 | Overtime: a solid walker with two people (E8) | 2.1 | One can stand between its legs |
| 2.6 | Flying by people: ships, landing, passengers | 2.1 | RULES 13 |
| 2.7 | `pilots` (E6) | 2.6 | 40 flyers in 0.4 ms, none into a hill in 100 matches |
| 2.8 | Turncoat, Medlift, picket, tinker, Nightshift | 2.7 | As in UNITS |
| 2.9 | Hidden bodies, detectors, shimmer (E11) | 1.14 | The enemy's browser knows nothing. A test looks for it |
| 2.10 | Chairman: ship with four seats | 2.6 | Four people and 3 bots, each seat is fun by itself |
| 2.11 | Halls that fly, add-ons, calls, drop pods, Final Notice | 1.11 | RULES 5 and 17 |
| 2.12 | 31 steps of study, three more openings, Drop, Siege, Break in | 1.19 | Each opening wins at least 3 in 10 against each other |
| 2.13 | Table of pairs from fights in the engine | 2.8 | Made again in a night, `pairs.toml` |

### Step 3: the Glut

| # | Package | After | Done when |
|---|---|---|---|
| 3.1 | `spreads`: mulch (E10) | 0.4 | Rules can ask, and it looks grown |
| 3.2 | Matrons, bulbs, grubs for all | 3.1 | RULES 7 |
| 3.3 | Burrowing, moving below, underbite | 2.9 | RULES 14 |
| 3.4 | Growing into others, cocoons, becoming a building | 1.10 | RULES 14 |
| 3.5 | Gullet and Mouths | 2.6 | 20 bodies through in 10 s |
| 3.6 | Lobber, sower, meddler: bile, seedlings, borrowed mind | 1.6 | A person whose body is borrowed keeps his screen |
| 3.7 | Skimmer, clinger, downpour, yanker | 2.7 | As in UNITS |
| 3.8 | Old Hunger | 2.5 | |
| 3.9 | 30 steps, three more openings, plays | 2.12 | 40 to 60 in 100 against the Outfit |

### Step 4: the Halcyon

| # | Package | After | Done when |
|---|---|---|---|
| 4.1 | Fields, dark buildings, candles | 1.10 | RULES 15 |
| 4.2 | Open Thresholds, sending, lanterns | 4.1 | Whoever is arriving when the field breaks is paid back |
| 4.3 | Duelist, strider, echo: parry, Lunge, Blink, shade | 1.6 | Blink at 150 ms of delay without being put back, 19 of 20 times |
| 4.4 | Canopy: dome, walls of force, false friends | 1.6 | Ways go round a wall of force within 0.5 s |
| 4.5 | Cantor, Unseen, merging into a Confluence | 2.9 | Two people, one leaves: RULES 14 |
| 4.6 | Bulwark, Pilgrim, Bellringer | 2.5 | Pilgrims climb every cliff of all five maps |
| 4.7 | Kite, Lens, Augur, longbow | 2.7 | |
| 4.8 | Cathedral with swifts, Paragon | 2.10 | 16 swifts count among what comes and goes |
| 4.9 | 27 steps, four openings | 2.12 | Six pairings, 45 to 55 in 100 |

### Step 5: a whole game

| # | Package | After | Done when |
|---|---|---|---|
| 5.1 | Four more maps, passes 2 to 6 | 1.25 | Every pairing on every map between 42 and 58 |
| 5.2 | The first ten minutes, lesson for leaders, a place to try | 1.22 | Four of five new people finish it alone |
| 5.3 | Levels of bots | 4.9 | Each wins 80 in 100 against the one below |
| 5.4 | Sound, voices, music | 2.10 | The owner has listened to each |
| 5.5 | Settings, help for eyes and ears, languages | 1.22 | A match can be played without sound, and without telling red from green |
| 5.6 | Quality levels, distance, loading in the background | N2 | 60 pictures on an RTX 3060, first step after 20 s |
| 5.7 | After the match, watching, trailer | 1.26 | |
| J1 to J6 | [The comedy](JOKES.md#how-it-is-built). J1 and J2 come right after 1.22, so that every evening with people tests the jokes too | 1.22 | Two kinds of people laugh: who knows the old games, and who does not |

### Step 6: other people

| # | Package | After | Done when |
|---|---|---|---|
| 6.1 | Meeting: worlds, friends by a link, about as good | 1.2 | 48 people find a match |
| 6.2 | Cheating: too many orders, impossible aim, asking for the unseen | 1.14 | A browser that lies gains nothing in 20 tried ways |
| 6.3 | Silence, words, reports, votes against people | 5.5 | |
| 6.4 | A week without us touching it | all | `docs/gaps.md`, "what nobody has proven" |

**What can go side by side.** After step 0: data and network, land (0.8, 1.25), fighting (1.4 to 1.6), money and bases (1.7 to 1.12), above and squads (1.15 to 1.19), models (1.24). They meet at 1.20 and 1.21. On this machine only one of them may build or test at a time.

## 8. Models, pictures, sounds

| | Number | From |
|---|---|---|
| Bodies, and second forms | 54 and 6 | [ART](ART.md) |
| Buildings, each standing, growing, burning, as a ruin | 52 | The last three from one model with cuts |
| Insides of halls | 10 | |
| Props for five maps | 60 | |
| Small things: loads, charges, pods, weapons in the hand | 48 | |
| Pictures of cards | 54 + 52 + 58 + 104 | Bodies and buildings from their models, by script. Studies and abilities drawn, 162 |
| Effects | about 120 | Each ability before, during and after |
| Sounds | [SCREENS](SCREENS.md#sound) | |

## 9. Tests

| Kind | What | When |
|---|---|---|
| **Files** | `numbers.py`, `maps.py`: half a second and five | With each change |
| **Each sentence with a number in RULES** | One test, named after its chapter | With its package |
| **Each ability** | Does what it says, its answer works, costs what it costs, at 0 and 150 ms | With its package |
| **Planted faults** | At least one for each crate, as everywhere here | With its package |
| **Same input, same result** | A match of 5 minutes, twice, also on another machine | Each night |
| **Secrets** | Two worlds that differ in one hidden thing send the same bytes to the enemy | With 1.14, 2.9, 4.5 |
| **Money** | What came in is what is there and what was spent. Bots try 30 ways of making money out of nothing | In each match of bots |
| **Nobody is stuck** | No body tries to walk for 10 s without moving | In each match of bots |
| **Matches** | 100 for each pairing. Length, chance, use of units | Each night from 2.13 on |
| **Speed** | The tick, the pictures, the line | On a quiet machine, before each step ends |
| **Pictures** | Outline of each unit at 40 and 120 m, side by side | With each model |
| **People** | Six questions after each evening | Each week from 1.21 on |

**Where they run:** full matches without pictures should take less than a minute each, so that 600 fit into a night on 8 cores. That is a guess. 1.26 measures it.

## 10. Where each rule ends up

| RULES | Crate | Packages |
|---|---|---|
| 1 A match | `server` | 1.1 |
| 2 Coming back, buying | `money`, `client_screens` | 1.13, 1.22 |
| 3 Money | `money` | 1.7, 1.8 |
| 4 Supply | `money` | 1.9 |
| 5 Buildings | `bases` | 1.10, 2.11, 4.1 |
| 6 Halls from inside | `bases` | 1.11 |
| 7 Making bodies | `money` | 1.9, 3.2, 4.2 |
| 8 Studies | `money`, `trees` | 1.12, D3 |
| 9 Harm | `fights`, `combat` | 1.4, 2.2 |
| 10 Shields, healing, energy | `fights`, `states` | 1.6 |
| 11 Seeing, hiding | `server`, `sight`, `states` | 1.14, 2.9 |
| 12 Moving | `shared`, `movement` | 1.3, 1.6 |
| 13 Vehicles, ships | `crews`, `vehicles`, `pilots` | 2.1 to 2.10 |
| 14 Bodies that change | `crews` | 3.3, 3.4, 4.5 |
| 15 Ground | `bases`, `spreads` | 3.1, 4.1 |
| 16 Leading | `leaders`, `above` | 1.15, 1.16 |
| 17 Large weapons | `abilities` | 2.10, 2.11, 4.8 |
| 18 People who leave | `server` | 1.2, 6.3 |
| 19 Two rules meet | All | One test for each row |
