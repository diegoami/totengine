# The spaceship and the original's AI (#97): slice 4 of `spaceship-plan.md`

State 2026-12-29: the one decision that the lab session had not read is probed and ported; the rest of the AI's places is found. Nothing in play uses it before slice 2 and its correction stand. No behaviour has changed.

**Native** (`tools/ai_space_check.py`, 3,000 contexts): `0x55281f(civ, 0)`, which part a civ builds next, its callees `0x553a60` (may it build one) and `0x553a10` (is the group complete) running with it. What they ask can mostly not change this answer and is left out; for the question whether a civ may build a part they have to be ported whole. `engine::original_production::space::Plan::next` answers all the same. It takes the raw counts and what the frame carries (`spaceship::carried`).

The word `+0xb00` of a civ, the year of arrival, is **written before the launch too**: `0x5519b3` puts there when the ship as it is would come, and this choice reads it.

## Where else the AI touches the ship (*static*)

| Place | What | State |
|---|---|---|
| `0x5537c9(civ)` | fear of a person's ship; asked by the talks (`0x4472a8`), the production chooser (`0x47e3a9`, `0x483fd0`), the purchases (`0x4c8643`, `0x4ca0e5`), the unit AI (`0x50ff9b`, `0x510334`) and a step (`0x54e143`) | `fears_a_ship`, lab session; to be asked in these places under the correction |
| `0x552c3e(civ, group)` | adds a finished part and decides the launch, at no other moment | `computers_part`, lab session; to be called by a computer's finished production |
| `0x482338..0x4826b5` | the chooser's points for a part; asks `0x55281f` | to be ported |
| `0x4c85b9..0x4c8653` | the purchase of a part: with a person's ship about up to gold / 128, twice that in fear | the kernel `ai_purchase` has it, its inputs are shut |
| `0x4c76a0..0x4c773d`, `0x4c79f7` | the city's box: a part no longer wanted; asks `0x55281f` too | to be read |
| `0x4725c8` | the parts in the power rating | to be read |
| `0x4717a9`, `0x53c890`, `0x450421` | the civ pass, the fall of a capital, the talks after a launch | to be read |
| `0x5f7382` on, seven words, cleared for persons without a ship when a computer begins its own (`0x55309b`) | not known | to be read |

## Evidence

**docs/evidence/README.md**

> [`ai-space.json`](ai-space.json) and [`ai-space-vectors.txt`](ai-space-vectors.txt) (`tools/ai_space_check.py`): which part of the spaceship a civ builds next, 3,000 contexts; replayed by `native_ai_space_vectors`.

**docs/evidence/mutations/README.md**

> `ai-space.json` (`crates/engine/src/original_production/space.rs`, filter `native_ai_space`): 11.
