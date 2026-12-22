# The rules

How each mechanic works, with its states and its edge cases, so that two people who build it independently build the same game. Written 2026-12-21, before any code.

- **Numbers** live in `rules.toml`, `numbers.toml`, `buildings.toml`, `abilities.toml` and `studies.toml`. They are repeated here where the text needs them. **If they differ, the files are right.**
- [NUMBERS](NUMBERS.md) and [ABILITIES](ABILITIES.md) show them as tables.
- *Side* is a team. *Leader* is whoever leads, person or AI. *Body* is anything that moves.

| Part | |
|---|---|
| [1. A match](#1-a-match) | From joining to the end |
| [2. Coming back and buying](#2-coming-back-and-buying) | Free body, buying, places |
| [3. Money](#3-money) | Treasury, pay, workers, claims |
| [4. Supply](#4-supply) | Who may take it, what happens without |
| [5. Buildings](#5-buildings) | Placing, growing, mending, falling |
| [6. Halls from inside](#6-halls-from-inside) | Gates, works, charges |
| [7. Making bodies](#7-making-bodies) | Queues, grubs, sending |
| [8. Studies](#8-studies) | What counts when |
| [9. Harm](#9-harm) | Order of the sum, friends, splash |
| [10. Shields, healing, energy](#10-shields-healing-energy) | |
| [11. Seeing and hiding](#11-seeing-and-hiding) | Sight, high ground, detectors |
| [12. Moving](#12-moving) | On foot, cliffs, being held or thrown |
| [13. Vehicles, ships, crews](#13-vehicles-ships-crews) | Seats, stealing, wrecks |
| [14. Bodies that change](#14-bodies-that-change) | Second forms, burrowing, growing, merging |
| [15. Ground that belongs to somebody](#15-ground-that-belongs-to-somebody) | Mulch and fields |
| [16. Leading](#16-leading) | Orders, tasks, votes, bands |
| [17. Large weapons](#17-large-weapons) | Final Notice, handshake, Paragon |
| [18. People who leave, sleep or spoil it](#18-people-who-leave-sleep-or-spoil-it) | |
| [19. What wins when two rules meet](#19-what-wins-when-two-rules-meet) | |

## 1. A match

| State | Until | What is possible |
|---|---|---|
| **Gathering** | 60 s, or all people are ready | Walk about in an empty base, vote for the map and for the leader, pick a faction for the side |
| **Counting** | 5 s | Everybody stands at home. No weapons |
| **Playing** | A side has lost | Everything |
| **Last call** | 90 s, with pauses | A side without a main hall. See below |
| **After** | 45 s | The board, the two trees side by side, vote for a rematch |

- **Main hall** means a Site Office, Nest or Sanctum, and whatever grew out of one. *What grew out of another counts as that one too, everywhere in these rules.*
- **Factions:** each side votes in the first 40 seconds of gathering. A tie is decided by the seed of the match. Both sides may take the same.
- **Sides** are filled so that people and skill are even, friends together. Bots fill the rest. Nobody can choose the fuller side.
- **At the start** each side has one main hall, 6 workers and 200 ore, and the Glut one drifter. That leaves 9 supply free, or 8 for the Glut. The free body is always open, also before a Muster Hall, Wallow or Threshold stands: people then come out of the main hall.
- **The first main hall is safe at first.** Until minute 5 it does not fall below half of its health, and its gate stays shut for enemies. From 5 to 7 that floor sinks evenly to nothing. So a rush can kill workers and break other buildings, but nobody wins by 23 people at one wall. A light on the hall shows the floor.

### Last call

- Begins when the last main hall of a side falls. A Site Office that flies counts as standing.
- That side gets 90 s, a marker for every worker, and one main hall for the treasury's price, or for whatever is in it if that is less. Only one can be under way.
- **The clock stands still only while that hall really grows.** If its rigger leaves or its field is gone, it goes on. All pauses together last 180 s at most, so a last call never takes longer than 270 s.
- Broken or stopped: only what was really paid comes back, and the clock goes on from where it was.
- **People come back near a living worker** whom they choose, no closer than 40 m to an enemy. Without a worker nobody comes back.
- The other side sees the count, not the place. Its music changes.
- The side loses when the clock ends, or at once if it has neither a worker nor a way to make one.

### Other ends

| What happens | Result |
|---|---|
| Both sides lose their last main hall in the same tick | Both get a last call. If both end together, the side that did more harm to halls wins |
| Minute 45 | All halls lose health: 6% in the first minute, 2% more in each one after it. So a full one falls after 8 minutes. For the side with fewer claims half as fast again. Nobody can mend halls any more, and a new one begins with the same loss |
| So at the latest | A match is over before minute 58, last call included |
| 70% of the people on a side vote to give up, from minute 10 on | They lose. Bots do not vote. With fewer than three people, all of them must agree |
| All people of both sides have left | Bots play on. After 3 minutes without anybody the match ends without a result |

## 2. Coming back and buying

**States of a player:** choosing, waiting, coming out, alive, dead, watching. A person is never without something to do for longer than 14 seconds.

| Faction | Free body | Back after | Comes out of |
|---|---|---|---|
| The Outfit | Roughneck | 8 s | Any Muster Hall, any main hall, a Medlift that was not hit for 4 s, a drop pod for 100 pay |
| The Glut | Nipper with one companion | 5 s | Any Nest, Mouth or matron. **It never uses a grub** |
| The Halcyon | Duelist | 14 s | Any Threshold, any main hall, an open lantern |

- A free nipper brings its companion only while the army has fewer than 45 bodies. Above that it comes alone.
- The place is chosen on the map while waiting. The last choice stays until it is gone. Then the nearest to it counts.
- A place under attack is shown in red, with the number of enemies near it. One may still choose it.
- **Safe** for 2 s after coming out, or until one shoots, whatever comes first. Friends cannot stand in the door: they are pushed aside.
- A place falls while somebody waits there: he chooses again, and his time goes on.
- A bot of the army never takes a place that a person wants.

**Buying a body**

1. Within 12 m of the counter of the hall that makes the body, or on the screen after dying.
2. It needs what the tree needs, pay, supply, and one of **four benches for people** in each hall. The benches run beside the leader's queue and never wait for it. An Open Threshold has them too, each with its own wait. The Glut has **eggs for people** instead: each Nest lays one every 12 s, up to 4, and the leader cannot use them.
3. Pay and supply go at once. The body is made in its normal time, less what one waited anyway.
4. Alive, one keeps playing the old body until the new one is ready. `H` swaps, from anywhere within 40 m of that hall, or by itself after dying. It waits 60 s at the gate, then a bot drives it to a safe place and waits for you there.
5. The hall falls before it is done: pay and supply come back in full.
6. **Selling back** at the counter: half of what was paid, by its health. Only bodies that were bought with pay.

**What happens to the old body** when somebody swaps: a free one is gone. A bought one becomes a bot of the army and keeps its supply, if there is room. Else it is sold for half. The leader cannot order it for 20 s, so that one can come back to it.

**How much people may hold:** bodies that people bought take 70 supply of a side at most, and 8 for each person. Those that they swapped away and that fight on as bots still count for whoever bought them.

**Playing a body of the army.** So that nobody without pay is left with only a rifle, a person can take over a bot of the army:

- only instead of coming back, after the same wait, and only a bot within 40 m of a place where one could come back. So it saves no way
- not a worker, not what only bots can play, not what the leader has locked. Six on a side at once
- it stays the army's, with its supply. Whoever leaves it gives it back to its bot, and goes on in the free body from the screen after dying
- it earns pay like any other, and cannot be sold

**Dying in a bought body:** it is gone, with its supply. 30% of its price lies there as scrap for 40 s. Friends and enemies can pick it up. Next time one comes back in the free body and may buy again. Free bodies leave nothing.

**Gifts:** 200 pay a minute to another person at most, and not to somebody who joined less than 3 minutes ago. **Pay never goes into the treasury.**

## 3. Money

**Two purses.** Every load goes to the treasury in full. Each player also gets 5% of it as pay. That is new money, so nobody takes it from the leader.

| Pay comes from | How much |
|---|---|
| Time | 40 a minute |
| Every load of the side | 5% of it: about 22 a minute for each full claim |
| Harm | A quarter of the target's price, by the part of its health one took. Nothing extra for the last hit |
| Mending and healing | 15% of the price of what was mended, in the same way. Harm by friends does not count |
| Carrying a load | 10 |
| Seeing a building first | 25 |
| A charge at the works that goes off | 150, half of it for whoever kept the place free |
| Holding a light for a Final Notice that starts | 100 |
| Leading | 60 a minute on top |
| Sitting at a gun or in a dropship | Half of what the machine earns, on top of the driver's |
| A task | What stands on it |

A purse holds 2,000 at most. What is above is lost, and one is told so from 1,800 on.

**Help for whoever is behind.** Each 10 s the server adds up what each side is *worth*: price of all living bodies and standing buildings, vapour by one and a half, by their health. If one side has more than 1.3 times the other:

- harm to the richer side pays more: from 0% more at 1.3 times to 60% more at 2 times and above
- the poorer side builds again what it has lost before 25% faster. Not anything new
- both stand on the board for everybody, with the number

**Workers**

- States: *to the vein*, *digging* (6 s), *back*, *giving* (1 s), *building*, *mending*, *fleeing*, *idle*. A trip takes 20 s with 25 ore. More distance than 30 m makes it longer.
- **A claim has four veins and one vent.** A vein has room for one worker, the vent for two. Whoever comes on top waits.
- **Fleeing:** hit, or an enemy who can hit them within 25 m: they run to the nearest hall, or to the next claim. Back after 8 s in peace. The leader can switch that off for a claim.
- What a worker carries falls down when he dies, for 40 s.
- A person with a rigger, nibbler or votive works like any other: 6 s, a free place at a vein, one load. So people fill a claim faster, and never get more out of it.
- **The last worker:** a side with fewer than 4 gets one for nothing each 30 s, as long as a hall stands.

**A claim** holds 6,000 ore and 3,000 vapour. At full pace that is 20 minutes. Rich ones hold and give half as much again. Under a fifth its veins look poor, and the leader is told. An empty one stays a place for a hall.

**Haulers of the enemy** can be robbed: their load is the only thing in the game that both sides can bring home.

## 4. Supply

- Room comes from halls and Bunkhouses, drifters and Spindles. It is never above 160, however many stand.
- A body takes its supply when it begins to be made, not when it comes out.
- **The free body costs none,** also its companion.
- Less room than is used, because something fell: nothing dies. Nothing new begins until there is room.
- **Who gets the last room?** Whoever began first. The leader's orders leave a tenth of the room free for people, 12 at most, and he can move that from 0 to 20. It never stops workers or whatever gives supply.
- **Bodies in the world** have an end below that, for the server's sake. Whatever finds no room is not made, costs nothing, and says why. Nothing old is removed for something new.

| | Each side | Who is in it |
|---|---|---|
| Players | 24 | People and their stand-ins |
| Workers | 18 | Those of the leader. A person as a rigger is a player |
| Army | 67 | Also companions of nippers, and gawkers |
| What comes and goes | 16 | Pairs of swifts, seedlings, turrets, shades, false friends, Loaners |
| What hangs there | 18 | Drifters. They think nothing and seldom move, so they are counted beside the 250, like buildings. The first test has them in it |

A unit that lives from what comes and goes **keeps its places from the moment it is made:** a cathedral 4, a sower 2. If they are not free, it cannot be made, and one is told why. So nobody pays for a ship without weapons.

## 5. Buildings

**States:** planned, waiting for its worker, growing, standing, burning, dark (the Halcyon), flying (the Outfit), falling, gone.

**Where one may stand.** The leader sees a ghost: green, or red with the reason in words.

| Rule | Number |
|---|---|
| Ground | Not steeper than 12 in 100, and all of it on one level |
| Others | 6 m between two buildings, so that every vehicle passes. Add-ons touch their hall |
| Ore | 12 m from veins and vents. A Gas Rig, Siphon or Still only on a vent |
| Halls | 14 m free before the gate, and a way from there to the rest of the base for a body 9 m wide |
| The Glut | On mulch. A Nest, and a Siphon next to it, anywhere |
| The Halcyon | In a field. A Sanctum, a Spindle and a Still anywhere |
| Sight | The side has to see the place now |
| Enemies | None within 30 m, except for Vigils, Lashes, Flak Posts and Pillboxes |
| **Mouths** | Need neither mulch nor a nibbler. Anywhere the side sees now, on any ground, but not within 25 m of a building of the enemy. 12 s of shaking ground warn of it |
| **No shutting in** | The ghost is red if any hall or claim could then no longer be reached by a body 9 m wide. Bunkhouses that can sink do not count |

**Growing**

| | The Outfit | The Glut | The Halcyon |
|---|---|---|---|
| Who | One rigger stays. Up to three more, people too: the second counts 70%, the others 50% | The nibbler becomes it, and is gone | A votive opens it in 1.5 s and leaves |
| Health | From 10% to 100% over the time | The same | The same, and shields |
| Left alone | Stops, keeps what it has | Goes on | Goes on, if the field stands. Else it stops |
| Broken before it is done | 75% of what was not yet used comes back | 75%, and the nibbler is gone | 75% |

- The prices of the Glut in TREE have the nibbler in them. The leader pays 50 less, because the nibbler is gone.
- Paid when it begins. If the leader stops a plan or a building that grows, everything comes back, and the nibbler too.
- **Selling** something that stands: half of its price, by its health. Takes 5 s, and everybody of the side sees who did it.

**Mending**

| Faction | How |
|---|---|
| The Outfit | Torches: 40 a second on buildings, 24 on machines, a quarter of the price from nothing to full, out of the treasury. A hall gains 0.8% of its full health a second at most, however many weld, and half of that within 5 s of a hit. If that is empty, half as fast and for nothing |
| The Glut | By itself, 3 a second on mulch, and matrons |
| The Halcyon | Shields come back by themselves. Health never does |

**Burning** begins below a third: 0.4% of the full health each second. It stops above a third. The Glut's buildings bleed off mulch only, the Halcyon's only while they have no shields.

**Falling.** 4 s in which everybody can see where it will lie. It hurts whoever is under it: 200 siege. What stays is a ruin that one can hide behind and shoot through at some places. It is gone after 90 s, or when something is built there.

**What falls with it:** everything that needs it can no longer be made or learned. What lives stays, and what was learned counts on. What was being made there comes back in pay or ore. A second building of the same kind keeps it all open. The leader sees that before he decides where to put it.

**Growing out of another** (Deep Nest, Fortified Office): the old one goes on working, but learns and makes nothing. Broken on the way: all is gone, and the price of the step comes back by 75%.

**Bunkhouses sink** at the leader's word until one can drive over them, and come up again when no enemy stands there.

**The Listening Mast** marks on the map whatever moves faster than a crouch within 150 m, as a point without a name. Not what is hidden, not what stands.

**Flying halls** put out everybody inside, keep their queue still, and can be shot by whatever hits flyers. They land where they could be built.

## 6. Halls from inside

Ten halls have an inside, and keep it when they grow into something larger. It is part of the world, not another room somewhere: whoever shoots through the gate hits.

| Part | What it is |
|---|---|
| **Gate** | 6 to 9 m wide. Opens for friends. An enemy opens it by standing there for 3 s, or it is open because the hall burns |
| **Counter** | Where one buys. The floor before it is where bodies come out |
| **Second way in** | A door for one person, a hatch in the roof or a pipe, for whoever climbs or jumps |
| **Works** | In the innermost room. The hall's own health, not a second one: whatever hits the works does three times to the hall what it would do from outside. Hit from outside by nothing |

- Workers, vehicles and ships never go in. They come out of the gate or off the roof.
- **No hall falls in a moment.** From outside it loses 2.5% a second at most, however many shoot, and 6% at the works. That is counted from full health and shield together, and only once it is finished: a growing hall has no such help. That is 40 s and 17 s. Charges, the Final Notice and the Golden handshake come on top.
- **A charge:** every person and creature on foot can carry one at a time, from the free body on, light and armoured ones. Hold `F` at the works for 4 s. After 25 s the hall loses 2,800, first of its shields. No armour, no factor. Three bring down a Muster Hall, four a main hall. One and the works on fire is enough for a damaged one.
- **Lifting a charge:** any enemy of it holds `F` for 5 s. Two on the same charge need 3 s. Whoever put it there cannot take it back.
- One each 60 s for a person, four in a hall at most.
- **The alarm** begins when an enemy is inside or at the gate for 2 s. The leader and all within 150 m hear it. A mark shows which hall.
- A hall falls with people in it: 4 s to get out, then dead.
- Pillboxes, Gullets, Medlifts and Lanterns are not halls. They have places, and whoever sits there cannot be hit until they break. Then all come out with half of their health.

## 7. Making bodies

**The Outfit and the Halcyon: queues.** Five places in each hall for the leader. People have four benches of their own beside it, see 2. A Double Shift gives a second queue that makes only what needs no Workshop. An Open Threshold has no queue: it sends a body for the leader, and then waits for as long as the body would have taken. People's four benches there do the same, each for itself.

**The Glut: grubs.** Each Nest gets one each 11 s, up to 3. Matrons add 3 at a time, up to 19. A grub becomes any body the tree has open, all at once if one can pay. People do not use them: they have eggs of their own, see 2. A grub that waits can be shot: 40 health.

**Rally.** Each hall has a point where bodies go. People do not have to.

**Something in the gate.** Friends move aside. An enemy vehicle does not: the hall pushes it out with 200 harm a second, after 3 s.

**Companions** (nippers in fours) come, are paid and take supply together. A grub makes two nippers for the army.

## 8. Studies

- One at a time in each building, up to five waiting. Two Fitting Shops learn two things at once.
- Paid at the start. Stopped by the leader: all comes back. Broken with the building: 75%.
- It counts **for everything that lives, in the tick in which it is done.** More health at the top also adds that health at once.
- Levels go in order. Weapons and armour are learned separately.
- What it does exactly is in [ABILITIES](ABILITIES.md). The code reads the number from `studies.toml`, and the text next to it is what the player reads.
- **Wishes:** each player has one vote on the tree. It stays until it is done or changed. The leader sees the names. The AI leader counts it as a need of its own.

## 9. Harm

**The sum, in this order.** All in the tick in which it lands:

1. Damage of the weapon, with its levels of study.
2. By kind of harm against class, from the table.
3. **Where it hits:** head 150%, only rounds against persons, and only from weapons with less than 100 damage a shot. Side of a hull 115%, back 140%, only for shells, beams and rounds. Works of a hall 300%.
4. Less 5% for each point of armour, 50% at most. Shields have their own armour, from studies.
5. Barrier, dome or riot plate.
6. From the shield first. What is left goes to health, in the same hit.
7. A hall loses no more than its most for a second, see 6.

| Harm, in % | Light | Armoured | Hull | Huge | Building |
|---|---|---|---|---|---|
| **Rounds** | 100 | 70 | 35 | 25 | 8 |
| **Shells** | 45 | 100 | 100 | 90 | 18 |
| **Blades** | 100 | 75 | 50 | 50 | 15 |
| **Fire** | 130 | 50 | 30 | 25 | 15 |
| **Bile** | 100 | 100 | 80 | 70 | 18 |
| **Beams** | 60 | 100 | 130 | 150 | 20 |
| **Siege** | 100 | 100 | 100 | 100 | 80 |

- **What a body is made of** (`sort`) decides who can do what to it:

| Sort | Healed by | Mended by | Jammed | Head | Run over | Carries charges |
|---|---|---|---|---|---|---|
| **Person** | Medlift, counter | - | No | Yes | Yes | Yes |
| **Creature** | Matron, mulch, Medlift | - | No | No | If light | If light or armoured |
| **Machine**, **ship** | - | Torch | Yes | No | No | No |
| **Flyer**, a creature with wings | Matron | - | No | No | No | No |

- **Loading.** Five bodies have to: roughneck, breaker, skipjack, Auditor, needler. How many shots and how long is in NUMBERS. There is no store of rounds that runs out. Bots load as well.
- **Beyond its reach** a shot loses strength evenly, to half at one and a half times the reach, and ends there. Bots only shoot within it.
- **Friends:** plain weapons pass through them without harm. Siege, storms and balls of light do half, to oneself as well. No harm to friendly buildings.
- **Several at once.** A weapon that hits up to N finds the N nearest to where it lands within its circle: 100% in the middle, falling to 40% at the edge.
- **Flight.** Rounds and beams arrive at once, judged where the shooter saw the target. Shells fly at 160 m/s, bile at 40, a planted Anvil's shell takes 1.4 s. What flies hits whoever is there, not whoever was aimed at.
- **Spread** is 0.8 degrees standing, double when running, 60% when crouching or aiming. Each shot adds 0.05, 1.5 at most, gone after 0.4 s. Only for rounds. It is the same for a person and a bot. A bot aims worse, it does not shoot differently.
- **Blades** hit what is before the body within its reach, in an arc of 90 degrees. A bot of the army leaps the last metre. A person has to stand right.
- **Ground or air.** Each weapon says which. *Tall* bodies such as the Pilgrim are hit by both. Something that was lifted or jumps counts as air above 4 m.
- **No chance** in the sum: no critical hits, no lucky shots.

## 10. Shields, healing, energy

- **Shields** begin to fill 6 s after the last hit, at 12% of the whole each second. For buildings 3%. A Font works in a fight.
- **The Glut** heals 1 a second, 3 on mulch, after 6 s in peace.
- **The Outfit's** people heal with a Medlift or at a Muster Hall, 10 a second within 8 m of its counter.
- **Healing does not add up:** two Medlifts on one body heal as one. Healing from different sources does.
- **Energy** starts at 50, fills by 0.8 a second, holds 200. It does not fill while one hides with it. Nothing gives it back when a cast is broken off, but it is only taken when the cast begins to work.
- **What a body carries on.** Changing form keeps the parts of health, shield and energy, not the numbers.

## 11. Seeing and hiding

There are two kinds of seeing, and they must not be mixed up.

**1. A person's own eyes.** Whatever he has a free line to within 250 m, he gets, at once, whatever it is and however high it stands. Nothing of the table below hides it, except grass, smoke and being hidden. The server sends it a little early: as soon as the way that both can move in 0.2 s would show it, 1.5 m at least, 10 m for a fighter. So nobody pops up at a corner, and a cheat gains no more than that. Not every pair is asked in every tick: near ones each third, far ones each sixth.

**2. What the side knows:** the map, the army, the leader's view, marks. It is what its people, its army and its buildings see by these rules:

| Rule | |
|---|---|
| **Reach** | From `sight` of each body, 40 to 130 m. Buildings 70 m, main halls 90 |
| **Line** | From the eyes to the chest or the head. Land, rock, buildings and closed gates block it. Bodies do not |
| **High ground** | Whoever stands on ground more than 2.5 m higher is not seen from below, unless a friend is up there or above. If he shoots, he is seen for 2 s. Not for whoever flies, in both directions |
| **Grass** | Seen from 12 m away, or for 2 s after shooting |
| **Smoke, storms of dust** | 4 m |
| **First sight** | Takes 0.3 s in view before it is on the map, so that nothing flickers there |
| **Watch posts** | Whoever stands within 8 m for 5 s with no enemy there takes it. The side sees 60 m around it until the enemy takes it. Its flag shows whose it is, from afar and on both maps |
| **What was seen** | The last place stays on the map for 4 s, a building until somebody sees that it is gone |
| **Hearing** | Shots within 90 m, explosions 140, engines 70, steps of runners 25. A sound comes from its direction, and is no mark on the map |

**Hidden** is one state, however one came to it: an Unseen, an Auditor, a Nightshift, a Witness, a clause, whoever dug in, whoever stands under a Paragon.

1. The enemy's browser gets nothing about it, however near and free the line is, except within 5 m: a shimmer, sent as a place that is off by up to half a metre.
2. A sound within 10 m, without a direction.
3. **It can be hit** by whatever hits the place. A hit shows sparks, not the body.
4. A detector shows it to the whole side, as long as it is within the detector's reach **and** in its line of sight. Dug in needs no line.
5. Attacking shows it, for the time in ABILITIES. Being hit does not.
6. An AI that saw it vanish remembers the place for 4 s and shoots there if it has something that hits several.

| Detector | Reach |
|---|---|
| Gawker, Witness | 80 m |
| Flak Post, Puffer, Tinker | 70 m |
| Vigil | 65 m |
| Scan | 22 m, anywhere |

**Copies:** a shade is real until it is chosen. False friends carry a secret that only their own side and detectors get.

## 12. Moving

| | |
|---|---|
| **Walk, run, crouch** | 100%, 135% without shooting, 50% with 60% of the spread. No tiring |
| **Jump** | 1.1 m up. Climbs edges of up to 1.6 m with both hands, in 0.6 s |
| **Falling** | Unhurt to 6 m. Then 8 a metre. Vehicles unhurt to 3 m, then a tenth of their health for each metre |
| **Cliffs** | 8 m a step. For skipjacks, striders with Blink, Pilgrims, nippers and poppers, and flyers |
| **Tunnels** | 5 m wide, 3 m high. Whoever fits: light and armoured bodies on foot. Never vehicles, bulwarks or old ones |
| **Deep water, chasms** | Kill on foot and on wheels. No rule may throw somebody in who could do nothing about it: a throw ends at the edge, holding on, for 2 s |

**Being moved or stopped**

| State | From | What one can still do | Ends it early |
|---|---|---|---|
| Slowed | Tar, slow dome | All, slower. Only the strongest counts | Leaving it |
| Held | Hold down | Look, shoot, cast | Fever, Blink does not |
| Frozen | Trap of stillness | Look. Cannot be harmed | Nothing |
| Lifted | Kite | Look | The kite's end |
| Jammed | Tinker | Climb out | Nothing |
| Thrown, pulled | Bounce bomb, tongue | Steer a little | Landing |

- **Nobody loses his body twice in a row:** after Held, Frozen, Lifted, Jammed or Borrowed one is free from **all five** for 6 s. People are frozen for 5 s, bots for 12.
- The Old Hunger ignores all of them. Huge bodies ignore throwing, and are pulled half as far.

**Friends** push past each other softly. **Enemies** are solid. A vehicle at more than 6 m/s runs over light bodies: 60 harm, once a second. Huge bodies walk through light ones, who are pushed aside.

**Ways** open and close: rocks have 2,000 health and armour 2, ore walls 1,200 or 40 s of a worker's digging. When they fall, everybody sees it on the map.

## 13. Vehicles, ships, crews

- **Getting in:** `F` within 3 m, 0.6 s. **Out:** 0.4 s, on the side where there is room. A key changes the seat, if one is free.
- **Whoever bought it** has the wheel. He can lock it for others, never the passenger seats. If he leaves it for 30 s, any friend may drive.
- **Seats** stand in `numbers.toml`, the first is the wheel:

| | Seats |
|---|---|
| Scorcher | Wheel; flame |
| Lasso | Wheel and lock on; launcher |
| Anvil | Wheel and planting; main gun |
| Overtime, Confluence | Walks; arms and rack, or throws |
| Pilgrim | Walks; ray |
| Chairman | Helm and relocation; left battery; right battery; captain with the Golden handshake |
| Cathedral | Helm; swifts; captain, who marks for the swifts |
| Paragon | Helm; guns and slow dome; captain with Mass recall |
| All others that one can play | One, who does everything |

- **Empty seats** of a machine that a person drives: the first gun and all special abilities belong to the wheel until somebody sits there. So one person alone can use everything, only never at once. Further guns of great ships are served by bots that hit one in four.
- **Machines of the army** have bots in all seats. A person takes any of them with `F`, the bot makes room. The leader can lock a machine against that.
- **Passengers** in Medlift, Lantern, drifter: 8 places. How many a body takes stands in the data (`takes`): light ones 1, armoured 2, Scorcher, Lasso and Bellringer 4, Anvil and Bulwark 8. Huge ones do not fit. They cannot be hit, and see out.
- **Breaking.** Below a quarter of its health a machine smokes. At nothing the crew is thrown out in the free body of its side with 40% of its health, and lies there for 1 s. That goes for `crew = true` in the data: the Outfit's vehicles and ships. In all others nobody sits: one *is* the creature, the walker or the ship, and dies with it. Passengers in a ship above 15 m get a parachute, a candle or a wing, and arrive with half. *The machine is gone, its people not.* Passengers always get out.
- **Stealing.** The Outfit's vehicles with nobody in them, person or bot, can be taken by an enemy on foot in 5 s, with a noisy horn. Its supply goes over with it. Without room for that it cannot be stolen. Creatures and the Halcyon's machines cannot be. `K` locks a machine for 20 s after one got out.
- **Mending** in a fight: 24 a second, and one stands in the open for it.
- **Flying:** ships keep their height above the land by themselves, one key goes up, one down. Fighters circle, dropships and great ships stand still. The ceiling is 60 m above the highest land. The edge of the map turns them round gently.
- **Landing on somebody:** below 3 m/s they are pushed aside, faster it hurts.
- A body that is made while its buyer is offline is given to the army.

## 14. Bodies that change

- **Second forms** (Anvil, turncoat, Overtime, Scorcher, picket): no weapon while it changes. It can be hit, moved by others and stopped with the same key until half of the time is over.
- **Digging in:** takes 1.2 s, an underbite 1.8, and 0.5 s to come out. Not on rock, metal, ramps of buildings or within 4 m of a gate. Vehicles drive over it without harm. *Siege and storms hit it by half.*
- **Growing** (nipper, gritback, needler, clinger, drifter; hold `X`): a cocoon with 200 health and 5 armour. A player can stop it: the difference comes back, and he is what he was. The leader can have bots of the army grow, never the body of a person.
- **Merging:** two hold `X` within 5 m. Both bodies are gone. Six seconds, then a Confluence with full shields. The one who began it walks. When one leaves by his own will or by losing the connection, it lives 10 s, and the other gets back a body of his kind with half of its health. Two bots merge if the leader says so. A person and a bot merge if the person asks.
- **Hatching** after becoming a building: 5 s, for nothing.

## 15. Ground that belongs to somebody

**Mulch** (the Glut)

- A Nest spreads it to 40 m, a bulb to 12, at half a metre a second. Without its source it goes at a quarter of a metre a second.
- Cliffs up to 8 m do not stop it. Water, gates and other buildings do. Enemies can walk on it like on anything.
- The Glut is 30% faster on it, matrons twice as fast. Its buildings need it.
- Others cannot build on it. A Site Office or Sanctum that lands there clears it in 20 s.
- Fire and siege burn it away for 10 s. That shows bulbs.

**Fields** (the Halcyon)

- A Spindle feeds 32 m around it, a Sanctum 30, an open lantern 14, a candle 6. Height does not matter up to 10 m.
- A building is fed by any one of them. **Dark:** makes and learns nothing, does not shoot, its queue stands still, shields do not fill. It wakes in 1 s. Halls stay open to walk through.
- Bodies need no field.
- Fields of both sides may overlap and do nothing to each other.

**Clauses** set by people: two for each, six on a side. The leader can dig up any of them.

**A flying Site Office, a drifter's slime, a lantern's field** hold no claim. Only a hall that stands does. A claim counts for the side whose hall is within 30 m. If both sides have one there, for neither.

## 16. Leading

**Who.** In gathering, whoever wants to puts up a hand. The side votes. Without a hand the AI leads, with one people see a name before the match.

| How it ends | |
|---|---|
| Steps down | At once. The AI has all four jobs until somebody else puts up a hand |
| Voted out | Anybody can ask once in 3 minutes. 20 s, 60% of the people who vote, at least three votes. With fewer than 5 people: more than half. Not in the first 3 minutes |
| Does nothing for 60 s | A question. After 15 s the AI takes all jobs. One key takes them back |
| Loses the connection | The AI at once. The place is kept for 60 s |

**Sitting down to lead:** `F` at the leader's seat in any main hall, or from the screen after dying. His body sits there and can be shot. `L` gives the lead away.

**The four jobs,** each with the leader or with the AI: workers, buildings, studies, army. The AI finishes what is under way, and spends only what the leader does not hold back (a slider, 0 to 100% of the treasury).

**Orders to the army:** move, attack on the way, hold, patrol, follow, take cover, use this ability here, get in, get out. Shift makes a row of up to 8. Ten groups. An order to anything takes effect in the next tick, and bodies walk within half a second.

**What he cannot do:** order a person, use the pay of others, sell a building in the first 20 s after taking over, sell the last hall.

**Tasks** go to people. The leader or the AI puts one on the map: attack, hold, scout, escort, mend, carry, hold a light. With up to 60 pay a minute for all tasks together, ore for pay out of the treasury, for whoever does it, shared by what they did. **It is paid only for what the server can see:** harm done there, seconds stood there, loads brought, health mended, a building seen. Not because the leader says so. It ends when it is done, after 4 minutes, or when it is taken back. A person can put one up as well, out of his own purse.

**A band.** A player looks at bots of the army and presses `Z`: they follow, up to 12 supply. The leader sees them marked and cannot order them. Orders are *follow, hold, attack what I mark, go*. It ends when he dies, lets go, or is 80 m away from them for 10 s. The leader can call back his army with one key for everybody. That costs him the wish of those players for 60 s, and they are told who did it.

**What everybody can read:** a list of all that was spent, by whom, with the time.

## 17. Large weapons

**The Final Notice.** One rocket in each Audit Bureau, for 100 ore and 100 vapour, 85 s to load.

1. An Auditor holds the light on a place he sees for 10 s. He may move slowly, not run. The place may move 5 m.
2. From the start the enemy hears a voice that counts, and sees a red point where it will land once he looks there. The line of the light can be followed back to the Auditor.
3. The light breaks if he is hit for more than 60, loses sight for 1 s, or a body stands in it for 2 s. The rocket stays. He begins again.
4. After 10 s the rocket flies for 8 s. Nothing stops it any more.
5. 1,800 siege to bodies within 8 m, 600 at 20 m, friends by half. 4,000 to each building within 8 m, 1,300 at 20. No main hall with full health falls to one, a Bunkhouse does.

**The Golden handshake** and **the ball of light** follow ABILITIES. Both are announced to whoever is aimed at. The handshake does its 900 to buildings in full.

**One Paragon** for each side. While it is being made nobody can begin another. If it dies, the next may begin.

**Great ships** in the hands of bots keep 40 m to buildings that hit flyers. A person may do what he likes.

## 18. People who leave, sleep or spoil it

| Case | Rule |
|---|---|
| **Lost connection** | A bot plays the body on. For 3 minutes the place, body and pay are kept. Then a bot has them |
| **Joins late** | Takes over a bot: its body, its place, and as much pay as the average of the side, 600 at most |
| **Leaves** | A bot. What he bought stays with the side |
| **Asleep** for 90 s in play | A bot plays him, until he moves. After 5 minutes the place is free |
| **Sides uneven** in people by three or more | The next to join go there. Nobody is moved against his will. The bots on that side get one level better |
| **Bot leads, person comes** | He is asked, not pushed |
| **Blocks a gate or a ramp** | Friends can always push past. A machine that stands in a gate for 10 s is driven off by the gate |
| **Harm to friends** | Half, as above. Only shots at a place where a friend **already stood when they were fired** are counted. More than 300 of that in 3 minutes, and more than a tenth of all harm one did: then it goes back to whoever does it, for 5 minutes. Buildings and bots never |
| **Throws away what was bought** | It was his pay |
| **Leader who sells everything** | Selling more than 400 in 60 s needs one other person to agree. The list shows it |
| **Two accounts, both sides** | One connection plays on one side for the whole match, and the next side on the board sees nothing of the other |
| **Talk** | Text and marks. Everybody can silence anybody for himself. Three people who do so within a match silence him for all but his friends. No voice in the first version |
| **Names** | Go through a list of words |

## 19. What wins when two rules meet

| Case | Answer |
|---|---|
| Two bodies kill each other in one tick | Both die |
| A hall falls in the tick in which a body is ready | The body comes out |
| A study is done in the tick in which its building falls | It counts |
| Heal and harm in one tick | Harm first. Nobody is saved from below nothing |
| At the works `F` could do two things | The charge comes first |
| Recalled and frozen, held, lifted | A recall takes effect on all of them, except frozen |
| Swallowed ground: mulch meets a field | Both are there |
| Borrowed, and time ends while he shoots | The shot counts for the side it was fired for |
| A borrowed machine is told to jump off the map, sell itself, or go into a chasm | Not possible |
| Merged, and one of the two is voted leader | He leaves the Confluence first |
| A leader dies | He sits in the hall, and his body with him. If that hall falls, he comes back like anybody, and leads on from the screen after dying |
| No hall for the leader's seat | He leads from anywhere on foot, by a screen in his hand, without being able to walk meanwhile |
| Supply for a person and for the leader in one tick | The person |
| The last vein is dug in the tick in which it is robbed | Whoever has the lower number of the two, and numbers are dealt by the seed |
| Ties of any other sort | By the seed, never by side, order of joining or connection |

**Order within a tick:** orders and keys, moving, seeing, shooting, making and learning, harm, dying, money, winning. All sides count at once in each step, so that no side is first.
