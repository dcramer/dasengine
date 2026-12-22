# Screens, keys and sounds

Everything a player sees, presses and hears. Written 2026-12-21. Words on screens are short, and the same as in [RULES](RULES.md).

**Three rules for all of it**

1. On foot one sees the fight, not the interface. Whatever is not needed now is gone.
2. What a person can do nothing about is not reported.
3. Colour is never the only sign. Shape or a word says the same.

## Keys

All can be changed. Chrome with mouse and keyboard first, a gamepad later for people on foot.

| | On foot | At the wheel | In the air | From above |
|---|---|---|---|---|
| **W A S D** | Walk | Drive, steer | Forward, turn | Move the view |
| **Mouse** | Look | The turret | Nose | Pointer |
| **Left** | Shoot | Main gun | Guns | Choose, draw a box |
| **Right** | Aim, or the second weapon | Aim closer | Second weapon | Do what fits: go, attack, mend, dig |
| **Shift** | Run | - | - | Add to the row of orders |
| **C** | Crouch | Handbrake | Down | - |
| **Space** | Jump. Twice: jets | Brake | Up | Jump to the last alarm |
| **Q E V** | Three abilities | The same | The same | Abilities of what is chosen |
| **X** | Second form, dig in. Hold: grow, merge, the light | Plant | Land and walk | The same for all chosen |
| **H** | Swap to the body one has bought | The same | The same | - |
| **K** | - | Lock it when getting out | The same | Lock a machine against people |
| **Y N** | Yes, no: to a vote, a recall, a question | The same | The same | The same |
| **F** | Use, carry, get in, take over, sit down to lead. Hold: charge | Get out. Hold: horn | Get out, on land. Hold: open the door | Attack on the way |
| **R** | Load | Load | Load | Set the point where new bodies go |
| **1 to 5** | Weapons and tools | Seats | Seats | Groups, up to 0. With Shift: make one |
| **B** | Buy, near a counter | - | - | Build |
| **G** | The tree | The tree | The tree | The tree |
| **T** | Mark what I look at. Hold: a wheel of calls | The same | The same | Put a task there |
| **Z** | Take a band, let it go | The same | The same | Call back the army |
| **M** | Large map | The same | The same | - |
| **Tab** | The board | The same | The same | The same |
| **Enter** | Write. Shift: to all | The same | The same | The same |
| **L** | - | - | - | Hand the lead over |
| **Esc** | Menu. The match goes on | | | Let go of everything |

- **Nothing lies on Ctrl or Alt.** Chrome keeps Ctrl+W, Ctrl+T and Ctrl+N for itself: whoever crouches with Ctrl and walks with W closes the game. Somebody who wants Ctrl anyway gets it only in full screen, where the page may hold all keys, and is told why.
- **Holding or pressing** can be chosen for aiming, crouching and running.
- One key never does two things that somebody could want at the same moment.

## On foot

```
 task: hold the Shelf  +60          [small map]
                                     90 m around


                        +                 (hits, harm from which side)



 health 90  shield 0                 rifle 38
 Q grenade ready  E pep shot 6 s     pay 415   supply 71/96
```

| Thing | When |
|---|---|
| Health, shield, shots until loading | Always. Large and red below a third |
| Abilities | Always, small: ready, or seconds |
| Pay | Always. What came is shown next to it for 2 s with its reason |
| Supply | Only within 40 m of a counter, and while buying |
| The task with the most pay within 250 m | Always one. `T` held shows more |
| Small map | Always. 90 m around on foot, 200 in vehicles |
| Friends | Name and health when one looks at them, or when they are hurt and near |
| Enemies | Health only for 2 s after hitting them. Machines: only a smoke |
| Marks | 8 s, through walls, with metres |
| Warnings | One line at the top, the most important one. See the table of alarms |
| Things done to one | *Held 4 s*, *Slowed*, *Jammed*, *Seen*: a word, seconds, and who did it |

**Hitting** has a sound and a small cross, for shields a glassy one, for armour that takes most of it a dull one. That dull sound teaches the harm table faster than any text.

**Being hit** comes with a direction. **Dying** shows for 3 s who did it, with what, from where, their health, and *what beats it*: one line out of the table of pairs.

## At the wheel, in the air

- Seen from outside, 8 to 14 m behind. The gunner sees through the sight.
- A small drawing of the machine shows which side is damaged and who sits where.
- **Planted Anvil:** the view goes up. A map of the land with everything the side sees, a ring where nothing reaches (under 25 m), a ring at 200, flight time under the pointer, friends in the circle in red.
- **Fighters:** a mark where the target will be when the shot arrives. A line to the ground below. Warning before cliffs.
- **Great ships:** the helm sees around the ship, batteries see their half, the captain sees a map and all calls.

## From above

```
 ore 640  vapour 220  supply 88/112  workers 14/18      12:40      hold back 30%
 [workers: AI] [buildings: me] [studies: AI] [army: me]
 
                    (the land, seen at 55 degrees, 60 to 220 m up)

 [map]      [what is chosen: 12 bodies]       [what it can do]      [wishes: Motor Works 7]
                                                                     [tasks: 3, 120 pay]
```

| Thing | How it behaves |
|---|---|
| **Choose** | One, a box, all of a kind with two clicks, groups. A person's body can be chosen to look at it, never to order it |
| **Right mouse** | Shows before the click what will happen: the pointer changes |
| **Building** | A ghost, red with a reason in words. Shows fields, mulch, and which gates it would shut |
| **What falls with it** | Looking at a building shows lines to all that needs it |
| **Unused things** | At the edge: idle workers, empty queues, free add-ons, a claim with room. One key goes through them |
| **Wishes** | What people voted for, with names |
| **Money of the side** | A list of all that was spent. Everybody can open it |
| **Jobs** | Four switches: me or the AI. What the AI is about to do stands there, and one click forbids it |
| **People** | Small pictures: body, health, where, what they do. A click goes there |

The view shows only what the side sees: clear, or grey with the last known buildings.

## The tree (`G`)

One page for each faction, the same for people and leader. From left to right as time goes. Each thing is a card in one of six states: **closed** (with what is missing), **open**, **wished** (with how many), **under way** (with seconds), **there** (with how many), **lost**. Second page: the enemy's tree as far as somebody saw it, with *when*. Pointing at a unit shows what it is good for, what beats it, its price, and a turning model.

## Buying (`B`)

Bodies in the order of the tree. Each card: picture, price in pay, supply, seconds, one line *"good against ..."*. On top: *your side has no answer to ships*, if that is so. The last three can be bought with one key. What one cannot pay says in how many seconds one could.

## Coming back

The map, all places with seconds, how safe they are, and who fights there. One's last ones first. Under it the shop. A key for *with my band*, *with my friends*.

## Before and after

| Screen | On it |
|---|---|
| **First page** | *Play* (the next match with room), *Alone with bots*, *Learn*, *Friends* by a link, *Settings*. Behind it a real battle of bots |
| **Loading** | The map from above with names, the plan of the match, what one has not tried yet. At most 20 s to the first step on a line of 50 Mbit/s, the rest comes while one plays |
| **Gathering** | Both sides, votes for map, faction and leader, talk |
| **After** | Both trees minute by minute, a curve of worth with the three moments that decided it, who did what best in words (*"broke the light twice"*), a rematch. No ranks in the first version |
| **Watching** | Any side, free view, only with 60 s of delay in a match with people |

## The first ten minutes

One match against the level Visitor, on half of Dry Quarry. A voice of one's own faction. Each step waits until one did it, and can be skipped.

| Minute | One learns |
|---|---|
| 0 to 1 | Walk, look, shoot at a cardboard manager |
| 1 to 2 | Carry one load of ore. Pay arrives |
| 2 to 3 | Weld a Bunkhouse faster |
| 3 to 5 | The first raid. Marking, holding with four bots |
| 5 to 6 | Buy a breaker. Why the Scorcher does not mind rifles |
| 6 to 8 | Break into a small hall, put a charge at the works, get out |
| 8 to 10 | The first Anvil rolls out of the gate. One may drive |

**A second lesson** for whoever wants to lead: 12 minutes, first with only the buildings, then with the army, then with people's tasks. **A place to try things** has every body, a wall of targets and no end.

## Alarms

One line, one sound, one mark. The upper ones silence the lower ones for 6 s.

| # | What | Who hears it |
|---|---|---|
| 1 | Last call. Our hall is falling | All |
| 2 | Final Notice counting, with the place once somebody saw it | All |
| 3 | Enemy at the works, charge set | All within 300 m, and the leader |
| 4 | Workers are being hit | Leader, all within 200 m |
| 5 | A building burns | Leader, all within 200 m |
| 6 | A great ship was seen | All |
| 7 | Something hidden is near, no detector | Whoever is near |
| 8 | Supply is full, a queue is empty, a claim runs dry | Leader |
| 9 | A study or building is done | Leader, and whoever wished it |

## Sound

Made as texts like all sounds of the engine (`cargo das hear`), later with recordings where a text is not good enough. **One must know who comes before seeing them.**

| Group | How many | What it must do |
|---|---|---|
| Weapons | 48 + 12 of buildings | Near, far and through walls are three different sounds. The faction can be heard |
| Abilities | 104 | The time before it works has a sound of its own. That is part of its answer |
| Steps, engines, wings | 54 | Light, armoured, hull and huge can be told apart at 25, 40 and 70 m |
| Buildings | 52 x 3 | Working, burning, falling |
| Voices of bodies | 54 x 14 lines | Chosen, go, attack, hurt, dying, bought, three [jokes](JOKES.md#a-line-for-each-unit) |
| Voice of the side | 3 x 60 lines | Alarms, studies, the count |
| Interface | 30 | Quiet |
| Music | 3 factions x 4 states | Calm, near, fight, last call. Moves from one to the other on the beat |

At most 32 sounds at once near an ear, the important ones first. Voices need people who speak them, or a licence for whatever makes them: decide in step 5. Until then text.

## Settings

| | |
|---|---|
| **Picture** | Four levels, one that finds itself, how far one sees, how many props. Never fewer enemies |
| **View** | 70 to 110 degrees, shaking and blur off |
| **Help** | Size of letters 80 to 160%, high contrast around bodies, three sets of colours for the sides, text for every voice with its direction, flashes softer, blood of the Glut in green or off |
| **Hands** | All keys, press instead of hold, help with aiming for a gamepad |
| **Jokes** | All, few, none. *None* leaves every piece of information |
| **Sound** | Everything, music, voices, alarms, talk: each alone |
| **Bots** | How much they talk, whether they come along by themselves |

## Languages

English first. All text lies in one file for each language from the first day, no sentence is put together out of parts, and every line has a note about where it stands. German is the second, because its words are the longest. Jokes are written anew, not translated.
