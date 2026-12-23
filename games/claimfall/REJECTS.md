# Rejects and has-beens: the theme

**The famous war got the heroes. This one got the rejects and the has-beens.** Same jobs, same machines, same stakes, but whoever does it is a little dishevelled, a little past it, and completely serious. The owner's idea of 2026-12-22, *"B Tier Actors"*, and their word after we thought it through: *"i think im good w/ that theme"*

**The owner describes them as *the rejects* and *the has-beens*,** and so do we, in the game, on its page and when we talk about it.

| | Who | How one tells |
|---|---|---|
| **Rejects** | Never made it: too short, too slow, too nervous, failed the test | They try too hard. Gear in the wrong size, one step too many |
| **Has-beens** | Were great once, a long time ago | They do it the way it used to be done. Old medals, stiff knees, the same story again |

It is what others call them. **They would never say it themselves,** and nobody on the field finds it funny.

It replaces [Left behind](LEFT-BEHIND.md). What stays of that page is listed [below](#what-stays-of-left-behind).

## How it works

- **They are real soldiers in a real war.** Nobody says that they are actors. No film sets, no props, no winks at the camera.
- **The joke is how they carry themselves:** stance, movement, voice, and gear that was made for somebody else. Nothing is bolted on to be funny.
- **They think that they are good.** Each one does its best and believes that it looks magnificent. A joke about somebody who gave up is only sad.
- **Buildings and machines are played straight,** old and worn. The people in them and the creatures are the funny part.
- **A few are really good,** and tired of all the others. Without them nobody would see what is wrong with the rest.
- **The names stay:** Roughneck, Nipper, Duelist, Anvil. No puns and no descriptions.
- **The radio** tells of glorious victories in the war that matters. *"Your war is important to us. Please hold."*

| | The Outfit | The Glut | The Halcyon |
|---|---|---|---|
| **Mostly** | Rejects: it took whoever signed | Rejects: the runts of every litter | Has-beens: a very old house, long past its best |
| **Believes** | That the training was enough | That it is terrifying | That everybody is watching |
| **Dishevelled how** | Armour in the wrong size, shirt out, straps undone | Mangy, overbite, one ear down, a cold | Perfect from the front. Patched, pinned and tucked in wrongly at the back |
| **Tries to hide it by** | Standing up straight | Snarling louder | Dignity |

## Flaws that change an ability

The owner wants abilities to follow the characters a little. Five rules:

1. **Every flaw is also an advantage.** The unit is about as strong as before, only different.
2. **Nothing is left to chance.** A flaw never fires by itself at a bad moment. Whoever plays the unit decides, or can count on it.
3. **The enemy sees it and can use it.** One look tells what is going on, from 40 metres.
4. **The body belongs to whoever plays it.** No flaw bends it over, turns the view, stops the feet or takes the weapon out of the hands. See [it is a shooter](#it-is-a-shooter).
5. **At most one unit in three gets one.** All the others show their flaw only in looks, movement and voice. Else nobody can learn 54 units.

**The first four. These numbers are a first draft.** They are not in `abilities.toml` yet, and no fight has been counted with them. They go in with the package that builds the unit, and [the balance](BALANCE.md) decides about them.

| Unit | Ability | Now | With the flaw | What the enemy does |
|---|---|---|---|---|
| **Roughneck** | **Suck it in**, in place of his pep shot | 50% faster for 11 s, costs 20 of 90 health | He pulls in his stomach and is the hero from the poster: 50% faster for 8 s, costs no health. Then the belly drops back and he is out of breath for 3 s: 25% slower, no running, double the spread. He stays upright, and can shoot and look round all the time. Not again for 11 s | Fall back for 8 s, then come |
| **Nipper** | **The late one**, a part of the pack | Four bite together | Three attack. The fourth sneezed, comes 2 s later and its first bite does three times the harm. One hears the sneeze | Turn round after the sneeze |
| **Duelist** | **The flourish** | Nothing | After a kill he may sweep both blades out and up in a grand salute for 1.2 s, and gets 40 of his 125 shield back. He walks and looks as he likes, but cannot strike or parry | Shoot him during the salute |
| **Anvil planted** | **The commander** | Sees 130 m by itself | The hatch closed, it sees 90 m. When she leans out it sees 160 m where she points. She has 45 health. Hit, she drops inside swearing, and comes out again after 20 s with one more plaster | Shoot her, not the tank |

- **The breaker keeps the plain pep shot.** The study in the Fitting Shop opens both.
- **She does not die in the hatch.** Else the best way to beat a tank would be a cheap shot, and the joke would be over after a minute.
- **Bots use them as well,** and have to see them on others: a bot shoots the commander and waits for the salute.

## It is a shooter

The owner on the first 3D Roughneck: *"Keep in mind this is an fps, they won't be leaning over and shit."* So before anything else a body does what a body in a shooter does.

| Always | Never |
|---|---|
| Upright, weapon in both hands, ready to fire in any direction | Leaning over, resting a hand on the knee, a hand at the helmet, a weapon that dangles from one hand |
| Legs follow the feet of whoever plays: ahead, back, sideways, turning on the spot, crouching, jumping, landing | A finished film that has to play to its end |
| Chest, arms and head follow the eyes, 80 degrees up and down, while the legs do something else | Arms that point where the body points |
| Shoots, loads and uses abilities while walking | Standing still for a joke |

**Where the comedy goes instead**

| Where | For example |
|---|---|
| **In how it moves, on top of everything** | The helmet is too large and wobbles a moment later than he does. The belly bounces at each landing. A strap flaps |
| **In first person** | One's own hands, the breath in the helmet, the window that fogs up when he is out of breath |
| **In the voice** | He groans at each jump, and denies it |
| **When nobody steers the body** | Bots that wait, bodies in the queue, players who have not touched a key for 8 seconds, the end of the match. Hands on hips, hitching up the belt, falling asleep standing: all of that is here and only here. It ends at once when a key is pressed or a shot falls |
| **In dying** | One falls the way the last shot pushed |

## Who they are

What one sees at 40 metres comes first. *No change* means that the ability stays exactly as it is, but often the flaw explains it.

### The Outfit

| Unit | Who | What one sees and hears | Ability |
|---|---|---|---|
| **Roughneck** | Signed up for the uniform | Breastplate for somebody slimmer, belly under it, a copper diving helmet a size too large that wobbles a moment later than he does | Suck it in |
| **Rigger** | Has always done it another way | Sits too low in the loader and looks over the edge. Steps back from each finished wall, tilts the head, hits it once more | No change |
| **Breaker** | The largest body and the quietest voice | Armour that is too tight at the arms. Turns sideways through each door and says sorry to it. Shoots, and winces | No change |
| **Skipjack** | Has the jump, not the landing | Magnificent in the air. Lands with a thud and a groan, and the legs need a moment longer than the rest. The player keeps full control | No change |
| **Medlift** | A medic who cannot look at blood | Straight machine. The medic at the ramp holds the healing light with a stretched arm and the face turned away | No change |
| **Anvil** | A commander nobody listens to | Straight machine. She leans out in shirt and braces and points. The gun turns the other way first | The commander |
| **Auditor** | **Really good.** Works alone, for a reason | Everything fits. Sighs when a roughneck comes to stand beside him or her | No change |

### The Glut

| Unit | Who | What one sees and hears | Ability |
|---|---|---|---|
| **Nipper** | The runts, in fours | Lean and low, two scythes arched over the head, leathery skin with pale patches, overbite, one fin that never stands up. Snarls, then sneezes. No dog: no fur, paws or ears | The late one |
| **Nibbler** | A collector | Carries a shiny stone that is not ore, hides it when somebody looks | No change |
| **Popper** | Frightened of everything | Holds its breath. The cheeks get rounder the nearer the enemy is, which is also the warning | No change |
| **Matron** | Mother of four hundred | Heavy lids, walks as at the end of a long night. One grown grub refuses to get off her back | No change |
| **Needler** | Dangerous, and short-sighted | Rears up terribly, then stretches the neck and squints to see who it is | No change |
| **Drifter** | Asleep | Snores. Wakes when it is hit, looks insulted | No change |
| **Old Hunger** | A has-been: once the terror of worlds, now afraid of small things | Lifts its feet over each nipper. Closes its eyes when it charges, which is why it runs straight | No change |
| **Underbite** | **Really good.** Patience itself | Digs in without a sound, waits, never misses. Looks at the nippers as one looks at children in a restaurant | No change |

### The Halcyon

| Unit | Who | What one sees and hears | Ability |
|---|---|---|---|
| **Duelist** | Was the best, six hundred years ago | Tall, porcelain mask, two blades. From behind: the robe is tucked into the belt, over patched long johns | The flourish |
| **Votive** | A butler in a mine | Wipes each piece of ore before it takes it along | No change |
| **Strider** | Always arrives, never as planned | Blinks, as a bot stands with its back to the audience, and turns round slowly as if it had wanted that | No change. With a player it faces where they look |
| **Bulwark** | A guard of honour that falls asleep standing | When nobody steers it the head sinks. The first hard hit wakes it with a start, and up goes the barrier | No change: the barrier has always come up at the first hard hit |
| **Kite** | In love with its reflection | Flies one curve more than needed over water and glass | No change to its way: only when nobody steers it and nothing is near |
| **Unseen** | **Really good.** The best there ever was | Flawless, and nobody has ever seen a performance | No change |

The other units get their rows a small group at a time, before their model is begun. The test for each: **say who it is in one short sentence. If it takes two, it is no character yet.**

## How it looks

Like a good animated film, not like a toy and not like a photograph.

| Wanted | Not |
|---|---|
| Large, clear shapes, a little caricatured: one feature of each body is too large | Even detail everywhere |
| Matte cloth, skin, worn paint | Shine on everything |
| Calm colours. The colour of the side on two or three plates, faded | Bright flat team colour |
| Few parts, each finished to the end | Many parts |
| A face or front that can be read: proud, tired, insulted | Masks without an expression, the same snarl on all |
| Warm low light in a real landscape, also in pictures for review | A grey floor in an empty room |

**High detail stays the aim,** as the owner wants: round where it is round, real folds, real wear. It goes where the eye goes, and the rest is calm.

**Machines are our own machines.** No tank that exists, and none out of another game. The Anvil is a mining machine that was turned into a gun.

## Recognizable, not the same

This does not change: one knows the job and the kind of body within five seconds, and at least three of the six points in [far enough](LOOKS.md#far-enough) are our own, **head and outline always among them**. A dishevelled near-copy is still a near-copy.

## What stays of Left behind

| Stays | Goes |
|---|---|
| [How worn](LEFT-BEHIND.md#how-worn): shape before paint, every mark has a cause | One or two large swapped parts on every unit |
| A limb or weapon is only replaced by a limb or weapon | The planet that nobody told |
| Heads that are ours: the diving helmet, the porcelain mask | The lists for the first and second group. They are not made that way |

**The finished models** stay where they are. Which of them only need a new stance, movement and face, and which need a new body, is decided after the first model in this style.

## In which order

1. Concept pictures of Roughneck, Nipper, Duelist and Anvil. **The owner said yes to the look on 2026-12-22,** with a Nipper closer to a swarm creature than to a dog.
2. **One** model in that style, the Roughneck, **played like in the game:** walking, aiming, shooting, loading and jumping under somebody's keys, seen by another player and from his own eyes. The owner judges again. The first try of 2026-12-22 had the right look, but a body of stiff pieces and movements for a film.
3. One each for the Glut and the Halcyon.
4. Then in groups of four to six, each with its pictures first.

[The comedy](JOKES.md) is gone through once more before voices are written: its lines about the theatre of the Halcyon talk of casts and stages, and here nobody may say so.
