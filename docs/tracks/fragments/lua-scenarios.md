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
* **Language:** `debug.getinfo(1).source` and `.currentline` (how each script finds its folder), `package.path`, `os.time`, `os.date`, `load` (saves), `print`, `io.lines` (the American War reads its `importedEvents.txt`), and once the wait `repeat until os.time() > t`. So the sandbox gives stand-ins of its own: `debug.getinfo` with these two fields and a made-up path, a clock that counts its calls, `io.lines` and reading only of text files inside the scenario's folder. `io.write` is never reached and is refused.
* **Modules:** `civlua` and `functions` are ToTPP's and in no scenario folder but one: written anew here. All others come with the scenarios.

### Order

ToTPP: onTurn; then for each civ onTribeTurnBegin, its cities, onCityProcessingComplete, its units, onTribeTurnEnd. The engine: each civ's units in turn, then all cities, then the turn's number and onTurn. Warring States gives and takes a civ's money, yields and supply between those hooks, so it needs the right order. The staged rounds of imports have a city pass at each civ's start already (`run_staged_city_pass`). **Proposal:** in games with scripts (correction 4096) and only there, a civ's cities are worked at the start of its turn, as in the original.

### Slices

1. **Host:** Lua 5.3 vendored, the sandbox with its limits, `require`, our `civlua` and `functions`, seeded draws, the objects to read; the hooks onLoad, onSave, onScenarioLoaded, onTurn; correction 4096, and the mark of the script files in the setup of a game. Test: the science fiction script, small scripts for each function.
2. **What happens:** onUnitKilled, onCityTaken, onCityProduction, onNegotiation, onSchism, onBribeUnit, onCityFounded; functions that change the world; texts. Then Caesar, Napoléon and the American War play with computers in all seats.
3. **What decides:** onCanBuild, onResolveCombat, the changing rules, onActivateUnit, the order of the round.
4. **Warring States:** yields, defender, combat by rounds, the tribe hooks, relocate, resources, item numbers above 127, both maps (needs `claude/row9-original-ai-clients`).
5. **The person:** onKeyPress, dialogs with choices as questions of the seat, both clients; images; the date.
6. **The rest** of the description.
