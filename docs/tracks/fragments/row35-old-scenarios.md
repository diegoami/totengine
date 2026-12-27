# Row 35, question 1: does Test of Time open the older scenarios?

**No.** Branch `claude/row9-original-ai-clients`; nothing but a probe and this text. No game was run.

## The original's answer

*Native*, `tools/old_save_check.py`, evidence [`old-saves.json`](../../evidence/old-saves.json): civ2.bak's own loader `0x461033` on every installed file, up to the point behind the version check and the first blocks.

| Files | Number | Answer |
| --- | --- | --- |
| Multiplayer Gold, 31 (30 scenarios, the tutorial) | 0x27 | refused, message `LOADOLDSAVE` |
| Multiplayer Gold, 11 scenarios | 0x28 | refused, the same |
| Test of Time, 42 | 0x32 | read on |
| Test of Time, 4 of ToTPP's | 0x33 | refused, the same |

* The check `0x45f0f8` lets 0x30, 0x31 and 0x32 through and none of the other 65,533 numbers. The message's text: "Failed to load game: file is in obsolete format."
* It looks at the number after twelve bytes and converts nothing. *Static:* all three calls of the check are in the two functions that open such files; the probe asks both. ToTPP's own check (`TOTPP.dll` `0x10018d18`) lets 0x30 to 0x33 through, so it refuses them too.
* With its number changed to 0x32 an old file gets past the check and would be read in the wrong places.
* By the way: the original opens 0x30 and 0x31, which `tot-kit` refuses. No such file is installed.

## What the files hold

The layout is described in the clean-room reference (`docs/algorithms/F06`, sections 2 to 7; read, no code taken). Walked with it, **all 42 files end at the last byte**, and every city but one has a name where it should be (one in "Santa is Coming" has none).

| | Multiplayer Gold | Test of Time |
| --- | --- | --- |
| Maps | one | up to four |
| Bytes a tile | 13 | 13 and a 2-byte trailer to each map |
| A civilization | 1,396 (0x27) or 1,428 (0x28) | 3,348 |
| A unit / a city | 26 / 84 | 40 / 92 |
| Regions | 64 of 16 bytes | 10,240 bytes in all |
| Scenario parameters | 100 | 100 |

The largest are 202 x 98 and 180 x 96; at most 684 units and 197 cities. No file holds events; 25 of the 40 folders have an `Events.txt`. 37 have a `Rules.txt`, 34 a `Units.gif`, 21 a `Terrain1.gif`, all of 640 x 480 as today's.

## What a converter of ours would have to decide

No original does this step, so every line here would be **client policy**, labelled so.

1. **Same meaning, another place** (most of it: map, units, cities, treasuries, advances, treaties, objectives). Little to decide, field by field, but each to be checked.
2. **What the old files do not have:** the map a unit or city is on (the first), transporters (none), the pollution of four maps (the first gets the old one), regions 65 to 256 (empty, or all counted anew).
3. **Shorter tables of 0x27:** 93 advances and 54 kinds of unit instead of 100 and more. The rest is zero.
4. **What the original's AI remembers** (goals, strengths by region, attitudes): taken over where the place is known, else empty.
5. **Rules files.** None of the 37 has the ten newer sections, among them the settings for rivers, transport and sounds; `@COSMIC` has 21 or 22 lines instead of 32. The missing lines would come from Test of Time's own `Original/Rules.txt`.
6. **Whose rules hold.** The scenario would be played by Test of Time's rules, not by those it was made for. That changes balance, and the preflight should say so.
7. **Pictures and texts:** the sheets have the same size; whether every cell is in the same place is not checked.

**Proposal:** put the old file into the form of 0x32 in memory and let today's reader take it from there. Nothing changes for today's files, and civ2.bak's own loader can then be asked under Unicorn whether it accepts the result and reads the same map, units and cities from it.
