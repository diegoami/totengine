# Two streams of work, side by side (owner, 2026-12-26)

Two streams of work go on in this repository at the same time. Each keeps to its part. Read this before choosing work or editing a file.

**Since the evening of 2026-12-26 the Codex session is retired** (owner). A Claude session carries the lab stream on, on `claude/lab-*`; the orchestrator of the engine stream merges both.
Its first task is row 28 of [the queue](codex-goal.md), the owner's priority: watch Fall of Rome played by computer players in a client. For it the session may change `crates/totui/src/client/**` and add to the engine's session, observer and campaign code. `openciv2_lab` and `Civ2-clone_Lab` keep their own rules, branches and licences.

| | **Engine stream** (Claude and its sessions) | **Lab stream** (Codex until 2026-12-26, a Claude session since) |
| --- | --- | --- |
| Goal | complete ToTEngine: the original's AI, the rules, both clients | AI players in a human's seat, experiments in bulk, benchmarks, walkthroughs, the comparison of engines |
| Queue | [codex-goal.md](codex-goal.md) (the name is historical), every issue not listed on the right | #855, #856, #857, #859, #860 |
| Branches | `claude/*` | `claude/lab-*` (before: `codex/lab-*`) |

**The lab stream owns** these files and may push tested changes to them:

- `tools/agent_batch.py`, `tools/check_agent_batch.py` and new `tools/lab_*`; `docs/agent-batch.md`, `docs/experiment-comparison.md`; experiments and their reports live in `totengine-lab` (archived 2026-12 on branch `archive-2026-12`)
- `crates/totctl/src/mcp.rs`, `crates/totctl/src/mcp_agent.rs`, `crates/totctl/src/experiment.rs`, `crates/tot-record/**`, and new files of `totctl` for its runner and its walkthrough export
- `crates/engine/src/victory.rs`, for #856

**It may add to, but not change what is there in**, `crates/engine/src/human.rs`, `crates/engine/src/human/initializer.rs` and `crates/totctl/src/main.rs`: a bounded headless entry for #855 and the result it reports. The engine stream's row 9 comes after and uses it.

**Everything else belongs to the engine stream**: the other files of `crates/engine`, `crates/tot-kit`, `crates/lua-host`, `crates/totui`; the native probes (`tools/*_check.py`) and `docs/evidence/**`; `AGENTS.md`, `CLAUDE.md`, `CHANGELOG.md`, the `Makefile`, `docs/codex-goal.md`, `docs/handoff-*.md`, `docs/tracks/**`,
`docs/decisions/**`, `docs/scenario-engine-baseline.json`.

## When the lab stream needs something from the engine

A missing rule, a wrong rule, a missing event or Lua call, several maps, a slow turn: **file an issue** with "Lab:" at the start of the title, the smallest reproduction (public or by fixture name), what the original does if known, and what it blocks. Then go on with other work. The engine stream looks at these issues before it
takes its next row, and answers there. The same holds the other way round for the lab stream's files.

## Rules for both

- `git fetch` and merge `origin/main` before each push. Never force-push, never rewrite `main`, never merge, close or edit the other stream's branches, pull requests and issues.
- `main` stays green. A change under `crates/` goes through a branch and the gate of [the handoff](handoff-2026-12-25.md), section 5; its author merges it. Tools and documents of one's own may be pushed directly after their checks.
- Generated games stay byte for byte unless the engine stream changes a rule. **They do change now** (city sites, start positions, governments): an experiment records the engine commit it ran on, a series stays on one commit, and results of different commits go into different rows. For a long series pin a commit and build in a worktree of its own.
- No change of the save, checkpoint or recording format of existing files, no version bump, tag or release.
- The scope question (#859) is answered by a recommendation with its evidence in `docs/experiment-comparison.md`. **The owner decides.** Until then neither stream stops, parks or redirects the other.
- No GPL code here, no game code of the OpenCiv2 reconstruction, no private files, no secrets.

**Experiments** (owner, 2026-12-27) live in [totengine-lab](https://github.com/diegoami/totengine-lab): the question, line-ups, seeds and what counts as success are committed there before the first game, the raw games and the answer after it, on a branch the orchestrator merges. Old lab documents from 2026-12 are archived in `totengine-lab` branch `archive-2026-12`; new results go there directly.
