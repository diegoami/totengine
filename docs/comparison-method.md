# Comparing four sources: MGE, ToT, OpenCiv2 and ToTEngine

Issue [#792](https://github.com/diegoami/totengine/issues/792) (D3), with
[#778](https://github.com/diegoami/totengine/issues/778) (C2) and
[#779](https://github.com/diegoami/totengine/issues/779) (C3). A method note plus
one finished experiment; it changes no rule.

## Sources and what each can show

| Source | What it is | What an observation of it shows |
| --- | --- | --- |
| A. Original MGE | `civ2.exe` of the installation (5.4.0f, Patch 3) | What MGE does |
| B. Original ToT | `civ2.bak` (1.1), by native probe or observation | What ToT does |
| C. OpenCiv2 | The Cleanroom's specification and implementation; the reconstruction separately | What a third party wrote the rule to be, and what their program does |
| D. ToTEngine | The Rust engine | What we implemented |
| ToTPP runtime | `civ2.exe` of the ToT installation under the oracle rig | What the patched game does; always a separate row |

A result is labelled with its source and its category: specification text,
implementation reading, original observation, native probe, or engine run.

## Rules of the comparison

1. **Agreement between C and D proves nothing about the original.** Both are modern implementations; only A or B can show original behaviour.
2. **A difference between A and B is a finding, not a bug.** ToT and MGE are different programs. The ToT engine follows ToT.
3. **No raw address comparison without correspondence.** Establish it first: a file-hash comparison of companion files and an instruction-boundary check of cited addresses (`tools/openciv2_reference.py --check-mge`). Inside one build, derive addresses from the bytes.
4. **No assumed compatibility of saves or random state.** Compare at behavioural boundaries, never by replaying one edition's file in the other.
5. **A missing observation is unknown, never inferred** from a name, an offset or an identical seed.
6. **A mismatch is not fixed until its cause is known.** Record the first difference and stop.

## Where to compare

A behavioural boundary with a small input and a readable output: a city's
production before and after a switch; food processing at a turn transition; an
AI choice among controlled candidates; a move's cost on controlled terrain; a
battle with fixed random draws; an event consumed once.

The minimum common state for the city cases is what the native routines
themselves take: the difficulty byte, the snapshot of the city's current
category and shield stock, the penalty percent, and the requested item. No
larger abstraction is needed for the first experiment, and none should be built
before a second case asks for it.

## First experiment: shields after a production switch (C06)

`tools/edition_switch_check.py` runs the three native routines behind the rule in
A and B under Unicorn, with every operand address read from each executable's
own bytes. C and D are evaluated as formulas from their text, not run.

```sh
CIVTOT_HOME=... CIVMGE_HOME=... python3 tools/edition_switch_check.py
python3 tools/edition_switch_check.py --check docs/evidence/editions/production-switch.json
```

Record: [production-switch.json](evidence/editions/production-switch.json).

| Case (difficulty above Chieftain, penalty 50 % unless stated) | A: MGE | B: ToT | C: C06 | D: engine |
| --- | --- | --- | --- | --- |
| 101 shields, unit to improvement | 51 | 51 | 51 | 51 |
| Same category | 101 | 101 | 101 | 101 |
| Stock −1, category change | −32768 | −32768 | −32768 | −32768 |
| Penalty 100, then 150 | 0, −50 | 0, −50 | 0, −50 | 0, −50 |
| Stock 40000 and 65535 | 20000, 32768 | 20000, 32768 | 20000, 32768 | outside the engine's 16-bit input |
| Item −35 after an ordinary improvement | **51** | **101** | 51 | 101 |

Findings, by category:

- **Native probe, both originals.** Fourteen switch cases: the run equals the
  reading of the instructions in both, and the snapshot routine copies the city's
  current item and its sign-extended 16-bit shield word.
- **Static.** The category routine is 58 bytes in each and differs in one byte,
  the comparison value: ordinary improvements are items −35…−1 in ToT and
  −34…−1 in MGE. The switch routine (106 bytes) differs in 21 bytes, all
  addresses. The snapshot routine has the same logic over a different record:
  92 bytes per city in ToT, 88 in MGE.
- **The one differing number is not a differing rule.** ToT treats item −35 as an
  ordinary improvement and MGE does not. Number 35 is the Transporter in ToT, an
  improvement MGE does not have, and the first spaceship part in MGE; ToT's later
  numbers are one higher. Matched by name, no item changes category between the
  editions ([item-numbering.json](evidence/editions/item-numbering.json)), and
  C06's "ordinary improvements through the 34th identity" holds for both. An
  earlier version of this note had the two games the wrong way round.
- **C and D.** The Cleanroom's formula and the engine's expression are the same
  arithmetic as both originals, including the unsigned low word. The engine
  carries ToT's boundary, as a ToT engine should.

**What this does not show:** that either game's city window behaves this way in
play (the routines were run with supplied state, not observed through the UI);
anything about the ToTPP runtime; any other rule.

## The case record

`tools/edition_case_check.py` defines one JSON record per case: the two
executables' digests, the initial state, what was supplied or replaced, the
observation boundary, the exact fields, a digest of all contexts with a few of
them in full, the bounds, and what stayed unknown. Four sources stay apart: ToT
and MGE (native probe), the specification (its text) and the engine (its source,
transcribed into the probe; no Rust runs). Three comparisons are reported, each
with its first differing turn, phase, actor and field: MGE against ToT, the
specification against MGE, the engine against ToT. Only the first one
classifies a rule.

A comparison ends as pass, mismatch, invalid-input (a supplied draw left over or
missing), unavailable (one side has nothing) or unstable (every context runs
twice, and the second run differed). The check needs no installation: it makes
each of these results from authored data, damages a record in six ways, then
validates the stored records.

```sh
python3 tools/edition_case_check.py                  # offline
python3 tools/edition_matrix_check.py                # offline: matrix and table match the evidence
python3 tools/edition_pair_check.py --self-test      # no installation; needs unicorn and capstone
python3 tools/edition_event_once_check.py --check docs/evidence/editions/case-S02-event-once.json   # both installations
```

The other cases take `--out` and `--check` the same way: `edition_ai_build_check.py`
(A02), `edition_growth_check.py` (C05), `edition_corruption_check.py` (C03),
`edition_mood_check.py` (C04), `edition_combat_check.py` (U06),
`edition_move_check.py` (U02) and `edition_turn_order_check.py` (F04). Each takes
under two minutes on four processors.

How two programs get the same state without trusting addresses:
`tools/edition_pair_check.py` aligns a routine of ToT with its MGE counterpart
from both programs' instructions and learns, operand by operand, which address
and which record stride stand for which. `tools/edition_world_check.py` writes one
authored world through that correspondence. Nothing comes from a save, a map or a
rules file of either game. The typed-in entry points are ToT's from our earlier
probes and MGE's from the two references, used as an index.

## The matrix

Generated from the records, this track's and those of
[track O](evidence/README.md) for W05 and the purchase phase. "Verified shared" and "divergent" hold within the
bounds in each record, not for the whole family; "likely shared" is static
reading and no observation. The rules for each class are in
`tools/edition_matrix_check.py`.

<!-- matrix: tools/edition_matrix_check.py --write -->

| Class | Rows |
| --- | --- |
| verified-shared | 5 |
| divergent | 5 |
| likely-shared | 14 |
| tot-only | 4 |
| mge-only | 0 |
| outside-scope | 7 |
| unknown | 36 |

| Family | Class | Contexts (differing) | What the paired observation shows | Specification against MGE | Engine reading against ToT | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| A02 AI city production | **divergent** | 2860 (1) | The same choice in every context. One recommendation differs, only where the chooser reads a stray byte of its own stack frame; with that byte supplied nothing differs. | unavailable | unavailable | [case-A02-ai-build.json](evidence/editions/case-A02-ai-build.json) |
| C03 City economy and corruption | **verified-shared** | 2465 (0) | Corruption, waste, capital distance and the government scores agree. | pass | mismatch | [case-C03-corruption.json](evidence/editions/case-C03-corruption.json) |
| C04 City happiness and disorder | **verified-shared** | 1967 (0) | The five mood stages, disorder, tax, celebration and celebration growth agree. | pass | pass | [case-C04-mood.json](evidence/editions/case-C04-mood.json) |
| C05 City growth and support | **verified-shared** | 1750 (0) | Famine, growth, the food box and its rows agree. | pass | pass | [case-C05-growth.json](evidence/editions/case-C05-growth.json) |
| C06 City production and purchasing | **verified-shared** | 1855 (1) | The switch penalty agrees for every item both games have: the one differing context is number -35, the Transporter in ToT and the first spaceship part in MGE. The computer purchase phase agrees. | pass | pass | [ai-purchase-editions.json](evidence/ai-purchase-editions.json), [production-switch.json](evidence/editions/production-switch.json), [item-numbering.json](evidence/editions/item-numbering.json) |
| F04 Turn sequencing | **divergent** | 2150 (350) | The shared phases come in the same order and the calendar agrees. ToT alone adds three event phases to a round and a choice of map to the city pass. | pass | pass | [case-F04-turn-order.json](evidence/editions/case-F04-turn-order.json) |
| S02 Event language and execution | **divergent** | 3410 (931) | ToT marks a one-shot event before its actions, MGE after them; ToT catches up a missed one-shot at turns 22 and 42; MGE keeps a wildcard party bound. | pass | pass | [case-S02-event-once.json](evidence/editions/case-S02-event-once.json) |
| U02 Movement and zones of control | **divergent** | 2400 (261) | An airbase counts as a city for the road and railroad discount in MGE and not in ToT; nothing else differs. | pass | mismatch | [case-U02-step.json](evidence/editions/case-U02-step.json) |
| U06 Combat and veterancy | **verified-shared** | 1600 (0) | Strengths, the preview score, the rounds, the draws taken and the promotion agree. | pass | pass | [case-U06-combat.json](evidence/editions/case-U06-combat.json) |
| W05 Pollution and global warming | **divergent** | 1899 (296) | Pollution intensity, warming pressure and the terrain pass agree. ToT does not take an airbase-like tile with the pollution bit for polluted, and pollutes every land tile of a blast where MGE spares some. | unavailable | unavailable | [pollution-editions-blast-fallout.json](evidence/pollution-editions-blast-fallout.json), [pollution-editions-city.json](evidence/pollution-editions-city.json), [pollution-editions-intensity.json](evidence/pollution-editions-intensity.json), [pollution-editions-pressure.json](evidence/pollution-editions-pressure.json), [pollution-editions-pressure-and-terrain.json](evidence/pollution-editions-pressure-and-terrain.json), [pollution-editions-tally.json](evidence/pollution-editions-tally.json), [pollution-editions-terrain.json](evidence/pollution-editions-terrain.json) |

Not observed in both programs (static reading of [the routines each specification cites](evidence/editions/static-correspondence.json)):

| Family | Class | Basis |
| --- | --- | --- |
| A03: AI settlement and terrain work | likely-shared | 4 of 4 cited routines paired, 4 alike |
| A08: AI research, government and diplomacy | likely-shared | 12 of 12 cited routines paired, 11 alike |
| C07: Trade and commodities | likely-shared | 11 of 12 cited routines paired, 11 alike |
| C08: Buildings and wonders | likely-shared | 11 of 11 cited routines paired, 11 alike |
| C09: City capture and revolt | likely-shared | 6 of 6 cited routines paired, 6 alike |
| U01: Unit lifecycle and stacks | likely-shared | 38 of 39 cited routines paired, 36 alike |
| U04: Unit orders and activation | likely-shared | 35 of 37 cited routines paired, 34 alike |
| V01: Civilization lifecycle and civil war | likely-shared | 11 of 11 cited routines paired, 11 alike |
| V03: Research and technology | likely-shared | 16 of 16 cited routines paired, 15 alike |
| V04: Diplomacy and treaties | likely-shared | 22 of 22 cited routines paired, 21 alike |
| V05: Diplomatic negotiation | likely-shared | 21 of 22 cited routines paired, 21 alike |
| V06: Espionage and bribery | likely-shared | 8 of 8 cited routines paired, 8 alike |
| V07: Spaceship | likely-shared | 22 of 22 cited routines paired, 22 alike |
| V08: Scoring, victory and retirement | likely-shared | 11 of 11 cited routines paired, 10 alike |
| ToT-events: Event language beyond MGE: @AND, Continuous, delays, flags | tot-only | Run natively in ToT for @AND and Continuous; delays and flags seen only as calls in a round. |
| ToT-items: The Transporter and unit types 62 to 79 | tot-only | Improvement 35 exists in ToT alone, so later item numbers are one higher; the extra unit types were made unbuildable. |
| ToT-maps: Several maps and moves between them | tot-only | ToT's records, tile routines and city pass carry a map number that MGE's have no field for; the cases ran map 0 only. |
| ToT-rules: Extended rule tables (@UNITS_ADVANCED, map transport) | tot-only | Sections of ToT's rules file; what they do was not compared here. |
| N01: Multiplayer session and lobby | outside-scope | original peers and their transport |
| N02: Network commands and state synchronization | outside-scope | original peers and their transport |
| N03: Multiplayer turn sequencing | outside-scope | original peers and their transport |
| N04: Hotseat and player handoff | outside-scope | hotseat waits for an owner decision (#610) |
| N05: Transport and wire protocol | outside-scope | original peers and their transport |
| X01: Classic compatibility contract | outside-scope | the compatible target of the other project: a method document |
| X02: Whole-game conformance | outside-scope | conformance tooling: a method document, adapted as the case record (#779) |
| A01: AI strategy and assessment | unknown | 8 of 8 cited routines paired, 6 alike |
| A04: AI ground tactics | unknown | 4 of 4 cited routines paired, 3 alike |
| A05: AI naval and transport choices | unknown | 8 of 8 cited routines paired, 7 alike |
| A06: AI air and nuclear target selection | unknown | 4 of 4 cited routines paired, 3 alike |
| A07: AI special-unit missions | unknown | 1 of 1 cited routines paired, 1 alike |
| C01: City lifecycle and ownership | unknown | 12 of 13 cited routines paired, 9 alike |
| C02: City tiles and worker assignment | unknown | 20 of 20 cited routines paired, 16 alike |
| F01: Determinism and arithmetic | unknown | its specification cites no routine |
| F02: Game state and invariants | unknown | 43 of 44 cited routines paired, 31 alike |
| F03: Rules and configuration | unknown | 34 of 41 cited routines paired, 29 alike |
| F05: Game setup and starting positions | unknown | 7 of 19 cited routines paired, 6 alike |
| F06: Save, load and file formats | unknown | 24 of 30 cited routines paired, 19 alike |
| P01: Map projection and interaction | unknown | 19 of 24 cited routines paired, 9 alike |
| P02: Map rendering and minimap | unknown | 16 of 19 cited routines paired, 12 alike |
| P03: Graphics and asset processing | unknown | 10 of 14 cited routines paired, 8 alike |
| P04: Text and dialogs | unknown | 8 of 10 cited routines paired, 6 alike |
| P05: Input and command dispatch | unknown | 6 of 8 cited routines paired, 5 alike |
| P06: City interface | unknown | 1 of 6 cited routines paired, 1 alike |
| P07: Advisors, reports and history | unknown | 2 of 3 cited routines paired, 2 alike |
| P08: Civilopedia and technology tree | unknown | 29 of 52 cited routines paired, 19 alike |
| P09: Council and throne room | unknown | 5 of 29 cited routines paired, 2 alike |
| P10: Audio, video and animation | unknown | 16 of 16 cited routines paired, 14 alike |
| S01: Scenario loading and parameters | unknown | 6 of 10 cited routines paired, 3 alike |
| S03: World and scenario editors | unknown | 10 of 25 cited routines paired, 9 alike |
| S04: Rules and asset editors | unknown | 0 of 16 cited routines paired, 0 alike |
| Scenario-overrides: A scenario's own rules, labels and files | unknown | Both games load scenario files; the lookup was not run in either. |
| ToTPP-Lua: The ToTPP runtime and its Lua events | unknown | A patched program and always a separate row: every case here is unpatched ToT 1.1. |
| U03: Pathfinding and goto | unknown | 10 of 12 cited routines paired, 9 alike |
| U05: Transport and special movement | unknown | 7 of 7 cited routines paired, 5 alike |
| U07: Nuclear attacks | unknown | 15 of 16 cited routines paired, 10 alike |
| V02: Governments and tax rates | unknown | 16 of 18 cited routines paired, 15 alike |
| W01: Map geometry and spatial state | unknown | 27 of 34 cited routines paired, 20 alike |
| W02: Map generation | unknown | its specification cites no routine |
| W03: Visibility and exploration | unknown | 20 of 22 cited routines paired, 14 alike |
| W04: Terrain work and improvements | unknown | 8 of 8 cited routines paired, 4 alike |
| W06: Huts and barbarians | unknown | 7 of 7 cited routines paired, 3 alike |

<!-- end of matrix -->

## What the cases say about reuse (#780)

Where the specification's text agrees with native MGE **and** the rule is
verified shared, the text describes ToT too, within the bounds: C03 (corruption
and waste), C04 (moods), C05 (food and growth) and U06 (plain land battles).
Three texts must not be adopted for ToT as they stand: S02's order of
consumption and its lasting wildcard bindings, U02's airbase in the road and
railroad discount, and F04's list of event passes, which lacks ToT's three.

Two places where the reading of our engine differed from native ToT. **Both are fixed**: the first in #804 (track S), the second #803 (track R: `WorldState::step_unit`, 2,000 native contexts
replayed in Rust). The engine columns of the C03 and U02 records still transcribe the rules before those fixes, so their mismatches no longer describe the engine:

- **Waste while a Palace is built** (`yields.rs`, C03): the original charges no
  waste in a city whose current production is a Palace while no other city of its
  civilization has one (`0x4c3cf9`..`0x4c3d17`); the engine does.
- **The cost of a step without a supplied route** (`movement.rs`, U02): the
  original needs a road, railroad or city at **both** ends, counts a city as
  either, charges one third for a diagonal step along a river and for a unit
  that treats all squares as road, and refuses a step between two tiles in an
  enemy's zone of control; the engine looks at the destination alone, has none
  of the two discounts, and lets the unit through at the price of its remaining
  moves. Callers that supply a route were not compared.

## Next cases, in order

1. The same rules observed through the ToT oracle rig (ToTPP row) and, when a
   quiet machine is available, the MGE game.
2. Families the static reading leaves unknown and a player meets often: C02 (tile
   yields), W04 (terrain work), U05 (sea and air movement).
3. The parts the cases left open: trade routes, defender choice in a stack, the
   steps inside the global advance.
