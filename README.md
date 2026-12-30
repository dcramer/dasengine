<img src="docs/brand/icon-256.png" alt="" width="96">

# dasengine

A general 3D game engine for the web, written from scratch in Rust. Games run in the browser with WebGPU, and all of their state lives on a Rust server.

**Early work.** Everything runs, but every crate is still marked `draft`. Only Chrome on Windows with one strong graphics card (RTX 3080 Ti) has been tried. [What exists and what is missing](docs/status.md) says more.

## What is in it

- **Entities and rules:** an ECS of our own, the same rules on server and browser, and changes to a running game within seconds
- **Network:** prediction, fair hits, and an aim of 250 players in one world
- **Picture:** materials, traced reflections, bounced light, skies and planets, detail levels, and textures that load when they are needed
- **World:** physics, movement inside of moving ships, ground that can be dug, plants, fire, weather and machines
- **People and creatures:** walking with planted feet, limp bodies, paths, and behaviours written as data
- **Sound:** echoes and walls, from sounds written as text
- **Tools for agents:** ask and change a running game, play it in a browser without a window, take pictures, record films, and make models with Blender

## Start

You need [Rust](https://rustup.rs). The tools that drive a browser expect Chrome on Windows with WSL. Blender is only needed to make models.

```
cargo das play lowlight     # then open http://localhost:7000 in Chrome
cargo das new mygame        # a game of your own
cargo das help              # everything else
```

## Samples

| Game | What it is |
|---|---|
| `lowlight` | The demo: a shooter with a commander's view, humans against an infestation on a station at Saturn |
| `farreach` | Build ships, fly between planets, dig, and survive |
| `valley` | Nature: herds, water, weather and every hour of the day |
| `square` | An old town in the evening, with 250 people |
| `gallery` | A hall for looking at materials, light and models |
| `rooms` | Rooms that turn and lifts: walking inside of what moves |
| `rounds`, `blank` | What the first guide builds, and the start of a new game |

## Where things are

| Folder | What |
|---|---|
| `crates/` | The core that every game needs |
| `parts/` | Ready-made parts that some games need |
| `games/` | The samples |
| `tools/`, `xtask/` | `cargo das` and what it uses |
| `docs/` | [Guides](docs/guides/README.md), [roadmap](docs/roadmap.md), [plan](docs/plan.md), [status](docs/status.md) and research |

Before you change something, read [AGENTS.md](AGENTS.md). It is for people too. `cargo das check` runs everything that a change needs.

## Licence

[Apache 2.0](LICENSE). Models, sounds and pictures that others made are CC0, and the README beside them says where they are from.
