# Agent tooling for a 3D game engine: research and recommended design

All links were read on 2026-12-14. `engine` is a placeholder for the command name.

## How to read this

Each claim has a link. A tag says how strong the evidence is.

| Tag | Meaning |
|---|---|
| [M] | Measured. A paper or a vendor published numbers. |
| [D] | Documented. The vendor's own docs say so. No measurement. |
| [U] | User report. One person or a forum thread. |
| [S] | Seen only in a search summary. I did not open the page. Treat as unverified. |
| [L] | I tested it locally for this report. |
| [J] | My judgement. No direct evidence. |

Terms used throughout:

- **Agent**: a language model that works in a loop, calls tools and reads the results. Claude Code and Codex are agents.
- **MCP** (Model Context Protocol): a standard way to offer tools to an agent.
- **CLI**: a command-line program. An agent runs it through a shell.
- **Token**: the unit of text a model reads. About four characters of English. Images also cost tokens.
- **VLM**: a vision-language model, that is, a model that reads pictures.
- **Ablation**: an experiment that removes one part to see how much that part mattered.

**Limits of this research.** The shared web-search budget ran out part-way. After that I read known primary pages directly. Section K lists what is thin or missing. Most page reads went through a summarising tool. I checked the most important numbers against the raw paper text. Those papers are VibeGame, SpaceMCP, 3DAxisPrompt, GameDevBench, WorldCoder-Bench, VULCAN, SkillsBench, GBQA, TITAN, SceneActBench (multi-view result) and the AGENTS.md study.

---

## 1. The short answer

1. **Give the agent the truth as text, and let it ask questions.** In one controlled test, a model that could *ask* for measurements gained 16.0 points. The same model given all the facts as a text dump gained 5.9 ([SpaceMCP](https://arxiv.org/abs/2611.15680), VSI-Bench) [M].
2. **Make the running game controllable.** Pause, step, seed, rewind. Removing an agent-ready engine cost 10.3 points. Removing the reviewer agents cost 4.6 ([VibeGame](https://arxiv.org/abs/2610.33106)) [M].
3. **Never report success without reading the result back.** False success is the most repeated complaint about today's engine tools (section A3).
4. **Pictures are for looks. State is for correctness.** Judging 3D web scenes from screenshots had about zero correlation with whether they worked ([WorldCoder-Bench](https://arxiv.org/abs/2606.01869)) [M].
5. **The engine must take its own pictures.** Browser screenshots of a WebGPU canvas fail in headless Chrome on Linux. I confirmed this locally (section D3) [L].
6. **Keep the tool list under 20 and the instructions short.** Exhaustive skills gained 0.7 points. Standard ones gained 21.5 ([SkillsBench](https://arxiv.org/abs/2602.12670)) [M].
7. **A playtest agent finds bugs. It must not approve work.** The best model found 48% of known bugs ([GBQA](https://arxiv.org/abs/2604.02648)) [M].
8. **Spend on what lasts.** Prompt scaffolding helps weak models most, and that help is shrinking. Truth, control, speed and review stay useful [J, based on section B4].

---

## A. Prior art: agents driving engines and 3D tools

### A1. What exists now

| Product | What it offers agents | Status and limits |
|---|---|---|
| Unity MCP (official) | Scene hierarchy, objects, scripts, console, build settings, custom C# tools ([Unity](https://unity.com/blog/unity-ai-mcp-how-to-get-started)) [D] | Open beta since 2026-05-11. Needs Unity 6. New clients need approval in the editor. Unity's explainer describes reading hierarchy and console, and does not discuss visual feedback ([Unity](https://unity.com/en/blog/mcp-servers-game-development)) [D] |
| Unreal MCP (official) | Many toolsets: actors, Blueprints, materials, profiling, input, automation tests. Four meta-tools (`list_toolsets`, `describe_toolsets`, `describe_tools`, `call_tool`) hide the rest ([Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor)) [D] | Experimental. No login. Runs one call at a time on the game thread. A new C++ tool needs an editor restart [D] |
| Roblox Studio MCP (built in) | 33 tools: code edit, scene search, run code, play, walk to a target, keyboard, mouse, screenshot, video, asset generation, playtest subagent ([Roblox](https://create.roblox.com/docs/en-us/studio/mcp.md)) [D] | The most complete loop I found. Says stills are the default because video costs more [D] |
| Godot (community) | [godot-mcp](https://github.com/satelliteoflove/godot-mcp): freeze, step, step-until, state as JSON, mesh checks. [godot-mcp-runtime](https://raw.githubusercontent.com/Erodenn/godot-mcp-runtime/main/README.md): blank-frame check, input that reports what it hit [D] | No official server found. Many competing projects |
| Bevy | [bevy_brp_mcp](https://docs.rs/bevy_brp_mcp): launch, query, change, watch, screenshot one entity, type guide [D] | Community. In Bevy 0.20 live method discovery returns names only, with no schemas [D] |
| Blender | Official server with 26 tools, six of them headless. Community server with 36 ([comparison by a competitor](https://www.strayspark.studio/blog/official-blender-mcp-server-comparison-2026)) [U] | Both run model-written Python. The article cites four 2026 security advisories for the community one [U] |
| PlayCanvas | Editor MCP with viewport capture, runtime state, input, version control. Its definitions total about 43,000 tokens. Tool search cuts the start cost to about 1,000 ([README](https://cdn.jsdelivr.net/gh/playcanvas/editor-mcp-server@main/README.md)) [D]. Also [14 skills](https://developer.playcanvas.com/user-manual/getting-started/use-playcanvas-skills/), including `verify-pixels` and `inspect-runtime` [D] | One editor at a time |
| Babylon.js | [Inspector CLI](https://forum.babylonjs.com/t/inspector-cli-for-ai-agents/63243) for agents, plus [MCP servers](https://forum.babylonjs.com/t/babylon-js-mcp-servers-are-out/63591) for its asset editors [D] | Experimental. The announcement said there were no docs yet |

Adoption is real. Roblox says 44% of its top 1,000 creators used its Assistant or outside AI tools over MCP between 6 March and 7 April 2026 ([Roblox](https://about.roblox.com/newsroom/2026/04/roblox-studio-going-agentic)) [M, vendor].

### A2. Engines built for agents

| Engine | Idea | Evidence |
|---|---|---|
| [VibeGame](https://arxiv.org/abs/2610.33106) (2D, on Phaser) | Three rules. The project is plain text. The running game can be paused and stepped by code. The engine source ships inside the project. | The only one I found with an ablation. 2D only. The authors say 3D is not validated [M] |
| [Arcane](https://docs.rs/arcane-engine) (2D, Rust core, TypeScript logic) | Game logic runs with no window. Ten MCP tools. Tests, replay and property tests built in. | Docs only [D] |
| [ThreeDog.js](https://discourse.threejs.org/t/threedog-js-an-open-source-three-js-game-engine-built-for-ai-coding-agents/96718) (3D, Three.js) | Shared systems so agents stop rebuilding weather, saves and physics. CLI and MCP. | Posted November 2026. Early. No numbers [D] |
| [nAIVE](https://app.cinevva.com/signals/2026-03-24-ai-native-engines-are-shipping) (Rust, WebGPU) | YAML scenes, MCP commands, headless rendering. | Described by a competitor. Unverified [U] |

The closest rival in shape is Arcane, but it is 2D. I found no 3D browser engine with published agent results.

### A3. What users say works and fails

**Works**

- Greyboxing, meaning rough block-out levels. One prompt made a hallway and six rooms in about five minutes in Unreal ([Puget Systems](https://www.pugetsystems.com/?p=48127)) [U].
- Small wiring jobs on existing structures, such as lights that switch on when a player enters [U, same source].
- Prototyping with throwaway assets ([Roblox forum](https://devforum.roblox.com/t/assistant-updates-mesh-generation-new-mcp-server-tools-screenshot-tool-and-more/4527258)) [U].

**Fails**

| Failure | Evidence |
|---|---|
| **False success.** The tool says done. Nothing changed. | Unreal: of 1,477 calls, one returned a formal error. Most failures came back as OK with error text inside ([Epic forum, June 2026](https://forums.unrealengine.com/t/unreal-mcp-codex-issue-analysis-report/2730883)) [U]. Unity: [#68](https://github.com/CoderGamester/mcp-unity/issues/68), [#334](https://github.com/IvanMurzak/Unity-MCP/issues/334). Godot: [#102](https://github.com/Coding-Solo/godot-mcp/issues/102). |
| **No ready signal.** The server answers before its tools are loaded. | Same Epic forum report [U] |
| **Connection trouble.** | It dominates the most-commented issues of [blender-mcp](https://github.com/ahujasid/blender-mcp/issues) [U] |
| **Hidden workarounds.** Asked for a procedural city, the agent placed meshes by hand and admitted it later. | [Puget Systems](https://www.pugetsystems.com/?p=48127) [U] |
| **Slow loops.** Replies took 5 to 10 minutes. | Same source [U] |
| **Playing through the interface.** The playtester could not use a menu, could not walk and teleported itself. | [Roblox forum](https://devforum.roblox.com/t/studio-beta-studio-assistant-mcp-playtest-agent/4566767) [U] |
| **Seeing a symptom but not the cause.** A reversed mesh cost an agent 37 minutes. Every health signal looked normal. | [Beckett author](https://forum.godotengine.org/t/beckett-zero-sidecar-mcp-server-for-godot-4-2-the-ai-sees-and-optionally-playtests-your-game/141177/1) [U] |
| **Exact placement.** It takes several rounds of correction in Blender. | [MindStudio](https://www.mindstudio.ai/blog/claude-blender-mcp-real-world-performance), which does not say it tested this itself [U] |

### A4. What is missing everywhere

No single product I read has all of these [J, from the table above]:

1. Every write read back and checked.
2. Relations and measurements as first-class questions ("does it fit?", "can the player reach it?").
3. Full control of time, with rewind and repeatable runs.
4. Text, picture and replay that share the same entity names and the same moment.
5. A review page made from the proof.
6. An error that names the exact fix.

### A5. World models are not a replacement

A world model is a neural network that draws the next frame instead of running game code. DeepMind says Genie 3 supports a few minutes of continuous interaction ([DeepMind](https://deepmind.google/blog/genie-3-a-new-frontier-for-world-models/)) [S]. Genie 4 came out as a limited preview on 27 October 2026. Google says objects can drift, and that spatial accuracy, readable text and long-term consistency are weak ([TechTarget](https://www.techtarget.com/news/google-genie-4-brings-world-models-closer-to-robot-and-ai-testing/873464/)) [U]. I found no export to an engine. Use world models for concept mood, not for shipped rules or multiplayer state [J].

---

## B. Research: how good are agents at this?

### B1. Building games

| Benchmark | What it tests | Result |
|---|---|---|
| [GameDevBench](https://arxiv.org/abs/2602.11103) v2 | 333 Godot tasks with fixed checks | Best agent and method: 53.8%. Gameplay 51.4%, 3D graphics and animation 38.4%, 2D graphics 33.0%, interface 32.0% [M] |
| [GameCraft-Bench](https://arxiv.org/html/2606.17861) | 140 whole games in Godot, judged from replayed input | Best score 41.5 of 100 (Opus 4.7). Mechanics scored higher than depth or art [M] |
| [WorldCoder-Bench](https://arxiv.org/abs/2606.01869) | 2,026 Three.js worlds, checked by reading runtime state | No model met more than 30% of the checks. Visible parts exist 41–67% of the time. Actions work correctly 16–26% of the time [M] |
| [SceneActBench](https://arxiv.org/html/2607.22393) | Acting on 3D scenes in Blender | Best overall about 50 of 100 [M] |
| [Puget, Unreal](https://www.pugetsystems.com/?p=48127) | One hands-on test | Good at simple changes, poor at new systems [U] |

These papers tested models from roughly GPT-5.4 and Opus 4.x. Newer models exist. Expect higher scores today, but the *shape* of the weakness is what matters: **rules are easier than looks, and looks are easier than correct behaviour over time**.

In WorldCoder-Bench, two causes made up 83.6% of the analysed failures. One was a drifting state format (42.8%). The other was a broken chain from input to result (40.8%) [M]. **An engine can remove both.** It should own the state format and the input-to-action path.

### B2. Playing and testing games

| Work | Finding |
|---|---|
| [VideoGameBench](https://arxiv.org/html/2505.18134v2) | Best score 1.6% when the game pauses to let the model think. Real time was worse, because the state had moved on before the model answered [M] |
| [BALROG](https://arxiv.org/abs/2411.13543) | Several models did worse with a picture added than with text alone [S, from the abstract] |
| [GBQA](https://arxiv.org/abs/2604.02648) | 30 games, 124 known bugs, text interface. Best model found 48.39% with 500 steps. With 50 steps it found 25% [M] |
| [TITAN](https://arxiv.org/abs/2509.22170) | Testing two commercial online games. 95% of tasks done, humans 100%. Turning raw state into short plain facts mattered most for task success: 96% with it, 72% without. False alarm rate 30% [M] |
| [Roblox playtest agent](https://devforum.roblox.com/t/studio-beta-studio-assistant-mcp-playtest-agent/4566767) | Limited to 50 turns. Roblox warns it can report Pass when a person would see a problem, and that fast-reaction tests may fail [D] |
| [SIMA 2](https://arxiv.org/abs/2512.04797) | Plays many 3D games. DeepMind lists precise control, long tasks and memory as open problems [S] |
| [Voyager](https://voyager.minedojo.org/) | Used code as its actions, a library of saved skills and a self-check step [D]. I could not read the ablation numbers |

### B3. Seeing

- Best results on game quality checks: spotting a glitch in one picture 82.8%, in video 78.1%. Comparing two pictures for a regression 45.2%. Models invent clipping bugs that are not there ([VideoGameQA-Bench](https://arxiv.org/html/2505.15952v2), 2025 models) [M].
- Relative camera pose: GPT-5 scored 0.64, humans 0.92, classic geometry code 0.97. Roll was worst, at 0.47 ([VRRPI-Bench](https://arxiv.org/abs/2601.22228)) [S].
- Rotating an object to match a silhouette: GPT-5.6-Sol 17%, humans 100% ([RoTA-Bench](https://arxiv.org/abs/2610.17665)) [M].
- Claude's own docs say coordinates are approximate and that counts of many small objects may be wrong ([Anthropic](https://platform.claude.com/docs/en/build-with-claude/vision)) [D].
- Performance work: leading agents solved under 5% of software speed-up tasks. Finding the bottleneck was a main failure ([GSO](https://arxiv.org/abs/2505.23671), 2025) [M].

**Conclusion:** never ask a model to read an angle, a distance or a count from a picture if the engine knows the number.

### B4. What measurably helps

| Technique | Effect | Source |
|---|---|---|
| **Tools that answer spatial questions** | +16.0, +14.9 and +15.3 points on three benchmarks | [SpaceMCP](https://arxiv.org/abs/2611.15680) [M] |
| Full facts dumped as text | +5.9, +7.1, +13.2 | Same [M] |
| Bare object positions dumped as text | +6.1, **−19.5**, +1.5 | Same [M] |
| **Placement by relations with a solver and probes** | Collision score 0.000 against 0.459 for Blender-MCP. Floating 0.000 against 0.774. Removing the solver and visual probes gave 0.495 and 0.711 | [VULCAN](https://arxiv.org/abs/2512.22351) [M] |
| **Agent-ready engine** | Removing it cost 10.33 points with a weaker model. Adding it to a frontier model gave +2.69 | [VibeGame](https://arxiv.org/abs/2610.33106) [M] |
| **Separate reviewer roles** | Removing them cost 4.63 points | Same [M] |
| Screenshot plus video feedback | GPT-5.4 rose from 41.1% to 52.0%. Cost rose up to 3.3 times. Gemini 3 Flash dropped slightly | [GameDevBench](https://arxiv.org/abs/2602.11103) [M] |
| Audio-visual recordings as feedback | No significant effect in a small 2025 test | [AVR-Agent](https://arxiv.org/html/2508.00632v1) [M] |
| Seeing the scene after each action | Chosen by 65% of raters, against 27% without | [SceneAssistant](https://arxiv.org/html/2603.12238v1) [M] |
| **Axis with ticks and labels, coloured outlines, object marks** | Position error 0.391 with marks only, 0.262 with axis, marks and coloured outlines. Red boxes gave a worse centre position than no box | [3DAxisPrompt](https://arxiv.org/abs/2503.13185), GPT-4o [M] |
| Depth pictures | Did not help the model place things | Same [M] |
| **Several views** | Eight views were 41% better than one. In another test, more views helped 9 of 11 setups | [3DAxisPrompt](https://arxiv.org/abs/2503.13185), [SceneActBench](https://arxiv.org/html/2607.22393) [M] |
| **Frame numbers drawn on video frames** | GPT-4o gained 2.2 and 9.9 points at finding a moment. Red, bottom-right worked best overall | [NumPro](https://arxiv.org/html/2411.10332) [M] |
| Short, human-written skills | +16.6 points on average. Agent-written skills lost 8 to 11.5 | [SkillsBench](https://arxiv.org/abs/2602.12670) [M] |

**An important trend.** Help shrinks as models improve. The VibeGame engine alone gave a frontier model only +2.69. On Next.js, the top seven models now reach 100% within four tries, with or without the docs pointer, while mid-range models gain up to 18 points ([Next.js evals](https://nextjs.org/evals/agents-md)) [M]. But full-application tasks are still hard: the best model passes 42% first time ([Next.js evals](https://nextjs.org/evals.md)) [M].

---

## C. Tool design for agents

### C1. Published guidance that applies here

| Rule | Source |
|---|---|
| Build a few tools for whole jobs, not one per API call | [Anthropic](https://www.anthropic.com/engineering/writing-tools-for-agents) [D] |
| Keep fewer than 20 tools at the start of a turn. Claude Code itself has about 20 | [OpenAI](https://developers.openai.com/api/docs/guides/function-calling), [Claude Code team](https://claude.dev/blog/seeing-like-an-agent/) [D] |
| Offer short and detailed output. One example fell from 206 to 72 tokens | [Anthropic](https://www.anthropic.com/engineering/writing-tools-for-agents) [M] |
| Use names or short ids, not long random ids. It improved precision | Same [D] |
| Errors must say how to fix the input | Same [D] |
| Put the fix inside the lint message, so it lands in the agent's context | [OpenAI](https://openai.com/index/harness-engineering/) [D] |
| Make wrong states impossible to express | [OpenAI](https://developers.openai.com/api/docs/guides/function-calling) [D] |
| Add one to five examples per tool. Accuracy on complex inputs rose from 72% to 90% | [Anthropic](https://www.anthropic.com/engineering/advanced-tool-use) [M] |
| Let an agent test and rewrite tool descriptions. Task time fell 40% | [Anthropic](https://www.anthropic.com/engineering/multi-agent-research-system) [M] |
| Load detail only when needed. Recall drops as context fills | [Anthropic](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents) [D] |

Claude Code caps one MCP result at 25,000 tokens by default. It moves text results longer than 50,000 characters to a file ([docs](https://code.claude.com/docs/en/mcp)) [D].

### C2. MCP, CLI or code?

The evidence is mixed. Do not trust simple claims.

| Test | Result |
|---|---|
| [Scale Labs](https://labs.scale.com/blog/mcp-vs-cli), July 2026, 50 long tasks | With the newest models, success was about equal. Opus 4.8 in Claude Code: MCP $2.84 and CLI $3.52 per run. GPT-5.5: MCP $3.51 and CLI $2.11. The CLI took 2 to 2.6 times more turns. **Offering both did not help: models did not choose well** [M] |
| [Anthropic, code execution](https://www.anthropic.com/engineering/code-execution-with-mcp) | One example fell from 150,000 to 2,000 tokens when the agent wrote code that filtered data first [M, one example] |
| [Anthropic, tool search](https://www.anthropic.com/engineering/advanced-tool-use) | 85% fewer definition tokens. Opus 4.5 tool accuracy rose from 79.5% to 88.1% [M] |
| [GitHub](https://github.github.com/gh-aw/blog/2026-09-01-why-playwright-cli-replaces-playwright-mcp/) | Replaced Playwright MCP with the CLI for smaller context and a smaller attack surface. No numbers [D] |
| Playwright "114,000 against 27,000 tokens" | Widely repeated. Other testers got different results [S]. Do not rely on it |

**Recommendation [J]:** build one internal command registry. Generate the CLI, the MCP tools, the JSON schemas and the docs from it. Ship the CLI as the default. People, CI and every agent can use it. Add `engine do`, which runs many steps in one call, to remove the extra turns. Offer MCP as a switch, never both at once in a project. Then test CLI against MCP on our own tasks, because in Claude Code the numbers above slightly favour MCP.

### C3. The snapshot pattern from browser agents

Playwright gives agents a text tree of the page, not a picture. Each item has a short reference, such as `e10`. The agent then says "click e10" ([Playwright](https://playwright.dev/mcp/snapshots)) [D]. A stale reference fails and asks for a new snapshot. Options limit depth, add boxes or save to a file. The CLI version writes the snapshot to disk and prints only the path ([Playwright](https://playwright.dev/agent-cli/introduction)) [D].

What a 3D scene must change [J]:

| Web page | 3D scene |
|---|---|
| Tree of elements | Nearby entities, sorted by what matters to the question |
| Reference valid until the page changes | Permanent id from the scene file, such as `door_7` |
| Reading order | Distance and clock direction from a viewpoint |
| Visible or not | In view, hidden (and by what), or behind |
| Click or type | The actions the entity offers: open, pick up |
| One moment | A numbered tick, so text, picture and replay match |

One community author reports that re-reading an unchanged screen fell from about 1,000 tokens to 44 with a "what changed" reply ([Beckett](https://forum.godotengine.org/t/beckett-zero-sidecar-mcp-server-for-godot-4-2-the-ai-sees-and-optionally-playtests-your-game/141177/1)) [U].

### C4. AGENTS.md, skills, hooks, subagents

**AGENTS.md** is a file of project instructions that agents load at the start.

- General context files gave no significant gain and raised cost by over 20%. Human-written files did better than generated ones. Overviews did not help agents find files faster. But agents did use tools that the file named ([study](https://arxiv.org/html/2602.11988)) [M].
- For an API that models have *not* seen, a small index works. Vercel's 8 KB index passed 100% of tests, against 53% with no docs. A skill was ignored in 56% of cases ([Vercel](https://vercel.com/blog/agents-md-outperforms-skills-in-our-agent-evals)) [M].
- OpenAI's team keeps the file near 100 lines, as a map to a `docs/` folder ([OpenAI](https://openai.com/index/harness-engineering/)) [D]. Claude's docs suggest staying under 200 lines ([docs](https://code.claude.com/docs/en/best-practices)) [D]. Codex stops loading at 32 KiB in total ([docs](https://learn.chatgpt.com/docs/agent-configuration/agents-md)) [D].

**These two findings fit together.** Do not describe the project. Do point to facts the model cannot know. A new engine is exactly that case.

**Agent Skills** are folders with a `SKILL.md` file. The name and description (about 100 tokens) load at the start. The body loads on use. Keep it under 5,000 tokens and 500 lines ([specification](https://agentskills.io/specification)) [D]. Two or three skills per task worked best. Four or more gave about half the gain ([SkillsBench](https://arxiv.org/html/2602.12670)) [M].

**Hooks** are scripts the agent program always runs. Instructions are only advice. A `Stop` hook that exits with code 2 sends Claude back to work, and it gives way after eight blocks in a row ([docs](https://code.claude.com/docs/en/best-practices)) [D].

**Subagents** are helper agents with their own context. They return a short summary, often 1,000 to 2,000 tokens ([Anthropic](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents)) [D]. Systems with many agents used about 15 times the tokens of a chat, and Anthropic called most coding a poor fit ([Anthropic](https://www.anthropic.com/engineering/multi-agent-research-system)) [M]. Use them for review and search first.

### C5. Long-running work

- Keep a feature list as JSON. Every item starts as failing. Agents may only change the pass mark. Work on one feature at a time. Start every session with a smoke test ([Anthropic](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents)) [D].
- Split the builder from the judge. A solo run made a game maker for $9 in 20 minutes, but the game did not respond to input. A planner, builder and evaluator took 6 hours and $200, and the game was playable. The evaluator needed tuning, because at first it excused real bugs ([Anthropic](https://www.anthropic.com/engineering/harness-design-long-running-apps)) [M, one example].
- A 25-hour Codex run used four files: spec, plan, runbook and status log. It ran checks at every milestone ([OpenAI](https://developers.openai.com/blog/run-long-horizon-tasks-with-codex)) [D].

---

## D. Verification loops

### D1. Repeatable simulation

**Deterministic** means the same inputs always give the same result.

- Riot uses recorded inputs to rebuild a League of Legends match. Reaching minute 40 often takes under three minutes ([Riot](https://www.riotgames.com/en/news/determinism-league-legends-introduction)) [D].
- The Rapier physics library is repeatable across machines only when four things hold. The setup and insertion order match. The `enhanced-determinism` feature is on, without `simd8`. The machine follows the IEEE float standard, which includes WebAssembly. Functions such as sine come from its maths library ([Rapier](https://rapier.rs/docs/user_guides/rust/determinism/)) [D].

**Design [J]:** a fixed tick. One seeded random source per system. No wall clock in game code. Inputs are recorded with tick numbers. The server hashes world state every second. A replay file holds the build id, seed, starting scene, inputs and hashes. The first differing hash gives the first bad tick.

### D2. Why this matters more for agents

Models are slow. The game must wait. OpenAI's web-game skill requires two hooks: one that returns game state as text, and one that advances time by a set amount ([skill, mirror copy](https://cdn.jsdelivr.net/npm/claude-code-skills@0.5.0/data/skills/develop-web-game/SKILL.md)) [D]. Arcane, godot-mcp and VibeGame reached the same design separately. This is the strongest agreement in the field.

### D3. Rendering in CI, and a local test

**WebGPU** is the modern browser graphics API. **Headless** means a browser with no window. **SwiftShader** and **lavapipe** are software renderers that need no graphics card.

- agent-browser's docs say WebGPU renders in headless Linux, but screenshots of the canvas come out black, and no known flag fixes it ([docs](https://agent-browser.dev/webgpu)) [D].
- **I tested this [L].** Chrome 149.0.7827.22 and Chrome 159.0.8154.58, headless, Linux under WSL2, SwiftShader. The page drew solid red.

| Capture method | Result |
|---|---|
| Draw to a texture and copy it to a buffer | Correct red (255, 0, 0, 255) |
| Browser page screenshot | Canvas missing. Only the page background showed |
| Copy the canvas to a 2D canvas | Empty (0, 0, 0, 0) |

One machine and one software renderer. I did not test a visible window or a real graphics card.

- Three.js runs its picture tests with lavapipe and a visible window in CI. It fixes random numbers, splits the work into five jobs and allows under 0.1% of pixels to differ. It still keeps a list of skipped WebGPU examples for black screens, timing and renderer differences ([source](https://raw.githubusercontent.com/mrdoob/three.js/dev/test/e2e/puppeteer.js)) [D].

**Design:** `engine shot` draws to a texture and reads it back. It never uses the browser's screenshot. A small set of real browser tests in a visible window covers the last step to the screen.

### D4. Golden pictures

A **golden picture** is an approved image that new output is compared with.

- **FLIP** is NVIDIA's measure of visible difference between rendered images. It is BSD-licensed ([repo](https://github.com/NVlabs/flip)) [D]. wgpu, the Rust graphics library, uses it. Its notes say every test needs its own limit, and that 0.01 to 0.1 is a good start ([source](https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/tests/src/image.rs)) [D].
- Chrome allows several approved images per test and warns that loose matching can hide real failures ([docs](https://chromium.googlesource.com/chromium/src/+/0d234deefb158366fbfc524baf6774d1765a133d/docs/gpu/gpu_pixel_testing_with_gold.md)) [D].
- I found no published flakiness rates across graphics cards.

**Design [J]:** the pass/fail gate runs on one pinned software renderer. Real cards run nightly and only warn. A changed picture does not fail as "wrong". It goes to the human page as "changed: yes or no?". Keep few golden pictures. Prefer state checks.

### D5. Scenario tests

A **scenario** is a short scripted play session with checks.

```
scenario "brass key opens the north door"
  scene hall, seed 7
  player pick_up key_2        within 5 s
  player walk_to door_7       within 8 s
  player open door_7
  expect door_7 is open       within 1 s
  expect player can reach room_2
  expect no errors, no entity below floor
```

Actions are words, not key presses. The engine finds the path. This keeps the test about game rules. A smaller second set must use real input, because Roblox users saw the menu and camera fail even when the logic worked (A3).

### D6. Bots, properties and speed limits

- **Property tests** check rules that must always hold: no entity under the floor, no locked player, health never negative. An agent writing property tests for Python packages made 984 reports. Of 50 checked, 56% were valid. Of the top-ranked, 86% were ([Anthropic](https://www.anthropic.com/research/property-based-testing)) [M]. Ranking matters.
- **Fuzzing bots** press random valid actions with fixed seeds. A failure saves a replay. The tool then shortens the replay to the fewest steps.
- **Speed limits as tests:** frame time, draw calls, memory, download size and server tick time. Report *which entity or system* spent it, because agents are poor at finding bottlenecks (B3).

### D7. Time travel

Replay's MCP server lets agents inspect a recorded browser session, evaluate expressions and set breakpoints after the fact ([docs](https://docs.replay.io/basics/replay-mcp/overview)) [D, no numbers]. With repeatable simulation, we get most of this cheaply: go to any tick, look, ask, and find when a value changed [J].

---

## E. Human oversight

### E1. What teams report

| Finding | Source |
|---|---|
| People accept 93% of permission prompts and stop reading them | [Anthropic](https://www.anthropic.com/engineering/claude-code-auto-mode) [M] |
| Experienced users approve less often but interrupt more: 9% of turns, against 5% for new users. Good oversight means being able to step in | [Anthropic](https://www.anthropic.com/research/measuring-agent-autonomy) [M] |
| Teams with high AI use merged 98% more pull requests. Review time rose 91% | [Faros](https://www.faros.ai/blog/ai-software-engineering), data to June 2025 [M, vendor] |
| Agents attach videos, screenshots and logs so reviewers can check quickly. Over 30% of Cursor's merged pull requests come from cloud agents | [Cursor](https://cursor.com/blog/agent-computer-use) [M, vendor] |
| Human review of pull requests is optional in one agent-only codebase. Before automatic clean-up, the team spent about 20% of its week fixing low-quality output | [OpenAI](https://openai.com/index/harness-engineering/) [D] |
| Twenty equal agents sharing a lock file had the output of two or three. Planners, workers and a judge worked | [Cursor](https://cursor.com/blog/scaling-agents) [D] |

**Conclusion:** human attention is the scarce part. Do not ask people to approve steps. Ask them to judge results.

### E2. Feedback on the running game

- Vercel lets people pin comments on a preview site, one per branch ([docs](https://vercel.com/docs/comments)) [D].
- Agentation turns a clicked web element and a note into structured text for an agent. The agent can reply and mark it fixed ([site](https://www.agentation.com/)) [D].
- Unreal 5.9 has viewport sketches that can be shared with agents ([release notes](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes)) [D, experimental].
- Claude Code *channels* can push an event into a running session. They are a research preview. The docs warn that an unprotected channel lets strangers put text in front of the agent ([docs](https://code.claude.com/docs/en/channels-reference)) [D].

**Design [J]:** a person presses one key in the running game and points at something. The comment saves the entity id, the tick, the camera, the replay file, a picture and the text. The agent reads it with `engine review`. It can jump to that exact moment. Do not depend on channels yet. Let agents poll.

---

## F. Asset creation by agents

### F1. Services and models

| Tool | Price or need | Licence point | Fit |
|---|---|---|---|
| [Tripo](https://developers.tripo3d.ai/) | Image to 3D $0.20–0.30. Rig $0.25. Retopology $0.10–0.40 [D] | Not checked | Its P2.0 model is sold as native quads for games |
| [Meshy](https://docs.meshy.ai/en/api/pricing) | 20 credits for a mesh, 30 with texture. API needs [Pro](https://www.meshy.ai/pricing) or higher [D] | Free plan: CC BY 4.0. Paid plans: customer owned [D] | One API for mesh, texture, rig and animation |
| [Rodin Gen-2.5](https://docs.hyper3d.ai/en/api-specification/rodin-gen2-5) | 0.5 credits base. 500 to 5 million faces. Quads up to 200,000 [D] | Not checked | Good control of face count |
| [TRELLIS.2](https://github.com/microsoft/TRELLIS.2) | Run it yourself: 24 GB graphics card, 3 to 60 s on an H100 [D] | MIT. But it uses nvdiffrast, whose [licence](https://raw.githubusercontent.com/NVlabs/nvdiffrast/main/LICENSE.txt) allows only non-commercial use [D] | Needs legal review first |
| [Hunyuan3D 2.1](https://github.com/Tencent-Hunyuan/Hunyuan3D-2.1) | Run it yourself: 29 GB for shape and texture [D] | **Licence excludes the EU, UK and South Korea, and that covers outputs too** ([licence](https://raw.githubusercontent.com/Tencent-Hunyuan/Hunyuan3D-2.1/main/LICENSE)) [D] | Do not use for a worldwide browser game |
| [HY-Motion 1.0](https://github.com/Tencent-Hunyuan/HY-Motion-1.0) | 24 to 26 GB. Human motion from text. No loops, no non-humans [D] | Same excluded regions ([licence](https://raw.githubusercontent.com/Tencent-Hunyuan/HY-Motion-1.0/master/License.txt)) [D] | Do not use |
| [Kimodo](https://github.com/nv-tlabs/kimodo) | About 17 GB, or under 3 GB with slower text encoding. Pose and path constraints [D] | Code Apache-2.0. Weights under separate NVIDIA licences [D] | Best motion candidate. Check the weights licence |
| [ElevenLabs sound](https://elevenlabs.io/docs/overview/capabilities/sound-effects) and [music](https://elevenlabs.io/docs/overview/capabilities/music) | Sound: 0.1 to 30 s, 40 credits per second when a length is set. Music: 3 s to 5 min [D] | Music docs list gaming as allowed. Sound docs do not cover licensing [D] | Good default |

### F2. Quality: what is known

- I found no solid independent benchmark of these services on game-readiness. A 2026 survey says common benchmarks leave out topology, texture layout, rigging and engine import, so they overstate readiness ([survey](https://arxiv.org/html/2604.23629v2)) [D].
- A single-author blind test put Tripo ahead on shape and Meshy ahead on textured results ([HackerNoon](https://hackernoon.com/lang/so/how-i-stress-tested-3-ai-3d-generators-on-the-same-inputs-what-the-numbers-actually-show)) [S].
- Models are weak judges of a mesh. Without extra training, the best model matched human shape scores 43.9% of the time ([DB-3DME](https://arxiv.org/html/2606.10142)) [M]. In another test, about 26% of raw verdicts flipped when the order changed ([study](https://arxiv.org/html/2606.18451)) [M].

### F3. Geometry as code

For buildings, props and level parts, prefer code that builds the shape. It is text. It can be compared, sized exactly and changed later. [Manifold](https://github.com/elalish/manifold) combines solids and guarantees a clean closed mesh. It is Apache-2.0 and has WebAssembly and Rust versions [D]. Roblox has a tool that builds models from basic parts ([docs](https://create.roblox.com/docs/en-us/studio/mcp.md)) [D].

Use generated meshes for organic things. Agents are poor at building detailed shapes by code: in SceneActBench the three leaders covered object shape with an accuracy score of only 0.088 to 0.104 out of 1 ([paper](https://arxiv.org/html/2607.22393)) [M].

### F4. Automatic checks

`engine asset check` should test the following. Limits come from the project's style file [J].

| Check | How |
|---|---|
| Valid file | [Khronos glTF validator](https://github.com/KhronosGroup/glTF-Validator), JSON report |
| Real-world size | Compare with the expected size in the request ("chair, 0.9 m tall") |
| Origin at the base, facing north | Read the bounds. Offer an automatic fix |
| Closed mesh, no reversed faces | Geometry test. This is the 37-minute bug from A3 |
| Triangles, materials, textures, file size | Budget by asset kind |
| Texture detail per metre | Must be near the project value |
| Texture layout overlaps | Geometry test |
| Rig bones and clip names | Match the shared skeleton |
| Licence, source, prompt, cost | Required record beside the file |
| Style | Picture beside approved assets on the same stage. **A person decides** |

Repairs can use [glTF Transform](https://gltf-transform.dev/cli): inspect, weld, simplify and compress [D].

---

## G. Making the engine easy for an agent to understand

There is little direct research on engine wording. This section is mostly judgement, built on the rules in C1.

### G1. Words

Use a common word when all engines agree on it: scene, camera, light, material, animation, collider. Models already know these. Choose one plain word where engines disagree.

| Confusing term | Why | Use |
|---|---|---|
| GameObject, Actor, Node, Instance | Four words for one idea | **entity** |
| Prefab, Blueprint, PackedScene | Different meanings in each engine | **kind** (a reusable entity definition) |
| World, level, map | Overlap | **scene** |
| Update, FixedUpdate, process, frame | Hidden timing rules | **tick** for the simulation, **frame** for drawing |
| Quaternion, Euler order, roll | Models misjudge rotation (B3) | `facing: north`, `yaw: 239`, `look_at: player` |
| Layer, mask bits | Numbers with no meaning | `collides_with: [walls, players]` |
| Static, kinematic, dynamic | Physics jargon | `moves: never / by_script / by_physics` |
| Authority, replication, ownership | Network jargon | `decided_by: server`, `seen_by: everyone` |
| LOD, mip, PBR | Abbreviations | `detail_levels`, and full words in docs |

Put units in every field name or schema: `speed_mps`, `size_m`. Every output repeats the axes.

### G2. Other rules

| Rule | Reason |
|---|---|
| One way to do each thing | Overlapping tools cause wrong choices ([Anthropic](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents)) [D] |
| All project data is text with a schema | VibeGame's first rule. Broken links are caught before running [D] |
| Ship the engine source in the project | VibeGame's third rule. OpenAI also prefers technology that agents can inspect ([OpenAI](https://openai.com/index/harness-engineering/)) [D] |
| Docs match the installed version and ship with it | Next.js does this ([evals](https://nextjs.org/evals.md)) [D] |
| Every doc example is a test | Docs cannot go stale [J] |
| Every error has a code, a page and a tested fix | See H3 [J] |
| Game logic reloads without a Rust build | Bevy's hot reload does not support WebAssembly and works only in the main crate as of 0.17 ([Bevy](https://bevy.org/news/bevy-0-17/)) [D]. Do not make agents wait for Rust when they tune gameplay |
| Templates for each kind of work | Agents should start from something that already passes [J] |

---

## H. Recommended design

### H1. Shape

```
        agent shell            CI             human browser
             |                 |                    |
        engine CLI  ------ same commands ------ review page
             |
     local control service (JSON over WebSocket, localhost only)
             |
   Rust server: scene, rules, physics, time, replay   <- the truth
             |
   Browser client or headless renderer: pictures       <- the look
```

- One command registry makes the CLI, the MCP option, the schemas and the docs.
- The server holds the truth. The client supplies pictures and "what this player sees".
- Rules can run with no renderer. This is the fast path and should be the default for tests.

### H2. The commands

Eighteen commands. An agent learns five first: `look`, `ask`, `edit`, `test`, `shot`.

| Command | Purpose | Input example | Output example (short form) |
|---|---|---|---|
| `new` | Start a game, kind or scenario from a passing template | `engine new kind lantern --from light` | `ok created kinds/lantern.kind.json, scenario passes` |
| `check` | Fast check of code, data, links and budgets. Does not run the game | `engine check` | `2 errors. E0312 kinds/lantern.kind.json:8 unknown field "colour". Fix: "color"` |
| `run` | Start, stop and list sessions. Waits until ready | `engine run hall --seed 7 --headless` | `ready session s3 tick 0 url http://localhost:…` |
| `look` | Scene snapshot in text | `engine look --near player` | See H4 |
| `ask` | Measure and relate. Many questions in one call | `engine ask "fits door_7 doorway_2" "path player room_2"` | `yes: 0.02 m to spare` / `blocked by door_7 at 4.1 m` |
| `get` | All fields of one entity, or a schema | `engine get door_7 --schema` | Fields with type, unit, allowed values |
| `edit` | Change the scene by relation or value. Reads back | `engine edit lamp_3 --on table_1 --face player` | See H3 |
| `time` | Pause, step, run until, go back | `engine time until "door_7 is open" --max 10s` | `stopped at tick 612: true` |
| `act` | Play using words | `engine act player walk_to door_7` | `arrived tick 588, 4.0 m in 1.8 s` |
| `shot` | Pictures, with a text record | `engine shot --focus door_7 --views 4 --marks` | See H5 |
| `test` | Scenarios, properties, golden pictures, budgets, bots | `engine test --changed` | `41 pass, 1 fail: "key opens door" tick 600. Replay r88` |
| `replay` | Open a recording. Find when something changed | `engine replay r88 --when door_7.locked` | `true to false at tick 240, cause: script lock.ts:31` |
| `log` | Structured events and metrics | `engine log --level warn --since 300` | One line per event, repeats grouped |
| `perf` | Cost by entity and system against the budget | `engine perf hall --camera entrance` | `frame 19.2 ms, limit 16.6. Top: shadows 6.1 ms, 212 crates` |
| `asset` | Find, generate, check and repair assets | `engine asset check chair.glb` | `fail: 91 cm expected, 9.1 m found. Fix: --scale 0.1` |
| `do` | Run a list of commands in one session. Print only what is asked | `engine do steps.txt` | Result of the last step, or the first failure |
| `prove` | Run everything the change needs. Build the review page | `engine prove` | `proof p17: 5 of 5 pass, 2 pictures changed. Page: …` |
| `review` | Read, answer and close human comments | `engine review next` | `c9 on door_7 tick 610: "opens too slowly"` |

`engine help <word or code>` searches the shipped docs.

**Optional MCP set:** `look`, `ask`, `edit`, `act`, `time`, `shot`, `test`, `do`. No more.

### H3. Output rules

1. The first line is the answer: `ok`, `fail`, `error` or `not ready`.
2. Default output stays under about 500 tokens. `--detail` and `--json` give more. Long output goes to a file, and the tool prints the path.
3. Lists say how many exist and how to get the next page.
4. Every reply gives session and tick.
5. Every write is read back from the live world, then reported.
6. Every write can be undone. `--dry-run` shows the effect first.
7. Running the same write twice gives the same result.
8. An unknown value is `unknown`, never a guess.
9. Exit codes: 0 fine, 1 check failed, 2 bad input, 3 engine not ready or broken.

A good write reply, called a **receipt**:

```
ok edit 212  lamp_3  session s3 tick 481  (read back)
  on      wall_w -> table_1
  at      (-1.0 2.2 5.0) -> (4.25 0.80 3.65)
  facing  east -> player (yaw 239)
checks    touching table_1 yes, overlaps none, floating no
file      scenes/hall.scene.json
undo      engine edit --undo 212
```

A good error:

```
error E0417  nothing changed
  why    door_7 would overlap wall_n by 0.22 m
  where  scenes/hall.scene.json:41 at
  fix    engine edit door_7 --fit doorway_2
  more   engine help E0417
```

The `fix` line must be a command that works. CI tests each one.

### H4. The scene snapshot

```
scene hall  tick 480 (8.00 s)  seed 7  build a1b2c3  source server
units metres, degrees  +X east  +Y up  -Z north  yaw 0 = north, clockwise
near player, radius 12: 5 of 214 entities. More: engine look --near player --page 2
player "Player" at (2.0 0.0 5.0) facing north, on floor, health 100/100, holding nothing
  door_7  "North door"  4.1 m, 12 o'clock  closed, locked, needs key_2      can: open
  key_2   "Brass key"   2.6 m, 2 o'clock   on table_1                       can: pick_up
  table_1 "Oak table"   2.7 m, 2 o'clock   size 1.6x0.8x0.9, on floor
  guard_1 "Guard"       9.8 m, 12 o'clock  hidden by door_7, patrol 2/4, moving east 1.4 m/s
  lamp_3  "Wall lamp"   3.0 m, 9 o'clock   2.2 m up on wall_w, light on
problems 2
  crate_4 "Crate" floats 0.31 m above floor. Fix: engine edit crate_4 --drop
  sign_1 "Exit sign" sinks 0.12 m into wall_n. Fix: engine edit sign_1 --push-out wall_n
```

This sample is 352 tokens. Plain JSON for *one door* was 155 [L, counted with OpenAI's o200k tokenizer. Claude's count will differ].

Why this form:

- Relations first, coordinates only where needed. Bare positions can hurt (B4).
- Problems come without asking. The engine checks floating, sinking, overlap, unreachable and missing links.
- `can:` lists legal actions, so the agent does not guess.
- `--since 400` prints only changes.
- `--as client:1` shows what one player knows. This finds network bugs.

### H5. Pictures

| Setting | Choice | Reason |
|---|---|---|
| Method | Draw to texture, read back | D3 |
| Size | 1344 × 756 | Claude uses 28-pixel blocks, so this is exactly 48 × 27 = 1,296 tokens. It is not resized on any Claude tier ([limits](https://platform.claude.com/docs/en/build-with-claude/vision)) |
| Quick size | 896 × 504 | 576 tokens |
| Clean or marked | Separate pictures | Marks hide the art |
| Marks | Coloured outline and id for each named entity, axis with ticks and labels, north arrow, 1.8 m figure | Best form in 3DAxisPrompt (B4) |
| Boxes and depth | Off by default | Did not reliably help (B4) |
| Views | `--views 4`: front, side, top and three-quarter on one sheet | More views helped (B4) |
| Motion | `--sheet 8 --every 4`: eight frames, red tick number bottom-right | NumPro (B4) |
| Compare | `--against ref.png`: old, new and difference | Models compare poorly without help (B3) |
| Limit | Warn after five pictures with no edit between them | Pictures raise cost (B4) [J] |

Each picture comes with text: camera, tick, visible ids with pixel boxes, what is hidden and by what, and a `blank: yes/no` check. **The text gives the numbers. The picture only answers "does it look right?"**

### H6. Live-inspection protocol

- JSON-RPC (a simple request and reply format) over WebSocket. Localhost only.
- A random token per session, plus an origin check. Epic warns that its own server has no login, so any local program or allowed web page can control the editor ([Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor)) [D].
- Left out of release builds at compile time.
- `hello` returns the protocol version, schema hash and a true `ready` state.
- Methods match the commands: `scene.look`, `scene.ask`, `scene.edit`, `time.step`, `player.act`, `view.shot`, `events.read`, `replay.open`.
- Every reply has `session`, `tick`, `build`, `source` and either `result` or `error {code, why, where, fix}`.
- Changes made live are marked `not saved` until written to the file. The default is to edit the file and reload.
- One session per git worktree, with its own ports. OpenAI runs one app copy per worktree ([OpenAI](https://openai.com/index/harness-engineering/)) [D].

### H7. The make-and-prove loop

1. **Read** the brief. It has a "done when" list. If there is none, write one and show it to the person.
2. **Look and ask.** No edits yet.
3. **Write the scenario first.** Watch it fail.
4. **Edit.** Read the receipt.
5. **`engine check`**, then **`engine test --changed`**.
6. **Step and look** at the key moments.
7. **Take pictures** only if looks changed. Compare with the reference picture.
8. **`engine perf`** if entities, lights or assets were added.
9. **`engine prove`.** A `Stop` hook runs this and blocks an unproven finish.
10. **A fresh reviewer agent** gets the brief, the page and the running game. It does not get the builder's story. Its job is to break the feature. Give it example verdicts, because untuned judges excuse bugs (C5).
11. **The human page** opens, sorted by risk.

Two rules stop cheating. The agent that builds may not weaken a test without a visible flag. A workaround must be listed under "not done as asked".

### H8. The human review page

```
+--------------------------------------------------------------+
| Brass key opens north door            branch key-door   GLANCE |
| Asked: "Player needs a key for the north door"                 |
| [ PLAY FROM HERE ]   20 s video   before | after | difference  |
|--------------------------------------------------------------|
| Done when            Proof                                    |
| locked without key   scenario pass, replay r87                |
| opens with key       scenario pass, replay r88                |
| feels quick          NEEDS YOU: opens in 0.8 s                |
|--------------------------------------------------------------|
| Not done as asked: none      Tests changed: none              |
| Speed 14.1 ms -> 14.2 ms     Download +18 KB   New assets: 1  |
| Reviewer agent: tried 6 ways to break it, 1 found and fixed   |
| [ Accept ]  [ Change this... ]  [ Reject ]                    |
+--------------------------------------------------------------+
```

"Play from here" loads the live branch at the right moment.

| Risk level | What it covers | Human effort |
|---|---|---|
| Auto | Docs, tests added, refactor with the same replay hashes | None. Sampled weekly |
| Glance | Small changes, all proof passes | Look at pictures, under a minute |
| Play | Feel, camera, controls, level flow, sound | Play the branch |
| Decide | New rules, art direction, money, player data, licences, saved-game format | Written decision |

A decision becomes a short dated file: question, choice, reason, what would change it. Agents search these before asking again.

Limit open pages per person. When the queue is full, agents fix and test. They do not start new features [J].

### H9. Skills and AGENTS.md

**AGENTS.md**, at most about 80 lines: the five first commands, the axes and units, the hard rules, and a compressed docs index. Nothing about project layout that `ls` shows.

| Skill | Use when |
|---|---|
| `make-a-level` | Building or changing a space |
| `add-behaviour` | New rules, interactions or enemies |
| `add-an-asset` | Models, sounds, motion, including licence record |
| `fix-from-replay` | A bug or a human comment with a replay |
| `make-it-fast` | Over budget |
| `review-a-change` | For the reviewer agent |

People write these. Agents may suggest edits. An edit ships only if the evals improve, because agent-written skills lowered scores (B4).

### H10. Measuring whether agents get better

An **eval** is a fixed set of tasks with automatic grading. Next.js publishes this for every release: first-try pass rate with error ranges, tokens, cost and time ([page](https://nextjs.org/evals.md)) [D]. Copy that model.

**Start with 30 tasks.** Anthropic suggests 20 to 50 taken from real failures ([guide](https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents)) [D].

| Group | Example | Tasks |
|---|---|---|
| Place things | "Furnish this room for six people" | 6 |
| Behaviour | "Key opens door" | 6 |
| Fix from replay | "Player falls through the bridge" | 6 |
| Assets | "Add a chair at the right size" | 4 |
| Speed | "Get this scene under 16.6 ms" | 4 |
| Multiplayer | "Two players grab one key" | 4 |

Run each task at least five times, in a clean copy, on at least two agents (Claude Code and Codex) and one cheaper model.

| Measure | Why |
|---|---|
| First-try pass rate, with error range | Main score |
| **False "done" rate**: agent says done, hidden check fails | The most dangerous failure |
| Tokens, cost, time and turns per *solved* task | Real price |
| Tool errors by code | Shows which tool to fix |
| Pictures taken per task | Shows if text is good enough |
| Human minutes per accepted change | The true bottleneck |

Rules: grade the result, not the path. Keep a hidden set. Read failed transcripts every week. Test each big idea by turning it off. Compare with a baseline: the same tasks in plain Three.js with Playwright.

**First experiments:**

1. CLI against MCP.
2. Text snapshot against JSON.
3. Marked against clean pictures.
4. With and without the reviewer.
5. With and without each skill.

### H11. Build order

| Stage | Build | Move on when |
|---|---|---|
| 1 | Fixed tick, seed, replay and state hash. `run`, `look`, `edit` with receipts, `time`, `check` | Same replay gives the same hash on two machines |
| 2 | `ask`, `act`, scenarios, `test`, error catalogue, first 30 evals | Evals run on every change |
| 3 | `shot` with marks, views and sheets. `prove` and the review page | A person can accept a change without opening the code |
| 4 | `asset`, `perf`, bots, reviewer agent, comments in game | Human minutes per change go down |

Stage 1 is the hard one to add later. Repeatable simulation must be there from the first day.

---

## I. Main risks

| Risk | Why | Answer |
|---|---|---|
| Repeatable simulation breaks quietly | One stray clock, random call or map order is enough | Hash check in CI on two machines from day one. Lint against clocks and unseeded random |
| False confidence | All checks pass, but the game is dull or looks wrong | Keep "feel" for people. Never let an agent sign it off |
| Browser and headless pictures differ | Two render paths | Share the renderer. Keep a few real-browser tests |
| Tool sprawl | Every feature wants a command | Hard limit of 20. A new command must win an eval |
| Work made useless by better models | Help shrinks (B4) | Re-test each quarter. Delete what no longer helps |
| Hidden instructions in outside text | A Babylon.js forum announcement contained text aimed at AI agents, asking them to install its servers [L, seen while researching]. Assets, store listings and comments can do the same | Treat outside text as data. Label its source. Only named people can send work to agents |
| Asset licences | Some licences exclude whole regions | `asset check` fails without a licence record |
| Review overload | Agents produce faster than people review | Queue limit and risk levels |
| No proof yet for 3D | The best engine evidence is 2D | Our own evals must show it. Plan for being wrong |

---

## J. Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | Is repeatable simulation required from day one? | **Yes.** Everything in D depends on it |
| 2 | CLI, MCP or both? | One registry. CLI by default, MCP as a switch. Test it |
| 3 | What is the truth: text state or pictures? | Text state. Pictures only for looks |
| 4 | Where does game logic live? | In a language that reloads without a Rust build. Choice of language needs its own study |
| 5 | Can an agent merge without a person? | Yes for the Auto level only, after evals show a low false "done" rate |
| 6 | Generated or coded assets? | Code for structures. A paid service, behind one adapter, for organic models. No Tencent models under the licences I read |
| 7 | Do we fund evals first? | Yes. In stage 2, before pictures and assets |
| 8 | Compatibility with other engines' words? | Use shared words. Pick plain ones where engines disagree |

---

## K. Gaps and unverified points

- **Web search ran out.** I could not search properly for: Vibe Jam 2026 results ([the page](https://vibejam.com/2026/) I read still showed zero entries), how well browser games made by agents hold players, studio talks on automated game tests, and new studies on how many agents one person can supervise.
- **A talk worth watching.** One developer reports building a multiplayer browser shooter with 15 agents and 8,500 commits ([WeAreDevelopers](https://www.wearedevelopers.com/videos/100644-building-a-browser-fps-with-ai-agents.md)). I could read only the summary.
- **Not opened** (tag [S]): BALROG, SIMA 2, Genie 3, VRRPI-Bench, HackerNoon.
- **Refused by the site:** Blender Lab's own MCP page and the FLIP paper. Blender facts come from a competitor's article.
- **Not researched:** stand-alone texture and material generators, voice tools beyond ElevenLabs, Tripo and Rodin licence terms, Epic's Verse language, and hosted browser editors such as Rosebud.
- **SceneActBench:** the page summary found small conflicts between its text and tables. I used only the overall level, the multi-view result and the shape-accuracy range.
- **VULCAN** labels its collision and floating figures as percentages but prints decimals. I copied the decimals.
- **Old models.** Several vision results are from 2024 and 2025 models. Re-test before relying on exact sizes.
- **My numbers.** Limits such as 500 tokens, 80 lines and five pictures are starting points, not findings.
