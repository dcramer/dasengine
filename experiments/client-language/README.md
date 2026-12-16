# Is TypeScript fast enough for the browser client?

Throwaway test, 2026-12-14. Not engine code.

**Question.** How long does the per-frame processor work of a shooter's client take in TypeScript, and in Rust compiled for the browser?

**Work per frame.** Animate 100 characters (64 bones, 3 blended clips each), smooth 2,000 synced entities, and replay 10 movement steps against 500 boxes. No graphics calls.

**Versions.** *Ordinary* TypeScript style uses small objects and helper functions. *Tuned* uses flat number arrays and creates nothing per frame. *Rust* is one plain build and one using SIMD (doing four sums at once). All give the same answers to within 0.0001.

**Result.** Chrome 159 on Windows, RTX 3080 Ti desktop, 16 threads. Three rounds of 3,000 frames each, after 300 warm-up frames. Ranges are across rounds, in milliseconds.

| Version | Typical frame | Slowest 1 in 100 | Worst frame |
|---|---|---|---|
| Ordinary TypeScript | 3.0 to 3.2 | 5.3 to 5.6 | 9.0 to 14.7 |
| Tuned TypeScript | 1.0 to 1.2 | 1.6 to 1.7 | 2.4 to 2.7 |
| Rust | 0.5 to 0.6 | 0.7 to 0.8 | 1.0 to 1.1 |
| Rust with SIMD | 0.4 to 0.5 | 0.7 | 0.9 to 3.4 |

**What it shows.** Careful TypeScript is fast enough here, at two to three times the cost of Rust. Ordinary TypeScript costs six to eight times as much, and its worst frames are the problem.

**What it does not show.** Laptops, phones, Safari, Firefox, or a full game with graphics. It was plain JavaScript, which is what TypeScript becomes.

**Run it again.** Build `client.rs` for `wasm32-unknown-unknown` twice, without and with `-C target-feature=+simd128`, as `scalar.wasm` and `simd.wasm` in this folder. Run `node serve.mjs`, then open `http://localhost:8793/`. The answer is written to `result.json`.
