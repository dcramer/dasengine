# How the AI works

The AI has four jobs: it **leads** a side when nobody wants to, moves the **squads**, plays each **unit**, and stands in for **missing players**. Firestorm came out without working bots. Here one person has to be able to have a whole good match, so the AI is not an extra.

## Rules for all of it

1. **It plays the same game.** It knows only what its side has seen, pays the same prices, and sends the same wishes as a player. Only the level *Unfair* gets more ore, and says so.
2. **It says why.** Every choice leaves a note, as `world.note` does in Lowlight. `cargo das ask` and the page `/why` show it. Players see the short form: *"Building a Flak Post: they have a Roost."*
3. **It repeats.** Same seed, same match.
4. **It has a budget:** 2 ms of the 8 ms that a step may take, for 134 bodies of the army and up to 47 stand-ins for players. Past that it thinks less often, farthest from people first.
5. **What it knows about the game is data.** Openings, plays and what a unit is good for are texts that reload while a match runs.

## 1. The leader

It runs once a second, in four parts that can each be handed to a person: **workers, buildings, studies, army**.

**What it believes.** For each thing of the enemy that its side saw: what, where, when. Beliefs fade. Something not seen for two minutes counts half. From this it guesses which part of the tree the enemy has: whoever was seen with a Lift Pad may have Nightshifts in 90 seconds.

**An opening** is a text. Each faction starts with four, and one is chosen by chance, by map and by what worked against this enemy earlier in the evening:

```toml
# openings.toml
two_gates = { name = "Two gates", steps = ["bunkhouse", "muster_hall", "gas_rig", "muster_hall", "workshop", "double_shift", "claim", "fitting_shop", "motor_works", "lift_pad"],
              likes = { roughneck = 6, breaker = 2, medlift = 1 }, leave = "seen: undercroft, choir, blind_chapel" }
```

While it follows an opening, three fifths of what comes in go to its steps and two fifths to bodies. Supply, workers and rigs come by themselves. When each of the twelve gets where stands in [NUMBERS](NUMBERS.md#the-openings-of-the-ai-against-the-clock).

| The Outfit | The Glut | The Halcyon |
|---|---|---|
| Two gates: people on foot, early | Flood: nippers before anything else | Four Thresholds: everything at once, at minute 7 |
| Rolling gate: Scorchers, then Anvils | Three nests: claims first, army late | Blind Chapel: the Unseen behind the lines |
| Night work: Nightshifts at the mines | Roost: skimmers everywhere at once | Sky Arch: Augurs, then Lenses |
| Fortress: hold two claims, Overtimes and Chairmen | Undercroft: underbites that creep forward | Long table: three claims, Pilgrims, Paragon |

**After the opening** it weighs what it could do next. Each has a score from 0 to 1, and the best that it can pay for wins:

| Need | Goes up when |
|---|---|
| Supply | Less than 8 is free, or a production queue will need it in 30 seconds |
| Workers | A claim has room |
| Another claim | Money comes in slower than halls can spend it, or a claim is nearly dry |
| Cover | An attack was seen on the way, or hidden or flying bodies are likely and there is no answer |
| More halls | More than 400 ore lie unused |
| The next step of the tree | The army is not smaller than the enemy's, or the enemy's tree is ahead |
| Studies | The army has more than 30 supply of one kind |

**What army to make.** We do not write by hand what beats what. A tool plays each pair of units against each other for the same price, a few hundred times without a picture, and writes a table. The leader takes what does best against what it believes the enemy has, mixed with what its opening likes. After every change of a number the table is made again. The same tool tells us which unit is useless.

**With people:**

- Its voice says what it does, in short, at most every 20 seconds.
- It counts what players vote for as a score of its own.
- It puts pay on what it cannot do well: scouting, holding a light, breaking into a hall.
- If a person who leads does nothing for 60 seconds, it asks. After 15 more it takes over, until they come back.

## 2. Squads

Lowlight has eight plays: Escort, Hold, Strike, Feint, Pincer, Ambush, Scout and Breach. They become a ready-made part, without rooms, and with any number of enemies. New ones here:

| Play | What they do | Begins when |
|---|---|---|
| **Drop** | A Medlift, Lantern, drifter or Mouth lands eight behind the lines, and picks them up again | The mines are open and the enemy's army is away |
| **Raid** | Fast ones kill workers and never stay longer than 12 seconds | Always, with few |
| **Siege** | Anvils, underbites or Pilgrims go forward in steps, one half always ready | The enemy sits behind cover |
| **Shut in** | Stand before the ramp, out of reach, while the leader takes claims | Ahead in army, behind in tree |
| **Break in** | Clear the gate, get to the works, set a charge, leave | A hall burns or nobody is home |
| **Fall back** | Everybody goes to cover or a healer together, slowest first | They would lose, by the table of pairs |

- A squad is 4 to 20 bodies that look for one way together, and keep their places in it: tough ones in front, long reach behind, casters in the middle.
- **Before each fight** the squad adds up both sides with the table of pairs. Below 0.7 to 1 it leaves. Bold leaders move that number.
- A person who takes a band becomes its head. What the squad did before ends there.

## 3. Units

One small mind for all, and a text for each kind that says how it differs. `parts/behaviours` already reads such texts, and 1,000 minds take 0.7 ms.

| Habit | Who | How |
|---|---|---|
| **Keep away** | Everybody with more reach than their target | Shoot, step back while reloading |
| **Pick well** | All | What it hurts most, what is nearly dead, then what is close. Never more than needed on one |
| **Spread** | Light bodies | Away from each other when shells, storms or poppers are about |
| **Save itself** | Striders, gritbacks, vehicles, ships | Blink, dig in or drive home at a set part of health |
| **Cast** | 20 units with an ability | Only if what it would hit is worth its price. Keeps a storm for three or more |
| **Plant** | Anvil, underbite, picket | Where the leader says, or where the way narrows. Knows its shortest reach |
| **Wait hidden** | Unseen, Nightshift, clause, Auditor | Leaves when a detector is near, not when it is hit |

How each of the 54 does it is in the column *The AI* of [the units](UNITS.md).

**Getting there.** Groups share one field of ways for each size of body and target, instead of one search for each unit: an order to 67 bodies would otherwise need nine ticks and the budget of a whole step. Flyers go straight, over hills, around flak that they know of.

**Workers** need no minds: dig, carry, back. They run to the next claim when shot at, and the leader brings them home.

## 4. Stand-ins for players

They are people, so they must feel like people: they buy what the side lacks, follow tasks, answer calls, come along when you mark something, and make mistakes.

- They use the bodies, purses and screens of a player, and go when a person joins. The person can take over exactly that one.
- Each has a taste: a driver, a pilot, a mender, a scout, a raider. So a side of bots shows the whole tree by itself.
- They leave the best to people: a stand-in does not take the last supply for a Chairman when a person has the pay for one.

## Levels

| Level | Reacts after | Hits | Leader | Plays |
|---|---|---|---|---|
| **Visitor** | 0.8 s | 1 in 6 | Forgets things, one front | Hold, Strike |
| **Worker** | 0.5 s | 1 in 4 | Follows its opening | And Escort, Raid |
| **Foreman** | 0.35 s | 1 in 3 | Changes its plan by what it saw | All |
| **Rival** | 0.25 s | 2 in 5 | Two fronts, scouts all the time | All, several at once |
| **Unfair** | 0.25 s | 2 in 5 | As Rival, with 30% more ore | All |

A match against bots starts one level below what somebody won last.

## How we know that it works

| Question | Test |
|---|---|
| Is it fair? | 100 matches for each of the six pairings, without pictures. Each between 45 and 55% |
| Is each unit used? | The same matches. Every unit is made in one of ten, none is in more than half of all armies |
| Is it better on a higher level? | Each level wins 80% against the one below |
| Does it stand about? | Less than 3% of the time, as in Lowlight |
| Does it cheat? | Two worlds that differ only in what it cannot see: it does the same in both |
| Does it fit? | 2 ms for all minds and ways, 250 bodies, outdoors, the slowest 1 in 100 |
| Is it fun? | People. No test says that |
