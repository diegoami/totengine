# Row 9 (E11): a person plays against the original's AI

Branch `claude/row9-original-ai-clients`. No save, checkpoint, recording or version change. Labels: **native** = `civ2.bak` run under Unicorn, **static** = read in its disassembly, **engine run**, **policy** = ours. No original game was run.

**Part 1: a generated game with a person in a seat.** [Part 2](#part-2-scenarios) is about scenarios.

## What a player sees

* The setup screen has **Opponents: built-in**. A click changes it to **the original's AI (experimental)**, for one game. The same button stands in "Select Level Of Competition" of **New game…** and **Customize World…**. It is never remembered and never preselected.
* **An emissary asks for an audience** when units of the two stand side by side. Received, he may demand gold, offer a cease-fire or peace (with gold on top when his civ is afraid), or declare war. The game waits, in the middle of the round if need be. Esc says no.
* **News of the other civilizations** opens when the person's turn begins: war declared, sneak attacks, attacks and what was lost, cities taken or razed, units bribed (row 23's bribe; `@DESERTED`), what a Diplomat did. Each line is kept in World > Messages.
* F3 names a cease-fire as such.
* The words are the installation's (`Game.txt`); the open demo has ours.

## What the original does (native where a probe is named, else static)

| Place | What it is | Here |
| --- | --- | --- |
| Window `0x450421`, from a meeting `0x526aca` | the whole talk; with a civ that has a treaty or is known, again after 16 turns | **ported**, native, box by box |
| The door `0x449032` | the emissary may be refused; a war is declared all the same | ported, native |
| Situation `0x44729b` | liking, strength per landmass, fear, broken treaties, wonders, the price of peace | ported, native |
| Turn to speak `0x529fbd` | with troops near its cities: complaint, ultimatum, war. **Always: the civ's attitude moves** | the attitude is ported, native; the complaint is not |
| Demand `0x52b2a4` | every 32nd turn: help against a stronger foe, for gold and an advance; a crusade | ported since, [row9-allies.md](row9-allies.md) |
| An ally's plea `0x44b355` | the person's ally went to war: help, or it takes offence | ported since, [row9-allies.md](row9-allies.md) |
| A person who leads `0x46e354` | after turn 200, against a person far ahead, the civs stand together: treaties are marked as ending, and liking falls every round | **ported**, native |
| Space race `0x5537c9` | without spaceships: a person who knows Space Flight. The civs behind it turn on that person | ported, native inside the talk; also given to the Diplomats' choice, which read 0 |

**The parts of the window left out** at first (most are in now, [row9-allies.md](row9-allies.md)), and the way round each, which the original goes itself when there is nothing to say: exchange, gift and demand of advances (`0x449748`, `TAKECIV`, `OVERABARREL`, `GIVECIV`), the demand to break with a third civ (`CANCELTREATY`), the offer of an alliance (`PROPOSEALLIANCE`), a last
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
| `leader` | 1,000 | `0x46e354..0x46e6c8` after the ranking of powers: the civs turn against a person who leads | `native_against_the_leader_vectors` |
| `window` | 3,500 | `0x450421` whole, with `0x449032`, `0x44729b`, `0x44a949`, `0x44aa43`, `0x5250c8`, `0x528781(civ, 1)` | `native_parley_vectors` |

`tools/person_talks_check.py` compares the program's whole image after each context; a byte changed outside the named fields fails the run. The replays compare treaties, attitudes, gold, patience, counters, stamps, governments, every random number and every box with its answer: **6,000 of 6,000 equal**. The two small tables, the degree of an attitude (`0x454716`) and the favour of a government (`0x44b6ed`), are held value by value.
A further finding: with the scenario option that removes the Senate (`0x5f5e50` bit 1) the Eiffel Tower does nothing (`0x444a7e`). The talks obey it; `has_active_wonder` does not, for everybody's older scenario games. Not changed.

**Mutations:** 64 of 64 killed (`mutations/person-talks.json`). Three equivalent ones were left out of the list; code they showed to be dead was removed.

**Engine tests:** `crates/engine/tests/person_against_ai.rs` plays whole games with a stand-in for the person; every kind of question is saved, loaded, refused other commands, answered both ways twice with the same end, and the order log alone replays the game. Six client tests, one of them with the installation's texts.

## The wait after End Turn

**Engine run** (`examples/person_against_ai`, release build, this 4-core cloud machine; the person is kept alive by clearing the units beside its cities, which only this example does). Seconds a turn, mean over the 50 turns before / the longest one:

| Until turn | Usual map (seed 1), original | Usual map, built-in | Largest map, 7 rivals (seed 2), original | Largest map, built-in |
| --- | --- | --- | --- | --- |
| 101 | 0.01 / 0.01 | 0.01 / 0.01 | 0.03 / 0.04 | 0.02 / 0.04 |
| 201 | 0.02 / 0.03 | 0.07 / 0.15 | 0.06 / 0.07 | 0.28 / 0.59 |
| 301 | 0.06 / 0.10 | 0.19 / 0.26 | 0.09 / 0.11 | 0.91 / 1.02 |
| 401 | 0.09 / 0.15 | 0.41 / 0.65 | 0.15 / 0.22 | 1.58 / 2.00 |
| 451 | 0.14 / 0.30 | 0.68 / 0.76 | 0.29 / 0.54 | 1.88 / 2.27 |
| 501 | 0.22 / 0.34 (last turn 489) | 0.59 / 0.80 | 0.85 / 1.61 | 1.60 / 2.00 |
| 521 | game over | 0.69 / 0.82 | 2.07 / 2.54 | 1.42 / 1.59 |

The usual map was timed before the change below, other jobs ran beside all of them, and the two policies' games are different games.
The first measure on the largest map gave 6.2 seconds at turn 521. Two thirds of it went into copying the map anew many times in each unit's visit (`SiteMap::from_world`). It now reads the map where it stands; the same game, order count for order count, takes a third of the time. Both policies and the older ones use that view, and all their replays are unchanged.

The clients hand out the work in pieces of 256 unit visits instead of 16 orders for this policy: a piece costs a round trip and a picture, and a late round has 200 to 1,500 visits. The other policies keep 16.

## Checks

On the merge with `main` at `3eab800`: formatting and clippy clean; Rust suite 1,256 passed, 23 ignored; desktop suite 207 passed, 12 ignored; `make check-browser`; goldens. Red, as expected: `test_scenario_inventory.py`, whose baseline is a shared file.
**Engine run:** two games of computer civs alone (`original_ai_games`, seeds 2 and 5, 520 rounds) print the same as at `13a48b0`, to the last figure.

## Changed expectations

None of the existing ones. `original-units-campaign-v1.ctc` and all goldens are untouched.

## To try by hand, in both clients

1. Setup: click **Opponents: built-in**, then **New game…** (the choice shows in the competition box). Start, found a city, explore until you meet somebody: "An emissary from … wishes to speak with you."
2. Receive him, refuse a demand for gold: war at once, and attacks in the news. Pay instead: he leaves, and may offer a cease-fire.
3. Save with a question open (**Save pending choice**), close, load: the same question.
4. Sign peace, meet again after 16 turns; attack, and see how the others' talk changes.
5. Look at F3, World > Messages, and the wait after End Turn past turn 300.

## Part 2: scenarios

**What a player sees.** The preflight of **Open scenario** has the same button, **Opponents: built-in**, where the original's AI can play the file. It is never preselected. Elsewhere there is no button, and the reason stands among the gaps.

### Why the policy refused scenarios, one by one

| Reason | Now |
| --- | --- |
| The civs' plans are in the file, and the policy began without any: tables of the strategy pass, notes, plan notes, the counters and turn stamps between two civs, liked governments, the Senate's die, the patience with a person | **lifted.** The file holds each civ's record as it stands at `0x5f68a0 + 3348 * civ`, so `native_ai/saved.rs` reads it byte for byte. The test compares the taken-over world, in the words of the unit loop's probe, with the bytes of the four files: equal |
| Units: mission `+0x0e`, last step `+0x0d`, refusals `+0x10`, marks in word `+6` | **lifted**, same way |
| Production and research were held to generated games | **lifted.** The kernels were already probed with scenario flags |
| Option bit 1 (no Senate) | was ported; the talks obey it (native, part 1) |
| Terrain the rules close to units (`0x54cc29`) | **ported** for this policy's units. Found by the comparison below |
| NEGOTIATION clauses (`0x4d3450`) and the action Negotiator | **obeyed**: civs that may not talk do not meet, and a person who may not address a civ hears no emissary of it. The predicate is native (row 23) |
| Option `0x8000`: a civ that waits (`0x51b46b`), friends and foes given for the civs 1, 3, 6 and 7 (`0x448991`, `0x45098c`) | **refused.** Not ported; no installed file has it |
| More than one map | **refused**: Midgard (4), Warring States (2). The unit loop, the searches, the notes and the production facts are held to map 0 |
| Another road multiplier than 3 | **refused**: AE 1200 BC (4). The unit AI's movement costs were probed with 3 |
| A `.sav` of a scenario | **lifted** for the seat of the player who made it, where the engine can go on with the saved round (row 23's resume, native). From another seat it would start a fresh turn, and the civs before the person would play theirs twice: refused, with the reason. A save without a scenario stays refused, unchecked |

Playable, for every seat: **the Fall of Rome, Hannibal, Roman Civil Wars, Constantine**. Of their installed saves, for their player: the seven of the Fall of Rome in `Scenario/FallRome` (`429dec.sav` among them) and `Hannibal1.sav`; `Ha_Auto.SAV`, `Ha_Auto2.SAV`, `Part1/Hannibal1.sav` and `ORACLE1.SAV` cannot go on with their round.

### Evidence

* **Native:** `tools/ai_visit_scenario_check.py` plays the four for 40 turns and has the original's unit loop make 810 of the visits again, each with the scenario's own Rules, flags and map: every one that was cut off at its 21st run, and one for each role in every two turns. **782 are equal** in every run, draw and what is left elsewhere. The rest: 22 come from the noticed byte the driver derives (decision 0010), 1 from stack garbage the original reads, 2 are visits broken off because a talk with the person is due, and 3 are one Settlers unit beside a barbarian town in Roman Civil Wars. The file says that nobody owns that tile (owner 15); the original's zone of control goes by it, the engine's by the units.
* **Mutations:** `scenario-plans.json` 31 of 31, `scenario-closed-terrain.json` 3 of 3.
* **Tests:** the tables of the four files; one turn, checkpoint, load, equal to the last byte; the refusals; closed terrain; the forbidden talks; the button in the preflight.

### Checks

On the merge with `main` at `63f9ff0` (`2158eb3`): formatting and clippy clean; Rust suite 1,284 passed, 27 ignored; desktop suite 212 passed, 12 ignored; `make check-browser`; goldens. Red, as expected: `test_scenario_inventory.py`. After the terrain pictures (`043d4da`) the client, `totctl` and recorder suites, clippy and `make check-browser` again.
`ai_visit_live_check.py --check` and `ai_visit_scenario_check.py --check` regenerate their reports. Hannibal was played in the browser client against the policy, 51 turns; the longest wait after End Turn was 0.12 seconds.

### The wait in scenarios

**Engine run**, 40 turns each (`waits_in_the_scenarios`), seconds a turn, mean / longest:

| Scenario | original | built-in |
| --- | --- | --- |
| The Fall of Rome | 0.28 / 0.40 | 1.38 / 1.83 |
| Hannibal | 0.34 / 0.91 | 1.03 / 1.79 |
| Roman Civil Wars | 0.67 / 1.05 | 1.56 / 3.26 |
| Constantine | 0.66 / 1.09 | 1.66 / 2.57 |

### With nobody's seat in it

**Engine run**: the `watch_scenario` example of row 28 (`claude/lab-fall-of-rome` at `cdcdac8c`) merged with this branch in a scratch tree, with the plans taken over for every seat. Release build, several runs at once on 4 cores. No panic, no stall.

| Scenario | Seed | Turns | Whole run | Slowest turn | At the deadline, ToTPP's count, the seat the file names |
| --- | --- | --- | --- | --- | --- |
| The Fall of Rome | 7 | 125 | 20 s | 0.25 s | turn 111: 16 of 94, decisive defeat |
| The Fall of Rome | 1 | 125 | 21 s | 0.26 s | turn 111: 36 of 95, stalemate |
| Hannibal | 7 | 250 | 74 s | 0.49 s | turn 204: 17 of 46, marginal defeat |
| Roman Civil Wars | 7 | 250 | 129 s | 1.16 s | turn 164: 14 of 53, stalemate |
| Constantine | 7 | 250 | 88 s | 0.55 s | turn 189: 0 of 51, marginal defeat |

A start that sets the policy without `Game::take_over_plans` is refused: it would play, but not from the plans. `take_over_plans` comes after `human_mask` is set.

### Old saves against this opponent

A checkpoint replays the person's inputs, so another build of this policy cannot continue it. `restore` now says so (`EXPERIMENTAL_CHANGED`), both clients show it in a box, and the setup note and the manual warn of it. A damaged file gives the same words, which name that case too. Other policies keep their messages.

### Saves

**Native:** the same tool now also plays on from `429dec.sav` and `Hannibal1.sav`: 220 of 223 visits are equal, the other 3 read stack garbage in the original. With them it counts 1,033 visits, 1,002 equal. **Engine run:** eight saves played on for ten turns, with no missing local, and loaded again byte for byte (`survey_saves`).

### Engine policy

* Not in the file, and begun as in a new game: the AI's generator, the search maps, the count of a civ's units.
* In the first turn a city keeps what the file has it build until its first city phase has counted its yields.
* Version 1.1 reads the "closed" column of the first eleven terrains only (`0x4142fa`). Hannibal closes its twelfth, the Appenines, and was written for a patched program. Here that terrain is closed, as it already was for the route search; the probe is given the same byte.
* An order log of such a game does not say that the plans were taken over. The checkpoint does, by the policy's name, and it is what saves and replays use.

### Found on the way

The browser client stopped painting in Hannibal as soon as the twelfth terrain came in sight ("Artwork unavailable: terrain-11-0"), with any opponents. Both clients now load the five further terrain rows of the sheet where the Rules define sixteen terrains, as Hannibal's do. The mountains the scenario draws over that terrain (`@OVERLAYS`, Appenines) are still missing, so it looks like open ground.

### Changed expectations

`unsupported_games_are_refused_with_a_reason`: the policy's refusal of a saved game has a new text, because it no longer means every scenario. Nothing else; no golden changed.

### Left for the owner

**Everybody else's units still walk onto closed terrain**, a person's among them; the original refuses it. It concerns the scenarios whose rules close a terrain: the Fall of Rome, Hannibal and Roman Civil Wars among these four. Changing it alters older games, so it needs a switch like `LiveUnits`.

### To try by hand

1. **Open scenario**, Hannibal: the button beside "Play as:". Choose the original's AI, start, end some turns. Rome builds and marches; watch the wait.
2. Save, load, go on.
3. Open Midgard: no button, and the reason among the gaps.
4. The Fall of Rome: do the tribes come? This is what the row is for.

## Texts for the shared files

Those of the first part are registered. New with the second:

### `docs/evidence/README.md`, after the paragraph on row 9

> The [scenario visits](ai-visit-scenario.json) have the original's unit loop repeat 1,033 visits of four installed scenarios and two saves of them, begun with the plans in their files: `python3 tools/ai_visit_scenario_check.py` (`--check` regenerates it).

### `docs/evidence/mutations/README.md`

| `scenario-plans.json` | `crates/engine/src/native_ai/saved.rs` | `native_ai::tests::scenarios::a_scenario` | 31/31 |
| `scenario-closed-terrain.json` | `crates/engine/src/native_ai/step.rs` | `native_ai::tests::scenarios::a_unit` | 3/3 |

### `Makefile`

Add `tools/ai_visit_scenario_check.py` to the `py_compile` list.

### `CHANGELOG.md`, `[Unreleased]`, Added

- Both clients: the original's AI (experimental) can also be chosen in the preflight of the Fall of Rome, Hannibal, Roman Civil Wars and Constantine; the civilizations begin with the plans in the scenario's file (#117).
- The news tells a person whose unit a computer civilization has bribed (#883).

### `AGENTS.md`, after "Talks with a person"

> **Scenarios for `original-units-1`** (row 9): `native_ai::saved` takes the plans over from the file and `scenario_blocker` says why a scenario is refused. Lift a refusal only with `tools/ai_visit_scenario_check.py` on a scenario that needs it.

### `docs/scenario-engine-baseline.json`

Pinned files changed by the second part: `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`, `crates/engine/src/player.rs`, `crates/engine/src/scenario.rs`, `crates/totui/src/client/mod.rs`, `crates/totui/src/client/scenario.rs`. Not refreshed.
