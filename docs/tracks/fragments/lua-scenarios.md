# Scenarios with Lua scripts

ToTPP, the Test of Time Patch Project, is by **TheNamelessOne**; its Lua interface is described in `docs/refs/totpp-api-zerobrane.lua` (ProfGarfield). What is marked *TOTPP.dll* was read in the installed library (0.18.4, static): behaviour in our words, no code of theirs.

## Step 1: what the scripts use (2026-12-27)

Counted by `tools/lua_census.py` (text only, nothing run), all names in [`lua-usage.tsv`](../../lab/data/lua-usage.tsv). All 75 archives of the 54 Scenario League files were looked into, archives inside archives by name: **three have Lua**. The Korean War Redux has none (its rules need ToTPP, its events are an `Events.txt`), nor has any other.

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
| Memory | 512 MB |
| Another game at the replay | `math.random` (15 bits, as on Windows) and `os.time` from the game's seed; `pairs` and `next` in one order (truths, numbers, texts, objects), `table.sort` without its look at the clock, `tostring` of a table without its address; `__gc` and `__mode` refused |

**A script that fails** ends that call with a sentence to the player, once for each trouble, and is asked again the next time, as in ToTPP; it is left alone after it ran over or failed 50 times. *Policy.*

**Previews.** A copy of the world is told of nothing; a question asked of one leaves no draw and no change behind.

**Saved games.** The replay brings the scripts' state and the changed rules about again. The checkpoint of such a game has a line `scripts LENGTH MARK rules MARK` before its end: the text of onSave and the rules as they stand, and a load that comes to others is refused. The script files are in the identity of the resources. A game saved before has neither, asks for no 4096 and loads as it did (test with Warring States).

**Read in TOTPP.dll** (0.18.4, static): the fields of units (`0x1000d528`, `0x1000d834`), tiles (`0x1000c44c`, `0x1000c788`), cities (`0x1000ba32`, `0x1000bdc6`), tribes (`0x1000e1b1`, `0x1000e4bd`), `civ.game` (`0x1000f96d`) are the bytes of the original's records, with their signs: `tile.improvements` of a polluted road is -112, no order is -1. Functions call the original's: createUnit `0x56a1c0`, captureCity `0x53c765`, makeAggression `0x53ac50`, canEnter `0x57073a`, teleport `0x56c174` and `0x569afe`, giveTech `0x49dedf`. A box: `createDialog` `0x1000b137`, `addOption(text, number)`, `show()` gives the number.

**Not as in ToTPP, or not there yet:** `tribe.isHuman` cannot be set; `reputation`, `turnsSinceCapture` and `peaceTurns` are kept for the scripts alone and begin at 0; no custom resources, `relocate`, trade routes by script, attacks per turn, spaceships; sounds, films, music, images and the view do nothing.

Mutations: `lua-machine`, `lua-prelude`, `lua-objects`, `lua-scripts`, `lua-copies` in `docs/evidence/mutations`.
