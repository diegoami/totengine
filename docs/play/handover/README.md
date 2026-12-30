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

## Where walkthrough records are saved

A walkthrough is not saved until it is pushed. There are two homes, and a session must not leave its only copy in `/tmp`, a session directory or an uncommitted local checkout:

- **Canonical judged record:** this repository, `docs/play/<scenario>/` on a `play/*` branch, merged by pull request: the plan (`strategy.md`), diary (`diary.md`), judgement (`judged.md`) and replayable `.orders` files, plus the row in `docs/play/README.md`. This is the record a person reads and replays.
- **Private index, working records and scenario history:** `diegoami/totengine-walkthroughs` (private): `walkthroughs.json` and `WALKTHROUGHS.md` list the canonical records, `records/<name>/` holds working or hand-played records made with `tools/walkthrough.py`, and `scenarios/` holds scenario management, smoke-test results and dated survey reports. Its `WORKFLOW.md` is the full workflow; read it before starting a walkthrough. Its `scenarios/README.md` says where survey history goes.
- A session that cannot reach the private repository still pushes the canonical record in `docs/play/` and tells the owner which private index entry or working record remains to sync. Never leave a report or walkthrough only in `/tmp` or a local session folder.

## Rules

1. **By hand first, without automation.** Win a scenario once through the unmodified human seat (`tools/player/hand.py` or a client), issuing the orders yourself; do not use or write a program, character sheet or engine bot as your player for that hand game. Then write the plan in ten points a person can follow, and only after the hand win write the program or character to replicate it.
2. **Honest judgement.** The criterion and the seeds are pushed before the first judged game; the seeds have never been played; three arms (the program, the original's AI in the seat, a seat that only ends its turns); the program is not changed in between. When something breaks, both numbers stand side by side.
3. **Fair play.** The seat sees what a person sees. Reading a scenario's messages and ReadMe is a player's right; reading its script or events for what a player could not know is said in the diary.
4. **Tuning seeds judge nothing.** No search for a lucky seed.
5. A result names the engine's commit. A series stays on one commit.
6. Our own AIs are for watched games. Nobody makes them opponents of a person.
7. No file of an installation, no picture, sound, save or text of the game goes into a repository, an issue or a chat; `.orders` files may. No secrets. No tags, releases or version numbers; no force-push.
8. Downloaded scenarios are strangers' files: unpack them into a folder of their own and run nothing in them. Since 2026-12-29 the session outside may download scenarios without asking, by the rules in [PROMPT.md](PROMPT.md).
