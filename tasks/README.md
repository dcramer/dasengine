# Tasks for agents

20 small jobs with hidden tests. They show how often an agent gets something done with this engine, and how often it says so when it is not. All begin with `games/blank`.

| Do | Command |
|---|---|
| List them | `cargo das tasks` |
| Is every task fair? | `cargo das tasks prove`, or with the name of one |
| Let an agent do them | `cargo das tasks try all 'claude -p --permission-mode acceptEdits'` |

`try` starts one agent for each task, one after the other, and **costs what those agents cost**. The agent gets a copy of the last commit without this folder and without the history, so it cannot find the answers there. The answers and a summary are in `target/tasks`.

## What is in a task

| File | What it is |
|---|---|
| `ask.md` | What the agent is told. Nothing in it may be left open that the test then asks for |
| `test.rs` | The hidden test. It plays the game as browsers would |
| `solution.patch` | One way to do it. `prove` uses it to show that the test can pass |
| `start.patch` | Only for bugs: what is wrong at the start |

## Rules

- A test looks only at what `ask.md` names. An agent that solves it in another way must pass.
- `prove` has to show that the test fails before and passes after.
- When the engine changes, repair the solutions. Do not make a test easier because agents fail it. What they get wrong shows what the engine, its messages and its guides should explain better.
