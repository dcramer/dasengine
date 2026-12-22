# How the game works

Written 2026-12-21, before any code. This is the overview. [RULES](RULES.md) says how each mechanic works, [NUMBERS](NUMBERS.md) and [ABILITIES](ABILITIES.md) hold every number, [MAPS](MAPS.md) the five maps, [BUILD](BUILD.md) what has to be made. **Every number is a first value,** and [BALANCE](BALANCE.md) says how it changes.

## The idea

Two sides fight over a mining claim, on the ground and in first person. Each side has a base that you can walk through, an army, and a whole tech tree that grows while you play. One player on each side leads from above and builds. Everybody else is one of the army: on foot, at the wheel, in the air, or inside something that walks.

The feeling we want: *you are one roughneck in somebody's strategy game. You see the first tank roll out of the gate, and you know it is there because you kept the rigs alive.*

## What we take, and from where

| From | We take | We change |
|---|---|---|
| **Command & Conquer: Renegade** | Bases with buildings that each do something. A building that falls stays down. Bodies and vehicles bought with your own money. Harvesters worth hunting | Bases grow during the match. Its bases were complete from the start |
| **Firestorm** (Totem Arts, 18 December 2026) | Up to 48 players. Better bodies as a match goes on. A way back for whoever is losing | There, points from outposts open tiers. Here a side builds its tree, so scouting tells you what is coming. Its bots [are not finished](https://totemarts.games/games/firestorm/). Ours have to be good from the first day |
| **StarCraft II** | Three unlike factions, the shape of the whole tech tree, what each unit is good for, the first costs | Names, story, sounds and [looks](LOOKS.md) are our own. And we [laugh about it](JOKES.md): about its rules, its habits and its players. See [the reference](REFERENCE.md) |
| **Natural Selection 2**, by way of [Lowlight](../lowlight/README.md) | A leader above, fighters below, both needing each other | An open world with vehicles and flyers, and an army of bots that both can lead |

## Decisions

| Question | Answer | Why |
|---|---|---|
| How many players? | **24 against 24,** 48 in all, as in Firestorm. The owner decided this on 2026-12-21 | Bots take every empty place, so a match is always full size |
| How many sides in a match? | **Two.** Any two of the three factions, also the same twice | With three, two gang up on one. The code still counts sides from a list and never assumes two |
| Who fills empty places? | Bots, always. One person can start a full match alone | A new game has empty servers |
| Is there an AI army? | **Yes**, up to 67 bodies a side | Without it a tech tree has nothing to make, and nippers are no swarm |
| Who leads? | One player, chosen by vote. The AI leads when nobody wants to | A side must never depend on one stranger |
| First or third person? | First on foot, both for whatever is larger than a person | You cannot judge the width of a tank from inside it |
| How long is a match? | 25 to 35 minutes. From minute 45 all halls fail, so none lasts longer than 58 | Long enough for the end of the tree to appear, in most matches |

## A match

| Minute | What stands | What it feels like |
|---|---|---|
| **0 to 5** | One hall, workers, the first place to make fighters | On foot. Scouting, stealing workers, first shots at the second claim |
| **5 to 12** | A second claim, the first vehicles or special bodies | Small fights everywhere. A single Anvil on a ridge changes the map |
| **12 to 20** | Three claims, flyers, levels 1 and 2 | Drops, hidden units, sieges, and answers to each |
| **16 to 35** | The end of the tree | Chairmen, the Old Hunger, a Paragon. Claims run dry, so somebody has to attack |

### Winning

- **A side has lost when none of its Site Offices, Nests or Sanctums has stood for 90 seconds.** In those seconds it can raise another one anywhere. That is the way back, and it is a chase that everybody plays.
- From minute 35 claims are nearly dry. From minute 45 all halls fail, faster on the side with fewer claims, as in Lowlight. For the first five minutes the first main hall of a side cannot be broken. So no match goes on for ever.
- There are no points that decide a match. The board shows what people did, and nothing else.

## The maps

![Dry Quarry from above](map-dry-quarry.png)

Five are drawn and measured, in the manner of the great 1v1 maps: a home on a hill with one ramp, a second claim behind one door, and a third that is a real choice. **Dry Quarry**, above, is the first. All of them are in [MAPS](MAPS.md), with what each place is for.

- From home to home it is a run of 76 to 138 seconds. **Walking back is the punishment for dying,** so places to come back matter, and the enemy hunts them.
- High ground hides who is on it. The map and the army below see them only when they shoot, or with somebody above. Your own eyes see whatever is in line.
- Smoke, dust and tall grass hide people on foot. Each map has a tunnel for each side that no vehicle fits into.
- Rocks block short cuts until somebody breaks them.

## Economy

Two things are dug up, as in the reference: **ore**, which is everywhere, and **vapour**, which the better half of the tree needs.

- **Workers carry it.** You see every load. Shoot a rigger and that load is gone.
- A claim feeds six workers: four for ore, two for vapour. That is fewer than in the reference, because each is a body that the server has to move.
- A load is 25 ore or vapour, and a trip takes 20 seconds. So a full claim brings 300 ore and 150 vapour in a minute.
- A claim holds 6,000 ore and 3,000 vapour, so 20 minutes at full pace. Rich ones bring half as much again.

| Purse | Fills from | Pays for | Who decides |
|---|---|---|---|
| **Treasury** | Every load | Buildings, studies, workers, the AI army | The leader |
| **Pay** | 40 a minute for everyone, and 5% of every load for each player on top, not out of the treasury. Then what you do: harm, mending, scouting, carrying | Your own body, vehicle and tools | You |

Pay is about 60 a minute with one claim and 110 with three, and people who are busy make about as much again. A body costs its ore and one and a half times its vapour from [the tree](TREE.md): 338 for an Anvil, 600 for an Overtime, 850 for a Chairman.

**Two purses, because one leader must not be able to starve 23 people, and 23 people must not be able to spend the side's next claim.** Players can give pay to each other, but never to the treasury.

### Supply

- A side holds at most **160** supply, and has to build room for it, as in the reference.
- **The free body costs none.** Nobody ever waits for a Bunkhouse before they may play.
- Bodies that people buy, workers and the AI army all share it. Eight Anvils in the hands of people are 24 supply that the leader does not have.
- 160 is enough for 18 workers, about 60 supply in the hands of 24 people, and 80 for the army.

**Why no larger army.** The engine promises 250 bodies in one world. They are spent like this:

| | Bodies |
|---|---|
| Players, 24 a side | 48 |
| Workers, 18 a side | 36 |
| AI army, 67 a side, with the companions of nippers | 134 |
| What comes and goes, such as swifts and turrets, 16 a side | 32 |
| **Sum** | **250** |

## Three ways to play

### Fighter

- You start with the free body of your faction: **Roughneck**, **Nipper** with one companion, or **Duelist**. You come back after 8, 5 and 14 seconds.
- At a hall, or at the screen after dying, you buy any body that the tree has opened. It is made there, and walks out of there.
- **You are the unit.** A Skipjack jumps, an Echo sends its shade, a Popper blows itself up. What each one does is in [the units](UNITS.md).
- **A band.** You can take up to 12 supply of the AI army with you. They follow, hold, or attack what you mark. Nippers come in fours for this reason.

### Crew

- Large machines have seats. An Overtime has a driver and a gunner, a Chairman a helm, two gunners and a captain.
- Alone you can use everything, but not at once. The AI takes the other guns, worse than a person. Whoever has no pay can come back in a body of the army.
- Riding is a role as well: a Medlift is where its side comes back, wherever it is.

### Leader

- Sits in the hall and sees the map from above, but only what the side sees.
- **Decides:** buildings, studies, workers, the AI army, and the calls of the faction, such as Scan, Haste and Mouth.
- **Asks:** people get tasks with pay on them, and take them or leave them. Nobody can order a person about.
- Players vote on what to build next. The leader sees the wish, with names.
- **Against bad leaders:** a vote removes one in 20 seconds. Everything spent is in a list that all can read. Whatever is cancelled comes back in full.
- Leader and AI share the work. Each of the four jobs (workers, buildings, studies, army) can be handed to the AI and taken back. A new leader starts with two.

## Fighting

Each weapon has one of seven kinds of harm, and each body one of four classes. Buildings are a fifth. Each point of armour takes off 5%. Taking off a fixed amount, as the reference does, would make fast guns useless.

| Harm, in % | Light | Armoured | Hull | Huge | Building | Who |
|---|---|---|---|---|---|---|
| **Rounds** | 100 | 70 | 35 | 25 | 8 | Roughneck, Auditor, needler, echo, kite |
| **Shells** | 45 | 100 | 100 | 90 | 18 | Breaker, Anvil, Nightshift, strider, bulwark |
| **Blades** | 100 | 75 | 50 | 50 | 15 | Nipper, duelist, Unseen, Old Hunger |
| **Fire** | 130 | 50 | 30 | 25 | 15 | Scorcher, stoker, popper, Pilgrim, Augur |
| **Bile** | 100 | 100 | 80 | 70 | 18 | Gritback, lobber, underbite, skimmer, downpour |
| **Beams** | 60 | 100 | 130 | 150 | 20 | Lens, clinger, canopy, longbow against ships |
| **Siege** | 100 | 100 | 100 | 100 | 80 | Planted Anvil, Confluence, cathedral, Paragon, Final Notice |

- How long each lives against each is a table in [NUMBERS](NUMBERS.md#seconds-until-it-is-dead). Two rifles need one to two seconds, one person alone against a tank 15 and more.
- **No single hit kills a body with full health that costs pay,** except what one was warned of, and the blow of an Unseen.
- **A bot and a player have the same weapon.** Bots only hit with a part of their shots, about one in three. So harm never depends on who holds it.
- Flyers can be hit by everybody who can shoot up. No flyer may hover over people on foot without an answer: each faction has one before the first flyer of an enemy can be there. Nippers and duelists in the hands of people can at least throw something.

### Buildings

- **Halls have an inside:** a gate, one or two rooms and, at the heart, the **works**. Harm there counts three times, and only there can you set a charge. This is what Renegade got right: a base is a place to break into. No hall falls faster than in 40 seconds from outside, however many shoot. There are ten halls. All other buildings are solid.
- Whoever builds can mend, from any side of it. A building burns from a third of its health on, and then goes down by itself unless somebody mends it (the Outfit), stands on mulch (the Glut), or has shields left (the Halcyon).
- **What falls stays down** until the leader pays again, and whatever it opened is shut. Bodies that live already stay.
- Each has a warning, a siren and a mark on the map, so that a side can come home in time.

### Seeing

- You see whatever your own eyes have a free line to. The map, the army and the leader see what the side has found, by reach and height. The server sends nothing else.
- Hidden bodies are a shimmer at 5 metres and nothing further away. A detector within its reach shows them to the whole side.
- Marks and calls work as in Lowlight.

## The three factions

They differ in how they build, come back and grow, not only in their guns.

| | **The Outfit** | **The Glut** | **The Halcyon** |
|---|---|---|---|
| Who | A mining firm that bills its workers for the air | A hunger that learned to plan | Beings of light who find you exhausting |
| Sound | Slide guitar, hold music, safety messages | Chewing, bubbling, a dinner bell | Glass, choirs, a sigh before each sentence |
| Looks | Yellow paint, rust, rivets, tape, slogans | Wet, pink and bone, always eating | Pale stone, brass, thin lines of light |
| **Builds** | A rigger stands there and welds until it is done. **Any player with a torch makes it faster** | A nibbler becomes the building. Only on mulch | A votive opens it and leaves. Only in the field of a spindle |
| **Makes bodies** | In queues at each hall. Add-ons change what a hall can do | From grubs that all halls share, so many at once, of any kind | In queues, and after Open Thresholds anywhere in a field |
| **Players come back** | At a Muster Hall, at a Medlift, or by drop pod for pay | From an egg at a Nest, a Mouth or a Matron | At a Threshold, or in a field by lantern |
| **Heals** | Mending with torches, Medlifts for people | By itself, fast on mulch | Shields fill after 6 seconds in peace. Health does not |
| **Call of the leader** | Scan, Loaner, extra supply | More grubs, mulch, Mouths | Haste for a hall, Recall for an army |
| **Trick** | Halls fly away. Machines change form | Burrow, tunnels, bodies that grow into others | Blink, shades, hiding, merging |
| **Best when** | It has time to dig in | It can trade bodies for ground | Few fights, each with everything it has |
| **Weak when** | Caught on the way | It has no room, or no grubs | A spindle falls and half the base goes dark |

**What only a shooter can do with them:**

- **Grubs are shared.** When the leader makes 20 nippers, whoever wants to buy a needler waits. Three grubs are kept for people, and coming back as a nipper never needs one.
- **Two make a Confluence.** Two players merge. One walks, one throws. If one leaves, it lasts ten more seconds.
- **Growing in the field.** A player who is a nipper with a Bloat Pit behind them becomes a popper on the spot, a gritback a lobber, a needler an underbite. The cocoon can be broken.
- **A planted Anvil** sees from above, over a map of where its shells land, and needs somebody ahead who sees for it.
- **The Final Notice.** An Auditor has to keep a light on the target for ten seconds. Everybody hears the count. It takes both somebody to do it and a silo that the leader paid for.
- **A Mouth** comes up wherever a player of the Glut stands and looks. So one skilled scout can bring an army.

## What you see

| Screen | What is on it |
|---|---|
| **On foot** | Health, rounds, pay, the task with the most pay near you, a small map. Nothing else until you ask |
| **The tree** (`G`) | All of it: what stands, what is under way, what it opens, what the wishes are, and what the enemy was seen to have |
| **Buying** | Bodies in the order of the tree. A closed one says what is missing |
| **From above** | Selection, groups, attack-move, queues, minimap, worker count, both purses, alarms |
| **After a match** | How the two trees grew, minute by minute, and the three moments that decided it |

**The first ten minutes** teach one thing at a time in a match against bots: shoot, mend, buy, follow a task. Leading has a lesson of its own.

## Tone

**It is a comedy about strategy games.** [JOKES](JOKES.md) has the whole plan: twelve running jokes that are small mechanics, a line for each unit, eggs on every map and in every hall. The three sides joke about work, hunger and pride, and all of them about the hand from above. Never about the player who is losing, and never in the way of reading a fight. A unit has at most three lines for one thing before it repeats, and all can be turned off.

## When it is good

1. A person who plays alone with bots starts a second match by themselves.
2. In 100 matches of bots each pairing of factions is between 45 and 55%, and each of the 54 units is made in at least one of ten matches.
3. The end of the tree appears in two of three matches, and decides fewer than half of those.
4. 24 against 24 with full armies holds 60 pictures a second on an RTX 3060, and the server stays under 8 ms.
5. Somebody who knows the old strategy games can say what a unit does from its outline alone.
