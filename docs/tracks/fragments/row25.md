# Row 25: Fall of Rome as West Rome (#875, #874, #876)

Row 25 of `docs/codex-goal.md`. Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) under Unicorn; *static* = read in its disassembly; *file* = read in the installed files; *engine run* = our Rust;
*lab report* = seen by the lab in the running original with ToTPP; *engine policy* = our choice. No original game was run here, and the lab's private saves were not at hand.

## #875: which word ends a scenario

The original has two words that we took for one (*native probe*, `tools/scenario_deadline_check.py`: 1,500 contexts and all 46 installed files, each through the loader's fragments, the briefing and the date test for the turns 0..700):

| Word | In the file | Meaning | Written by (*static*) |
| --- | --- | --- | --- |
| `0x60764c` | @672, every file | the turn the first spaceship was launched, -1 before; from then on a turn is one year | a new game (-1), the launch `0x551eb9` |
| `0x5f5ea8` | @88 of the scenario parameters, files with flag 0x40 or 0x80 | Maximum Turns; 0 for none | the scenario editor `0x522964`; every other file clears it (`0x46d730`) |

- **The briefing's end** is the date of turn `0x5f5ea8`, or the number 2000 without a limit.
- **A scenario ends when the turn counter reaches the limit**, right after the round close: the last turn played is the one before. Five turns earlier comes `SCENARIOENDS`. A limit already passed never ends anything.
- **An ordinary game, and a scenario without a limit**, warn in the year 2000 and end in 2020.
- Every installed file has -1 at @672. The limits: Fall of Rome 111 ("Mar 476", as the *lab report* says), Hannibal 204, Roman Civil Wars 164, Constantine 189, AE 1200 BC 150, Midgard 600, Warring States 605.

**What changed.** `tot_kit::CalendarSettings::turn_limit` is now `launch_turn` (the calendar always used it rightly) and there is `maximum_turns`. `WorldState::scenario_limit()` gives the limit, `WorldState::briefing_end()` the date.
Both clients show the span before a scenario starts: "Dec 429 to Mar 476".

**For #856 (lab stream), `victory.rs` is unchanged.** `Game::after_round` returns before the date test whenever flag 0x80 is set, and gives `date_step` a limit of 0. To end scenarios as the original does: drop `|| flags & 0x80 != 0` from that early return and pass
`self.world.scenario_limit().unwrap_or(0)` as the third argument of `date_step`. `ScenarioWarning` and `ScenarioEnd` are then reached. A file whose parameters are not located gives 0 and goes by the years.

## #874: a save of a scenario is not a scenario file

*Native probe*, `tools/scenario_resume_check.py`, 2,000 contexts through the writer, the loader and the round:

- "Save as scenario" sets flag 0x40, every other save clears it. So a scenario file says 0x50 or 0xd0, a save of the game 0x80. All 46 installed files agree with their suffix (*file*).
- The loader treats both alike (0x40 or 0x80 leaves 0x80; 0x40 also clears 0x10 and never stays) and resumes at the player's civ. What differs is that beginning a scenario sets the restart word `0x5d4fa0`: the player's turn-start step and the round's events then run.
  After loading a save neither does.
- The loader goes on with the events in the save, their marks included; it reads the file beside it only if the save has none (*static*). `SCENARIOLOADED` is asked after every load (*static*).

**What the engine does now.** `resume_blocker` refuses scenario files (0x40) and lets saves of the game (0x80) pass; the client's entry `scenario_initialized_current` then uses the saved view. Tiles, units, cities and movement are the save's: for `Scenario/FallRome/429dec.sav` 3,515 tiles, 321 units and 124 cities.
321 is the number the lab decoded from its own save, where the engine had shown 194. One-time events that have happened stay happened.

| Installed save | Now |
| --- | --- |
| Fall of Rome: `429dec`, `810001`, `EDITEST`, `EDITEST2`, `T4PAIR_A`, `T4PAIR_B`, `Va_Auto`; `Hannibal/Hannibal1.sav` | resume, with the saved view |
| `ORACLE1.SAV` (in the root, apart from its event file) | refused: the save carries 64 events, the file beside it none |
| `Hannibal/Ha_Auto*.SAV`, `Midgard/Oc_Auto*.SAV` | refused: event flags (`@INITFLAG`) in the save are not read |
| `ToT_AE-1200BC/Ag_Auto.SAV` | refused: a road multiplier other than 3 |
| Warring States (0x33) | refused: ToTPP's sections and script state are not read |

Also refused by name: `@AND`, `DELAY`, and events that differ in number or kind from the event file.

**Movement.** `civ2.bak` counts a spent byte in thirds. ToTPP counts in the parts its multipliers in `@COSMIC2` need: 15 a move in Fall of Rome (*file*: its autosave holds 15, 30, 45, 60 and road steps of 5). A scenario's save is read in those parts.
*Engine policy*: rounded down to thirds, but a unit that can still move keeps one. The 123 West Roman garrisons that the scenario file left at 3 of 15 so have two thirds of a move.

**Limits.** Only the kind and number of the saved events are compared, not their texts. The stricter entry for measured saves (`scenario::phase::saved_human_entry`, the staged recipes) still refuses every scenario, because it was measured on ordinary games. Ordinary saves keep the older rule for events: a one-time event that has happened can happen again (`Fantasy/Ya_Auto.SAV` has three). After the first order the engine's own sight takes over, as for every save.
The lab's save itself could not be tried; what it alone can show is that its first playable turn opens as the installed `429dec.sav` does.

## #876: the barbarians' ransom

**What the original does** (*native probe*, `tools/barbarian_unit_check.py`: 3,300 runs of the whole barbarian unit AI `0x509a51` on synthetic maps, 297 ransoms asked among them; its numbers agree with the *lab report*):

- A barbarian unit weighs its eight neighbours in turn. The first that is a city of another civ **without a unit in it** ends the search: the unit is about to take it, and that is when the demand comes. The unit is a fighter (role below 5) on land whose type may take cities.
- **Amount**: half the owner's treasury, at least 50 and at least 25 a citizen. The citizens are those of the city *nearest to the unit*, which need not be the one threatened. For the strongest civ (rank 7) with more than four cities after the year number 200 it is the whole treasury rounded down to hundreds;
  if that is below 1,000, one gold more than the civ has. So 9,919 gives 9,900 and 9,688 gives 9,600, as the lab saw.
- **Asked** (`RANSOMCITY`) is only a person who has that much. A computer civ is never asked and never pays; its city is taken.
- **"Do your worst!"**: the unit walks in. **Pay**: the gold goes, and every barbarian stack on the 20 tiles around the city is removed. Others can still come in the same round.
- The tribe in the box is line `(5x + 3y) mod count` of `@BARBARIANS` in `City.txt`, by the city's place (*static*): Jutes for Eburacum, Bulgars for Lindum, as in the *lab report*.

**What the engine lacked.** Its barbarians never acted at all, and `occupation_entry` refused civ 0 as a captor. So the row brings the barbarians' turn: their unit AI (`barbarian_unit.rs`), its loop at the head of the round (`barbarian_turn.rs`, *static*), and captures by civ 0.

**In Fall of Rome** (*engine run*, fresh `ROMFALL.scn` as West Rome, first End Turn): a ransom for Eburacum, then for Lindum, the two cities of the lab report, in its order. The amounts follow the treasury, which differs by the luck of the seed: 8,500 and 8,300 with most seeds, the lab's own 9,900 and 9,600 with seed 6. One seed of nine brings a third demand, for Deva.

**From the running original's own save** (*engine run*, `Scenario/FallRome/429dec.sav`, turn 0, End Turn without an order, every ransom refused, seeds 1 to 7): always Eburacum first, for 9,400 or 9,600, then Lindum, for 9,200 or 9,400; two seeds add Deva, one a second demand for Lindum.
The lab saw 9,900 and 9,600. The rule is not the cause: the save holds 9,919 gold, and that gives 9,900. Our treasury is smaller when the question comes:

1. During turn 0 the engine's rival civs take one or two Roman cities, for 198 and 165 gold of loot. In the *lab report* nothing of the kind happened before the demand. These are `builtin-1`'s moves, not the original AI's.
2. The engine closes the round with every civ's upkeep and city pass, 83 to 92 gold here, before the barbarians move. The original runs a civ's own at its own turn start (`0x4725c8`), so Rome's comes after the barbarians, who are civ 0.

Nothing was tuned to match. The second cause is the engine's order of a round, older than this row; to change it changes every game. That seed 6 gives 9,900 and 9,600 from a fresh `ROMFALL.scn` is luck.

**Both answers from one position** (*native probe*, 1,000 positions, each run refused and paid): refused, no gold and no stack changes and the unit's order is the step into that city; paid, the owner's gold falls by the amount, the barbarian stacks of the 20 tiles are handed to the routine that removes them, and the unit's turn is over.
What the capture then does is the evidence of `capture.rs`. **Checkpoint**: saved with the question open, restored in another process and answered, both games play on byte for byte as the uninterrupted ones (`crates/engine/tests/ransom_replay.rs`).

**A game has to ask for it.** `Command::WakeBarbarians` (journal word `wake-barbarians`) starts their turns from the next round on. Games and journals without it play as before, byte for byte. Both clients send it with the first End Turn of a person's game in which barbarian units exist.
**This changes how such games play**, generated ones too: barbarians now march, spoil land and take cities.

**For headless callers and the lab stream:**

1. `session.may_wake_barbarians()`, then submit `Command::WakeBarbarians` once, in the person's turn. `barbarians_move()` says whether it was done. (Staged-round recipes refuse it.)
2. During the round `phase()` turns to `Phase::Human` with `decision: Some(Decision::Ransom { id, city, gold })`. `advance` does nothing meanwhile, and every other command but Retire is refused.
3. Submit `Command::AnswerRansom { decision: id, pay }` (journal `ransom <id> pay|refuse`); the phase is `Opponents` again.

`crates/totctl/src/mcp_agent.rs` is the lab stream's file. Its `match` over the decisions is exhaustive, so it got one arm that shows a ransom; it cannot be reached, because the adapter has no command to wake the barbarians. To offer it to agents the adapter needs the two commands.

**Engine policy** (small, reversible): the draws come from the world's gameplay generator; a refused step ends the unit's turn; a city the barbarians take builds what a computer captor's city does here.
**Not modelled:** barbarian aircraft and submarines rest; the notice of a landing (`BARBARIANSLAND`) is not shown; the engine tells a person nothing new when a city falls; how the original's own barbarian cities choose their production.

| Integration level | #875 | #874 | #876 |
| --- | --- | --- | --- |
| A specification identified | the editor's dialog (*lab report*) | none | `RANSOMCITY` in `Game.txt` |
| B original behaviour established | yes, native probe | yes, native probe | yes, native probe; the loop static |
| C independent Rust | yes | yes | yes |
| D checked against original execution | 1,500 contexts, 46 files | 2,000 contexts, 46 files | 3,300 contexts |
| E called by the engine | the calendar, the preflight; the ending is #856's | every new scenario session of the clients and headless callers | where a session asks: both clients do |
| F exercised in an ordinary turn or game | the client's scenario start | installed saves, an end of turn, a checkpoint | Fall of Rome's first round, generated games of 260 rounds |
| G exposed in the client | "Dec 429 to Mar 476" | "Resumes the saved turn ...", or the reason why not | the box, in the installation's words |

## Expectations that changed

None. No golden changed, no assertion was weakened. `CalendarSettings::turn_limit` is renamed in the tests that name it.

## Saves

No format and no version changes. Checkpoints of ordinary saves, generated games and scenario files load as before. One that an older build began from a **save of a scenario** says `mode fresh-turn` and restores so: tried with a checkpoint that `1546aa3` made from `T4PAIR_A.SAV` (turn 2, byte for byte the same again).
A new game from such a save resumes. `HumanSession::scenario`, the entry without an initializer, keeps the older rule, because its checkpoints do not say which start they had.
A journal without `wake-barbarians` replays without barbarian turns; the new words are read only by this build and later ones.
`maximum_turns` is not in the world's checksum, so that no checksum moves; a scenario session is bound to its file's bytes anyway.

## Not tested

Barbarian ships landing in a real scenario;
A running original game; the lab's private save; ToTPP itself; multiplayer files; what follows an end by the limit (#856).

## To try by hand

Both clients, **Open scenario**: `FallRome/ROMFALL.scn` shows "Dec 429 to Mar 476". Then `Scenario/FallRome/429dec.sav` as West Romans: the preflight says it resumes the saved turn; the map shows only what the save knows, and six units have no movement left.

The ransom: `FallRome/ROMFALL.scn` as West Romans, End Turn at once. The Jutes ask for Eburacum; refuse, and the Bulgars ask for Lindum; pay. Save while the box is open, load again: the box is back.

## Registry texts: what is new

The texts of #875 and #874 below were applied with the first part (`0a4dbe4e`). New with the second part are only those of #876: the section "The barbarians' unit AI and the ransom", the mutation lists `barbarian-unit.json` and `barbarian-turn.json`, the last line for the changelog, `tools/barbarian_unit_check.py` for the `Makefile`,
the stale pins, and the last sentence of the log line.

## `docs/evidence/README.md`

In "Original calendar and leader technology groups", replace "The signed word file @672 / RAM `60764c` bounds the calendar's effective turn when nonnegative; subsequent elapsed turns add one raw year each." with "The signed word file @672 / RAM `60764c` is the turn of the first spaceship launch (`0x551eb9`), -1 before;
from it on each turn adds one raw year. It is no limit (#875, §The end of a scenario)." After that section add:

> ### The end of a scenario (#875)
>
> [`scenario-deadline.json`](scenario-deadline.json), [`scenario-deadline-vectors.txt`](scenario-deadline-vectors.txt) and [`scenario-deadline-files.txt`](scenario-deadline-files.txt) retain 1,500 contexts and the 46 installed files, each through the loader's fragments, the briefing and the date test
> `0x473e70` for the turns 0..700. Maximum Turns is i16@88 of the scenario parameters (`0x5f5ea8`), in files with flag 0x40 or 0x80; 0 is none. The briefing prints its date, or the number 2000; the game ends when the turn counter reaches it. Replayed by `native_scenario_deadline_vectors` and, on the
> installed files, by `installed_scenarios_end_where_the_original_ends_them`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_deadline_check.py --report docs/evidence/scenario-deadline.json --vectors docs/evidence/scenario-deadline-vectors.txt --files docs/evidence/scenario-deadline-files.txt
> ```

In "Saved round position", replace the item "scenario files, because their start goes through the scenario routine `0x4639bf`, which is not decoded for this;" with "scenario files (flag 0x40), because beginning one sets the restart word `0x5d4fa0`, and the turn-start step runs;", and after the section add:

> ### Saves of a running scenario (#874)
>
> [`scenario-resume.json`](scenario-resume.json) and [`scenario-resume-vectors.txt`](scenario-resume-vectors.txt) retain 2,000 ways of a game through the writer (`0x45f9aa`: 0x40 only for "Save as scenario"), the loader (`0x4615b4`, `0x461d10`), the end of a scenario's start (`0x4189d4`) and the round's guards
> (`0x4744ed`, `0x474b62`). `0x4639bf` loads both kinds. The report also lists each installed file's kind, its events' marks and its units' spent bytes. The save's `EVNT` block stands 340 bytes after the scenario parameters (or their place); record word +0 names the trigger, +4 bit 0x20000000 a one-time event that has
> happened. Replayed by `native_scenario_resume_vectors`; installed saves by `crates/engine/tests/scenario_save_install.rs`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_resume_check.py --report docs/evidence/scenario-resume.json --vectors docs/evidence/scenario-resume-vectors.txt
> ```

After "Round-end barbarian arrivals", or at the end, add:

> ### The barbarians' unit AI and the ransom (#876)
>
> [`barbarian-unit.json`](barbarian-unit.json) and [`barbarian-unit-vectors.txt`](barbarian-unit-vectors.txt) retain 3,300 runs of the whole `0x509a51`: removal at the map's edge and far from cities, garrisons, leaders, the weighing of the eight neighbours, pillage, ships that land, attack or sail, and 297 ransoms with both answers.
> [`barbarian-ransom-vectors.txt`](barbarian-ransom-vectors.txt) holds 1,000 positions with a ransom, each run with both answers, and is replayed by `native_ransom_pairs`. Aircraft (`0x50b725`) and submarines (`0x50c6d0`) are not run. The unit loop `0x51b414` is static. Replayed by `native_barbarian_unit_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/barbarian_unit_check.py --report docs/evidence/barbarian-unit.json --vectors docs/evidence/barbarian-unit-vectors.txt --pairs docs/evidence/barbarian-ransom-vectors.txt
> ```

## `docs/evidence/mutations/README.md`

| `scenario-deadline.json` | `crates/engine/src/calendar.rs` | `calendar` | 10 |
| `scenario-save.json` | `crates/engine/src/scenario.rs` | `scenario_save` | 23 |
| `scenario-save-events.json` | `crates/engine/src/events.rs` | `scenario_save` | 2 |
| `scenario-save-records.json` | `crates/tot-kit/src/saved_events.rs` | `scenario_save` | 7 |
| `scenario-save-start.json` | `crates/engine/src/human.rs` | `scenario_save` | 2 |
| `barbarian-unit.json` | `crates/engine/src/barbarian_unit.rs` | `native_barbarian_unit` | 45 |
| `barbarian-turn.json` | `crates/engine/src/barbarian_turn.rs` | `barbarians` | 8 |

## `CHANGELOG.md` (Unreleased)

- **Scenarios**: both clients show the date a scenario ends on ("Dec 429 to Mar 476"); the limit is read from the scenario's own parameters (#875).
- **A save of a scenario you were playing resumes** (#874): your map, your units' movement and the events that have happened come from the save. A save that cannot resume says why. Older checkpoints load as before.
- **The barbarians act** (#876): they march, attack, spoil land, take cities, and ask a person for a ransom before they walk into an undefended city, in the original's words. Games saved before this play on without them until the next End Turn.

## `Makefile` (`py_compile` list)

`tools/scenario_deadline_check.py tools/scenario_resume_check.py tools/barbarian_unit_check.py`

## `docs/scenario-engine-baseline.json`

Stale after the second part (the first part is refreshed): `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/movement.rs`, `crates/engine/src/player.rs`, `crates/totui/src/client/mod.rs`, `crates/totui/src/client/routes.rs`.
Not refreshed; `test_scenario_inventory.py` fails for that alone.

## `docs/codex-goal.md`, `docs/tracks/STATUS.md`

Row 25: done with this merge. Log line: "Row 25, first part: the end of a scenario is read from its Maximum Turns and shown before it starts; a save of a scenario being played resumes with its own view, movement and events. The barbarians have their turn as in the original and ask a person for a ransom."
