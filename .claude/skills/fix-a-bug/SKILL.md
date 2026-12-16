---
name: fix-a-bug
description: Finds and fixes the cause of wrong behaviour, a crash, a stutter, a wrong picture or a test that sometimes fails. Use when something in the engine or a game does not do what it should.
---

# Fix a bug

1. **See it happen.** Write the smallest test that fails. `das_try::Play` plays a whole game without a browser. The same seed gives the same match, so a rare bug stays found.
2. **Find the first wrong value.** Ask the running game: `cargo das look why e12` says why it did what it did, `time back 5` goes back 5 seconds, `time step` goes on one tick, `look e12` shows every field. If a rule does not say why yet, add `world.note(who, "goal", || …)` to it and leave it in. Or print in the test. Go backwards from the symptom until everything before it is right.
3. **Say the cause in one sentence** before changing code. If you cannot, you have not found it.
4. **Fix the cause where it is.** A flaw of the engine is not fixed in a game.
5. **Keep the test,** and plant the bug again behind `#[cfg(fault = "…")]` in `crates/` and `parts/`.
6. Run `cargo das check`.

## Often the cause

| What you see | Look at |
|---|---|
| Works alone, breaks with a second player | A component without `nearby`, or a rule in the view |
| The player jumps back a little | `Game::act` reads something the browser does not have, or that is not `predicted` |
| Different on every run | A hash map's order, a clock, or a random number without a seed |
| Fine in tests, black or broken in Chrome | The page's console. Chrome's shader rules are stricter |
| Only far from the middle of the world | A position kept as `Vec3`. Use `DVec3`, and take the difference before making it narrow |
| Only on a turning or moving place | Two spots compared without `seen_from` |

## Do not

- Do not weaken a test, a budget or a pass mark. If one is wrong, say so at the top of your report.
- Do not call it fixed because it stopped. Explain why it happened.
