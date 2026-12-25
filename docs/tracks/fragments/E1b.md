# Track E1b fragment: the strategy pass is called (#117)

The calling halves of slices E3 and E5 of [decision 0010](../../decisions/0010-unit-ai-wiring.md), for the policy `original-units-1` alone. Labels: *native probe* = the
unpatched `civ2.bak` (Test of Time 1.1) run under Unicorn; *static* = read in its disassembly, not run; *engine run* = our Rust run; *engine policy* = our own rule. No original game was run.

## What is called

`native_ai::strategy`: at the first `Order::UnitAi` of a civ's turn, `WorldState::strategy_pass` hands the world and the block to the three kernels in the original's order (`whole_pass`): drops, tables,
missions. The moves left are taken between drops and tables. Then the unit loop starts, as in the original (`0x4725c8` calls `0x505df1`; then `0x51b414`; *static*).

| Part | Source |
| --- | --- |
| The pass and its order | native probe: the 1,000 contexts of the whole routine `0x505df1` run through this call (`the_native_pass_runs_through_the_engines_call`) |
| The leader's bent (column 8 of `@LEADERS`), the landmass records, the marks and missions of the last pass | the places are *static* (track E3); the values come from the world |
| Counts, population, cities per landmass and marks stay as the civ's own pass left them at the round's close | E3's reading of the original; the first captured city of a turn still counts everybody anew (`capture.rs`, below) |
| A person's civ and the barbarians: tables and AI and plan notes only, worked out on a copy of the world, before the first computer civ's pass of a turn | **engine policy** |
| Orders the pass gives to settlers, ships, aircraft, Diplomats and caravans are put back: those kinds are `builtin-1`'s to order | **engine policy** |
| The chosen government, and cities asked for a new item: counted, not done | **engine policy** (#119 for production) |
| A settler asleep in a ship the pass disbands wakes; every other order of those kinds is put back | native for the waking, **engine policy** for the rest |
| A civ whose last settler is disbanded: counted; the endings find it after the order | **engine policy** |
| Byte `+0x0b`: whether the civ sees a hurt foreign unit, and whether a person sees an old one, by the engine's sight rule. Without a person nobody watches | **engine policy** |
| The one draw (a scenario the policy refuses) comes from the block's generator | **engine policy** |

## The brief's five decisions

1. **Only games of this policy change.** `the_other_policies_play_as_before` (three seeds each of `builtin-1` and `ai-v1`, 100 rounds, log and world fingerprints of a build before this policy) and
   `generated-campaign-v1.ctc` pass unchanged. The pass runs only from `Order::UnitAi`; the round's close keeps counts only where the block says a pass ran this turn.
2. **Every civ's tables; a person's civ otherwise untouched.** `a_persons_civ_and_the_barbarians_get_tables_and_nothing_else` compares every unit, city, government, treaty, tile and count of theirs before
   and after; `the_others_tables_are_worked_out_once_a_turn` shows that a landmass's policy sees the person's units.
3. **Governments and production asks ignored and counted**: `governments_and_production_are_left_to_builtin_1`. In the campaigns below 2,331 governments and 722 asks.
4. **Disbanding and upgrading stay on**: `old_units_are_disbanded_or_upgraded_and_counted`, and the next section.
5. **The digest** covers every civ's tables and notes (before: the policy's civs) and the turn of the others' tables: `the_fingerprint_covers_the_tables_of_all`. The unit marks and missions were in it. No save,
   checkpoint or client change.

## The campaigns, three ways

*Engine run*: Original Rules, `NewGameConfig` defaults (80 x 50, 5 civilizations, difficulty 2), seeds 1 to 8, to the 2020 date limit (520 rounds); "before" is `main` at `5ba487e`. All civs of a game have one
policy, so this compares games, not opponents. Sums over eight games; no claim about strength. The first two columns reproduce track E1's table.

| Sum over 8 games, at the end | `builtin-1` | `original-units-1` before | after |
| --- | --- | --- | --- |
| Civilizations alive (of 40) | 26 | 36 | 33 |
| Cities | 399 | 407 | 418 |
| Population (city sizes) | 1,577 | 1,568 | 1,575 |
| Advances known | 642 | 908 | 847 |
| Cities that changed hands | 497 | 409 | 388 |
| Fighters and defenders alive | 2,986 | 2,629 | 2,073 |
| ... of them in cities | 708 | 718 | 638 |
| **... standing in the open for 20 rounds** | 20 | 652 | **402** |
| ... with orders 1 (Fortifying) | 0 | 1,819 | 88 |
| **... with orders 2 (Fortified)** | 0 | 0 | **1,229** |
| Settlers alive | 129 | 107 | 102 |
| Cities without a unit at the end | 0 | 0 | 3 |
| Cities without a unit, summed over all rounds | 2,605 | 4,915 | 3,993 |
| **Visits cut off** | | 211 of 727,418 | **58 of 635,561** |
| Attacks; cities entered | | 3,717; 441 | 3,623; 487 |
| Seconds to play (four games at once on four cores, other work beside them) | 981 | 700 | 496 |

After: 18,669 passes, 73,697 go-to orders given (those to `builtin-1`'s kinds included), **976 units disbanded, none upgraded** (upgrading needs a fortress, and nobody builds one), none
brought up for a drop, no missing local, no exit to unported code. All eight games replay from the order log to the same world and from the checkpoint to the same bytes.

| Round | Army: `builtin-1` / before / after | Disbanded so far | Cities that changed hands: `builtin-1` / before / after |
| --- | --- | --- | --- |
| 100 | 349 / 376 / 327 | 0 | 18 / 34 / 29 |
| 200 | 1,028 / 1,192 / 998 | 4 | 177 / 132 / 116 |
| 300 | 1,625 / 1,678 / 1,523 | 76 | 417 / 271 / 230 |
| 350 | 2,010 / 1,939 / 1,859 | 145 | 465 / 316 / 265 |
| 400 | 2,400 / 2,202 / 2,087 | 201 | 489 / 341 / 300 |
| 450 | 2,691 / 2,381 / 2,063 | 522 | 497 / 378 / 333 |
| 500 | 2,923 / 2,582 / 1,997 | 929 | 497 / 403 / 367 |
| 520 | 2,986 / 2,629 / 2,073 | 976 | 497 / 409 / 388 |

**Does a defence collapse?** No civ of these games lost its defence to disbanding: the pass never disbands the last unit of a city. But an army can shrink within a few turns, when an advance makes most
of it old at once. Every civ that disbanded 40 units or more within 32 turns (units counted per civ in a separate build of the same games, same fingerprints), and the clearest case of harm, seed 4:

| Seed, civ | From turn | Disbanded in 32 turns | Army, before and after | Cities | Cities lost and won meanwhile |
| --- | --- | --- | --- | --- | --- |
| 1, civ 3 | 496 | 206 | 229 to 41 (30 rounds), 73 at the end | 25 to 25 | none |
| 6, civ 3 | 428 | 220 | 253 to 100 (30 rounds), 249 at the end | 26 to 26 | none |
| 2, civ 2 | 431 | 81 | 246 (round 400) to 201 (round 450) | 29 to 29 | none |
| 2, civ 3 | 484 | 77 | 86 (round 450) to 58 (round 500) | 25 to 25 | none |
| 2, civ 5 | 309 | 48 | 106 (round 300) to 112 (round 350) | 17 to 17 | none |
| 3, civ 1 | 467 | 48 | 60 to 24 (30 rounds), 27 at the end | 10 to 11 | 2 lost, 3 won |
| 3, civ 4 | 453 | 40 | 88 (round 450) to 87 (round 500) | 22 to 25 | 3 lost, 6 won |
| **4, civ 5** | 483 | 25 | 37 to 20 (20 rounds), 30 at the end | 19 to 19 | **7 lost, 7 won** |
| **4, civ 3** | 488 | 16 (6 settlers) | 25 to 20, 17 at the lowest | 15 to 13 | **7 lost, 5 won** |

In seed 4, 15 cities changed hands in the last 40 rounds, 2 in the game before this change. After round 300, 158 cities changed hands in all eight games (138 before this change, 80 with `builtin-1`). Whether
disbanding causes the difference cannot be told from eight games, but a gap of a few turns can cost cities between neighbours at war. That speaks for production (#119) next.

## Corrections to decision 0010 (and to the fragments)

1. **Slice E5's "restart" case does not arise in generated games:** 0 ends of a civ were asked for in 18,669 passes; `check_endings` is always first.
2. **The original does not run the pass for dead civs** (*static*: `0x4745bf` tests the alive mask before `0x4725c8`), and nothing clears a dead civ's tables per landmass. Ours stay too until a new tribe's first turn.
3. **`WorldState::capture_city`'s refresh (`capture.rs`) also counts every civ anew**, not only the round's close. City counts, population and cities per landmass are then current instead of each civ's own last
   ones. `capture.rs` is not this track's; the marks are not touched there.
4. **Notes are kept for a person's civ too**, with their ageing: the tables part counts founding notes among them. Nobody else reads them.
5. **The hop of a paratrooper and a disbanding write the tile's unit bit.** `asking_live_units` now keeps a bit that the pass changed and puts back all others.
6. E1's "known weakness: garrisons are never Fortified" is gone; "a village between two rivals" stays.

## What the next slices need

* **#119 (production):** `StrategyReport::asks` in `native_ai::strategy::run_pass`, in the original's order; and it is what replaces disbanded units.
* **Governments:** the liked words `0x5f7372` come from the city pass `0x4709d1`, not ported. `MissionCall::Government` is where to apply them.
* **E4, E8 to E10 (settlers, Diplomats, caravans, ships, aircraft):** opening a kind in `native_kind` also lets the pass's orders for it stand; nothing else is to do here.
* **E6:** `CivPlans::notes` are read by the close part of each pass, so notes written elsewhere take effect the next turn.
* **E7:** `human_wonder_range` needs `NativeAi::tables[..].wonders`; a person's are kept now, from the first computer civ's pass of the turn.
* **E11:** the viewer and the person's civ are the lowest human civ.

## Integration levels (owner's supplementary rules, 1)

| | Strategy pass `0x505df1` |
| --- | --- |
| A specification identified | no reference text consulted |
| B original behaviour established | yes, native (tracks E3, E5); network game and several maps not tested |
| C independent Rust | yes |
| D checked against original execution | yes, by part and whole; the whole through the engine's own call |
| E called by the engine | yes, by `Order::UnitAi`; partly for its effects: governments, production asks and orders of `builtin-1`'s kinds are not applied |
| F exercised in an ordinary game | yes, 8 campaigns to the date limit. Not exercised there: drops, upgrades, the scenario branch |
| G exposed in the client | no: slice E11 |

The references contributed nothing; neither was opened. Existing Rust found wrong: nothing.

## `docs/evidence/README.md`

In "The strategy pass's tables" and "The strategy pass's missions", replace "**Not wired.**" by "Called for the policy `original-units-1` (`engine::native_ai`, track E1b)."

In "The policy `original-units-1`", append:

> Track E1b calls the strategy pass (`native_ai::strategy`); the golden was made again. The 1,000 native contexts of the whole pass run through the engine's own call. [Numbers](../tracks/fragments/E1b.md).

## `docs/evidence/mutations/README.md` (table rows)

| `native-ai-strategy.json` | `crates/engine/src/native_ai/strategy.rs` | `native_ai::strategy::tests` | 46 |
| `native-ai-strategy-block.json` | `crates/engine/src/native_ai.rs` | `native_ai::strategy::tests` | 4 |
| `native-ai-strategy-bits.json` | `crates/engine/src/native_ai/frame.rs` | `native_ai::strategy::tests` | 2 |
| `native-ai-strategy-turn.json` | `crates/engine/src/turn.rs` | `native_ai::strategy::tests` | 2 |
| `native-ai-strategy-leader.json` | `crates/engine/src/restart.rs` | `native_ai::strategy::tests` | 3 |

All 57 are killed. Track E1's four lists (`native-ai*.json`, 123) and `strategy-missions-whole.json` (6) were run again and are killed too; for E1's four the filter is now `native_ai::`. Two breakages of
`native-ai-frame.json` ("its own civ notices it too", "the ocean may be landed on") had come to survive, because the pass changes the situations that caught them; `the_kernels_are_told_the_truth` now asserts both
directly. The other lists of `strategy_tables.rs` and `strategy_missions.rs` were not run again: only comments and one `pub(crate)` changed in those files, their texts still match, and their replays pass.

## `AGENTS.md`

In "**The original unit AI plays**", replace "its turn-start strategy pass is ported whole (`engine::strategy_tables`, `engine::strategy_missions`) and **not called**;" by:

> its turn-start strategy pass (`engine::strategy_tables`, `engine::strategy_missions`) is called from `native_ai::strategy`: for a person's civ and the barbarians it gives tables and touches nothing else, and it
> disbands old units that nothing replaces until #119;

## `CHANGELOG.md`

Replace "- Research: the original AI's turn-start strategy pass, whole (…) checked against the original and not yet used by the game." by:

> - The experimental policy `original-units-1` runs the original AI's turn-start strategy pass (#117): garrisons stand fortified, units are sent where they are asked for, and obsolete units are disbanded or upgraded.

## `docs/scenario-engine-baseline.json`

Pinned files this track changed: `crates/engine/src/turn.rs` (the round's close keeps the counts of civs whose own pass ran this turn; without the policy's block the code does what it did). No file under `scenario/` changed.
