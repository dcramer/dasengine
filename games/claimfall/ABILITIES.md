# Abilities and studies

Written by `python3 -I games/claimfall/numbers.py` from `abilities.toml` and `studies.toml`. Do not edit.

- **Takes** is how long everybody can see or hear it coming. **Wait** is until the next one.
- Every ability has an answer that needs no other ability. The script refuses one without.
- Energy: 200 at most, 50 at birth, 0.8 a second.

## The Outfit

| Ability | Who, and the key | Price | Wait | Reach | Takes, lasts | What it does | What to do against it |
|---|---|---|---|---|---|---|---|
| **Torch** | Rigger: hold left | none | - | 3 m | -, - | Mends 24 health a second on a machine and 40 on a building of the Outfit, 12 on those of friends of another faction. Builds as fast as one worker. Costs the treasury a quarter of the price for full health. The second torch on one target counts 70%, each further one 50% | Shoot the rigger |
| **Carry ore** | Rigger, Nibbler, Votive: F | none | - | 3 m | 6 s, - | Takes 25 ore from a vein, in a place that a worker would have, or in 1 s from a load that fell. Brought to a hall it goes to the treasury, and 10 pay to whoever carried it | Whoever carries runs 20% slower and drops the load when he dies |
| **Set a clause**<br>*Needs a Motor Works* | Rigger: Q | 100 pay | 20 s | 3 m | 2 s, - | Puts down one clause that digs in at once. Two for each player and six for the side at most. It uses 2 supply. The leader can dig it up | Detectors. It cannot be moved |
| **Grenade** | Roughneck: Q | none | 14 s | 35 m | 1.6 s, - | 90 siege in the middle, 30 at its edge, 6 m across the edge. Bounces, and lies there for a moment | Walk away from it |
| **Pep shot**<br>*Needs Pep shot* | Roughneck, Breaker: E | 20 health, a breaker 40 | 11 s | - | 0.3 s, 11 s | Moves and fires 50% faster. Cannot kill whoever takes it: not possible below 30 health | Fall back until it is over, then return |
| **Jump jets** | Skipjack: space twice | none | 3 s | - | -, 1.4 s | Rises up to 18 m and steers in the air. Gets up any cliff | Shoot it in the air, where it cannot turn quickly |
| **Bounce bomb** | Skipjack: Q | none | 14 s | 30 m | 1.2 s, - | 10 damage, and throws everybody within 5 m 8 m away, friends too. Not hulls, not huge bodies | Stand with your back to a wall |
| **Stitch** | Skipjack: self | none | - | - | 7 s, - | Heals 10 a second after 7 seconds without giving or taking harm | Hit it once every 7 seconds |
| **Long shot** | Auditor: Q | 50 energy | 1 s | 110 m | 1.4 s, - | 170 damage that armour does not lessen, only to bodies that are not machines. A line of light shows who is aimed at | Break the line of sight within 1.4 s |
| **Write-off** | Auditor: E | 75 energy | 1 s | 90 m | 0.4 s, - | Within 6 m of where it lands: takes 200 shield and all energy, and shows hidden bodies for 5 s | Spread out. Go in while the auditor has no energy |
| **Hide**<br>*Needs Plain clothes* | Auditor: V | 25 energy, then 0.9 a second | 5 s | - | 0.8 s, - | Hidden, see RULES. Shooting shows it for 1.5 s | Detectors |
| **The light** | Auditor: hold X | none | - | 110 m | 10 s, - | Calls the Final Notice of a bureau. See RULES, Final Notice | Kill the auditor, or stand in the line of the light for 2 s |
| **Stand up** | Scorcher, Stoker: X | none | 1 s | - | 2.5 s, - | Turns a Scorcher into a Stoker and back. Needs a Proving Shop. Health keeps its part of the whole | Hit it while it changes: it does not shoot |
| **Dug in** | Clause: self | none | 29 s | 35 m | 3 s, - | Hidden as long as it is dug in. Picks the first body within 35 m, beeps for 1.5 s with a red line, then a missile: 205 siege to it and 65 to all within 5 m, friends too. Visible while it loads for 29 s | Send one cheap body first, run at the enemy's own line with the missile, or see it with a detector |
| **Lock on** | Lasso: Q | none | 18 s | 45 m | 1 s, 14 s | 400 damage over 14 s to one target, up to 90 m away, while the Lasso drives. Ends when the target is out of sight for 1.5 s | Get behind something. Smoke breaks it |
| **Plant** | Anvil: X | none | 1 s | - | 3.2 s, - | The other form, with its own numbers: 200 m of reach, not nearer than 25 m, cannot move. The gunner sees a map from above, and hits only what the side sees. A shell flies for 1.4 s and whistles. Friends are hit as well | Get within 25 m, come by air, or drop somebody on top of it |
| **Rack** | Overtime: X | none | 1 s | - | 2.5 s, - | Against ships: from many small rockets (30 to three) to one large pair (120 shells every 1.4 s to one) | Come with the other kind of ship |
| **Land and walk** | Turncoat: X | none | 1 s | - | 2.2 s, - | From fighter to walker and back. Needs flat land without walls for 6 m around. Falls the last metres unhurt | Shoot it while it changes: it does nothing else |
| **Heal beam** | Medlift: hold left | 1 energy for 12 health | - | 25 m | -, - | Heals 36 a second, one body that is not a machine | Shoot whoever is healed together, or the Medlift |
| **Burners** | Medlift: Q | none | 14 s | - | -, 4 s | Speed 28 to 42 m/s | Fighters are still faster |
| **Second front** | Medlift: self | none | 8 s | - | -, - | A dead player of the side may come back inside it, one each 8 seconds, as a roughneck, if it was not hit for 4 seconds | Hit it now and then |
| **Draw the circle** | Picket: X | none | 1 s | 80 m | 3.5 s, - | Stands still in the air and holds a circle of 9 m on the ground, up to 80 m away. Hits everything of the enemy in it, one after the other. The edge glows for all to see | Leave the circle, or come with fighters |
| **Little helper** | Tinker: Q | 50 energy | 1 s | 15 m | 1 s, 12 s | A turret with 300 health: 40 rounds twice a second, 45 m, up and down | Leave for 12 seconds |
| **Jam**<br>*Needs Jammer* | Tinker: E | 75 energy | 1 s | 60 m | 0.8 s, 8 s | One machine cannot move or shoot, and its crew hears hold music. No effect on creatures. Then nothing can jam, hold or lift it for 6 s | The crew can climb out and defend it. Friends keep others away |
| **Rust rocket** | Tinker: V | 75 energy | 1 s | 70 m | 3 s, 20 s | Everybody within 6 m of whom it follows loses 3 armour and 1 for each step of plates | Whoever is followed runs away from the others |
| **Hide**<br>*Needs Lights out* | Nightshift: V | 25 energy, then 0.9 a second | 5 s | - | 0.8 s, - | Hidden. Shooting shows it for 1 s | Detectors |
| **Overdrive**<br>*Needs Overdrive* | Nightshift: Q | none | 12 s | - | -, 4 s | Speed 25 to 40 m/s | Stand where it has to leave |
| **Golden handshake**<br>*Needs Golden handshake* | Chairman: hold right (captain) | none | 100 s | 100 m | 3 s, - | One shot of 900 siege at one large target. The ship stands still, lights go out all over it and a horn sounds | Shields, or break the line of sight. Everybody gets 3 s |
| **Relocation** | Chairman: V (helm) | none | 100 s | - | 4 s, - | Jumps to any place on the map that the side sees now, or to a hall. Takes nobody along who is not inside | Harm of 600 within the 4 s stops it, and the wait begins |
| **Sink** | Bunkhouse: leader | none | 1 s | - | 1.5 s, - | Goes down until its roof is level with the ground, and everybody can walk and drive over it. Up again the same way, not while an enemy stands on it | Stand on it |
| **Loopholes** | Pillbox: F | none | - | - | 0.6 s, - | Four people shoot from inside, +8 m of reach. They come out with 50% health at most when it falls | Shells and siege from afar, poppers at the wall |
| **Fly away** | Site Office, Muster Hall, Motor Works, Lift Pad: leader | none | 5 s | - | 6 s, - | The hall flies at 5 m/s and makes nothing. Whoever is inside is put out first. Add-ons stay, and any hall that lands beside one owns it. Flying halls count as standing for winning | Fighters and flak |

### Studies of the outfit

| Study | Where, and what it needs | Ore, vapour | Seconds | What it does exactly |
|---|---|---|---|---|
| **Rounds I to III** | Fitting Shop; Fitting Shop, with a Proving Shop | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | Roughnecks, breakers, skipjacks and auditors: +8% damage for each level |
| **Plates I to III** | Fitting Shop; Fitting Shop, with a Proving Shop | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | People on foot: +1 armour for each level |
| **Heavy rounds I to III** | Proving Shop | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Vehicles: +8% damage for each level |
| **Ship guns I to III** | Proving Shop | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Ships and turncoats in both forms: +8% damage for each level |
| **Hull plates I to III** | Proving Shop | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Vehicles and ships: +1 armour for each level |
| **Long barrels** | Fitting Shop | 100, 100 | 85 | Flak Post reach 85 to 100 m, Fortified Office 60 to 72 m |
| **Poured walls** | Fitting Shop | 150, 150 | 150 | All buildings +2 armour. Pillboxes hold 6 instead of 4 |
| **Pep shot** | Workshop of a Muster Hall | 100, 100 | 150 | Opens the ability Pep shot for roughnecks and breakers |
| **Riot plate** | Workshop of a Muster Hall | 100, 100 | 120 | Roughnecks +20 health. Harm from the front third is 30% less while they do not run |
| **Tar shells** | Workshop of a Muster Hall | 50, 50 | 65 | What a breaker hits moves 40% slower for 1.5 s. Not huge bodies |
| **Hot mix** | Workshop of a Motor Works | 100, 100 | 120 | Scorcher +12 and stoker +15 damage against light bodies |
| **Quick dig** | Workshop of a Motor Works, with a Proving Shop | 75, 75 | 120 | Clauses dig in after 1 s instead of 3, and choose a target 5 m further away |
| **Quick change** | Workshop of a Motor Works, with a Proving Shop | 100, 100 | 120 | Scorcher, turncoat and Overtime change form in half the time |
| **Tight rope** | Workshop of a Motor Works | 100, 100 | 150 | Lasso hold: 520 damage over its time instead of 400 |
| **Lights out** | Workshop of a Lift Pad | 100, 100 | 120 | Opens Hide for nightshifts |
| **Overdrive** | Workshop of a Lift Pad | 125, 125 | 150 | Opens Overdrive for nightshifts |
| **Jammer** | Workshop of a Lift Pad | 50, 50 | 85 | Opens Jam for tinkers |
| **Night nurse** | Reactor Hall | 100, 100 | 75 | Medlift energy at birth 50 to 100, and it fills half as fast again |
| **Long fence** | Reactor Hall | 150, 150 | 120 | Picket circle: reach 100 to 125 m |
| **Golden handshake** | Reactor Hall | 150, 150 | 150 | Opens Golden handshake for chairmen |
| **Plain clothes** | Audit Bureau | 150, 150 | 130 | Opens Hide for auditors |

## The Glut

| Ability | Who, and the key | Price | Wait | Reach | Takes, lasts | What it does | What to do against it |
|---|---|---|---|---|---|---|---|
| **Become a building** | Nibbler: Q | the building | - | - | 2 s, - | A nibbler on mulch turns into the building that the leader wants there. A player hatches from the nearest Nest after 5 s, for nothing | Hit the building while it grows. It begins with a tenth of its health |
| **Burrow**<br>*Needs Burrow* | All of the Glut that walks: X | none | 1 s | - | 1.2 s, - | Hidden and still. Cannot attack. Not on rock or metal floors | Detectors. What digs in leaves loose earth that a sharp eye sees within 6 m |
| **More grubs** | Matron: Q | 25 energy | 1 s | 6 m | 2 s, 29 s | 3 grubs at that Nest after 29 s. The wait of several matrons adds up in a row, and nothing is lost | Hunt matrons |
| **Mulch bulb** | Matron: E | 25 energy | 1 s | 3 m | 2 s, - | A bulb that spreads mulch over 12 m. Each bulb plants one more by itself within 10 m, once | Bulbs have 150 health. Detectors show them under the mulch |
| **Dig in** | Underbite: X | none | 1 s | - | 1.8 s, - | Hidden and still, and only then its spikes work. Needs no study | Detectors, or anything that flies |
| **Nurse** | Matron: hold right | 50 energy | 1 s | 30 m | 0.4 s, 5 s | Heals 250 over 5 s, creatures and buildings of the Glut | Kill the matron first |
| **The pack** | Nipper: self | none | - | - | -, - | A bought nipper comes with three more. They stay within 8 m, bite what the player bites and dig in together. If the player dies he goes on in the next one | Fire |
| **Up the wall** | Nipper, Popper: space at a wall | none | - | - | -, 2 s | Runs up walls and cliffs of up to 10 m | Hold the edge from above |
| **Grow into** | Nipper, Gritback, Needler, Clinger, Drifter: hold X, or leader | what the next body costs more | - | - | -, - | A cocoon with 200 health and 5 armour, where one stands. Nipper to popper, gritback to lobber, needler to underbite, clinger to downpour, drifter to gawker. Takes as long as TREE says | Break the cocoon. Then the body is gone, and the pay too |
| **Spit** | Nipper: hold right | none | - | 30 m | -, - | Only people have it, and only against flyers: 14 bile every 0.8 s. Too little to win, enough to not stand there helpless | Fly on |
| **Burst** | Popper: left | its life | - | 3 m | -, - | 110 fire to all within 3.5 m, and 240 to buildings. Bursts as well when it is shot | Shoot it from more than 4 m away. Send one ahead |
| **Lick wounds** | Gritback: self | none | - | - | -, - | Heals 14 a second dug in | Detectors |
| **Bile** | Lobber: Q | none | 10 s | 75 m | 2.2 s, - | 180 siege within 3 m where a ring shows it 2.2 s before. Breaks domes and walls of force at once | Move out of the ring |
| **Fever**<br>*Needs Fever* | Needler: Q | none | 12 s | - | -, 3.5 s | Cannot be slowed or held, and shoots 50% faster | Hold them after it |
| **Seedlings** | Sower: left | none | 27 s | 90 m | 0.6 s, 18 s | Two seedlings, 70 health, 12 m/s, 18 blades every 0.6 s. One is steered, the other follows. The plain weapon in numbers.toml is what they do on average | Fire. The sower has nothing else |
| **Hold down** | Meddler: Q | 75 energy | 1 s | 65 m | 1.2 s, 6 s | Whoever stands within 5 m cannot move or turn away. Players can still look and shoot. Light on the ground shows the place | Leave the light. Whoever is held is free after 6 s, and then nothing can take his body from him for 6 s |
| **Borrowed mind**<br>*Needs Borrowed mind* | Meddler: E | 100 energy | 1 s | 50 m | 1.5 s, 8 s | Plays one enemy for 8 s: a bot, or a machine with everybody in it. A player on foot is only pushed into shooting at nobody, and never loses his screen. The meddler stands still, and the line shows who does it | Kill the meddler, or get out of its sight before the line is made |
| **Spore cloud** | Meddler: V | 75 energy | 1 s | 50 m | 1 s, 10 s | Cloud of 7 m. Whoever is in it takes 25% more harm from needles | Leave the cloud |
| **Leaping shot** | Skimmer: self | none | - | - | -, - | The shot leaps on to two more within 8 m, with a third and a ninth of its harm | Spread out |
| **Acid** | Clinger: hold right | none | - | 12 m | 1 s, - | Hangs over a building and does 60 a second to it, for as long as it stays | Flak, or anybody who can shoot up |
| **Drips** | Downpour: self | none | 1.8 s | 95 m | -, 6 s | Each shot leaves a crawling patch of 3 m for 6 s that bites for 12 a second whoever stands in it. A patch on the ground, no bodies | Step out of the patch, and send something that flies |
| **Tongue** | Yanker: Q | 75 energy | 1 s | 65 m | 0.6 s, - | Pulls one body or machine to 5 m in front of it. A planted one stays planted, wherever it lands. Huge bodies come only halfway | Stand behind something solid |
| **Cloud of flies** | Yanker: E | 100 energy | 1 s | 70 m | 0.8 s, 8 s | Cloud of 9 m on the ground. Whoever is in it reaches only 6 m with any weapon | Walk out of it |
| **Parasite** | Yanker: V | 125 energy | 1 s | 70 m | 0.6 s, 6 s | On one ship: 200 harm over 6 s to it and to all ships within 8 m | Fly away from the others |
| **Cannot be held** | Old Hunger: self | none | - | - | -, - | No slowing, holding, throwing, pulling or jamming | Harm. Nothing else |
| **Head down** | Old Hunger: Q | none | 12 s | 25 m | 0.6 s, 1.5 s | Runs 25 m straight at 17 m/s and throws light bodies aside. 150 to the first building | Step to the side |
| **Belly**<br>*Needs a Deep Nest* | Drifter: leader | 100, 0 | - | - | -, - | Once paid for, this drifter carries 8 places | It is slow, and its supply falls with it |
| **Slime**<br>*Needs a Deep Nest* | Drifter: leader | none | - | - | -, - | Mulch under it as long as it stays, 5 m. Blocks building for the others | Shoot it down |
| **Pull up roots** | Lash, Puffer: leader | none | 1 s | - | 9 s, - | Walks at 1.6 m/s, 4 on mulch. Does not shoot on the way. Rooting takes 9 s for a lash and 4 for a puffer | Come while it walks |
| **Through the ground** | Gullet, Mouth: F | none | - | 3 m | 1.5 s, - | In at one end, out at any other after 3 s. Everything of the Glut fits. One body leaves each 0.4 s | Kill the end. Whoever is under way comes out at the next one with half of its health |

### Studies of the glut

| Study | Where, and what it needs | Ore, vapour | Seconds | What it does exactly |
|---|---|---|---|---|
| **Claws I to III** | Churn; Churn, with a Deep Nest; Churn, with a Great Nest | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | Nippers, sowers' seedlings, Old Hunger: +8% damage for each level |
| **Needles I to III** | Churn; Churn, with a Deep Nest; Churn, with a Great Nest | 100, 100 / 150, 150 / 200, 200 | 170 / 205 / 235 | Matrons, gritbacks, lobbers, needlers, underbites: +8% damage for each level |
| **Hides I to III** | Churn; Churn, with a Deep Nest; Churn, with a Great Nest | 150, 150 / 200, 200 / 250, 250 | 170 / 205 / 235 | What walks: +1 armour for each level |
| **Wings I to III** | Any Roost; with a Deep Nest; with a Great Nest | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Skimmers, clingers, downpours: +8% damage for each level |
| **Scales I to III** | Any Roost; with a Deep Nest; with a Great Nest | 100, 100 / 175, 175 / 250, 250 | 170 / 205 / 235 | Flyers: +1 armour for each level |
| **Hot air** | Any Nest | 100, 100 | 65 | Drifter speed 6 to 14 m/s, gawker 14 to 22 |
| **Burrow** | Any Nest | 100, 100 | 105 | Opens Burrow for all that walk except the Old Hunger |
| **Quick feet** | Wallow | 100, 100 | 120 | Nipper speed 9 to 12 m/s |
| **Frenzied jaws** | Wallow, with a Great Nest | 200, 200 | 140 | Nippers bite every 0.32 s instead of 0.45 |
| **Rolling** | Bloat Pit, with a Deep Nest | 100, 100 | 105 | Popper speed 12 to 15 m/s, and +20 health |
| **Grease** | Grit Den, with a Deep Nest | 100, 100 | 120 | Gritback speed 6.5 to 8.5 m/s |
| **Tunnelling** | Grit Den, with a Deep Nest | 100, 100 | 120 | Gritbacks move at 4 m/s while dug in, and heal 14 a second more |
| **Long needles** | Needle Den | 75, 75 | 75 | Needler reach 50 to 58 m |
| **Slither** | Needle Den | 100, 100 | 95 | Needler speed 6.5 to 8 m/s |
| **Fever** | Needle Den, with a Great Nest | 100, 100 | 95 | Opens Fever for needlers |
| **Long roots** | Undercroft, with a Great Nest | 150, 150 | 85 | Underbite reach 75 to 90 m |
| **Quick roots** | Undercroft, with a Great Nest | 100, 100 | 85 | Underbites dig in after 0.8 s instead of 1.8 |
| **Borrowed mind** | Meddling Pit | 150, 150 | 120 | Opens Borrowed mind for meddlers |
| **Old hide** | Hunger Pit | 150, 150 | 120 | Old Hunger +2 armour |
| **Old legs** | Hunger Pit | 150, 150 | 65 | Old Hunger speed away from mulch 8.5 to 10.5 m/s |

## The Halcyon

| Ability | Who, and the key | Price | Wait | Reach | Takes, lasts | What it does | What to do against it |
|---|---|---|---|---|---|---|---|
| **Open** | Votive: Q | the building | - | 6 m | 1.5 s, - | A building begins to arrive in a field, and finishes by itself. The votive goes on. One hand can open any number | A building that arrives has a tenth of its health and shield, and grows with time |
| **Candle** | Votive: E | none | 60 s | 2 m | 3 s, 20 s | A field of 6 m for 20 seconds, for buildings that went dark. Nothing new can be opened in it | Break it: 60 health |
| **Parry** | Duelist: hold right | none | 4 s | - | -, 0.6 s | The first shot of rounds or shells within 0.6 s flies back at whoever fired it, with half of its harm. Not siege, not beams, not fire | Shoot late, or in long bursts |
| **Thrown blade** | Duelist: E | none | 1.6 s | 35 m | 0.2 s, - | Only people have it, and only against flyers: 40 blades. It comes back by itself | Fly on |
| **Lunge**<br>*Needs Lunge* | Duelist: Q | none | 7 s | 16 m | 0.2 s, 0.6 s | Rushes to whoever is in view, 30 blades on arrival. Not up cliffs | Put something between you |
| **Blink**<br>*Needs Blink* | Strider: Q | none | 7 s | 22 m | 0.1 s, - | Appears where it looks, also up cliffs if the place is seen. Keeps its shields as they are | Count to seven |
| **Dome** | Canopy: Q | none | 13 s | - | 0.3 s, 8 s | Dome of 7 m around it. Harm from outside to those inside does nothing to them. It takes 400 health from the dome instead. Moves with it | Walk in. Bile breaks it at once |
| **Wall of force** | Canopy: E | 50 energy | 1 s | 60 m | 0.4 s, 9 s | Solid cylinder, 5 m across and 6 m high. Shots pass over it, not through it. Huge bodies crush it | Go another way, jump, or wait 9 s |
| **False friends** | Canopy: V | 75 energy | 1 s | 40 m | 0.6 s, 30 s | Two copies of one friend that move like it and do nothing. They have its shield and take double harm. Friends see through them | Detectors show them as copies. They leave no wounds |
| **Shade** | Echo: Q | none | 25 s | - | 0.2 s, 5 s | A shade runs where you send it. At its end you choose: go there, or stay. A press ends it early. While it runs you see through its eyes and your body stands | Hit the body, or wait where the shade will end |
| **Storm**<br>*Needs Storm* | Cantor: Q | 75 energy | 2 s | 60 m | 0.6 s, 3 s | 110 fire over 3 s to all within 5 m, friends too. Two storms at one place do not add up | Leave it. Spread out before |
| **Drain** | Cantor: E | 50 energy | 1 s | 65 m | 0.4 s, - | Takes all energy of one body, and does half of it as harm | Use energy before a cantor is near |
| **Merge** | Cantor, Unseen: hold X | both bodies | - | 5 m | 6 s, - | Two who hold it near each other become a Confluence with full shields. First one walks, the second throws. If one leaves, it lasts 10 s more | Hit them during the 6 s |
| **Not there** | Unseen: self | none | - | - | -, - | Hidden at all times. A blow shows it for 0.6 s | Detectors, and storms or shells on where it must be |
| **Shadow step**<br>*Needs Shadow step* | Unseen: Q | none | 15 s | 20 m | 0.5 s, - | Appears behind the place it looks at, up to 20 m. A cold sound tells whoever stands there | Turn round |
| **Stand and watch** | Witness: leader | none | 1 s | - | 2 s, - | Stops, and sees 25% further | Detectors |
| **Lift** | Lantern: Q | none | 1 s | 20 m | 0.6 s, - | Takes a friend from the ground into its 8 places without landing, one each 0.6 s | Shoot the lantern |
| **Open the lantern** | Lantern: X | none | 1 s | - | 1.5 s, - | Stands still, and is a field of 14 m to send to. Dead players of the side may come back there, one each 8 s | Shoot it down. Whoever is arriving is gone, and paid back |
| **Barrier** | Bulwark: Q | none | 32 s | - | -, 3 s | Takes the next 300 harm. By itself at the first hit above 40 if nobody pressed it for 32 s | Begin with something small, and wait 3 s |
| **Long legs** | Pilgrim: self | none | - | - | -, - | Walks up and down cliffs of 18 m and over whatever is below 3 m. Weapons against the ground and against flyers both hit it | Fighters reach it as well |
| **Ball of light** | Bellringer: left | none | 20 s | 90 m | -, 2.1 s | Rolls for 2.1 s, steered by whoever threw it, who stands still. Then 670 siege in the middle and 200 at 5 m, and half as much again to shields. Friends too | Walk through each other in different directions. Blink. Kill the thrower: the ball ends |
| **Lift off the ground** | Kite: Q | none | 12 s | 40 m | 0.6 s, 5 s | One body or machine floats at 6 m, can do nothing, and counts as a flyer. The kite stands still and does nothing else | Hit the kite. Planted machines land unplanted |
| **Focus** | Lens: self | none | - | - | -, - | The ray does 60% at first, 100% after 2 s and 160% after 4 s on one target. The number in numbers.toml is the middle | Break the line of sight, and it begins again |
| **Align** | Lens: Q | none | 30 s | - | -, 11 s | Full strength at once and +25% against hulls and huge ones, but 40% slower | Leave for 11 s |
| **Show** | Augur: Q | 25 energy | 2 s | 60 m | 0.4 s, 15 s | Everybody within 8 m is seen by the side for 15 s, hidden or not | Leave the fight for 15 s |
| **Trap of stillness** | Augur: E | 50 energy | 1 s | 5 m | 4 s, 170 s | A hidden trap. The first enemy on foot or wheels within 5 m sets it off: all there are frozen, bots for 12 s and people for 5, and nobody can harm them | Detectors, or one body ahead of the others |
| **Burn** | Augur: hold left | 25 energy, then 1.4 a second | - | 35 m | -, - | Its weapon only works with this. The numbers are in numbers.toml | Wait until its energy is gone |
| **Swifts** | Cathedral: left (swifts) | none | - | 110 m | 1 s, - | Eight swifts in four pairs fly out, circle the target and come back. A pair is one body with 120 health and 120 shield. A new pair takes 16 s and 30 ore from the treasury. What numbers.toml says is all eight on average | Kill the swifts first, or the ship while they are out |
| **Mass recall** | Paragon: V (captain) | 50 energy | 80 s | - | 4 s, - | Everybody of the side within 14 m of a place that the captain picks appears at the Paragon | Kill them in the 4 s, they cannot move away |
| **Slow dome** | Paragon: Q (guns) | 100 energy | 1 s | 70 m | 0.6 s, 11 s | Dome of 8 m. Enemies in it move and shoot at half speed, and so do their shots | Do not follow it in |
| **Under her wings** | Paragon: self | none | - | 14 m | -, - | Friends below it, on the ground or in the air, are hidden. The Paragon is not | Detectors, or the Paragon herself |
| **Recharge** | Font: F, or self | 3 shields for 1 energy | - | 25 m | -, - | Fills 50 shield a second, one body after the other. Fonts keep energy like people | Break the Font first |

### Studies of the halcyon

| Study | Where, and what it needs | Ore, vapour | Seconds | What it does exactly |
|---|---|---|---|---|
| **Blades I to III** | Reliquary; Reliquary, with a Conclave | 100, 100 / 150, 150 / 200, 200 | 180 / 215 / 250 | What walks: +8% damage for each level |
| **Mail I to III** | Reliquary; Reliquary, with a Conclave | 100, 100 / 150, 150 / 200, 200 | 180 / 215 / 250 | What walks: +1 armour for each level |
| **Shields I to III** | Reliquary; Reliquary, with a Conclave | 150, 150 / 200, 200 / 250, 250 | 180 / 215 / 250 | All shields, also of buildings: +1 armour for each level while they last |
| **Ship lances I to III** | Scriptorium; Scriptorium, with a High Observatory | 100, 100 / 175, 175 / 250, 250 | 195 / 230 / 270 | Ships and swifts: +8% damage for each level |
| **Ship mail I to III** | Scriptorium; Scriptorium, with a High Observatory | 100, 100 / 175, 175 / 250, 250 | 195 / 230 / 270 | Ships and swifts: +1 armour for each level |
| **Open Thresholds** | Scriptorium | 50, 50 | 150 | Thresholds may turn into Open Thresholds, for nothing, in 10 s |
| **Lunge** | Conclave | 100, 100 | 150 | Opens Lunge for duelists, and duelist speed 6.5 to 7.3 m/s |
| **Blink** | Conclave | 150, 150 | 180 | Opens Blink for striders |
| **Quick glaives** | Conclave | 100, 100 | 150 | Echoes throw every 1.1 s instead of 1.6 |
| **Shadow step** | Blind Chapel | 100, 100 | 150 | Opens Shadow step for the Unseen |
| **Storm** | Choir | 200, 200 | 120 | Opens Storm for cantors |
| **Quiet engines** | Pattern Loft | 100, 100 | 85 | Witness speed 20 to 30 m/s |
| **Swift lantern** | Pattern Loft | 100, 100 | 85 | Lantern speed 28 to 36 m/s |
| **Long gaze** | Pattern Loft | 150, 150 | 150 | Pilgrim reach 75 to 95 m |
| **Long wings** | High Observatory | 150, 150 | 95 | Kite reach 50 to 65 m |
| **Hurry** | High Observatory | 100, 100 | 85 | Lens speed 26 to 34 m/s |
| **Stone arrows** | High Observatory | 150, 150 | 150 | Longbow +60% damage against buildings |

## Calls of the leader

| Ability | Who, and the key | Price | Wait | Reach | Takes, lasts | What it does | What to do against it |
|---|---|---|---|---|---|---|---|
| **Scan** | Uplink Office: leader | 50 energy | 1 s | - | 1 s, 10 s | Shows 22 m around any place for 10 s, hidden bodies too. The enemy sees the light | Leave the light |
| **Loaner** | Uplink Office: leader | 50 energy | 1 s | - | 4 s, 90 s | A hauler falls from the sky and brings 250 ore in 90 s, beyond the four places of a claim. 5 or more riggers are not needed for it | It has 120 health |
| **Extra supply** | Uplink Office: leader | 50 energy | 1 s | - | 5 s, - | One Bunkhouse gives 8 more, once and for good | Break that Bunkhouse |
| **Drop pod** | Lift Pad: a dead player | 100 pay | 60 s | - | 6 s, - | Come back wherever the side sees now, not within 40 m of a hall of the enemy. Everybody hears it, and sees the ring | Wait at the ring |
| **Mouth** | Gullet: leader | 75, 75 | 14 s | - | 12 s, - | A Mouth comes up at any place that the side sees now, without mulch and without a nibbler, but not within 25 m of a building of the enemy. The ground shakes for 40 m around, and it has all of its health only at the end | Break it in the 12 s |
| **Watch post** | Roughneck, Nipper, Duelist: self | none | - | 8 m | 5 s, - | Standing at a watch post with no enemy there takes it. The side sees 60 m around it, until the enemy takes it. Anybody on the ground can do it | Stand there yourself |
| **Dinner bell** | Great Nest: leader | 0, 100 | 60 s | - | 1 s, 20 s | All mulch heals twice as fast | Fight away from mulch for 20 s |
| **Haste** | Sanctum: leader | 50 energy | 1 s | - | 0.5 s, 30 s | One building works 50% faster for 30 s. Vigils and Fonts too | None. Hunt the energy: it comes from Sanctums |
| **Recall** | Sanctum: leader | 50 energy | 130 s | - | 4 s, - | Everybody within 8 m of a place appears at that Sanctum. A player can refuse with one key | Kill them within the 4 s |
| **Send** | Open Threshold: leader, or a player who buys | the body | - | - | 16 s, - | The body appears in any field that the side sees. In 4 s if a Sanctum or Threshold stands within 25 m. Takes double harm while it arrives | Break the spindle or the lantern. Whoever is arriving is gone, and paid back |
