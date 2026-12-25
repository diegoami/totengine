# The strategy pass: drops, stance, missions, close

Track E5 (#117, slice E5 of [decision 0010](../decisions/0010-unit-ai-wiring.md)). Edition: Test of Time 1.1, `civ2.bak`, unpatched.
Labels: **native** = that program run under Unicorn; **static** = read in its disassembly. No original game was run.

`0x505df1(civ)` runs in a civ's turn after its cities and before its moves (static, `0x472756`). Its middle, the tables, is slice E3
([`strategy-tables.md`](strategy-tables.md)). This is the rest: `0x505df1..0x5063c6` before the tables and `0x50840f..0x509a51` after them.
[`tools/strategy_missions_check.py`](../../tools/strategy_missions_check.py) ([report](strategy-missions.json), [vectors](strategy-missions-vectors.txt)) executes it part by part
and as one call; `engine::strategy_missions` replays it.

## What is compared

`drops` and `whole` are entered at the routine's own first instruction. The other parts start at their first address, from a frame full of `0x5a` that holds only
the variables the part before leaves, and stop at the next part. The outcome is **every byte changed** in the program's image
`0x400000..0x800000` and in the map's tile records, the frame variables that pass on, the calls recorded, the draws, and the moves left of the units for which they changed.

| Part | Range | Contexts | What it does (native) |
| --- | --- | --- | --- |
| drops | `0x505df1..0x5063c6` | 1,000 (a unit moves in 125) | brings paratroopers within range of empty enemy cities |
| stance | `0x50840f..0x508595` | 1,000 | the end of a civ without cities and settlers, the government, the weights of the notes |
| missions | `0x508595..0x50996c` | 2,000 (333 of them on an 80x94 map) | upgrades, disbanding, a note for each unit |
| close | `0x50996c..0x509a4c` | 1,000 | two city flags, the notes' ageing |
| whole | `0x505df1(civ)` to its return | 1,000 | these four with E3's tables between them, each on what the one before left |

**Replaced** (recorded, answer 0): the production chooser `0x434d81`, the end of a civ `0x48bb52`, the change of government `0x52588e`, and the city totals
`0x4c1bdf`. The last writes only the shield-box rows `0x6537fc`, with the value it gave natively for that city on the same state before the run. The CRT `rand()`
`0x5b11d0` returns the context's values. Everything else runs natively: the choice of a government `0x528781`, the note writers, the ageing `0x479d36`, the placement
`0x569afe`, the deletion `0x56c652`.

**Not compared:** scratch words (`0x5e6f70`, `0x6673f4`, `0x5d75b8`, `0x6537fc`); the count of unit slots `0x607666`, which the engine does not keep; the unit's byte of movement spent
(the moves left, asked natively afterwards, stand for it); in the replay, three words of a unit record that nobody reads any more (below).

**Branches.** 165 conditional branches, all taken both ways but for 8 sides:

* `508d00` not taken: dead code. A unit alone in a city has left the block before.
* `506163`, `5085ac` not taken: the network game (`0x607652` at least 3). **Not tested.**
* `505fe9`, `5061c6` not taken: cities on two maps. **Not tested**; the engine has one map.
* `5287db` not taken, `5287f3` both: the second argument of `0x528781`, which the pass always gives as 0.

## The rules

**Drops.** For a computer civ that knows the advance of type 13 and counted at least one unit of type 13 *in its last pass*. For each city of a civ it is at war with (treaty bit
`0x2000`) in which no unit stands: the own cities within the paradrop range (`@COSMIC` row 19, half the sum of the offsets) of it, by slot. If one
holds a unit that can paradrop (type flag `0x100`, any type), the target is served. Else the first own city that is out of range of the target but within
range of that one, and holds such a unit with movement left, sends it there: straight to the head of the stack, seen by nobody, its movement spent. One unit per target.

**The barbarians** (civ 0) skip stance and missions: `0x50840f` jumps to `0x50996c`. They do get the close part.

**End of a civ.** A computer civ whose tables counted no settlers and no cities: `0x48bb52(civ, 0)`.

**Government.** A computer civ, when turn + civ is a multiple of 8: the government it likes best (words `0x5f7372`, 0 to 6, one for each) among those it may have, the higher number
among equals, 1 to 6. If it likes Anarchy more than 0: Despotism only, or 1 to 3 when it is a Democracy. With bit 1 of `0x607640`, for a civ of power rank below 6: more
than 6 advances behind the civ in `0x607653` sets the word of Democracy to -2, more than 8 also that of the Republic to -1. Nothing at all with scenario bit `0x10`,
except out of Anarchy. No draw.

**Weights.** `base` is an eighth of the civ's military units, 3 to 99. Each AI note weighs `base`, one of kind 0 twice that, and one more for each unit sent to it.

**Which units.** From the last slot down; of a person only automated ones (bit `0x8000`). A type with attack 99 or more gets mission `0x21` and nothing else. Orders `0x10`
are left alone. Orders below `0x10`, but not go-to, set mission `0x3f`; those of 4 and more (jobs) and sleepers stop there; so do units off the map, and units on mission `0x37`.

**Old units.** Only a computer's, and only when `turn & slot & 15` is 0. A unit is old when the civ knows the advance that ends its type; Warriors (type 2)
also under a government above Despotism on a landmass of policy 4. It stays as it is beside a foreign unit on the same kind of terrain, alone in a city, at sea, or on a landmass with mark `0x10`. Otherwise:

* in a fortress, if its advance has passed, the civ on screen does not see it and is not its own: it becomes the first type of the same role that begins with the advance that ended it and that the
  civ may have, no veteran any more, with the movement spent kept. Without such a type it stays.
* else it is disbanded, and a city there gets half its cost in shields. Units asleep in it wake. If it was the last settler of its type and the civ has no city: `0x48bb52(civ, -1)`.

**Which note.** Caravans on their way to somebody else's city, and units of role 0 without attack, take none. A note counts when its kind is the unit's role (`0x15` for a marked founder) and it lies on the unit's
landmass; for an aircraft with at least the Bomber's attack (type 28), also any of its role or of kind 2, anywhere. A ship with type flag `0x4000` that meets a note of kind `0x12` looks for
that kind from there on. With `d` the distance and `v` the note's value, the cost is

    weight * d / (v + 1)          ships and land units (half the weight for kind 0)
    d                             aircraft of range 1, only if (moves - 2) / 2 is at least d
    (4 or 2) * d / (v + 1)        other aircraft: 4 within one turn's moves; only odd v, and only when turn / 2 + slot of the note is odd

A unit on orders 1 or 2 moves only for `v` of 2 and more, never out of a city, and only if `v * base` reaches the cost or nobody was sent there yet. For a person's unit a polluted tile
nobody was sent to costs an eighth. The least cost wins, the first among equals, if it is below 9999 and `cost / base` is below `4 * v`.

**Then.** On the note's tile: orders `0x10` and mark `0x80`. A unit of role 1 in a fortress leaves only for an odd note, and leaves a plan note (kind 1, value 2) for its place. A type that can paradrop
walks only to an own city. Others get go-to orders with mission `0x31`. A settler sent to a city's tile uses the note up.

**One scenario.** With bit `0x80` of `0x607640` and scenario bit `0x8000`, civ 3 (a computer's) sends its units of types 10 and 22 on rows 40 to 92 to fixed places: (43,53); on turns 4 to 12, type 22
to (76,34) or (67,91). A unit without bits 1 and 2 of word `+6` draws `rand() % 3` for its road, every time, because the word is put back afterwards. **The only draw of the whole pass**, and it is the
CRT generator, not `0x554aa0`.

**Close.** Of the civ's cities, flag `0x200` goes unless `0x400` is set, and `0x400` goes. An AI note with a value below 0 is emptied (kind -1); every value becomes negative. Then
the 16 plan notes are written as AI notes again, and those of kinds 2 and 3 can send units (`0x4796d0`). So a note lasts one pass and is gone in the next unless somebody writes it again.

## Mutations and limits

271 breakages in five lists (`mutations/strategy-missions-*.json`): drops 31, stance 39, units 176, close 19, whole 6. All are killed by the replay of the part they break. Two more are
equivalent and in no list: looking at notes of kind -1 (no role is -1), and at notes of value 0 (`cost / base` is never below 0).

* Contexts are synthetic: 12x12 maps with one landmass and a few tiles of others, up to 12 live units, 13 cities; one sixth of the missions on an 80x94 map, and one twelfth
  with a single unit and note at the edge of a comparison.
* The stacks are made by the original's own placement, one civ on a tile.
* What the replaced routines do is not tested. `0x4c1bdf` also rewrites bits `0x400` and `0x800` of the word `+6` of the units at home in the city (static).
* Words the original leaves in a unit record and nobody reads: the y of a go-to that sleep dropped; the ship of a sleeper that woke because the ship was disbanded; the place `-100 * (owner + 1)` of a unit that
  is gone. The engine's record differs there, and the replay leaves them out.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/strategy_missions_check.py --out docs/evidence/strategy-missions.json --vectors docs/evidence/strategy-missions-vectors.txt
```
