# The plan

Status: **checked by three reviewers and revised, 2026-12-14.** What exists today is in [status](status.md).

## Goals

### Decided by the owner

| | |
|---|---|
| Product | **A general engine, like Rockstar's RAGE. Our games are built on top of it.** It is the product, and it must be cutting edge in every system |
| How far it must reach | Super high fidelity games with advanced capabilities, like Star Citizen, Space Engineers 2 or No Man's Sky ([target games](target-games.md)). These are examples of reach, not a list of the games it is for |
| Trust | Every system has the right fundamentals, as Rockstar has with RAGE ([fundamentals](fundamentals.md)) |
| Scale | **Hundreds of players in one world. Firm** |
| Look | High-fidelity 3D. Never blocky. Voxels only as hidden data |
| State | Basically all of it lives on the server. The client is smart about the rest |
| Languages | Rust on the server, for speed. One language on the client |
| Outside libraries | Small ones are fine. No engines or frameworks |
| Who builds | Mostly agents. People give direction and check quality |
| First demo | A shooter and strategy game in one, like Natural Selection 2 |
| Browsers | Windows and Linux for now, with simulated devices |

### Filled in by us, until the owner says otherwise

These were gaps. Each one changes what we build, so a wrong guess is expensive.

| Question | Working answer |
|---|---|
| **What gives way first when a game is over its limits?** | Each game sets its own order. The engine's default protects: 1. fair, quick controls, 2. the number of players, 3. the picture up close, 4. the number of moving things, 5. detail far away, 6. start-up time |
| **What does "super high fidelity" mean?** | 60 frames a second at 1440p on a mid-range gaming PC (RTX 3060 class), using sharpening from a lower resolution. The engine is judged on realistic scenes, because they are the hardest to get right. Games can choose any style. The owner picks 5 to 10 reference pictures |
| **Where does the art in our samples come from?** | Free libraries with clear licences, plus shapes and materials made by our own tools. No bought packs and no AI-generated art without the owner's yes. **The owner's yes, 2026-12-21:** for [Claimfall](../games/claimfall/ART.md), models that Astra writes as Blender scripts, and free materials, also from Fab where the licence allows it. Games bring their own art, from any source |
| **Browser only?** | The browser comes first. Since 2026-12-29 a game can also have [a window of its own](guides/desktop.md), so far without sound, and on Linux without menus |
| **What kinds of world?** | From one small room to a star system. From a five-minute match to a world that runs for months. From one player to hundreds. A game picks, and pays only for what it uses. One world runs on one server for now, and nothing we build may rule out several |
| **Who is the engine for?** | The owner's own games first. Outside users come at milestone 6, so interfaces may change until then |
| **Can players make things?** | A game can let players build and share things, as data. No player-written code before milestone 6 |
| **What may it cost to run?** | Under 2 cents per player-hour. This is a target, not a measurement. Data at our limits is $0.01 to $0.02 of it at $0.09 per GB |
| **What does the owner do each week?** | At most one play session, five review pages and two decisions |

### How we know the engine has succeeded

The first two use our samples. The other three are about the engine in general.

1. **A battle of 100 against 100** in the demo is fair at 100 ms of delay and holds 60 frames a second.
2. **A crew flies a ship they built** from the ground into space, walking around inside, with no loading screen.
3. **An agent that has never seen the engine** adds a new feature, proves it, and a person accepts it on the first try.
4. **People who know games** cannot tell from a short clip that it runs in a browser.
5. **A third, very different game,** such as a racing game or a slow story game, is started by an agent without changing the engine's core.

## What sets us apart

- **Hundreds of players in one high-fidelity browser world.** The highest public figure we found for one server process is about 330, on a test server for a far simpler game. It is a reference for player count only ([networking](research/networking.md)).
- **High-end graphics in the browser.** Demos and one engine, Shade, show many of the parts. We found no browser game that brings them together ([rendering](research/rendering.md)).
- **Agents that can see, change and prove.** Users of other engines report tools that say "done" when nothing happened ([agent tooling](research/agent-tooling.md)).
- **Multiplayer by default,** and **playing within seconds** of opening a link.

[Cutting edge, system by system](frontier.md) says who sets the bar for each part, what we have to beat, and when.

**Honest limits.** Browsers give no access to ray-tracing hardware, and less memory than a desktop game. Our research expects us to match the best on sky, fog and outdoor light. It expects us to fall short on hair, faces, texture sharpness, wet glass cities and fine detail on every rock.

## Principles

1. **The engine is general. Real games keep it honest.** No game's rules, names or assumptions go into it. We still never build a feature that nothing uses.
2. **Trust is earned with evidence.** A milestone closes only when every system it uses is Solid ([fundamentals](fundamentals.md)).
3. **State lives on the server.** The browser guesses only where waiting would feel bad, and the server always wins.
4. **The truth is text. Pictures are for looks.** Agents ask the running game questions and get measured answers.
5. **Nothing reports success without checking.** Every edit is read back from the live game first.
6. **Repeatable from day one.** Fixed steps, seeded random numbers, replays.
7. **Things that did not change cost nothing.**
8. **Content is data. Behaviour can be either.** What there are many kinds of, or what a seed invents, is data: creatures, items, traps, devices (`parts/behaviours`). What holds for the whole game, what must feel instant, and what is one of a kind is code: turns, scores, movement, a boss with rules of its own. A condition or effect that data needs and does not have is a few lines of code with a name.
9. **Every part has a budget,** for time, memory, download and build. Over budget, it does less, in a planned order.
10. **Risky choices are measured, not argued.** Each test has a pass mark, and says what we do if it fails.

## What belongs in the engine

Three layers. Each may use the ones above it in this table, never the ones below.

| Layer | What it holds | Examples |
|---|---|---|
| **Core** | What every game needs. Knows nothing about any kind of game | Entities, sync, places, physics queries, renderer, sound, input, tools |
| **Ready-made parts** | What many games need. Each can be left out, and then adds nothing to the download. Each can be replaced | Walking, inventory, abilities, bots, player-built machines, planets, view from above |
| **A game** | Everything else. It lives in its own folder and uses only public interfaces | Teams, weapons, creatures, win conditions, maps, art |

**The test for a ready-made part:** can we name two very different games that would use it as it is? If not, it stays in the game.

**The project check enforces this.** Core may not use a ready-made part, and nothing in the engine may use a game. A tiny "empty game" is built on every change, to prove that unused parts cost nothing.

## The shape

```
 Browser (Rust, compiled for it)                  Server (Rust)
 +------------------------------------------+     +---------------------------+
 | Page thread: menus, input, page          |     | World: all game state     |
 |------------------------------------------|     |  physics, rules, bots     |
 | Render thread:                           |<--->|  <- decides the truth     |
 |  a copy of what this player may see      |     | Sync, saving, accounts    |
 |  own movement and what you are driving   |     +---------------------------+
 |  graphics, animation                     |                  |
 |------------------------------------------|     agent commands, tests, replays
 | Helper threads: unpack, build shapes     |
 | Sound thread: mixer                      |
 +------------------------------------------+
```

- **The world runs without graphics.** Most tests need no graphics card and no browser.
- **Browser threads do not share memory.** They pass messages. Sharing would need an unfinished version of Rust, and does not work on every site. A busy menu cannot slow the picture.

## What lives where

The test for every feature: **would waiting for the server feel bad to the person pressing the button?** If not, the browser asks and waits. We assume a round trip of 30 to 100 ms.

| Kind | Examples | How it works |
|---|---|---|
| **Server only** | Health, damage, resources, buildings, bots, who can see whom, winning | The browser asks. The server decides |
| **Guessed, then confirmed** | Your movement, the ship you are flying, reload and attack timing | Runs at once in the browser. If the server disagrees, it corrects smoothly |
| **Shown early, only for show** | Muzzle flash, gunshot, a "building here" outline | Changes nothing. If the server says no, it fades |
| **Browser only** | Camera, particles, menus, settings, selected units | The server does not need to know |

The code follows the same split:

- **Server rules** never reach the browser. The build fails if they do.
- **Shared rules** cover what is guessed. They run on both sides.
- **World rules** make planets and other ground from a seed. They run on both sides and are public. So hidden things, such as ore or secret bases, stay on the server until found.

**Rules the engine enforces:**

1. **Private by default.** Data stays on the server unless it is marked to be sent.
2. **Players are sent only what they could soon see or hear.** What a teammate has spotted arrives as a mark on the map, not as a full body.
3. **Browsers send wishes, not facts.** "I am pressing forward", never "I am here".
4. **The browser's copy can be thrown away.** The server sends it again.
5. **Guessing is opt-in and rare.** Tools report how often each guess was wrong.

## Language: Rust, everywhere

- **Your movement must match the server exactly.** The same Rust runs on both sides, with our own maths functions, because the standard ones differ between server and browser.
- **It is faster and steadier.** In our [test](../experiments/client-language/README.md) of 100 characters, Rust took about half the time of carefully tuned TypeScript and a sixth of ordinary TypeScript. That was one desktop, in Chrome, without graphics. Tuned TypeScript was also fast enough, so matching the server is the stronger reason.
- **One language for server, client and tools.** Agents learn one set of types, one build and one way of testing.

Not Rust: a tiny generated JavaScript file that starts it, HTML and CSS for menu layouts, WGSL for the graphics card, and TOML for content.

**Its real weakness is waiting for builds.** Rules build as a small module that swaps into the running game. The target is 3 seconds from saving to seeing it. This is the first thing we test.

## Hundreds of players

**Target: 250 players in one world, 200 of them in one place, on one server.** It was 500 until 2026-12-19, when the owner lowered it. More may fit, but nothing promises it. We aim for 60 steps a second, and fix that number once the test in milestone 0 is done.

| Side | The problem | The approach |
|---|---|---|
| Server | Movement, hits and sight for everyone | All cores. A time limit per step. Sight is worked out room by room, 10 to 20 times a second |
| Network | Sending 200 players to 200 players | Send changes only, most important first. The nearest 20 get 20 updates a second, everyone else at least 10. 256 kbit/s per player, rising to 512 in crowds |
| Fairness | Far players update less often, so they are drawn further in the past | The delay is set per player drawn. The server checks each shot against what the shooter was really sent, up to a limit |
| Browser | Drawing 200 moving bodies | Animation finished on the graphics card. Less detail and fewer updates far away |

A rough simulation held 500 players, 200 of them in one room, in about 4 ms on one core for all but the slowest 1 in 100 steps. It left out much of the real work, so it is encouraging and no more.

## The proving games

**First demo: shooter and strategy.** Two teams fight indoors. One side has guns. The other has fast creatures that climb walls. One player on a team can lead from above. A normal match is 12 against 12. A battle mode has 100 against 100, to prove the player target. Setting, names, maps and art are our own.

**Second sample: a ship and a small planet.** Players build onto a small ship. One flies it from a smooth 1 km planet into space while others walk inside. They land and dig. It grows in stages: a moving room (M1), a ship you can build on (M3), the planet (M4). It keeps the engine from bending around one indoor game. Neither one defines the engine. It does not prove huge machines or a variety of planets.

## Milestones

**What comes next is in the [roadmap](roadmap.md), and only there.** This is the order in which the engine was begun. 0 to 4 are built, though no outside players have judged them. 5 and 6 are open. [Status](status.md#by-milestone) says what each one lacks.

Each part ends with something you can open and judge. **Main always opens as a playable link.**

| # | Engine | Proof |
|---|---|---|
| **0** | **Foundation** ([steps](milestone-0.md)). Entities, sync, places, replays, first agent commands, trust checks | Two people walk inside a turning room, 100,000 km from the centre, without shaking. 500 bots share a world |
| **1a** | Predicted movement on any surface, and inside moving places | No more corrections in a turning ship than on still ground |
| **1b** | Hits, bots, paths, basic menus, step-back debugger, review page | Gun against wall-climber. Eight outside players call it fair at 100 ms of delay, in blind pairs |
| **1c** | Animation and sound | Feet stay planted. You can hear where someone is |
| **1d** | The full crowd | 250 players' worth of bots, 500 when it was built, really moving and shooting, 200 in one place |
| **2a** | Materials, indoor light, shadows, sharpening, loading without stutter | One room you call beautiful, on budget |
| **2b** | Bounced light, reflections | A lamp breaks and the room changes. Compared with a slow, exact picture |
| **2c** | Fine detail, model and texture streaming, close-up characters, crowds | A battle with 200 visible fighters holds 60 frames a second |
| **3a** | Abilities and items, shared counters such as money, view from above with selection and orders, placing things, particles | A complete match of the demo, start to finish |
| **3b** | Player-built machines, destruction | A 5,000-part machine breaks in two with a crew inside |
| **4a** | Planet ground, digging, plants, water | Walk and dig on a small planet without a hole or a hitch |
| **4b** | Flight, sky, clouds, weather, long-term saving, creature life | Ground to space with a crew and no loading screen. A world runs for a week |
| **5** | Accounts, match-finding, updates without downtime, privacy, costs | A week of real players at a known cost |
| **6** | Templates, stable interfaces, full documentation | An outside person and an outside agent build something without our help |

**Built since:** one universe shared by several servers, see [the guide](guides/run-a-server.md).

## Defaults we have chosen

| Topic | Default |
|---|---|
| Old browsers | WebGPU only, with a clear message for everyone else |
| Linux | It must run where Chrome supports WebGPU. Support there is newer and depends on the graphics card |
| Physics | Our own, compared with other physics engines as outside references |
| Graphics layer | wgpu. It adds about 23 KB to the download and has breaking updates about every three months, so it sits behind our own thin layer. The browser's whole set of outside libraries comes to about 36, counting the ones they bring along |
| Outside libraries | Each needs a reason, a licence check and an exit plan ([rules](research/engine-landscape.md), section G) |
| Connection | WebTransport, with WebSocket as the fallback |
| Saving | One SQLite database per world, backed up continuously |
| Models | glTF in, our own compact format out |
| Asset licences | Every asset records its source and licence, or the build fails |

## Main risks

| Risk | What we do |
|---|---|
| **Many half-finished systems and nothing playable.** The most likely early failure | Main always opens as a playable link. After a week with no visible or measured gain, new work stops until there is one |
| **An engine without a real game, or bent around one.** This is how several engines failed | Two very different proving games, the "two games" test for every ready-made part, and no unused features |
| **Hundreds of players and complex machines together.** We found no game that has both | Test the crowd in M0 and machines in M3. If both cannot fit, machines get simpler first |
| **Slow edits in Rust** | First test. If it fails, more behaviour moves into data, as `parts/behaviours` now allows |
| **Bounced light indoors** may be too slow | Tested before M2. The fallback stores each lamp group's bounce and scales it live. That handles power cuts, but not broken walls |
| **All checks pass, but it feels or looks wrong** | Agents never sign off feel or looks |
| **Rivals.** Unreal 5.9 has an experimental browser version, and Unreal 6 is due in early access at the end of 2027 | Our edge is agents, multiplayer and fast loading, not copying Unreal |
| **We cannot test a typical PC.** This one has an RTX 3080 Ti | A stricter limit here: about 7 ms of graphics time per frame, to stand in for 16.6 ms on an RTX 3060. The ratio is our estimate |
| **Patents** | Known ones are in the [high-end engines report](research/high-end-simulation-and-production.md), section 2. Graphics patents have not been searched. Get legal advice before release |
| **Flaky internet and disk space on this machine** | Libraries are stored locally. Limits on build output, and automatic cleanup |

## Read next

[Roadmap](roadmap.md) · [Status](status.md) · [Milestone 0](milestone-0.md) · [Target games](target-games.md) · [Fundamentals](fundamentals.md) · [Cutting edge](frontier.md) · [Components](components.md) · [How agents work](agent-workflow.md) · [Words](words.md) · [Research](research/README.md)
