# Fundamentals: what makes a system trustworthy

Games move fast on an engine they do not have to doubt. The owner's model is how Rockstar builds on RAGE: one base, carried through many games. We do not have that history yet. So every system must show evidence instead, and tools check the evidence.

## Three levels

| Level | Meaning |
|---|---|
| **Draft** | It works, but is not proven |
| **Solid** | It keeps all the promises below, each with tests, and its quality has been measured against its bar |
| **Trusted** | Solid, and it has carried a demo at full size for 24 hours, and has survived one engine update without breaking a game |

**How the levels limit work:**

1. Anything may be built on a Draft system, so work can start.
2. No system may rank above anything it depends on.
3. **A milestone closes only when every system it uses is Solid.** Demos then run on it for 24 hours at full size to make it Trusted.
4. Games by outside people use Trusted systems only.
5. When a promise breaks, repairing it comes before new work. Systems above it keep running, but cannot move up a level until it is fixed.

## The promises

| # | Promise | What it means | How it is proved |
|---|---|---|---|
| 1 | **Repeatable** | The same start and inputs give the same result, on the server and in the browser | Run on both and compare fingerprints |
| 2 | **Correct** | It agrees with something simpler, slower or older that we already believe | A brute-force version, another engine as an outside reference, or a known answer |
| 3 | **Survives bad input** | Broken files, hostile players and strange values cause a clear error, never a crash | Random damage, thousands of times |
| 4 | **Explains itself** | Any state can be read by name. Every error says what is wrong and how to fix it | Tests read the errors and try the fixes |
| 5 | **Restorable** | It can be saved, loaded and continued with no difference | Save in the middle, load, continue, compare |
| 6 | **Holds its budget at full size** | It meets a time and memory limit with 250 players, not with five | A benchmark with a pass mark |
| 7 | **Bends, not breaks** | Past its limit it does less, in a planned order | A test at twice the target size |
| 8 | **Private inside** | Others use its public interface only | Separate crates. The compiler enforces it |

A system may mark a promise as "does not apply", with a reason. The owner sees all these reasons once per milestone.

## Keeping it honest

An agent could satisfy all this on paper. Four things prevent that:

- **Planted faults.** These are deliberate bugs. For each one, a test must fail. A test that cannot fail proves nothing.
- **Someone else plants them.** A second agent writes the faults without seeing the tests. Some stay hidden from the builder.
- **A bar, not only promises.** Each system records its rival, what is measured, the target and the latest result ([cutting edge](frontier.md)). An unmeasured bar keeps a system at Draft. A target that was missed needs the owner's yes to move on.
- **People judge looks and feel.** No check replaces that.

## How it is enforced

Each engine crate has a `trust.toml` with its level, its bar, and the tests behind each promise. The project check fails when a promise has no test and no reason, when a listed test does not exist or fails, or when a crate ranks above one it depends on.
