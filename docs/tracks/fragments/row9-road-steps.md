# Row 9: scenarios where a move is not three road steps (AE 1200 BC)

Branch `claude/row9-original-ai-clients`. No format or version change. Labels as in the [row 9 fragment](row9.md). No original game was run.

## The difference

The original counts movement in road steps: the first row of `@COSMIC` (byte `0x5f5eb8`) says how many make a move, 3 in most games, 4 in AE 1200 BC, 2 in the scenarios of China. The engine counted in thirds whatever the row said. With 4 a step along a road cost a third of a move instead of a quarter, with 2 a third instead of a half. That held for everybody, and it is why the original's AI was refused there.

## Here

* `WorldState::movement_parts`: the parts of a move that `moves_left`, allowances and costs are counted in. **Three, as always, unless the game asks:** bit 2 of `corrections` (`corrections 2`, or `3` together with the spent attackers). `original-units-1` counts so from its start in a scenario.
* The byte is read in 78 places of the original (static). In the engine a dozen places had a fixed 3: the allowance and its rounding, the costs, the partial attack and what an attack costs, Pikemen, landing, spies, pillage, fuel and Go Home, the barbarians, and the unit AI's "one step less than a move" for an attack (`0x54e37b`). The ported kernels of the unit AI, the searches and the missiles took the number as an input already.
* The refusal is lifted for scenarios. **AE 1200 BC can be played and watched against the original's AI, from every seat.** Generated games with other Rules stay refused: nobody has such Rules, and nothing asks.
* The watching mode and a civ born later in a game made their players in places of their own, with the old refusal; the second would have left the civ without a player, silently. Both go through `AiPolicy::player_in` now.
* Automate Settler works in such games too, when they are new.
* Both clients show the parts ("Moves: 1 1/4") and plan paths with them.
* Not lifted: a save of such a scenario (`Ag_Auto.SAV`) still begins with a fresh turn, and so not against this policy.

## Evidence

* **Native**, `tools/road_steps_check.py`: 800 whole movements `0x568da2` and 1,360 steps of the move routine with 1, 2, 4 and 5 road steps to a move. Replays `native_road_steps_allowances` and `native_movement_step_vectors`: all equal.
* **Native**, `tools/ai_visit_scenario_check.py`, now with AE 1200 BC: 140 of its 142 visits are equal in every run, draw and what they leave elsewhere. The two others: one reads stack garbage in the original, one differs in the tiles counted as seen. Neither is about movement. In all seven games 1,178 of 1,208.
* **Native, the same check with the number changed** (`TOTENGINE_ROAD_STEPS`), all five scenarios for 40 turns: with 2, 957 of 984; with 4, 1033 of 1097; with 5, 1034 of 1078 visits equal. Most of the differences are the derived "who has noticed this unit" (decision 0010, point 7), then stack garbage; none is in what a step costs.
* Mutations: `mutations/road-steps.json` 11 of 11 killed, `mutations/spent-attacker.json` 11 of 11.
* `installed_scenarios_are_watched`: the five scenarios with nobody in them, three rounds each; every living civ has a player, no local is missing.
* `a_scenario_counts_movement_in_its_road_steps`; `installed_scenarios_begin_play_and_load` and the preflight test take AE 1200 BC in.

## AE 1200 BC watched to its deadline

*These games had the fault of the remark in the unit table ([row9-watched.md](row9-watched.md)); a seed ends otherwise now. Speed, stalls and missing locals are not touched by it.*

**Engine run**, release build, `original-units-1` in every seat, 151 rounds to turn 152, other work on the same 4 cores. No panic, no stall, no local missing, every living civ with a player.

| Seed | Cities at the deadline, turn 150 | Mean turn | Slowest |
| --- | --- | --- | --- |
| 1 | 45 / 28 / 0 / 14 / 31 / 24 / 9 | 0.37 s | 0.59 s (turn 140) |
| 2 | 4 / 14 / 0 / 48 / 38 / 26 / 6 | 0.18 s | 0.30 s (turn 45) |
| 3 | 22 / 20 / 0 / 23 / 47 / 36 / 7 | 0.30 s | 0.43 s (turn 141) |
| 4 | 7 / 37 / 0 / 0 / 51 / 29 / 11 | 0.23 s | 0.37 s (turn 147) |
| 5 | 1 / 42 / 0 / 0 / 54 / 29 / 3 | 0.24 s | 0.38 s (turn 27) |
| 7 | 4 / 0 / 0 / 71 / 37 / 26 / 15 | 0.22 s | 0.39 s (turn 130) |
| 11 | 3 / 33 / 14 / 18 / 48 / 31 / 2 | 0.25 s | 0.38 s (turn 131) |
| 23 | 18 / 0 / 0 / 57 / 39 / 28 / 8 | 0.32 s | 0.50 s (turn 143) |

Cities of the Sea Peoples / Babylonians / Hittites / Assyrians / Egyptians / Greeks / Minor Powers. They begin with 1 / 19 / 19 / 16 / 27 / 15 / 16.

## To try by hand

Open scenario, AE 1200 BC, the original's AI; a unit with one move goes four tiles along a road. The same in a game saved earlier: three.

## Texts for the registries

* `CHANGELOG.md`: "AE 1200 BC can be played against the original's AI. New games of scenarios with another number of road steps to a move than three count movement in those steps."
* `docs/evidence/README.md`: "Road steps (`road-steps.json`, `tools/road_steps_check.py`): movement with 1, 2, 4 and 5 road steps to a move, replayed by `native_road_steps_allowances` and `native_movement_step_vectors`."
* `docs/evidence/mutations/README.md`: `road-steps.json`, `crates/engine/src/movement.rs`, test `movement::tests::native`.
