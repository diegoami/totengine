# The rules a scenario asks ToTPP for: battles and cities

Branch `claude/lab-fall-of-rome`. Owner, 2026-12-27: "ToT scenarios playing like they are supposed to is the HIGHEST PRIORITY". The page for readers is [docs/totpp.md](../../totpp.md); this is the record of the first part.

**Rules.** `crates/engine/src/totpp.rs`: `NoStackKills`, `CityPopulationLossAttack`, `CityPopulationLossCapture`, and the ten defence rows. A new game asks for them by the correction 2048 where the scenario's rules have a row that differs from the original; without it nothing changes, and an older save goes on without. **Choice:** "ToTPP rules: on / off" in the start box of both clients, `--totpp=off|scenario`, `ARENA_TOTPP=off`, `totpp=off` for the seat.

**Read** in the installed library (0.18.4), and checked natively: `tools/totpp_library.py` maps it beside the unpatched original and lets it write its own patches; `tools/totpp_battle_check.py` then runs 2,680 contexts: 600 moves into battle (150 of them against ships with aeroplanes aboard), 432 attacked cities, 1,000 battles under other defence rows, 648 captures.

| Row | The library's place in the original | What was not to be guessed |
| --- | --- | --- |
| `NoStackKills` | the call of the stack kill, `0x544700` | cargo dies by the ship it is loaded on, in the order of the square, before the ship; aeroplanes and other ships' cargo stay; the order of the square is left alone, where the original sorts it after a ship is lost |
| `CityPopulationLossAttack` | `0x5447dd` | 1 is "none" and 2 "never the last"; a wall, the Great Wall, an attack from the sea still spare the city |
| `CityPopulationLossCapture` | `0x53dc0e` | the dice for an AI's last citizen are thrown before it, so the later game's luck is the same |
| The defence rows | the strengths of a battle, `0x53f6ea` to `0x5419eb` | numbers in halves in place of the original's; the AI's own judgement of a defender (`0x53f67a`) goes by them too, for it asks the same routine |

A name counts in any case, the first of two rows counts (Operation Sea Lion has two of three rows twice).

**Not looked at:** the switches of a person's `TOTPP.ini`. **Not done:** all other rows; the start box names them for the scenario.

**What it changes.** Whole games, the original's AI in every seat, seeds 1 to 24, the mode off and on, by `examples/arena.rs`. Objectives at the end; "chance" is the share of 10,000 random sign changes with a mean difference as large.

| Scenario | Civ | Median off, on | Mean difference | Chance |
| --- | --- | --- | ---: | ---: |
| The Fall of Rome | West Romans | 29, 33 | +4.8 | 0.09 |
| | Byzantines | 30.5, 39.5 | +3.9 | 0.07 |
| | Huns | 14.5, 2.5 | -6.5 | 0.11 |
| | Vandals | 7, 9 | +1.4 | 0.05 |
| Ancient Empires | Egyptians | 16, 18.5 | +2.0 | 0.006 |
| | Sea Peoples | 2, 5.5 | +3.2 | 0.02 |
| | Assyrians | 15, 13.5 | +0.5 | 0.83 |
| Constantine | Western Dyarchy | 16, 16 | +0.5 | 0.49 |
| | Eastern Dyarchy | 23, 23 | +0.8 | 0.005 |
| | Germans | 8, 10.5 | +1.3 | 0.08 |
| Hannibal | Carthaginians | 18, 18 | -0.5 | 0.32 |
| | Romans | 27, 28 | +1.7 | 0.03 |

The Fall of Rome and Hannibal ask for battles and movement alone; Ancient Empires and Constantine were measured with production and limits too. Some twenty civs were compared, so a single value near 0.05 says little. The tables stand before correction 262144.

No difference is shown there: the battles go otherwise, the war does not. (Verdicts of West Rome, best to worst: 1, 2, 6, 4, 11 off; 0, 1, 9, 5, 9 on.)

# Movement

`crates/engine/src/totpp/ways.rs`, correction 8192, under the same choice of the player. The four rows in both forms and `MovementMultipliers`; `WorldState::ways` says what a step costs along each way, and the clients' path preview takes it from the view.

**Read** in the library (`0x10018290` the rows, `0x10018330` the cost) and **checked** by `tools/totpp_movement_check.py tools/totpp_production_check.py tools/totpp_limits_check.py`: 3,520 steps of the original with the library's patches, under the rows of ten scenarios and 30 others.

| Not to be guessed | |
| --- | --- |
| The parts of a move | the least number that every N above 0 divides, over the rows that hold; `@COSMIC`'s roads are not among them unless `MovementMultipliers` puts them there |
| A way without a row | the parts divided by the first row of `@COSMIC`, rounded down: with `RailroadMultiplier, 1, 5` alone a road costs 1 of 5 |
| The order | rail, then "all squares as road", then road, then river; each has its own rate now |
| The searches | not patched: the AI and Go To plan as if a road cost one part of fifteen. Ours do the same, on purpose |

Not modelled: the library holds a type's whole movement to a byte (255 with `MovementMultipliers`, and nothing at all past 127 without). No unit type of our scenarios comes near.

# Production and trade

`crates/engine/src/totpp/production.rs`, correction 16384: `NoIncrementalRushBuy`, `ProductionCarryOver` in both forms, `LWPreserveVeterancy`, `TradeGoldMultiplier`, `TradeScienceMultiplier`. **Checked** by `tools/totpp_production_check.py tools/totpp_limits_check.py`: 400 whole arrivals of caravans, the three places where the original drops a city's shields, the workshop's, and the clearing of the city's flag, all with the library's patches in them. That buying sets the flag and that the window then refuses both orders is *static* (`0x10003d6b`, `0x10003cce`).

A person's city whose production was bought says so when it is to be changed or bought again; the next turn frees it.

# Limits and closed air

Correction 32768 (`totpp.rs`, `LIMITS`): `AICapitalizationLimit` and `ImpassableAir`, checked by `tools/totpp_limits_check.py` at the places the library patches (`0x483f0b`, `0x484a1c`, `0x54cc0f`). `PlayableTribes` is told in the start box, "Its author made it to be played as: West Romans", and nobody is refused: the seven versions of the Fall of Rome share one Rules file here, which names the West Romans alone.

**`BarbOffensiveUnitLimit`** is followed with the limits since the barbarians' cities have one at all ([land-roles.md](land-roles.md)); of our scenarios only Constantine has the row, with 120.

**Put right beside it, correction 131072** (`production::UNIT_ENDS_SHIELDS`), in new games of every kind: after a person's *unit* the original drops what is left of the shields (`0x4c748e`, reached for a person at `0x4c6b80`), as it does after an improvement. ToTEngine kept them. `ProductionCarryOver` for units still keeps them where a scenario asks for it. The native cases are the `carry` lines of `tools/totpp_production_check.py`. Computer civs and older games are as before.

## Texts for the shared registries

**docs/evidence/README.md**

> [`totpp-battle.json`](totpp-battle.json), [`totpp-battle-vectors.txt`](totpp-battle-vectors.txt) (`tools/totpp_battle_check.py`, `tools/totpp_library.py`): battles, attacked cities and captures played by the original with the installed ToTPP library's own patches in it, for thirteen rows of `@COSMIC2`. Replayed by `totpp::tests::native_battles_under_the_rows`. [Fragment](../tracks/fragments/totpp-rules.md).

> [`totpp-movement.json`](totpp-movement.json), [`totpp-movement-vectors.txt`](totpp-movement-vectors.txt) (`tools/totpp_movement_check.py tools/totpp_production_check.py tools/totpp_limits_check.py`): 3,520 steps of the original under the library's movement rows. Replayed by `movement::tests::native_movement_steps_under_totpps_rows`.

> [`totpp-production.json`](totpp-production.json), [`totpp-production-vectors.txt`](totpp-production-vectors.txt) (`tools/totpp_production_check.py tools/totpp_limits_check.py`): caravans, shields left over and veterans under the library's rows. Replayed by `totpp::tests::native_production_and_trade_under_the_rows`.

> [`totpp-limits.json`](totpp-limits.json) (`tools/totpp_limits_check.py`): when a computer's civ stops building units, and whether closed ground is asked about for an aeroplane, under the library's rows.

**docs/evidence/mutations/README.md**

> `totpp.json` (`crates/engine/src/totpp.rs`, test filter `totpp`): 26, all noticed. `totpp-ways.json` (`crates/engine/src/totpp/ways.rs`, test filter `tot`): 13, all noticed. `totpp-production.json` (`crates/engine/src/totpp/production.rs`, test filter `totpp`): 7, all noticed.

**CHANGELOG.md**, Added

> New games follow rules that scenarios ask ToTPP for: in the Fall of Rome, Ancient Empires, Constantine, Hannibal and others a beaten defender dies alone, a city keeps its citizens and a wall is worth what its author wanted, and roads, railroads and rivers carry as far. "ToTPP rules" in the start box, or `--totpp=off`, plays by the unpatched original's rules. The box names what a scenario asks for and does not get yet.

**Makefile**, `py_compile`: `tools/totpp_library.py tools/totpp_battle_check.py tools/totpp_movement_check.py tools/totpp_production_check.py tools/totpp_limits_check.py`.

**AGENTS.md**, bits of `corrections`: 2048 is `totpp::SCENARIO_RULES`, 8192 `totpp::SCENARIO_MOVEMENT`, 16384 `totpp::SCENARIO_PRODUCTION`, 32768 `totpp::SCENARIO_LIMITS`.
