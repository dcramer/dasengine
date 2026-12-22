# The tree

Everything that can be built, made and learned: 52 buildings, 54 units and 88 steps of study.

- **Where the numbers come from.** Costs, health, armour, supply and what needs what are the reference's, read from its data by a script, so that nobody typed them. Seconds are half as many again, because our matches are longer. See [the reference](REFERENCE.md). They are first values, and matches of bots will change them.
- **What something grows from is in its price:** a Deep Nest has the 325 of its Nest in it, a popper its nipper, and each building of the Glut the nibbler that becomes it.
- **Health and armour here are the reference's,** to compare with. What a body has in our game, with its weapons and speed, is in [NUMBERS](NUMBERS.md). `100 + 50` is health and shield.
- What each study and call does exactly is in [ABILITIES](ABILITIES.md).
- `python3 -I games/claimfall/numbers.py` fails if a price, a supply or a time here differs from the data.
- **Hall** means that one can go inside.
- A level of a study needs the one before it.

## In short

| | The Outfit | The Glut | The Halcyon |
|---|---|---|---|
| **First** | Site Office, Bunkhouse, Muster Hall | Nest, Wallow | Sanctum, Spindle, Threshold |
| **Opens the middle** | Motor Works, then a Lift Pad | Deep Nest | Scriptorium |
| **Then a choice** | Which hall gets a Workshop, and which a Double Shift | Needle Den, Roost, Meddling Pit or Gullet | Conclave, Foundry or Sky Arch |
| **Opens the end** | Proving Shop, Reactor Hall, Audit Bureau | Meddling Pit, then a Great Nest | Pattern Loft, Choir, Blind Chapel, High Observatory |
| **The last word** | Chairman, Overtime, Final Notice | Old Hunger, downpour, yanker | Cathedral, Pilgrim, Paragon |

## The Outfit

### Buildings

| Building | Ore, vapour | Seconds | Needs | Health | What it does | What falls with it |
|---|---|---|---|---|---|---|
| **Site Office** | 400, 0 | 105 | - | 1500 | Riggers, supply, a place to bring ore. **Hall** | No new riggers. The last one falls: see "Winning" |
| **Uplink Office** | 550, 0 | 40 | Muster Hall, Site Office | 1500 | Grows from a Site Office. Scan, Loaner, extra supply | Those three calls |
| **Fortified Office** | 550, 150 | 55 | Fitting Shop, Site Office | 1500 | Grows from a Site Office. A gun that covers the claim | The gun. It cannot fly away |
| **Bunkhouse** | 100, 0 | 30 | - | 400 | 8 supply. Sinks into the ground to let friends pass | Supply. What lives stays alive, nothing new comes |
| **Gas Rig** | 75, 0 | 30 | - | 500 | Riggers draw vapour from a vent | Vapour from that vent |
| **Muster Hall** | 150, 0 | 70 | Bunkhouse | 1000 | People on foot, and where the dead come back. **Hall.** Can fly | That place to come back, and one queue |
| **Fitting Shop** | 125, 0 | 40 | Site Office | 850 | Weapons and plates for people on foot | New levels. Those learned stay |
| **Pillbox** | 100, 0 | 45 | Muster Hall | 400 | Four on foot shoot from inside, players too | Whoever sat in it climbs out hurt |
| **Flak Post** | 100, 0 | 25 | Fitting Shop | 250 | Shoots flyers and sees what is hidden | Cover from the air |
| **Listening Mast** | 100, 50 | 25 | Fitting Shop | 200 | Marks what moves in the dark, far off | The marks |
| **Audit Bureau** | 150, 50 | 45 | Muster Hall | 1250 | Auditors, and the Final Notice | Auditors |
| **Motor Works** | 150, 100 | 65 | Muster Hall | 1250 | Vehicles, which roll out of a real gate. **Hall.** Can fly | One queue of vehicles |
| **Proving Shop** | 150, 50 | 70 | Motor Works | 750 | Levels for vehicles and ships | Stokers, Overtimes, new levels |
| **Lift Pad** | 150, 100 | 55 | Motor Works | 1300 | Ships, which take off from a real pad. **Hall.** Can fly | One queue of ships |
| **Reactor Hall** | 150, 150 | 70 | Lift Pad | 750 | Chairmen and the best of the ships' studies | Chairmen |
| **Workshop** | 50, 25 | 25 | A Muster Hall, Motor Works or Lift Pad | 400 | Hangs on a hall. Opens better bodies and their studies | Those bodies, from that hall |
| **Double Shift** | 50, 50 | 55 | A Muster Hall, Motor Works or Lift Pad | 400 | Hangs on a hall. Two at a time | The second queue |

### Units

| Unit | Ore, vapour | Supply | Seconds | From | Health | Armour | Hits | Moves |
|---|---|---|---|---|---|---|---|---|
| **Rigger** | 50, 0 | 1 | 20 | Site Office | 45 | 0 | Ground | Ground |
| **Loaner** | 50, 0 | 0 | - | Called by an Uplink Office | 60 | 0 | - | Ground |
| **Roughneck** | 50, 0 | 1 | 25 | Muster Hall | 45 | 0 | Both | Ground |
| **Breaker** | 100, 25 | 2 | 30 | Muster Hall, with a Workshop | 125 | 1 | Ground | Ground |
| **Skipjack** | 50, 50 | 1 | 50 | Muster Hall | 60 | 0 | Ground | Ground |
| **Auditor** | 150, 125 | 3 | 45 | Muster Hall, with an Audit Bureau and a Workshop | 100 | 0 | Both | Ground |
| **Scorcher** | 100, 0 | 2 | 30 | Motor Works | 90 | 0 | Ground | Ground |
| **Stoker** | 100, 0 | 2 | 30 | Motor Works or a Scorcher, with a Proving Shop | 135 | 0 | Ground | Ground |
| **Clause** | 75, 25 | 2 | 30 | Motor Works | 90 | 0 | Both | Ground |
| **Lasso** | 150, 100 | 3 | 50 | Motor Works, with a Workshop | 120 | 1 | Both | Ground |
| **Anvil** | 150, 125 | 3 | 50 | Motor Works, with a Workshop | 175 | 1 | Ground | Ground |
| **Overtime** | 300, 200 | 6 | 65 | Motor Works, with a Proving Shop and a Workshop | 400 | 1 | Both | Ground |
| **Turncoat** | 150, 75 | 2 | 45 | Lift Pad | 135 | 0 | Air. Ground when changed | Air |
| **Medlift** | 100, 100 | 2 | 45 | Lift Pad | 150 | 1 | - | Air |
| **Picket** | 150, 125 | 3 | 65 | Lift Pad | 180 | 0 | Air. Ground when changed | Air |
| **Tinker** | 100, 150 | 2 | 50 | Lift Pad, with a Workshop | 140 | 1 | - | Air |
| **Nightshift** | 150, 100 | 3 | 65 | Lift Pad, with a Workshop | 140 | 0 | Ground | Air |
| **Chairman** | 400, 300 | 6 | 95 | Lift Pad, with a Reactor Hall and a Workshop | 550 | 3 | Both | Air |

### Studies

| Study | Where, and what it needs | Ore, vapour | Seconds | What it gives |
|---|---|---|---|---|
| Rounds I to III | Fitting Shop; Fitting Shop, with a Proving Shop | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | People on foot do more harm |
| Plates I to III | Fitting Shop; Fitting Shop, with a Proving Shop | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | People on foot take less |
| Heavy rounds I to III | Proving Shop | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Vehicles do more harm |
| Ship guns I to III | Proving Shop | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Ships do more harm |
| Hull plates I to III | Proving Shop | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Vehicles and ships take less |
| Long barrels | Fitting Shop | 100, 100 | 85 | Flak Posts and the Fortified Office reach further |
| Poured walls | Fitting Shop | 150, 150 | 150 | Buildings take less, and Pillboxes hold two more |
| Pep shot | Workshop of a Muster Hall | 100, 100 | 150 | Roughnecks and breakers give health for speed and pace of fire |
| Riot plate | Workshop of a Muster Hall | 100, 100 | 120 | Roughnecks carry a shield: more health, and it covers from the front |
| Tar shells | Workshop of a Muster Hall | 50, 50 | 65 | Breakers slow what they hit |
| Hot mix | Workshop of a Motor Works | 100, 100 | 120 | Scorchers and stokers burn light bodies faster |
| Quick dig | Workshop of a Motor Works, with a Proving Shop | 75, 75 | 120 | Clauses arm sooner |
| Quick change | Workshop of a Motor Works, with a Proving Shop | 100, 100 | 120 | Scorchers, turncoats and Overtimes change form sooner |
| Tight rope | Workshop of a Motor Works | 100, 100 | 150 | The Lasso's hold hurts more |
| Lights out | Workshop of a Lift Pad | 100, 100 | 120 | Nightshifts can hide |
| Overdrive | Workshop of a Lift Pad | 125, 125 | 150 | Nightshifts are faster |
| Jammer | Workshop of a Lift Pad | 50, 50 | 85 | Tinkers can switch a machine off for a while |
| Night nurse | Reactor Hall | 100, 100 | 75 | Medlifts heal for longer |
| Long fence | Reactor Hall | 150, 150 | 120 | Pickets reach further |
| Golden handshake | Reactor Hall | 150, 150 | 150 | Chairmen get their one huge shot |
| Plain clothes | Audit Bureau | 150, 150 | 130 | Auditors can hide |

### Calls

| Call | From | Price | What it does |
|---|---|---|---|
| Scan | Uplink Office | Its energy | Shows a place for 10 seconds, also who hides there |
| Loaner | Uplink Office | Its energy | A hauler that drops from the sky and digs for 90 seconds |
| Extra supply | Uplink Office | Its energy | 8 supply on one Bunkhouse, for good |
| Final Notice | Audit Bureau | 100, 100 | One rocket, for an Auditor with a light. One for each bureau |
| Drop pod | Lift Pad | 100 of your own pay | You come back wherever your side sees |

## The Glut

### Buildings

| Building | Ore, vapour | Seconds | Needs | Health | What it does | What falls with it |
|---|---|---|---|---|---|---|
| **Nest** | 325, 0 | 105 | - | 1500 | Grubs, mulch, supply, a place to bring ore. **Hall** | Its grubs. The last one falls: see "Winning" |
| **Deep Nest** | 475, 100 | 85 | Wallow, Nest | 2000 | Grows from a Nest. Opens the middle of the tree | The middle of the tree |
| **Great Nest** | 675, 250 | 105 | Meddling Pit, Deep Nest | 2500 | Grows from a Deep Nest. Opens the end of the tree | The end of the tree |
| **Siphon** | 75, 0 | 30 | - | 500 | A nibbler becomes it. Draws vapour | Vapour from that vent |
| **Wallow** | 250, 0 | 70 | Nest | 1000 | Nippers and matrons. **Hall** | Nippers and matrons, so nearly everything early |
| **Churn** | 125, 0 | 40 | Nest | 750 | Claws, needles and hides, by level | New levels. Those learned stay |
| **Lash** | 150, 0 | 55 | Wallow | 300 | Hits what walks. Pulls up its roots and moves | Cover on the ground |
| **Puffer** | 125, 0 | 30 | Wallow | 300 | Hits what flies, and sees what is hidden. Moves | Cover from the air |
| **Bloat Pit** | 150, 50 | 65 | Wallow | 850 | Nippers may swell into poppers | Poppers |
| **Grit Den** | 200, 0 | 60 | Wallow | 850 | Gritbacks and lobbers | Gritbacks and lobbers |
| **Needle Den** | 150, 100 | 45 | Deep Nest | 850 | Needlers | Needlers |
| **Undercroft** | 150, 150 | 85 | Needle Den | 850 | Needlers may sink into underbites | Underbites |
| **Meddling Pit** | 150, 100 | 55 | Deep Nest | 850 | Meddlers and sowers. Needed for the Great Nest | Meddlers and sowers |
| **Gullet** | 200, 150 | 55 | Deep Nest | 850 | One end of the tunnels. **Hall** | Every tunnel, and whoever is inside is spat out hurt |
| **Mouth** | 75, 75 | 20 | Gullet | 300 | The other end. Comes up wherever somebody of the Glut sees | That way out |
| **Roost** | 250, 200 | 105 | Deep Nest | 850 | Skimmers and clingers, and levels for flyers | Skimmers and clingers |
| **High Roost** | 350, 350 | 105 | Great Nest, Roost | 1000 | Grows from a Roost. Clingers may swell into downpours | Downpours |
| **Hunger Pit** | 200, 200 | 70 | Great Nest | 850 | The Old Hunger | The Old Hunger |
| **Mulch Bulb** | 0, 0 | 15 | Matron, or another bulb | 50 | Spreads mulch, and plants one more of itself | Mulch there dries up slowly |

### Units

| Unit | Ore, vapour | Supply | Seconds | From | Health | Armour | Hits | Moves |
|---|---|---|---|---|---|---|---|---|
| **Nibbler** | 50, 0 | 1 | 20 | Grub | 40 | 0 | Ground | Ground |
| **Drifter** | 100, 0 | 0 | 25 | Grub | 200 | 0 | - | Air |
| **Gawker** | 150, 50 | 0 | 20 | Drifter, with a Deep Nest | 200 | 1 | - | Air |
| **Matron** | 175, 0 | 2 | 55 | Nest, with a Wallow | 175 | 1 | Both | Ground |
| **Nipper** | 25, 0 | 0.5 | 25 | Grub, with a Wallow | 35 | 0 | Ground | Ground |
| **Popper** | 50, 25 | 0.5 | 20 | Nipper, with a Bloat Pit | 30 | 0 | Ground | Ground |
| **Gritback** | 75, 25 | 2 | 30 | Grub, with a Grit Den | 145 | 1 | Ground | Ground |
| **Lobber** | 100, 100 | 3 | 20 | Gritback, with a Grit Den | 120 | 1 | Ground | Ground |
| **Needler** | 100, 50 | 2 | 35 | Grub, with a Needle Den | 90 | 0 | Both | Ground |
| **Underbite** | 150, 150 | 3 | 35 | Needler, with an Undercroft | 190 | 1 | Ground, dug in | Ground |
| **Sower** | 100, 75 | 3 | 45 | Grub, with a Meddling Pit | 160 | 1 | Ground | Ground |
| **Meddler** | 100, 150 | 2 | 55 | Grub, with a Meddling Pit | 90 | 0 | - | Ground |
| **Skimmer** | 100, 100 | 2 | 35 | Grub, with a Roost | 120 | 0 | Both | Air |
| **Clinger** | 150, 100 | 2 | 45 | Grub, with a Roost | 200 | 2 | Air | Air |
| **Downpour** | 300, 250 | 4 | 35 | Clinger, with a High Roost | 225 | 1 | Ground | Air |
| **Yanker** | 100, 200 | 3 | 45 | Grub, with a Great Nest | 150 | 1 | - | Air |
| **Old Hunger** | 275, 200 | 6 | 60 | Grub, with a Hunger Pit | 500 | 2 | Ground | Ground |

### Studies

| Study | Where, and what it needs | Ore, vapour | Seconds | What it gives |
|---|---|---|---|---|
| Claws I to III | Churn; Churn, with a Deep Nest; Churn, with a Great Nest | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | Whoever bites does more harm |
| Needles I to III | Churn; Churn, with a Deep Nest; Churn, with a Great Nest | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | Whoever spits does more harm |
| Hides I to III | Churn; Churn, with a Deep Nest; Churn, with a Great Nest | 150, 150 / 200, 200 / 250, 250 | 170 / 205 / 235 | What walks takes less |
| Wings I to III | Any Roost; with a Deep Nest; with a Great Nest | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Flyers do more harm |
| Scales I to III | Any Roost; with a Deep Nest; with a Great Nest | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Flyers take less |
| Hot air | Any Nest | 100, 100 | 65 | Drifters and gawkers are faster |
| Burrow | Any Nest | 100, 100 | 105 | Nearly everybody can dig in and hide |
| Quick feet | Wallow | 100, 100 | 120 | Nippers run faster |
| Frenzied jaws | Wallow, with a Great Nest | 200, 200 | 140 | Nippers bite faster |
| Rolling | Bloat Pit, with a Deep Nest | 100, 100 | 105 | Poppers curl up and roll |
| Grease | Grit Den, with a Deep Nest | 100, 100 | 120 | Gritbacks are faster |
| Tunnelling | Grit Den, with a Deep Nest | 100, 100 | 120 | Gritbacks move while dug in |
| Long needles | Needle Den | 75, 75 | 75 | Needlers reach further |
| Slither | Needle Den | 100, 100 | 95 | Needlers are faster |
| Fever | Needle Den, with a Great Nest | 100, 100 | 95 | Needlers cannot be slowed for a moment, and shoot faster |
| Long roots | Undercroft, with a Great Nest | 150, 150 | 85 | Underbites reach further |
| Quick roots | Undercroft, with a Great Nest | 100, 100 | 85 | Underbites dig in sooner |
| Borrowed mind | Meddling Pit | 150, 150 | 120 | Meddlers take over an enemy for a while |
| Old hide | Hunger Pit | 150, 150 | 120 | The Old Hunger takes less |
| Old legs | Hunger Pit | 150, 150 | 65 | The Old Hunger is faster away from mulch |

### Calls

| Call | From | Price | What it does |
|---|---|---|---|
| More grubs | A matron at a Nest | Her energy | 3 grubs after half a minute |
| Mulch bulb | A matron, then each bulb once | Her energy | Mulch within 12 metres |
| Mouth | Gullet | 75, 75 | A way out, wherever somebody of the Glut looks |
| Dinner bell | Great Nest | 100 vapour | All mulch heals twice as fast for 20 seconds |

## The Halcyon

### Buildings

| Building | Ore, vapour | Seconds | Needs | Health | What it does | What falls with it |
|---|---|---|---|---|---|---|
| **Sanctum** | 400, 0 | 105 | - | 1000 + 1000 | Votives, supply, a place to bring ore, Haste, Recall. **Hall** | Those calls. The last one falls: see "Winning" |
| **Spindle** | 100, 0 | 25 | - | 200 + 200 | 8 supply, and a field that buildings need | Supply, and every building with no other field goes dark |
| **Still** | 75, 0 | 30 | - | 300 + 300 | Votives draw vapour | Vapour from that vent |
| **Threshold** | 150, 0 | 70 | Spindle | 500 + 500 | Bodies on foot, and where the dead come back. **Hall** | That place to come back, and one queue |
| **Open Threshold** | 150, 0 | 10 | A Threshold, and the study Open Thresholds | 500 + 500 | A Threshold that sends its bodies to any field one sees | The same |
| **Reliquary** | 150, 0 | 50 | Spindle | 400 + 400 | Blades, armour and shields, by level | New levels. Those learned stay |
| **Vigil** | 150, 0 | 45 | Reliquary | 150 + 150 | Hits everything, and sees what is hidden | Cover |
| **Font** | 100, 0 | 45 | Scriptorium | 200 + 200 | Fills shields of whoever is near | Shields between fights |
| **Scriptorium** | 150, 0 | 55 | Threshold | 550 + 550 | Opens most of the tree, and levels for ships | Striders, echoes, canopies, and what comes after |
| **Conclave** | 150, 100 | 55 | Scriptorium | 500 + 500 | Studies for bodies on foot | Levels 2 and 3, and those studies |
| **Choir** | 150, 200 | 55 | Conclave | 500 + 500 | Cantors | Cantors |
| **Blind Chapel** | 150, 150 | 105 | Conclave | 500 + 500 | The Unseen | The Unseen |
| **Foundry** | 150, 100 | 70 | Scriptorium | 450 + 450 | Machines. **Hall** | One queue of machines |
| **Pattern Loft** | 150, 150 | 70 | Foundry | 500 + 500 | Pilgrims and bellringers | Pilgrims and bellringers |
| **Sky Arch** | 150, 150 | 65 | Scriptorium | 600 + 600 | Ships. **Hall** | One queue of ships |
| **High Observatory** | 300, 200 | 65 | Sky Arch | 500 + 500 | Longbows, cathedrals and the Paragon | Those three |

### Units

| Unit | Ore, vapour | Supply | Seconds | From | Health | Armour | Hits | Moves |
|---|---|---|---|---|---|---|---|---|
| **Votive** | 50, 0 | 1 | 20 | Sanctum | 20 + 20 | 0 | Ground | Ground |
| **Duelist** | 100, 0 | 2 | 40 | Threshold | 100 + 50 | 1 | Ground | Ground |
| **Strider** | 125, 50 | 2 | 40 | Threshold, with a Scriptorium | 80 + 80 | 1 | Both | Ground |
| **Canopy** | 50, 100 | 2 | 35 | Threshold, with a Scriptorium | 40 + 40 | 1 | Both | Ground |
| **Echo** | 100, 25 | 2 | 45 | Threshold, with a Scriptorium | 70 + 70 | 1 | Ground | Ground |
| **Cantor** | 50, 150 | 2 | 60 | Threshold, with a Choir | 40 + 40 | 0 | Ground | Ground |
| **Unseen** | 125, 125 | 2 | 60 | Threshold, with a Blind Chapel | 40 + 80 | 1 | Ground | Ground |
| **Confluence** | 175, 275 | 4 | - | Two cantors or Unseen who merge | 10 + 350 | 0 | Both | Ground |
| **Witness** | 25, 75 | 1 | 25 | Foundry | 40 + 30 | 0 | - | Air |
| **Lantern** | 250, 0 | 2 | 55 | Foundry | 80 + 100 | 0 | - | Air |
| **Bulwark** | 250, 100 | 4 | 60 | Foundry | 200 + 100 | 1 | Ground | Ground |
| **Pilgrim** | 300, 200 | 6 | 80 | Foundry, with a Pattern Loft | 250 + 100 | 1 | Ground | Ground |
| **Bellringer** | 150, 150 | 4 | 55 | Foundry, with a Pattern Loft | 100 + 100 | 1 | Ground | Ground |
| **Kite** | 150, 100 | 2 | 40 | Sky Arch | 120 + 60 | 0 | Air | Air |
| **Lens** | 250, 150 | 4 | 65 | Sky Arch | 150 + 100 | 0 | Both | Air |
| **Augur** | 150, 150 | 3 | 55 | Sky Arch | 100 + 60 | 0 | Ground | Air |
| **Longbow** | 250, 175 | 4 | 65 | Sky Arch, with a High Observatory | 200 + 100 | 2 | Both | Air |
| **Cathedral** | 350, 250 | 6 | 95 | Sky Arch, with a High Observatory | 300 + 150 | 2 | Both | Air |
| **Paragon** | 400, 400 | 8 | 135 | Sanctum, with a High Observatory | 350 + 350 | 2 | Both | Air |

### Studies

| Study | Where, and what it needs | Ore, vapour | Seconds | What it gives |
|---|---|---|---|---|
| Blades I to III | Reliquary; Reliquary, with a Conclave | 100, 100 / 150, 150 / 200, 200 | 180 / 215 / 250 | What walks does more harm |
| Mail I to III | Reliquary; Reliquary, with a Conclave | 100, 100 / 150, 150 / 200, 200 | 180 / 215 / 250 | What walks takes less |
| Shields I to III | Reliquary; Reliquary, with a Conclave | 150, 150 / 200, 200 / 250, 250 | 180 / 215 / 250 | All shields take less |
| Ship lances I to III | Scriptorium; Scriptorium, with a High Observatory | 100, 100 / 175, 175 / 250, 250 | 195 / 230 / 270 | Ships do more harm |
| Ship mail I to III | Scriptorium; Scriptorium, with a High Observatory | 100, 100 / 175, 175 / 250, 250 | 195 / 230 / 270 | Ships take less |
| Open Thresholds | Scriptorium | 50, 50 | 150 | Thresholds send bodies to any field that somebody sees |
| Lunge | Conclave | 100, 100 | 150 | Duelists rush at whoever they look at |
| Blink | Conclave | 150, 150 | 180 | Striders jump to a place they see |
| Quick glaives | Conclave | 100, 100 | 150 | Echoes throw faster |
| Shadow step | Blind Chapel | 100, 100 | 150 | The Unseen jump to a place they see |
| Storm | Choir | 200, 200 | 120 | Cantors call a storm |
| Quiet engines | Pattern Loft | 100, 100 | 85 | Witnesses are faster |
| Swift lantern | Pattern Loft | 100, 100 | 85 | Lanterns are faster |
| Long gaze | Pattern Loft | 150, 150 | 150 | Pilgrims reach further |
| Long wings | High Observatory | 150, 150 | 95 | Kites reach further |
| Hurry | High Observatory | 100, 100 | 85 | Lenses are faster |
| Stone arrows | High Observatory | 150, 150 | 150 | Longbows do more harm to buildings |

### Calls

| Call | From | Price | What it does |
|---|---|---|---|
| Haste | Sanctum | Its energy | One building works half as fast again for 30 seconds |
| Recall | Sanctum | Its energy | Everybody around a place comes home, after 4 seconds of light |
| Send | Open Threshold | The body | It appears in any field that somebody sees. In 4 seconds near a Sanctum or Threshold, in 16 elsewhere |
| Mass recall | Paragon | Its energy | An army comes to the Paragon |
