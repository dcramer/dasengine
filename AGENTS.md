# Agent instructions

A general 3D game engine for the web, in Rust. Games are built on top of it.

## Commands
| Task | Command |
|---|---|
| Everything a change needs | `cargo das check` |
| Play a sample at localhost:7000. What you save comes into it | `cargo das play rooms` |
| Play it in a window of its own, or take a picture without one | `cargo das desktop telescope`, `… -- --shot a.png --frames 120` |
| Ask or change the running game | `cargo das look`, `edit`, `time`. `cargo das help` lists them |
| See it without a browser | `cargo das shot e12` |
| Test it in Chrome, of Windows or of a Linux | `cargo das browser rooms <name>` |
| Play it with keys, take pictures | `cargo das browser rooms <name> '' '' 'click; down KeyW; wait 2; shot a'` |
| Look at a model, a ground, a plant | `cargo das shot model=…`, `ground=…`, `plants=…`, `pack=…` |
| Make models with Blender | `cargo das art look a.py`, `cargo das art check a.py`, then `cargo das art a.pack a.py` |
| Listen to sounds, or see them | `cargo das hear a.sounds` |
| Bring in glTF models | `cargo das import a.pack name=model.gltf` |
| Start a new game | `cargo das new <name>`, or with `like=valley` in a green world |
| Put a game with a window into one file for people | `cargo das package telescope` |
| Make a folder for a server | `cargo das release <name>` |
| Test one crate | `cargo test -p das_math` |
| The same for what changed since it last passed, committed or not, and what uses that, without speed | `cargo das check quick` |
| Only the budgets, on a quiet machine | `cargo das check speed` |
| Let a person judge a change | `cargo das review <name>`, see `docs/guides/reviews.md` |
| Test the tests | `cargo das faults` |
| Small tasks with hidden tests, to try agents | `cargo das tasks`, see `tasks/README.md` |
| Format | `cargo fmt --all` |

- Never use every core: somebody works on this machine. Checks keep to 4 by themselves. Start builds, tests and games with `taskset -c 0-3`, one at a time.
- `cargo das` builds with [mbx](https://mr-boxington.jdx.dev) if it is installed, a cache for all copies of the project. For the same by hand, write `mbx test …` in place of `cargo test …`.
- If downloads fail, add `--offline`. The connection on this machine comes and goes.

## Where things go
| Folder | Layer | May use |
|---|---|---|
| `crates/` | Core: what every game needs | `crates/` |
| `parts/` | Ready-made parts: what two very different games would use as is | `crates/`, `parts/` |
| `games/` | Samples, with all game rules, names and art | Everything |
| `experiments/` | Throwaway tests with a written result | Nothing depends on them |

## Hard rules
- No game's rules, names or assumptions in `crates/` or `parts/`.
- When a sample needs something that a second game would want, it goes into `crates/` or `parts/`, and a second sample uses it before it counts as done.
- All game state lives on the server. The browser guesses only what `docs/plan.md` allows.
- Data is private to the server unless marked to be sent.
- Same input, same result, on server and browser: use `das_math`, seeded random numbers, and no order from hash maps, threads or clocks.
- Every error says what is wrong and how to fix it.
- Do not weaken a test, a budget or a pass mark without saying so at the top of your report.
- A rule asks only for the components it uses, and one rules crate stays under 6,000 lines. That keeps edits live within 3 seconds.
- A new outside library needs a reason and a licence check. No engines or frameworks.
- Report what you measured, and on what machine. Chrome is the only browser that counts. Do not claim that others, phones or Macs work.

## Every engine crate
- Has a `trust.toml` (copy `crates/math/trust.toml`). New crates start as `draft`.
- Has planted faults: deliberate bugs behind `#[cfg(fault = "name")]` that some test must catch.

## Units and directions
- Metres, seconds, kilograms. Degrees in data and tools, radians in code.
- Right-handed, `+Y` up in a place at rest. "Down" comes from the place, never from an assumption.

## Look things up
| Need | File |
|---|---|
| How to build a game, step by step | `docs/guides/README.md` |
| What comes next | `docs/roadmap.md` |
| Goals, layers, milestones | `docs/plan.md` |
| What exists and what is missing | `docs/status.md` |
| What is not good enough yet, by number | `docs/gaps.md` |
| How the first milestone went | `docs/milestone-0.md` |
| What each system must be like | `docs/components.md` |
| What games must follow after a change | `docs/changes.md` |
| What makes a system trustworthy | `docs/fundamentals.md` |
| Which word to use | `docs/words.md` |
| How agents work here | `docs/agent-workflow.md` |
