# Is our entity store as fast as the best in Rust?

**Yes, in these five jobs.** Measured 2026-12-14 against `bevy_ecs` 0.20.1 on an i7-10700K, one core, with full optimisation. Best of 12 rounds in milliseconds, middle of three runs.

| Job | Ours, before | Ours | Bevy |
|---|---|---|---|
| Make 100,000 things with two components | 10.7 | **3.7** | 6.6 |
| Change one component from another, 100,000 times | 0.13 | 0.13 | 0.13 |
| Find 100,000 by id, in random order | 4.0 | **2.1** | 2.3 |
| Add a component to 10,000 and take it off again | 2.2 | **0.9** | 1.3 |
| Find the 100 that changed among 100,000 | 0.035 | **0.033** | 0.051 |

"Before" was slower because each lookup mixed a number that was already random, and each new thing was filled with starting values that were then overwritten. This comparison found both.

**What it does not show:** Bevy does more, such as hooks when components come and go, and running rules on several threads. We have not measured size in the browser, or flecs, which needs a download.

Run it with `cargo run --release` in this folder. It is outside the workspace, so nothing in the engine can depend on Bevy.
