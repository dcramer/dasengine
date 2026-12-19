# From a demo to a game

Written 2026-12-18, after playing Lowlight next to another browser game of the same kind that had far more human
care, and against what players know from Natural Selection 2, Dead Space and Doom. Tick what is done, with a picture looked at.

## Where Lowlight stood

| | Lowlight | What polished games do |
|---|---|---|
| Places | The same grey grid on every wall, lit evenly. You know the room only from the map | Each room has one landmark, one colour of light, a sign over every door, and dark between |
| First minute | A list of keys, then a bare wall before your eyes | A title, a choice of side, a view of the way out, one clear thing to do |
| Weapon | A plain grey block | The most detailed thing in the game, and it shows its own rounds |
| Brood | Round and smooth. Hard to tell apart at a distance | Outlines you know in a split second: low and flat, tall and thin, wide and heavy |
| Match | Wells, ore, five buildings each, bodies and guns for points | The same, and research that opens new things, squads, and places worth fighting over |
| Overseer | Places buildings, sends everyone to one point | Picks people, gives groups their own orders, sees only what the side sees |
| Ahead already | Hundreds of players, light that bounces, mirrors, cloth, sound from every surface, calls, two languages | |

## Order of work

1. **The station becomes a place.** Wall panels with depth in place of the grid, several kinds for each room. A landmark
   and a colour for each room. Signs over the ways. Lamps in pools with dark between them, since the game is about light. **Done 2026-12-18**: `client/art/walls.py`, `marks.py` and `cave.py`.
2. **The first minute.** A title over a view of the station, the choice of side, everybody starts with their eyes on the way
   out, and the goal is a place that one can see. **Done 2026-12-18**: `next.rs` always says one thing to do, and where.
3. **Weapons and hands.** Finer forms, a screen with the rounds on it, sights to look through. The rifle is **done
   2026-12-18**: `client/art/rifle.py`, and so is the shotgun. The launcher still looks older.
4. **The match.** Research and squads are **done 2026-12-18**: `studies.rs` and `order::SEND`. The overseer sees
   every well by name and whose it is. Everybody sees the last core or heart break apart: `ending.rs`.
5. **The brood.** The nest spreads over floors and walls: **done 2026-12-18**, `client/art/growth.py` and `nest.rs`. The
   three creatures from Blender have outlines that one can tell apart, looked at next to each other.
6. **Fairness and pace**, measured with many matches of bots after each change to the rules.

A step is done when a picture from the real browser stands next to one of a polished game and I would not be ashamed of it.

## What a player would trip over

A review on 2026-12-18 went through the code as a player's first half hour. Done since then: each button of the brood keeps its own ability, weapons cannot be hurried by changing them, hopping does not get faster, the view turns evenly on fast screens, the red arc points at the attacker, markers fit the zoom and are seen from above, grenades show whom they hit, the crosshair shows the real spread, changing sides or to a lesser body asks first, the overseer keeps their gun, names are not given twice, the death view stays out of walls and says who did it, and there are settings for the field of view and an inverted mouse.

Still open, worst first:

1. Your own spit and grenades appear late, because only the server makes them. Draw a stand-in at once.
2. "You hit" waits three ticks longer than it must, like all announcements.
3. An empty gun is silent. Play `empty` and say where to go.
4. The page says yes and the server no: where a building may stand, and whether a supply has power. Move both checks into the shared crate.
5. Becoming something else takes no time and cannot be seen by others.
6. The map view moves in steps of a tick, and zooms to its middle and not to the pointer.
7. Calls are not on the small map. No countdown to the next match.
8. Settings: hold or toggle for crouching and aiming, less shaking.
9. Only by playing: stairs may jolt the eye, jumps may float, the rifle may feel weak.
