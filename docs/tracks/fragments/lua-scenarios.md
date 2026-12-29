# Scenarios with Lua scripts

ToTPP, the Test of Time Patch Project, is by **TheNamelessOne**; its Lua interface is described in `docs/refs/totpp-api-zerobrane.lua` (ProfGarfield). What is marked *TOTPP.dll* was read in the installed library (0.18.4, static): behaviour in our words, no code of theirs.

## Step 1: what the scripts use (2026-12-27)

Counted by `tools/lua_census.py` (text only, nothing run), all names in [`lua-usage.tsv`](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/data/lua-usage.tsv). All 75 archives of the 54 Scenario League files were looked into, archives inside archives by name: **three have Lua**. The Korean War Redux has none (its rules need ToTPP, its events are an `Events.txt`), nor has any other.

| Scenario | Lines read | Hooks | Maps | What it leans on |
| --- | ---: | ---: | --- | --- |
| Warring States (installed) | 6,909 | 23 of the 29 | 2 lived on | every hook that decides something: defender, combat round by round, city yield, what may be built |
| American War of Independence | 10,255 | 17 | 1 | its old event file, read and played by a Lua engine of its own; combat; munitions by key |
| Napoléon I (events 1.5) | 9,060 | 12 | 1 (14 cities kept on the second) | 365 texts, treaties, money, the turn; a menu by key |
| Caesar's Gallic Wars | 2,527 | 10 | 1 | 330 created units, 94 texts, advances |
| Lalande 21185 (`Scifi/events.lua`, installed) | 534 | 6 | - | ToTPP's own example, small: the first test |

### Hooks

W Warring States, A American War of Independence, N Napoléon, C Caesar, S science fiction.

| Hook | Used by | In the engine today | To do |
| --- | --- | --- | --- |
| onLoad, onSave | all | a checkpoint replays the inputs, so a script's state comes back by itself | keep the text of onSave and compare it after a load |
| onScenarioLoaded | W A N | `fire_event("SCENARIOLOADED")` in `Game::scenario_human` | same place |
| onTurn | all | `round_events`, before the movement is given | same place, before the macro events |
| onTribeTurnBegin, onCityProcessingComplete, onTribeTurnEnd | W | **order differs**: the engine runs all civs' cities at the round's end, ToTPP each civ's own at the start of its turn | see "Order" |
| onUnitKilled | all | `Battle::kill_events`, `move_unit_with_events` | also losses that are no battle, as far as TOTPP.dll counts them |
| onCityTaken | W A N C | CITYTAKEN in three places | same places |
| onCityProduction | all | `city_news`, told at the round's end | at once, where the item is finished |
| onActivateUnit | W A N | none; a person's session knows whose turn a unit has | new; also for computer units |
| onCanBuild | W A N C | `can_build_unit`, `can_set_production`, the chooser's eligibility | one gate for all three |
| onNegotiation, onSchism | W A N C (S) | `negotiation.rs`, `no_schism.rs` | same places |
| onBribeUnit, onCityFounded | W A | `bribe.rs`, `founding.rs` | same places |
| onCanFoundCity | W | `found_city_problem` | same place |
| onChooseDefender | W | `select_defender` | same place; the original's AI asks it too |
| onInitiateCombat, onResolveCombat | W, A | `combat::resolve` plays all rounds in one go | rounds one by one, the coroutine between |
| onCalculateCityYield | W | `city_totals` | five amounts at their places |
| onGetFormattedDate | W | `calendar.rs` | the client's date |
| onKeyPress | W A N C | none | a command of the person with ToTPP's key numbers |
| onGameEnds | A | `victory.rs`, ENDGAME | same place |
| onSelectMusic | W | no music of scenarios | answered, plays nothing |
| onCentauriArrival | A | no spaceships | never happens |

Not used by any: onCityDestroyed, onGetRushBuyCost, onUseNuclearWeapon (last, onCityDestroyed with the others as its place exists).

### Objects and functions

* **There already, to be shown as they are:** units (place, type, owner, home, damage, orders, veteran, Go To, carrier), cities (size, owner, food, shields, buildings, specialists, workers, name), tiles (terrain, river, improvements, what each civ knows of them, owner, visibility, landmass, fertility), tribes (money, advances, research, treaties, attitude, reputation, rates, government).
* **Through engine functions that exist:** createUnit, deleteUnit, teleportUnit, giveTech, takeTech, captureCity, createCity, makeAggression, killTribe, enableTechGroup, destroyWonder, endGame. The macro events use most of them.
* **Missing in the engine:** deleteCity on its own and `city:relocate` (W); a tile's resource chosen by hand, `tile.terrain =` (W, 63 `getTerrain`: it paints whose land a tile is with it); a unit's `domainSpec`, `attackSpent` and visibility.
* **The rules change in play.** Scripts set a unit type's attack, defence, firepower, movement, who may build it, a terrain's yield and defence, `@COSMIC` values. The engine hands about an immutable `Rules`: a game with scripts needs its own copy that is changed between two calls, and changed back by replay alone.
* **Dialogs with a real choice are few**: in Warring States three (land taken over, a city looted, a tribe settled) and a test menu; in Napoléon a menu by key and two at a turn's start; in the American War the menus by key. All others only tell something and have one button. **The description has no section on dialogs**: read from TOTPP.dll (title, width, height, text, options, checkboxes, images, `show`).
* **More than 127 unit types.** Warring States has 189; a city's item is one signed byte here (`City::building`) and in the file, so types from 128 on read as buildings. How ToTPP tells them apart is to be read in TOTPP.dll.
* **Language:** `debug.getinfo(1).source` and `.currentline` (how each script finds its folder), `package.path`, `os.time`, `os.date`, `load` (saves), `print`, `io.lines` (the American War reads its `importedEvents.txt`), and once the wait `repeat until os.time() > t`. So the sandbox gives stand-ins of its own (agreed 2026-12-27): `debug.getinfo` with these two fields and a made-up path, a clock that counts its calls, `io.lines` and `io.open` for reading the texts of the scenario's folder. `io.write` is never reached and is refused.
* **Modules:** `civlua` and `functions` are ToTPP's and in no scenario folder but one: written anew here. All others come with the scenarios.

### Order

ToTPP: onTurn; then for each civ onTribeTurnBegin, its cities, onCityProcessingComplete, its units, onTribeTurnEnd. The engine: each civ's units in turn, then all cities, then the turn's number and onTurn. Warring States gives and takes a civ's money, yields and supply between those hooks, so it needs the right order. The staged rounds of imports have a city pass at each civ's start already (`run_staged_city_pass`). **Agreed:** in games with scripts (correction 4096) and only there, a civ's cities are worked at the start of its turn, as in the original.

### Slices

1. **Host:** Lua 5.3 vendored, the sandbox with its limits, `require`, our `civlua` and `functions`, seeded draws, the objects to read; the hooks onLoad, onSave, onScenarioLoaded, onTurn; correction 4096, and the mark of the script files in the setup of a game. Test: the science fiction script, small scripts for each function.
2. **What happens:** onUnitKilled, onCityTaken, onCityProduction, onNegotiation, onSchism, onBribeUnit, onCityFounded; functions that change the world; texts. Then Caesar, Napoléon and the American War play with computers in all seats.
3. **What decides:** onCanBuild, onResolveCombat, the changing rules, onActivateUnit, the order of the round.
4. **Warring States:** yields, defender, combat by rounds, the tribe hooks, relocate, resources, item numbers above 127, both maps (needs `claude/row9-original-ai-clients`).
5. **The person:** onKeyPress, dialogs with choices as questions of the seat, both clients; images; the date.
6. **The rest** of the description.

## Slice 1: the host (2026-12-27)

**What runs.** A new game of a scenario with an `events.lua` asks for its scripts (correction 4096), as both clients, `arena` and `watch_scenario` do. The files are run, then onScenarioLoaded, then onTurn before the macro events of every round, the opening turn too. All that a script reads and sets in the world and its rules works already but the few things listed below; the other hooks are taken and not called yet.

* **Caesar** 25 turns, the **American War** 15, **Napoléon** 12, with `builtin-1` in every seat, seed 1: their texts, reinforcements and payments come. One failure in the three: Napoléon's turn 8 names a tile of the second map, which is not in play. Warring States needs both maps. (`totui/examples/scripts_run.rs` prints what is told.)

**The sandbox** (`machine.rs`, `lua/prelude.lua`):

| Danger | Answer |
| --- | --- |
| Files, programs, libraries, compiled code | `string`, `table`, `math`, `utf8`, `coroutine` only; `load` takes text alone; no `string.dump`, `package.loadlib`, `os.execute` |
| Reading outside the folder | nothing is opened: the `.lua`, `.txt` and `.csv` files of the scenario's folder (three folders deep, no links, 32 MB, 1,000 files) are read when the game is opened, and `io.open`, `io.lines` and `require` look there |
| No end | 1,000 million instructions a call; what does much in one instruction (patterns, `rep`, `concat`, `move`, `sort`, a caught error) is counted too, and catching the error does not help. Lua's patterns are our own port, held against the library's in more than 500,000 cases, for theirs cannot be stopped |
| Few instructions on huge texts | the functions of `string` and `utf8` are counted by the length they read or give; for the operators (`..`, `==`, `<`) there is a clock: two minutes for one call from the game. It hangs on the computer, so it never decides how a game goes: the game ends there with a sentence, takes no more orders and cannot be saved |
| Memory | 512 MB; Warring States comes to 205, the others stay below 13 |
| Another game at the replay | `math.random` (15 bits, as on Windows) and `os.time` from the game's seed; `pairs` and `next` in one order (truths, numbers, texts, objects), `table.sort` without its look at the clock, `tostring` of a table without its address; `__gc` and `__mode` refused |

**A script that fails** ends that call with a sentence to the player, once for each trouble, and is asked again the next time, as in ToTPP; it is left alone after it ran over or failed 50 times. *Policy.*

**Previews.** A copy of the world is told of nothing; a question asked of one leaves no draw and no change behind.

**Saved games.** The replay brings the scripts' state and the changed rules about again. The checkpoint of such a game has a line `scripts LENGTH MARK rules MARK` before its end: the text of onSave and the rules as they stand, and a load that comes to others is refused. The script files are in the identity of the resources. A game saved before has neither, asks for no 4096 and loads as it did (test with Warring States).

**Read in TOTPP.dll** (0.18.4, static): the fields of units (`0x1000d528`, `0x1000d834`), tiles (`0x1000c44c`, `0x1000c788`), cities (`0x1000ba32`, `0x1000bdc6`), tribes (`0x1000e1b1`, `0x1000e4bd`), `civ.game` (`0x1000f96d`) are the bytes of the original's records, with their signs: `tile.improvements` of a polluted road is -112, no order is -1. Functions call the original's: createUnit `0x56a1c0`, captureCity `0x53c765`, makeAggression `0x53ac50`, canEnter `0x57073a`, teleport `0x56c174` and `0x569afe`, giveTech `0x49dedf`. A box: `createDialog` `0x1000b137`, `addOption(text, number)`, `show()` gives the number.

**Not as in ToTPP, or not there yet:** `tribe.isHuman` cannot be set; `reputation`, `turnsSinceCapture` and `peaceTurns` are kept for the scripts alone and begin at 0; no spaceships; sounds, films, music and the view do nothing.

Mutations: `lua-machine`, `lua-prelude`, `lua-objects`, `lua-scripts`, `lua-copies` in `docs/evidence/mutations`.

## Slice 2: what happens (2026-12-28)

ToTPP puts a jump of its own at the places below (*static*, its table of patches at `0x10010cb8`), and at most of them the original asks its macro event just before.

| Hook | Original | Here |
| --- | --- | --- |
| onUnitKilled | `0x53fea0`, in the routine of a death in battle, before the unit goes | `WorldState::fight`: each death in the order of UNITKILLED, cargo and stacks too. Other losses are no deaths there either: the routine has two callers, both in battles |
| onCityTaken | `0x53ddb1`, in the capture, once the owner has changed | `capture_city`; so for `civ.captureCity` and a bought revolt too, and not where the city falls |
| onCityProduction | `0x4c660f`, `0x4c66aa`, `0x4c6ee9`, `0x4c6f33` | `city_phase`, before the city chooses anew |
| onCityFounded | `0x4333e9`, the end of `0x432810` | `create_city`: villages, new tribes and scripts too |
| onCityDestroyed | `0x4348f8` | `destroy_surface_city`, while the city still stands; not for a civ that is wiped out |
| onBribeUnit | `0x4a8804` | `change_sides` |
| onSchism | `0x53b9af`, after NOSCHISM | `capital_phase_with_events` |
| onNegotiation | `0x450496`, `0x526b10` | `talk`, `open_window`, the talks a person is offered |

* A hook that gives nothing back to onSchism or onNegotiation says no; one that fails says yes (`0x100137ad`, `0x10013b22`).
* A script may do anything at a death: take the unit away itself, or put another into its slot, which then lives.
* The macro events of a capture and a battle run after the script here, before it in ToTPP. No scenario at hand has both.
* onCityFounded may give back a function for a founding that is called off. A person's city is founded here only once it has its name, so it is never called.
* **Caesar's** play reaches turn 44 and then the original's limit of 2,048 units; ToTPP has a higher one (4,096 in the installed `TOTPP.ini`). `civlua.createUnit` stops there without a failure.

Mutations: `lua-hooks`, `lua-deaths` in `docs/evidence/mutations`.

## Slice 3: what decides (2026-12-28)

**The order of the round.** In games with scripts, and only there, each civ's cities are worked at the start of its own turn (`scripts/round.rs`). The original does it in `0x4725c8`: ToTPP tells onTribeTurnBegin at `0x4725d8`, onCityProcessingComplete at `0x47273e` (and `0x47690b`, `0x564116`), onTribeTurnEnd at `0x474cdd` (*static*). What moves with it:

* the treasury, its limit and the upkeep of improvements, a civ at a time;
* the marks for one airlift a turn, and the notices of a person's cities, which come at the start of that person's turn;
* civ 0 comes first, before civ 1;
* the turn's number, onTurn and the macro events stay between the last civ and the first.

The round in which the scenario begins works no city (*policy*: as in games without scripts, where the first pass is at the round's end).

| Hook | Original | Here |
| --- | --- | --- |
| onCanBuild | the wrapper `0x100132ee`, its first argument the game's own answer (`0x10009455`) | one gate, `scripts_let_build`, for the list a person sees, an order, and both kinds of computer player. If the script fails the rules decide; in ToTPP it is a no |
| onInitiateCombat | start `0x100136d7`, the coroutine's turn `0x10013418`, a round `0x10011d03`, the end `0x10011f7b` | `scripts/fight.rs`. A battle ends after 10,000 rounds (*policy*) |
| onResolveCombat | the older way, asked before each round | the same place |
| onActivateUnit | `0x51b5e2` in a computer civ's loop, `0x4741eb` and others for a person | before the first order to another unit than the last. *Policy:* a person's unit too, until the clients can say which unit is picked |
| onGameEnds | `0x474137`, once an end is there; no answer is a no | 3 conquest, 4 defeat, 5 the date, 6 an event or a script. Called off, play goes on as after "keep playing". The person's defeat ends the game all the same (*policy*). A retirement is not asked about, a scenario's last turn neither (the engine only keeps the board of it) |

* **The rules change in play.** What a script sets in a unit type, a terrain or the cosmic values is told to the computer players before their next order.
* **What it costs.** A script can take its time over each of some two hundred items. All of a city's items are asked in one go and the answers kept until something happens; one who watches is shown the rules' own answers, as nobody orders there.
* **What it showed.** `builtin-1` in every seat, seed 1, 100 seconds on this machine: the American War to turn 79, Caesar to 51, Napoléon to 29, one failure in the three (Napoléon's turn 8, a tile of the second map).

Mutations: `lua-battles`, `lua-rounds`, `lua-decides`, `lua-ends` in `docs/evidence/mutations`.

## Slice 4, first part: cities, defenders, more unit types (2026-12-28)

What Warring States needs besides its second map.

| Hook | Original | Here |
| --- | --- | --- |
| onCalculateCityYield | `0x4c3355`, before the food routes and the factories: changes 1, 2 and 4 are added to food, shields and trade; `0x4c4903`, after waste and corruption: 3 and 5 | `scripted_yield`, in `city_output` and in the trade that routes go by. Nothing falls below 0 (*policy*). All five have to be numbers, or the call has failed |
| onChooseDefender | `0x54162e` where the battle follows, and `0x512258`, `0x512316`, `0x51a028`, `0x4eb606`, `0x4e3768` in the AI | `defender_against`, `attack_odds`, `fight`. An answer that is no unit is a failure, and the game chooses (`0x10012ccf`); so it does if the unit is not there (*policy*) |
| onCanFoundCity | `0x547991` and `0x4a327e`, after all the game's own tests, so it can only forbid; `0x54af1c` for a village that would join, in the place of the ground's worth of 12 | `found_city_problem`, `found_native_city`, `enter_hut` |
| onGetRushBuyCost | the price of the game goes in | `quote_hurry` |

* **Unit types beyond 127.** No wider word is needed. A city's item is one signed byte in ToTPP too: below -67 it is a unit type less 256 (`0x100037c3`), so -128 to -68 are the types 128 to 188, and 189 is ToTPP's limit. Read so in games with 4096 only. The original's AI (`original-units-1`) still chooses among the first 127.
* **Questions leave no trace.** What is asked for a person's eyes (the city window, a view) and what the game asks while it plays are kept, counted and given up apart, because a saved game is played again without the looks. A text told in such a question is dropped.
* **A script that counts how often it is asked** comes to another number at the replay. If the text of onSave is all that differs, the game is loaded and says so in a box; the rules, the world, the log and the draws have to be the same as before.

* **onCalculateCityYield is told, not asked.** ToTPP calls it when it counts a city anew, and Warring States uses it as a clock: it moves units there, takes supplies and asks about borders. So here too it is told at a count (`refresh_city_totals`) and at no other time; what it said stands until the next one, for looks and for trials in a copy of the world.

## Slice 4, second part: Warring States (2026-12-28)

* **All maps.** A new game of a scenario with scripts is played on all maps of the file (`ScenarioFiles::on_all_maps`), and Napoléon too names tiles of its second one. The original's AI knows the first map alone: with it in a seat the game keeps to that, and the note before the start says what this means.
* **Resources of its own** (custom resources, `0x100173d7`; the file `0x100175ab`): in a file of version 0x33 a map whose seed is negative has one byte more for each tile, after its trailer: 0 none, 1 or 2. That was the byte of the framing whose meaning was open (#331). Grassland has none. The engine uses them in games with scripts only (`resource_at`); `tile.terrain =` sets them and `map:copyDefaultResources` begins with the seed's pattern. The search for city sites of the original's AI still goes by the pattern.
* **`city:relocate`** (`0x10010a5b`): the record gets another place, the two tiles their marks, and nothing else changes.
* **Trade routes by script:** `addTradeRoute` (`0x1000adbf`) writes the next of the three places and pays nothing, `removeTradeRoute`, `popTradeRoute` and `route:remove` (`0x10010b83`) move the others up. No scenario at hand uses them.
* **Cities:** up to 1,024 in games with bit 4096 (`MaxCities` of ToTPP's own settings), 255 elsewhere. A unit's home is
  a word in memory, -1 for none, as ToTPP has it (*static*, `0x1000d5d0`, `0x1000d8c9`); it is read as a word only from
  files of version 0x33, and checkpoints and orders never held it. The checksum of a world mixes one byte as before, and
  the word for homes from 255 on. The civil war gives its results by the numbers of cities and units: the original's
  addresses of the cities from 480 on are those of its units.
* **Summer and winter ground** (`civ.ui.loadTerrain`): the client puts the two sheets on that map, from the pictures it has
  read with the scenario (bounds as for the boxes). Napoleon and Caesar change them with the season. Sheets that are not
  there or do not fit leave the ground as it is, with a line in the messages.
* **Sixteen grounds:** the rows of the special resources follow the grounds of their map, sixteen or eleven
  (`several_maps::resource_row`). They were read, and written for scripts, by eleven everywhere, so whales, wheat and iron
  gave what another row says. Compared with the yields stored in the files: Napoleon's 48 French cities and the American
  War's 21 British ones now agree in food, shields and trade, all of them; before, 18 and 4 agreed in food. Warring States:
  with what its script adds for buildings the food of 65 of the 66 cities of civs 2 to 7 agrees. Qin's agrees better
  under despotism than under the monarchy it has in the file, so its yields were probably stored before that change; its
  script also tops up cities that go hungry, which shows in those of the barbarians.
  Caesar: 27 of 57 agree in food; there cities on the same ground differ in the file itself, so its author has probably changed
  the rules since (a guess, as is that about Qin). By a correction of its
  own, 33554432 (`docs/totpp.md`), so saved games go on as they began.
* **Nuclear weapons** (`onUseNuclearWeapon`, *static*, `0x10012327`): asked once no SDI city has turned the missile back. A
  refused missile is spent, a refused Spy keeps the device and the mission ends as if declined (`0x100123bc`, `0x100123d1`).
* **Attacks per turn** (*static*, `0x100023fc`, `0x10002738`, `0x100027de`): the section `@ATTACKS` has a number for each
  type, ten to a line; past its end a type has none, without the section there is no limit. Counted before the original
  looks at what is left of the move, anew when the civ's turn begins. `attacksPerTurn` is nil without the section, and
  `attackSpent` is the unit's count. By
  correction 67108864, scripts or not.
* **The unit in hand:** the client tells the game of a person's unit as soon as it waits for its order
  (`Command::PickUnit`), once until another does or the next turn begins. `source` is true where the person clicked it or
  took it from a list. A unit that a script makes the active one is not told, which Napoléon's scripts rely on.
* **Pictures** (`civ.ui.loadImage`, `dialog:addImage`): the scripts and the game know only the name; the client shows it,
  above the text (*policy*: up to eight side by side, shrunk into the box). They are read once with the scenario: BMP
  and GIF files of its own folder whose name stands in one of its Lua files, no links, at most 200, 1,600 pixels a side
  and 8 million pixels together. What is not there or cannot be read is left out, with a line in the messages; ToTPP
  stops the script there. A text with a picture opens a box of its own beside its line in the list of events. A watched
  game shows none. `image:getPixel` gives 0.
* **Speed.** Warring States reads the place and the owner of each unit some 25 million times in three turns. The prelude keeps what the host has said until the world can have changed: a call begins or ends, or the script sets or does something. A turn takes about five seconds with `builtin-1` in every seat, a sixth of the time before.

* **What still fails in 61 turns**, watched, `builtin-1`, seed 1. Two are the scenario's own slips: at turn 40 it sets a ruler's name to `Wei` without quotes, which is nothing, and once it asks for a tile beyond the map's edge. The rest followed from the limit of 2,048 units, which 2,040 had all but reached after 47 turns.

* **4,096 units** in games with scripts (`WorldState::most_units`), as the installed `TOTPP.ini` has it; all other games keep 2,048. ToTPP writes its number over the original's and takes the same steps from it (*static*, `0x10002e13`): a civ's soldiers may be up to 100 fewer, and the last 8 slots are the person's. Looked at for a slot beyond 2,047: `Unit::carrier`, `Unit::stack_pos` and the original's links (16 bits, room to 32,767), the objects of the scripts (16 bits), orders and checkpoints (slots are written as numbers), and what the original's production counts by slot, which stopped at 2,048 and now goes to the end. No array is as long as the units. A stack of 2,048 is still taken for a ring by the original's repair of stacks.

## Slice 5: the person (2026-12-28)

* **Boxes with a choice are questions.** A hook that only tells something runs as a coroutine; where its box has options or boxes to tick it stops, and goes on with the answer (`Decision::Script`, `Command::AnswerScript`). *Policy:* the game goes on up to the end of the order or the step it is at, and only then the person is asked; in ToTPP it stands still inside the hook. So the turn's macro events come before the rest of an onTurn that asks. Nobody acts before the answer.
* Hooks whose answer the game waits for, boxes within a script's own coroutine or a function given to `string.gsub`, and games of computers get the first option and the boxes as they are.
* A box without a choice is told, as before. Several hooks that wait are asked in their order.
* **onKeyPress** gets the keys pressed on the map while the person may act, by ToTPP's numbers (letters and digits as ASCII, 161 to 169 the keypad, 176 to 187 F1 to F12, 192 to 199 the arrows, 208 Enter, 210 Escape, 211 Tab, 214 Backspace; 256 more with Shift, 512 with Ctrl). The game does with the key what it does otherwise, as there, but for the digits above the letters: those are the script's alone where one listens.
* `civ.getActiveUnit()` is the unit in hand, and one a script activates is taken in hand.
* **Played:** a seat without a will (`totui/examples/scripts_seat.rs`) in the American War, Caesar and Napoléon with `builtin-1`: the mercenaries of the one, all menus and help boxes of the other, saved games that come out the same. A look of the person takes 3 ms in Caesar and 22 in Napoléon.

* **onGetFormattedDate** writes the date in both clients.
* **Caesar's winter** seen in the browser: green in November (turn 7), snow in December (turn 8) with the legions' moves
  halved from 10 to 5, green again in April (turn 12).

## Slice 6: the speed of Warring States (2026-12-28)

Where a round of a person's game (civ 1) against `builtin-1` goes, seconds a round on the same machine:

| Part | Before | After |
| --- | --- | --- |
| the script's `onTurn` (its map of cultures) | 3.0 | 1.7 |
| `onCanBuild`, asked by the game for the computers' cities | 1.3 | 0.65 |
| `onCanBuild`, asked for the eyes, while the opponents play | 1.95 | 0.6 |
| all else (the computers, the other hooks) | 0.95 | 0.75 |
| **a round, with the looks at it** | **7.2** | **3.7** |
| the longest wait without a new picture | 3.3 | 1.7 |

What was done, all of it the host's own waste; the scenario's files are as they were:

* What is known already is found without a second call, a walk through all units leaves a list for the next, and what a
  thing is (`civ.isUnit`, `civ.getTribe`) is asked once.
* Painting a square, money, research and yields no longer make the script ask anew where each unit stands. They move
  nobody.
* Two objects are compared by Lua itself: there is one value for each object, so they are the same or they are not.
* The eyes ask for all their cities at once, so one walk through the units serves all. The game still asks city by city.
* A changed yield copied the whole rules, because they were held while they were written.

**The same games:** the order logs of 25 watched turns of Napoléon, the American War, Caesar, Hannibal and
Warring States have the same hash before and after; Warring States took 157 and 94 seconds for them. What is left of `onTurn` is the scenario's own arithmetic.

Since main sends the original's AI from map to map it plays there too. Ten watched turns from the first, on a machine that was
busy with other work: `original-units-1` 22 seconds, `builtin-1` 32, `builtin-2` 87. The original's AI took 62
seconds for 25 turns.

## Slice 7: Napoléon's seasons (2026-12-28)

* The author has the player save, run a program and load at each November and April: four files of Rules, summer and winter,
  and two more for the time when the French have lost a hundred units and march through zones of control no longer.
  **The game does it by itself now**, by the way that is there for the other scenarios (correction 8388608,
  `engine::file_sets`), so saved games of before go on in summer as they did.
* These scenarios have no file of events. The scripts say when: a part can have `told`, the words by which a text of theirs
  asks for it ("WINTER FILE CHANGES (use bat file ONE)"). The change comes when the player's next turn begins, as with an
  event; the scripts get the new Rules too. Words in a sound's name or in a script's trouble do not count.
* The files are known by their marks (`sets.rs`, `EXCHANGED`); with others the start box says that only the first is played.
* **Seen in the browser:** turn 4 (November 1805) has snow, the author's message and "The rules of the scenario change:
  Winter"; the road's three steps are two until turn 9 (April). A person's game saved in winter comes back the same.
* **Silent in Napoléon:** its scripts name eight sounds, and the author's archive (`Napoleon_v1.3.zip`) has `Winter.wav` alone.
  Missing are `FUNERAL`, `Gendarmes`, `IntroductorySong`, `Marseillaise 1`, `MilitaryFANFARE_1`, `RuleBritannia` and `Spring`
  (`.wav`); in the scenario's folder `Sound` they would be found. Caesar's five are all there.

## Slice 8: Napoléon played (2026-12-28)

**How:** France against `original-units-1`, seed 1, through the player's seat. One game with simple rules for two fronts, lost
with Paris in June 1807 (turn 22). One of 45 turns in which nothing was ordered and a copy of the script, kept outside the
repository, handed France the cities that the treaties ask for.

**Works together:** the opening texts, the boards of the keys 1, 4 and F3, `k` for guns and their shells, both seasons with
attrition, Murat, Villeneuve, Charles, the raids and landings, the plunder of Venezia, the allies' spring recruits, the peaces of
Pressburg and Tilsit with their indemnities and the cities given back, the fourth and fifth coalition, Portugal, Spain's change of
sides, Wellington, the end of L'Élan, and the defeat when Paris falls.

**What a player stumbled over, ours** (1 and 2 are mended by slice 9; notes for a player in `docs/play/napoleon/notes.md`):

1. **Nobody can cross between the maps.** The original keeps each type's transport masks in the file (640 bytes at 12, 80 types
   of four words: links built, build, use, own ability) and goes by those; we go by `@UNITS_ADVANCED`, where this scenario has only
   zeros. ToTPP adds a section `UNIT` near the end: its size, `UNIT`, a byte with the number of types, then the same four words for
   every type. In Napoléon the file lets exactly those cross whom the author names, all French ground units but the Gendarmes and
   the minor allies. So no recruit of theirs reached Europe, Corfu cannot be reached, nor København by land. Warring States has such
   masks too.
2. **The first city lost can cost the whole treasury** (2,215 francs for Firenze on turn 2). With the original's AI,
   `take_over_plans` marks every civ as counted in the first turn, the person too, whose pass only runs on a copy. So
   `own_counts` keeps the population that stands in the file, here 1 for France instead of 215, through the first round. The loot
   goes by it.
3. (mended by slice 10) **Austria moves before the player's first turn** and takes regiments. In the original the first round begins with the player's
   civ (`0x4745a5`, known since row 23b).

**And the author's own:** a unit of the player's that is on none of his lists, a captured Prussian gun for one, still in Berlin when
it is given back, stops the script for that turn (`events.lua:5982`). When an ally is lost, his city on the second map starves: its
fields become sea. The messages still ask to save and to run a program; the next one says that it is done.

**The player's seat** can press keys, pick units and cross now, knows the other maps, and is told when the rules change: in
Napoléon's winter a unit's movement is counted in 6 parts, not 12.

**A person's round** in Warring States, on a quiet machine: 2.5 seconds against `original-units-1`, 3.4 against `builtin-1`. In
Napoléon 0.7 and 2.1.

## Slice 9: as the file has it (correction 268435456, `engine::filed::AS_FILED`)

New games of scenario files alone, and only where one of the two makes a difference.

**Transport masks.** *Static*, `civ2.bak`: the loader `0x461033` reads the folder's Rules and puts the four words of each of the 80
types back from the file (`0x461401..0x461485`). Nothing in it writes the links `0x5f5380` or their number `0x5f5a94`, so the
links between maps are those of the Rules, as before. `TOTPP.dll` 0.18.4 writes its section `UNIT` at `0x1001e769`, if there are
more than 80 types (`0x1001e75c`): a byte with their number, the four words of each, and 48 more bytes for each type.

| File with several maps | Links that join its maps | Types otherwise in the file | Change |
| --- | --- | --- | --- |
| Midgard, its two saves; two saves of Fantasy | 6 | 0 of 80 | none |
| Warring States, its three saves | none | 59 of 189 | none, nobody crosses either way |
| Napoléon | 1 | 35 of 127 | 35 gain the use of its 17 passages, none loses |

These are all that are installed here; the League's scenarios with several maps that are not were not looked at.

**People.** The original counts a civ's cities in its strategy pass (`0x505df1`; the sum `0x507794..0x507908` is native and older
than this), the player's too at the start of the player's turn. Here that pass runs on a copy, so the number in the file held through the first round. Of 52
files looked at, 27 have another number than their cities for some civ that can be played, many of them 0: Fall of Rome, Hannibal,
Constantine, the Roman Civil Wars, the American War, Caesar, Korea, Warring States, Midgard. The loot (`0x53adc6`) goes by it. In Napoléon
Firenze now costs 39 francs on turn 2 instead of 2,215.

Recorded games: Hannibal by the program ends on the same board; the Fall of Rome by the program (`program-seed4021`) has to be
recorded anew, best after the first round begins with the player.

## Slice 10: the player begins (correction 536870912, `engine::first_round::PLAYER_BEGINS`)

**The original:** its round goes through the civs in order and passes over those before the one in `0x5d1570` (`0x4745a5`; *native
probe* up to the choice of the first civ, `tools/scenario_opening_check.py`, 1,200 cases). The loader puts the file's player there
(`0x461d6c`), choosing another civ for a scenario that one (*static*, `0x4fb596`), and after that civ's turn it is 0 again
(`0x474cde`). So the civs before the player, and the barbarians, have no turn at all in the first round.

**Here:** the same in new games of scenario files, in all modes: a person's, a program's seat, and a watched game, which begins with
the player whom the file names. Asked for only where a living civ would otherwise move before. Generated games and saved ones stay.
A civ that is passed over is not counted either, so whoever takes one of its cities in the first round loots by the number in the
file, as in the original.

**Once, and in order** (tested, `the_opening_comes_once_before_the_players_turn` in `lua-host`, for a player who is civ 1 and one who
is civ 2): SCENARIOLOADED, onScenarioLoaded, onTurn(1), the events of turn 1, then the player's own turn. The civs before have no
onTribeTurnBegin in that round, and nothing of the opening comes again in the next. That is the original's order as far as it has these:
the loader asks SCENARIOLOADED (*static*), the round its seven event routines before the first civ (*native probe*), and `TOTPP.dll`
0.18.4 calls onTurn at `0x47452a` (its `0x10011604`, *static*): behind the lapse of `@AND` and the DELAY queue, before TURN. Ours came
before the DELAY queue too, until slice 11. There is no autosave to come twice: ToTEngine has none.

**Not counted (read, not probed):** the number of people `0x5f6914` is written in a civ's own step (`0x505df1`, which `0x4725c8` alone
calls), when a city changes hands (`0x53b87a`), and when a game is made or loaded. A civ that is passed over has no step, so its
number stays the file's through the first round.

Found on the way and mended: what is said as the player's turn begins ("The rules of the scenario change: Winter") was shown only after the
next order.

**What changes, both corrections together** (`-a-` people or crossings, `-c-` who begins; old and new games with seed 1 and the
original's AI on the same build). A person's seat as the file's player, who only ends turns:

| Scenario | Civ | Asks | At the first turn | Five turns on |
| --- | --- | --- | --- | --- |
| Napoléon | 6 | a c | three regiments more | 693 gold, was 83 |
| Caesar | 6 | a c | two units and 200 gold more | 76 units and 5 cities, were 49 and 6 |
| American War | 6 | a c | two units more | 113 units, were 108 |
| Fall of Rome, West | 1 | a | the same | 8,521 gold, was 7,628 |
| Fall of Rome, East, Huns, Saxons, Vandals, Visigoths, Franks | 6, 2 to 7 | c, most a | the Saxons keep two units, the others the same | up to four units or a few gold |
| Hannibal | 6 | c | the same | the same |
| Warring States | 1 | a | the same | the same |
| Korea, Roman Civil Wars, 1200 BC, Constantine | 1 or 3 | none | the same | the same |

Watched for 20 turns, the games whose file names civ 1 (or Korea's, whose first living civ is its player) end the same city for city.
The others go another way: Napoléon's France has 33 cities instead of 40, Caesar 8 instead of 7, the Americans 36 instead of 28, Rome
against Hannibal 32 instead of 30. Midgard was not played: the original's AI wants all of its maps, which this comparison did not
open. Its file names civ 1, so nobody new begins there.

Not there yet: `civ.getOpenCity`, `civ.getCurrentTile` where no unit is in hand.

## Slice 11: onTurn after what was put off, and Napoléon played for a year and more

**The order of a round.** onTurn now comes where ToTPP has it: `@AND` lapses, the DELAY queue is counted and what is due happens, onTurn,
then TURN and the others. Tested in `the_opening_comes_once_before_the_players_turn`: in turn 2 the event put off, the script, the event
of the turn. Without scripts nothing is touched: all events of a round are still found before any is done.

It has **no correction number**, because no game known here can tell: of the scenarios with an `events.lua`, Napoléon, Caesar and Warring
States have no events file, that of the American War is empty, and the one of the Test of Time folder `Scifi` has no DELAY. Its 21
`@AND` events lapse before onTurn now instead of after it; that only counts if a script's onTurn sets off half of such an event, and
that script's makes units and sets off none. A game begun with somebody's own scenario that has both files and a DELAY would replay
otherwise.

**Napoléon** was played by a small program as France ([player's notes](../../play/napoleon/notes.md)): without orders Paris fell on turn 20; where
it only held the cities, on turns 30 and 33, and not by 46 in a third game. The seasons turned every November and April, and in three
games 48 recruits, guards and marshals came over from the second map.

Found on the way: the seat described the first map's terrain alone, so a program took the last squares of a track on the second map for
mountains. `terrain_of_maps` and `Seat.ground` have each map's own. The clients and the engine always had it right.

**A gun without movement fired without end.** Napoléon's script takes a move from the gun for each shell but never asks whether it has one:
the original lets go of a unit without movement (its unit loop `0x473127`, *native probe* `tools/ai_human_loop_check.py`), so it is never the active
one. Here a person could click such a gun and press `k` again and again, and a program likewise; one gun emptied Ulm in a day for 56 francs.
Now the clients send the key without a unit then, and the seat refuses `pick` and `key` (`HumanSession::may_be_in_hand`). The engine's commands
themselves take any unit as before, so saved games replay; no correction number.

## Slice 12: work on ToTPP's sixteen grounds

Found while playing Caesar: a Detachment could not make a Prepared Site, the only ground an onager shoots from. The author writes `Eee` in
the irrigation column of Grassland, and the engine knew the original's eleven names alone; it then took the order for watering and asked
for water. `TOTPP.dll` 0.18.4 has sixteen names (`0x10037450`: the eleven, then `Bbb`, `Ccc`, `Ddd`, `Eee`, `Fff`) and puts them into the
table that the loader of the Rules compares with (`0x1001d140`, *static*). So the five name the grounds 11 to 15, and those grounds have
rows of their own.

**Here**, with the correction 2147483648 (`terrain_work::ALL_GROUNDS`): on a map whose Rules have sixteen grounds all of them are worked on, by
their own columns, and the names are known, for people and for all computer players. A result that is a ground changes the land without
asking for water, as the original's rule for forests does (*native probe*, `tools/terrain_work_check.py`). It is asked for where the Rules have more
than eleven grounds: Caesar, Napoléon, Hannibal and Warring States among those looked at. Only Caesar (Grassland, all three columns) and the fourth
map of Warring States name one of the five; elsewhere it is the work on the further grounds that is new. Older games go on as they began.

Held against the original with ToTPP's own patch for more grounds (`tools/totpp_work_check.py`, *native probe*, 1,680 contexts over a drawn table of
sixteen grounds, `docs/evidence/totpp-work-vectors.txt`): every refusal, every number of turns and every tile is the same. One thing is left as it was:
where the column for transformation says "no", the original takes the order from Engineers and ends with ground 15, whatever that is;
here the land stays as it is. `NumberOfTerrainTypes` of twelve to fifteen counts as well (`Rules::grounds_in`).

Watched games before and after, one seed each, all civs by `original-units-1`, `builtin-1` or `builtin-2`: Hannibal over 60 turns goes step for
step as before, so do Constantine, Korea and 1200 BC over 40, and Caesar and Napoléon with the two built-in players. Only with
`original-units-1` two games go another way: Caesar (54,825 steps instead of 38,752 by turn 41) and Napoléon (over on turn 21 instead of 20).

[Caesar by hand](../../play/caesar/diary.md): six games, none won; 32 points at best, 50 needed. The diary says what stands between.

Not looked at: whether ToTPP's grounds 11 to 15 count in the computer's own choice of what to work on; ours reads their rows as it does the others.

Mutations: `all-grounds`, `all-grounds-game`, `lua-in-hand`, `lua-in-hand-engine`, `lua-turn`, `lua-cities`, `lua-asks`, `lua-speed`, `lua-eyes`, `lua-seasons`, `lua-seasons-told`, `as-filed`, `as-filed-file`, `as-filed-rules`, `first-round` in `docs/evidence/mutations`.
