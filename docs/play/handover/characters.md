# Handover: characters, and the counting of the scenario guide

For somebody who has seen nothing of this work. Written 2026-12-28. Every figure here is an *engine run*: it says how ToTEngine plays, not how the original game would.

## What there is

The complete catalogue of specialized players — these shipped characters and the `tools/player/` scenario programs — is [SPECIALISTS.md](https://github.com/diegoami/totengine-lab/blob/main/SPECIALISTS.md).

A **character** is a computer player of ours for one civilization of one scenario. It can be chosen for games that are watched, bears the sign ◊, and is never called the original's AI. It sees only what its civilization sees and pays what everybody pays. Three are offered in both clients:

| Character | What it is made of | Judged | Final test | `original-units-1` in the seat |
| --- | --- | ---: | ---: | --- |
| West Romans, the Fall of Rome (seat 1) | the original's AI, and before it `purse` and `envoys`: idle buildings sold, cities bought by Diplomats | 54 of 60 | 23 of 24 | 9 of 60, 2 of 24 |
| British, the Falklands (seat 6) | the original's AI, and before it `strike`: aircraft strike and fly home | 56 of 60 | 23 of 24 | 33 of 60, 8 of 24 |
| Carthaginians, Hannibal (seat 6) | **ToTEngine's own army** (`builtin-2`'s) with the author's plan: a `road` of five cities, and `purse` | 60 of 60 | 23 of 24 | 0 of 60, 0 of 24 |

**These judgements hold for the old order of a round.** Since correction 1099511627776 (2^40, `docs/tracks/fragments/first-city-turn.md`) each civilization's cities are worked as its turn begins, as in the original, and not at the round's end. The characters were not tuned again. Measured with both orders on 20 other seeds, 53001 to 53020: West Rome 20 wins before and 17 after, Hannibal 20 and 18; the Falklands were not measured.

The owner has decided that they stay for watched games: they do not become opponents in a game a person plays. `original-units-1` and `builtin-1` must play exactly as before, whatever is done for a character.

The whole story, with everything that failed, is [characters-plan.md](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md): section 7 West Rome, 8 the Falklands, 9 Hannibal.

## Before you begin

- **The game's files.** Everything needs your own Test of Time installation; below it is `$HOME_TOT`. The scenarios lie where [the guide](../../scenario-guide.md) says; where each comes from is in [scenarios.md](../../scenarios.md). Nothing of an installation may go into a repository, and nothing made from one but names and numbers.
- **Build:** `cargo build --release -p totui --example arena --example scenario_facts`
- **The arena** plays a scenario many times with nobody in a seat, a line of JSON a game: `target/release/examples/arena SCENARIO LINEUP SEEDS [JOBS [SHEET]]`. What a line says stands at the top of [arena.rs](../../../crates/totui/examples/arena.rs). The same commit, line-up, sheet and seed give the same game, always. If they do not, something walks an unordered set: that is a fault, and it has happened.

## How a character is made

### 1. The sheet

A small text, the way of making one that needs no code:

```text
character-1
# A remark.
scenario a2c48d421bf640a5
6 road 27 37 49 58 0
6 sells 23 24 6 14 10 3 9 11
```

The second line is the scenario's key. Each further line begins with the civilization's number. The key, and the slots of the cities for a `road`, come from

```sh
target/release/examples/scenario_facts "$HOME_TOT" Hannibal/Hannibal cities
```

`places` lists slot, name, owner, place, and what the city counts as an objective.

| Line | What it does | Code |
| --- | --- | --- |
| `road C...` | up to eight cities, in the order in which they are to fall. The seat is then played by `builtin-2`'s army and towns: it touches none before its turn, goes over the sea, and storms with everybody on one day | [road.rs](../../../crates/engine/src/ai/second/road.rs) |
| `sells B...` | improvements, by number, that are sold where they do not earn their keep; only what a city came with | [purse.rs](../../../crates/engine/src/skills/purse.rs) |
| `purse G` | the original's AI leaves G gold alone, for the plan | |
| `envoys N`, `pays P` | N Diplomats buy cities, at most P gold for each point a city counts | [envoys.rs](../../../crates/engine/src/skills/envoys.rs) |
| `strikes C` | aircraft attack at a chance of C in a hundred or better, and fly home | [strike.rs](../../../crates/engine/src/skills/strike.rs) |
| `temper A E C` | the leader's three traits. Tried; it brought nothing that could be shown | |

Without `road` the original's AI has the seat after the plan's orders. With it, nothing of that AI plays there. How a sheet is read is at the top of [character.rs](../../../crates/engine/src/character.rs).

### 2. Skills

What a line asks for is a **skill**, in `crates/engine/src/skills`: it is asked for its next order until it has none. Skills are general. A name, a place or a turn stands in the sheet, never in the code. Besides those above there are `landing` (soldiers over the sea in waves), `keep` (a unit whose death ends the game stays out of every fight) and `odds` (the chance of a battle). A new one needs tests, and a list of deliberate faults that the tests catch (`docs/evidence/mutations`, run with `tools/mutation_check.py`).

### 3. The order of work

1. **Begin with a plan that has won**, by hand or by a program ([docs/play](../README.md)), and find out what carries it: leave out one part at a time, 12 games each. For Hannibal it was the ships and the sales; archers and waves made no difference.
2. **Write down what will count, and commit it, before any judged game.** Which seeds, how many wins, and against what.
3. **Tune** on seeds kept for that, as often as you like. They prove nothing.
4. **Freeze** it: commit, and change nothing more.
5. **Judge** on 60 seeds nobody has played, once, both sides on one commit. A part stays if it brings what was asked and *chance alone* is under 0.01. If it fails, write that down and take the next hundred seeds for the next try.
6. **Final test** on 24 more, once, at the very end.
7. Then only: the sheet into `crates/engine/src/character/`, its line in `SHEETS` of `character.rs`, a paragraph in `docs/manual.md`, a game to watch in `docs/watching.md`.

Look at some games before you believe a number. West Rome's first version won by a trick, selling buildings that the computer rebuilt more cheaply; the figures did not show it.

### 4. One command for both sides

```sh
python3 tools/character_judge.py "$HOME_TOT" Scenario/Hannibal/Hannibal.scn 6 7101-7160 out/hannibal \
    --sheet crates/engine/src/character/hannibal.txt --ending 27,37,49,58,0
```

It plays the character and `original-units-1` on the same seeds and prints wins, points and chance. `--ending` is for a scenario that its author's own event ends. `--counts 5` is for the Falklands, where the other side's points decide. A shipped character needs no `--sheet`. It notes the commit it plays on, so build first and leave the checkout alone meanwhile. Use a new folder for each commit and each sheet.

On four cores 60 seeds take, for both sides together: the Fall of Rome about 10 minutes, the Falklands a few, Hannibal about 35.

## Seeds that are used up

Never judge on one of these.

| Scenario | Tuning and looks | Judged | Final |
| --- | --- | --- | --- |
| The Fall of Rome, West Romans | 1 to 24, 6001 to 6060 | 101 to 124, 6101 to 6160 | 6901 to 6924 |
| The Falklands, British | 5001 to 5012, 8101 to 8160 | 8201 to 8260 (thrown away), 8301 to 8360 | 8901 to 8924 |
| Hannibal, Carthage | 5001 to 5012, 7001 to 7036 | 7101 to 7160 | 7901 to 7924 |

The player programs and `builtin-2` have used others: 1 to 60, 1001 to 1188, 2001 to 2024, 3101 to 3624, 4001 to 4024, 7001 to 7024, 8001 to 8024, 9402. The guide uses 1 to 24. Anything from 10001 on is free.

## Checked on the new rules

On 28 December the rules changed (commit `2019d893`: ships of unusual roles, the people counted when a game begins, the first round), and nearly every scenario's games with them. Hannibal was judged after that. The two others were judged before, so their judged seeds were played once more, on `17ff6344`, which has them. This is a check and no new judgement, for the seeds were known.

| Character | Won of 60, before | Now | `original-units-1`, before | Now | Points now | Chance alone |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| West Romans, 6101 to 6160 | 53 | **54** | 7 | 11 | 46.1 to 30.0 | under 0.00001 |
| British, 8301 to 8360 | 56 | **56** | 33 | 33 | Argentina 0.85 to 3.70 | under 0.00001 |

Both hold. After a later change of the rules, do it again:

```sh
python3 tools/character_judge.py "$HOME_TOT" FallRome/ROMFALL.scn 1 6101-6160 out/rome
python3 tools/character_judge.py "$HOME_TOT" Scenario/Falklands/falkland.scn 6 8301-8360 out/falklands --counts 5
python3 tools/character_judge.py "$HOME_TOT" Scenario/Hannibal/Hannibal.scn 6 7101-7160 out/hannibal --ending 27,37,49,58,0
```

A character still holds if it does what was asked of it: West Rome 3 points more on average, the British 1 of Argentina's points fewer, Hannibal at least 30 of 60, each with *chance alone* under 0.01. If one fails, say so in the manual and tune it anew. Then look whether the games that `docs/watching.md` names still end as it says (seeds 6149, 8904 and 7158); another good seed of the same table will do.

## The guide, and how it is counted anew

[The scenario guide](../../scenario-guide.md) says for each scenario who wins it with which computer players, and names a game to watch for each win. Whenever computer play changes, its games are others, and it has to be counted again:

```sh
python3 tools/guide_again.py "$HOME_TOT" out/guide-COMMIT --lab ../totengine-lab
```

**State, 29 December 2026: not counted on the new rules.** The page and the lab's experiment 07 have the numbers from before pull request 953, and say so or name their commit. A run on `2019d893` was stopped on the owner's word after the first of the 30 scenarios, and its games were thrown away: a newer commit is to be used, and games of two commits do not mix. So it begins from nothing, with the command above on the newest `main`. `tools/guide_again.py` itself has not been run from beginning to end yet; its steps have, as separate scripts, and its counting has tests.

- It builds, plays 2,736 games (30 scenarios, 24 games for each line-up), counts, plays every game the page names once more, writes the page, brings the lab up to date and writes the list of wins for issue 896 into the folder of the games.
- **It takes 16.3 hours of computing: about 4 1/2 hours on 4 cores, 2 1/2 on 8.** With `--scenarios 1/2` and `2/2` two machines share the games; put the files into one folder and run it again without the word.
- Stopped, it goes on where it was if it is started with the same words. A folder belongs to one commit.
- It commits and pushes nothing. Look at `git diff` in both repositories first.
- **Several changes of the rules are cheaper counted once.** To see whether a change touches a scenario at all, play three seeds of each line-up on both commits and compare the lines without `seconds`.
- In Hannibal the author's event can end a game: with Hannibal's death it is lost, with the fall of Rome won. A line does not say which, so the tool names such games and asks you to look who has Rome.
- `builtin-2` has no rows yet. `tools/scenario_guide.py search HOME OUT --later` plays its line-ups.

## Where the lab comes in

[totengine-lab](https://github.com/diegoami/totengine-lab) is the public record: one JSON file an experiment, the raw games, and pages made from them by `python3 lab.py tables`. **It is public: names and numbers only, never a file, picture or text of a game.** Experiment 07 is the guide's games, 13 West Rome's character, 14 and 15 the Falklands'. Hannibal's judged and final games lie here in [`https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/data/characters`](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/data/README.md) and are **not in the lab yet**; experiment 15 is the pattern for a page of them.

`VICTORIES.md` puts plans that win first and says plainly that games of computer players among themselves are no way to win.

## The best next characters

None of these is begun, and nothing below has been measured for a character: they are guesses, with what they rest on. First look: a sheet, 12 tuning seeds, `tools/character_judge.py`.

| Scenario, seat | Why | What could go wrong |
| --- | --- | --- |
| **The American Revolution, British (6)** | Won by hand, with a [plan](../independence/strategy.md) like Hannibal's: sell in the first days, go over the sea, take named cities in an order (New York, Charlestown, Boston, Philadelphia). That is `sells` and `road`, a sheet and perhaps no code. Key `97724d687dbc1383`; by slot New York 7, Boston 8, Charlestown 31, Philadelphia 38, three points each; 24 of 34 points win | a town that loses its last citizen is gone, and its points with it; guns sail with the fleet |
| **The Fall of Rome, Byzantines (6)** | the same scenario and the same two skills as West Rome; the original's AI there wins 1 of 24 among its own kind | their war is another one, and nobody has won it by a plan |
| **World War II, Europe, Axis (3)** | `builtin-2`'s way of besieging pays there: it brought its own play from 21.3 to 27.7 points ([builtin-2.md](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/builtin-2.md)), so its army on a road has something to build on | no plan has won yet; aircraft are not `builtin-2`'s strength |
| **Bronze Age, Egyptians (5)** | the same: from 20.3 to 27.2 points | seven sides, and no plan |
| *Alexander, Macedonians (1)* | *not now:* a player's program got 7 of the 21 points it needs, for Macedonia makes too few shields | |

The first is the one I would take.

**What was tried and brought nothing**, so that nobody tries it twice: the leader's traits, garrisons in objective cities, targets for the Huns' armies, payment in steps, selling everything in the last turns (it gains about one point), two guards instead of one in every town, gold instead of soldiers in the towns behind the front, and an army of its own before the original's AI for Hannibal (1 of 12).
