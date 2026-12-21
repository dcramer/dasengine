# Research

One note per question. These notes inform decisions. They do not make them.

## How we weigh sources

| Source | Use it for | Do not use it for |
|---|---|---|
| Our own measurements on this engine | Settling a choice | Claims about hardware we did not test |
| Shipped games and engines, papers, talks, specifications, browser vendors | The state of the art, and which designs to try | Skipping our own measurement of a risky choice |
| `terra` and `terra-cube` (example customers) | What games need, how big their worlds are, what hurt | Proof that a design, tool or way of working is good. Copying their setup |

If a choice has no strong outside evidence, name the smallest experiment that would settle it, and run that before building on the choice.

## Notes

| Note | Question |
|---|---|
| [engine-landscape.md](engine-landscape.md) | What do competing engines contain, why do new ones fail, and which libraries should we allow? |
| [browser-platform.md](browser-platform.md) | What shape should the browser client take, and how do games load quickly? |
| [rendering.md](rendering.md) | What can WebGPU do, and which renderer should we build? |
| [texture-streaming.md](texture-streaming.md) | How can a game have thousands of skins? |
| [networking.md](networking.md) | How do we keep many players in step, up to 1,000? |
| [simulation-systems.md](simulation-systems.md) | How do we build entities, physics, animation, creatures, sound and rules? |
| [agent-tooling.md](agent-tooling.md) | How should agents work with an engine? |
| [high-end-simulation-and-production.md](high-end-simulation-and-production.md) | What do Rockstar, Epic and others do outside graphics? |
| [high-end-graphics.md](high-end-graphics.md) | What do they do in graphics, and what can a browser match? No WebGPU timing in it is measured |
| [customer-terra.md](customer-terra.md) | What does a 1,000-player survival sandbox need from an engine? |
| [customer-terra-cube.md](customer-terra-cube.md) | What does a voxel sandbox with a living world need, in a browser too? |
| [agent-lessons.md](agent-lessons.md) | What did agents struggle with while building those two games? |

Two notes disagree about the renderer's language: `browser-platform.md` prefers TypeScript and `rendering.md` prefers Rust. The owner wants one language on the client, so [the plan](../plan.md#language-rust-everywhere) uses Rust.
