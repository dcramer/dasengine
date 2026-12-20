# Components

The major parts of the engine. Each entry says what the part does, what it must be like (its **character**), how we plan to build it, and what comes first. "M1" means milestone 1 in [the plan](plan.md).

**This is a general engine.** Core parts know nothing about any kind of game. Ready-made parts can be left out or replaced ([the layers](plan.md#what-belongs-in-the-engine)). Where an entry names something from the demo, it is only the first use, not the limit.

The approaches are starting points from research. A part gets a short design of its own before it is built.

## Core

### Entity core (M0)

Holds everything in the world as entities (things) made of components (data).

- **Character:** small, predictable, and open to inspection. Any tool can read or change any component by name, and any part inside a machine.
- **Approach:** our own tables. The core treats component data as plain bytes, with a thin typed layer on top. A bare test version was 15 KB compressed, against 179 KB for Bevy's. It left out change tracking, checks and a scheduler, so ours will grow.
- **First:** component registry, tables, change tracking that sees inside long lists, ids that are never reused, links between entities, fixed order of work. Save and load by component.
- **Then:** running different systems at the same time, with `World::at_once`.
- Evidence: [simulation](research/simulation-systems.md), section 3.

### Work scheduler (M0)

Decides what runs, when, and on which thread.

- **Character:** one owner for every thread. Nothing starts its own. Background work never makes a frame late.
- **Approach:** a time and data allowance per frame for loading, uploads and mesh building, with priorities. Everything must also run well on one thread, because threads in browsers have limits.
- **In the browser:** a page thread, a render thread, helper threads and a sound thread. They pass messages and do not share memory.
- **First:** fixed ticks, a job queue, a timeline of where time went. **Done:** an allowance for each picture. Work that arrives gets the time that the picture left over, and what is missing in view goes first.

### Data and definitions (M0)

The files that describe items, creatures, weapons, sounds and settings.

- **Character:** strict and readable. An unknown field or broken reference is an error that names the file, the line and the fix.
- **Approach:** short texts, with one thing on each line. Each kind may build on one parent. The components themselves say what is allowed. A tool shows the final value of any field, and where it came from. (All there: `das_entity::Kinds`.)
- **First:** loading, checking, instant reload.

### Game rules (M0)

The game's own logic: movement, combat, crafting, creature decisions.

- **Character:** on the server unless there is a reason. Swappable while the game runs. It keeps no state of its own.
- **Approach:** Rust, in three parts. *Server rules* are most of the game, and never reach the browser. *Shared rules* are what the browser guesses: your own movement, what you are driving, and action timing. *World rules* make ground from a seed, run on both sides and are public. During development each builds as a small piece that swaps in between two ticks.
- **First:** the edit-speed test. It decides whether this approach stays.

### Places (M0 to M1)

Planets, ships, lifts and rooms that move, with people inside.

- **Character:** nobody notices them. Walking in a turning ship feels like walking on the ground.
- **Approach:** every position is a place plus a 64-bit position inside it. Gravity depends on where you are. See [target games](target-games.md).
- **First:** a turning room far from the centre. **Then:** shooting inside, and crossing from one place to another.

## Multiplayer

### Sync (M0 to M1)

Keeps every player's view of the world up to date.

- **Character:** invisible when it works. All state lives on the server. An author marks what may be sent, and to whom: "those who can see it" or "the owner". A few things can also be marked "predicted". Unmarked data never leaves the server.
- **Approach:** send only what changed, most important first, within a data limit per player. The player's own actions run at once and are corrected if the server disagrees.
- **First:** two browser tabs in one world. Then prediction, limits per player, and hit checks that allow for delay. A player is sent only what they could soon see or hear. What a teammate has spotted arrives as a mark on the map.
- **Target:** 250 players in one world, 200 of them in one place.
- **Starting numbers:** 60 ticks a second, 20 updates for the nearest and at least 10 for the rest, 256 kbit/s per player and up to 512 in crowds.
- Evidence: [networking](research/networking.md), section F.

### Long-term saving (M4)

- **Character:** never loses anything important, and old saves always load.
- **Approach:** one database per world. Saved data carries a version and upgrade steps. Trades save at once, and the world every few seconds.
- **First:** save and load by component comes with the entity core in M0. **Then:** worlds that run for months. Old saves are kept as tests.

### World streaming (M4)

Loads the world around each player.

- **Character:** the player never sees a hole and never waits. Memory depends on what is near, not on the size of the world.
- **Approach:** the world is cut into chunks. The server sends compact source data and the browser builds the shapes. Exact positions at any distance.
- **First:** the position type, fixed in M0 because it is hard to change. The chunk format comes with planets.

## What you see

### Renderer (M0 to M2)

Draws the world.

- **Character:** the graphics card decides what to draw. Unchanged things cost nothing. One design with three quality levels, not three designs.
- **Approach:** models are split into small clusters, and hidden ones are skipped on the graphics card. Surfaces are lit as they are drawn (called clustered forward+). It draws at a lower resolution and sharpens over time to hold the frame rate.
- **First (M0):** clusters and hidden-object removal.
- **M2:** materials, shadows, reflections, sharpening, and fixed detail levels made on the server. Models and textures stream in. Shaders are prepared before play, so nothing stutters. A crowd path draws hundreds of moving bodies.
- **Continuous detail** like Unreal's Nanite is added if it beats fixed levels in its test. Our research advises against a full copy.
- **To be measured:** storing which triangle each pixel sees and shading it later (a visibility buffer), on the high level only.
- **Precision:** everything is measured from the camera, with depth that works from a hand to a planet.
- **Frame target:** 60 per second at 1440p on an RTX 3060-class PC. A medium level for weaker PCs. Phones later.
- Evidence: [rendering](research/rendering.md), section E.

### Light and air (simple in M1, indoors in M2, sky in M4)

Sun, shadows, bounced light, sky, fog, clouds, exposure and colour.

- **Character:** one system with one owner, so parts never fight each other. Light responds when the world changes.
- **Approach:** a grid of light probes updated on the graphics card, since browsers have no ray-tracing hardware access. Physically based sky, volume fog, one colour pipeline.
- **First:** many local lights that can switch off, shadows, exposure. The first game is indoors. Bounced light is the biggest unknown, so it is tested before M2. Stored light belongs to a place, so a turning ship keeps its own. Sun, sky and weather follow in M4, and must work from the ground and from space.

### Particles and marks (simple in M1, full in M3)

Fire, smoke, sparks, dust, trails and marks on surfaces.

- **Character:** lively and cheap. Each one has a cost limit.
- **Approach:** particles on the graphics card, described in data.
- **Done:** marks on surfaces, [specks](guides/looks-and-sound.md): up to 262,144, made, moved and lit by the graphics card, which bounce off what is seen, and smoke that throws shadows in the sun and before lamps, also on itself. Water is a moving surface with currents, not a simulated fluid.

### Terrain and plants (M4)

Ground that can be dug, forests, grass and water.

- **Character:** the download is optional. The positions and world rules under it are not, because everything depends on them.
- **Approach:** a hidden store of small samples (voxels), kept as a seed plus the changes players made. The surface drawn from it is always smooth and natural, with rock and soil detail on top. There is no blocky look. Cliffs, caves and overhangs are possible. The meshing method is surface nets, with skirts that hide the joints between near and far detail ([why](status.md#decisions-that-changed)). Large rocks and cliffs can also be placed as detailed models. Placement rules in data. Trees are real things. Grass is made on the graphics card.
- **Lakes and falls:** `lake at -150 660 -150 wide 75 deep 6` fills a hollow up to just below the lowest point around it. A river can start or end in one. `falls 7` on a river makes it drop about 7 metres at a time, instead of in rapids.
- **Rivers:** a line such as `river at 260 640 -60 wide 9 deep 1.8` in a `.ground` starts one. The server follows it to the sea when it reads the recipe, always through the lowest pass, and sends its bends. Everyone cuts the same bed from them. Its current takes along swimmers and what floats. `shore 0.7` on a `matter` line puts that matter in rivers and 0.7 m beside them.
- **First:** dig, see it at once, and stand on the result.

## Bodies and motion

### Physics and world queries (M0 to M3)

- **Character:** predictable before impressive. It answers "what is here?" and "can this move there?" exactly.
- **Approach:** our own, following the published, permissively licensed design of Box3D. Results are compared with other physics engines as outside references.
- **First:** queries and collision. **Then:** loose objects, joints, and bodies made of many shapes. Expect hundreds awake at once. A whole machine counts as one.

### Machines and destruction (M3)

Things players build, and things that break.

- **Character:** the server owns every piece that matters. Dust and small debris are only for show.
- **Approach:** one entity per machine, parts in blocks, working parts as linked entities. See [target games](target-games.md).
- **First:** build onto a small ship. **Then:** break a 5,000-part machine in two with a crew inside. **Then:** pistons and rotors, and air that slows ships and carries wings, and wheels with springs, motors and grip (all there).

### Character movement (M0 to M1)

- **Character:** responsive. The body reacts within 3 frames of a key press.
- **Approach:** a capsule moved by our code, so it can be replayed exactly for prediction. Stopping distance, turning and slopes are measured by bots.
- **First:** walk, run, jump, slopes, steps, and running on walls and ceilings. "Up" can change, so this is designed in from the start. Bodies push past each other softly, because other players are seen slightly in the past. **Then:** flying, leaping, driving a ship, swimming and riding (all there).

### Animation (M1 to M2)

- **Character:** feet stay planted, hands reach what they touch, and moves flow into each other.
- **Approach:** states and a clip table as data, short blends, then corrections for feet, hands and gaze. Attack paths are worked out when assets are built, so the server knows where a sword is without running a skeleton.
- **Crowds:** nearby bodies get full care. Farther ones update less often and finish on the graphics card.
- **First:** any skeleton can be used. We ship one human and one four-legged creature as examples. **In M2:** motion matching (`das_motion::Library`), which picks the best moment from a library ten times a second, and faces and cloth for close-up views.
- **Limit:** some well-known motion sets cannot be used commercially, so every clip records its licence.
- **Patent check:** Take-Two holds a patent on one way of choosing animations (US11620781B1). A lawyer should look at our clip-choosing design before it ships.

## Life

### Bots, creatures and residents (bots in M1, full in M4)

Senses, decisions, daily routines and path finding.

- **Character:** legible. Any creature can say what it is doing and why.
- **Approach:** a tree of states with scores for needs, all as data. Residents are records first and bodies second, so thousands can exist while few are fully active. Places offer things to do.
- **First:** bots with basic paths that can move and fight, then bots that play a full match, then helpers that follow a leader's orders. Paths update when buildings appear or fall. **Done:** behaviour as rows, needs, memory and events in a text or from a seed, daily routines, crowds that make way for each other, ways over natural land and around what people dig. **Later:** ways through caves.

## Play

### Input and cameras (M0 to M1)

- **Character:** named actions, not keys. A test or an agent can press them exactly as a player does.
- **First:** keyboard, mouse and rebinding, with a first-person camera. **In M3:** the view from above, which can select things and give orders. **Done:** gamepad, touch, and cameras that follow people.

### Abilities, items and interaction (M1 onward)

- **Character:** explains itself. Any number can show its sum: "42 = 30 base + 10 sword + 5% wet".
- **Approach:** stats, effects, costs and timings as data. The browser predicts only the timing of your own actions, such as reloading or a dodge using stamina. That is corrected together with movement, because adding it in parts later is a known trap. Damage, resources and upgrades are never guessed.
- **First:** numbers that change over time (such as health), actions with timing and cost, and hits from afar or up close. Then shared counters, placing things in the world, and unlocks that depend on each other. Guns, teams and tech trees are built from these by the game. **Done:** [bags, making things, bonuses that add up, tasks and conversations](guides/items-and-tasks.md).

### Screens and text (basic in M1, full in M3)

- **Character:** ordinary web pages over the game, so text, languages and screen readers work.
- **Approach:** HTML and CSS files for the layout, which reload at once. Behaviour is Rust. Name tags and health bars are drawn by the engine.
- **First:** menus, health display. Every text has an id from the first day, so translation is possible.

### Sound (basic in M1, full in M3)

- **Character:** the game says what happened ("footstep, wet stone, here"), and data decides what it sounds like.
- **Approach:** our own mixer on the browser's audio thread, so sound can be tested without speakers.
- **First:** 3D sound, groups, limits. **Later:** walls that muffle, doorways that sound comes through, rooms that echo, layered music, recordings, landscapes (all there).

## Making games

### Maps (M1 onward)

- **Character:** text files that agents can build and people can walk through.
- **Approach:** for indoor maps, rooms and corridors made from reusable pieces. Ships and planets use their own forms. Checks answer: can every room be reached, how long is each walk, and who can see whom? A game adds its own, such as a fair start for each side.
- **First:** one small map. **Then:** the page `/map`, where a person moves pieces of the running game by hand.

### Asset build (basic in M1, full in M2)

Turns source files into small, fast game files.

- **Character:** repeatable, and only rebuilds what changed.
- **Approach:** built files are named by their contents, so browsers can keep them for good. It checks size, scale and licence, and says how to fix a problem.
- **First:** models, textures, sounds, a size budget.

### Agent tools (M0 onward)

See [how agents work](agent-workflow.md).

- **Character:** one short set of commands, with honest results and a fix for every error.
- **First (M0):** `look`, `edit`, `time`, `check`. **Then:** `ask`, `test`, `shot`, and the rest in M1.

### Tests and replays (M0 onward)

- **Character:** fast and trustworthy. Most run in tiny worlds without graphics. A failure explains itself and comes with a replay.
- **First:** replays, state fingerprints, scenario tests. In M1, a debugger that steps back to any moment and says why each bot and rule did what it did. Guerrilla reported that with a tool like this its designers needed programmers far less often ([high-end engines](research/high-end-simulation-and-production.md), section 3.10). **Later:** hundreds of bots, picture comparison.

### Review page and viewer (M1)

- **Character:** a person can judge a change in a minute, without reading code.
- **First:** a "play from here" link, before and after, proof for each promise, and comments that go back to the agent.
- **Not planned early:** a full editor.

### Performance tools (M0 onward)

- **Character:** always on. They name the cause, not only the number.
- **First:** time per system on the processor and graphics card, budgets, comparison with the last run.

## Running games

### Server operation (M5)

Start, update, watch and restart servers.

- **Character:** boring. Updates do not lose players or data. The cost per player-hour is always known.
- **From M1:** error reports and basic limits on hostile clients, because people play every milestone.
- **First:** one machine, accounts, tested backups. **Then:** matching by skill, with the published method of Weng and Lin. In a test with 400 made-up people it nearly halves how far they are from the others in their world (4.3 to 2.3, where everyone starts at 25). **Then:** one world over several servers, split where parts cannot affect each other. In a test with 4,454 trips and 884 servers that died on the way, every ship was there exactly once. A server that is too busy gives whole parts to a neighbour by itself. **Later:** splitting a single busy fight, which nobody has solved well.
- **Several worlds:** `--worlds 4` runs up to four at a time. Whoever opens the page gets the fullest world with room. A lost connection finds its world again, and a link with `?with=` brings friends together. An empty world ends after a minute.
- **Updates:** put the new program in place of the old one and send the running one the signal `HUP`. It gives the new one its port, so nobody is refused. Matches end when `Rules::may_end_now` says so, after 30 minutes at the latest. A world that is kept closes for a moment, and its players come back by themselves. If the new version does not start, the old one goes on.
- **Deleting an account:** a button with `data-do="forget-me"`. The engine removes the account from the world and the file. `Rules::forget` removes the rest, and the server names what it overlooked. **Copies of a kept world still hold it for up to 14 days**, and going back to such a copy brings it back.

### Player basics (M1 to M5)

- **Character:** present from the first game, because it is painful to add later.
- **First:** quality levels chosen by a quick test, captions, text size, rebinding, colour choices. **Before outside players:** privacy, data deletion, age rules.
- **Chat brings legal duties** in some countries. We get legal advice before adding it. Until then there are set phrases and marks (`das_calls`), which nobody can misuse to write something of their own.
