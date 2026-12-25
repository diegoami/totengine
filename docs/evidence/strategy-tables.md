# The strategy pass: its tables

Track E3 (#117, slice E3 of [decision 0010](../decisions/0010-unit-ai-wiring.md)). Edition: Test of Time 1.1, `civ2.bak`, unpatched.
Labels: **native** = that program run under Unicorn; **static** = read in its disassembly. No original game was run.

`0x505df1(civ)` runs in a civ's turn after its cities and before its moves (static, `0x472756`). Its range `0x5063c6..0x50841e` rebuilds the
tables that the unit AI and the computer's purchases read. [`tools/strategy_tables_check.py`](../../tools/strategy_tables_check.py)
([report](strategy-tables.json), [vectors](strategy-tables-vectors.txt)) executes it part by part and as one sequence; `engine::strategy_tables` replays it.

## What is compared

Each part starts at its first address, from a frame full of `0x5a` that holds only the variables the part before leaves, and stops at the next part. The
outcome is **every byte changed** in the program's image `0x400000..0x800000`, plus the four frame variables that pass between
parts. A write the port does not make, or one it makes too many, fails the replay. Two scratch globals are left out: `0x5e6f70` (distance of the
nearest city) and `0x6673f4` (the neighbour found).

| Part | Range | Contexts | What it does (native) |
| --- | --- | --- | --- |
| clear | `0x5063c6..0x506758` | 1,000 | wonders per group of seven; empties the civ's tables; counts founding notes (kind `0x15`, value above 0) per landmass |
| founders | `0x506758..0x5069d9` | 1,000 | clears bits `0x80`, `0x100`, `0x200` of the civ's units; marks its settlers without a home |
| units | `0x5069d9..0x5073fc` | 1,000 | types, military units, strength, ships, caravans; notes on damaged foreign units; orders; settlers with a home |
| cities | `0x5073fc..0x507957` | 1,000 | city counts and sizes, items built; notes on cities |
| lands | `0x507957..0x50840f` | 1,000 | at-war bit, marks and policy per landmass, cities asked for a new item |
| whole | `0x5063c6..0x50840f` | 1,000 | the five in sequence, each on what the one before left |
| round | `0x473ac9()` | 1,000 | the human civs' fewest and most wonders per group |

`0x50840f..0x50841e` only jumps: civ 0 goes on at `0x50996c`, the pass's close, the others to the stance part (corrected by track E5, native: [`strategy-missions.md`](strategy-missions.md)).

**Replaced:** the production chooser `0x434d81`, recorded and answered 0. Everything else runs natively, the note writer `0x4796d0` with its go-to orders
included. The moves left of each unit (`0x568f99`) are taken natively first and given to the port as an input.

**Branches.** 138 conditional branches; 127 are taken both ways. Of the 11 sides not reached:

* `506add`, `5070db`, `50716b`, `5075b7`, `507ccb`, `507f42`: dead code. Each repeats a test that an earlier branch has already decided.
* `50678a`, `506a0b`, `50747d`, `507a73`: the network game (`0x607652` at least 3). **Not tested.**
* `507246`: a home city on another map than its unit. **Not tested**; the engine has one map.

## The rules

**Founder's mark** (bit `0x200`). All of a person's settlers get it. So does a settler without a home on land; if the nearest city of anybody is less than
4 away and the civ's own, that city gets flag `0x40`. A settler with a home gets the mark while the settlers met so far on its landmass
are at most the smaller of the founding notes there and

    (per / 2 - expansion + cities - 1) / per      (+1 for type 1 and for types with bit 0x20 of byte +0x24)

with `per` 4 under Anarchy and Despotism, 3 for governments 2 to 4, 2 above, `expansion` the leader's byte `0x606f49`, and `cities` the count **from the
civ's previous pass**, because the cities part comes later. Without cities there it gets none. For a computer, a home city that has its founder
already (`0x40`) takes the mark away and the settler out of the count. A marked settler within 4 of home sets the city's `0x40`.

**Orders.** A computer's unit asleep wakes (`0xff`) unless it is a land unit at sea; orders of `0x10` to `0x7f` are dropped; a unit then without
orders beside units of a civ that is no ally gets orders `0x10`. Anybody's land unit at sea sleeps, and so does a unit off the map.

**Notes.** `(kind, value)`: a foreign unit that has lost half its hit points or more, in sight, no cease-fire or peace, while damage lasts: (0, 1) on
land, (2, 1) at sea. A city of a hostile civ: (0, 4), or (0, 2) behind City Walls, except in the turns when turn + slot is a multiple of 3. An
empty foreign city without cease-fire, peace or alliance: (1, 2) and (0, 3). An own empty city: (1, 5). While difficulty x turn is at most 200, a
person's city that the civ does not know gives no note.

**Policy** (`0x5f7270`) of landmasses 1 to 254. The later line wins:

1. 4 if the land is full and the civ knows Map Making, else 5. Full: twice the units exceed the land tiles (record word `+0`), or cities times room, plus 2, exceed
   plains and grassland (word `+2`). Room is 6, one more when a person leads the ranking with more than 4 cities after turn 150, one more with
   bit 4 of `0x607640`; on a landmass without marks, one more again and the leader's expansion byte added. The civ's own units and
   cities count twice, and so do an ally's.
2. 0 if a hostile civ is there and it is weaker (fewer military units than the civ has attack strength, or less strength than the civ has units)
   or the civ has no city there; also if the barbarians hold a city there.
3. 1 if another hostile civ there is neither, or a person under cease-fire or peace has more strength than the civ's units and half its strength.
4. 0 if the civ has neither military units nor cities there, unless the only civs there are at peace with it.

A civ counts only with military units there, and if it has no city there only with more than a quarter of the civ's strength. Landmasses 0 and 255 get 5; 255 (all small
islands) gets 4 when the civ has at least as many cities there as on all other landmasses.

**Marks** (`0x5f7170`): the bits `statistics.rs` already had, 1, 2, 4, 8 and `0x10`, and no others.

**No random draw** is made anywhere in the range (static: no call to `0x554aa0`; native: the generator's state is in the image and never changed).

## Mutations and limits

212 breakages in six lists (`mutations/strategy-tables-*.json`): clear 19, founders 17, units 63, cities 33, lands 68, round 12. All are killed by the replay of the
part they break. One more is equivalent and not in the lists: asking whether a wonder's city is the civ's own before
`has_active_wonder`, which asks it again (it only saves time).

* Contexts are synthetic: 12x12 maps, up to 20 units, 7 cities, 12 unit types.
* `0x434d81` runs in the middle of the lands part in the original, when later landmasses still have their old policy. What it would write is not tested.
* After a unit is sent to sleep, the original's record keeps the y of the go-to it dropped (x becomes -1). The engine drops both; the replay leaves that word out.
* A wonder whose city is gone: the port gives it to nobody. The original reads the dead record's owner. The probe has living cities only.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/strategy_tables_check.py --out docs/evidence/strategy-tables.json --vectors docs/evidence/strategy-tables-vectors.txt
```
