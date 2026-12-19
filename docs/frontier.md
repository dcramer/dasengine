# Cutting edge, system by system

We aim for the front in every major system. Agents make code cheap, so ambition is not the limit. Proof is: each system has to show it is good, and a person has to agree. So we take systems in order.

**Our aims are targets, not results.** Bars marked * were read only in search summaries or are common knowledge, and must be checked before we build that system. Each system is built on its own test bench, and joins the games when it meets its number.

| System | Who sets the bar | We aim for | We will know by | When |
|---|---|---|---|---|
| **Entities** | Unity DOTS, flecs, Bevy | Everything readable and changeable by name, in a small download | Size in the browser. Time to visit 100,000 entities | M0 |
| **Sync** | Unreal Iris, Overwatch* | 250 players in one world, 200 in one place, 256 to 512 kbit/s each | Bots, every milestone | M0–M1 |
| **Places** | Star Citizen* | Walk, fight and cross over between moving, turning ships | Corrections, compared with still ground | M0–M1 |
| **Prediction and hits** | Overwatch*, Valve | Fair at 100 ms of delay | Correction size. Blind play tests | M1 |
| **Movement** | Unreal Mover, Rockstar's horses* | Any surface, any "up", exact on both sides | Bots measure stopping, turning and slopes | M1 |
| **Physics** | Box3D, Jolt, Havok* | The same result on server and browser. Hundreds of bodies awake at once, and a whole machine counts as one | Same scenes in other engines | M0–M3 |
| **Player-built machines** | Space Engineers 2* | 5,000 parts and more, with hundreds of players about | Data and time to break one in two | M3 |
| **Destruction** | Embark (The Finals)* | The server owns every piece that matters | Data sent per broken wall | M3 |
| **Animation** | Ubisoft motion matching, Naughty Dog | Planted feet, matching from a motion library, hundreds of bodies | Foot slide. Pose jumps. Blind pairs | M1–M2 |
| **Geometry** | Unreal Nanite, Capcom | Small clusters with fixed detail levels first. Continuous detail if it wins its test | Triangles in view at 60 frames a second | M2 |
| **Bounced light** | Unreal Lumen, id Tech 8 | Live indoors, without ray-tracing hardware | Compared with a slow, exact picture | M2 |
| **Shadows** | Unreal, Call of Duty | Sharp up close, stable, stored when nothing moves, with a hard time limit | Same comparison. Time per frame | M2 |
| **Reflections** | Unreal Lumen | Believable on floors, metal and water | Same comparison | M2 |
| **Sharpening over time** | Unreal TSR, AMD FSR | Close to full resolution at about 0.6 of the size | Picture difference on moving scenes | M2 |
| **Characters up close** | Naughty Dog, Unreal | Skin, eyes and cloth that hold up. Hair will be behind | A person's eye | M2 |
| **Effects** | Unreal Niagara | 250,000 particles on a mid-range PC, all described in data. More if measured | Particles per millisecond | M1–M3 |
| **Sky, air and clouds** | Rockstar, Guerrilla | One system for sky, fog and weather, that works from the ground and from space | Reference photos and a person's eye | M4 |
| **Terrain and plants** | Guerrilla, Rockstar, Unreal | Natural ground that looks sculpted up close, can be dug anywhere, is dense with plants and streams without holes. Never blocky | Reference photos. Holes seen in a bot's journey | M4 |
| **Ground to space** | No Man's Sky* | No loading screen, no visible jumps | Longest frame on the way up. Changes a viewer notices | M4 |
| **Creatures and crowds** | Rockstar*, Naughty Dog, Ubisoft | Every choice can be explained. Thousands exist | Share of time with a clear goal | M1–M4 |
| **Paths** | Recast, Unreal | Update while buildings rise and fall | Time from change to new path | M1–M3 |
| **Sound** | Steam Audio, Ubisoft (Siege)* | Sound travels through doorways and changes when walls do | Known room shapes. Blind listening | M1–M3 |
| **Menus and text** | The browser itself | Every language, screen readers, no delay | Accessibility checks | M1–M3 |
| **Asset build** | Guerrilla, Roblox | Only what changed is rebuilt. Far objects are merged on the server | Seconds from change to play | M1–M2 |
| **Loading** | PlayCanvas and other web-first engines | First picture after 1.5 MB, playable after 8 MB. Time to full quality is measured too | Measured on a slow connection | M0–M2 |
| **Agent tools** | No clear leader | Ask, change, step back in time, prove | Agent tasks, and false "done" claims | M0–M1 |
| **Performance tools** | Unreal Insights | Names the cause, not only the number | Time for an agent to find a planted slowdown | M0–M2 |

**Known limits.** Browsers give no access to ray-tracing hardware, mesh shaders or a desktop's memory. Where that matters, we look for a different way to a similar picture, and say so when there is none.

**Before a system is built,** its author reads the best published work on it, writes down what we take and what we do differently, and sets the number we have to beat.
