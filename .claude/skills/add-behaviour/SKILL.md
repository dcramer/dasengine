---
name: add-behaviour
description: Adds or changes what happens in a game or in a ready-made part - a rule, an item, a weapon, a creature, a control, a component. Use when asked to make something happen in games/ or parts/. Not for how something looks.
---

# Add behaviour

## 1. Decide where it goes

| What it is | Where |
|---|---|
| A rule, a cost, damage, who may do what | `games/<name>/server`, called from `Rules::tick` |
| A player's own movement or aim, which must feel instant | `Game::act` in `games/<name>/shared`. It runs on the server, and in the browser as a guess |
| What one of many kinds of creature, item, trap or device does | A text for `das_behaviours`, or values from a seed. See "Behaviour as data" in `docs/guides/worlds.md` |
| A picture, a sound, words on the page | `games/<name>/client`. It decides nothing |
| What two very different games would use as is | `parts/`, without names or numbers from a game |

Not sure whether it must feel instant? Then it goes in `tick`.

## 2. Say who may know it

The word after a component's name decides what is sent:

| Word | Who gets it |
|---|---|
| none | Only the server |
| `nearby` | Every player close enough to see it |
| `owner` | Only the player it belongs to |
| `predicted` | The same as `nearby`, and the browser guesses it for its own player |

- Fields go from large to small: positions and entities, then `f32`/`u32`, then `u16`, then `u8`/`bool`. Fill what is left with a field called `spare`.
- Register it in `Game::register`, or in `Rules::start` if only the server knows it.
- For what happens once and is over, use `announce`. The view gets it from `session.happening`.

## 3. Write the test first

Use `das_try::Play` in `games/<name>/client/tests`. It plays with real messages and a delay. `games/blank/client/tests/plays.rs` is the smallest example.

- Check what the other player's browser sees, not only the server's world.
- Put an end to every loop: `game.until("what should happen", 600, …)`.
- Watch it fail before you write the rule.

## 4. Write it

- Same input, same result: `das_math` for sines and powers, `Random::for_each_of(line, tick, entity)` for chance. No clocks, no order from hash maps.
- A rule that chooses says why: `world.note(who, "goal", || format!(…))`. `cargo das look why e12` shows it, also after `time back 5`. It costs nothing when nobody records.
- A rule asks only for the components it uses.
- In `crates/` and `parts/`: add a promise to `trust.toml`, and a deliberate bug behind `#[cfg(fault = "…")]` that the new test catches.

## 5. Prove it

1. `cargo test --release -p <crate>`
2. Look at it if it can be seen: the `see-it-running` skill.
3. `cargo das check`
