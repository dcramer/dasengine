# Balance

How the numbers came about, what we want from them, how we find out, and who may change what. Written 2026-12-21. **Nothing here has been played.** A script played fights on paper and the money of the openings. That finds numbers that cannot be right. It does not prove that a game is fair.

## What "balanced" means here

Four things, and they can pull in different directions. When they do, the upper one wins.

| # | Goal | We measure |
|---|---|---|
| 1 | **Everything has an answer,** and one can get it in time | Every unit loses to at least one other of each faction, that is open no later than two minutes after it. Every ability has an answer that needs no ability |
| 2 | **Each side can win** | Each of the six pairings between 45 and 55% in 200 matches of bots, and later of people |
| 3 | **Everything is worth using** | Each of the 54 units in at least one of ten matches, none in more than half of all armies |
| 4 | **Everybody matters** | Of what wins a match, 40 to 60% comes from people, the rest from the army. One person who is twice as good moves his side's chance from 50 to at most 58% |

What we do **not** want: that all three factions feel the same, that a new unit is an old one with more health, that an even fight takes the same time for everybody.

## Where the numbers come from

1. **Prices, supply, order of the tree** come from the reference. They have been played for fifteen years, and people know them. We only move them when a match shows a reason.
2. **Health and damage** cannot come from there: there, one player moves 200 units and nobody aims. We took its health as a beginning, and then turned both until each unit loses to whom it should.
3. **Speed and reach** come from the map. A rifle reaches 45 m, most vehicles 60, a planted Anvil 200. That fits claims that are 100 to 200 m apart. On foot 6.5 m/s, 8.8 running.
4. **Time** is half as long again, because a match has to last 25 to 35 minutes and people have to walk.
5. **Money** is a quarter lower for each worker than we first wrote down. With the first numbers the script stood at the end of the tree after ten minutes, and at minute 25 it had up to 21,000 ore unspent.

### The rule of prices

`worth = ore + 1.5 x vapour`. Vapour counts more because a claim gives half as much of it. For equal worth, on open land, without skill, two groups of the same kind end even. All else is a matter of who meets whom.

## The three circles

Somebody who knows these three can guess most of the rest.

| Circle | |
|---|---|
| **On the ground** | Many small ones beat single large guns. Fire and shells that burst beat many small ones. Large guns with reach beat fire |
| **Up and down** | Ships that only hit the ground beat what cannot shoot up. Fighters beat ships. Rifles and needles on the ground beat fighters |
| **Seen and hidden** | Hidden ones beat whoever is alone. Detectors beat hidden ones. Whoever is fast beats detectors, which are slow or stand still |

| | Cheap answer | Dear answer |
|---|---|---|
| **Many small ones** | Scorcher, popper, a narrow door | Planted Anvil, Pilgrim, Storm |
| **Armour** | Breaker, nippers from all sides | Bulwark, nightshift, Lens |
| **Something dug in with long reach** | Drop on top of it, bile | Nightshift, skimmers, longbow |
| **Great ships** | Roughnecks and needlers in numbers | Clinger, Lens, longbow |
| **Hidden ones** | One detector in each group | Scan, Augur |
| **A shut-in side** | Tunnels, drop pods | Final Notice, Pilgrims over the cliff |

## How long things last

| Fight | Aim |
|---|---|
| Two rifles, both aim well | 1 to 2 s |
| Rifle against a bought body on foot | 2 to 5 s |
| One person against a vehicle, alone | 15 s and more, and he should not win from the front |
| Three people with the right weapon against a vehicle | 4 to 7 s |
| The army, 20 against 20 | 20 to 40 s. Long enough to come and help |
| A hall, attacked by 8 people without answer | 40 to 80 s from outside, 17 to 25 s at the works. The rules allow no less: 2.5% and 6% a second. Rifles and nippers need three times as long |
| A great ship against a whole side | 20 to 40 s |

**No single hit kills a body with full health that was worth more than 75,** except the Unseen's blow, and what one could see or hear for more than a second: a planted Anvil's shell, a clause, the circle of a picket, a longbow's line, a downpour's bolus, a ball of light. The script insists on it, also for hits in the back. Studies can change that: whoever is three levels ahead may.

## The script

`python3 -I games/claimfall/numbers.py`, half a second. It

- lets each of 48 kinds fight each other one for 1,500 of worth, 1,128 fights on open land. It knows reach, speed, backing away, splash, how many can bite one at a time, who hits whom, and how badly a bot aims
- counts loading, and how long eight of a kind need for a hall
- fails if one of 107 promises "this one loses to that one" is broken, or one of the promises from close by
- fails if the files contradict each other: something needs what does not exist, an ability without an answer, two abilities on one key, a price in TREE that is not the one in the data
- fails if one hit kills a body that it must not
- plays the money of 14 openings, second by second. Two of them are for step 1 of the plan
- writes [NUMBERS](NUMBERS.md) and [ABILITIES](ABILITIES.md)

**What it does not know:** cover, height, abilities, skill, more than two kinds at once, people who run away. So a unit that lives from an ability (cantor, meddler, canopy, Auditor, Unseen) looks bad in it. That is no reason to make it stronger.

### How firm the promises are

The same 107 fights under other conditions, 2026-12-21, on an AMD Ryzen AI Max+ 395:

| Conditions | Broken | Which |
|---|---|---|
| 1,500 of worth, bots aim as usual | 0 | |
| 600 of worth | 6 | Three against the Lens, breaker against Old Hunger, turncoat against longbow, roughneck against breaker. So few cannot kill a great one in time |
| 1,000 | 3 | Two against the Lens, breaker against Old Hunger, all three nearly even |
| 4,000 | 2 | Anvil against Scorcher, longbow against picket |
| Everybody aims 40% worse | 4 | Breaker against Old Hunger most of all |
| Everybody aims twice as well | 3 | Duelists against breakers and bulwarks: good shots stop them on the way |

**What that tells us to watch first in real matches:** Lens in small numbers, Old Hunger against bad shots, duelists against good ones. For duelists the answer is there already: parry and Lunge, which the script does not know.

### The openings

From [NUMBERS](NUMBERS.md): with nobody attacking, the second claim stands between minute 2 and 7:30, the last step of each opening between minute 8 and 12:35, and the first great ship at 12:37 at the earliest. An attack costs time, so in a match these come later. The match plan in DESIGN expects the end of the tree from minute 16. Two known weak spots:

- **Flood** stops at 31 supply, because 67 nippers are 33 supply. The leader has to trade them in for larger ones from minute 8. If it does not, that opening loses every long match.
- **Four Thresholds** and **Night work** get the second claim after minute 6:30. That is their risk, and they have to have done harm by then.

## Steps from paper to people

| Step | Who fights | What it settles | From |
|---|---|---|---|
| 1 | The script | Impossible numbers | Now |
| 2 | **Pairs in the engine,** without pictures, real weapons and minds, 12 kinds of land | The table of pairs that the AI uses. Units that no one needs | Step 1 of the [plan](PLAN.md) |
| 3 | Groups with abilities: 30 set mixes | Casters, detectors | Step 2 |
| 4 | Whole matches of bots, 100 for each pairing, each night | Factions, openings, length | Step 3 |
| 5 | People and bots | Fun, people's part | From step 1, each week |
| 6 | People against people | All of it | Step 6 |

Each step can overrule the one before. If 4 and 5 disagree, we believe the people about fun and the bots about chance.

**What each match writes down:** seed, map, factions, version of the files; every 10 s the worth, supply, claims, income and unspent money of each side; every body with its price, how long it lived, what harm it did and took and from whom; every building; every pay with its reason; who led; the end and why. Without names. It fits into 200 KB. A match can be played again from its orders.

## How a number gets changed

1. **A reason from matches,** not from one evening: at least 200 of bots or 50 of people.
2. **One lever at a time,** in this order: price, time to make, what it needs, reach or speed, damage, health. The first ones change nobody's hands.
3. **Small:** 5 to 10%. Above 15% is a change of the design, and is written down as one.
4. The script runs, then 100 matches for each pairing.
5. A line in the list of changes: what, why, what we expect. After two weeks we look whether it came true.

| Sign | Look at first | Not |
|---|---|---|
| One pairing off by more than 5% | The first 8 minutes: does one side lose claims? | Damage of all units |
| A unit nobody makes | Is it open too late? Does the AI know it? | Its health |
| A unit everybody makes | Its answer: too dear, too late? | Its damage |
| Matches too short | How fast halls fall, and the way back | Money |
| Matches too long | What claims hold, minute 35 | Damage |
| People feel weak beside the army | How well bots hit, the band | Bots' health |

**Live:** all these files reload in a running match, as in the other samples. For tests only. In a match with strangers they are fixed from the first second.

## Snowball and coming back

Whoever is ahead should win more often, but not at minute 6. At minute 10, a side with a fifth more worth should win 65 to 70% of the time. We measure exactly that.

| What pulls ahead | What holds against it |
|---|---|
| A third claim | It has to be defended, 300 m from home. Haulers can be robbed |
| Fallen buildings stay down | Rebuilding is 25% faster for whoever is behind. What was learned stays |
| Lost pay for lost bodies | The free body is no joke: three charges bring down a Muster Hall. And one can come back in a body of the army |
| Better bodies | Harm to a side that is ahead pays up to 60% more, from 1.3 times the worth on. The sum is in RULES, 3 |
| Fear of attacking | From minute 35 on claims run dry, from 45 on halls fail |
| Being shut in | Flying, digging or sending out, in each faction. No map has only one way out for people |

No hidden help: whatever holds against it stands in the rules and on the screen.

## People and the army

- **The same weapons.** A bot of level Foreman hits with one shot in three. A good person hits with two in three, and picks better targets. So a person is worth two to three bots of the same body.
- 24 people hold about 60 supply and never more than 70, the army up to 80 of what is left. That limit matters: with one claim, 24 purses together get about three times what the treasury does. So by body count the army is larger, by effect people are.
- **If people decide too little:** the bots hit less, first. If too much: the band gets smaller.

## Fewer people

Bots always fill to 24 on each side, so numbers never change with the size. Only the level of the bots does, as in [AI](AI.md). A second kind of match, 12 against 12 on Loading Bay, has 100 supply, 40 bodies in each army and 12 workers. Not before step 5.

## Questions that only matches can answer

| Question | What we guess |
|---|---|
| Is 1 to 2 s between two rifles too short with an army around? | Yes, if one is hit from three sides at once. Then the army gets less aim, not people more health |
| Does the leader have too much to do, or too little? | Too much in the first evening. That is why the AI has two of the four jobs |
| Do people buy too early and lose too much? | Yes, at first. The scrap of 30% softens it |
| Is waiting for a grub annoying? | Three are kept for people. If that is not enough, five |
| Is the Unseen fair in first person? | Only with the shimmer and the sound at 10 m. If not, the blow does 300, not 430 |
| Do Pilgrims and planted Anvils make defending hopeless? | Bile, drops and ships say no. We look at it with step 3 |
