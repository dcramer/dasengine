# How fast is a rule edit in Rust?

**Question.** From saving a file, how long until the new rule runs on the server and in the browser, without restarting either?

**Answer.** About half a second for most edits, and 2.1 s or less for 19 of 20, in a rules crate of 6,200 lines. That passes the 3 second mark. At 25,000 lines in one crate it does not.

| Lines of other rules in the crate | Middle | 19th of 20 | Worst | Passes 3 s |
|---|---|---|---|---|
| 0 | 0.26 s | 0.33 s | 0.43 s | Yes |
| about 6,200 | 0.54 s | 2.14 s | 2.76 s | Yes |
| 25,000 | 1.51 s | 4.69 s | 6.79 s | **No** |

In every completed edit the world survived, and the server and Chrome gave identical results 120 ticks later. Five of the edits change the shape of the data.

## What we learned

**Give each rule only the data it uses.** In the first version every rule shared one big type. Then an edit that added a field rebuilt every rule:

| Lines | One big type, 19th of 20 | Small components, 19th of 20 |
|---|---|---|
| 0 | 1.16 s | 0.33 s |
| about 6,200 | 7.38 s | 2.14 s |
| 25,000 | Not completed: the page stopped at edit 16. By then, edits to the data's shape took 14 to 18 s | 4.69 s |

So the engine's rule is: a rule asks only for the components it uses, and one rules crate stays under 6,000 lines.

## How it works

- `rules/` builds twice at the same time: as a library for the server, and as a file for the browser.
- The rules own no data. The host keeps it, matched by field name, so it survives a change of shape.
- The new code swaps in between two ticks.

## Limits

- One PC (i7-10700K, WSL2), with real Windows Chrome. The extra rules are generated, so real code may build faster or slower.
- The time to notice a saved file is not included. That adds a few hundredths of a second.
- Builds use light optimisation (`opt-level = 1`).
- Swapping a library this way has only been tried on Linux.

## Run it

```
cargo build --release --manifest-path host/Cargo.toml --target-dir /tmp/rule-host
HOST_BIN=/tmp/rule-host/release/rule_edit_host ./run.sh 50 8350 results/filler-50.json
```
