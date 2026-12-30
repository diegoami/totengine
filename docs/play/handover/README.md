# Playing scenarios goes on outside of Claude

Owner, 2026-12-28: the sessions that play scenarios finish here; another tool takes the work over. The engine and the clients go on being built in Claude.

**The goal** stays the one at the top of [codex-goal.md](../../codex-goal.md): the scenarios play as their authors meant, and they are won, *first by hand, then by a program or a character that follows the plan*.

| Read | For |
| --- | --- |
| [player.md](player.md) | playing by hand and by program, judging a program, each scenario's state |
| [caesar.md](caesar.md) | Caesar's Gallic Wars, and what the scenarios with Lua scripts need |
| [characters.md](characters.md) | characters to watch, the guide to scenarios and the laboratory |
| [builtin-2.md](builtin-2.md) | our own better computer player, on whose army characters are built |
| [the seat's protocol](../protocol.md), [the results so far](../README.md) | |
| [scenario-readmes.md](../../scenario-readmes.md) | what each author asks for, whom to play and how it is won |

## Who does what

| | Outside | In Claude |
| --- | --- | --- |
| Files | `docs/play/**`, `tools/player/**`, `tools/test_player.py`, `crates/engine/src/character/*.txt`, the laboratory's repository (`totengine-lab`; old lab documents are in its `archive-2026-12` branch) | everything else: engine, clients, probes, evidence, registries, `CHANGELOG.md` |
| Branches | `play/*` | `claude/*` |
| A fault in the engine or a client | an issue whose title begins with `Play:`, with the shortest way to see it | mended there, answered in the issue |
| Into `main` | a pull request of one finished result; the tests below green | the same |

A change to `crates/engine/src/ai/second*`, `skills*` or `character/*.rs` (an army that plays better) is allowed outside too, in a pull request of its own with the full gate, for these files belong to watched play alone. It must show that `builtin-1` and `original-units-1` play as before.

**Every result names the scenario's native difficulty and barbarian activity**: `difficulty` 0 Chieftain / 1 Warlord / 2 Prince / 3 King / 4 Emperor / 5 Deity and `barbarian_level` 0 Villages Only / 1 Roving Bands / 2 Restless Tribes / 3 Raging Hordes. They are fixed by the scenario file and shown by `scenario_facts`, `hello.difficulty`/`hello.barbarian_level`, `hand.py`'s `s` line and new `.orders`/walkthrough records. A win rate or walkthrough statistic without these levels is incomplete.

## Where walkthrough records are saved

A walkthrough is not saved until it is pushed. There are three homes, and a session must not leave its only copy in `/tmp`, a session directory or an uncommitted local checkout:

- **Canonical judged record (public):** this repository, `docs/play/<scenario>/` on a `play/*` branch, merged by pull request. It holds:
  - `diary.md` — the complete diary from the hand games and the program's attempts, including losses and mistakes;
  - `strategy.md` — the winning strategy in ten points, written from the actual hand win;
  - `judged.md` — the hand result (side, seed, turn, score, threshold, replay) and the judged program series (criterion declared before games, fresh seeds, three arms, results, losses);
  - the replayable `.orders` records (never saves, checkpoints, scenario files or other assets);
  - the scenario's native difficulty and barbarian activity (`hello.difficulty` and `hello.barbarian_level`; 0 Chieftain … 5 Deity, 0 Villages Only … 3 Raging Hordes), fixed by the scenario file, named in the diary/judged.md and saved in new `.orders`/records; no win rate or walkthrough claim is complete without them;
  - the row in `docs/play/README.md`.
  Work on a `play/*` branch, open a pull request and merge it when the checks are green; never push a play result directly to `main`.
- **Private index, working records and scenario history:** `diegoami/totengine-walkthroughs` (private):
  - a hand/working record under `records/<name>/` via `tools/walkthrough.py start/ask/finish`, or `tools/walkthrough.py import <name> --scenario S --side N --seed N --orders FILE --result TEXT` for an existing orders file;
  - a canonical index entry in `walkthroughs.json` linking the public `docs/play/...` folder, then `python3 tools/walkthrough.py sync` to regenerate `WALKTHROUGHS.md`;
  - scenario management, smoke tests and dated surveys under `scenarios/` (`scenarios/surveys/<engine-commit>/`), linked from `scenarios/README.md`.
  Read its `WORKFLOW.md` before starting; `scenarios/README.md` has the scenario-survey rules.
- **Specialized-player catalogue:** `diegoami/totengine-lab/SPECIALISTS.md` (public), linked from the lab README and the handovers. Every judged specialized `character-1` sheet or player program (winning, failed or unfinished) gets a row there: artifact, scenario/seat, status, judged fresh seeds, three-arm controls, frozen `builtin-2` baseline beside it, engine commit and evidence. Raw experiment registration, raw games and summaries go in `totengine-lab` (`experiments/`, `results/`).
- A session that cannot reach the private repository still pushes the canonical record in `docs/play/` and tells the owner which private index entry, working record or survey remains to sync. Never leave a report or walkthrough only in `/tmp` or a local session folder.

## Rules

1. **By hand first, without automation.** Win a scenario once through the unmodified human seat (`tools/player/hand.py` or a client), issuing the orders yourself; do not use or write a program, character sheet or engine bot as your player for that hand game. Do not use `hand.py`'s `w`, `d` or `py` helper macros to generate the play, and do not use a modified seat. Then write the plan in ten points a person can follow, and only after the hand win write the program or character to replicate it. Exception: if the catalogue already lists a proven winning specialized program for that seat, a session assigned to renew it may verify it on fresh seeds and report it as the existing solution (never as a new hand win); a new strategy or a seat without one still starts by hand.
2. **Honest judgement.** The criterion and the seeds are pushed before the first judged game; the seeds have never been played; three arms (the program, the original's AI in the seat, a seat that only ends its turns); the program is not changed in between. When something breaks, both numbers stand side by side.
3. **Fair play.** The seat sees what a person sees. Reading a scenario's messages and ReadMe is a player's right; reading its script or events for what a player could not know is said in the diary.
4. **Tuning seeds judge nothing.** No search for a lucky seed.
5. A result names the engine's commit. A series stays on one commit.
6. Our own AIs are for watched games. Nobody makes them opponents of a person.
7. No file of an installation, no picture, sound, save or text of the game goes into a repository, an issue or a chat; `.orders` files may. No secrets. No tags, releases or version numbers; no force-push.
8. Downloaded scenarios are strangers' files: unpack them into a folder of their own and run nothing in them. Since 2026-12-29 the session outside may download scenarios without asking, by the rules in [PROMPT.md](PROMPT.md).

## Recording assistance

Use the [campaign tools](../campaign-tools/README.md) and state the category in the diary. **Unassisted hand play** uses ordinary seat observations. **Advisor-assisted hand play** also uses read-only analysis in the stock prompt. In both categories the player chooses and issues every order, including each turn end. **Automated play** uses programs, characters or macros to decide or execute play. Keep these records separate. Earlier games retain their original labels.
