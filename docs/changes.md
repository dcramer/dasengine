# Changes that games have to follow

Newest first. Each line names what changed, such as `das_server::Rules::arrive`, and says what a game has to do. `cargo das check` fails if something that games can use changes or goes without a line here.

- **What counts:** every public name in `crates/` and `parts/`, how it is called, and the fields of its types. The list is in `xtask/interface.txt`, which the check keeps up to date.
- **What does not:** new names, values that are tuned, how something looks or sounds, and whatever is in `games/`.
- **Saved worlds** and recordings go on after fields came or went. A field that changed its meaning needs a new name.
- **Until the first release** names may still change, but never without a line.

## 2026-12-17

- `das_ground_view::spray`: takes the `Shell` and not its `Field`, because nothing falls below a dam. Write `spray(shell, ..)` for `spray(shell.field(), ..)`.
- `das_birds::Sky`: `sleep` takes the place of `night`. Instead of `night: sun < 0.02` write `sleep: das_birds::asleep(sun)`.
- The list begins. Before that, changes were not written down.
