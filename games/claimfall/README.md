# Claimfall

*Working title. A design, no code yet. Written 2026-12-21.*

A shooter inside a strategy game. Two sides of 24 fight over a mining claim with bases that one can walk through, workers that one can rob, an army of bots, and a whole tech tree. One player on each side leads from above. Everybody else is a unit in the army, from a rifleman to the crew of a ship.

It is **a comedy about the great strategy games** and everybody who plays them, played in the manner of Command & Conquer: Renegade and Firestorm. In those games one is the hand from above. Here one is somebody it clicks on. Names, looks and jokes are our own.

| | The Outfit | The Glut | The Halcyon |
|---|---|---|---|
| Who | A mining firm that bills its workers for the air | A hunger that learned to plan | Beings of light who find you exhausting |
| Units, buildings, steps of study | 18, 17, 31 | 17, 19, 30 | 19, 16, 27 |

## Read

**Start with DESIGN.** Then, by what you want to know:

| Question | File |
|---|---|
| What is this game? | [DESIGN](DESIGN.md) |
| How does each mechanic work, with every edge case? | [RULES](RULES.md) |
| What can be built, made and learned? | [TREE](TREE.md) |
| What is each unit like to play, and what beats it? | [UNITS](UNITS.md) |
| What does each ability and study do exactly? | [ABILITIES](ABILITIES.md), made by a script |
| Health, damage, speed, reach, seconds until dead, openings | [NUMBERS](NUMBERS.md), made by a script |
| How is it balanced, and how do numbers change? | [BALANCE](BALANCE.md) |
| Which maps, and how are they made? | [MAPS](MAPS.md), measured in [MAPS-CHECKED](MAPS-CHECKED.md) |
| How do leader, squads, units and stand-ins think? | [AI](AI.md) |
| Which keys, screens, alarms and sounds? | [SCREENS](SCREENS.md) |
| Everything to implement, package by package | [BUILD](BUILD.md) |
| In which order, with which marks and risks? | [PLAN](PLAN.md) |
| What is the theme, and what are the new names and designs? | [NO-BUDGET](NO-BUDGET.md). Names are open, the best proposal is in [NEON](NEON.md). [PATCHED](PATCHED.md) came before it and was not accepted |
| What is funny about it, and where do the eggs hide? | [JOKES](JOKES.md) |
| What is the art style, for all and for each race? | [STYLE](STYLE.md) |
| What does each unit and building look like? | [LOOKS](LOOKS.md) |
| Which models are there, in which order, and how far are we? | [MODELS](MODELS.md) |
| How do we make models with Astra? | [ART](ART.md), [CONTEST](CONTEST.md) |
| What do we look at, and how far do we keep from it? | [REFERENCE](REFERENCE.md) |
| What can the engine not do yet? | [Gaps](../../docs/gaps.md), section E |

## Data

The game will read these files itself. A number is changed there and nowhere else.

| File | Checked by |
|---|---|
| `numbers.toml`, `buildings.toml`, `studies.toml`, `abilities.toml`, `rules.toml`, `openings.toml` | `python3 -I games/claimfall/numbers.py`: 1,128 fights, 14 openings, and whether all files agree |
| `maps.toml` | `python3 -I games/claimfall/maps.py`: walks, ramps, doors, lanes, claims. Draws each map |
