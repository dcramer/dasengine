# The numbers

Written by `python3 -I games/claimfall/numbers.py` from the `.toml` files next to it. Do not edit. What they mean is in [RULES](RULES.md), and how we change them in [BALANCE](BALANCE.md).

## Units

Health and damage as in the game. A second line is the other form. *Loses to* is a promise: the script lets them fight at the same price, without skill, cover or abilities, and fails if it is not so. *Close by* means from 12 metres.

### The Outfit

| Unit | Class | Health | Armour | Speed | Sight | Weapon: harm, damage, every, reach | Loses to |
|---|---|---|---|---|---|---|---|
| **Rigger** | Light | 90 | 0 | 6 | 60 | Ground: blades, 12, 0.5 s, 2.5 m | - |
| **Loaner** | Light | 120 | 0 | 5 | 30 | - | - |
| **Roughneck** | Light | 90 | 0 | 6.5 | 80 | Both: rounds, 7.5, 0.1 s, 45 m<br>Loads after 50 shots, 1.2 s | Anvil planted, Scorcher, Pilgrim, Popper (close by) |
| **Breaker** | Armoured | 295 | 1 | 6.3 | 80 | Ground: shells, 195, 1.1 s, 50 m<br>Loads after 8 shots, 1.4 s | Nipper, Nightshift, Duelist, Roughneck |
| **Skipjack** | Light | 170 | 0 | 9.5 | 90 | Ground: rounds, 14, 0.2 s, 35 m<br>Loads after 25 shots, 1 s | Scorcher, Strider, Roughneck |
| **Auditor** | Light | 225 | 0 | 6.5 | 110 | Both: rounds, 120, 1.5 s, 110 m<br>Loads after 6 shots, 1.8 s | Scorcher, Nipper (close by), Unseen (close by) |
| **Scorcher** | Hull | 300 | 0 | 17 | 80 | Ground: fire, 45, 1.7 s, 30 m, up to 3 | Breaker, Gritback, Anvil |
| **Stoker** | Armoured | 400 | 0 | 7 | 70 | Ground: fire, 55, 1.4 s, 10 m, up to 4 | Anvil planted, Gritback, Breaker |
| **Clause** | Light | 165 | 0 | 7 | 40 | Both: siege, 205, 29 s, 35 m, up to 3 | - |
| **Lasso** | Hull | 600 | 1 | 12 | 90 | Both: shells, 29, 0.6 s, 60 m | Nipper, Breaker |
| **Anvil** | Hull | 710 | 1 | 8 | 90 | Ground: shells, 170, 1.6 s, 60 m | Nightshift, Bulwark, Breaker |
| **Anvil planted** | Hull | 710 | 1 | 0 | 130 | Ground: siege, 115, 2.4 s, 200 m, up to 4 | Nightshift, Skimmer, Lens, Nipper (close by), Duelist (close by), Breaker (close by) |
| **Overtime** | Huge | 1600 | 1 | 5 | 90 | Ground: shells, 75, 1 s, 60 m<br>Air: siege, 30, 0.75 s, 90 m, up to 3 | Bulwark, Breaker, Lens |
| **Turncoat** | Hull | 670 | 0 | 45 | 130 | Air: shells, 200, 1.6 s, 120 m | Needler, Strider |
| **Turncoat walking** | Hull | 670 | 0 | 7 | 80 | Ground: rounds, 35, 0.25 s, 50 m | - |
| **Medlift** | Hull | 750 | 1 | 28 | 90 | - | Kite, Turncoat |
| **Picket** | Hull | 700 | 0 | 30 | 100 | Air: siege, 50, 0.9 s, 45 m, up to 4 | Clinger, Longbow, Turncoat |
| **Picket planted** | Hull | 700 | 0 | 0 | 100 | Ground: shells, 215, 1.2 s, 100 m | Kite, Clinger, Turncoat |
| **Tinker** | Light | 600 | 1 | 28 | 110 | - | Kite |
| **Nightshift** | Light | 610 | 0 | 25 | 90 | Ground: shells, 130, 0.9 s, 55 m | Turncoat, Kite, Needler |
| **Chairman** | Huge | 2400 | 3 | 10 | 120 | Both: shells, 35, 0.15 s, 55 m | Clinger, Longbow, Lens |

### The Glut

| Unit | Class | Health | Armour | Speed | Sight | Weapon: harm, damage, every, reach | Loses to |
|---|---|---|---|---|---|---|---|
| **Nibbler** | Light | 80 | 0 | 6 | 60 | Ground: blades, 10, 0.5 s, 2 m | - |
| **Drifter** | Armoured | 900 | 0 | 6 | 110 | - | - |
| **Gawker** | Armoured | 900 | 1 | 14 | 130 | - | Kite, Turncoat |
| **Matron** | Armoured | 350 | 1 | 4 | 90 | Ground: rounds, 30, 0.5 s, 45 m<br>Air: shells, 45, 0.5 s, 65 m | Roughneck, Gritback |
| **Nipper** | Light | 105 | 0 | 9 | 60 | Ground: blades, 13, 0.45 s, 2 m | Scorcher, Stoker, Pilgrim, Popper (close by) |
| **Popper** | Light | 90 | 0 | 12 | 60 | Ground: fire, 110, once, 3 m, up to 6 | Breaker, Gritback, Anvil planted |
| **Gritback** | Armoured | 275 | 1 | 6.5 | 70 | Ground: bile, 125, 1.05 s, 35 m | Bulwark, Anvil planted, Nightshift, Breaker |
| **Lobber** | Armoured | 285 | 1 | 7.5 | 80 | Ground: bile, 110, 0.8 s, 55 m | Nipper, Scorcher |
| **Needler** | Light | 270 | 0 | 6.5 | 85 | Both: rounds, 32, 0.13 s, 50 m<br>Loads after 60 shots, 1 s | Anvil planted, Pilgrim, Popper (close by) |
| **Underbite** | Armoured | 500 | 1 | 8 | 80 | Ground: bile, 150, 1.5 s, 75 m, up to 4 | Nightshift, Lens, Downpour |
| **Sower** | Armoured | 410 | 1 | 6.5 | 80 | Ground: bile, 90, 1 s, 90 m | Scorcher, Nightshift |
| **Meddler** | Armoured | 255 | 0 | 6.5 | 90 | - | Auditor |
| **Skimmer** | Light | 450 | 0 | 35 | 100 | Both: bile, 45, 1.1 s, 30 m, up to 2 | Overtime, Confluence |
| **Clinger** | Hull | 970 | 2 | 30 | 100 | Air: beams, 95, 1.3 s, 55 m | Strider, Needler |
| **Downpour** | Huge | 1300 | 1 | 9 | 110 | Ground: bile, 200, 1.8 s, 95 m | Turncoat, Clinger, Longbow |
| **Yanker** | Hull | 750 | 1 | 28 | 120 | - | Kite |
| **Old Hunger** | Huge | 1900 | 2 | 8.5 | 80 | Ground: blades, 110, 0.8 s, 5 m, up to 5 | Bulwark, Breaker, Lens |

### The Halcyon

| Unit | Class | Health | Armour | Speed | Sight | Weapon: harm, damage, every, reach | Loses to |
|---|---|---|---|---|---|---|---|
| **Votive** | Light | 40 + 40 | 0 | 6 | 60 | Ground: blades, 10, 0.5 s, 2 m | - |
| **Duelist** | Light | 255 + 125 | 1 | 6.5 | 70 | Ground: blades, 60, 0.45 s, 2.5 m | Scorcher, Stoker, Pilgrim |
| **Strider** | Armoured | 140 + 140 | 1 | 8.5 | 90 | Both: shells, 210, 1.27 s, 55 m | Breaker, Bulwark, Nipper |
| **Canopy** | Light | 80 + 80 | 1 | 7 | 80 | Both: beams, 5.5, 0.1 s, 45 m | Roughneck |
| **Echo** | Light | 155 + 155 | 1 | 7 | 80 | Ground: rounds, 160, 1.6 s, 38 m | Gritback, Breaker, Strider |
| **Cantor** | Light | 90 + 90 | 0 | 6 | 90 | Ground: rounds, 29, 1.2 s, 50 m | Nipper, Auditor, Nipper (close by), Unseen (close by) |
| **Unseen** | Light | 100 + 200 | 1 | 8 | 80 | Ground: blades, 430, 1.4 s, 2.8 m | - |
| **Confluence** | Armoured | 23 + 820 | 0 | 8 | 90 | Both: siege, 130, 1.4 s, 25 m, up to 4 | Bulwark |
| **Witness** | Light | 150 + 110 | 0 | 20 | 130 | - | - |
| **Lantern** | Hull | 390 + 490 | 0 | 28 | 100 | - | Kite, Turncoat |
| **Bulwark** | Hull | 1300 + 650 | 1 | 6.5 | 90 | Ground: shells, 210, 0.88 s, 60 m | Nipper, Duelist, Nightshift |
| **Pilgrim** | Huge | 1100 + 440 | 1 | 8 | 100 | Ground: fire, 95, 1.1 s, 75 m, up to 5 | Turncoat, Clinger |
| **Bellringer** | Hull | 510 + 510 | 1 | 6.5 | 90 | Ground: siege, 670, 20 s, 90 m, up to 6 | Nipper |
| **Kite** | Light | 500 + 250 | 0 | 48 | 110 | Air: rounds, 130, 0.55 s, 50 m | Strider, Needler, Roughneck |
| **Lens** | Hull | 650 + 430 | 0 | 26 | 100 | Both: beams, 11, 0.1 s, 45 m | Needler, Kite, Roughneck |
| **Augur** | Light | 410 + 245 | 0 | 40 | 110 | Ground: fire, 105, 0.6 s, 35 m | Strider, Kite |
| **Longbow** | Huge | 910 + 460 | 2 | 12 | 110 | Air: beams, 150, 2.3 s, 150 m<br>Ground: siege, 165, 2.4 s, 120 m | Lens, Turncoat |
| **Cathedral** | Huge | 1800 + 890 | 2 | 10 | 120 | Both: siege, 60, 1 s, 110 m | Clinger, Lens, Turncoat |
| **Paragon** | Huge | 1400 + 1400 | 2 | 10 | 130 | Both: siege, 90, 1 s, 80 m, up to 4 | Clinger, Lens |

## Seconds until it is dead

One against one, each shot hits, no armour studies. The row shoots.

|  | Roughneck | Breaker | Scorcher | Anvil | Overtime | Nipper | Gritback | Needler | Old Hunger | Duelist | Strider | Bulwark | Pilgrim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Roughneck** | 1.1 | 7.1 | 14 | 34 | 110 | 1.3 | 6.7 | 3.5 | 139 | 6.5 | 6.8 | 96 | 107 |
| **Breaker** | 1.1 | 1.1 | 1.1 | 3.3 | 11 | 1.1 | 1.1 | 3.3 | 15 | 4.4 | 1.1 | 12 | 11 |
| **Scorcher** | 1.7 | 22 | 37 | 94 | 253 | 1.7 | 20 | 6.8 | 318 | 10 | 22 | 258 | 245 |
| **Anvil** | 1.6 | 1.6 | 1.6 | 6.4 | 18 | 1.6 | 1.6 | 4.8 | 21 | 8.0 | 1.6 | 19 | 16 |
| **Overtime** | 2.0 | 4.0 | 3.0 | 9.0 | 24 | 3.0 | 3.0 | 7.0 | 31 | 11 | 3.0 | 27 | 24 |
| **Nipper** | 2.7 | 14 | 21 | 51 | 117 | 3.6 | 13 | 9.0 | 146 | 14 | 14 | 142 | 112 |
| **Gritback** | 0.0 | 2.1 | 2.1 | 7.4 | 20 | 0.0 | 2.1 | 2.1 | 25 | 3.2 | 2.1 | 21 | 19 |
| **Needler** | 0.3 | 1.7 | 3.4 | 9.6 | 30 | 0.4 | 1.6 | 1.0 | 38 | 1.6 | 1.7 | 27 | 29 |
| **Old Hunger** | 0.0 | 2.4 | 4.0 | 10 | 24 | 0.0 | 2.4 | 1.6 | 30 | 2.4 | 2.4 | 30 | 23 |
| **Duelist** | 0.5 | 2.7 | 4.0 | 11 | 25 | 0.5 | 2.7 | 1.8 | 32 | 2.7 | 2.7 | 31 | 24 |
| **Strider** | 0.0 | 1.3 | 1.3 | 3.8 | 10 | 1.3 | 1.3 | 2.5 | 14 | 5.1 | 1.3 | 11 | 10 |
| **Bulwark** | 0.0 | 0.9 | 0.9 | 2.6 | 7.0 | 0.9 | 0.9 | 1.8 | 9.7 | 3.5 | 0.9 | 7.9 | 7.0 |
| **Pilgrim** | 0.0 | 6.6 | 11 | 29 | 77 | 0.0 | 6.6 | 2.2 | 97 | 3.3 | 6.6 | 79 | 75 |

## Seconds until a hall falls

Eight of one kind, each shot hits, nobody mends. A charge does 2,800 on top.

|  | Muster Hall, from outside | Muster Hall, at the works | Site Office, from outside | Site Office, at the works | Nest, from outside | Nest, at the works | Sanctum, from outside | Sanctum, at the works |
|---|---|---|---|---|---|---|---|---|
| **Roughneck** | 163 | 54 | 245 | 82 | 245 | 82 | 326 | 109 |
| **Breaker** | 40 | 17 | 43 | 17 | 43 | 17 | 57 | 19 |
| **Anvil** | 41 | - | 62 | - | 62 | - | 83 | - |
| **Anvil planted** | 40 | - | 40 | - | 40 | - | 41 | - |
| **Nipper** | 182 | 61 | 273 | 91 | 273 | 91 | 364 | 121 |
| **Gritback** | 40 | 17 | 55 | 18 | 55 | 18 | 74 | 25 |
| **Needler** | 45 | 17 | 68 | 23 | 68 | 23 | 90 | 30 |
| **Old Hunger** | 40 | - | 57 | - | 57 | - | 77 | - |
| **Duelist** | 40 | 17 | 59 | 20 | 59 | 20 | 79 | 26 |
| **Strider** | 40 | 17 | 40 | 17 | 40 | 17 | 53 | 18 |
| **Bulwark** | 40 | - | 40 | - | 40 | - | 40 | - |
| **Pilgrim** | 61 | - | 91 | - | 91 | - | 122 | - |

## Buildings

| Building | Side | Health | Armour | Wide, deep, high | Supply | Weapon |
|---|---|---|---|---|---|---|
| **Site Office** | The Outfit | 9000 | 1 | 26, 26, 14 m | 15 | - |
| **Uplink Office** | The Outfit | 9000 | 1 | 26, 26, 24 m | 15 | - |
| **Fortified Office** | The Outfit | 9000 | 2 | 28, 28, 17 m | 15 | ground: siege, 150, 2 s, 60 m |
| **Bunkhouse** | The Outfit | 1200 | 1 | 10, 8, 5 m | 8 | - |
| **Gas Rig** | The Outfit | 1500 | 1 | 12, 12, 11 m | - | - |
| **Muster Hall** | The Outfit | 6000 | 1 | 22, 18, 12 m | - | - |
| **Fitting Shop** | The Outfit | 2550 | 1 | 16, 14, 9 m | - | - |
| **Pillbox** | The Outfit | 1200 | 1 | 9, 9, 3 m | - | - |
| **Flak Post** | The Outfit | 750 | 0 | 5, 5, 7 m | - | air: shells, 60, 0.43 s, 85 m |
| **Listening Mast** | The Outfit | 600 | 0 | 5, 5, 22 m | - | - |
| **Audit Bureau** | The Outfit | 3750 | 1 | 14, 14, 11 m | - | - |
| **Motor Works** | The Outfit | 7500 | 1 | 26, 22, 13 m | - | - |
| **Proving Shop** | The Outfit | 2250 | 1 | 16, 14, 9 m | - | - |
| **Lift Pad** | The Outfit | 7800 | 1 | 28, 24, 12 m | - | - |
| **Reactor Hall** | The Outfit | 2250 | 1 | 16, 16, 14 m | - | - |
| **Workshop** | The Outfit | 1200 | 1 | 9, 9, 8 m | - | - |
| **Double Shift** | The Outfit | 1200 | 1 | 9, 9, 8 m | - | - |
| **Nest** | The Glut | 9000 | 1 | 30, 30, 12 m | 6 | - |
| **Deep Nest** | The Glut | 12000 | 1 | 32, 32, 17 m | 6 | - |
| **Great Nest** | The Glut | 15000 | 1 | 34, 34, 25 m | 6 | - |
| **Siphon** | The Glut | 1500 | 1 | 12, 12, 9 m | - | - |
| **Wallow** | The Glut | 6000 | 1 | 20, 20, 5 m | - | - |
| **Churn** | The Glut | 2250 | 1 | 14, 14, 8 m | - | - |
| **Lash** | The Glut | 900 | 2 | 5, 5, 8 m | - | ground: shells, 150, 1.4 s, 40 m |
| **Puffer** | The Glut | 900 | 1 | 5, 5, 5 m | - | air: siege, 90, 0.7 s, 80 m |
| **Bloat Pit** | The Glut | 2550 | 1 | 14, 14, 6 m | - | - |
| **Grit Den** | The Glut | 2550 | 1 | 15, 15, 8 m | - | - |
| **Needle Den** | The Glut | 2550 | 1 | 15, 15, 9 m | - | - |
| **Undercroft** | The Glut | 2550 | 1 | 15, 15, 6 m | - | - |
| **Meddling Pit** | The Glut | 2550 | 1 | 15, 15, 8 m | - | - |
| **Gullet** | The Glut | 2550 | 1 | 18, 18, 9 m | - | - |
| **Mouth** | The Glut | 900 | 1 | 7, 7, 7 m | - | - |
| **Roost** | The Glut | 2550 | 1 | 14, 14, 26 m | - | - |
| **High Roost** | The Glut | 3000 | 1 | 14, 14, 34 m | - | - |
| **Hunger Pit** | The Glut | 2550 | 1 | 20, 20, 8 m | - | - |
| **Mulch Bulb** | The Glut | 150 | 0 | 2, 2, 1 m | - | - |
| **Sanctum** | The Halcyon | 6000 + 6000 | 1 | 28, 28, 22 m | 15 | - |
| **Spindle** | The Halcyon | 600 + 600 | 1 | 4, 4, 13 m | 8 | - |
| **Still** | The Halcyon | 900 + 900 | 1 | 12, 12, 12 m | - | - |
| **Threshold** | The Halcyon | 3000 + 3000 | 1 | 20, 16, 16 m | - | - |
| **Open Threshold** | The Halcyon | 3000 + 3000 | 1 | 20, 16, 16 m | - | - |
| **Reliquary** | The Halcyon | 1200 + 1200 | 1 | 14, 14, 10 m | - | - |
| **Vigil** | The Halcyon | 450 + 450 | 1 | 4, 4, 6 m | - | both: siege, 75, 0.9 s, 65 m |
| **Font** | The Halcyon | 600 + 600 | 1 | 5, 5, 5 m | - | - |
| **Scriptorium** | The Halcyon | 1650 + 1650 | 1 | 15, 15, 12 m | - | - |
| **Conclave** | The Halcyon | 1500 + 1500 | 1 | 15, 15, 13 m | - | - |
| **Choir** | The Halcyon | 1500 + 1500 | 1 | 15, 15, 15 m | - | - |
| **Blind Chapel** | The Halcyon | 1500 + 1500 | 1 | 13, 13, 13 m | - | - |
| **Foundry** | The Halcyon | 2700 + 2700 | 1 | 24, 20, 14 m | - | - |
| **Pattern Loft** | The Halcyon | 1500 + 1500 | 1 | 15, 15, 12 m | - | - |
| **Sky Arch** | The Halcyon | 3600 + 3600 | 1 | 26, 20, 24 m | - | - |
| **High Observatory** | The Halcyon | 1500 + 1500 | 1 | 17, 17, 20 m | - | - |

## The openings of the AI against the clock

Played by the script, with nobody attacking. Losses and studies are guesses in it.

| Opening | Side | Second claim | Last step stands | Army supply at minute 5, 10, 15, 20 | What stood when |
|---|---|---|---|---|---|
| **Two gates** | The Outfit | 5:16 | 8:48 | 8, 23, 48, 68 | Bunkhouse 0:30, Gas Rig 1:01, Muster Hall 1:40, Workshop 2:05, Double Shift 2:46, Fitting Shop 4:53, Motor Works 7:53, Lift Pad 8:48 |
| **Rolling gate** | The Outfit | 5:33 | 10:05 | 11, 22, 46, 61 | Bunkhouse 0:30, Gas Rig 1:01, Muster Hall 1:40, Motor Works 3:13, Workshop 4:30, Fitting Shop 8:26, Lift Pad 9:27, Proving Shop 10:05 |
| **Night work** | The Outfit | 6:57 | 11:19 | 11, 17, 43, 51 | Bunkhouse 0:30, Gas Rig 1:01, Muster Hall 1:40, Motor Works 3:13, Workshop 3:57, Lift Pad 4:10, Fitting Shop 7:16, Reactor Hall 11:19 |
| **Fortress** | The Outfit | 3:14 | 11:04 | 7, 17, 50, 73 | Bunkhouse 0:30, Muster Hall 1:40, Gas Rig 2:17, Fitting Shop 3:09, Fortified Office 5:49, Workshop 6:02, Motor Works 6:33, Proving Shop 7:43, Lift Pad 8:13, Reactor Hall 11:04 |
| **On foot** | The Outfit | 3:49 | 5:49 | 6, 37, 55, 70 | Bunkhouse 0:30, Gas Rig 1:01, Muster Hall 1:40, Workshop 2:05, Double Shift 3:33, Fitting Shop 5:49 |
| **Flood** | The Glut | 3:44 | 8:10 | 7, 24.5, 31, 31 | Siphon 1:04, Wallow 1:10, Bloat Pit 4:04, Churn 6:42, Deep Nest 7:25, Needle Den 8:10 |
| **Three nests** | The Glut | 1:59 | 9:39 | 0, 38, 74, 75 | Siphon 1:39, Wallow 2:14, Churn 4:50, Grit Den 4:56, Deep Nest 6:00, Needle Den 7:14, Meddling Pit 7:54, Great Nest 9:39 |
| **Skimmers** | The Glut | 3:19 | 9:38 | 7, 21, 33.5, 55.5 | Siphon 0:34, Wallow 1:10, Deep Nest 7:11, Roost 8:56, Churn 9:38 |
| **Undercroft** | The Glut | 3:09 | 12:35 | 2, 22, 46, 60 | Siphon 0:34, Wallow 1:10, Grit Den 3:33, Deep Nest 6:26, Needle Den 7:11, Churn 8:20, Undercroft 8:58, Meddling Pit 9:20, Great Nest 11:25, Hunger Pit 12:35 |
| **Wet feet** | The Glut | 3:19 | 8:09 | 6.5, 22, 47, 62.5 | Siphon 0:34, Wallow 1:10, Bloat Pit 4:13, Deep Nest 7:22, Needle Den 8:07, Churn 8:09 |
| **Four Thresholds** | The Halcyon | 7:29 | 8:03 | 6, 18, 32, 54 | Spindle 0:25, Still 0:56, Threshold 1:35, Scriptorium 2:30, Conclave 8:03 |
| **Blind Chapel** | The Halcyon | 5:55 | 10:07 | 8, 16, 40, 56 | Spindle 0:25, Still 0:56, Threshold 1:35, Scriptorium 2:30, Conclave 3:25, Blind Chapel 7:35, Foundry 10:07 |
| **Sky Arch** | The Halcyon | 6:01 | 10:11 | 6, 17, 35, 48 | Spindle 0:25, Still 0:56, Threshold 1:35, Scriptorium 2:30, Sky Arch 3:41, Reliquary 10:08, High Observatory 10:11 |
| **Long table** | The Halcyon | 3:14 | 10:46 | 2, 14, 54, 70 | Spindle 0:25, Threshold 1:35, Still 2:14, Scriptorium 3:09, Reliquary 3:34, Foundry 6:02, Pattern Loft 8:16, Sky Arch 9:41, High Observatory 10:46 |

## Rules of the whole game

| Part | Name | Value |
|---|---|---|
| Match | players each side | 24 |
| Match | lobby seconds | 60 |
| Match | halls gone seconds | 90 |
| Match | claims dry minutes | 35 |
| Match | halls fail minutes | 45 |
| Match | halls fail percent a minute | 6 |
| Match | halls fail more each minute | 2 |
| Match | halls fail fewer claims factor | 1.5 |
| Match | last call most seconds | 270 |
| Match | halls safe minutes | 5 |
| Match | halls safe sinks minutes | 2 |
| Match | give up votes percent | 70 |
| Economy | start ore | 200 |
| Economy | start vapour | 0 |
| Economy | start workers | 6 |
| Economy | ore a worker minute | 75 |
| Economy | vapour a worker minute | 75 |
| Economy | load ore | 25 |
| Economy | load vapour | 25 |
| Economy | trip seconds | 20 |
| Economy | ore workers a claim | 4 |
| Economy | vapour workers a claim | 2 |
| Economy | claim ore | 6000 |
| Economy | claim vapour | 3000 |
| Economy | rich percent | 150 |
| Economy | most workers | 18 |
| Economy | most supply | 160 |
| Economy | most army bodies | 67 |
| Economy | paid back when cancelled percent | 100 |
| Economy | paid back when sold percent | 50 |
| Pay | start | 150 |
| Pay | each minute | 40 |
| Pay | of each load percent | 5 |
| Pay | for harm percent | 25 |
| Pay | last hit percent | 0 |
| Pay | for mending percent | 15 |
| Pay | for healing percent | 15 |
| Pay | for a carried load | 10 |
| Pay | for first sight of a building | 25 |
| Pay | for a charge at the works | 150 |
| Pay | for holding a light | 100 |
| Pay | for leading each minute | 60 |
| Pay | for riding as gunner percent | 50 |
| Pay | vapour counts | 1.5 |
| Pay | most | 2000 |
| Pay | tasks most a minute | 60 |
| Pay | to a friend most a minute | 200 |
| Dying | back seconds | roughneck 8, nipper 5, duelist 14 |
| Dying | back far from home extra | 0 |
| Dying | lost pay percent | 0 |
| Dying | left on the ground percent | 30 |
| Dying | safe seconds after | 2 |
| Behind | bounty most percent | 60 |
| Behind | from worth ratio | 1.3 |
| Behind | builds faster percent | 25 |
| Behind | free worker each seconds | 30 |
| Leading | idle asks seconds | 60 |
| Leading | idle replaced seconds | 15 |
| Leading | vote seconds | 20 |
| Leading | vote needs percent | 60 |
| Leading | queue most | 5 |
| Leading | groups | 10 |
| Sight | own eyes metres | 250 |
| Sight | own eyes early metres | 1.5 |
| Sight | own eyes early seconds | 0.2 |
| Sight | map after seconds | 0.3 |
| Sight | remembered seconds | 4 |
| Sight | hidden shimmer metres | 5 |
| Sight | hidden warning metres | 10 |
| Sight | below an edge metres | 2.5 |
| Sight | shooting shows seconds | 2 |
| Sight | grass metres | 12 |
| Sight | smoke metres | 4 |
| Sight | watch post metres | 60 |
| Sight | watch post take seconds | 5 |
| Sight | listening mast metres | 150 |
| Sight | detector metres | flak post 70, puffer 70, vigil 65, gawker 80, witness 80, tinker 70, scan 22 |
| Buildings | burns below percent | 33 |
| Buildings | burns a second percent | 0.4 |
| Buildings | begins with health percent | 10 |
| Buildings | works harm percent | 300 |
| Buildings | hall most percent a second | 2.5 |
| Buildings | works most percent a second | 6 |
| Buildings | charge damage | 2800 |
| Buildings | charge seconds | 25 |
| Buildings | charge lifted seconds | 5 |
| Buildings | mending costs percent | 25 |
| Buildings | hall mended most percent a second | 0.8 |
| Buildings | apart metres | 6 |
| Buildings | from ore metres | 12 |
| Buildings | steepest | 0.12 |
| Supports | mulch a nest metres | 40 |
| Supports | mulch grows a second | 0.5 |
| Supports | mulch dries a second | 0.25 |
| Supports | mulch speed percent | 130 |
| Supports | mulch heals a second | 3 |
| Supports | field spindle metres | 32 |
| Supports | field sanctum metres | 30 |
| Supports | shields begin after | 6 |
| Supports | shields a second | 12 |
| Supports | grubs a nest each seconds | 11 |
| Supports | grubs a nest most | 3 |
| Supports | grubs a nest most with matrons | 19 |
| Supports | eggs for people each seconds | 12 |
| Supports | eggs for people most | 4 |
| Moving | run percent | 135 |
| Moving | crouch percent | 50 |
| Moving | crouch spread percent | 60 |
| Moving | jump metres | 1.1 |
| Moving | fall unhurt metres | 6 |
| Moving | fall harm a metre | 8 |
| Moving | backwards percent | 70 |
| Moving | band supply | 12 |
| Harm | rounds | 100, 70, 35, 25, 8 |
| Harm | shells | 45, 100, 100, 90, 18 |
| Harm | blades | 100, 75, 50, 50, 15 |
| Harm | fire | 130, 50, 30, 25, 15 |
| Harm | bile | 100, 100, 80, 70, 18 |
| Harm | beams | 60, 100, 130, 150, 20 |
| Harm | siege | 100, 100, 100, 100, 80 |
| Harm | armour point percent | 5 |
| Harm | armour most percent | 50 |
| Harm | head percent | 150 |
| Harm | back of a hull percent | 140 |
| Harm | side of a hull percent | 115 |
| Harm | friends percent | 0 |
| Harm | friends siege percent | 50 |
| Guns | half as strong at percent | 150 |
| Guns | rounds spread degrees | 0.8 |
| Guns | kick degrees a shot | 0.05 |
| Guns | aiming speed percent | 60 |
| Control | free after seconds | 6 |
| Control | frozen people seconds | 5 |
| Bodies | players | 48 |
| Bodies | workers a side | 18 |
| Bodies | army a side | 67 |
| Bodies | free companions below | 45 |
| Bodies | come and go a side | 16 |
| Bodies | hang there a side | 18 |
| Bodies | taken over a side | 6 |
| Bodies | clauses of people a side | 6 |
| Friendly_harm | goes back above | 300 |
| Friendly_harm | goes back percent | 10 |
| Room_for_people | most bought a side | 70 |
| Room_for_people | most bought a person | 8 |
| Room_for_people | percent | 10 |
| Room_for_people | most | 12 |
