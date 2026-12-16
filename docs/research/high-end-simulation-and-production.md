# What high-end engines do outside rendering, and what we can use

Question: what have the best studios published about simulation, characters, AI, multiplayer, sound, tools and production? Which of it fits a browser client with a Rust server, built mostly by agents?

Date read for every link: 2026-12-14.

## How to read this

| Mark | Meaning |
|---|---|
| [P] | Primary source: the maker's own talk, slides, paper, docs or patent. We read its text today |
| [S] | Second-hand account, such as a news report. We read it today |
| [E] | **Seen only in a search extract today.** The page itself was not opened. Treat it as a lead, not a fact |
| [J] | Our judgement. No source proves it |

**Why there are so many [E] marks.** The shared search allowance ran out at first. Later, name lookup on this machine failed, so no page could be opened, and only searching still worked. Pages found after that could not be opened. Section 10 lists what this affects.

**Sources we did not use.** No leaked source code, no material from studio hacks, and no Unreal Engine source. Unreal facts come from its public documentation, news posts and forum.

**Sizes.** *Small* is one focused agent task with a test. *Medium* is several tasks plus a person judging the result. *Large* is a long project with real risk of failure. All sizes are [J].

Terms used throughout:

| Term | Meaning |
|---|---|
| Tick | One fixed step of the simulation |
| ECS | Entity component system. An object is an id with pieces of data attached. Functions run over all objects that have certain data |
| NPC | Non-player character |
| Navmesh | Navigation mesh. A simplified map of where characters can walk |
| Level of detail (LOD) | Doing cheaper work for things that matter less right now |
| Prediction | The client runs its own player at once, without waiting for the server |
| Rollback | When the server disagrees, the client goes back to the server's state and replays newer inputs |
| Motion matching | Picking the best next frame from a large set of recorded motion, many times a second |
| Blackboard | A shared table of named facts that several systems read and write |

Related notes: [simulation-systems.md](simulation-systems.md) (what to build), [networking.md](networking.md), [agent-tooling.md](agent-tooling.md), [engine-landscape.md](engine-landscape.md). This note covers what specific studios published.

## 1. Short version

1. **The best published ideas are about seeing and checking, not about clever simulation.** Guerrilla's step-back debugger, Rare's small-world tests and Guerrilla's shared build store each changed how the whole studio worked. They cost little next to their effect, and we expect them to help agents even more than people [J].
2. **"Alive" is mostly many small, correct reactions.** Red Dead Redemption 2 had about 300,000 animations. Grand Theft Auto VI has over 600,000 ([TechRadar](https://techradar.com/gaming/rockstar-reveals-it-built-a-gta-6-team-that-focused-solely-on-creating-more-realistic-npcs-with-over-600-000-animations-twice-as-many-as-red-dead-redemption-2-had)) [S]. We cannot match that volume. We can match the *coverage*: everything that happens near an NPC gets some reaction.
3. **Good AI is fair and readable before it is smart.** The Last of Us swapped an exact sight test for a cruder one, because players could predict it. Splinter Cell put fairness first in its list of goals.
4. **Every large world fakes distance.** The pattern is the same everywhere: a cheap record, a simple version, a full version, and a budget that decides who gets which.
5. **Epic is moving toward our position.** Unreal 6 drops Blueprints and Actors for a text language and a new object model, with "AI operability" as a stated goal ([Game Developer](https://www.gamedeveloper.com/programming/unreal-engine-6-to-remove-blueprints-and-actor-gameplay-framework-from-the-beginning)) [S]. That supports text over graphs.
6. **Five patent families need care.** Three sit close to things we might build: animation selection, road traffic, and merging sessions. See section 2.
7. **Taste does not automate.** Naughty Dog says half of its AI implementation decisions answered videos of people playing ([Game AI Pro 2, ch. 34](http://www.gameaipro.com/GameAIPro2/GameAIPro2_Chapter34_Human_Enemy_AI_in_The_Last_of_Us.pdf)) [P]. Plan for people to watch clips.

## 2. Patents to know about

This is a description, not legal advice. "Expected expiry" is Google's own estimate, and Google says so.

| Patent | Owner | What is claimed, in our words | Status, expected expiry |
|---|---|---|---|
| [US11620781B1](https://patents.google.com/patent/US11620781B1/en), virtual character locomotion [P] | Take-Two | Small motion blocks, each described by attributes. Motion types that group blocks sharing a style. Archetypes that group motion types. A blackboard supplies the criteria for picking a block. All blocks are independent of the game's core logic | Active, 2040-12-09. A maintenance fee payment is listed for September 2026 |
| [US11684855B2](https://patents.google.com/patent/US11684855B2/en), virtual navigation [P] | Take-Two | Build a simplified graph from a detailed road graph, find a path on it, then expand that path to the detailed nodes to steer NPCs. One claim covers a server doing this for networked players | Active, 2039-04-24 |
| [US10814233B2](https://patents.google.com/patent/US10814233B2/en), session management [P]. Continuations: [US11192032](https://patents.google.com/patent/US11192032) and [US11794114](https://www.patentarcade.com/video-game-patent/US11794114/system-and-method-for-session-management-in-a-multiplayer-network-gaming-environment) [E] | Take-Two | On a trigger, merge two game sessions or split one during play, and resolve player and object ids as part of it | Active, 2039-01-16 |
| [US11951384B2](https://patents.google.com/patent/US11951384B2/en), hand motion capture [P] | Take-Two | Hand pose from sparse markers and glove sensors through neural networks. We did not read the claims themselves | Active, 2042-10-05 |
| [US10926179B2](https://patents.google.com/patent/US10926179B2/en), "Nemesis" characters [P] | Warner Bros. | The summary describes an event between the player and one NPC that changes the parameters of a second NPC. We did not read the claims themselves | Active, 2036-08-11 |

**What to avoid copying [J]:**

- **Do not build the three-layer scheme** of motion block, motion type and archetype, driven by a blackboard. Use a flat table of rules, or motion matching. Both choose by different means.
- **Do not build road traffic** that searches a compressed road graph and expands the result until someone has checked. General layered path search is older: a Game AI Pro chapter cites a [2004 method](http://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter34_1000_NPCs_at_60_FPS.pdf) [P]. Whether that matters here is a legal question.
- **Do not merge or split live sessions.** We plan one server world with ids that are unique from the start, so we do not need it.
- **Do not build ranked enemies whose hierarchy changes when they beat the player** without advice.
- We did **not** check for patents on motion matching, learned motion or transactional game languages.

## 3. Techniques, by topic

Each card answers the same questions. "Carries over" means to a browser client with a Rust server.

### 3.1 Engine structure and job systems

**Card 1. Fibers and overlapped frames (Naughty Dog)**

| | |
|---|---|
| Problem | Use every processor core, and let any code wait for other work without blocking a core |
| How | A *fiber* is a small saved stack. When a job must wait, its fiber is set aside and the core picks another job. Then game logic and drawing run at the same time, on different frames |
| Shipped | The Last of Us Remastered, 2014. [Slides, GDC 2015](https://media.gdcvault.com/gdc2015/presentations/Gyrling_Christian_Parallelizing_The_Naughty.pdf) [P] |
| Numbers | 6 worker threads. 160 fibers: 128 with 64 KiB stacks and 32 with 512 KiB. 800 to 1,000 jobs per frame. CPU frame: 132 ms at the first port, 55 ms, 36 ms, 25 ms. Overlapping frames took it to 15.5 ms |
| Needs | Control of stacks and threads. A console with fixed cores |
| Carries over | **The idea, not the method.** WebAssembly gives us no free switching of stacks. Rust gives us safe parallel systems instead [J] |
| Hard? | Large. Not needed |
| Simpler | Declare what each system reads and writes. Run systems that do not clash side by side. Never wait inside a job: split the job in two |

**The bigger lesson is "frame centric" design.** Each stage owns its own frame's data, so stages need almost no locks. We should copy that between simulation and drawing. The cost is one more frame of delay, so measure response time as you do it [J].

### 3.2 Object models: ECS in shipped games

| Game or engine | What they did | What it tells us |
|---|---|---|
| Overwatch (2016) | ECS across the whole game, with a networked simulation built on repeatable results ([GDC Vault](https://www.gdcvault.com/play/1024001/-Overwatch-Gameplay-Architecture-and)) [P, abstract only]. One write-up counts about 46 client systems and 103 component types, with only three systems holding network rules: movement, weapons and scripted abilities ([Edgegap](https://edgegap.com/blog/game-backend-deep-dive-overwatch-2016-netcode-architecture-rollback)) [E] | Keep prediction in very few systems |
| Alan Wake 2 (2023), Northlight | Moved from an older object model to an ECS *during* the game. Its placement tool could then handle far more objects with no special code. Saving and loading one feature, the Case Board, got noticeably faster ([Remedy](https://www.remedygames.com/article/how-northlight-makes-alan-wake-2-shine)) [P] | An ECS pays off in tools and saving, not only speed |
| Unreal Mass | An ECS beside the old object model. Its replication and its instanced drawing of characters are still experimental ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-mass-gameplay-in-unreal-engine)) [P] | Two object models in one engine is a long and costly state |
| Unreal 6 | Replaces Actors with Scene Graph, a tree of entities built on the Verse language ([GamesBeat](https://gamesbeat.com/unreal-engine-6-will-combine-ue5-and-uefn-into-a-unified-engine-state-of-unreal/)) [S] | Authors still want trees. An ECS must offer them |

**How they handled trees and tools.** We found no detailed published account. Our advice [J]: keep "parent of" as an ordinary link between entities. Compute world positions in one pass, in depth order. Let tools show a tree, but store a flat list.

### 3.3 Movement and animation

**Card 2. Motion matching**

| | |
|---|---|
| Problem | Hand-made graphs of starts, stops and turns grow until nobody can change them |
| How | Import minutes of recorded movement. Several times a second, search for the frame that best fits the current pose and the wanted path. Blend into it briefly |
| Shipped | Presented by Ubisoft Montreal ([Clavet, GDC 2016](https://www.gdcvault.com/play/1023280/Motion-Matching-and-The-Road)) [P, abstract]. The Last of Us Part II used it, and called it a "leap of faith" that went from excitement to fear before it worked ([GDC 2021](https://www.gdcvault.com/play/1027118/Motion-Matching-in-The-Last)) [P, abstract]. Alan Wake 2 uses a distance-based form for all NPCs ([Remedy](https://www.remedygames.com/article/how-northlight-makes-alan-wake-2-shine)) [P]. It is a documented feature of Unreal ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-matching-in-unreal-engine)) [P] |
| Numbers | A walking set used 52.1 MB in all: 9.4 MB of search data and 42.7 MB of uncompressed motion. One search took 90 µs, or about 9 µs per frame when done every tenth frame ([Holden and others 2020](https://theorangeduck.com/media/uploads/other_stuff/Learned_Motion_Matching.pdf)) [P] |
| Needs | Clean recorded motion with the right turns, stops and speeds. This is the hard part, not the code |
| Carries over | **Yes.** It runs on the client. The server only needs position, velocity and stance. The paper quotes about 5 times compression for motion, so 42.7 MB becomes about 9 MB to download [J, arithmetic]. Search data can be rebuilt on arrival |
| Hard? | Medium for code. Large for good data |
| Simpler | A table that picks a clip from speed, turn and slope, with short blends. Our simulation note already picks this for the first version |

**Card 3. Learned motion matching (Ubisoft La Forge)**

| | |
|---|---|
| Problem | Motion data grows without limit |
| How | Three small neural networks replace the stored search data and stored motion |
| Shipped | Research, SIGGRAPH 2020. We did not confirm use in a released game |
| Numbers | Walking set: 52.1 MB to 5.3 MB. Rough ground: 104.7 MB to 5.5 MB. Time per frame per character rises from about 9 to 21 µs to about 200 µs. About 15 hours of training on one processor. In a user study, 32 of 34 people said one could replace the other in a game ([paper](https://theorangeduck.com/media/uploads/other_stuff/Learned_Motion_Matching.pdf)) [P] |
| Carries over | **Later, with changes.** Small downloads suit a browser. But 100 characters would cost about 20 ms per frame on one thread [J, arithmetic] |
| Hard? | Large |
| Simpler | Compress the clips. Load rare sets only when needed. The authors say teams can author with plain motion matching and switch at the end |

**Card 4. Horses and other animals (Rockstar)**

| | |
|---|---|
| Problem | Earlier horses "felt more like cars with legs" |
| How | Add sideways speed next to forward speed and turning. Group clips by slope and leading foot. Let a tool choose the blend points, because hand tuning in three dimensions failed. Look ahead along the path and drift around obstacles. Level designers mark cliffs by hand, and the horse slows in time with its hoof beats. Scores for tiredness, fear and injury can change the motion or override the player |
| Shipped | Red Dead Redemption 2, 2018. Reported from the GDC 2021 talk ([Game Developer](https://gamedeveloper.com/design/rockstar-s-quest-for-the-ultimate-video-game-horse)) [S] |
| Numbers | About 6,300 unique motions. Six blend spaces. The same system also drives other animals and humans |
| Needs | Recorded animals, two studios, years |
| Carries over | **Yes for the control ideas.** Sideways speed, look-ahead and braking distance are cheap and work in prediction. They must live in the shared movement code, because they change where the horse goes |
| Hard? | Medium for movement. Large for the look |
| Simpler | Sideways drift, a braking curve, a slope-aware clip table, and one look-ahead cast |

Two details are worth copying. Avoidance worked "a little too well" and was turned down, because the player must still be able to make a mistake. And the last moment of a stop stayed open, so the player could change their mind.

**Card 5. Physical reactions (NaturalMotion Euphoria)**

| | |
|---|---|
| Problem | A hit or fall should look different every time |
| How | A physically simulated body, driven by simple reflexes such as catching balance or protecting the head |
| Shipped | Grand Theft Auto IV first, then other Rockstar games ([Wikipedia](https://en.wikipedia.org/wiki/Euphoria_(software))) [E] |
| Numbers | None found. A NaturalMotion paper says the physics step is the main cost [E] |
| Carries over | **With changes.** Run it on the client, for looks only. The server decides "knocked down for 1.2 s". It never sends limb positions |
| Hard? | Large |
| Simpler | A short push added to the pose at the hit point. For deaths, a loose body pulled toward a target pose, then allowed to settle. The Last of Us gained a lot from one simple rule: every shot that hits the player plays a full-body reaction. The short loss of control made each hit frightening ([ch. 34](http://www.gameaipro.com/GameAIPro2/GameAIPro2_Chapter34_Human_Enemy_AI_in_The_Last_of_Us.pdf)) [P] |

**Card 6. Learned walking for machines (Embark)**

| | |
|---|---|
| Problem | Many-legged robots on rough ground, with legs that can be shot off |
| How | Trained offline to move a simulated body. It is used for walking, not for choosing goals |
| Shipped | ARC Raiders, 2025. [GDC talk, 11 March 2026](https://schedule.gdconf.com/session/learning-to-move-physics-based-enemy-locomotion-in-arc-raiders/917319) [E] |
| Carries over | **Not now.** The server would have to simulate each body. That is costly at our player counts [J] |
| Simpler | Legs placed by rule: each foot steps when it is too far from its rest point. It works for any number of legs and needs no recorded motion |

**Crowds.** Assassin's Creed Unity kept thousands of cheap characters and swapped in full ones nearby from a pool, hiding the change ([GDC 2015](https://www.gdcvault.com/play/1022141/Massive-Crowd-on-Assassin-s)) [E]. See card 11.

### 3.4 Physics, destruction, vehicles, cloth

**Card 7. Destruction in multiplayer**

| | |
|---|---|
| Problem | Everyone must agree which walls are gone. Sending every fragment is far too much data |
| How others do it | The Finals runs destruction on its servers, and its engineers say their goals (lasting debris, everything breakable, no pre-made collapses) ruled out ready-made options such as Unreal's Chaos ([GDC 2024](https://schedule.gdconf.com/session/engineering-mayhem-technical-deep-dive-into-environmental-destruction-in-the-finals/900179)) [E]. Battlefield 6 reworked how destruction is sent, with priorities ([EA](https://www.ea.com/en/news/how-battlefield-6-redefined-destruction)) [E]. Rainbow Six Siege breaks walls by procedure through its RealBlast engine ([GDC 2016](https://gdcvault.com/play/1023307/)) [E] |
| Numbers | None found for bandwidth or server cost |
| Carries over | **With changes** [J]. The server owns a small, exact state: which pieces or voxels exist. The client makes the dust, chips and falling bits, and nothing in play depends on those |
| Hard? | Medium for pieces and voxels. Large for buildings that fall under their own weight |
| Simpler | Remove cells or named pieces. Check support by walking the links between pieces. Unsupported pieces turn into a few server-owned chunks that expire. Everything smaller is only for show |

**Material names carry the rules.** A write-up of Control's pipeline says physical behaviour is set by material names, and only works if the name is right ([tech-en](https://tech-en.netlify.app/articles/en526574)) [E]. Copy the idea of one material table for sound, sparks, strength and footsteps. Replace the fragile name with a checked reference.

**Character bodies.** Remedy wrote a voxel-based character controller so characters stop getting stuck in tight, changing spaces ([Remedy](https://www.remedygames.com/article/how-northlight-makes-alan-wake-2-shine)) [P]. A world players dig needs the same care.

**Vehicles.** The best-known published case is Rocket League. Its physics runs at [120 Hz](https://media.gdcvault.com/gdc2018/presentations/Cone_Jared_It_Is_Rocket.pdf) (read for our [networking note](networking.md)). Rockstar's road patent describes measuring each car's real braking and cornering, then fitting curves that AI drivers use ([US11684855B2](https://patents.google.com/patent/US11684855B2/en)) [P]. The testing idea is good in general: let a bot measure what each creature or vehicle can do, and store the result.

**Cloth and wind.** Remedy drives cloth, particles and plants from one wind field, with boxes that mark indoors and outdoors [P]. One shared wind value is cheap, and it ties a scene together. Do that first. For capes and flags, a short chain of points on the client is enough [J]. We found no published cloth costs.

### 3.5 AI: senses, choices and daily life

**Card 8. Fair senses (Naughty Dog, Ubisoft)**

| | |
|---|---|
| Problem | Being spotted must feel deserved |
| How | *Sight*: the angle narrows with distance. A timer fills while the player is seen and drains when not. *One* test point is used: the chest when sneaking, the top of the head in combat. Testing many joints was more exact, but players could not predict it. *Hearing*: the game sends its own "logical" sounds, separate from audio. Their radius grows with the player's speed. *Memory*: NPCs share the last place they saw the player. They do not know the true place |
| Shipped | The Last of Us, 2013 ([ch. 33](http://www.gameaipro.com/GameAIPro2/GameAIPro2_Chapter33_Infected_AI_in_The_Last_of_Us.pdf), [ch. 34](http://www.gameaipro.com/GameAIPro2/GameAIPro2_Chapter34_Human_Enemy_AI_in_The_Last_of_Us.pdf)) [P]. Splinter Cell Blacklist, 2013, used a coffin-shaped zone and named four goals: fairness, consistency, feedback, intelligence ([ch. 28](http://www.gameaipro.com/GameAIPro2/GameAIPro2_Chapter28_Modeling_Perception_and_Awareness_in_Tom_Clancy's_Splinter_Cell_Blacklist.pdf)) [P] |
| Numbers | Typically 1 to 2 s to be noticed. A search phase once took about 2 minutes and felt dead. It fell to about 30 s with one cheat: if the player moved more than 5 m away unseen, an NPC was sent to check |
| Carries over | **Yes.** Runs on the server, slower than the main tick |
| Hard? | Small to medium |
| Simpler | It is already simple. Blacklist's rule is the best summary: what the player thinks the NPC can sense matters more than what it could sense |

**Card 9. Maps that think (Naughty Dog)**

| | |
|---|---|
| Problem | Choosing cover, flanking and searching needs knowledge of what the player can see |
| How | An *exposure map* is a grid of bits over the walkable area: visible or hidden. Path cost rises where the player can see, so flanking falls out of normal path finding. A *search map* spreads outward from the last known place and is cleared where NPCs look. Positions are scored by small rules multiplied together, and the best one wins |
| Numbers | 2 to 3 ms on a PlayStation 3 helper core, spread over frames. 20 to 40 path searches per frame took about 4 ms. 17 sets of scoring rules shipped [P] |
| Carries over | **Yes, on the server.** One map per group of players, not per NPC |
| Hard? | Medium |
| Simpler | Score 20 nearby spots with four rules: reachable, not seen, right distance, not taken |

**Card 10. Choosing what to do: state trees and planners**

| | |
|---|---|
| Problem | Behaviour gets tangled as it grows |
| How | *Planner* (Guerrilla): a *hierarchical task network* breaks "fight" into smaller tasks until it reaches actions, and can look ahead. Written as text, turned into C++. *State tree* (Unreal): a tree of states that only chooses again when a transition fires |
| Shipped | Horizon games ([Guerrilla, 2026](https://www.guerrilla-games.com/read/from-byrd-box-to-debug-boxes-htn-introduction-and-application-in-decima)) [P]. [StateTree docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-state-tree-in-unreal-engine) [P] |
| Numbers | None published in what we read |
| Carries over | **Yes.** Pure logic |
| Hard? | State tree: small. Planner: medium, and harder to debug |
| Simpler | State tree with scores. The builders of Project Highrise wrote a planner, then **threw it away** for daily schedules, because they wanted control over a day rather than clever plans ([Game AI Pro 3, ch. 34](http://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter34_1000_NPCs_at_60_FPS.pdf)) [P] |

Guerrilla's planner code inserts logging at every key point, and has its own editor support for the language [P]. **Copy the logging, not the planner.**

**Card 11. Living populations at three levels**

| | |
|---|---|
| Problem | A world of thousands cannot all think at full rate |
| How | *Record*: only facts, such as home, job, health and what it is doing. *Simple*: moves along a path, no senses. *Full*: everything. Assassin's Creed Origins names them virtual, bulk and real ([Ubisoft](https://news.ubisoft.com/en-us/article/1fBJdvSr4f7pMNH3EQ8Z2Y/assassins-creed-origins-building-living-worlds-through-artificial-intelligence), [GDC 2018](https://gdcvault.com/play/1025296/Virtual-Insanity-Meta-AI-on)) [E]. Unreal's Mass has High, Medium, Low and Off, each with a distance and a **maximum count** ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-mass-gameplay-in-unreal-engine)) [P] |
| Numbers | One article gives about 50,000 fixed and 12,000 moving objects tracked in Origins. It is third-hand. Do not rely on it [E] |
| Carries over | **Yes, on the server.** Clients only ever see simple or full |
| Hard? | Medium. The hard part is changing level without a visible jump |
| Simpler | Two levels first: record and full. When a record wakes, compute where it *would* be from its schedule |

**Card 12. Spend detail where it is noticed (the LOD Trader)**

| | |
|---|---|
| Problem | Distance is a poor measure. A crowd nearby breaks the budget. A distant man you are following matters a lot |
| How | Give each character a score for how likely the player is to notice a fault: distance, attention, how long they have watched, memory. Then trade detail up and down each frame so the total stays inside a fixed time budget |
| Published | [Game AI Pro, ch. 14](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter14_Phenomenal_AI_Level-of-Detail_Control_with_the_LOD_Trader.pdf) [P]. We did not confirm a shipped game |
| Numbers | The choice itself takes tens of microseconds |
| Carries over | **Yes, and better than in single player.** Use the highest score across all nearby players. The same score can rank network updates and sounds |
| Hard? | Medium |
| Simpler | Sort by score. Fill the budget from the top |

**Card 13. A story only when someone asks (alibi generation)**

| | |
|---|---|
| Problem | A stranger who appears around the corner has no home, job or money |
| How | Create only what is visible. If a player talks to them, robs them or follows them, invent the rest so that it *agrees* with what was already seen |
| Published | [Game AI Pro, ch. 37](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter37_Alibi_Generation_Fooling_All_the_Players_All_the_Time.pdf) [P] |
| Carries over | **Yes.** Once invented, it is saved with the character |
| Hard? | Small with simple rules. Medium with proper probabilities |
| Simpler | A seed per character. The seed decides home, job and pockets in the same way each time |

**Card 14. Places that offer things to do (smart objects and smart locations)**

| | |
|---|---|
| Problem | Two NPCs sit on one chair. New objects need changes to every NPC |
| How | The *object* says what it offers and holds a list of slots. An NPC searches, claims a slot, walks there, uses it, then releases it. If the object is destroyed, everyone using it is told ([Unreal docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/smart-objects-in-unreal-engine---overview)) [P]. Final Fantasy XV went further: one *location* covers a table and two chairs, hands out roles, and runs a small scene for several NPCs. The player can take a role too ([Game AI Pro 3, ch. 35](http://www.gameaipro.com/GameAIPro3/GameAIPro3_Chapter35_Ambient_Interactions_Improving_Believability_by_Leveraging_Rule-Based_AI.pdf)) [P] |
| Shipped | The idea comes from The Sims. Final Fantasy XV shipped in 2016 |
| Carries over | **Yes, very well.** Claims are ordinary server data. Players and NPCs use the same rules |
| Hard? | Small |
| Simpler | Already simple |

**What Red Dead Redemption 2 adds.** Its design director said the gang "know when Arthur is in camp and when he's caused trouble". The team then pushed the same idea to every person in the world: you can always do something other than shoot, and the choices depend on who they are and what is going on ([interview, 2018](https://wccftech.com/rockstar-explains-npc-interaction-rdr2/)) [S]. Rockstar has not published the technical design.

**Daily schedules as data.** Project Highrise used time blocks ("8 to 20: work") plus chances ("at 12: lunch"). It removed hidden moods such as hunger, because neither players nor designers could tell why crowds acted oddly. Its rule: the more NPCs there are, the simpler each one should be [P].

### 3.6 Navigation

| Practice | Source | For us |
|---|---|---|
| Two layers: a coarse navmesh for the route, and a small fine grid around each NPC for moving obstacles | The Last of Us [P]. The fine grid was so costly that only one NPC per frame could use it | Same split. Budget the fine step |
| A shared store of walkable area, sampled by content tools | Unreal 5.9 adds a node that samples the navmesh when placing things ([notes](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes)) [P] | Placement tools should ask "can someone walk here?" |
| Flying and swimming machines with their own behaviours | [Guerrilla, 2024](https://www.guerrilla-games.com/read/building-the-ai-behaviors-for-flying-and-swimming-machines-for-horizon-forbidden-west) [P, listing only] | Later |
| Measuring what each mover can do, then planning with it | Rockstar patent [P] | Copy the measuring. Check the patent before copying the road search |
| World changes under your feet | Little published by the studios in scope | A real gap for digging. See [simulation-systems.md](simulation-systems.md) |

### 3.7 Streaming the world and the simulation

| Practice | Source | For us |
|---|---|---|
| **The bubble.** Destiny players only ever simulate one area. The standard limit was 6 players and 25 AI. The next area starts loading about 15 seconds before the player crosses over, and a new group of strangers is found for it | [GDC 2015](https://media.gdcvault.com/gdc2015/presentations/Truman_Justin_Shared_World_Shooter.pdf) [P] | A fixed limit per area is honest design. Give every area a budget that agents can test |
| **Grid cells around "sources"**, usually the player. Cells load and unload as they move | [World Partition](https://dev.epicgames.com/documentation/en-us/unreal-engine/world-partition-in-unreal-engine) [E] | Same, with 32 m cells as in the networking note |
| **One file per placed object**, joined again for release | [Unreal docs](https://dev.epicgames.com/documentation/unreal-engine/one-file-per-actor-in-unreal-engine) [E] | Very useful with many agents. Two agents can edit one area without a conflict |
| **Objects that stay usable when unloaded** | Smart Objects can stay in the simulation when their area is not loaded [P] | The server keeps records for everything. Only bodies are unloaded |

### 3.8 Multiplayer

**Card 15. Two hosts with different jobs (Destiny)**

| | |
|---|---|
| Problem | Full servers for a million players were too costly. Player-hosted games break when the host leaves |
| How | A cloud process ran only the mission script and owned the few facts that must never break, such as "3 enemies left". A player's console ran the physics. When a new console took over, it was told to match those facts |
| Shipped | Destiny, 2014 [P] |
| Numbers | Each cloud process used about 45 MB and ran at 10 Hz. About 5,000 fitted on one server with 40 cores and 256 GB. The average player in a public area changed host every 160 seconds |
| Carries over | **The split, not the hosting.** Browser clients must never be hosts, because players control them |
| Lesson | Separate facts that must survive from details that can be rebuilt. Save and hand over only the facts. "Reconcile to the facts" is also a good way to restart a server |

| Technique | Who | Numbers | For us |
|---|---|---|---|
| **Fast tick on cheap servers** | VALORANT ([Riot](https://www.riotgames.com/en/news/valorants-128-tick-servers), [Unreal blog](https://www.unrealengine.com/tech-blog/valorant-s-foundation-is-unreal-engine)) [E] | 128 Hz gives 7.8 ms per tick. Three matches share a core, so each has about 2.6 ms. Riot's later post uses 2.34 ms as a measured average, and estimates 5.2 ms if 22 clients were connected ([Riot](https://playvalorant.com/en-us/news/dev/how-we-got-to-the-best-performing-valorant-servers-since-launch/)) | Set a budget per system and fail the build when it is broken |
| **Priority over guarantees** | Halo: Reach ([summary](https://wolfire-blog.appspot.com/2011/03/GDC-Session-Summary-Halo-networking)) [E] | – | Already our plan |
| **Aim sent relative to the target** ("at this player's head"), not as a world position | Halo: Reach [E] | – | Good for moving targets. The server still checks it |
| **Quantised copy of all sent state**, compared once for all clients | Unreal Iris, still experimental ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/introduction-to-iris-in-unreal-engine)) [P] | Built on Fortnite's 100 players | Already our plan |
| **Exact time of each action inside a tick** | Counter-Strike 2, at 64 Hz ([Dexerto](https://dexerto.com/counter-strike-2/counter-strike-2-sub-tick-updates-explained-2094004)) [E, second-hand] | – | Cheap to add: put a fraction of a tick in the input |
| **One rollback for everything** | A warning. Unreal's Mover and its ability system do not roll back together ([forum](https://forums.unrealengine.com/t/mover-and-gas/2660564)) [E] | – | Movement, stamina and abilities must share one rollback from day one |
| **Lockstep repeatable simulation** | For Honor ([GDC 2019](https://gdcvault.com/play/1026077)) [E]. Frontier found that unused bytes in memory were its most common cause of drift, and built a tool that compares state dumps ([slides](https://media.gdcvault.com/gdc2024/Slides/GDC+slide+presentations/Pollard_Bradley_CrossPlatformDeterminism+2024-03-26+09.34.19.pdf)) [E] | – | Do not depend on it for play. Do copy the comparing tool for tests |
| **Replays from the network stream** | Overwatch planned replay with the network model from the start ([GDC Vault](https://gdcvault.com/play/1024053/)) [E] | – | Record what the server sends. One recording serves kill cams, bug reports and agent review |
| **Rollback of whole transactions across servers** | Unreal 6 research. Move an object to another machine, undo, run again ([GamesBeat](https://gamesbeat.com/unreal-engine-6-will-combine-ue5-and-uefn-into-a-unified-engine-state-of-unreal/)) [S] | Sweeney: about 100 players per server today, and it could not do 1,000 | Watch it. Do not attempt it |

### 3.9 Sound

**Card 16. Mix by importance (Overwatch)**

| | |
|---|---|
| Problem | In a noisy fight the player must hear the one footstep that matters |
| How | Score every other player: distance, looking at you, shooting at you. Raise the top few. Lower the rest. The team tried "loudest wins" mixing and rejected it |
| Shipped | Overwatch, 2016 ([GDC 2016](https://gdcvault.com/play/1023010/Overwatch-The-Elusive-Goal-Play), [Audiokinetic](https://audiokinetic.com/en/blog/overwatch-game-audio-using-wwise-1)) [E] |
| Carries over | **Yes.** It can share the score from card 12 |
| Hard? | Small |
| Simpler | Three fixed groups: threatens me, near me, the rest |

**Card 17. Sound that travels through doors and holes (Siege)**

| | |
|---|---|
| Problem | Sound through a wall gives away positions. Sound with no walls at all is confusing |
| How | Points placed around the map. The sound takes the cheapest route between them. Cost grows with length, with turns, and with how broken a wall is. New holes open routes during play |
| Shipped | Rainbow Six Siege, 2015 ([audio director's article](https://gamedeveloper.com/design/game-design-deep-dive-dynamic-audio-in-destructible-levels-in-i-rainbow-six-siege-i-)) [E]. Ubisoft later said the complexity made faults hard to find, and planned a rebuild ([PC Gamer](https://www.pcgamer.com/ubisoft-will-rebuild-how-sound-works-in-rainbow-six-siege)) [E] |
| Carries over | **Yes.** Our grid can supply the points. No hand placement |
| Hard? | Medium |
| Simpler | Blacklist added up distances through doorways and said it was accurate enough that they "never looked back" (ch. 28, linked in card 8) [P]. Do that |

**Baked wave acoustics.** Microsoft's Triton precomputes how sound moves through fixed scenes, on a cluster. It shipped in Gears of War and Sea of Thieves ([Microsoft](https://www.microsoft.com/en-us/research/project/project-triton/)) [E]. It needs fixed geometry, so it does not suit digging.

**Interactive music.** Two methods are standard: *layers* that are added or removed, and short *segments* played in a changing order ([thesis](https://etheses.whiterose.ac.uk/27365/1/Chapters/Chapter%203/Chapter%203.html), [Epic](https://dev.epicgames.com/documentation/fortnite/horizontal-composition)) [E]. We found no technical account from the studios in scope. Layers locked to one beat are the simple choice [J].

### 3.10 Script, graphs or native code

| Studio | Choice | What happened |
|---|---|---|
| Guerrilla | Node graphs turned into C++ and loaded while the game runs | Forbidden West shipped **82,000 graphs** in one library, more than the linker's limit of 65,536 exports. Graphs were a black box until they built a debugger. After it, designers needed programmers far less, "practically overnight" ([slides, 2025](https://www.guerrilla-games.com/read/Nodes-and-Native)) [P] |
| Remedy | Dropped its own script language for Luau | About **80,000 lines** no longer to maintain. Live editing. Its own VS Code support ([Remedy](https://www.remedygames.com/article/how-northlight-makes-alan-wake-2-shine)) [P] |
| Capcom | C# for all game code. Runs in a virtual machine while developing, and is compiled ahead for release | It says this cut build times and crashes, and allows changes without a restart ([slides](https://docswell.com/s/CAPCOM_RandD/ZGXVYD-RE2023)) [E]. No timings found |
| Epic | Verse replaces Blueprints in Unreal 6. A failed step undoes all its effects, including those in C++ | Used on some Fortnite servers since version 28.10 ([Epic](https://www.unrealengine.com/tech-blog/bringing-verse-transactional-memory-semantics-to-c)) [E]. Verse runs on one thread "for now" [S] |
| Santa Monica | Found its visual scripting lacking, and changed both the tool and how designers script ([GDC 2023](https://gdcvault.com/play/1028787/-God-of-War-Ragnark)) [E] | Tools and habits must change together |

**Reading across these [J]:**

- Studios built graphs so *non-programmers* could work without programmers. Agents write text well, so that reason disappears.
- What users loved in Guerrilla's system was not the graph. It was **fast reload and a debugger that steps back in time**. We should build those two for text.
- "All or nothing" is worth having in a small form. Let a server request collect its changes and apply them only if every check passes. This needs no special compiler.

### 3.11 Content pipeline, caches and build farms

**Card 18. Know every asset without opening one (Guerrilla)**

| | |
|---|---|
| Problem | "Where is this used?" needed reading millions of files |
| How | Content is text. Every object has a type, an id, a name and strictly marked links. A local index stores just those. A check before submitting finds links to files you forgot to add, which had been one of the most common causes of broken builds |
| Shipped | Horizon Forbidden West, 2022 ([talk, 2023](https://www.guerrilla-games.com/read/scaling-tools-for-millions-of-assets-for-horizon-forbidden-west)) [P] |
| Numbers | 4 million files, over 100 million objects, 200 million links. Name search: 16 ms. The same search took tens of seconds in SQLite, and at least 2.5 minutes opening files. "Is this used?": 6 µs. Index size: 25 GB before, 5 GB after |
| Carries over | **Yes.** At our size, SQLite or memory is enough |
| Hard? | Small |

**Card 19. One store for built content, and any build by link (Guerrilla, Epic)**

| | |
|---|---|
| Problem | Everyone rebuilds the same things. Trying another person's change takes hours |
| How | Each converted asset is stored under a hash of its inputs. Whoever builds it first shares it. The game streams straight from that store. A local change gets an id, so a link starts exactly that version |
| Numbers | One server with 768 GB of memory, 14 TB of storage and 80 Gbit/s served about 350 people and the build machines, at about 5% CPU. It took about 250,000 requests per second. A colleague's change starts in **20 seconds**. Starting on a new branch fell from over 8 hours to **20 minutes** [P] |
| Elsewhere | Epic's Zen server does the same kind of job for Unreal ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/zen-storage-server-for-unreal-engine)) [P] |
| Carries over | **Yes, and it fits the web perfectly.** A build is a list of hashes. Files named by hash can be cached forever. A link opens it in a browser |
| Hard? | Small to medium |

**Merging.** Activision's MergeBot does over 400 merges a week between branches of several games, with 112 active set-ups. Its lessons: too much configuration becomes a problem, not everything can be automated, and "reliability always beats speed" ([GDC 2024](https://research.activision.com/publications/2024/06/mergebot--activision-s-merge-and-resolve-infrastructure)) [P]. The best lesson for us is to have fewer long-lived branches.

### 3.12 Automated testing

**Card 20. Many small-world tests, few full ones (Rare)**

| | |
|---|---|
| Problem | Tests that load a level are slow and unreliable. Pure unit tests miss game rules |
| How | An *actor test* makes a tiny world, puts in two or three objects, steps time by hand and checks a result. Full tests cover only the main success path. Actor tests cover the failures, at about 12 to 1. A failed test runs once more. A test that keeps failing is put aside, and its owner is told. If nobody fixes it, it is **deleted** |
| Shipped | Sea of Thieves, 2018 ([GDC 2019](https://media.gdcvault.com/gdc2019/presentations/Masella_Robert_AutomatedTestingOf.pdf)) [P] |
| Numbers | 23,212 tests, 70% of them actor tests. Plus 81,700 checks on assets. A unit test takes about 0.1 s and a full test about 20 s. Every test ran at least once every 20 minutes. Against Rare's earlier games: checking a build took 1.5 days, not 2 weeks. There were 17 testers, not 50. The highest bug count was 214, not nearly 3,000 |
| Carries over | **Yes. An ECS makes tiny worlds nearly free** |
| Hard? | Small |

Rare also reports a cost: writing tests for features still being invented did not mix well [P].

| Practice | Who | Numbers | For us |
|---|---|---|---|
| **Speed checks at listed places.** People find slow spots and add them to a text file. The build visits each one and records speed and a picture | Call of Duty ([slides, 2018](https://www.activision.com/cdn/research/compass_digital_dragons_external.pdf)) [P] | 700 PCs, 300 consoles, 50,000 tasks a day. Aims: under 30 minutes per change, under 1 hour for all maps | Copy exactly. Agents can propose the places |
| **Grouping errors** by a cleaned-up message, with first seen and how often | Call of Duty [P] | – | Do this before anything clever |
| **Test bots that play** | Battlefield V "AutoPlayers", from full 64-player matches to single scripted cases ([GDC 2019](https://gdcvault.com/play/1025905)) [E]. EA says testing its 601 features by hand would take about 500,000 hours ([EA](https://www.ea.com/seed/news/seed-ml-research-aaa-game-testing)) [E] | 64 players | Scripted bots. Hundreds of them, without drawing |
| **Volume** | League of Legends, about 100,000 test cases a day ([Riot](https://www.riotgames.com/en/news/automated-testing-league-legends)) [E] | – | A first small set decides if the rest is worth running |
| **Screenshot tests** | Rare kept only 334, compared by share of changed pixels, with people looking every week or two [P] | – | Keep very few |
| **Trained bots** | EA and Ubisoft, partly research [E] | Training can take days | Skip |

### 3.13 Profiling and telemetry

- **One recording format for speed and for logic.** Guerrilla's graph debugger reuses its fast profiling stream. The same timeline shows time spent, values and state changes [P]. Copy this.
- **Agents read traces now.** Unreal 5.9 lets AI clients start, stop and analyse a trace. It is an early release ([notes](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes)) [P].
- **Show delay on screen.** Call of Duty has a display with one row per frame, showing where time goes from button to picture. A high-speed camera checked it ([Activision](https://www.activision.com/cdn/research/Hogge_Akimitsu_Controller_to_display.pdf)) [E].

### 3.14 Data-driven design and designer tools

| Practice | Source | For us |
|---|---|---|
| **One class, many kinds.** All Infected share one C++ class. Data decides which skills and numbers each has. Code never asks "is this a Clicker?" | The Last of Us [P] | The same rule. A linter can enforce it |
| **Numbers separate from skills.** "What to do" and "how to do it" are different layers, so they combine freely | The Last of Us [P] | Matches a state tree plus actions |
| **Abilities as data**: attributes, effects, tags | [Unreal's ability system](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-ability-system-for-unreal-engine) [E] | Copy tags, timed effects and stacking. Leave the rest |
| **Placement by rules** | Unreal's PCG gained seven nodes and semantic search over graphs in 5.9 [P] | Rules as code, with a preview |
| **Saved data checked at build time.** Verse refuses to compile if new code cannot read old saves | [Epic docs](https://dev.epicgames.com/documentation/en-us/fortnite/using-persistable-data-in-verse) [E] | Copy. Agents will change save formats without noticing |

### 3.15 Live operation

- **Two kinds of change.** Data and server changes go out at once. Client code needs a new build. In a browser both are cheap, but players in a session still hold the old page.
- **Outages come from load patterns.** Fortnite lost logins for about 17 hours in April 2018 when database calls slowly overloaded a cache. Faulty monitoring made it harder to find ([Epic](https://www.fortnite.com/news/postmortem-of-service-outage-4-12)) [E]. Test logins and saves under load, not only play.
- **Destiny's cloud process** could run a mission with no players present [P]. Our server should do the same, for tests and for a world that moves on.
- Public material on event tools and feature switches in these games was thin today.

### 3.16 What each technique needs

These are our estimates [J], unless a card above gives a source. "People" means people who judge or supply content, not agents.

| Card | Data and content | Machine | People | Simpler version |
|---|---|---|---|---|
| 5. Physical reactions | A body model per creature: weights, joint limits | Client time only. Limit to the nearest few bodies | An animator's eye, for weeks | Pose pushes |
| 6. Learned walking | None recorded. A physical model per creature | Days of training. A simulated body on the server | A specialist | Rule-placed legs |
| 7. Destruction | Every building cut into named pieces with links | Server time that nobody has published | One person to set the rules for pieces | Voxels and pieces with no falling structures |
| 8. Fair senses | A few numbers per creature | A few ray tests per NPC per second | Playtests | Timer, cone and radius |
| 9. Thinking maps | A walkable grid, and what blocks sight | One small grid per group of players | A combat designer | Four scoring rules |
| 10. State trees | One text file per kind of NPC | Very little | A designer to review | – |
| 11 to 13. Population | Schedules, homes, jobs, names | Memory for records. Time for full NPCs | A writer | Two levels and a seed |
| 14. Smart places | One entry per kind of object | Very little | Someone to choose which scenes matter | – |
| 15. Facts apart from details | A list of facts that must survive | Very little | None | Save facts only |
| 16, 17. Sound | Labels for who made a sound. A coarse grid | Under 1 ms on the client is a fair goal | A sound designer | Three groups. Distance through doors |
| 18. Asset index | Typed links in all content | One small local file | None | A script that scans text files |
| 19. Build store | Every build step must give the same output for the same input | Cheap file storage | None | Files named by hash in one bucket |
| 20. Small-world tests | A test builder for tiny worlds | Seconds per change | Someone to delete weak tests | – |

## 4. Unreal today, and what Epic says about Unreal 6

Unreal matters because developers and agents will compare us with it. Everything here is from public documents.

| Part | State in version 5.9 | Our view [J] |
|---|---|---|
| Motion matching | Documented feature. Some search modes and channels are experimental ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-matching-in-unreal-engine)) [P] | Adopt second, after a clip table |
| New animation runtime (UAF) | Experimental. Motion matching, choosers and state trees are being rebuilt on it ([notes](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-engine-5-9-release-notes)) [P] | A third generation in progress. Keep ours small |
| Choosers | Pick animation data at run time from conditions. The motion matching page mentions them only briefly [P] | **Adopt.** This is the flat table we want |
| Control Rig | Active, with new detail controls [P] | Skip the editor. Keep two-bone foot and hand fixes |
| Mover | Experimental. Meant to replace the old character movement in time ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/mover-in-unreal-engine)) [E] | The idea is right: small swappable movement modes with rollback built in |
| Mass, Mass Characters | Full characters for the most important, light entities for the rest. Experimental [P] | Adopt the idea. See cards 11 and 12 |
| State Tree, Smart Objects | Documented [P] | **Adopt both ideas** |
| Iris | Opt-in and experimental [P] | Same shape as our network plan |
| World Partition, one file per object | Documented [E] | **Adopt one file per object, or per small cell** |
| Zen server | Documented for shared caches and for streaming to test devices [P] | **Adopt the idea.** See card 19 |
| Horde, Gauntlet | Epic's build and test services ([docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/horde-in-unreal-engine)) [E] | Too large for us. Use ordinary CI |
| Agent connection | Experimental tool sets for the editor, for speed checks and for traces [P] | Matches our direction |
| MetaSounds, Chaos vehicles and cloth, Network Prediction | We did not find useful technical detail today | Thin |

**Unreal 6**

| Statement | Date and source |
|---|---|
| Early access at the end of 2027. Full release 12 to 18 months later | June 2026, [GamesBeat](https://gamesbeat.com/unreal-engine-6-will-combine-ue5-and-uefn-into-a-unified-engine-state-of-unreal/) [S] |
| Game code moves to Verse, on one thread for now | Same [S] |
| Blueprints and Actors would stay at first | June 2026, same [S] |
| **Changed:** Blueprints and Actors will not be supported. Goals: "a new data model, a Verse-first architecture, modularity, and AI operability". Epic expects AI to convert old projects | 23 November 2026, [Game Developer](https://www.gamedeveloper.com/programming/unreal-engine-6-to-remove-blueprints-and-actor-gameplay-framework-from-the-beginning) [S] |
| Saved state as a plain map from player to data, with no separate database | June 2026, GamesBeat [S] |
| One world across many servers is still in the research lab | Same [S] |

**What this means [J].** For about two years many teams face a large rewrite. An engine that is text-first, small and stable has a window. It also means "agent-friendly" will not be special by 2028.

## 5. Studio by studio: what was useful, and what was thin

| Studio or engine | Most useful published idea | How good is our coverage |
|---|---|---|
| Rockstar | Horse movement; patents on movement, roads and sessions | Fair. No talk on world population exists that we could find |
| GTA VI | Released 19 November 2026 at a 30 fps target. Reports of Digital Foundry's test say the processor, not graphics, is the limit in crowds ([TweakTown](https://www.tweaktown.com/news/114810/gta-6-hitting-a-consistent-60-fps-even-with-pc-hardware-is-doubtful/index.html)) [E]. Rockstar has not published its NPC design [E] | Thin. No solid technical analysis of the simulation yet |
| Guerrilla (Decima) | Asset index, build store, step-back debugger, planner logging | **Good** |
| Naughty Dog | Senses, exposure maps, fibers | **Good** |
| Rare (added by us) | Small-world tests | **Good** |
| Bungie | Bubbles, split hosts | **Good** |
| Ubisoft (Anvil, La Forge, Snowdrop) | Motion matching, learned version, three-level population, fair senses | Mixed. The papers are good, the talks thin. Nothing technical found for Snowdrop simulation |
| Activision | Test farm, speed checks at listed places, delay display, merging | **Good** |
| Epic | See section 4 | Good on documents, thin on costs |
| Remedy | ECS in mid-project, Luau, one wind field | Fair |
| Riot, Blizzard | Server budgets, importance mixing, few predicted systems | Thin. Extracts only |
| Embark, DICE and Frostbite | Destruction on the server, learned walking, test bots | Thin. Extracts only |
| Capcom (RE Engine) | C# with fast reload | Thin |
| Insomniac, Santa Monica, id, Halo, Valve, Larian, CD Projekt | Little beyond talk listings. Halo Studios left its own engine for Unreal; one report says the old engine slowed the team ([report](https://purexbox.com/news/2024/10/halo-dev-explains-decision-behind-ditching-its-old-game-engine)) [E]. Larian's director says its tools warn you that a change breaks the game *before* you submit it ([interview](https://malaysia.news.yahoo.com/swen-vincke-says-baldurs-gate-161420738.html)) [E] | **Very thin** |
| Media Molecule | One search. It found a 2015 talk on rebuilding its engine and general articles on making tools friendly, but nothing on simulation ([Game Developer](https://gamedeveloper.com/design/how-media-molecule-designed-a-fun-and-robust-toolset-for-i-dreams-i-)) [E] | **Very thin** |

## 6. The 15 ideas most worth adopting

Ranked by value to us against cost [J]. The facts behind each row are in section 3.

| # | Idea | Why it ranks here | Cost | Source |
|---|---|---|---|---|
| 1 | **A step-back debugger with reasons.** Record inputs, state changes and *why* each NPC and rule chose what it did. Go to any tick and ask | It ended the need for programmers in debugging at Guerrilla. Agents have the same blindness as those designers. It can be text | Medium | Guerrilla, 3.10 |
| 2 | **Tiny-world tests at 12 to 1**, with one retry, quarantine and deletion | Fast checks are what agents need most. An ECS makes them cheap | Small | Rare, card 20 |
| 3 | **Every build is a list of hashes, opened by a link** | A person can try any agent's change in seconds. It fits browsers naturally | Small to medium | Guerrilla, card 19 |
| 4 | **An index of every asset and link**, checked before each submit | Agents forget files and break references. This catches it in milliseconds | Small | Guerrilla, card 18 |
| 5 | **One rollback for movement, stamina, abilities and tags** | Unreal shows the pain of adding it in parts. It cannot be fixed cheaply later | Medium | Unreal, Overwatch, 3.8 |
| 6 | **One importance score**, used for AI detail, network updates and sound | One idea solves three problems, and stays inside a time budget | Medium | LOD Trader, Mass, Overwatch, cards 12 and 16 |
| 7 | **People as records first, bodies second**, with details invented when needed and then kept | The only way to have thousands of residents. Good for saving too | Medium | Ubisoft, Mass, cards 11 and 13 |
| 8 | **Places that offer slots and roles** | The cheapest route to a lived-in world. Players and NPCs share it | Small | Unreal, Square Enix, card 14 |
| 9 | **Fair senses**: a filling timer, one test point, game sounds separate from audio | Small, proven and easy to test | Small | Naughty Dog, Ubisoft, card 8 |
| 10 | **Daily schedules as data, then a state tree** | Readable by people and agents. Replaces a planner | Small | Project Highrise, Unreal, card 10 |
| 11 | **Horse lessons in shared movement code**: sideways speed, look-ahead, braking curve | Movement is what players touch most. Most animal games get it wrong | Medium | Rockstar, card 4 |
| 12 | **Speed checks at listed places**, each with a budget | Stops slow decline. Agents can add places | Small | Activision, 3.12 |
| 13 | **Scripted bots in hundreds**, without drawing | The only honest test of a 1,000-player server | Medium | DICE, Riot, 3.12 |
| 14 | **Destruction: exact coarse state on the server, everything else for show** | Makes digging and breaking affordable | Medium | Embark, EA, card 7 (our design) |
| 15 | **Exposure and search maps, with scored positions** | Gives good combat and hunting animals from two simple grids | Medium | Naughty Dog, card 9 |

**Just outside the list:** motion matching (wait until the clip table feels stiff), sound routed through doorways, all-or-nothing server requests, one material table, one wind field, and save formats checked at build time. The last is so cheap that it should happen anyway.

## 7. Attractive ideas to skip

| Idea | Why it attracts | Why to skip it [J] |
|---|---|---|
| A huge motion library | It is the visible secret of Rockstar's games | 300,000 clips is a studio, not a feature. Downloads and memory rule it out. Spend on coverage of reactions |
| Learned motion matching at the start | Small memory | About 200 µs per character per frame, plus training. It only replaces a motion matching system you already have |
| Full physical bodies with reflexes | Falls look superb | Expensive, hard to tune, and useless to the server. Fake it with pose pushes |
| Node graphs for logic | Every big engine has them | They exist for people who do not write code. They are poor to compare and merge. Guerrilla is only now adding visual comparison [P] |
| A planner for NPCs first | Sounds clever | One team removed theirs. A state tree is easier to read, test and fix |
| Our own script language | Full control | Remedy was glad to delete 80,000 lines. Agents know existing languages |
| Transactions across servers | Epic's grand plan | Epic, with its people and money, still calls it research |
| Lockstep, or exact equality everywhere | Tiny traffic, perfect replays | One stray byte breaks it. Keep repeatability for tests |
| Player-hosted games, host changes, session merging | Cheaper servers | Browsers cannot be trusted as hosts. The merging part is also patented |
| Fibers | Naughty Dog's fame | The browser cannot do it well, and Rust has better tools |
| Trained bots and learned walking | Impressive talks | Days of training, unclear failures. Scripts and rules come first |
| Baked wave sound | Beautiful results | Needs a fixed world. Ours changes |
| A private build and merge platform | Horde, Compass, MergeBot | They exist because of hundreds of people and many branches |
| Hidden moods and needs for every resident | Feels like life | Nobody can see them. Project Highrise removed them |

## 8. Why these games feel good and alive, and how to measure it

No single system does it. These are the parts, with the best evidence we have.

- **Fast response.** One lab study found that 30 ms of extra delay clearly hurts shooting tasks ([NVIDIA](https://research.nvidia.com/sites/default/files/pubs/2019-11_Latency-of-30/FPS_Tasks_sa2019_AuthorVersion.pdf)) [E]. Bungie's internal bar for Destiny was "it needs to feel like a single player shooter" [P].
- **Snap against smoothness.** In La Forge's test, some experts preferred the "smoother" system and others the "snappier" one [P]. This is taste. It cannot be a pass or fail test.
- **Everything answers.** In The Last of Us, every shot that hits the player gets a full-body reaction [P]. Investigators walk over when they hear a noise.
- **Intent is spoken.** Naughty Dog dropped features that could not be shown to the player. Dialogue made NPCs seem as clever "as they sometimes were" [P].
- **Many small things to do.** Red Dead's rule that every person can be talked to [S].
- **Nothing obvious repeats.** Three guards with the same cough break the spell.
- **Time spent watching.** Half of Naughty Dog's AI implementation decisions answered videos of players [P].

**Measures an agent can run.** Starting targets are our guesses, to be corrected by people playing [J].

| Measure | How the engine gets it | Starting target |
|---|---|---|
| **Input to first visible change** | Stamp each input. Find the first frame where the pose or picture changes | Local actions within 3 frames at 60 fps, on the 95th percentile |
| **Input to useful change** | Time until the body moves, the blade can hit, or the jump leaves the ground | Set per action, and stored as data |
| **Time and distance to stop or turn** | Bot script on flat ground and on slopes | Per creature. Fail on surprise changes |
| **Cancel window** | How late the player can still change their mind | Listed for each action |
| **Correction size** | Distance the player is moved when the server disagrees, by delay | Under 5 cm for 99 of 100 corrections at 100 ms |
| **Frame evenness** | Longest gap in each 10 seconds of play | No gap over 33 ms in the test tour |
| **Foot slide** | Foot speed over the ground while planted | Under 2 cm per step |
| **Pose jumps** | Sudden change in joint speed between frames | None above a set limit |
| **Reaction coverage** | A table: every event (shot, shout, fire, theft, rain, body found) by every kind of character. Does anything visible *and* audible happen? | 100% of cells filled, or marked "none on purpose" |
| **Reaction delay** | Time from event to first sign | Different for each NPC. Never all on the same tick |
| **Warning before harm** | Share of hits and detections with a cue at least 0.5 s earlier | 95% |
| **Things that respond per minute** | Bot walks a fixed route and counts what reacts | Set per area. Compare areas |
| **Reason for living** | Share of NPC time with a stated current goal | Over 98% |
| **Repeats** | Same clip or line heard twice nearby within 30 s | Under 2% |
| **Key sound heard** | In a noisy scene, is the important sound louder than the rest in its band? | Yes, in every listed scene |
| **Silence** | Seconds with no nearby sound source | None outdoors |

**How to use them [J]:**

1. Report numbers beside a **short clip** of the same moment. Numbers find the broken thing. The clip shows if it matters.
2. **Compare in pairs.** Show a person old and new, without labels, and ask which feels better. Save the answer with both builds.
3. **Never let agents raise a score alone.** A world can score 100% on reactions and be exhausting. Cap things as well as requiring them.
4. Turn each human complaint into a measure where possible. "The horse feels like a car" became sideways speed.

## 9. Practices that exist because of large human teams

**This whole section is judgement [J].** Facts used in it are linked elsewhere in this note.

| Practice | Why large teams have it | With agents doing most work |
|---|---|---|
| Node graphs and big editors | Designers and artists cannot wait for programmers | Text files with a strict checker, fast reload, and a viewer for people. People *inspect and nudge*. They seldom author from nothing |
| Hundreds of hand-made variants | Labour was the only source of variety | Rules, seeds and data tables. People choose the best twenty |
| Long-lived branches and merge teams | Hundreds of people and several games at once | One main line. Small changes that live for hours. Agents rebase their own work |
| Locking binary files | Two artists cannot merge one file | One small text file per object. Large files are write-once and named by hash |
| Huge build farms | 900 users and slow C++ and asset builds | One cached build service. Watch the queue: agents submit far more often than people |
| Large test teams | Machines could not judge a game | Tests and bots for correctness. People only for fun, fear, confusion and beauty |
| Tests written later, or not at all | Tests slow people down | A test comes with every change, because writing it is cheap. The *running time* is now the scarce thing, so delete weak tests without mercy |
| Test owners who are told to fix | A name brings responsibility | An agent has no memory of owning anything. The test must explain itself: what it protects and which promise it belongs to |
| Documents, meetings, "ask Anna" | Knowledge lives in people | Rules must be checks or short notes beside the code. If an agent cannot find it, it does not exist |
| Specialist teams per system | Deep skill is rare | One agent can touch every layer. The risk becomes five systems doing one job. Keep one person or one document in charge of the overall shape |
| Months of polish at the end | Everything only comes together late | Polish throughout, driven by section 8. But keep real calendar time for people to play. It does not get shorter with more agents |
| Motion capture shoots | Real acting | Licensed sets, generated motion and rules. Expect people to notice, so choose a style that forgives it |
| Vertical slice for approval | Prove it to those who pay | Still worth it, for another reason: it stops agents building an engine for no game |

**What does not change.** Someone must decide what the game is. Someone must say "this is boring". Performance limits must be set early. And reliability still beats speed.

**New problems that studios never had:**

- **Too much, too quickly.** Agents can add 200 reactions in a day. Review becomes the limit. Set quotas per area, and budgets for size and time.
- **Sameness.** Agents drift toward the average. Give them references and strong limits.
- **Gaming the measure.** Keep a hidden set of scenes and measures.
- **Silent drift.** Many small approved changes can ruin the feel. Keep a fixed play session, and compare it with last month's.

## 10. Gaps and unverified items

1. **Everything marked [E]** was read only as a search extract. The most important to open before relying on them: VALORANT server budgets, Assassin's Creed Origins population, The Finals and Battlefield 6 destruction, Siege sound, Overwatch sound, ARC Raiders locomotion, and the Verse and Mover documents.
2. **Many talks exist only as video or behind GDC Vault membership.** We read abstracts for those, and say so.
3. **Server cost of destruction**: no numbers found anywhere. We must measure it.
4. **Motion matching and NPC counts on WebAssembly**: no published numbers found. Our arithmetic uses desktop figures from 2020.
5. **How shipped ECS engines handle trees and editors**: no detailed account found.
6. **Navigation on ground that players change**: little published by these studios.
7. **Interactive music, cloth, stealth and combat AI in Red Dead Redemption 2, live event tools, MetaSounds, and talks from Insomniac, id, Valve, Larian, CD Projekt and Media Molecule**: thin or missing.
8. **GTA VI**: under four weeks old. Expect better analysis in 2027. Anything claiming to know its internals should be treated with suspicion.
9. **Patents**: we read claims through Google Patents' text, in summary. Two sets of claims were not read (hand capture, Nemesis). No search was made for patents by Epic, Ubisoft, Sony or EA. Newer Take-Two filings may exist: the assignee list refused automated reading.
10. **Rockstar's horse talk**: we used a reporter's account. A copy of the slides sits on a fan site. We did not open it, because its origin is unclear.

**Small experiments that would settle the open choices [J]:**

| Question | Experiment |
|---|---|
| Can one server hold the population we want? | 5,000 records, 500 simple and 100 full NPCs on one core. Measure time per tick |
| Is waking up invisible? | Bots film residents as they change level. A person looks for jumps |
| Is a clip table good enough? | One human and one horse, table against motion matching. Unlabelled pairs, ten people |
| How expensive is breaking things? | 100 bots dig and break in one square. Measure bytes per client and server time |
| Do our measures match people? | Score 20 clips with section 8. Compare with human ranking. Drop the measures that do not agree |
