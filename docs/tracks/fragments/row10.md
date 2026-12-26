# Row 10 (E12) — Automate Settler for people (#560)

Row 10 of [the goal list](../../codex-goal.md), slice E12 of [decision 0010](../../decisions/0010-unit-ai-wiring.md). Branch `claude/row10-13-person-goto-settlers`. No save, checkpoint or version change: two new words, `automate` in the journal and in the order log. No original game was run.
Labels: **native** = `civ2.bak` (Test of Time 1.1, unpatched) under Unicorn, **static** = read in its disassembly, **engine run**, **policy**.

## What a player sees, in both clients

* **K**, or Orders > Automate Settler, sets the active Settlers or Engineers to work at once, and then at the start of each of the player's turns.
* The panel says "Auto Settlers" and the map has a `*` on the unit's colour (**static**: label `0x5c` at `0x53370a` and `0x53428b`, the shield's letter at `0x535fc3`; our map shows no other order letters). The unit leaves the rotation.
* Activating it (click, or cursor and **A**) takes it back, as Activate Unit does (`0x5492bb`, **static**). Any other order to it does too (**policy**: the original has no other way to order an automated unit).
* On railroads it can ask "Continue moving unit?" (row 14's box); "No" takes it back.
* Units automated in a loaded original save begin with the player's first order.
* A person's automated Settlers **improve land and found no cities**. That is the original's rule: see below.

## Native

`tools/automate_visit_check.py`: 2,400 situations on six small worlds, one civ a person's (four after 40 and 90 rounds of `original-units-1`; the opening and the fortieth round of a `builtin-1` game, where the person's unit AI has a state of its own). The original plays the person's whole turn `0x47355b`: the choice of the unit `0x4728c3`, the unit loop `0x473127`,
the dispatcher `0x51b2bf`, the unit AI `0x50ee31`, the order work, the step finder and the move routine. `native_automated_visits` works the same unit in the engine and compares every run (place, flags, movement, direction, mission, work, count, orders, goal, both generators), the end, the boxes, the mark, and afterwards all units, plans, notes, seen tiles and treaties.
**2,400 of 2,400 equal.** Runs that found a city or enter a village end the comparison: both must do it in the same run.

What it showed:

1. **A person's loop is not the computer's.** Every run counts one, and the 21st of one loop spends the movement. A go-to step ends the loop, and the turn starts another with a new count, unless the step was on orders `0x0c` and free (`0x54f402`).
2. **No refusal of the computer's kind** (straight back, crowded tile, twentieth). Any refusal clears the orders and spends the movement (`0x550ea6`).
3. **The count of steps ends long ways**: 1 a step, 16 for a step straight back, the box at 48 (`0x550cbb`). "No" clears orders and mark (`0x550d89`).
4. **The step finder giving up** clears orders and mark and spends the movement (`0x48ef6b`).
5. **The choice of a unit that has not moved makes it look about** (`0x472a66`), which wakes a unit on its way beside another civ's.
6. **The worker's mark.** The strategy pass `0x505df1`, which the original runs for people too, sets bit `0x200` of every Settlers unit of a person each turn (`0x506850`; native in `strategy-tables-vectors.txt`). For a marked unit the unit AI looks for no city site. A unit made during the turn has no mark until the next one, and may found a city, silently and with the next name of the list.

7. **Cities ask for work.** The city phase calls the work request `0x4cad56` for a person's cities too (`0x4cb6ec`, **static**: no test of the civ before it; the request itself is **native**, `ai-work-notes.json`): pollution, and roads towards other cities. The next pass sends the automated Settlers there.
   Our city phase made these notes for computer civs only; now also for a person whose automated units work.

## How it is built

* `native_ai/automated.rs`: the loop, the person's step, the pass. `Order::Automate`, `Command::Automate`; `goto.rs` holds the box for both kinds of walk; `unit_orders.rs` works the automated units in the turn's order pass.
* **The unit AI's state** is the computer civs' where the game has it (`original-units-1`), as in the original. In other games it is kept apart (`WorldState::automation`) and lent for the length of a visit, so `builtin-1` sees nothing of it and plays the same.
* **Older checkpoints and logs are untouched**: nothing works before the first `automate` of a game, not even units a save had automated, and the fingerprint has the new part only from then on (`a_loaded_automated_unit_begins_with_the_command` compares the worlds).

**Policy**: the automated units have their turn when the person's turn begins, in slot order with the standing orders, not when the original's choice of units comes to them; between two turns of a person the engine runs all city phases at the round's close; the strategy pass runs on a copy and only the marks of the person's units, the tables, the notes and the automated units' orders are taken from it; if K comes first during a turn, the tables are made then, from the world as it is then; headless callers that did not ask for the box get the automatic answer of a Go To
(stop where the way has come back to a tile); a unit's last direction from before its automation is unknown.

## Engine run

`a_long_game_of_automated_settlers` (ignored; `AUTOMATED_SEED`, `AUTOMATED_TURNS`, `AUTOMATED_POLICY`), installed Original Rules, up to 250 turns, seeds 1 and 2, against `builtin-1` and `original-units-1`: no local missing (the two `builtin-1` games: 273 decisions, 50 jobs finished, 0 cities founded), every turn ends, and all four checkpoints replay byte for byte. The scripted person plays badly: three of the four games ended with its defeat, at turns 77, 102 and 119.

**Live**: the browser client (`totplay`, Chromium by Playwright) with the installed art: a new game, **K**, three End Turns: the unit works at once, builds a road, goes on; panel and `*` as described. The SDL window was not opened; its client code is the same and its key and tests are in the desktop suite.

## #560 against what exists

| The issue | Today |
| --- | --- |
| 1. Jobs in the engine: orders byte, turns of work, completion, validation | done (#613) |
| 2. A job command with cancel, replayable | done (#613) |
| 3. Both clients: menu, keys, the job's name, saving | done (#613); K with this row |
| 4. **AI: a minimal worker policy for `builtin-1`** | **missing**: `builtin-1`, the default opponents, and `ai-v1` never give a job. `original-units-1` works its land natively (row 3), but the clients do not offer it yet (row 9) |
| 5. Native evidence for the jobs | done (#613) |
| Acceptance: road and irrigation in both clients, yield, replay, native turn counts | done (#613) |
| From the comments: Automate Settler (K) | done with this row |
| From the comments: pollution, warming and the global counter `0x607662` | done (track U) |
| From the comments: the teleporter job (11) | missing; several maps, #331 |

**Left**: a worker policy for `builtin-1` (or row 9, which makes it needless), and the teleporter.

## Not done, or not reached

* MCP agents cannot give the order yet: `crates/totctl/src/mcp_agent.rs` is the lab stream's.
* The tutorial's settler advice `0x472ce8` is not ported. The colour of the original's `*` (index `0x1d`) was not looked up.
* The clients do not tell when an automated unit founds a city or finds a village; the original has no box for the first either (none came up in the probe).
* Not reached by the probe: several maps, a road multiplier other than 3 (refused with a message; two installed Rules have one: China and AE-1200BC), a second person at the machine.

## Try by hand, in both clients

1. A new game: found a city, build Settlers, press **K**: they build roads and irrigation turn after turn while you play the rest.
2. Click the automated unit: it is yours, with the movement it has left.
3. A scenario or an original save with railroads: **K** there, and answer "Continue moving unit?" both ways.
4. Save and load with a unit at work.

## Changed tests and goldens

None: no existing assertion or golden changed. `HumanView` has a new field, `automated`.

## For the registries

**`docs/scenario-engine-baseline.json`**, pinned files changed against main: `crates/engine/src/{player,human,human/checkpoint,lib,movement}.rs` and `crates/totui/src/client/{mod,chrome,desktop}.rs`, `play.js`. `test_scenario_inventory.py` fails for them until they are refreshed.

**`Makefile`** (`py_compile`): `tools/automate_visit_check.py`

**`docs/evidence/README.md`**, in "Automate Settler (#560)", instead of the last paragraph ("Engine: ..."), and "The human player's unit loop": "not wired" becomes "wired for automated units, `native_ai::automated`":

> [`automate-visit.json`](automate-visit.json), [`automate-visit-vectors.txt`](automate-visit-vectors.txt): 2,400 whole turns `0x47355b` of a person with one automated Settlers unit, by `tools/automate_visit_check.py --check` (about a minute on four cores), replayed run by run by `native_ai::tests::visits_automated`. The strategy pass's mark `0x200` keeps a person's
> automated Settlers from founding cities. [Row 10 fragment](../tracks/fragments/row10.md).

`docs/evidence/openciv2-crosswalk.json` (U04) and `docs/ui/coverage-matrix.md` are changed on this branch.

**`docs/evidence/mutations/README.md`**:

| List | File | Test | Killed |
| --- | --- | --- | --- |
| `automated-units.json` | `crates/engine/src/native_ai/automated.rs` | `automated_` | 29 |
| `automated-units-step.json` | `crates/engine/src/native_ai/step.rs` | `automated_` | 3 |
| `automated-units-cities.json` | `crates/engine/src/city_phase.rs` | `automated_` | 1 |
| `automated-units-box.json` | `crates/engine/src/goto.rs` | `automated_` | 2 |

Three entries of `long-move.json` have the new text of the same rule. Three more breakages survive and are in no list. The loop resumed after a free step that is not ended when the orders are no go-to any more: the next step decides the same, and a run without a step spends the movement. A person's city whose request is prepared without working automation: the next check drops it.
A "Yes" that begins the count of runs anew: it could only show when a box comes up inside one loop of free go-to steps, which no turn of the vectors has.

**`CHANGELOG.md`**, Unreleased, Added:

> - **Automate Settler** (**K**, #560): the original's unit AI works your Settlers and Engineers, in both clients. They build roads, irrigation and mines, and found no cities, as in the original. Activate a unit to take it back.

**`docs/codex-goal.md`**: row 10 done. **`AGENTS.md`**:

> **Automated units** (goal row 10): `native_ai/automated.rs` is a person's loop, not the computer's `run.rs`; `native_automated_visits` replays 2,400 native turns. Its unit AI state is lent for a visit in games whose opponents have none: never read `native_ai` outside one.
