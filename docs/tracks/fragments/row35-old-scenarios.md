# Row 35: scenarios of the older editions

## Question 1: does Test of Time open them?

**No.** So ToTEngine converts them itself (below). Branch `claude/row9-original-ai-clients`. No original game was run.

### The original's answer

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

### What the files hold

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

## The conversion

`tot_kit::old_save` puts a file of number 0x27 or 0x28 into the form of 0x32 **when it is opened**; `parse_sav` and everything behind it read that. A saved game keeps the result, so a later change of the conversion cannot move it. The old number stands in byte 9, which the original writes and does not read (`0x47d4f3`). No format of ours changed; files of today take the same way as before.

**The conversion is client policy** as a whole: no original does it. What is proven is that the original understands the result as we mean it.

### The proof

*Native*, `tools/old_save_check.py`, evidence `old-saves.json`, `old-saves-vectors.txt`: 48 files (the 42 above and six `.ALT`, other versions of Samurai and Jules Verne that lie beside them).

* civ2.bak's own loader `0x461033` reads **48 of 48** to the last byte (`0x4622ea`; the calls for Windows, rules and pictures replaced). The same run reads all 22 scenarios of today, as a control.
* What then stands in its memory is compared with the old file, read by the probe's own reader: 45 kinds of comparison, 9,078 units, 2,318 cities, all tiles, all eight civs, **no difference**. Terrain, a tile's owner, the city on it and every building are asked of the original's own functions.
* Five files spoilt on purpose are all noticed.
* `native_old_saves_vectors` converts them again and compares hashes. Mutations: `old-save.json` (25), `old-sheets.json` (15), all noticed.

### Every field: carried over, decided or empty

| Part | What becomes of it |
| --- | --- |
| Turn, year, difficulty, flags, players, counters, first discoverers, wonders, power ranks | carried over; the first 330 bytes are the same in both |
| Options (sound, windows) | **decided:** the lower half as it is, the upper half as in a new game. The original replaces them with the player's own after loading (`0x463e6f`) |
| Kind of game | **decided:** Original (0) |
| Warming and pollution | carried over to the first of four maps |
| Names, titles, treasuries, research, advances, treaties, attitudes, army figures, contacts, throne room, spaceship | carried over, eight bytes further on |
| Tables by kind of unit | carried over; 80 places instead of 62 (0x27: 54), the rest **empty** |
| Advances 93 to 99 in 0x27 | **empty** |
| The AI's tables by region (forces, cities, policy) | carried over for regions 0 to 63; 64 to 255 **empty** |
| The AI's 48 + 16 goals | carried over; the map of each **decided:** the first |
| Map, what each civ remembers of it, region numbers | carried over |
| Region table | carried over, 40 bytes each instead of 16; the rest **empty** |
| Transporters, leaders' and units' own words of Test of Time | **empty**, as in every classic file of today |
| Units | carried over; map **decided:** the first; the last six bytes as creation leaves them |
| Orders | **by meaning:** "Build Transporter" came in before "Go to", so 11 is 12, and the AI's own 27 is 28 |
| Cities | carried over; map **decided:** the first |
| Production and buildings | **by meaning:** "Transporter" came in as building 35, so every wonder is one higher |
| Marks of life of units and cities | **decided:** numbered from 1; the original renews them itself |
| Leaders' rows, cursor, power history, windows, fallen civs, scenario parameters | carried over |
| A city without a name (one, in "Santa is Coming") | stays without |
| A saved game with events under way | **refused**, with a message. None is installed |
| Other old numbers (0x26, 0x2c) | **refused** as before: no file here to check them on. 0x2c is what the last version of Multiplayer Gold saves |

### Rules, events, pictures

* **Rules:** the scenario's own; missing sections, the building "Transporter" and its order, and the last lines of `@COSMIC` and `@CIVILIZE` (an advance behind the hundredth is left out, as the original does) come from `Original/Rules.txt`, which joins the saved game's identity. A folder without `Rules.txt` is played by Test of Time's. Whose rules hold is the owner's direction: Test of Time's, and the first line of the preflight says so.
* **A number in a leader's row** ends at its first other character, as in the original (*static*, `0x4868bf`): in "Paradise World" a comma is missing. Before, no AI could read those Rules; this can only turn that failure into a value.
* **Events:** 24 of 25 files were read; in the American Civil War the last `@ENDIF` is missing. The original keeps such an event (*static*, `0x4d3e44`: it is there from its `@IF` on, and `@ENDEVENTS` or the end of the file ends the reading in any state), and so do we now. Now 25 of 25.
* **Pictures:** the cells are **not** all in the same places, found by looking. `old_sheets.rs` moves them on opening: one ground picture instead of three (resources stand in the places of the others), units 48 lines high instead of 64, building pictures one or two places on, grey round the cities cleared. The large resource icons do not exist in the old sheet, so today's are used, as for the windows. *Client policy*, after the cut table in the clean-room reference (P03) and the installed sheets.
* The numbers 1 to 4 in the corners of the river mouths' cells are left out, for every sheet (Roman Civil Wars has them too): in the original the next tile covers them.
* What is not in the folder comes from Test of Time, and the preflight names it.

### Ancient Empires 3500 BC ("Seeds of Greatness")

Number 0x28, downloaded for the owner, kept outside the repository; nothing in the archive was run. The original refuses it and reads our conversion to the last byte (*native*): 97 units, 9 cities, the same as in the old file but for one word, **the year**: the file says 3950 B.C., the original reckons it anew from the turn on loading, 3500 B.C. Our preflight and calendar say 3500 as well; the first round alone still has the file's year, for the size of a village's gold.

It has an Events file for each civ (`Events-H.txt` for the Hittites and so on, about 70 events each) and a batch file that copies one over `Events.txt`, which only warns that this was forgotten. **Client policy:** ToTEngine takes the file whose letters begin the name of the civ that is played, or looked from when watching. The preflight says so and names it beside the civ. Only where every such file fits one civ and no two the same; only for the older editions' scenarios. The saved game is bound to the file it was played with. Mutations: `own-events.json` (5).

### Looked at

Browser client, watched: Ancient Empires 3500 BC, the Age of Discovery, the American Revolution, the Great War, Alexander, the Crusades, Napoleon, the American Civil War, World War II, Samurai, the Age of Reptiles, the New World. In a test: Alexander, the Crusades and the Civil War play two rounds with each AI, and a person's game is saved and restored the same.

**Not looked at:** the building pictures in the city window; the desktop client (it shares the sheets and the drawing list).

### Watched to the end

*Engine run*, `cargo run --release -p totui --example scenario_table -- HOME SECONDS PART`: every seat with the same AI, seed 1, to the scenario's own limit of turns.

| Age | Scenario | Turns | ToTEngine's own AI | The original's AI |
| --- | --- | --- | --- | --- |
| Ancient | Ancient Empires 3500 BC | 352 | to the deadline | to the deadline |
| Ancient | Alexander the Great | 150 | to the deadline | to the deadline |
| Medieval | The Crusades | 125 | to the deadline | to the deadline |
| Early modern | The Age of Discovery | 250 | to the deadline | to the deadline |
| Early modern | The American Revolution | 78 | to the deadline | to the deadline |
| Napoleonic | The Age of Napoleon | 120 | to the deadline | to the deadline |
| Industrial | The American Civil War | 84 | to the deadline | to the deadline |
| World wars | The Great War | 66 | to the deadline | to the deadline |
| World wars | World War II, Europe | 46 | to the deadline | not offered (option 0x8000) |

The other 32 and today's scenarios are being run; in a first pass of 15 seconds each all of them started and played on.

### Open

* The author's `.sav` rule ("saving embeds the events") does not apply to ours: a saved game reads the file again.
* World War II and East Wind, Rain have the option 0x8000 ("civilizations that wait"), for which the original's AI is not offered; the built-in one plays.
* The original takes one of a scenario's `.ALT` files at random when it opens it (*static*, `0x463d4d..0x463e55`). The clients do not list or draw them.
* Constantine's `@ENDI`: see below.
* "Ancient Empires 1200 BC" and "Constantine" hold units with the old order 27 (15 and 23): somebody's conversion missed that shift. The original loads them so.

## Three things for the scenarios of today as well

**Cities look as in the original.** In every scenario, the Fall of Rome included, all cities had one of two ancient pictures; only generated games knew a style. *Native*, the original's routine `0x53805c` on 1,500 cities made up at random (`tools/city_look_check.py`, `city-look-vectors.txt`, all 56 pictures): the style of the leader's row in the Rules (in a saved game the person's own choice), then the Renaissance with Invention, the factories with Industrialization, the modern towns with Automobile and Electronics (in the Fantasy game advances 94, 93 and 91); four sizes; a capital one size larger, always one's own and up to difficulty 2 a computer's; walls with City Walls or a working Great Wall. The barbarians know no advance. The conversion had lost nothing. `engine::city_look`; the atlas has the 28 walled pictures too (`client-atlas-v9.json`: 440 pictures, the 412 of v8 unchanged). Only what is seen. *Not native:* whether the Great Wall works is asked of the engine's own rule.

**Constantine's `@ENDI`** (line 801, for `@ENDIF`): two events ran as one, so the Sappers of one chance in six brought the Hermits along. A new game asks for the original's reading, `corrections` bit 32 (`EVENTS_APART`); saved games go on as they were. Only the clients read both; tools that call `EventEngine::new` keep the first reading.

**ToTEngine's own AI was slow for no reason of its own:** each look at the world built the tree of advances anew from the Rules' text. It is kept now for as long as the Rules do not change (`RuleSections::kept`). The end of the Crusades, the American Revolution and the Civil War is the same to the last bit with both AIs, in a half to three quarters of the time.

## Texts for the registries

* `CHANGELOG.md`: "Cities are drawn in the style of their people and age, with walls, in every scenario." "New games of Constantine keep two events apart that a typing error ran together." "The computer's turns are faster, most of all with ToTEngine's own AI."
* `docs/evidence/README.md`: "City pictures (`city-look-vectors.txt`, `tools/city_look_check.py`): 1,500 cities, `0x53805c`." The atlas manifest is `client-atlas-v9.json`; `import-dependencies.json` counts 440.
* `docs/evidence/mutations/README.md`: `city-look.json` (13, `engine/src/city_look.rs`, test `city_look`), `events-apart.json` (6, `engine/src/events.rs`, test `come_apart`).

* `CHANGELOG.md`: "Scenarios of the older editions (Multiplayer Gold, Fantastic Worlds, Conflicts in Civilization) can be opened, watched and played: put a scenario's folder into the Test of Time installation. ToTEngine converts them, and says so; the original Test of Time refuses them."
* `docs/evidence/README.md`: "Older editions' files (`old-saves.json`, `old-saves-vectors.txt`, `tools/old_save_check.py`): the original's loader refuses 0x27 and 0x28; it reads all 48 conversions to the end, without a difference to the old files."
* `docs/evidence/mutations/README.md`: `own-events.json` (5, `totui/src/resources.rs`, test `own_events`), `old-save.json` (25, `tot-kit/src/old_save.rs`, `-p tot-kit`), `old-sheets.json` (15, `totui/src/resources/old_sheets.rs`, tests `old_c`).
