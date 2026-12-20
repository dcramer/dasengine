---
name: make-it-fast
description: Makes something in the engine or a game faster or smaller, or finds out why it is slow. Use when a budget test fails, frames take too long, the server falls behind, or a download is too large.
---

# Make it fast

## Measure first

| What is slow | Measure with |
|---|---|
| One system | Its budget test: `cargo test --release -p <crate> -- --ignored --nocapture budget` |
| The server with many players | `cargo das look` on the running game. Its first lines say how long a tick takes |
| Pictures | `cargo das browser …`. It splits the graphics card's time by step |
| A stutter, one slow picture among quick ones | The second line of the numbers in `cargo das browser …`. It splits the slowest picture of the last second: hear the server, rules, scene, prepare, paint. Take a `shot` in each second of what you suspect, such as walking |
| The browser's own work | The step `busy 4` in `cargo das browser …`. It names the functions that took the most time, and those that called them |
| Starting | The line "first picture … s after opening the page" in the console |
| A download | The sizes that the build and `cargo das import` print |

- Always `--release`. Nothing else may run, or the numbers mean nothing.
- Compare the slowest 1 in 100 as well as the middle. Players feel the slow ones.
- Write down the number before you change anything.

## Then change one thing

1. Do less: fewer things, further apart, less often, only what changed.
2. Send less: is every `nearby` field really needed by everyone?
3. Keep together what is read together.
4. More threads come last, and only where the order cannot change the result.

Measure again. If it did not help, take it out.

## Rules

- The answer must stay the same. `das_math` tests and replays notice a changed last digit.
- Never raise a budget to pass. Ask, with both numbers.
- Report before, after, and the machine.
