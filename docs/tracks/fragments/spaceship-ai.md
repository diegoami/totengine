# The spaceship and the original's AI (#97), slice 4 of the lab session's plan

State 2026-12-29: read and probed; the three decisions are ported as pure functions (`engine::original_production::space`). Nothing in play uses them before the ship stands (slices 1 and 2, lab session). No behaviour has changed.

## The record of a civ (`0x5f68a0 + 3348 * civ`), *static*

| Offset | What |
|---|---|
| `+0xafc` word | a counter of `0x46fdbd`, not of the ship |
| `+0xafe` byte | flags: 1 there is a ship, 2 launched, 4 and 0x10 written at the round's end (`0x4706c5`), 8 written by the figures (`0x5519f8`) |
| `+0xb00` word | the year of arrival. **Written before the launch too**: the figures `0x5519b3` put there when the ship as it is would come |
| `+0xb02`, `+0xb04` | words of the figures (`0x551e4b`, `0x551e23`; people and the like) |
| `+0xb06` | six words: structurals, propulsion, fuel, three kinds of modules |

Most of each: `0x5dd41c`, 12 bytes apart (39 structurals, 8, 8). `0x65b658` the chance, `0x65b64c` the arrival, left by `0x5519b3`.

## Where the AI touches it

| Place | What | State |
|---|---|---|
| `0x5537c9(civ)` | a person may be first in space; asked by the talks, the production chooser (twice), the purchases, the unit AI (twice) and a step (`0x54e143`) | **native**, `fears_a_person`, `race_is_open` |
| `0x55281f(civ, 0)` | the kind of part to build next | **native**, `next_part` |
| `0x5530eb..0x553464` in `0x552c3e(civ, kind)` | **the launch**: decided when a part is added, never at another moment | **native**, `launches` |
| `0x482338..0x4826b5` | the chooser's points for a part | read, to be ported with the ship |
| `0x4c85b9..0x4c8653` | the purchase: with a person's ship about a limit of gold / 128, twice that in fear of the race | the kernel `ai_purchase` has it; the input is still "no" |
| `0x4c76a0..0x4c773d` | the city's box: a part no longer wanted is changed | read |
| `0x4725c8` | the parts in the power graph | read |
| `0x4717a9`, `0x53c890`, `0x450421` | after a launch: the civ pass, the capture of a capital, the talks | to be read |

`0x552c3e` is called by finished production (`0x4eca05`), a bestowed improvement (`0x5754ed`) and `0x4c8bae`. So the lab's routine for adding a part ends with the question `launches`, for computers.

**Native quirk:** on the two highest levels a computer means to hold back when another computer's ship is under way, but compares with the arrival of civ 0, which is always 0. So it never does.

## Evidence

**docs/evidence/README.md**

> [`ai-space.json`](ai-space.json) and [`ai-space-vectors.txt`](ai-space-vectors.txt) (`tools/ai_space_check.py`): the AI's three decisions about the spaceship, 4,500 contexts; replayed by `native_ai_space_vectors`.

**docs/evidence/mutations/README.md**

> `ai-space.json` (`crates/engine/src/original_production/space.rs`, filter `native_ai_space`): 16.
