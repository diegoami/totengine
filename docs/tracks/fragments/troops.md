# Troops near a neighbour's cities, and its envoys sent home (correction 2199023255552, 2^41, `parley::troops::TROOPS`)

New games against the original's AI, ordinary ones and scenarios. Only civs that the original's AI runs do this; it is asked per civ. Older saves and recordings play as before.

## What a player meets

* **At peace**, with land units within two squares of a neighbour's city (the twenty squares about it): the neighbour first warns (`INTRUDER`). If troops are there again it demands that they leave (`VIOLATOR`). The box names the city, and says which unit would go to which city of the player's before the answer.
* **Yes**: they go to the player's nearest city. A unit with no city to go to on its map stays. If none can go, the neighbour only likes the player less.
* **No** is war. A Democracy's Senate brings the government down for it, a Republic's in one case of two, unless the scenario has no Senate. Esc is no answer there.
* **Without a treaty** the neighbour says now and then that it sees them (`ADMIRECITY`, `NEARCITY`), and may mean to end a cease-fire. Any troops near its cities sour its mood a little in each turn.
* **In a talk** without a treaty it asks for their withdrawal (`PLEASECITY`); that has no effect.
* **An envoy**: a unit that steps at a lone Diplomat or Spy near a city of the player's, whose civ has a cease-fire or a peace with them, may send it home, attack it or leave it (`EXPEL`). Its civ is offended a little (0 to 3), or, if it fears the player's spaceship, means to end the treaty. The unit stays and keeps its moves.

## Tried in the desktop client

1200 BC under Xvfb, 2026-12-31, in a private copy whose file has a peace with everybody and a Babylonian envoy beside our city: the warning, the demand answered with yes (six units went, as the box said) and with no (war at once), and the envoy left, attacked (the question about the treaty follows) and sent home. Found and mended there:

* The map stayed where it was, with the city of the demand out of sight. It goes there now, and the box leaves the city free.
* The Game menu, to save before the answer, opened with F10 but not with the mouse, over all questions that must be answered.
* A click beside such a question promised that Esc puts it aside, which it does not.
* The status line said `envoy-sent-home`.

## How often

Ten turns in which the player moves nothing (`troops_near_cities_are_spoken_of_in_the_installed_scenarios`):

| Scenario | As its author begins it | With a peace between the player and everybody |
|---|---|---|
| The Fall of Rome | nothing | nothing |
| Hannibal | nothing | one remark |
| Roman Civil Wars | nothing | nothing |
| Constantine | nothing | one demand |
| 1200 BC | two remarks | two warnings, three demands |

A demand comes at most once in a turn from a civ, and only if the unit was counted in an earlier turn. A mark wears off in one turn of four in which nobody has counted the unit.

## What is native and what is not

* *Native* (`tools/troops_check.py`, `docs/evidence/troops.json`): 4,000 contexts, three of four the civ's turn to speak `0x529fbd` with the count `0x524d40`, one of four a talk with the request at `0x453b85`: boxes, answers, units and their orders, marks, what the player knows of the city, treaties, governments, moods and draws. And 400 times how a mark wears off (`0x470184..0x4702ed`). Left out of the run is the reckoning of the player's cities after the fall of the government (`0x4c5268`), which is the engine's own.
* *Static*: sending an envoy home (`0x54d7cd..0x54e20c`), besides the way home, which computers' expulsions have (native, `tools/civ_talks_step_check.py`). `PLEASECITY` in the singular: the original compares the city's number and not a count, so it says so for the cities 0 and 1 alone; no context has them.
* The original does **not** ask a scenario's NEGOTIATION events here (`0x4d3450` has no caller in `0x529fbd`), so neither do we: a civ that one may not address may still demand this.
* Native quirks that are kept: for each city only the first square with troops is counted; units that another civ has counted in the same round are passed over.
* **Engine policy**: troops on all maps are looked at; the original looks at the map before the player's eyes. The local that the mood starts from is 0 where the original leaves it unwritten. A unit that is withdrawn forgets its Go To.
* **Not here**: `SCHISM`, a hint that a stronger enemy may split when its capital falls (`0x45425e`). It belongs to the original's tutorial help (`0x60763b`, bit 0), which this game does not have.

## For programs that play

The demand is a `Decision::Emissary` with the key `VIOLATOR` or `VIOLATORS`: `about.city`, `about.units`; yes withdraws. In the seat it is a question `emissary` whose `default` is 1, to withdraw, unlike the other questions of an emissary, for a no is a war; it has the `city`'s name and `troops` with `unit`, `at` and `goes_to` (null: it stays). `tools/player/skills.py`, which refuses what it does not know, withdraws; `caesar.py` refuses everything, as before. Beside a program the client says what a no means. A new command: `Command::Expel { unit, to }`, in the seat `expel` with `unit` and `to`.

## Texts for the shared registries

**CHANGELOG**

> **Keep your armies off your neighbours' land.** In new games the original's AI notices your troops near its cities: it warns you, then demands that they leave, and a refusal means war. A neighbour's lone Diplomat or Spy near your cities can be sent home.

**AGENTS.md**, bits of `corrections`: 2199023255552 is `native_ai::parley::troops::TROOPS`.

**docs/evidence/README.md**

> [`troops.json`](troops.json) and [`troops-vectors.txt`](troops-vectors.txt) (`tools/troops_check.py`): a person's troops near a civ's cities; replayed by `native_troops_vectors` and `native_marks_wear_off`.

**docs/evidence/mutations/README.md** (under `crates/engine/src/`)

> `troops.json` (`native_ai/parley/troops.rs`, filter `native_troops`): 28; `troops-session.json` (the same file, `native_marks`): 2; `troops-game.json` (the same file, `troops_tests`): 3; `expel.json` (`expel.rs`, `an_envoy_is_sent`): 2; `troops-seat.json` (`crates/totui/src/seat/voice.rs`, `a_program_without`): 1; `troops-client.json` (`crates/totui/src/client/emissary.rs`, `a_war_is_not`): 2.

**Changed expectations**: the list of all bits in `air.rs`, where 2^40 is held for the lab session's work; `tests/person_against_ai.rs` leaves the correction out, as its seeds were found without it; the number of the corrections in one test of `native_ai/tests/scenarios.rs` grows by 2199023255552. The probe's prices of a ship's parts now stand in the rules of the audience replays too.
