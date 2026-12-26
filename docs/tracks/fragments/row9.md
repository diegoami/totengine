# Row 9 (E11): a person plays against the original's AI

Branch `claude/row9-original-ai-clients`. No save, checkpoint, recording or version change. Labels: **native** = `civ2.bak` run under Unicorn, **static** = read in its disassembly, **engine run**, **policy** = ours. No original game was run.

**Part 1: a generated game with a person in a seat.** Part 2 (scenarios) is at the end.

## What a player sees

* The setup screen has **Opponents: built-in**. A click changes it to **the original's AI (experimental)**, for one game. The same button stands in "Select Level Of Competition" of **New game…** and **Customize World…**. It is never remembered and never preselected; every other way into a game is as it was.
* **An emissary asks for an audience** when units of the two stand side by side. Received, he may demand gold, offer a cease-fire or peace (with gold on top when his civ is afraid), or declare war. The game waits, in the middle of the round if need be. Esc says no.
* **News of the other civilizations** opens when the person's turn begins: war declared, sneak attacks, attacks and what was lost, cities taken or razed, what a Diplomat did. Each line is kept in World > Messages.
* F3 names a cease-fire as such.
* The words are the installation's (`Game.txt`); the open demo has ours.

## What the original does (native where a probe is named, else static)

| Place | What it is | Here |
| --- | --- | --- |
| Window `0x450421`, from a meeting `0x526aca` | the whole talk; with a civ that has a treaty or is known, again after 16 turns | **ported**, native, box by box |
| The door `0x449032` | the emissary may be refused; a war is declared all the same | ported, native |
| Situation `0x44729b` | liking, strength per landmass, fear, broken treaties, wonders, the price of peace | ported, native |
| Turn to speak `0x529fbd` | with troops near its cities: complaint, ultimatum, war. **Always: the civ's attitude moves** | the attitude is ported, native; the complaint is not |
| Demand `0x52b2a4` | every 32nd turn: help against a stronger foe, for gold and an advance; a crusade | not ported |
| An ally's plea `0x44b355` | the person's ally went to war: help, or it takes offence | not ported; no alliance with a person arises |
| Space race `0x5537c9` | without spaceships: a person who knows Space Flight. The civs behind it turn on that person | ported, native inside the talk; also given to the Diplomats' choice, which read 0 |

**The parts of the window left out**, and the way round each, which the original goes itself when there is nothing to say: exchange, gift and demand of advances (`0x449748`, `TAKECIV`, `OVERABARREL`, `GIVECIV`), the demand to break with a third civ (`CANCELTREATY`), the offer of an alliance (`PROPOSEALLIANCE`), a last
city's grovelling (`GROVEL`), troops near its cities (`PLEASECITY`), the person's menu (answered "goodbye"), all talks of allies. Tribute **is** in, although the task allowed to leave it out: without it a civ that would have asked for gold declares war at once, which the original does only when the person refuses or cannot pay.
Also not kept: the count of attacks between two civs (`0x5f68f8`; at 10 the civ gives up a war it means, static) and foreign news (`DECLAREWAR`, `CANCELPEACE`, `WARENDS` for those with an embassy).

**A local nothing writes.** `0x529fbd` starts its sum from `[ebp-0x30]`, which only the branch for troops near the cities sets. In 400 whole turns `0x5292d6` it held 0 in 366, else what an earlier call left. The engine takes 0, as row 7 does.

## How it is built

* `native_ai/parley.rs`: `drift_of_attitude`, `parley`. The talk is a plain function that asks through a callback. **Without an answer it ends, the copy of the world it ran on is dropped, and the next answer runs it again from its start.** An open question is therefore its answers and nothing else, and nothing new had to be stored.
* `human/dispatch.rs`: `Game::hear` opens the talks that are due, `Decision::Emissary` and `Command::AnswerEmissary` stop and resume the session as the ransom does (`emissary <id> yes|no` in a checkpoint, `Q <turn> <person> parley <civ> yn` in the order log). `HumanView::dispatches` is the news.
* New in the policy's state: each civ's Senate die `0x5f68be` and patience `0x5f68c7`. They enter the fingerprint only in a game with a person, so games of computers alone keep theirs.

**Engine policy** (small, reversible): a talk opens after the step, or at the end of a person's whole Go To, not inside it; a unit's visit broken off for a talk goes on after it with its 21 runs counted anew; draws come from the AI block's own stream; the emissary's mood and the ruler's title are not named; the attack news is our wording.

## Evidence

| Kind | Contexts | Original code run | Replay |
| --- | --- | --- | --- |
| `drift` | 1,500 | `0x529fbd` with no troops near | `native_drift_of_attitude_vectors` |
| `window` | 3,500 | `0x450421` whole, with `0x449032`, `0x44729b`, `0x44a949`, `0x44aa43`, `0x5250c8`, `0x528781(civ, 1)` | `native_parley_vectors` |

`tools/person_talks_check.py` compares the program's whole image after each context; a byte changed outside the named fields fails the run. The replays compare treaties, attitudes, gold, patience, counters, stamps, governments, every random number and every box with its answer: **5,000 of 5,000 equal**.
A further finding: with the scenario option that removes the Senate (`0x5f5e50` bit 1) the Eiffel Tower does nothing (`0x444a7e`). The talks obey it; `has_active_wonder` does not, for everybody's older scenario games. Not changed.

**Mutations:** MUTATIONS

**Engine tests:** `crates/engine/tests/person_against_ai.rs` plays whole games with a stand-in for the person; every kind of question is saved, loaded, refused other commands, answered both ways twice with the same end, and the order log alone replays the game. Six client tests, one of them with the installation's texts.

## The wait after End Turn

**Engine run** (`examples/person_against_ai`, release build, this 4-core cloud machine; the person is kept alive by clearing the units beside its cities, which only this example does). Seconds a turn, mean over the 50 turns before / the longest one:

WAITS

The clients hand out the work in pieces of 256 unit visits instead of 16 orders for this policy: a piece costs a round trip and a picture, and a late round has 200 to 1,500 visits. The other policies keep 16.

## Changed expectations

None of the existing ones. `original-units-campaign-v1.ctc` and all goldens are untouched.

## To try by hand, in both clients

1. Setup: click **Opponents: built-in**, then **New game…** (the choice shows in the competition box). Start, found a city, explore until you meet somebody: "An emissary from … wishes to speak with you."
2. Receive him, refuse a demand for gold: war at once, and attacks in the news. Pay instead: he leaves, and may offer a cease-fire.
3. Save with a question open (**Save pending choice**), close, load: the same question.
4. Sign peace, meet again after 16 turns; attack, and see how the others' talk changes.
5. Look at F3, World > Messages, and the wait after End Turn past turn 300.

## Texts for the shared files

### `docs/evidence/README.md`, after the paragraph on row 21

> Row 9 lets a computer civ speak to a person. The [person talks probe](person-talks.json) runs 5,000 contexts: the whole talk `0x450421` with every box recorded and answered, and the change of a civ's attitude in its turn `0x529fbd`. `python3 tools/person_talks_check.py --report docs/evidence/person-talks.json --vectors docs/evidence/person-talks-vectors.txt` repeats it.
> What is left out is in the [row 9 fragment](../tracks/fragments/row9.md).

### `docs/evidence/mutations/README.md`

| `person-talks.json` | `crates/engine/src/native_ai/parley.rs` | `native_ai::parley` | MUTCOUNT |

### `Makefile`

Add `tools/person_talks_check.py` to the `py_compile` list.

### `CHANGELOG.md`, `[Unreleased]`, Added

- Both clients: a new game can be played against the original's AI (experimental, never preselected). Its civilizations send emissaries who demand gold, offer a cease-fire or peace, or declare war; the news tells of attacks, lost cities and Diplomats (#117).

### `AGENTS.md`

> **Talks with a person** (row 9): `engine::native_ai::parley` holds the original's talk `0x450421` and the drift of attitudes `0x529fbd`, 5,000 native contexts of `tools/person_talks_check.py`. A question unwinds the talk and the answers run it again: never keep half a talk. The parts left out are listed in the [fragment](docs/tracks/fragments/row9.md).

### `docs/scenario-engine-baseline.json`

Pinned files changed: `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`, `crates/engine/src/human/diplomacy.rs`, `crates/engine/src/player.rs`, `crates/totctl/src/mcp_agent.rs` (one match arm), `crates/totui/src/client/mod.rs`, `crates/totui/src/client/routes.rs`, `crates/totui/src/client/scenario.rs`. Not refreshed.
