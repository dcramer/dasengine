# How agents work

How an agent makes a change, proves it, and hands it to a person. The evidence, and the full command list, is in the [agent tooling report](research/agent-tooling.md).

**How sure we are:** the best published evidence comes from a 2D engine. We found no results for agents using a 3D browser engine. So this is a strong starting point, not a proven answer, and we measure it from the end of milestone 0.

## What agents find hard, and our answer

| Problem | Our answer |
|---|---|
| Waiting to see a result | The world runs without graphics. Most checks need no browser and no queue |
| Judging space from pictures | Ask the game: "does this door fit here?", "can the player reach the ledge?" |
| Tools that say "done" when nothing happened | Every edit is read back from the live game, then reported |
| Reading too much before starting | One command describes the scene or a system in short text |
| Not knowing whose failure it is | Tests say whether the failure also happens without the change |
| Claiming success too early | A change is finished only when `prove` passes |

## The commands

One command-line program. An agent learns five commands first.

| Command | It answers |
|---|---|
| `look` | What is here? Distances, directions, possible actions, and problems such as a floating crate. `look why e12` says why something did what it did, also at an earlier moment |
| `ask` | Does it fit? Can this reach that? How far? |
| `edit` | Change it, check it, and show how to undo it |
| `test` | Does it still work? |
| `shot` | Does it look right? Pictures from several sides, or a strip of frames for motion |

Milestone 0 starts with four: `look`, `edit`, `time` (pause, step, go back) and `check`, which runs everything a change needs. Later come `run`, `act` (play using words), `replay`, `perf`, `asset`, `prove`, `review` and a few more. `prove` is `check` plus a review page. **The limit is 20 commands.** A new one must measurably help.

A result looks like this:

```
ok edit 212  lamp_3  tick 481  (read back)
  on      wall_w -> table_1
  checks  touching table_1 yes, overlaps none, floating no
  undo    engine edit --undo 212
```

An error always names the cause and a fix that works. Tests run every suggested fix.

The same commands can also be offered as an MCP server, a standard way to give tools to an agent. We test which one agents do better with.

## The loop

1. **Read the request.** It has a "done when" list. If not, write one and show it to the person.
2. **Look and ask** before editing.
3. **Write the test first** and watch it fail.
4. **Edit,** and read the result.
5. **Check and test.** Seconds, not minutes.
6. **Take pictures** only if the look changed.
7. **Prove it.** `cargo das review <name>` runs what the change needs and builds a [review page](guides/reviews.md).
8. **A second agent tries to break it.** It gets the request and the running game, but not the first agent's story.
9. **A person decides,** if the change needs one.

The agent that builds may not weaken a test without a visible flag. Anything not done as asked is listed at the top.

## Several agents at once

- **One agent builds the first half of milestone 0.** After that, at most three lines of work run side by side.
- **Each has its own copy** of the project, its own server and its own ports.
- **Changes to a public interface land alone,** before the work that needs them.
- **One queue lands finished work.** If main breaks, new work stops until it is fixed.
- **Timing tests get the graphics card to themselves,** or the numbers mean nothing.

## What people do

People judge results, not steps. The review page shows a "play from here" link, before and after, and proof for each promise.

| Level | What it covers | Your effort |
|---|---|---|
| **Auto** | Documents, new tests, changes that replay identically | None, with weekly samples. Off until agents show few false "done" claims |
| **Glance** | Small changes with all proof passing | Under a minute |
| **Play** | Feel, controls, camera, sound, difficulty | Play it |
| **Decide** | Art direction, new rules, money, player data, licences | A written answer |

**Agents never sign off how a game feels.** They measure response time, sliding feet, repeated sounds and similar signs, and show them beside a clip.

**Review is the bottleneck, so it has a limit.** Each week you get at most one play session, five review pages and two decisions. When that is full, agents fix and test instead of starting new work. In milestone 0 you review whole steps, not single changes.

A comment on the running game goes back to the agent with the place, the moment and a replay.

## Instructions for agents

- **AGENTS.md** stays under about 80 lines: the first commands, units and directions, the hard rules, and where to look things up.
- **Skills** are short guides for repeated jobs. In one study, skills written by agents lowered scores by 8 to 11.5 points. So a person approves each one, and it stays only if it helps in our tests.
- **A rule that matters becomes a check.** Written advice is forgotten. A failing check is not.
- **Decisions** are short dated files: the question, the choice, the reason, and what would change our mind.

AGENTS.md comes with the first step of milestone 0. Five skills are in `.claude/skills/`: add behaviour, add an asset, see it running, fix a bug, make it fast. **They were written by an agent and are drafts** until a person approves them and the agent tasks show that they help. Later: make a map, review a change.

## Measuring whether this works

About 30 fixed tasks with automatic grading and hidden tests, starting with 20 at the end of milestone 0, such as "make the key open the door" or "get this scene back under budget". They run on more than one agent and model.

| We measure | Why |
|---|---|
| Solved on the first try | The main score |
| **Says "done" but is not** | The most damaging failure |
| Time and cost per solved task | The real price |
| Your minutes per accepted change | The true limit |

The first 20 are in [tasks](../tasks/README.md). `cargo das tasks try` runs them with any agent.

Every idea on this page can be switched off and compared. What does not help is removed.
