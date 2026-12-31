# Original feature coverage matrix

The closure record for the complete-client programs
[#21](https://github.com/diegoami/totengine/issues/21) (epic), desktop
[#94](https://github.com/diegoami/totengine/issues/94) and browser
[#125](https://github.com/diegoami/totengine/issues/125), as
[`docs/milestones.md`](../milestones.md) §3 and [`docs/plan.md`](../plan.md)
require. Tracking issue: [#559](https://github.com/diegoami/totengine/issues/559).
Design authority: [decision 0009](../decisions/0009-client-design-direction.md).

Snapshot: main `373bd94` (2026-12-02). Update a row in the same PR that
changes its status.

## How to read it

- **Status** describes what a player can do today, in both clients:
  - `done`: the original's route works through the engine in both clients;
  - `partial`: some of it works, and the issue says what is missing;
  - `missing`: not available;
  - `out-of-scope`: not planned, with a recorded reason.

  Both clients draw one shared `totui::client` surface, so a row's status
  holds for the browser and the desktop alike. A row that ever differs
  between them must say so.
- **Engine** names the module or the `engine::player::Order` /
  `engine::human` command that implements it. "—" means the engine has none.
- **Reference** is the original-game evidence: a
  [discovery](discovery.md) route (U01–U33), an `docs/evidence/` section or
  [original controls](original-controls.md).
- **Accepted** records owner acceptance on both clients: the release or
  issue that holds it, `open`, or "—" while the feature is missing.
- Every `missing` or `partial` row links an issue.

`tools/coverage_matrix_check.py` reads the installed `Menu.txt` behind
`CIVTOT_HOME` and fails when any original menu entry has no row here, when a
`Menu` row no longer exists in the install, or when a `missing`/`partial`
row has no issue. Keys are `SECTION/label` with the `&` accelerators and the
`|shortcut` removed. The install file itself is never committed.

## Core play loop

These rows decide whether a sustained standard game can be played the way
the original plays. They are the next client gate, ahead of the remaining
screens:

| Area | Rows | Issue |
| --- | --- | --- |
| Terrain improvement | Terrain work by the default computer players `builtin-1` (`original-units-1` works its land; `ORDERS/Automate Settler` done; road, irrigation, mine, fortress and pollution jobs done; their original overlay pictures, the fortress and airbase pictures, the river cells, river mouths and the coastline are drawn, the road connections by a presentation rule) | [#560](https://github.com/diegoami/totengine/issues/560) (closed; no open issue) |
| Standing orders | `ORDERS/Pillage` (done, partial: see its row); Fortify, Sleep, Disband and Set Home City in a city done | [#561](https://github.com/diegoami/totengine/issues/561) |
| Multi-turn movement | `ORDERS/Go To` works (native step, dispatch, arrival, the step finder `0x48e615` with its coarse-region fallback `0x48dd22` (the region maps are built on a walk's first need, `engine::region`), and G's city list `0x5493c7` with its pollution and Airport decoration on both clients); the original's map drag is bound on both clients, as Shift + drag and as its 400 ms hold (the list's "Pick on map" is an opt-in stand-in) | [#562](https://github.com/diegoami/totengine/issues/562), [#623](https://github.com/diegoami/totengine/issues/623) |
| Crossing water | Boarding, carrying, landfall and `ORDERS/Unload` work (native `0x54c69b`/`0x549b3d`); naval battles, cargo lost with its ship, Trireme loss and Marines attacking from ships work (`0x541425`); the headless experimental original AI ferries land units in generated games | [#563](https://github.com/diegoami/totengine/issues/563), [#114](https://github.com/diegoami/totengine/issues/114) |
| World topology | map wrap done, path preview included; AI routes across the seam remain | [#565](https://github.com/diegoami/totengine/issues/565) (closed; no open issue) |
| Ending a game | conquest, defeat, the date limit, retirement and the final score are done; the spaceship, scenario turn limits and objective scores, the videos and the hall of fame remain | [#97](https://github.com/diegoami/totengine/issues/97) |

## Menu entries (`Menu.txt`)

### Game

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `GAME/Game Options` | Ctrl+O | partial | client preference | U25; two of `@GAMEOPTIONS`'s eleven rows (mouse movement, Enter closes city) | open | [#610](https://github.com/diegoami/totengine/issues/610) |
| `GAME/Graphic Options` | Ctrl+P | missing | — | U25 | — | [#610](https://github.com/diegoami/totengine/issues/610) |
| `GAME/City Report Options` | Ctrl+E | missing | — | Menu only | — | [#610](https://github.com/diegoami/totengine/issues/610) |
| `GAME/Multiplayer Options` | Ctrl+Y | out-of-scope | — | [feasibility](../feasibility.md): DirectPlay multiplayer out of scope | — | |
| `GAME/Game Profile` | | missing | — | Menu only | — | [#610](https://github.com/diegoami/totengine/issues/610) |
| `GAME/Pick Music` | | missing | — | Menu only; no music playback | — | [#322](https://github.com/diegoami/totengine/issues/322) |
| `GAME/Save Game` | Ctrl+S | partial | `engine::human::checkpoint` | U18 | v0.12 | [#198](https://github.com/diegoami/totengine/issues/198) |
| `GAME/Load Game` | Ctrl+L | partial | `engine::human::checkpoint`; experimental SAV/SCN entry | U03, U18, U33 | v0.12 | [#198](https://github.com/diegoami/totengine/issues/198) |
| `GAME/Join Game` | Ctrl+J | out-of-scope | — | multiplayer | — | |
| `GAME/Set Password` | Ctrl+W | out-of-scope | — | multiplayer | — | |
| `GAME/Set EMAIL Address` | Ctrl+A | out-of-scope | — | play-by-email | — | |
| `GAME/Change Timer` | Ctrl+T | out-of-scope | — | multiplayer | — | |
| `GAME/Retire` | Ctrl+R | partial | `engine::victory`, client | Menu and key; asks first; final score | open | [#97](https://github.com/diegoami/totengine/issues/97) |
| `GAME/Quit` | Ctrl+Q | done | client | Menu only | open | |

Save writes an engine checkpoint, not an original `.SAV`; Load opens
checkpoints and, behind the experimental preflight, installed `.sav`/`.scn`
files.

### Kingdom

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `KINGDOM/Tax Rate` | Shift+T | done | `Order::SetRates` | U09, U32; evidence §Rates, revolution and government selection | open | [#196](https://github.com/diegoami/totengine/issues/196) |
| `KINGDOM/Find City` | Shift+C | done | client | static `0x40b9ee`; Game.txt `@FINDCITY` | open | [#610](https://github.com/diegoami/totengine/issues/610) |
| `KINGDOM/REVOLUTION` | Shift+R | done | `Order::Revolution`, `Order::SetGovernment` | U10, U31 | open | [#196](https://github.com/diegoami/totengine/issues/196) |

Find City: opens the original's list ("Where in the heck is . . .", button "Zoom To
City", Game.txt `@FINDCITY`) of the cities the viewer knows, by name, and centres the
map on the chosen one; presentation only. The original lists the same cities (`0x40b9ee`,
*static*): the player's own and those its civ knows (city byte `+0x0e`), all of them with the map
revealed. It writes a foreign owner's people in brackets behind the name (ours does not), and after
the choice it can open the player's own city (`0x40bd5b`, its condition not traced).
`Kingdom > Cities` still cycles city windows.

### View

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `VIEW/Move Pieces` | v | done | client | U30 | open | |
| `VIEW/View Pieces` | v | done | client | U30 | open | |
| `VIEW/Zoom In` | z | done | client | U30 | open | |
| `VIEW/Zoom Out` | x | done | client | U30 | open | |
| `VIEW/Max Zoom In` | Ctrl+Z | done | client | static `0x4bd62f..0x4bd703`; U30 | open | |
| `VIEW/Standard Zoom` | Shift+Z | done | client | static `0x4bd62f..0x4bd703` | open | |
| `VIEW/Medium Zoom Out` | Shift+X | done | client | static `0x4bd62f..0x4bd703`; U30 | open | |
| `VIEW/Max Zoom Out` | Ctrl+X | done | client | static `0x4bd62f..0x4bd703`; U30 | open | |
| `VIEW/Show Map Grid` | Ctrl+G | done | client | Menu only; U30 | open | |
| `VIEW/Arrange Windows` | | out-of-scope | — | single-surface clients have no movable windows | — | |
| `VIEW/Show Hidden Terrain` | t | done | client | static `0x4bd19b`; Game.txt `@HIDDENTERRAIN` | open | [#610](https://github.com/diegoami/totengine/issues/610) |
| `VIEW/Center View` | c | done | client | Menu only | open | |
| `VIEW/Map Layout` | | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `VIEW/City Layout` | | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |

Zoom (*static reading* of `civ2.bak`, not executed): the original keeps a level from -7 to 8
(`0x61fb38`); Z and X step by one (`0x4bd62f`, `0x4bd65d`), the presets write 8, 0, -3 and -7
(`0x4bd68b..0x4bd703`), and a length is drawn as `(8 + level) / 8` of its standard size
(`0x45ea20`; a tile is 64 x 32). The client has the same levels: 2, 1, 0.625 and 0.125 for the
presets. A small map leaves out what the original leaves out: coasts under level -4, irrigation,
mines and roads from -4 down, fortresses, airbases and pollution from -5 down, rivers at -7. Marks
and names shrink with the map; names under five pixels are left out (client policy). A round world
narrower than the map area is drawn once. *Needs a capture:* the original's exact name font at small
levels and where it puts a world smaller than its window. Show Map Grid draws each visible tile's
outline (a saved game option there, `0x60763a` bit `0x20`; here a session toggle, not in
checkpoints).

Show Hidden Terrain opens the original's box ("Close this box when finished viewing.", Game.txt
`@HIDDENTERRAIN`), small and in the map's lower right corner. While it is open the original's flag
`0x5d4900` (`0x4bd19b`, *static*) keeps rivers, irrigation, farmland, mines, roads, railroads,
huts, fortresses, airbases, transporters, cities, their names and units off the map; terrain, its
specials, pollution and the grid stay. The client does the same (it draws no huts, specials or
transporters at all). The corner is our reading of `@x=-4`, `@y=-4`; *needs a capture*.

### Orders

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `ORDERS/Build New City` | b | done | `Order::FoundNamedCity` | U16 | v0.12 | |
| `ORDERS/Build Road` | r | done | `Order::TerrainJob` (5) | evidence §Settlers and Engineers terrain work | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Build Irrigation` | i | done | `Order::TerrainJob` (6) | evidence §Settlers and Engineers terrain work | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Build Mines` | m | done | `Order::TerrainJob` (7) | evidence §Settlers and Engineers terrain work | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Transform to ...` | o | done | `Order::TerrainJob` (8) | evidence §Settlers and Engineers terrain work | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Build Airbase` | e | done | `Order::TerrainJob` (10) | evidence §Settlers and Engineers terrain work | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Build Teleporter` | q | missing | — | Menu only; multiple maps | — | [#331](https://github.com/diegoami/totengine/issues/331) |
| `ORDERS/Build Fortress` | f | done | `Order::TerrainJob` (4) | evidence §Settlers and Engineers terrain work | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Automate Settler` | k | done | `Order::Automate` (`0x549c81`; the person's unit loop `0x473127` with the unit AI, `engine::native_ai::automated`; "Auto" and `*` as the original shows them) | evidence §Automate Settler | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Clean Up Pollution` | p | done | `Order::TerrainJob` (9) | evidence §Settlers and Engineers terrain work | open | [#560](https://github.com/diegoami/totengine/issues/560) |
| `ORDERS/Pillage` | Shift+P | partial | `Order::Pillage` (`0x548c61`, worker `0x4a35da`, `engine::pillage`; the pick menu, the incident check `0x53aede` asked once, not twice; a civ not at war with the city's owner gets the treaty-break consequences `0x44af04` with their war and alliance cascades, without the original's messages; not ported: the other-map end of a transporter; the AI note `0x4796d0` is only reported (`Pillaged::ai_note`), not written; the unit AI's second pillage block `0x515cf5` is ported as a kernel (`ai_pillage_block_2`) and not wired into any AI; the AI's first, `0x50b3ca`, is ported with `BuiltInAi` near human cities) | evidence §Pillage | open | [#561](https://github.com/diegoami/totengine/issues/561) |
| `ORDERS/Unload` | u | done | `Order::Unload` (`0x549b3d`) | evidence §Sea transport | open | [#563](https://github.com/diegoami/totengine/issues/563) |
| `ORDERS/Go To` | g | partial | `Order::GoTo` (route: `engine::step_finder` with the fallback `engine::region`; G lists cities through `engine::goto_list`, native-checked, with the Settlers pollution count and the Airport marker (`goto_city_marks`); a long walk asks `@LONGMOVE`, "Continue moving unit?", `Command::LongMove`, native `0x550cbb`; the map drag is Shift + drag or a 400 ms hold, `Input::Drag`, `map_drag_press`) | evidence §Go To | open | [#562](https://github.com/diegoami/totengine/issues/562), [#623](https://github.com/diegoami/totengine/issues/623) |
| `ORDERS/Paradrop` | p | done | `Order::Paradrop` (`0x549316`, `0x4a9014`; a human drop onto a treaty city asks the incident check `0x53aede` (`engine::incident`, the senate's roll is engine policy), and taking it breaks the treaty; the built-in AI drops on empty visible enemy cities, engine policy after `0x5115e7`) | evidence §Airlift and Paradrop, §AI Paradrop, §Incident check | open | [#564](https://github.com/diegoami/totengine/issues/564) |
| `ORDERS/Airlift` | l | done | `Order::Airlift` (`0x54a474`, `0x4a8e2c`) | evidence §Airlift and Paradrop | open | [#564](https://github.com/diegoami/totengine/issues/564) |
| `ORDERS/Teleport` | | missing | — | U27 (Move To Another World) | — | [#331](https://github.com/diegoami/totengine/issues/331) |
| `ORDERS/Set Home City` | h | done | `Order::SetHomeCity` (outside a city: go home `0x4a3a6f`, the nearest refuge within fuel range) | evidence §Standing unit orders, §Go home | open | [#561](https://github.com/diegoami/totengine/issues/561) |
| `ORDERS/Fortify` | f | done | `Order::Fortify` | evidence §Standing unit orders | open | [#561](https://github.com/diegoami/totengine/issues/561) |
| `ORDERS/Sleep` | s | done | `Order::Sentry` | evidence §Standing unit orders | open | [#561](https://github.com/diegoami/totengine/issues/561) |
| `ORDERS/Disband` | Shift+D | done | `Order::Disband` | evidence §Standing unit orders | open | [#561](https://github.com/diegoami/totengine/issues/561) |
| `ORDERS/Activate Unit` | a | done | client selection | U30 | open | |
| `ORDERS/Wait` | w | done | `engine::human` wait | U30 | open | |
| `ORDERS/Skip Turn` | SPACE | done | `Order::SkipUnit` | U30 | v0.13 | |
| `ORDERS/End Player Turn` | Ctrl+N | done | `Order::EndTurn` | Menu only | v0.12 | |

F fortifies and S sleeps the active unit; for a Settlers-role unit F is
Build Fortress and P is Clean Up Pollution (see `original-controls.md`). R, I,
M, O and E start terrain jobs. L and a non-Settlers unit's P answer "That
original unit order is not implemented in this client yet."
(`crates/totui/src/client/mod.rs`).

### Advisors

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `ADVISORS/Chat with Kings` | Ctrl+C | missing | — | Menu only | — | [#200](https://github.com/diegoami/totengine/issues/200) |
| `ADVISORS/City Status` | F1 | done | `ReportFamily::CityStatus` | U05 | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `ADVISORS/Defense Minister` | F2 | partial | `ReportFamily::Defense` | U23 (with Casualties) | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `ADVISORS/Foreign Minister` | F3 | partial | `engine::human::diplomacy` | U11–U14, U26 | open | [#200](https://github.com/diegoami/totengine/issues/200) |
| `ADVISORS/Attitude Advisor` | F4 | done | `ReportFamily::Attitude` | U23 | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `ADVISORS/Trade Advisor` | F5 | done | `ReportFamily::Trade` | U23 | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `ADVISORS/Science Advisor` | F6 | done | `Order::SetResearch`, goal | U08, U17; evidence §Original research selection | open | [#196](https://github.com/diegoami/totengine/issues/196) |
| `ADVISORS/Casualty Timeline` | Ctrl-D | missing | — | U23 | — | [#202](https://github.com/diegoami/totengine/issues/202) |

F2 shows the unit table and, below it, the support lines (units homed or homeless, shields paid by the cities). A line below says the units lost in battle by type, which the engine counts as the original does; the Casualties are its second page (V), and the Ctrl-D timeline is missing (`docs/ui/reports-milestone.md`). F3 lists contacts and runs bounded peace
talks; the other negotiation branches, intelligence and emissary missions
remain.

### World

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `WORLD/Wonders of the World` | F7 | done | `ReportFamily::Wonders` | U23 | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `WORLD/Top 5 Cities` | F8 | done | `ReportFamily::RankedCities` | U23 | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `WORLD/Civilization Score` | F9 | done | `ReportFamily::Score` | U24 | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `WORLD/Demographics` | F11 | done | `ReportFamily::Demographics` | U23 | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `WORLD/Spaceships` | F12 | missing | — | U24 | — | [#97](https://github.com/diegoami/totengine/issues/97) |

### Cheat

Every entry needs a cheat contract (recorded in the order log so replays
disclose it); see [#568](https://github.com/diegoami/totengine/issues/568).

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `CHEAT/Toggle Cheat Mode` | Ctrl+K | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Create Unit` | Shift+F1 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Reveal Map` | Shift+F2 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Set Human Player` | Shift+F3 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Set Game Year` | Shift+F4 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Kill Civilization` | Shift+F5 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Technology Advance` | Shift+F6 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Edit Technologies` | Ctrl+Shift+F6 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Force Government` | Shift+F7 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Change Terrain At Cursor` | Shift+F8 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Destroy All Units At Cursor` | Ctrl+Shift+D | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Change Money` | Shift+F9 | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Edit Unit` | Ctrl+Shift+U | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Edit City` | Ctrl+Shift+C | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Edit King` | Ctrl+Shift+K | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CHEAT/Scenario Parameters` | Ctrl+Shift+P | missing | — | Menu only | — | [#208](https://github.com/diegoami/totengine/issues/208) |
| `CHEAT/Save As Scenario` | Ctrl+Shift+S | missing | — | Menu only | — | [#208](https://github.com/diegoami/totengine/issues/208) |

### Map

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `MAP/Toggle Cheat Mode` | Ctrl+K | missing | — | Menu only | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `MAP/Select Map` | Ctrl+Shift+1 | missing | — | U27 | — | [#331](https://github.com/diegoami/totengine/issues/331) |
| `MAP/Import Map` | Ctrl+Shift+2 | missing | — | Menu only | — | [#208](https://github.com/diegoami/totengine/issues/208) |
| `MAP/Export Map` | Ctrl+Shift+3 | missing | — | Menu only | — | [#208](https://github.com/diegoami/totengine/issues/208) |

### Civilopedia

| Key | Shortcut | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- | --- |
| `PEDIA/Civilization Advances` | | done | `client::pedia` | evidence §Civilopedia text structure | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `PEDIA/City Improvements` | | done | `client::pedia` | evidence §Civilopedia text structure | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `PEDIA/Wonders of the World` | | done | `client::pedia` | evidence §Civilopedia text structure | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `PEDIA/Military Units` | | done | `client::pedia` | evidence §Civilopedia text structure | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `PEDIA/Governments` | | done | `client::pedia` | evidence §Civilopedia text structure | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `PEDIA/Terrain Types` | | done | `client::pedia` | evidence §Civilopedia text structure | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `PEDIA/Game Concepts` | | done | `client::pedia` | evidence §Civilopedia text structure | open | [#202](https://github.com/diegoami/totengine/issues/202) |
| `PEDIA/About Test of Time` | | missing | — | Menu only | — | [#202](https://github.com/diegoami/totengine/issues/202) |

## Beyond the menus

These families have no `Menu.txt` entry; the check does not enforce them,
so keep them current by hand.

### City window

| Key | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- |
| `CITY/Open from map` | done | client | U05, U06 | open | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CITY/Worked tiles and specialists` | done | `Order::ToggleWorker`, `Order::CycleSpecialist` | U19; 1,548 native vectors | v0.13 | |
| `CITY/Change production` | done | `Order::QuotedProduction` | U07, U22 | v0.14 | |
| `CITY/Buy` | done | `Order::BuyProduction` | U20 | v0.14 | |
| `CITY/Sell improvement` | done | `Order::SellImprovement` | U21 | v0.14 | |
| `CITY/Info Support Improvements Happy panes` | done | `engine::city_info` | U21 | v0.15 | |
| `CITY/Yield and improvement icons` | done | client | original-frame.md §City window | — | [#568](https://github.com/diegoami/totengine/issues/568) |
| `CITY/Activate or disband unit from Support` | done | `Order::Disband` and unit activation; a row's `Unit…` popup in the Support list and the units present (ours: the native Support-list popup `@CHILDCLICK` offers map and go-home choices, the unit popup `0x4e5643` activates and disbands) | U21 limit; original-frame.md §City window | — | [#561](https://github.com/diegoami/totengine/issues/561) |
| `CITY/Rename city` | done | `Order::RenameCity` | client; engine `rename_city_is_validated_replayed_and_seen_by_others` | open | [#610](https://github.com/diegoami/totengine/issues/610) |

### Map and units

| Key | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- |
| `MAP-SCREEN/Top band frame` | done | client | U04; original-frame.md | open | [#568](https://github.com/diegoami/totengine/issues/568) |
| `MAP-SCREEN/Move and attack` | done | `Order::Move`; naval battles, stack kill and every strength modifier of the battle routine (`0x541425`, #815); a human's attack on a civ under treaty and capture of its city ask the incident check `0x53aede` (masks `0xD`/`0xE`, `engine::treatymove`, `Order::MoveSure`/`OccupySure`), an alliance is refused, an attack ends the treaties (MAKEAGGRESSION); AI attacks keep ignoring treaties (engine policy); a land unit's step onto an ally's city is the original's rest (`allied_rest`); aircraft and ships never rested natively; MAKEAGGRESSION breaking a peace or cease-fire with a human party runs the treaty-break consequences `0x44af04` and their cascades, without the original's messages | U30; evidence §T1-6 combat, §Unit losses | v0.12 | |
| `MAP-SCREEN/Capture city` | partial | `Order::OccupyCity` | evidence §Military capture subkernels | v0.12 | [#113](https://github.com/diegoami/totengine/issues/113) |
| `MAP-SCREEN/Stack activation chooser` | done | client selection | U30 | open | |
| `MAP-SCREEN/Mouse movement preference` | done | client preference | U25; Game Options | open | [#610](https://github.com/diegoami/totengine/issues/610) |
| `MAP-SCREEN/Edge and drag scrolling` | missing | — | discovery §Known gaps | — | [#610](https://github.com/diegoami/totengine/issues/610) |

### Mechanics without a menu entry

| Key | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- |
| `MECH/Map wrap east-west` | done | `WorldState::adjacent`/`wrap_x` (`0x566ae2`); clients draw seam copies | evidence §East-west map wrap | open | [#565](https://github.com/diegoami/totengine/issues/565) |
| `MECH/Step costs and zones of control` | done | `WorldState::step_unit` (road, railroad and river discounts, the partial-move roll, the refusal between two zones of control: `0x54c69b`); both clients show the `@ZOC` box; three refusals only a computer civ's unit meets are not modelled | evidence §What an ordinary step costs | — | [#803](https://github.com/diegoami/totengine/issues/803) |
| `MECH/Sea cargo` | partial | `engine::transport` (boarding, carrying, landfall: `0x54c69b`); `engine::losses` (cargo lost with its ship, Trireme loss) | evidence §Sea transport, §Unit losses | open | [#563](https://github.com/diegoami/totengine/issues/563) |
| `MECH/Air fuel and range` | partial | `engine::air` (one-point steps, turns aloft, refuelling, crashes, `FIGHTER`/`OCCUPY`, missiles, Carriers: `0x54c69b`); helicopter attrition in `engine::upkeep` (`0x471cdf`); helicopter capture in `engine::capture` and the missile strike in `engine::air` (`0x54e6e8`); airlift and paradrop in `engine::airdrop` (`0x54a474`, `0x549316`); fuel on the unit panel in `chrome` (`0x533329`); the Go To fuel budget missing | evidence §Air units, §Turn-start unit upkeep, §Taking an undefended city, §Airlift and Paradrop, §Unit panel fuel | open | [#564](https://github.com/diegoami/totengine/issues/564) |
| `MECH/Unit healing` | done | `engine::upkeep` (turn-start pass `0x471cdf`: fortress, nearest city, Barracks/Airport/Port Facility, airbases, sentries waking); resting in an allied city (`0x54d1ca`) missing | evidence §Turn-start unit upkeep | — | [#564](https://github.com/diegoami/totengine/issues/564) |
| `MECH/Caravan routes and wonder help` | partial | `engine::caravan` (the arrival menu `0x54bf25`, also at a Go To's destination, Help build wonder; the menu-less route at a foreign city on a step or a Go To), `engine::trade_route` (Establish trade route `0x4338a8`: the bonus and the slots), `engine::supply_demand` (the supply/demand refresh `0x430232`; the city window's Info pane lines `Supplies:` / `Demands:` `0x4e5d1e` for an owner who knows Trade, a carried commodity in parentheses; below them the pane's trade-route rows `0x4e628c`, `HumanView::city_routes`) on both clients; `engine::trade_routes` (recurring income) | evidence §Caravan arrival, §Establish trade route, §Supply and demand, §Recurring trade-route arrows | — | [#566](https://github.com/diegoami/totengine/issues/566) |
| `MECH/Diplomat and spy missions` | partial | `engine::diplomat` (the Spy Options menu `0x4a53ab`, the computer's choice, Establish Embassy, Investigate City, Steal Technology `0x4a5f29`, Industrial Sabotage `0x4a67b2`, Poison Water `0x4a7053`, Plant Nuclear `0x4a7247` with the blast `0x540a13`/`0x570b62` (`engine::nuclear`) and Incite a Revolt `0x4a7596` (price menu, transfer `0x4a4e19`; capture dispatcher `0x53c765` engine policy) with the Spy escape `0x4a46c6`) on both clients; the incident `0x4a411a` after a lost thief, (the technology list `0x53b26b`, `engine::steal::steal_list`, and the improvement list `0x4a69b4`, `engine::sabotage::sabotage_list`, are ported for the human Spy), the missile's nuclear path and the tile routine `0x4a88c9` not ported | evidence §Diplomat missions, §Steal Technology, §Industrial Sabotage, §Sabotage improvement list, §Poison Water Supply, §Incite a Revolt, §Nuclear detonation, §Plant Nuclear Device, §Capital relocation, §Technology pick | — | [#566](https://github.com/diegoami/totengine/issues/566) |
| `MECH/Pollution and global warming` | partial | generation, meltdown, warming and clean-up run in the engine (`engine::pollution`), native-checked; both clients log every notice and open one Newspaper box a turn (`client::news`); the original's boxes for each notice, its view moves and the option that silences `POLLUTION` are not there; owner acceptance open | evidence §Pollution and global warming | — | [#23](https://github.com/diegoami/totengine/issues/23) |
| `MECH/Barbarians` | partial | `engine::barbarians` | evidence §Round-end barbarian arrival phase | — | [#23](https://github.com/diegoami/totengine/issues/23) |
| `MECH/Treaties and AI diplomacy` | partial | `engine::human::diplomacy` | U26 | open | [#96](https://github.com/diegoami/totengine/issues/96) |

### Game flow, setup and presentation

| Key | Status | Engine | Reference | Accepted | Issue |
| --- | --- | --- | --- | --- | --- |
| `FLOW/New game wizard` | partial | `engine::newgame`, `engine::tribes`, `client/setup.rs` | U15, `docs/tracks/fragments/L.md` | v0.30 | [#567](https://github.com/diegoami/totengine/issues/567) |
| `FLOW/Required research and government choices` | done | `engine::human` decisions | U17, U31 | open | [#196](https://github.com/diegoami/totengine/issues/196) |
| `FLOW/Scenario event text and dialogs` | partial | `engine::events` | U28 | — | [#350](https://github.com/diegoami/totengine/issues/350) |
| `FLOW/Victory, defeat and score` | partial | `engine::victory` | U24 | — | [#97](https://github.com/diegoami/totengine/issues/97) |
| `FLOW/Sound effects` | missing | — | install `Sound/` | — | [#322](https://github.com/diegoami/totengine/issues/322) |
| `FLOW/Hotseat play` | missing | — | U01 limit | — | [#610](https://github.com/diegoami/totengine/issues/610) |
