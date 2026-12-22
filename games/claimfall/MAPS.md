# The maps

Five maps, drawn and measured before anybody builds one. Written 2026-12-21. The layouts are texts in `maps.toml`. A script turns each by half for the other side, measures it and draws it: `python3 -I games/claimfall/maps.py`. All measurements are in [MAPS-CHECKED](MAPS-CHECKED.md).

**They learn from the 1v1 maps of the reference: how a base sits on its hill, how one claim leads to the next, what opens late.** They copy none of them. Names, places and numbers are ours, as [the reference](REFERENCE.md) demands. What we say about single old maps is from memory and from [two](https://news.blizzard.com/en-us/starcraft2/9575574) [articles](https://www.gosugamers.net/news/10882-a-closer-look-on-the-1on1-maps-of-starcraft-2), because the forum with the best analyses refuses automatic readers.

| | Dry Quarry | Long Shift | Loading Bay | Cold Storage | The Long Gallery |
|---|---|---|---|---|---|
| **In a word** | The fair one | The long one | The quick one | The airy one | The one with streets |
| **What it learns from** | The balanced classics: a hill, a ramp, a second claim behind one door, a real choice of the third | Maps with all claims in a row, one wide middle, and a pocket behind the base | Small early maps with two second claims, a short way and islands in the corners | Maps where homes are near by air and far on foot, with islands | Late maps with claims behind walls of ore that one digs through |
| **Best for** | Learning, tests, the first slice | Great armies, sieges | Short evenings, 12 against 12 | Ships, drops, fighters | People on foot, ambushes |
| **Home to home on foot** | 908 m, 103 s | 900 m, 102 s | 670 m, 76 s | 1,211 m, 138 s. By tunnel 1,155 | 850 m, 97 s |
| **By air** | 795 m | 782 m | 641 m | **462 m** | 665 m |
| **Claims for each side** | 6 | 6 | 5, one an island | 6, two islands | 6, three closed at first |
| **When** | Step 1 | Step 5 | Step 5 | Step 5 | Later |

## What these old maps teach

| Lesson | Why it works there | What it means in first person |
|---|---|---|
| **Home on a hill with one narrow ramp** | A few can hold it against many | The ramp is where everybody meets in the first five minutes. 14 m: two vehicles pass, eight people can hold it |
| **The second claim has one door** | One army covers both | 38 to 42 m wide. Too wide for a wall of buildings, narrow enough for four Pillboxes |
| **The third is a choice** | The first real decision of a match | One near and open, one far and easy to hold. People can see from the army where a side went |
| **Three ways, not one and not five** | One army cannot be everywhere | One for wheels, one with cover, one that only some can use |
| **Rocks that open a short cut late** | The map changes after ten minutes | A loud event that all can work on. 2,000 health |
| **Watch posts** | A reason to leave one's base | Seen from afar whose it is. Two on each map, never on the shortest way |
| **Air behind the mines** | Drops have a target | Ships get cover from cliffs. Every claim has 25 m behind its ore |
| **The rich ones in the middle** | Whoever is brave earns more | Nobody can hold them alone |
| **Turned by half, not mirrored** | Neither side attacks "the wrong way round" | Everybody learns one half, and knows both |

**What Renegade's maps add:** separate ways for people and for wheels, and passages under the ground that end inside the enemy's land. A person on foot must be able to do something that no tank can stop from the ridge. So each map has one tunnel for each side.

## Measures that every map keeps

The script insists on those marked with a tick. A person looks after the rest.

| Rule | Number | Script |
|---|---|---|
| Home to home on foot | 580 to 1,250 m, by the kind of map | ✓ |
| Ramp of a home | 11 to 18 m | ✓ |
| Door of the second claim | 30 to 60 m | ✓ |
| Narrowest place on the widest way across | 30 m and more, 18 in streets | ✓ |
| Separate lanes across the middle | 3 to 7 | ✓ |
| Room to build at home | 13,000 m² and more: 20 buildings and ways between them | ✓ |
| Two claims | 100 m apart at least | ✓ |
| Around a hall | 18 m free | ✓ |
| Every claim | Nearer to its own side | ✓ |
| Ramps | No steeper than 45 in 100 | ✓ |
| Reachable | Everything except what says that it is an island or closed | ✓ |
| Sight | Half of all looks end before 120 m on bare land | Measured |
| Cover on foot | In a lane, never more than 12 m to the next | By eye |
| Longest line with cover in place | 180 m. Longer only from a watch post and between cliffs | By eye, later by script |
| Edge to playable land | 25 m of air behind claims, 60 for ships to turn | By eye |

**Bare land shows too much.** One look in 20 goes further than 250 to 400 m. The planted Anvil reaches 200. So props decide whether these maps work on foot, and the next chapter is no decoration.

## From a drawing to land

| Pass | Who | Result | Done when |
|---|---|---|---|
| **1. Drawing** | A person or an agent, `maps.toml` | Shapes, ramps, claims, ways | The script finds no fault, and the owner likes the picture |
| **2. Grey** | The engine, from the same text | Walkable land, boxes as props | Ten matches of bots, and an evening on foot |
| **3. Cover** | An agent with the tables below | Props of three sizes, grass, wrecks | No way without cover, no line above 180 m |
| **4. Land** | The ground part of the engine, scans | Real cliffs, rubble, slopes, ground | Same walks as in pass 2, within 3% |
| **5. Light and weather** | An agent, the owner judges | One mood for each map | Bodies can be told apart at 80 m |
| **6. Stories** | Anybody | Signs, wrecks, jokes | Never in the way of reading a fight |

- **Heights** are steps of 8 m. A cliff is one or two. They look like rock, and act like the drawing: the rule about who can climb it knows the step, not the stone.
- **Edges** in the drawing are already rough by up to 4 m, and the engine must use the same edges, not its own.
- **The other half** is the same land turned round, with other small props and another light, so that one always knows where one is.
- The engine cannot do this yet: gap E3 in [gaps](../../docs/gaps.md). The text above is what it asks for.

### Cover, in three sizes

| Size | Height | Hides | Examples | How many |
|---|---|---|---|---|
| **Knee** | 1.1 m | Whoever crouches | Pipes, crates, low walls, rubble | One each 8 m in a lane |
| **Body** | 2 to 3 m | A person who stands | Containers, wrecks, boulders | One each 20 m |
| **House** | 5 to 9 m | A vehicle | Diggers, tanks, halls that fell, rock needles | One each 50 m, and beside each door |

- In front of a door there are 25 m without cover, so that whoever attacks has to dare something.
- Vehicles need a way of 9 m through all of it.
- Rubble from fallen buildings and wrecks joins in, and goes after 90 s.

### Every claim has the same bones

Four veins and one vent in an arc of 30 m around the place of the hall. 25 m of air behind them. A place for three Pillboxes that see all of it. One way in that is wide, one that is not. A sign with its name, so that people can call it: *"They are at the Shelf"*.

### Names

Every place that people fight over has a name of one or two words. It stands on the map, on signs, in calls of bots, and is the same for both sides with "our" and "their".

## Dry Quarry

![Dry Quarry from above](map-dry-quarry.png)

*A quarry of the Outfit that was dug out twice. Yellow is one side, pink the other. Red is the way on foot, blue on wheels, turquoise a tunnel. Orange breaks, green is grass, W a watch post. Yellow dots are rich ore.*

| Place | What it is for |
|---|---|
| **Home (1)** | On a hill of 16 m, one ramp to the north |
| **Second claim (2)** | One step lower. Two ways in: the wide door to the middle, 42 m, and a side gate of 22 to the north |
| **The Shelf (3)** | Behind the Shoulder. Far from home on foot, but right below its cliff: skipjacks, nippers and ships are there in seconds. Easy to hold against a front, open to a raid over the spoil heap |
| **West Face (4)** | 190 m from the second claim. Near, and open to the hill with the watch post |
| **The Bowl (5)** | Rich. In the middle of everything |
| **Far Corner (6)** | The late one. Its wall has a gap for people and vehicles, and rocks that open a second way |
| **The Shoulder** | Rock between home and the middle, with a tunnel from the Shelf to the Bowl |
| **The Overburden** | Splits the very middle. What stops a planted Anvil from seeing it all |

**How a match goes here.** First shots at the door at minute 2. At 5 a side shows whether it goes to the Shelf or West Face. Whoever holds the hill sees both. From 12 on fights for the Bowl, and somebody breaks the rocks to the Far Corner. **Look:** white dust, terraces, diggers as large as houses, late afternoon.

**For the Outfit:** a planted Anvil on the hill covers the Bowl and West Face. **For the Glut:** cliffs of 8 m everywhere, and three ways into the second claim for whoever climbs. **For the Halcyon:** many places for a Spindle behind rock.

## Long Shift

![Long Shift from above](map-long-shift.png)

*Named for how long it takes. The claims lie along the edges like carriages, and between both rows is one great open middle with a bridge of rock.*

| Place | What it is for |
|---|---|
| **Third Shift (3), Overtime Corner (5)** | One after the other, away from the enemy. So a third claim is nearly safe, a fourth is not |
| **The Pocket (4)** | Right behind home's cliff, closed by rocks. Break them, and it is the safest claim in the game. Its other gate looks to the enemy's side |
| **The Causeway** | The hill in the middle, 8 m high. Whoever stands there decides the great fight |
| **Night Shift (6)** | Rich, before one's own Shoulder |
| **Two lanes at the edge, 150 m** | For raids, while the armies stare at each other |

**How a match goes here.** Slowly, then all at once. Two full armies meet on the Causeway at minute 18. Best map for Anvils, Pilgrims and cathedrals. **Danger:** nobody dares to begin. That is why the edge lanes are wide. **Look:** night, floodlights, rain, a mine that never closes.

## Loading Bay

![Loading Bay from above](map-loading-bay.png)

*Small. From home to home it is a run of 76 seconds.*

| Place | What it is for |
|---|---|
| **Bay One (2) and Bay Two (3)** | Two second claims. Bay One lies behind the door, Bay Two below the cliff of home |
| **Four pits** | Cut the middle into five ways of 20 to 36 m and two wide ones. Bodies can fall. Ships and tunnels do not care |
| **The Yard (4)** | Rich, nearly as near to the enemy: 459 m against 485 |
| **The Stack (5)** | An island. Only by air, Mouth or drop pod |

**How a match goes here.** Fast. The first nippers bite at 2:30. Done after 15 to 20 minutes. Best for 12 against 12. **Danger:** home has only 14,000 m² of room, the least of all maps, so whoever loses a claim cannot build on. **Look:** a harbour for ore, cranes, containers, morning fog over the pits.

## Cold Storage

![Cold Storage from above](map-cold-storage.png)

*Two homes that can see each other's lights over a chasm: 462 m by air, 1,211 on foot.*

| Place | What it is for |
|---|---|
| **The Lock (3)** | Before the only way round on one's own side |
| **Over the Bridge (4)** | Across, on the enemy's bank, but nearer to oneself. Holding it is a promise to attack |
| **The Floe (5)** | An island in the chasm |
| **The Freezer (6)** | Rich, on a high rock next to home. Only by air |
| **The tunnel below the ice** | For people, straight across the middle |
| **Two ways round** | 40 m wide each, at the far ends |

**How a match goes here.** On foot nobody comes before minute 4, so both take ships early. Whoever rules the air takes both islands and wins slowly. The answer is the tunnel and the two ways round. **Danger:** factions without early answers to ships. Flak, puffers and striders open at minute 4 at the latest. **Look:** blue ice, a gas giant in the sky, breath in front of helmets.

## The Long Gallery

![The Long Gallery from above](map-long-gallery.png)

*A city of the Halcyon with a museum of their own greatness. Streets of 20 to 40 m between houses.*

| Place | What it is for |
|---|---|
| **The three galleries (3, 5, 6)** | One's own row along the edge, behind walls of ore, blue in the picture. Workers dig through in 40 s, which also brings 200 ore. Whoever digs opens a door that stays open |
| **The Courtyard (4)** | Open from the start, on the other side of home |
| **The Plaza** | A raised square in the middle with four stairs |
| **Houses** | Cannot be entered in the first version. Roofs are for jumpers and climbers |
| **The tunnel** | From below home to behind the Plaza |

**How a match goes here.** At close quarters, from corner to corner. Large vehicles are blind, breakers and poppers are kings. The question is always: do I open the next gallery now, and with it my flank? **Danger:** the ramp of home lies directly behind the door, so who breaks the door is at the ramp. If that is too much in tests, the ramp moves to the west. **Look:** pale stone, brass, gold light, statues of people that were never asked.

## What comes later

A map for the end of a campaign evening, with a train that carries ore between both sides. A map without a second claim. Maps from players: `maps.toml` is short enough, and the script says what is wrong.
