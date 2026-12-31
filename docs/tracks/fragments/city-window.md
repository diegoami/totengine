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

## The city's window (finding 8)

- `client/city.rs` has the places of the panels and draws them, `client/city_rows.rs` the rows and boxes of icons and the boxes that say where a figure comes
  from, `client/city_panels.rs` the pane at the right, `client/units.rs` a unit in words.
- `engine::city_sources` takes each figure apart. It decides nothing: its parts are taken from the routines that make the figure, and its test holds their sum to
  the figure in every city of every installed scenario, under all seven governments, with specialists, Capitalization and all buildings.
- `client/tests/city_window.rs` opens every own city of every installed scenario: no word leaves its panel or lies on another, on a key or a picture.
- The map no longer shines through between the panels; the original has black there (`docs/manual/screenshots/original/city.png`).

| What of the original | Where | How |
|---|---|---|
| Rows of icons for food (what is eaten at the left, surplus or hunger at the right), trade and corruption, tax, luxury and science, and support, waste or shortage and production, with the labels 64 to 75 and 204. The program has them beside the net figures of the reference capture; which of the two it shows when was not traced | `0x4df300..0x4e0d20` | *static* |
| Icons overlap when they have no room | `0x51b770` | *static* |
| Citizens: happy, content, unhappy, the angry last of these, men and women by turns through all of them, then the specialists in their order | `0x4dd28b..0x4dd573` | *static* |
| The box of food: a column for each citizen and one more, as many lines as the Rules have rows (`0x6537e0`) | `0x4e281d..0x4e2a2b` | *static* |
| The dark icons for hunger, shortage and corruption, and the others, 14 x 14 in `Icons` from (1, 290) on | the sheet itself | *seen in the file* |

Ours: the box of shields as icons (the capture has a bar), one icon for several shields above 250; the grounds behind the rows, after the bars of `City.gif`; the
faces in the *Happy* pane without the pictures of the buildings that cause a step.
