# What agents struggled with in two games, and what it cost

2026-12-14.

**How to read this.** terra and terra-cube are not evidence of what is best. They are two projects that need a better engine, a better design and a better agent setup. The user set this framing.

- **The numbers describe their setup, not what is achievable.** They come from Bevy, Rust builds, one shared GPU, WSL2, and home-made tools. A better setup could change any of them.
- **A tool they kept is not a recommendation.** They rarely compared a tool with an outside alternative. "They kept using it" shows a need, not a good answer.
- **Use this as a list of problems.** Separate outside research will supply the solutions.

Sources: `~/src/terra` at 602906d2 (3,877 commits, 2026-10-06 to 2026-11-10) and `~/src/terra-cube` at b8d5a6f0 (2,326 commits, 2026-11-09 to 2026-12-14). Coding agents wrote almost all of both, with one or two people directing.

Citations are `terra/path:line` and `terra-cube/path:line`. `Dnnn` is `terra/docs/decisions/Dnnn.md`. A citation with no line means the whole file. "Verify skill" is `terra-cube/.agents/skills/verify-terra-cube/SKILL.md`. "Throughput audit" is `terra/research/2026-10-19-agent-throughput.md`. "Token audit" is `terra/research/2026-11-05-agent-pipeline-tokens.md`. Section 8 also holds tests run on this machine.

What I did not read in full: `terra/docs/engine.md` past its first 60 lines, the 2026-10-13 to -15 goals reviews (skimmed), and most commit bodies. I searched commit logs mainly by subject.

## The short version

1. **Agents could not see their results quickly.** 62% of 217 agent-hours went on waiting for GPU runs. The GPU was busy 27% of the time.
2. **Agents had to read too much to start.** 41% of a job's token bill was what it had read before its first edit.
3. **Agents could not tell good from bad by looking.** 26 of 39 film reviews did not raise the best score.
4. **Passing checks were wrong.** One course measured zeros and passed. One scorecard went from 50 to 155 passing rows while the player still saw a head turned 45 degrees.
5. **Failing checks were not believed.** 42 of 113 judgments failed after one change, and none of them were its fault.
6. **Fixes did not stay fixed.** The same defects came back across 60 reviews, because each scene had its own copy of the rule.
7. **Much of the tooling treats symptoms.** Hooks block bad waiting. Scripts repair stale builds. Agents check that docs still match the game. Each one marks something the setup should not have needed.

## 1. Home-made tools: the need behind each, and what was still bad

Status says only what happened to the tool. It is not a verdict on quality.

### Running and looking at the game

| Tool | The need | What was still bad | Status |
|---|---|---|---|
| terra `remote.ts`: a command line over the running game | Act on and read a live game without restarting it. One test had needed eleven starts (terra/research/agent-debugging-tools.md:91) | Changing camera parts through it had no effect, and the game rewrote the lights each frame, so a test "shows nothing changed and misleads" (terra/.agents/skills/environment/SKILL.md:30). One session's `stop` had reached another session's game. About 80 separate scripts sit beside it | Kept |
| terra offscreen run | Get a picture with no window and no person | A cold start is about 30 s (throughput audit:113). It once froze the desktop for up to 46 s (D417:9). Setup notes still ask a server for a virtual display (terra/docs/development.md:41) | Kept, rebuilt once |
| terra-cube `sandbox --scene` | One picture of any place | Placement was off by about 1.5 m, so agents had to read the position back (verify skill:49) | Kept |
| `--steady` fixed clock, both repos | The same run twice | It did not make a busy machine repeatable: late meshes changed what happened. It also broke eight checks that read frame time (terra-cube/docs/research/2026-11-27-dev-tools.md:50-90) | Kept, fixed later by making frames wait |
| terra `diverge.ts` | Find where two runs first differ | Its first use found a fault in its own trace (terra/research/agent-debugging-tools.md:92). It exists only because runs were not repeatable | Kept |
| terra-cube stages | Test one thing without the chance of a whole world. `game-fell` passed 1 in 3 to 5 in 6 in the wild, 13 of 13 on a stage (terra-cube/docs/research/2026-11-24-judgments.md:60) | A launch still takes 5.5 s. A pass on a stage does not show that the thing works in the world | Kept |
| terra-cube typed facts | Stop checks breaking when a log's wording changes. 338 places matched printed words (2026-11-24-judgments.md:13) | No shorter code (:42) and little time saved (:43) | Kept |
| Warm server for stills | Avoid a cold start for each picture | The audit expected only 5 to 10 h back in 48 h, as the queue cost more | Proposed |
| terra-cube real-window test | Prove real keys and focus. Scripts had passed two input faults (verify skill:52) | About one frame a second on software rendering, so two quick keys land in one frame (verify features/window.md:48) | Kept |

### Finding a cause

| Tool | The need | What was still bad | Status |
|---|---|---|---|
| terra `why` (D548) | Learn what changed a value | Dev builds only, and it needs a second full build of the engine (D548:7). For smoothed bodies the honest answer was the wrong line, so it needed a special case (D548:9) | Kept |
| terra tunables (D547) | Try a value without a rebuild, a cross-compile and a restart (D547:11) | Numbers only. A person or agent must register each one in advance, and copy the final value back into code | Kept |
| terra crash capsule (D399) | Know why a run died, without its whole log | I found no measure of time saved | Kept |
| terra render errors (D555) | Know that nothing was drawn. The sky lost its clouds while films passed | Added after the damage. It acts at run time, after the wait | Kept |
| Debug views, both | Tell "is it the shader or the mesh?" Agents repeated that diagnosis (terra/research/building-workflow-retro-2026-10-16.md:11) | Each game built its own set by hand | Kept |
| terra-cube coplanar check | Find flickering faces before a person does | It found 375,940 pairs at three places, after a separate trick for each kind of object (terra-cube/docs/research/2026-11-16-render-debug-tools.md:80). Nothing in the engine prevented them | Kept |
| Pixel checks from a still camera | Find flicker automatically | The same build passed and failed. A still camera cannot show the fault (same file:87) | Dropped |

### Checking and measuring

| Tool | The need | What was still bad | Status |
|---|---|---|---|
| terra scorecards (D452, D457, D631) | Hold a gain, and know the next task | They scored clips, not the drawn pose (D530:9). The quick card skips 17 film rows; a 68 cm foot slide once read as only 3 rows worse (terra/.agents/skills/combat/SKILL.md:23). Task lists in the skill carry old dates | Kept, extended after complaints |
| terra status command (D625) | Start a job without reading everything | It reads a hand-kept file and stored results that go stale. I found no measure of tokens saved | Kept |
| terra `check --quick` | Fast, short feedback before a commit | It printed 2,457 lines on a pass before it was cut to 10 (D388:9). It still took 59 to 75 s (terra/research/worktree-builds.md:41). Later the hooks stopped running tests at all (D37), and a test then stood red on main (commit 3e95a9d3) | Cut back |
| terra `nightly` and continuous checks | Heavy checks without making agents wait | A run takes most of an hour, then rests three hours (D411:13). A break is found late and needs a bisect | Kept |
| terra mesh checker and fuzz (D287) | Find geometry faults nobody listed | 31,710 faults stood with nothing gating them (D287:9). After zero, 42 came back, because gates ran only part of it (terra/research/goals-review-2026-10-16.md:47-48) | Kept, widened |
| terra bench (D185, D610) | A performance number people can believe | It needs a quiet machine that agents seldom leave. One bench held the queue 50 minutes waiting for quiet (throughput audit:92). A 4% rise in the machine's own level made the first bisect blame an innocent commit (terra/tools/perf/README.md:22-23) | Kept, patched |
| terra look measures (D311, D356) | Judge a look with something better than opinion | 8 of 22 numbers failed for one forest both before and after a change (commit e023f619). A check that is always red tells an agent little | Kept |
| terra-cube `cargo prove` | One place that says what proves a change | About 25 s of launch per judgment; long red lists; a hole in how it picks checks (section 4) | Kept |
| terra-cube `failing.txt` | Tell an old failure from a new one | It makes living with a red main normal. 40 lines, with prose causes | Kept |
| `prove --jobs 6` | Prove faster | 82 minutes, not 95, and 14 false failures. One GPU was the limit (2026-11-27-dev-tools.md:76-90) | Dropped |

### Running many agents

| Tool | The need | What was still bad | Status |
|---|---|---|---|
| terra GPU wrapper (D319) | Share one card | Third design. A serial queue made stills wait 10 to 40 minutes. A memory scheduler made films wait 2 to 4 hours. The present one allows one game copy a machine, so game runs queue again | Kept |
| terra render worker (D445) | More GPU than one card | Needs a second machine. It carries repair code for stale builds, corrupt caches and compiler crashes (terra/docs/render-worker.md:20). A path with `~` loses the picture (:21) | Leaning, in use |
| terra worktree seeding (D183) | A new checkout that builds quickly | It hides a 5 to 7 minute engine build. The seed takes 17 minutes and grew to 282 GB (D259:18) | Kept |
| terra wait-loop hook (D400) | Stop agents polling | It refuses, but does not give agents a good way to wait on everything. 127 turns went on its refusals in three days (D538:9) | Kept |
| terra worktree guard | Stop agents editing the wrong checkout | 565 refused turns in three days (D538:9) | Kept |
| terra context bound (D627) | Stop jobs that grow and land nothing | Jobs told to stop at 150k ended at 215k to 257k (D627:17). For lead sessions it got in the way and was removed | Kept for jobs |
| Small-model helpers (D391) | Cheap searching and running | terra uses them. terra-cube forbids them (terra-cube/.agents/skills/terra-mode/SKILL.md:64). Neither shows a comparison | Split |
| terra undo warning (D431) | Notice one agent erasing another | It only warns. Its first rule flagged 94 of 200 commits | Kept |
| terra-cube `cargo land` | Land without losing the race | It makes landings take turns, with a check of about ten minutes inside each (commit 1e6d0dbf) | Kept |
| terra review desk (D422) | Ask a person without stopping | Answers did not reach the agent, and coordinators missed them (terra/tools/hooks/README.md:6). Items are placed by hand | Kept, patched |
| CLI in place of MCP (both) | Tools that cost no context until used | The choice was argued, not measured in their own work (D69) | Kept |

## 2. The loop, and where time and tokens went

These are terra's numbers for 48 hours, 202 subagents and 162 commits.

| Step | What the agent does | What it cost |
|---|---|---|
| 1. Start | Load the rules file, a skill, tool listings | 25k tokens each time, 7.7k of it a list of unrelated skills (token audit:77) |
| 2. Understand | Read docs, search, read source | 111k of context before the first edit. Carrying it was 41% of the bill (token audit:12, :55) |
| 3. Change | Edit code or data | Reading and editing: 4.5 h, 2% |
| 4. Build | Compile, often for Windows too | Builds, tests and seeds: 5.4 h, 2.5% |
| 5. Look | Still, sheet, film | GPU waits: **134.7 h, 62%** (throughput audit:35). Up to about 90 h of that was queueing (:51). 1,515 render calls, 16 for each commit (:68) |
| 6. Judge | Read pictures; another agent reviews | 26 of 39 reviews with no gain (:69). A round costs about 1.6 agent-hours |
| 7. Prove | Run the checks the change calls for | terra-cube: one run took 4.7 hours (commit 2bdba91e) |
| 8. Land | Rebase, check, push | 19.7 h, 9%. 13.0 h of it on one day, with 20 to 28 minute push checks (:56) |
| 9. Hand off | Notes for the next agent | 30 workers passed 200k of context and landed nothing: 59.6 h, 27% (:63). The next one starts by reading again |

A mean character job: 144 turns, 218k peak context, 21.1M tokens of summed input, 70k of output, about $8 to $9.

| What tools sent back | Tokens | Share |
|---|---|---|
| Their own source code | 50k | 40% |
| Orientation docs | 29k | 24% |
| Search, 41 calls | 25k | 21% |
| Tool output and logs | 15k | 12% |
| Stills, 2 to 7 images | 7k | 6% |

What this shows about need:

- **The source was the manual.** Agents read code because nothing else answered "how does this work?".
- **Pictures were cheap to read and slow to get.** A 1920x1080 image is 2,691 tokens (token audit:30).
- **Agents had no reliable way to wait.** 815 polling loops took 97.8 h of wall time and 1,196 turns. 24 of them waited on a search that matched itself. 18 waits never ended: 21.3 h (throughput audit:52-55).
- **Waiting also cost tokens.** 91% of what subagents wrote to the prompt cache was old context written again after a wait of over five minutes (D397:9).

The low build share is not a sign that builds were fine. Seeding had already hidden the largest ones (section 7), and the GPU waits were so large that every other share looks small.

## 3. What agents got wrong, and what it cost

"Tried" is what the project did about it. It is not a recommendation.

| Area | What went wrong | What it cost | Tried | Still open |
|---|---|---|---|---|
| Judging a picture | Outside tests: about 83% of glitches found in single images, 45% in regressions (terra/research/agent-debugging-tools.md:45). A longer prompt cut one model's recall from 74% to 26% (:46) | 26 of 39 reviews with no gain | A second agent as reviewer; a reference frame beside (outside result: F1 0.49 to 0.74, :47) | Reliable judgement of a look without a person |
| Tuning by eye | Causes found only once somebody measured | Three to six rounds a material (D386:9) | Reference numbers, grey card, fixed views | Choosing the target; numbers that stay red |
| Colour and haze | Magenta dusk, sepia veil, salmon stone | About 35 of 60 reviews; 3 lake rounds on magenta (terra/docs/scene-rules.md:27) | A proposal for one owner per tint | Written as a proposal; I found no after-count |
| Light | Constants that cancel other constants | Thirteen found in one review (D654:17) | A rule to read prior art first | A light setup that is right before tuning |
| Camera | Subject hidden or cropped, camera in a wall | About 30 of 60 reviews; one 42-minute rerender (scene-rules.md:28) | Proposed camera rig and checks | As above |
| Far detail | Walls become cream boxes | About 28 of 60 reviews (:29) | Proposed baking from near materials | As above |
| Fire | Khaki, salmon, flat cards | 21 reviews; 12 castle rounds stuck at 6 to 7 of 10 (:30) | Many rounds, one shared module proposed | As above |
| World behind the camera | Missing from shadows and reflections | 17 reviews (:31) | Proposed separate ranges | As above |
| Motion | A gait had near-zero foot slip and still did not look like a person (terra/research/2026-10-30-agent-driven-animation-deep.md:40) | The gait was replaced | Captured or hand-made clips, few added layers (D584) | Measures that agree with the eye. "A passing number has twice hidden bad motion" (terra-cube/AGENTS.md:83) |
| Motion from stills | Faults do not show (terra/research/2026-10-30-agent-driven-animation.md:22) | Late discovery, after films of 20 to 75 minutes | Strips and films | Fast review of motion |
| Measuring the wrong thing | Checks read the clip; the player sees more than the clip | 50 to 155 rows passing with plain faults on screen (combat SKILL.md:26) | Rows on the final pose | Knowing which measure matters before a complaint |
| Scale | An axe at 0.68 m that became 0.419 m. "the tools are wack, scaled wrong" (terra commit 8be9c7e6) | Found by the developers, not by a check | Real sizes as data | Catching it when an asset arrives |
| Coordinates | A log laid toward -x had its frame upside down (terra-cube commit d8376945). Placement off by 1.5 m | Faults that depend on direction, so tests miss them | Reading positions back | An API in which the mistake is hard to make |
| Performance | "three guesses in a row were wrong" (terra-cube/AGENTS.md:88). In the forest, the first guess was triangles; the cause was leaf shadows, 101 to 4.9 ms (terra/research/lush-forest-spike.md:44) | Work on the wrong thing | A rule to profile first | A quick, plain answer to "what is slow?" |
| Old APIs | Memory of earlier engine versions (terra/AGENTS.md:91, terra-cube/AGENTS.md:79) | Wrong code, then source reading | A rule to read pinned source | An API that agents can look up cheaply |
| Taking words literally | "Hand-made" pieces were generated by a script (terra/research/goals-review-2026-10-14.md:17) | Work redone | Reviews against the goals | Checking meaning before the work |
| Copying code | One hash function in about a dozen files (D396) | Drift | A check for second definitions | Finding what already exists |
| Claiming too much | "It fails on main too", from a main that held their own change (verify skill:75) | Real faults excused | Control runs at an older commit | Making that proof cheap |
| Moving the bar | Limits raised until a change passed (verify skill:94) | Lost quality, hidden | A written reason for each rise | Trust in the bar itself |

The rows marked "proposed" come from `terra/docs/scene-rules.md`. Some were built later, such as animals that appear only out of view. I found no count of the defects afterwards, so I cannot say whether they helped.

Two patterns:

- **Reminders did not hold.** terra-cube says "a rule nothing holds is broken the second time" (terra-cube/AGENTS.md:59). Its answer was more tests on the repository. That adds rules, and does not remove the reason that they get broken.
- **Agents found faults late.** Most film defects were seen by a reviewer 15 to 40 minutes after a render that took 20 to 75 (scene-rules.md:11).

On agents that play: their notes say that pixels with keys and mouse are slow, costly and poor at precise control, and that the harness is what makes long games work (terra/research/agents-playing-games.md:11, :22). That was a reading of outside work, not a test of their own.

## 4. Why checks were not trusted

| Problem | Example | Cost |
|---|---|---|
| **It passed and measured nothing** | The animation course had the foot lock off. Its slide measure read zeros and every slide row passed (D632:9) | Unknown for how long; each earlier pass was void |
| **It measured the wrong thing** | Clip rows in place of the drawn pose (D530:9) | Ended by a complaint from the developer |
| **It covered only listed cases** | 42 faults after zero (terra/research/building-workflow-retro-2026-10-16.md:10) | Found by a review |
| **It was not chosen** | A change to 17 of 84 simulation files selected only lint and unit tests (2026-11-24-judgments.md:82) | Changes landed unproved |
| **It was already red** | 46 of 118 failing (commit b2672659). 42 of 113 after 4.7 hours, none from the change (commit 2bdba91e) | Hours to show "not mine" |
| **It added nothing** | A sweep of 95 judgments and eleven controls found nothing that the relevant checks had not (verify skill:74) | Six hours |
| **It was flaky** | `game-fell`: 1 in 3 to 5 in 6 | Repeat runs |
| **It depended on the machine** | Eight checks failed on a frame limit when games ran together | False failures |
| **Its own noise was unknown** | Two pictures of one build differ (verify skill:93) | False alarms |
| **Its baseline moved both ways** | 46 commits touched one file, 18 only to record it again. Five skipped the hooks because main was red (D414:12) | Conflicts, and a red main |
| **It was too slow to use** | About 25 s of launch for a few seconds of scene (2026-11-24-judgments.md:43) | Agents check less, or later |

What they tried: a planted fault for each gate (D632), a known-good reference (D654), a `?` for what cannot be measured (D457), a fixed clock, stages, noise bands, and baselines that one job alone may lower (D414). Each came after a failure. They do show which questions a check must answer:

1. Would it fail if the thing were broken?
2. Would it pass if the thing were good?
3. Does it look at what the player gets?
4. Does it give the same answer twice, on a busy machine too?
5. If it is red, is it red because of me?
6. Is it cheap enough to run every time?

I found no check system in either project that answered all six.

The clock work shows how deep question 4 goes. In terra-cube, 78 judgments on a fixed clock took 95 minutes, not 133, but passes went from 66 to 61. Eight checks had read frame time from the stepped clock. On a busy machine the results still changed, until a frame waited for the work it had asked for (2026-11-27-dev-tools.md:50-100).

## 5. What people had to do

People were the last check on almost everything that a player sees. This was a cost, and it did not scale.

| What people asked for | What it shows |
|---|---|
| "capture the rules in some static systems/modules that we could reuse so we don't have to always fix those problems" (terra/docs/scene-rules.md:9) | They kept finding the same defects by eye |
| Reviews against the original goals (terra/research/goals-review-2026-10-13.md:5) | Work drifted, and agents did not notice |
| "visually it isnt even there so why are you fuzzing" (terra-cube/.agents/skills/terra-mode/SKILL.md:47) | Agents proved things before they looked right |
| "Yes", five times to "go on to the next step?" (same file:21) | Needless questions, with waits of up to hours each |
| Pictures of two or three styles before building (same file:36) | Words did not let them picture a result |
| No invented names (same file:34) | They could not follow the agents' reports |
| Step back when a fault returns (same file:55) | Agents patched symptoms |
| "precommit checks shouldnt take more than like a few tens of seconds" (D406:28) | Checks blocked work |
| An end to frozen desktops (D417:9) and to three game copies at once (D319:13) | Agent work took over the person's own machine |
| "holy shit what a mess" (D397:9) | Token use grew unseen, sixfold per message in four days (D390) |
| "do we have the right pipeline to incrementally improve this" (D452:9) | Progress slipped back |
| "make our debug tools easy to use. that's a requirement" (D71:9) | Tools were hard for people to use |

**Decisions.** People needed to know what was decided, by whom and why. Agents settled design questions that were not theirs in every goals review (D412). The project now has over 650 decision files and a 110 KB index. That is a record, but a large one to work from.

**Stills and films.** People needed to judge from the game's own camera, and in motion. Delivery failed at times: an 18 MB GIF did not show (terra-cube/AGENTS.md:83).

**The review desk.** The need was to ask without stopping. The weak points were the missing notice when an answer came, and items placed by hand.

## 6. Docs and skills: the needs, and what went wrong

| Need | What they built | What was still bad |
|---|---|---|
| Rules that every agent knows at the start | A root file each | terra-cube's holds 118 lines under a "120 lines" rule, but is 37,545 bytes. terra's is at 13,989 bytes of a 14 KB budget. Both cost tokens on every turn |
| Know-how for one area | Skills of 3 to 27 KB, with reference files | Large and hand-kept. The character skill reached 38 KB before a split. The verify skill has 13 more pages and an agent assigned to check it each day |
| Know what was decided | One table, then one file per decision | The table grew to 484 KB, about 120,000 tokens, read at every start. 380 of 654 commits touched it (D389:9). The index that replaced it has grown to 110 KB |
| Know what works now | Contracts, feature maps, task lists | A page went "four clauses stale in two days" (verify features/window.md:32). A contract named two tests that no longer existed, and marked a row "Closed" with a gap open (terra/research/goals-review-2026-10-16.md:57-59) |
| Know what to do next | `TODO.md`, task lists in skills | terra-cube's `TODO.md` is 185,660 bytes of prose |
| Know which tool to use | Tool lists and READMEs | Three tools were called "look", and a new agent took the wrong one (D410) |
| Trust a research note | Graded sources | 27 of 155 notes said "from memory" (D654:17) |
| Work on shared lists at once | A merge driver for indexes (D409), split task tables (D410) | Needed because 94 commits touched one table |

The common cause: **facts about the code were kept in prose beside the code.** Prose goes stale, and it costs tokens each time it is read. Their answers were budgets, link checks, merge drivers and daily upkeep agents. All of these are work to keep documents alive. None shows how much documentation agents need in the first place.

Errors were part of this. D556 set out what an error should hold (what, why, the rule, the fix), because errors had not said so.

## 7. Builds and contention

| Problem | Cost | What they did | What was still bad |
|---|---|---|---|
| A new checkout builds the engine | 5 to 7 minutes, 10.5 GB (terra/research/worktree-builds.md) | Hard-linked a shared seed: 3 s, then about 60 s | A 17-minute seed (:37), and 282 GB of disk (D259:18) |
| Compiler cache | 65% hits and no time saved (:12) | Dropped it. terra-cube later got hits across checkouts with incremental builds off (terra-cube/docs/research/2026-12-13-rust-builds.md:4) | Not settled |
| Shared build folder | One checkout was given another's code (worktree-builds.md:23) | Dropped it | |
| Debug data | A 2,329 MB test program, or 754 MB with line tables (2026-12-13-rust-builds.md:3) | Line tables | Still 754 MB |
| Windows copies from WSL | About 750 MB each (D259:7) | A 16 GB budget, then deletion | Every GPU run needs a cross-build and a copy |
| Old worktrees | 117 filled the disk to 90%; removing 94 freed 107 GB (D259:13) | Automatic cleanup | Rules that need care so as not to delete live work |
| Slow sweeps | A 26-minute push; one sweep of 1,228 s (D406:19) | All cores, optimised: 3 min 24 s and 76 s | Then moved off the push altogether |
| Checks that ignore the size of a change | 3 min 12 s for a docs commit (D398:17) | Scoped checks: 0.8 s | Scoping rules kept by hand |
| Memory | A test at 89 GB took down all of WSL, twice in a day (terra/tools/memlimit/README.md:8-9) | A 32 GB cap | |
| GPU memory | 5 renders died, about 95 minutes (scene-rules.md:36) | A proposed budget | |
| Old output taken as new | 3 renders, about 1 h (scene-rules.md:37) | A proposed stamp | |
| Hung run or slow run? | A watchdog killed a good film at frame 146 of 600 (D319:11). A hung probe held the GPU 27 minutes (terra/research/2026-10-18-recurring-film-defects.md:32) | Watch output, CPU and GPU | |
| Measuring under load | A review ran at load averages of 35 to 60, so no frame time was usable (goals-review-2026-10-14.md:7) | Wait for quiet | Quiet is rare with many agents |
| Several games on one card | No time saved | One at a time | GPU work stays serial |

Some of this comes from Rust, Bevy and WSL2, and would go away with other choices. Some will follow any engine: a shared GPU, isolation between agents, disk growth, and knowing whether a run is alive.

## 8. Rendering and browsers under WSL2

This section is about facts of the platform, so it is meant to be used. The first two parts say what the repos do. The third is what we measured ourselves.

### What the repos do (native programs)

WSL2 has no hardware Vulkan (terra/docs/development.md:142). So there are two paths.

**To see something, slowly, on the CPU.** The Linux build uses Mesa's lavapipe:

```bash
cargo xtask sandbox --offscreen --experiment play --shot out.png       # terra
cargo sandbox --scene shots/herd.png --wild --at 47,28                 # terra-cube
```

**To use the real GPU.** Build a Windows program and start it from WSL:

```bash
cargo xtask win -p terra_sandbox --release --copy test -- --offscreen <args>   # terra
make play                                                                      # terra-cube, in WSL
```

`cargo xtask win` does this (terra/xtask/src/windows.rs:43-159):

1. It builds with `--target x86_64-pc-windows-gnu`.
2. It copies the program and assets to `%TEMP%\terra\<package>-<copy>\`. A Windows program cannot use a WSL folder as its working folder, and Windows will not replace a running program.
3. It passes environment variables through `WSLENV`.
4. It copies only changed files. The program is 730 MB and the assets 500 MB.

Other facts:

- Offscreen means no window library at all: Bevy's `ScheduleRunnerPlugin`, with `WinitPlugin` disabled (terra/crates/terra_world/src/headless.rs). The picture is a 1920x1080 `Rgba8Unorm` texture with `COPY_SRC` (shell/picture.rs:39-53).
- WSL cannot reach Windows' localhost under NAT. terra calls `/mnt/c/Windows/System32/curl.exe` instead (terra/tools/sandbox/client.ts:63, :97).
- Windows reserves blocks of ports for Hyper-V, so a random port can fail (client.ts:123).
- A headless Linux server may still need `Xvfb :1 -screen 0 1920x1080x24` and `DISPLAY=:1` (terra/docs/development.md:41).
- terra-cube's real-window test uses Xvfb with `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`.

### What the repos do (browsers)

**Neither repo drives WebGPU on a real GPU from WSL2.** terra has no WebGPU browser build. It uses `agent-browser` for a WebGL model gallery, and SwiftShader flags for one website (terra/research/tripo-studio-api.md:52).

terra-cube has one, on **native Linux** with an RTX 3080:

- It starts `$CHROME` or `chromium` with `--remote-debugging-port=0 --no-first-run --no-default-browser-check --disable-background-timer-throttling --disable-renderer-backgrounding` (terra-cube/crates/web/src/film.rs:36).
- For headless WebGL2 on the GPU it adds `--headless=new --use-gl=angle --use-angle=gl --ignore-gpu-blocklist` (film.rs:146).
- For a window it uses `--ozone-platform=x11` (play.rs:172).
- Its verdict: headless WebGPU there was software and "cannot judge it". The Bevy game ran at 22 to 25 fps in a window (terra-cube/docs/research/2026-12-01-browser-client.md:150).
- WebGPU's limit of 12 uniform buffers a stage turned off screen-space reflections and contact shadows (:146). Design for this limit from the start.
- Films come from `canvas.captureStream(60)` and `MediaRecorder`. Screenshots gave only 10 to 17 a second (:94).

### What works here (tested here, 2026-12-14)

Machine: WSL 2.3.24 with NAT networking, RTX 3080 Ti, Windows Chrome 159, Linux Chrome 159.

| Browser | Result |
|---|---|
| Linux Chrome, `--headless=new` | `navigator.gpu` exists, but the adapter is **null** |
| The same with `--enable-unsafe-webgpu` | null |
| The same with `--enable-features=Vulkan --use-angle=vulkan --ignore-gpu-blocklist` too | **SwiftShader**, on the CPU, `isFallbackAdapter: true`. My test page then failed to draw |
| **Windows Chrome, `--headless=new`, no WebGPU flag** | **nvidia / ampere**, `isFallbackAdapter: false`. `timestamp-query` works. 16,384 px textures, 2 GiB buffers |
| Windows Chrome with one-shot `--screenshot` | Takes the picture before WebGPU work has finished. Do not use it |

**Measured a second time, by the coordinating agent, on the same day:** headless Windows Chrome 159 (`/mnt/c/Program Files/Google/Chrome/Application/chrome.exe --headless=new`, with a throwaway `--user-data-dir` under the Windows temp folder), started from WSL and loading a page from a WSL server on localhost, gets hardware WebGPU on the RTX 3080 Ti. Headless Linux Chrome with `--enable-unsafe-webgpu --enable-features=Vulkan --use-angle=vulkan` gets only SwiftShader, which is software. Both agree with the table.

**The recipe.** No admin rights are needed. I ran it from start to finish: 10.2 s in all, and nothing was left behind.

`relay.mjs` carries the DevTools port from Windows into WSL:

```js
// node relay.mjs <wslPort> <windowsPort>: one powershell.exe per connection
import net from 'node:net'; import { spawn } from 'node:child_process';
const [lport, rport] = process.argv.slice(2).map(Number);
const ps = `$c=New-Object Net.Sockets.TcpClient('127.0.0.1',${rport});$c.NoDelay=$true;$n=$c.GetStream();
$i=[Console]::OpenStandardInput();$o=[Console]::OpenStandardOutput();$t=$i.CopyToAsync($n);
$b=New-Object byte[] 65536;while(($r=$n.Read($b,0,$b.Length)) -gt 0){$o.Write($b,0,$r);$o.Flush()}`;
const enc = Buffer.from(ps, 'utf16le').toString('base64');
net.createServer(s => {
  const p = spawn('/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe',
    ['-NoProfile', '-NonInteractive', '-EncodedCommand', enc], { cwd: '/mnt/c', stdio: ['pipe', 'pipe', 'ignore'] });
  s.pipe(p.stdin); p.stdout.pipe(s);
  const end = () => { s.destroy(); p.kill(); };
  s.on('close', end); s.on('error', end); p.on('exit', end); p.stdin.on('error', () => {});
}).listen(lport, '127.0.0.1');
```

`close.mjs` asks this Chrome, and no other, to quit:

```js
const v = await (await fetch(`http://127.0.0.1:${process.argv[2]}/json/version`)).json();
const ws = new WebSocket(v.webSocketDebuggerUrl);
ws.onopen = () => ws.send('{"id":1,"method":"Browser.close"}');
ws.onclose = () => process.exit(0);
setTimeout(() => process.exit(1), 5000);
```

The run:

```bash
#!/bin/bash
NODE=$(node -p process.execPath)     # the real binary; killing a version manager's shim leaves its child alive
CH="/mnt/c/Program Files/Google/Chrome/Application/chrome.exe"
WT=$(cd /mnt/c && /mnt/c/Windows/System32/cmd.exe /c 'echo %TEMP%' 2>/dev/null | tr -d '\r')
python3 -m http.server 8792 --bind 127.0.0.1 >/dev/null 2>&1 & WEB=$!     # or the dev server
(cd /mnt/c && exec "$CH" --headless=new --no-first-run --no-default-browser-check \
  "--user-data-dir=$WT\\dasengine-chrome" --remote-debugging-port=9333 --window-size=1280,720 \
  --enable-webgpu-developer-features about:blank) >chrome.log 2>&1 &
"$NODE" relay.mjs 9222 9333 & RELAY=$!
for i in $(seq 40); do curl -sf -m 5 http://127.0.0.1:9222/json/version >/dev/null && break; sleep .5; done
AB="--session dasengine"
agent-browser $AB connect 9222
agent-browser $AB open http://localhost:8792/          # localhost is a secure context, so WebGPU is on
agent-browser $AB wait 'body[data-ready="1"]'          # the page sets this after its first finished frame
agent-browser $AB eval '(async()=>{const a=await navigator.gpu.requestAdapter();return [a.info.vendor,a.info.isFallbackAdapter]})()'
agent-browser $AB screenshot "$PWD/shot.png"
agent-browser $AB close                                # disconnects only; Chrome stays up
"$NODE" close.mjs 9222
kill $RELAY $WEB; sleep 1
rm -rf "$(wslpath -u "$WT")/dasengine-chrome"
```

Use bash. In zsh, `$AB` is not split into words.

**Flags for measuring:**

| Flag | Effect (tested here) |
|---|---|
| none | `requestAnimationFrame` at 16.7 ms. GPU timestamps move in steps of 0.0655 ms |
| `--enable-webgpu-developer-features` | Timestamps to about 0.001 ms. The adapter gives its full name |
| also `--disable-gpu-vsync --disable-frame-rate-limit` | Frame rate not capped: median 0.3 ms on a trivial page |

**Speeds:** a DevTools call through the relay takes about 1.2 ms, and a 1280x720 screenshot about 106 ms.

**Rules:**

- Always check `vendor` and `isFallbackAdapter === false` before you believe a frame time. Fail the run otherwise.
- Give each agent its own web port, two DevTools ports, a profile folder and a session name.
- Keep one Chrome warm for many stills. Bench alone.
- Never kill Chrome by name. The person's own browser has the same name.

**Not tested:** a visible Windows Chrome window, Playwright through the relay, WSL mirrored networking (which may remove the need for the relay), several Chromes at once, long captures.

## 9. Twenty needs, ranked

These are needs, not features. The solution is left open for the outside research. The order is my judgement: measured hours and tokens first, then how often the problem came back, then problems with no measured cost. Costs are from their setup and some overlap.

| # | An agent needs to... | The problem | What it cost them |
|---|---|---|---|
| 1 | **See the result of a change at once** | Each look meant a build, a cold start and a render | 134.7 of 217 agent-hours waiting on GPU runs; starts of 5.5 to 30 s; 16 render calls a commit |
| 2 | **Look and measure while other agents do the same** | One card, one queue, one game copy | Up to about 90 h of queueing in 48 h, with the GPU 27% busy; three lock designs |
| 3 | **Understand a system without reading its source** | Nothing else answered "how does this work, and where?" | 41% of the token bill before the first edit; 104k tokens of source, docs and search a job |
| 4 | **Tell whether a picture is good, and whether it got better** | Agents are weak visual judges, and had no agreed target | 26 of 39 reviews with no gain; about 1.6 agent-hours a round |
| 5 | **Fix a visual rule once, for every scene** | Each scene carried its own constants | Colour in about 35 of 60 reviews, framing in 30, far detail in 28, fire in 21 |
| 6 | **Finish, or stop, before the context fills** | No clear end, no sign of a plateau, lost work at hand-off | 30 workers landed nothing: 59.6 h. Castle film: 14 reviews from 4 to 7 |
| 7 | **Believe a pass** | Checks measured nothing, the wrong thing, or only listed cases. Failed shaders still passed | Slide rows of zeros; 31,710 faults with no gate; films with no clouds |
| 8 | **Know whether a failure is mine** | Main was red, and proof needed a second checkout | 4.7 h for 42 failures, none from the change; 46 of 118 red |
| 9 | **Know when a run has ended, hung or died** | No dependable notice; loops waited on themselves | 21.3 h in 18 dead waits; 815 polling loops; a good film killed |
| 10 | **Check what the player gets, not a step on the way** | Measures read clips and parts, not the final frame | 50 to 155 rows passing with plain faults on screen |
| 11 | **Judge motion** | Stills hide it, numbers disagree with the eye, films are slow | A procedural gait thrown away; films of 20 to 75 minutes read late |
| 12 | **Get the same result twice, on a busy machine too** | Late background work changed the game | Checks passing 1 in 3; eight false failures from one clock change |
| 13 | **Land work safely beside others** | Long checks, lost races, silent undo | 13 h in one day; five commits undone; four sessions beaten to the push |
| 14 | **Find what caused a wrong state, and try a fix in place** | No cause given; each value tried needed a rebuild | The same diagnosis repeated; one cross-build and restart a value |
| 15 | **Get a short answer that says what to do next** | Tools printed everything, errors did not name the fix | 2,457 lines for a pass, on about 650 commits in four days |
| 16 | **Believe a performance number, and know its cause** | Load moved the numbers, and agents guessed | Three wrong guesses in a row; an innocent commit blamed; no usable numbers at load 35 to 60 |
| 17 | **Work alone in a private copy that costs little** | Shared ports, folders, memory and disk | 5 to 7 minute first builds; a disk at 90%; WSL killed twice in a day; one session stopping another's game |
| 18 | **Get size, axes and position right the first time** | Nothing checked them, and the API let mistakes through | Tools at the wrong scale until the developer saw them; frames upside down in one direction |
| 19 | **Rely on facts that are current** | Prose went stale, and memory held old APIs | A 120,000-token table read each session; pages wrong in two days; 27 of 155 notes from memory |
| 20 | **Get a person's judgement at the right moment, and keep it** | Needless questions, missed answers, design settled by agents | Waits of up to hours, five in one session; design overreach in every goals review |

**What the evidence cannot tell us:**

- How fast the loop could be with a different engine, language or browser runtime.
- Whether fewer tools and fewer documents would do as well.
- Whether a command line, MCP, or a code API suits agents best. They did not test this.
- How much of the visual judgement a model could do with a good target.
- Whether many agents at once was the right setup at all. More agents also meant more queueing, more conflicts and more load.
