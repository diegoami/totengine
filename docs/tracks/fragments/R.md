# Track R fragment: ordinary steps cost what the original charges (#803)

Text ready to paste, one heading per file this track does not own. Labels: *native probe* = `civ2.bak` (Test of Time 1.1, unpatched) run under
Unicorn; *static* = read in its disassembly; *engine run* = our Rust run. No original game was run in a window.

## `docs/evidence/README.md`

**In the movement kernel's "Correction (2026-11-25, measured)"**, replace the last sentence ("Correcting `engine::movement` itself is an open owner
decision ...") with:

> The owner decided on 2026-12-24 that the original's step rules are the default (#803): §What an ordinary step costs. The staged scenario code
> keeps the old step (`WorldState::move_unit`), whose results its witnesses pin.

**New section, before "Go To step finder":**

> ## What an ordinary step costs (#803)
>
> `tools/movement_step_check.py` runs the whole move routine `0x54c69b(unit, direction, 3)` of the unpatched `civ2.bak` for 2,000 authored steps
> (`movement-step-vectors.txt`, `movement-step.json`; native probe), half of a person's unit and half of a computer civ's.
> `movement::tests::native_movement_step_vectors` gives each as an order (`Order::Move`; the entry of `OccupyCity` for a foreign city) and compares
> the tile, the movement left, the orders after a stay, the CRT draws and state, the reason and what a refusal shows.
>
> - **Zone of control** (`0x54ccd3`, static and probed). A land unit's step is refused when the unit stands on land, the destination holds **no
>   unit at all**, both tiles are in a zone (`0x56b307`) and the type lacks flag `0x02`. A tile is in a zone when it is no city and a neighbour on
>   the same kind of ground (ocean or land) holds units of another civ, barbarians included, that the **mover's own** diplomacy word does not call an
>   ally (bit 8; the other civ's word does not count). A city without units holds no zone. So the exceptions are: into or out of any city, onto a tile with a
>   friendly unit, ashore from a ship, ships and aircraft, and the types with the flag. An airbase is no exception.
> - **What the refusal does.** Nothing is spent. The orders become `0xff` (`0x550e90`). For the person at the screen it plays sound `0x69`,
>   opens the box `@ZOC` only with the tutorial on (`[0x60763b] & 1`), and shows the units on the neighbours of the refused tile on the same
>   kind of ground (`0x54bde1`). For a computer civ none of these three happen; its unit's counter `+0x10` rises, and the twentieth refusal in a row spends its movement
>   (`0x550f50`).
> - **Cost** (`0x54e93b`). In this order: 0 with a railroad or a city at both ends; a third for a type with flag `0x200`; a third with a road or a city at both ends; a
>   third for a diagonal step with a river at both ends; else the entered terrain's cost. An airbase is no city (track P: it is one in MGE). Ships and aircraft pay one point.
> - **The partial-move roll** (`0x54eb47`). A land unit that has spent movement this turn and has less left than the cost enters only when
>   `rand() % cost` is below what it has. Otherwise it stays, loses the rest, keeps its orders, and the routine answers 1. It is the same for the person at the screen and for a
>   computer civ; static: a second person elsewhere on a network is exempt. A cost of a third or nothing takes no draw, nor does a unit's first step of a turn.
> - **Not modelled**, recorded by the probe's `computer` contexts: a computer civ's unit is refused, and its movement spent, for a step straight
>   back after a move (`0x54ee56`, needs record byte `+0x0d`) and for joining a crowded own tile in the open (`0x54eec4`: four units, or two when the step uses up its movement);
>   and the twentieth refusal above. Static only: `0x54ed2a`, a computer Diplomat's or strong attacker's Go To that waits a square away.
> - **Not reached:** attacks, villages, caravans' and Diplomats' own branches, ground closed to all units, other maps, a road multiplier other than 3 and a move cost of 0.
>
> The recorded turn-50 and turn-51 witnesses agree independently: where an older staged recipe falls back on an ordinary order of the built-in player, that
> order now does what the original did in `import-turn50-civ7-road.json`, `import-turn50-civ7-arrival.json`, `import-turn51-east.json` and
> `import-turn51-civ5-exhaustion.json`, down to the random state after a failed roll.
>
> **Engine policy, not native:** a person's refused order changes nothing at all, the shown units included, because rejected human commands are rolled back; and once a
> zone has refused one of its steps, a built-in player leaves out the steps its own view shows a zone would refuse (`AiV1::mark_zones`).
>
> Command: `python3 tools/movement_step_check.py --check` (needs both editions for the harness; MGE is never run).

## `docs/evidence/mutations/README.md` (table row)

```
| `movement-step.json` | `crates/engine/src/movement.rs` | `movement::` | 33 |
| `movement-step-ai.json` | `crates/engine/src/ai.rs` | `a_refused_step` | 2 |
```

## `Makefile`

Add `tools/movement_step_check.py` to the `py_compile` line that has `tools/edition_switch_check.py`.

## `AGENTS.md`

In the kernel notes: "`WorldState::step_unit` is the step of every ordinary order (the original's rules, #803); `move_unit` and `move_unit_with_routes` keep the older rules for the staged
scenario code only."

## `CHANGELOG.md`

> - **Steps cost and refuse what the original does** (#803, the owner's decision of 2026-12-24), for people and computer civilizations: roads and railroads need one, or a city, at both
>   ends; a diagonal step along a river costs a third; a unit short of movement rolls to enter a square; and a step from one square in a rival's zone of control to another is refused, with the
>   original's box in both clients. **Games saved by v0.30.0 may not reopen:** a save replays its orders, and one in which a step now goes differently is refused.

## `docs/scenario-engine-baseline.json`, `docs/evidence/scenario-inventory-v1.json`

Pinned files this track changed: `crates/engine/src/{effects,movement,player,human/staged_round}.rs` and `crates/totui/src/client/{desktop,mod}.rs`. `scenario/**` is
untouched and its results are the same; four tests in `human/staged_round.rs` pin ordinary orders that follow the staging, and changed.

## `docs/evidence/openciv2-crosswalk.json`, row U02

The engine side now follows the native routine. `tools/edition_move_check.py`'s `engine()` is a transcription of the rules **before** #803, so
`editions/case-U02-step.json` still lists 827 engine differences. Track P's file: its transcription needs the new rules, or a note.

## Integration levels (owner's supplementary rules, 1)

| | Step cost and zone refusal | Partial-move roll |
| --- | --- | --- |
| A specification identified | yes (Cleanroom U02, through track P) | yes |
| B original behaviour established | yes, native probe | yes, native probe |
| C independent Rust kernel | yes, `WorldState::step_unit` | yes |
| D checked against original execution | yes, 2,000 contexts, 33 of 33 mutations killed | yes, the same |
| E called by the engine | yes, every ordinary order | yes |
| F exercised in an ordinary game | yes, 16 generated campaigns to the 2020 date limit | yes |
| G exposed in the client | yes, the box, the Go To stop and the path preview, both clients | yes, a line |

## Follow-ups found, not done here

1. **Go To's route search reads stale unit bits.** `engine::pathfinder` (and `unit_ai`, `stack_walk`) ask the tile's unit bit (`improvements & 1`),
   which ordinary moves do not keep, so the search can miss a rival's units or see units that left. The step itself and the finder's greedy choice now ask the live units. The effect is a
   walk that stops at a refusal the original would have routed round.
2. **The three computer-only refusals** above need the unit record's `+0x0d` and `+0x10`, which the engine and its checkpoints do not have.
3. **Saves.** See the pull request: a checkpoint names only the version string, which this branch shares with v0.30.0.
