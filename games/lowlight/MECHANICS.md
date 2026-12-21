# Lowlight next to Natural Selection 2

Written 2026-12-20. The goal is not to copy Natural Selection 2, but to go further than it: more ways for a match to go,
and a map whose rooms matter for different reasons.

## Numbers of Natural Selection 2

From a fan wiki, last edited in 2022 and 2023, so they may differ from the game of today. An empty place means that no
page that could be read gave the number. Nothing here is filled in from memory.

| What | Number | From |
|---|---|---|
| Assault rifle | 50 rounds, 200 spare, one round each 0.055 s | [rifle](https://wiki.biligame.com/ns2cn/%E7%AA%81%E5%87%BB%E6%AD%A5%E6%9E%AA) |
| Shotgun | 17 pellets of 10, 6 rounds, 24 spare, one shot each 0.88 s. 20 of one's own resources, after 20 of the team's | [shotgun](https://wiki.biligame.com/ns2cn/%E9%9C%B0%E5%BC%B9%E6%9E%AA) |
| Machine gun | 100 rounds, 400 spare | [marines](https://wiki.biligame.com/ns2cn/%E8%BE%B9%E5%A2%83%E9%99%86%E6%88%98%E9%98%9F) |
| Skulk | 75 health, 10 armour | [rifle](https://wiki.biligame.com/ns2cn/%E7%AA%81%E5%87%BB%E6%AD%A5%E6%9E%AA) |
| Gorge, lerk, fade, onos | | |
| Resource tower of the marines | 10, built in 12 s, 2400 health and 1050 armour | [resources](https://wiki.biligame.com/ns2cn/%E8%B5%84%E6%BA%90%E6%A8%A1%E5%9E%8B) |
| Resource tower of the aliens | 8, grows in 30 s, or 10 s with help, 2000 health and 200 armour | the same |
| What a tower brings | 1 for the team and 0.1 for each player, every 6 s. At most 200 and 100 | the same |
| Weapons 1, 2, 3 | 10, 20 and 30% more damage | [arms lab](https://wiki.biligame.com/ns2cn/%E5%86%9B%E5%A4%87%E5%8D%87%E7%BA%A7) |
| Armour 1, 2, 3 | 20, 40 and 60 more, on top of 30 | the same |
| Map | 4 to 5 places for a base, 9 to 11 resource nodes | [forum](https://forums.unknownworlds.com/discussion/comment/2092543) |

## Mechanics, one by one

| Natural Selection 2 | Lowlight |
|---|---|
| A commander in a chair, everybody else on the ground | The same: the overseer |
| Team resources and personal resources | The same: ore and points |
| Towers on fixed nodes | The same: pumps and roots on wells |
| Power nodes light a room and run its machines | The same, and light itself is a weapon: bounced light, lamps that can be shot dark |
| Weapons and bodies open with research | Since 2026-12-20 |
| Few rounds, and an armory to fill up | Since 2026-12-20: at most three magazines, one every three seconds |
| Everybody can look at the tech tree | Since 2026-12-20: `KeyG` |
| Messages about what is attacked, built and lost | Since 2026-12-20, with the room |
| A second base opens more of the tree | Missing |
| Hive types: shell, spur or veil | Missing. See "choices" below |
| Ammunition and medicine dropped by the commander | Since 2026-12-20, for ore, and spores for the brood |
| Scan, distress beacon, nano shield | A flare lights a room and shows who is in it, a scent does so for the brood, and a blackout takes a room's power. No beacon or shield |
| Phase gates and tunnels | Missing |
| Infestation that alien buildings need | The nest spreads, but only for the eye |
| Doors that open for everybody, and can be welded shut | Since 2026-12-20: they slide open with power, and have to be pushed without it. A torch welds one shut in 4 seconds. It holds for 75 seconds or 2600 harm, two at a time, and a torch cuts it open again. The low ways stay open |
| Vents for the small | The same: low ways, and walls to climb |
| Flight, jetpacks, walkers | Missing |

## What goes beyond it

1. **Choices that shut others.** In Natural Selection 2 a long match ends with everything learned. Here a side picks one of
   three ways, and the other two are gone for this match. So two matches differ, and the enemy has to find out which it is.
2. **Rooms that give something.** There a room is a node or a base. Here whoever holds a room with a machine of its own
   gets what that machine does, and loses it with the room. So a side fights for the room it needs, not for the nearest.
3. **A station that changes.** Something small goes wrong every minute or two, with a warning: a pipe bursts and its steam
   hides whoever is behind it, a door jams, a room's machine breaks down, or the lights of a room go out. Whoever goes there
   can mend most of it, and gets a few points. And every five to six minutes the reactor fails. A siren warns for 20 seconds, the light sags, and
   then room after room goes dark, from the reactor outwards. Turrets stop, doors have to be pushed, and the brood attacks.
   Wardens who hold the reactor's room can start it again within 16 seconds, and are paid for it. If nobody does, the
   power comes back after 100 seconds and the brood is paid. So both sides have to decide who goes, and who stays.
- **Scouting that pays.** Both sides begin in one of several homes, 130 to 180 metres apart, or closer when a side has 8 players or fewer, and neither knows where the other one is. Whoever looks in the wrong place loses time, and whoever finds the right one can plan for it. Ore is only known in rooms where somebody has been.
- **A station that is dealt anew.** Ore, sealed doors, closed halls, cover, dead lamps, torn cables and fires follow rules and chance, so nobody learns a map by heart.
- **A den behind a blast door.** When the brood lives in The Deep, its second way in stays shut until wardens learn cutting torches and spend 45 seconds at it.
- **Squads with plans.** Bots of one side escort, hold, strike, feint, come from two sides, lie in wait or scout, mostly as their overseer asks. Those who are losing build more to defend themselves.
- **Slow at first.** What a side learns needs wells, not only ore, so growth has to be fought for.

## Added on 2026-12-20, in the evening

- **A match waits for you.** The first person sees a menu with "Start game", and nothing happens on the station before.
- **Finds are told, not known.** Whoever sees ore or the enemy's home marks it with `V`. That sends a line with what it is and where to their side, and only then the others see it on their maps. Bots do the same.
- **No turrets at the start.** A turret or a spiker needs two wells. In Natural Selection 2 a side starts with 60 resources and an extractor costs 10. Here it has 20 ore, and a pump costs 11.
- **Rooms have a use.** The middle is a forum where everybody met. There is a laboratory with a cell that did not hold, a cafeteria, and a greenhouse that has grown wild.
- **Every vent is a short cut** of at least 24 metres. The test `every_vent_is_a_short_cut` measures it. One is spared: the way out of the den while its blast door is shut.
- **Skitters break sooner** (80 health in place of 95). In 12 matches of bots each side then won 6. With 95 the brood won 10.
- **Buildings have levels, and gear hangs on them.** The command post and the heart grow to level 2 and 3. Level 2 opens the first step of each way, heavy plates and the armoury (or deep wombs), and only those open launchers and brutes. Level 3 opens the last step of each way. Each level makes a building 40% tougher, larger and brighter, so a scout sees how far the others are. A level stays when the building falls and is put up again.
