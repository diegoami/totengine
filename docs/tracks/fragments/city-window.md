# What the comparison with OpenCiv2 missed in our windows

Begun on 2026-12-31 from `docs/tracks/fragments/openciv2-comparison.md` (branch `claude/openciv2-comparison`). Both clients. No rule, order, save or
recording changes: the engine hands out more of what it knows, and nothing that the player may not know.

## Objectives (finding 4)

- `engine::victory::CityObjective` says what a city counts for: 1, 3 for a major one, and one for each wonder where wonders count. `HumanView::objectives` has it
  of the known cities alone, as last seen; a scenario that objectives do not decide has none.
- `client/objectives.rs` says it in the city's title, in Find City with whose the city is, in F1, in the map's tooltips, and as a gold sign at the city's plate on the map.
- A major objective counts for nothing without ToTPP's `[MajorObjective]`, as in F9, and is then not marked.

| What of the original | Where | How |
|---|---|---|
| "OBJECTIVE" (label 432) stands in the title of the city's window in the place of the population, and in two lists of cities, with "x" and the number where a city counts for more than one | `0x4ea91e..0x4ea98e`, `0x40bbdd..0x40bc5e`, `0x40d33f..0x40d3b5` | *static* |
| Only where the scenario's flags `0x607640` & `0x80` and `0x5f5e50` & 2 are set | the same | *static* |
| A city counts one with the flag `0x04000000` and one for each wonder in it where `0x5f5e50` & 4 is set; the major flag counts nothing | `0x42fe1c` | *static* |

Ours: whose the city is, the lines in F1, the sign on the map.
