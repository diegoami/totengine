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

## Choosing what to build, and the new city (findings 7 and 11)

- `client/production.rs` has the list: its order, its pages, what stands in a row, and the help. `client/tests/production.rs` opens it in every installed scenario.
- The list had left out ships and aircraft since the days of the land game (only land units passed a filter in `client/mod.rs`); the engine took such orders
  all the time. Ships are offered by open water alone, as in the original:
  `engine::open_water` reads the city's two flags, and where a city founded here lacks the second, the map. In the installed scenarios that is the
  original's own answer in 2,911 cities of 2,920; the other nine (three each in two copies of Hannibal, three in ae-1200b) lie by lakes with the old number 63, where we offer ships and
  the original does not. The engine itself still refuses no ship to an inland
  city: that is a rule, and rules did not change here.
- What the original lets a person do (*static*): the list calls `0x49ed55(civ, city, type)` for every type (`0x4ec239`) and leaves out what it refuses, so a
  person never sees a ship in a city without access to the sea and has no way to order one. For types of the domain 2 it wants two bits of the city's flags
  (`0x5fd156`, a dword): `0x200000` (`0x49effc`) and `0x80` (`0x49f021`). Both are set when the city is founded, in one loop over the city's square and its
  eight neighbours (`0x4331ea..0x43334a`): `0x80` when one is the sea, `0x200000` when that water has more than one square (`0x43328a`), or belongs to the
  bodies numbered 255 and up and `0x80` was set by an earlier neighbour. No other place found that sets them: the test for the computer's cities is the same routine. `0x49ecb6`, often named for this, asks whether
  an *advance* can be researched.
- The window reaches from under the menu to the stage's foot: 19 things to a page, in place of 12.
- `Client::show_new_city` opens the window after the name is given.

| What of the original | Where | How |
|---|---|---|
| The list has the units by their number, then the improvements 1 to 39, then the 28 wonders | `0x4ec213..0x4ec40d`, `0x4ec41d..0x4ec51a`, `0x4ec526..0x4ec639` | *static* |
| The row of the present item is the chosen one when the list opens | `0x4ec3ea`, `0x4ec4f3`, `0x4ec612` | *static* |
| After a city is founded by its Settlers: the box `@FOUNDED`, the hint `@FIRSTPRODUCT` at the first city where hints are on, and the city's window. It asks nothing about production by itself | `0x547b7d`, `0x547b8f..0x547bd7`, `0x547be4..0x547c04` | *static* |

Ours: the headings between the kinds, the cost beside the turns, and no box "Found New City": the window says the same.

## Units by name, and small things (findings 9, 10, 18, 20; faults 3 to 7)

- `client/units.rs` words a unit: name, veteran, order, home, place, moves. Every list and tooltip asks it, so that no number of the program is shown. The list
  of a square's units has nine to a page; the panel shows two keys and the way to the list where there are more than three.
- `engine::order_help::UnitOrder` and `HumanSession::order_problem` answer whether an order of the menu would be taken. The checks are the orders' own, split
  off from them without a change (`fortify_problem`, `sentry_problem`, `job_problem`, `automate_problem`). `the_menu_and_the_engine_agree` tries four orders with
  every kind of unit of West Rome against the engine.
- `client/words.rs` has a sentence for each short answer of the engine and of the client. A test reads the engine's sources for refusals and fails where one has
  none. The short words themselves are unchanged, for logs and tests go by them.
- The label "Go Home To Nearest City" outside a city is the original's (labels 58 and 59); that it is chosen by the unit standing in a city was not read.

Not here: joining a city with Settlers. The original's menu has it ("Join City", label 51); the client has no such order.

## Great news (finding 13)

- `client/great.rs` compares what the view had before with what it has now, for every kind of opponent: own cities gone or won, wonders by F7, peoples met and
  gone, and a people that has cities of another. It tells nothing that the view, F7 and F9 do not show; a civil war in the fog has no box. While the others move,
  also where one of them waits for an answer, it waits; then there is one box for each kind.
- The pictures are 70 to 77 of the installation's `Tiles.dll`, read by `resources/backdrops.rs`; without them the box has words alone.
- The option is `GameOption::GreatNews`, on at first, kept with the others beside the saves.

| What of the original | Where | How |
|---|---|---|
| Boxes with a picture: a city captured (`CITYCAPTURE`, `CITYWINALLY`, `CITYLOSEALLY`, `CITYCAPTURE2`) 70, disorder 72, "We love the king" 74, a new city 76, and one more where the person's people know advance 37, Electricity | `0x4c558f`, `0x4c5711..0x4c576f`; callers `0x4f12fb..0x4f13a9`, `0x53dfae..0x53e686`, `0x4c9a23`, `0x4c9e89`, `0x547b87` | *static* |
| Which library: `TILES.DLL` is the only one that has pictures 70 to 77 | the resources of the installation's libraries | *seen in the files* |

Ours: the siege for a people's end, the riot for a civil war, the fireworks for a wonder, several cities in one box, and that disorder, celebrations and new cities
stay without one.
