# Track P fragment: MGE against ToT, rule by rule (#778, #779, #775)

Text ready to paste, one heading per file this track does not own. No engine file was changed.

## `docs/evidence/openciv2-crosswalk.json` (`tot_difference` and `difference_note`)

Rows whose label should change. The allowed labels have no "verified shared", so a rule that a paired observation found
shared keeps `likely-shared` and the note carries the observation; the matrix has the exact class.

| Row | From | To | New `difference_note` |
| --- | --- | --- | --- |
| A02 | `unknown` | `known-divergent` | both originals' whole choosers were run on 1,430 authored positions: the same choice every time; one recommendation differs, only where the chooser reads a stray byte of its own stack frame outside the wonder table, and not once that byte is supplied (docs/evidence/editions/case-A02-ai-build.json); ToT's Transporter and unit types 62 to 79 were not candidates |
| C03 | `likely-shared` | unchanged | the paired native run agrees on 2,465 contexts for corruption, waste, capital distance and government scores, without trade routes (docs/evidence/editions/case-C03-corruption.json); a capital on another map is ToT's alone |
| C04 | `likely-shared` | unchanged | the paired native run agrees on 1,967 contexts for the five mood stages, disorder, tax and celebration (docs/evidence/editions/case-C04-mood.json); 15 stored FallRome values also differ under the original's own recomputation |
| C05 | `likely-shared` | unchanged | the paired native run agrees on 1,750 contexts for famine, growth, food collection and the food box's rows, without food routes (docs/evidence/editions/case-C05-growth.json); support disbanding was not run |
| C06 | `known-divergent` | `likely-shared` | the switch penalty agrees for every item both games have; the one differing number, -35, is ToT's extra Transporter and MGE's first spaceship part (docs/evidence/editions/production-switch.json, item-numbering.json); the computer purchase phase agrees (docs/evidence/ai-purchase-editions.json); eligibility and completion were not compared |
| C08 | `known-divergent` | `likely-shared` | not run in both; every routine the specification cites is paired and alike by static reading (docs/evidence/editions/static-correspondence.json); the differing byte of the item category table only makes room for ToT's extra Transporter, number 35 |
| F04 | `unknown` | `known-divergent` | the shared phases of a round come in the same order, the city pass takes the same slots and the calendar agrees; ToT alone lets event marks lapse, runs delayed actions and checks flags each round, and picks a map in the city pass (docs/evidence/editions/case-F04-turn-order.json) |
| S02 | `tot-specific` | `known-divergent` | ToT sets the consumed mark before the actions, MGE after them; ToT fires a missed one-shot Turn event at turns 22 and 42; MGE keeps an ANYBODY party bound to its first match (docs/evidence/editions/case-S02-event-once.json); @AND, Continuous, delays and flags are ToT's alone; ToTPP adds Lua events |
| U02 | `tot-specific` | `known-divergent` | for the road and railroad discount MGE counts an airbase as a city and ToT does not; allowance, cost, the partial-move lottery and the zone-of-control refusal agree on every other of 2,400 contexts (docs/evidence/editions/case-U02-step.json); ToT's step routine also serves teleporters and other maps |
| U06 | `likely-shared` | unchanged | the paired native run agrees on 1,600 battles with fixed draws, one unit a side (docs/evidence/editions/case-U06-combat.json); unpatched ToT kills a beaten unit's stack as MGE does, while the ToTPP option NoStackKills differs |
| V03 | `unknown` | `likely-shared` | not run in both; 16 of 16 cited routines are paired and 15 alike by static reading (docs/evidence/editions/static-correspondence.json); whether MGE's LEADERS table has the modifier's column was not checked |
| V05 | `unknown` | `likely-shared` | not run in both; 21 of 22 cited routines are paired and alike by static reading (docs/evidence/editions/static-correspondence.json) |
| V07 | `unknown` | `likely-shared` | not run in both; 22 of 22 cited routines are paired and alike by static reading (docs/evidence/editions/static-correspondence.json); no spaceship code exists here |
| A08 | `unknown` | `likely-shared` | not run in both; 12 of 12 cited routines are paired and 11 alike by static reading (docs/evidence/editions/static-correspondence.json); the leader modifier comes from ToT's LEADERS table |

Rows labelled `likely-shared` today whose static reading stays below the matrix's bar, for the owner of the crosswalk to
judge: C01, C02, F01 (cites no routine), P04, P08, U03, U07, V02, W03. The matrix calls them `unknown`.

## `Makefile`

In `test`, after `python3 tools/openciv2_crosswalk_check.py`:

```make
	python3 tools/edition_case_check.py
	python3 tools/edition_matrix_check.py
```

and add to the `py_compile` line that has `tools/edition_switch_check.py`:

```
tools/edition_case_check.py tools/edition_pair_check.py tools/edition_world_check.py tools/edition_event_once_check.py tools/edition_ai_build_check.py tools/edition_growth_check.py tools/edition_corruption_check.py tools/edition_mood_check.py tools/edition_combat_check.py tools/edition_move_check.py tools/edition_turn_order_check.py tools/edition_static_check.py tools/edition_items_check.py tools/edition_matrix_check.py
```

Both checks run without an installation and without unicorn. `edition_matrix_check.py` fails when the crosswalk's titles,
a case record or the static record change and `--write` was not run, so run it after the crosswalk edit above.

## `docs/evidence/README.md`

**Correct in "The production switch in both originals":** the sentence "So the 35th improvement is an ordinary
improvement to MGE and belongs with wonders to ToT." is the wrong way round and misses the reason. Replace it with:

> Number −35 is an ordinary improvement to ToT and not to MGE, because it is another item: ToT's list has one more
> improvement at 35, the Transporter, and its later numbers are one higher. Matched by name, no item changes category
> ([item-numbering.json](editions/item-numbering.json), `tools/edition_items_check.py`).

and replace the last sentence before that section's commands ("The 35th improvement's name in each edition's rules is not
looked up.") with nothing.

**New section after it:**

```markdown
## Eight rules run in both originals (#778, #779, track P)

Each case runs the same native routine of ToT 1.1 (`civ2.bak`) and MGE 5.4.0f (`civ2.exe`) under Unicorn on one authored
state. `tools/edition_pair_check.py` aligns the two programs' instructions and learns which operand and which record
stride stand for which; `tools/edition_world_check.py` writes the state through that. Every context runs twice in each
program. The specification and the engine are readings of their text, transcribed into the probe: no C# or Rust runs.

| Case | Routine, ToT / MGE | Contexts | MGE against ToT | Record |
| --- | --- | --- | --- | --- |
| S02, an event consumed once | `0x4d3ae8` / `0x4fc3ae` and six checkers | 3,416 | divergent | `editions/case-S02-event-once.json` |
| A02, a computer city's build choice | `0x47e26b` / `0x498e8b` | 2,860 | divergent in one recommendation, by a stray stack byte | `editions/case-A02-ai-build.json` |
| C05, food and growth | `0x4cb01d` / `0x4f0a9c` up to production, `0x4c19e0` / `0x4e7eb1` | 1,750 | shared | `editions/case-C05-growth.json` |
| C03, corruption and waste | `0x4c35a2` / `0x4e989a`, `0x4c5268` / `0x4eb4ed` | 2,465 | shared | `editions/case-C03-corruption.json` |
| C04, moods | `0x4c5268` / `0x4eb4ed`, `0x4c998e` / `0x4ef578` | 1,967 | shared | `editions/case-C04-mood.json` |
| U06, a battle with fixed draws | `0x541425` / `0x580341` | 1,600 | shared | `editions/case-U06-combat.json` |
| U02, one step's cost | `0x54c69b` / `0x59062c` | 2,400 | divergent: an airbase and the road discount | `editions/case-U02-step.json` |
| F04, turn order and calendar | `0x47433c` / `0x48b340`, `0x4725c8` / `0x489553`, `0x4709d1` / `0x487a41`, `0x46da89` / `0x484fec` | 2,150 | divergent: ToT's own event phases | `editions/case-F04-turn-order.json` |

What each case leaves open is in its record (`bounds`, `unknown`). No game window was opened and nothing ran under Wine.
The matrix of all families is `editions/editions-matrix.json`, shown in `docs/comparison-method.md`; its "likely shared"
rows are static reading (`tools/edition_static_check.py`: 2,176 routine pairs found through the call graph, 1,901 of them
at least 90 % alike).

A trap for any Unicorn probe that runs a routine more than once: a block translated before a hook was added runs without
that hook. The first run of the S02 case silently observed nothing for that reason; `Native.run` now flushes the
translation cache after it adds its hooks.
```

## `AGENTS.md` ("Two editions and the OpenCiv2 references")

Replace "first paired result: the production switch is shared except for the 35th improvement" with:

> paired results for ten families: `docs/evidence/editions/editions-matrix.json`; corruption, moods, growth, plain
> battles and the production switch are shared within stated bounds, while one-shot events, an airbase's road discount,
> pollution's blast and tally, and the round's event phases differ

## `docs/remote-handoff.md` (§0)

- Replace "Only the production switch rests on a paired MGE/ToT observation; every other "shared" label still needs one."
  with "Ten families rest on a paired MGE/ToT observation (`evidence/editions/editions-matrix.json`); every other
  "shared" label is static reading and still needs one."
- Replace "First paired experiment, with the one edition difference found so far (the 35th improvement in the production
  switch): `comparison-method.md`" with "Paired cases, the matrix and what differs: `comparison-method.md`."

## `CHANGELOG.md` (Unreleased, Research infrastructure)

- **Eight more rule families compared in both originals.** The same native routines of ToT 1.1 and MGE 5.4.0f run on one authored state (#778, #779). Corruption, moods, food and growth, plain battles and the production switch agree within stated bounds. One-shot events, an airbase's road discount and the round's event phases differ, and a computer city's build advice can differ through a stray byte. A matrix covers all 65 specification families. No engine rule changed ([docs/comparison-method.md](docs/comparison-method.md)).
- In the entry "First paired experiment", replace "and one boundary, the 35th improvement" with "and one number: improvement 35 is the Transporter, which only ToT has".

## Integration levels (supplementary rules, 1)

This track implements no mechanic, so there is no kernel to grade. For each case: A specification identified, yes; B original
behaviour established, yes in both editions within the record's bounds; C to G do not apply. Nothing was wired.

## What the references contributed (supplementary rules, 6)

* **Cleanroom**: the rules to test, their boundary values and the MGE entries it cites. Its text agrees with native MGE in every
  context where it was evaluated: S02, C03, C04, C05, U02, U06 and F04 (A02's text was not evaluated). Two leads explained a
  result: the read outside the wonder rivalry table (A02) and the food-stock marker of worker assignment (C02, needed for C05). For
  ToT its S02 consumption order, S02 lasting wildcard, U02 airbase rule and F04 event list are wrong, being MGE's.
* **Reconstruction**: an index only. Names and entries of MGE routines (`re/function_names.tsv`), and the names of globals to check
  the learned operand pairs by eye. No code was copied or translated, and it was not run.
* **Existing Rust confirmed (as readings)**: `events.rs`, `growth.rs`, `city_phase.rs` up to production, `workers.rs`'s food marker,
  `happiness.rs`, `combat.rs`, `calendar.rs`, the switch in `city_production.rs`, and `yields.rs` apart from item 1 below.
* **Existing Rust found to differ**: `yields.rs` and `movement.rs`, below.

## For the orchestrator: differences between our engine and native ToT

Readings of the Rust source against native ToT, not Rust runs. To confirm before any issue is opened:

1. **Waste while a Palace is built** (`crates/engine/src/yields.rs`, `city_output`). Native ToT sets waste to 0 when the
   city's current production is a Palace and no other city of its civ has one (`0x4c3cf9`..`0x4c3d17`; the capital search at
   `0x4c13fe` skips the city itself). The engine has no such test. 14 of 420 city contexts, all with that condition
   (`causes` in the record). Case C03.
2. **The cost of a step when no route is supplied** (`crates/engine/src/movement.rs`, `move_unit_with_routes` with `None`).
   Native ToT needs a road, railroad or city at both ends, and has a one-third step along a river and for a unit that treats
   all squares as road; the engine reads the destination's road and railroad only. Between two tiles in an enemy's zone of
   control native ToT refuses the step; the engine moves the unit and takes its remaining moves. 827 of 2,400 contexts. Case
   U02 (`causes` in the record). Which callers in play supply a route was not traced.

## No mutation runs

This track changed no engine code, so there is nothing for `tools/mutation_check.py`. The negative controls are in
`tools/edition_case_check.py` and `tools/edition_pair_check.py --self-test`.
