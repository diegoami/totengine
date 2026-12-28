# Plan: several maps in play (Midgard)

**A plan only; whether and when is the owner's decision** (`docs/codex-goal.md`, last row of the table). Asked for by the orchestrator, 2026-12-27. Sizes are counts in this tree (`crates/engine/src`, tests left out), not days.

## What is lost today

The engine loads the first map and plays that alone, for every policy.

| Scenario | Maps | On the first map | On the others |
| --- | --- | --- | --- |
| Midgard | 4 | civs 1, 2 and 6 with a city each, 51 of 70 units | civs 3, 4, 5 and 7 with all their cities (4 of 8) |

**The target is Midgard** (orchestrator, 2026-12-27, after the probe below). There four of seven civs are out of reach today.

## The probe: what the maps are (static, read from the files)

**Midgard**, 122 x 163: the surface, the sea, the underground and the sky. 8 cities on all four (4, 1, 2, 1) and 70 units. 12 transporters. 6 map links, all from the surface: four to the underground, one to the sea, one to the sky. Of 80 unit types 75 are barred from some map, 50 may use a transporter, 42 cross by themselves. 20 of its 151 events name a map (14 the first, 3 the second, 2 the third, 1 the fourth). No Lua. It is the scenario the native rules were made for.

**Warring States is no case for this plan**, though it was the first choice here before. 224 x 250, twice the same coasts:

* The first map is the board, not decoration: armies, towns, tribes and domains stand there as units, and **each of its 120 cities has a stand-in unit on it**, at the same x, y and of the same civ (120 of 120).
* The second is a register. Its terrain types say whose territory a tile is, and the 120 cities lie there with one guard each.
* **Nothing native joins the two**: no transporter, none of 189 unit types may use one or crosses by itself, the three links join the maps 1-2, 3-4 and 1-3 and never the first, and there is no `Events.txt`.
* **Its Lua does**, about 5,500 lines on ToTPP's interface with 20 event hooks: a city's new unit is teleported to the board; when a stand-in falls the city behind it changes hands; borders, supply, culture, wealth, yields, combat rounds, the choice of a defender and what may be built are Lua too.

With the slices below its cities would build units that never reach the war, and no army could take a city. It needs a Lua machine first; whether to build one is the owner's question.

## What is there already

Ported with native vectors, called by nothing: who may cross and where (`map_transit.rs`, `map_choice.rs`), the transporters (`map_transporter.rs`), the crossing itself (`map_crossing.rs`, 2,000 contexts), which map a turn shows (`map_select.rs`). The save reader reads every map and the links. The harnesses of the probes write a map number into every record, so the original can be asked about any map.

## What it takes

| Slice | What | Size | Risk |
| --- | --- | --- | --- |
| 1. The world | `Unit` gets its map; `WorldState::map` becomes one of up to four. About 1,140 uses of the map in 96 files, 200 of a city's `map_id`. The original has a "current map" (`0x6762f8`), set by whoever begins a unit's or a city's work; the way chosen here is below | the largest | a forgotten use reads the wrong map and says nothing. Everything with one map must stay as it is to the last byte: goldens, saves, logs |
| 2. Rules by map | terrain rows, impassable terrain, sight, adjacency, city radius, zones of control, `unit_at` and `city_at` must ask for the map too | middle | two units on the same x, y of two maps are no stack |
| 3. Crossing | wire the four ported modules into orders, Go To, ships with cargo, transporters; a new order for a person | middle | the unknowns are in the callers |
| 4. Round and events | growth, production, supply, happiness, trade between maps, pollution by map; events with a map number (`MOVEUNIT`, `CREATEUNIT`, `CHANGETERRAIN`) | middle | trade and distance across maps need probes |
| 5. The clients | a switch between maps, one picture and one overview each, what is known by map; the watching mode's camera | middle | - |
| 6. The original's AI | its unit loop walks all units and makes each one's map current; the notes carry a map; the tables of landmasses exist once for each map. The blocks `0x516a6e..0x517000` are ported and unreachable with one map. Production and the strategy pass count by map | large | probes as for one map, with whole visits on Midgard as the test |
| 7. Save format | a checkpoint replays inputs and needs no new format. The world's sum has to take in the other maps in such games only | small | - |

Slices 1 to 3 already make Midgard playable against `builtin-1`, once that knows how to cross; 6 is what the original's AI needs. For comparison: slice 6 is about the work of rows 9 and E4 together, less what is ported; slice 1 touches more files than any change so far, and no other stream should work in the engine while it is made.

## The way into slice 1: one tall world, no current map

Counted without tests: 226 loops over units and 183 over cities, 380 comparisons of x and y, 779 uses of the map's tiles in 139 files. A "current map" would have to be set right before each of them. Instead:

* **A place says its map by itself**: y is `1024 * map + y`. On the first map nothing changes.
* **The tiles of all maps lie one after another** in the arrays `MapState` has. `stored_index(x, y)`, which nearly every use goes through (two make the index by hand: `pollution.rs`, `connections.rs`), takes the map from y. The rows between two maps do not exist, so no neighbour, city radius or path leaves its map by accident.
* Units on the same x, y of two maps are no stack, and stand more than 700 rows apart for every distance, without a line of code.
* **The landmasses fit already**: the original numbers them 64 to a map (Midgard 1-63, 64-127, 129-191, 193-255; Warring States likewise) in one table of 256 (static, from the files).
* Loops over a civ's units and cities see all maps, as support, upkeep and counts need it.
* Records, saves and views give x, y and the map apart: the split is at reading and showing.

**To be looked at one by one**: 17 loops over all tiles (first map or all?), 145 uses of `map_id` (most say "the first map only"), what takes a distance between a unit and a city for "near enough" without a limit (the nearest city of another map is far, but it is there), and `terrain == 10` for the sea, which slice 2 needs by map.

**The test for a forgotten use**: Midgard with its other maps against the same game with the same units on the first map alone, order by order; and each unit and city asked for on its own map and on the three others.

**Agreed with the orchestrator (2026-12-27):** the split into x, y and map in exactly one place each for reading, writing, views and the order log, and every y that a client, an agent or a save sees is the plain one; every product of a y and every height used as a bound is looked at; correction bit 256 asks for the other maps, only where somebody lives there and only after slice 3; Midgard without the bit stays today's game to the byte, as a test.

## Slice 1a: the world with all its maps (2026-12-27)

`several_maps.rs` holds the places, the bounds and the other maps. `boot` keeps what the file has on them aside; `Game::correct` with bit 256 brings it in, once, before anything has happened, and only where somebody lives there. **Nobody is offered the bit**: neither `useful_corrections` nor a client knows it.

* `tile_index`, `block_index` and `own_row` are the one place for a map's bounds: the site map, the look-about, the road search, the city radius, the regions of long walks, the poles' rules of ships and barbarians and the latitude of goods use them, and `stored_index` its own.
* Midgard with the bit: 70 units and 8 cities on their own four maps, seven civs alive instead of three; the file's five empty records stay off the board.
* `each_map_is_what_it_is_alone` asks every tile, unit, city and region of the four maps and compares with a world that has that map alone. It found the city radius, which knew the first map only.
* **One map stays what it was** (engine run): whole order logs, with the world's sum after each round, equal to main `a14130c8` in the games listed below. Midgard and Warring States without the bit are among them.
* A sum of a world with one map is unchanged; no format changes.

| Game | Line-up | Seed | Turns | Lines | Hash, both |
| --- | --- | --- | --- | --- | --- |
| AE-3500B.scn | `builtin-1` | 1 | 2 to 202 | 62,215 | `af52066c65368e21` |
| Const.scn | `builtin-1` | 1 | 4 to 104 | 74,503 | `2a849ce2f768fb42` |
| Const.scn | `original-units-1` | 1 | 4 to 104 | 64,519 | `450526b245176058` |
| Hannibal.scn | `builtin-1` | 1 | 1 to 101 | 48,473 | `db3e847f596c9c87` |
| Hannibal.scn | `original-units-1` | 1 | 1 to 101 | 46,812 | `ae97c633eaf6c758` |
| Midgard.SCN | `builtin-1` | 1 | 1 to 101 | 9,844 | `890ce7ff4c169545` |
| ROMFALL.scn | `original-units-1` | 16 | 0 to 111 | 68,855 | `48cee3695705ddd7` |
| ROMFALL_ERE.scn | `original-units-1` | 1 | 0 to 60 | 33,288 | `05d177129910408f` |
| ROMFALL_FRA.scn | `original-units-1` | 3 | 0 to 60 | 33,800 | `809f27623ee3cb16` |
| ROMFALL_HUN.scn | `original-units-1` | 2 | 0 to 60 | 33,545 | `a24783c769c9ccf2` |
| ROMFALL_SAX.scn | `builtin-1` | 2 | 0 to 60 | 34,568 | `204b897869440cf3` |
| ROMFALL_VAN.scn | `builtin-1` | 1 | 0 to 60 | 34,568 | `e8495f149e96a806` |
| ROMFALL_VIS.scn | `builtin-1` | 3 | 0 to 60 | 35,337 | `4042cdb932571651` |
| ROMFALL_WRE.scn | `builtin-1,1=original-units-1` | 1 | 0 to 60 | 33,801 | `d57afc0b56d59f06` |
| RomCivWars.SCN | `builtin-1` | 1 | 1 to 61 | 58,120 | `7dc3e161fbc5469c` |
| RomCivWars.SCN | `original-units-1` | 1 | 1 to 164 | 151,049 | `b20facc804e6362d` |
| Warring States.scn | `builtin-1` | 1 | 1 to 41 | 13,319 | `f44e067b03e83473` |
| ae-1200b.scn | `original-units-1` | 1 | 1 to 150 | 79,654 | `ae4f6b838d1e7b0c` |
| generated 5 | `builtin-1` | 5 | 1 to 202 | 11,321 | `49406b0a660b042f` |
| generated 6 | `builtin-1` | 6 | 1 to 202 | 11,635 | `d276a1bc011974a8` |
| generated 7 | `original-units-1` | 7 | 1 to 202 | 10,867 | `6a5b78772bdc3e27` |

## Slice 1b: log, checkpoint, views (2026-12-27)

* **One word for the map**: a place on another map is written plain, with `@map` after its y (`move 3 12 30 @2 = ...`, `goto 3 77 12 30 @2`), by `take_map` and `with_map`, and read by `without_map_word` and `put_map`, for order logs and checkpoints alike. On the first map there is no word, so older texts and every game with one map are what they were. A game that is played on the first map alone refuses the word with a sentence (`NO_SUCH_MAP`).
* **`Observation::on_map`** cuts what a civ sees down to one map with plain places: the observation of a world with that map alone, for each of the eight seats and four maps. Clients and agents are to go through it (slice 5). Inside the engine, players and session keep the map in y.
* What a person knows of the tiles grows with the world when the maps come in.
* `examples/checkpoint_bytes.rs`: three games with a person (generated and Fall of Rome against the original's AI, Midgard against `builtin-1`), saved inside a round and after it by this build and by main `a14130c8`: **all six files and three order logs the same bytes, each build loads the other's** (engine run). With bit 256 Midgard's seven civs play 40 rounds, are saved and loaded.

## Slice 2: terrain rules, resources and villages by map (2026-12-27)

**Static** (the original's program): changing the map (`0x56e2c3`) copies that map's 33 terrain rows of 24 bytes from `0x66f8b0 + 792 * map` into the one table its rules read (`0x5d11e8`: movement, defence, yields, works) and takes that map's seed from `0x670518 + 36 * map`. The closed terrains it asks by map directly (`0x5706e4`; native before, `tools/` of the site helpers). From the files: each map's block ends with its own seed (Midgard 44, 28, 60, 38). No new native probe was made: the kernels are the ported ones, asked with another map's rows and seed.

* In a game on all maps `@TERRAIN1` to `@TERRAIN3` follow in `@TERRAIN`, 64 rows to a map (`add_ground`), and a tile's row is `MapState::ground`. Read by: city yields, step and route costs, defence, closed terrain, works and transformations, pollution and nuclear fallout, partisans, paradrops, barbarians, villages, the road search.
* Resources and villages go by the map's own seed and its plain rows.
* `each_map_is_what_it_is_alone` compares all of it with the world that has that map, its terrain and its seed alone: every tile's cost, defence, resource and village, every unit's steps, every city's output. Midgard closes terrain 6 on its second map and 0 on its third.
* A map without a table of its own gets the first one's (policy; the original looks in the game's own `Rules.txt`, `0x486659`). Both installed scenarios with several maps bring all four.

**Still open:** the original's AI keeps its terrain bytes and seed for one map (`native_ai/frame.rs`, `run.rs`, `ai_ferry/settler.rs`: slice 6); `builtin-1` likewise (`ai.rs`, `ai/strategy.rs`: with slice 3); the clients' names, costs and pictures of terrain by map (slice 5); the 145 uses of `map_id` once more with slice 3; notices and event texts that name a place.

## Slice 3a: a person's unit crosses (2026-12-27)

`crossing.rs` asks the four ported kernels with the engine's world, for the command `Cross { unit, map }` (`cross 5 77 2` in a checkpoint, `cross 5 2` in the log); `HumanSession::ways_across` tells a client which maps are open. Nobody is offered it yet.

* **Native** (the kernels, 2,000 contexts each, ported before): who may use a transporter or cross by itself, which maps are open, who is let in there, what happens to cargo and stacks. **Static** (`0x549ce7`): a transporter on the tile comes before the unit's own ability, and in a city neither does.
* The move itself is done with the engine's own `sail` and `place_at_head`. `the_crossing_does_what_the_kernel_does` compares place, order, orders and ship of everybody on the tile with the kernel's result: 4,529 crossings by all types of Midgard over all its links, 72 passengers, all equal.
* The file's transporters work from both ends, 11 of 12: that at (60, 38) has no mark on either map, and the original asks for the mark.
* It costs no movement and x and y stay. **Policy:** a unit without movement left does not cross; a refusal changes nothing (the original takes the unit's Go To).
* Only a game on all maps writes the word; the log and the checkpoint of another refuse it with `NO_SUCH_MAP`.
* **On a second map now tested by themselves:** the road search (about 2,800 pairs on four maps, none leading to another map) and barbarians (46, 204 steps), each against the world with that map alone.

**Not here:** crossing from a city by its Transporter improvement (`0x549eeb`), building a transporter (`0x549` onward, `BUILDTRANSPORTER`), Go To across maps, `builtin-1` and the original's AI. **For the start of a game (slice 5):** a person can only take a civ that lives on the first map (three of seven in Midgard), because the seat is chosen before the other maps come in.

> `crossing.json`: `crates/engine/src/crossing.rs`, filter `cross`; needs the installation (Midgard).

## Slice 4: the round and the events by map (2026-12-27)

What the original does was read in its program (**static**) by every place where it looks at a city's or unit's map word (`0x5fd154`, `0x607c5c`); the kernels are the ones ported before.

| What | The original | Address |
| --- | --- | --- |
| Capital's distance (corruption, waste) | by the coordinates alone, any map | `0x4c1530` (native before) |
| A caravan's miles | likewise; neither city is asked for its map | `0x4338a8..0x433dfb` |
| Nearest city, healing, escape of units, the new Palace, a civil war | the own (current) map only | `0x435e6c`, `0x53b721`, `0x53baee`, `0x53ccd4` |
| Distance of a unit from its home when shields are short | a unit on another map is passed over | `0x4c2019` |
| Airlift | the own map | `0x54a700` |
| Barbarian raids from the land | the **first** map's cities only | `0x46ebf3`, `0x46ecc4` |
| Pollution, solar plants, warming | counted by map; each map warms by itself | `0x46fa3e`, `0x46fb49` |
| `CREATEUNIT` | each place may name a map | Macro.txt, `0x4d2102` |
| `CHANGETERRAIN`, `MOVEUNIT` | `Map=`; afterwards the cities of that map claim their tiles | `0x4d2dc5`, `0x4d2830` |
| `UNITKILLED` | `Map=` that map alone; without it every battle | `0x4d3353` |
| Byte `+0x0b` at a crossing | cleared for all who cross, then the owner of the ground there notices | `0x571fa0`, native |

* Tests put cities, units, pollution, a siege, a civil war, paratroopers and marches on each of the four maps and compare with the world that has that map alone. They found the new Palace after a civil war, which was looked for on the first map.
* **Today's games of Midgard take `CREATEUNIT`'s places all on the first map**: 86 of its 238 places name another. Games on the first map alone keep doing so, or older ones would not replay.
* The reader keeps those maps now. The fingerprint of the events in a checkpoint leaves them out, so that older games of Midgard load; `checkpoint_bytes.rs` plays with the scenarios' events since.
* **Policy:** the counters of the other maps are taken from the file as they stand.

**Still open:** the original's AI and `builtin-1` on other maps; crossing from a city, building a transporter, Go To across maps; the event action `TRANSPORT`; the clients (slice 5), with notices and event texts that name a place.

> `several-maps-pollution.json` (`pollution.rs`), `-events` (`events.rs`), `-effects` (`effects.rs`), `-war` (`civil_war.rs`), `-yields` (`yields.rs`), `-trade` (`trade_route.rs`), `-capital` (`capital.rs`), `-nearest` (`huts.rs`), `-raids` (`barbarians.rs`), `-airlift` (`airdrop.rs`): all in `crates/engine/src`, filter `several_maps`; they need the installation (Midgard).

## Slice 5a: the engine's part for the clients (2026-12-27)

* **The word `all-maps`** ends the setup line (`setup scenario <path> <size> <mark> <seed> all-maps`) and the scenario line of the order log of a game on all maps, and no other. The maps come in before the seat is taken, so all seven civs of Midgard can be, against three on the first map. `HumanSession::scenario_on_all_maps` and `watch_on_all_maps` begin such a game.
* This **replaces** the correction 256 as a command: the bit is set at the start and cannot be asked for later. No client had offered it, so no saved game has it as one. A build before this one says "invalid scenario setup" to such a checkpoint.
* `HumanSession::maps`, `HumanView::on_map(map)`: what a client that shows one map gets, with plain places. Messages with a place (`Dispatch`, `Sight`) keep the map in it: `several_maps::split`; a command names a place by `several_maps::place_on`.
* `scenario::has_all_maps` says whether a file can be played so (Midgard yes; Warring States no, for its scripts), `scenario::preflight_on(.., true)` what to show before: seven civs, "Played on all 4 maps", nobody left out.
* `original-units-1` still refuses more than one map.

**For the clients (5b):** the switch at the small map with a key, the map's number in the title line, the terrain's names, costs and pictures by map (`@TERRAIN1..3`, `terrain.bmp` by map), the command for the crossing, and the offer itself, once `builtin-1` can cross.

> `several-maps-setup.json` (`human.rs`), `-start` (`player.rs`), `-preflight` (`scenario.rs`): in `crates/engine/src`, filter `several_maps`.

## Slice 5b: the clients (2026-12-28)

One module, `crates/totui/src/client/maps.rs`: one map is shown at a time. `Client::view` is the view of that map with plain places, `Client::order` and the previews put the map back; what goes by a unit's or a city's number reads the view of all maps. **No client offers such a game yet**: `pick_scenario_on(path, true)` opens its start box, and only tests call it. A saved one loads as any other.

What a person has in a game on several maps:

* the map's name first in the title line, where it is never cut, and in the head line of a watched game ("Undersea World · Midgard · …");
* the switch at the small map ("2/4"), its key `.` and *View > Next Map*;
* *Orders > Move To Another World*, key `n`, which asks to which map, or says why there is no way;
* units and cities that are chosen, by key, list, report or *Find city*, bring their map into sight; while another map is in sight the unit takes no steps, and `V` or `C` goes back to it;
* the people, cities and units of the panel, and "End of Turn", are those of all maps;
* names, costs and pictures of the terrains of each map, and the colours of the small map from those pictures;
* an entry of the list of events leads to its place, on whichever map that is;
* a scene of a watched game on another map takes the picture there at once, without gliding.

| What | Evidence |
| --- | --- |
| map m has the sheets `TERRAIN` 2m + 1 and 2m + 2, beside the scenario, else in the second folder | static, `0x43abc1..0x43ad44` |
| the second folder is that of the game's family, by byte 982 of the file (`0x607782`): `Original`, `SciFi`, `Fantasy` | static, `0x460eab..0x460fde`, `0x4191ab` |
| "Move To Another World" has the key `n` | the installed `Menu.txt` |
| the maps' names are `@TRANSPORTOPTIONS` of the family's `Game.txt`, in the maps' order | the installed file; that the order is the maps' is read from the note in Midgard's `Rules.txt`, not from the program |
| switch, `.`, title, no gliding between maps, small map's colours | policy |

**Pictures of the family, on one map as well (2026-12-28).** A scenario of the fantasy or the sci-fi game takes the pictures it does not bring from that game's folder. Before, it took `Original`'s, so Midgard showed the ordinary game's units, cities and people. Of the installed files this concerns Midgard and the saves in `Fantasy` and `Midgard`; all others are of the ordinary family. The format of saves is as before. A save made with the ordinary pictures keeps that resource identity: it loads, is written again byte for byte, and shows the family's pictures. Pictures only: `Labels.txt`, `Describe.txt` and `City.txt` are looked for as before.

> `client-family.json` (`client/scenario.rs`): filter `midgard_looks`, target `-p totui --lib`.
>
> CHANGELOG: **Midgard has the pictures of the fantasy game** for its units, cities and people; older saved games show them too.
>
> CHANGELOG: **`?` opens the help on keys in the desktop client**, on English and German keyboards. It never did: text input is switched off while no field is open. *Game > Keys* always worked.

> `client-maps.json` (`client/maps.rs`), `-resources` (`resources/maps.rs`), `-watch` (`client/watch/draw.rs`), `-order` (`client/mod.rs`), `-list` (`client/watch/own.rs`): in `crates/totui/src`, filter `maps`, target `-p totui --lib`.

## Slice 3b and 4b: our bots on all maps, and the offer (2026-12-28)

* **`ai/worlds.rs`**, a wrapper: for each map one `builtin-1` or `builtin-2`, which sees that map alone (`Observation::on_map`) with the Rules that have its table of terrains. Both bots are unchanged. The one door is `AiPolicy::player_in`; on one map the seat has the bot itself, and so it has where no way joins the maps (`worlds::joined`): Warring States, whose scripts do. With the wrapper more of its units acted and its scripts took six times as long, 28 s a round.
* **Crossing.** A passage that leads to better than there is here (a foreign city, then unseen land, then an unknown edge) is shown to the map's bot as a foreign city that nobody holds. So it gathers, marches and buys there by its own habits; who stands on it crosses, and stays ten turns at least. A passage is a transporter on a known tile, or a place where one of the civ's units that cross by themselves found the command open. Settlers without room for a city go by the same ways.
* **`Observation::across`** (`Player::looks_across`): the transporters on known tiles, and which own units can cross now. What a person can see or ask.
* **The Buteos** have only fliers, which our bots leave standing. To a people whose settlers fly, its types without a range are shown as land units and the open sea as poor land.
* **The start box** has "Maps: all 4", chosen already where `scenario::has_all_maps` says yes: Midgard, and saves of fantasy games. Recorded games stay on the first map. The destination box is a small one.
* **Region maps** (`region.rs`): a walk builds the part of its own map alone. Barbarians had built all four for each step, 74 % of the time of a game on four maps.

| Midgard, seven bots alike, no events, turn 1 to 30 | |
| --- | --- |
| `builtin-1`, `builtin-2`, seed 4 | every people has three units and a city or more at home; units of two peoples or more have crossed |

With events, to turn 161 (*engine run*, seeds 3 to 5, `builtin-2`): 60 to 280 crossings; Merfolk and Stygians found cities on the surface, Buteos come down when the clouds are known. At turn 150 the scenario's own story thins out the surface. Speed: 20 to 22 s for 140 turns, against 4 to 5 s on the first map alone; loading a person's game costs as much.

All of it is **policy**; how the original's AI does it is slice 6.

**`builtin-2` stays with watched games** (the owner's decision, 2026-12-28); a person's opponents are `builtin-1` or the original's AI.

> `worlds.json` (`ai/worlds.rs`, filter `worlds`), `worlds-across.json` (`crossing.rs`, `worlds`), `worlds-regions.json` (`region.rs`, `each_map_is`); `client-maps-offer.json` (`crates/totui/src/client/scenario.rs`, `maps`, target `-p totui --lib`).
>
> CHANGELOG: **Midgard is played on all four maps**, by you and by the computer players, who cross between the worlds; the start box still offers the first map alone.

## The original's AI on several maps: what it does, and the plan (2026-12-28)

Read in the unpatched program (*static*); what has native vectors is said so. Nothing here is built yet.

**The loop.** `0x51b414` goes through all of the civ's units and makes each one's map the current one (`0x51b513..0x51b545`, `0x56e2c3`). What a unit asks (nearest city, landmass, neighbours, terrain rows, seed) then answers for that map: of the 235 functions that read the current map, `0x50ee31`, the unit routine, does so 215 times. No unit knows of another map until the block below.

**The way across** is one block of the unit routine, `0x516a6e..0x517000`, after founding, garrison, ships and pillage and before the Go To and the search for a target. In this order:

1. **By itself.** May the type go (`0x57393c`, ported) and stands it in no city: the map is chosen (`0x573e89`, ported). It goes (`0x571fa0`, ported) if the civ's policy for the landmass is 4 (`EXPAND`), else by the draw below.
2. **On a transporter it may use** (`0x573c1f`, ported): it goes through if that was its Go To, on that map; otherwise once in 50. Its orders are cleared.
3. **Under no Go To:** the nearest transporter it may use, at distance 5 or less (`0x5743e3(unit, 6)`); by policy 4 or the draw it gets a Go To there with the mark `=` (`0x3D`).
4. **Building one.** A type that may (`@UNITS_ADVANCED`, field D, four bits a map), 2 to 5 tiles from its city, on ground the map does not close (`0x5706e4`) and whose byte has none of the bits `0x82`, may begin a transporter (order 11, `0x573090`, `0x57427c`, `0x574160`): the less likely the more there are of the kind, and before turn 20 once in 256.

**The draw** `0x574505(unit, map)`: once in N. N is 6 for settlers and transport ships and 12 for all others, half as much again for aircraft. In a fantasy game: 32 times that before turn 20; twice, unless the unit goes from another map to the first; and half as much again, within that doubling, towards the map that a byte of the leader's row names (`0x606f80`; its meaning is not established). In a science-fiction game four times, unless the map has a higher number. Barbarians have numbers of their own. The ordinary game has only the 6 and the 12.

So the original sends no armies across by plan: its soldiers trickle, more of them where the landmass's policy is 4.

| What | State |
| --- | --- |
| May it, which map, the crossing, the transporter | ported with vectors, wired for a person's command (slice 3a) |
| The block itself | ported and checked **over an empty table of links only** (`ai-settler-maps`, `ai-settler-maps2`) |
| The draw `0x574505`, the nearest transporter `0x5743e3` | not ported |
| The builder: `0x572f47`, `0x573090`, `0x57427c`, `0x574160`, order 11 and its end | not ported; a person lacks it too |
| Tables by landmass (policy, sizes, strength) | 256 wide, as the numbers of all maps need |
| Terrain rows, landing row, seed, fertile land in our driver (`native_ai/frame.rs`, `run.rs`) | the first map's |
| Production | leaves out cities of another map (`map_id`), which a joined world marks 0; barred maps and the Transporter improvement not looked at |
| `site.rs`, `strategy_tables.rs` | nearest city by map is there; a unit whose home is on another map is "not modelled" |
| `scenario_blocker` | refuses where units live on another map |

**Slices.** Each with its own vectors and breaks; a game on one map stays the same to the byte in each.

| | What | Proof |
| --- | --- | --- |
| 6a | The driver reads the unit's own map: terrain and landing rows, seed, places. Production for cities of every map. Nobody crosses | a map played alone against the same map among four, order by order, as in slice 1b, now with `original-units-1` |
| 6b | The draw and the nearest transporter; steps 1 to 3 wired | 2,000 native contexts each; the block's probes again with Midgard's links |
| 6c | Strategy pass and production where maps meet: homes, counts, barred maps, the Transporter improvement | probes of the pass on four maps |
| 6d | The builder and order 11; a person gets it with that | probes; it is the largest unknown |
| 6e | Whole visits on Midgard, ours against the original's; then the offer | the gate of row 9 |

**Warring States needs 6a alone:** no way joins its maps, all its armies stand on the first and its scripts do the rest. **Midgard** needs 6a and 6b to be played, 6c and 6d to be as the original plays it.

**A correction bit is not needed** as far as seen: `original-units-1` has refused such games, and the word `all-maps` marks them. 6c may touch code that games on one map use; if anything there changes their play I ask first.

**docs/evidence/mutations/README.md**

> `several-maps.json`: `crates/engine/src/several_maps.rs`, filter `several_maps`; needs the installation (Midgard).

## Slice 6a: the original's AI, each unit by its own map (2026-12-28)

**What a player sees.** Warring States offers the original's AI (experimental) as opponents, never chosen by itself, and a watched game of it is played by it.

**What the original does** (*static*, all read one by one): 16 loops over cities in `0x50ee31` and `0x50d562`, those of `0x50b725`, `0x50cdf5`, `0x509a51`, and all their loops over units pass by whoever is not on the current map, the visited unit's. In the strategy pass `0x505df1` a base and a target, a founder and its home must share a map (`0x505fdf`, `0x5061bc`, `0x507238`); in the tall world the distance says that. The city pass `0x4709d1` takes the maps in turn, on each the cities from the last slot down (`0x470a95`, `0x470c88`).

**What changed.** The driver's tables of terrain, ground and seed are the unit's map's (`native_ai/frame.rs`); the loops ask `City::lies_by`; a scenario's stored notes keep their map; the order of the city pass.

**Proof** (*engine runs*): `the_originals_ai_on_every_map_as_on_that_map_alone`, Midgard's maps each among four and alone, every order, unit and city equal over 40 rounds (12 games of 110 rounds tried by hand, all equal; raids off, which know the first map only); `a_visit_knows_nothing_of_the_other_maps`, 1,088 visits of every type with and without cities and units on the other maps, a third of them on a map without a city of the civ and a third on one without any; `the_originals_ai_on_all_maps_at_once`; the kernels' native vectors as before. **Not native:** no visit was run in the original on a second map; that is 6e.

**No correction bit:** games on one map run the same code with the same numbers, and there was no game of this policy on more.

## Slices 6b and 6c: it goes from map to map, and builds what its map lets in (2026-12-28)

**What a player sees.** Midgard on all maps offers the original's AI (experimental), never chosen by itself; a watched game of it is played by it. On the first map alone it stays refused.

**Native** (`tools/ai_map_way_check.py`, 3,000 contexts, unpatched): the draw `0x574505`, the nearest transporter `0x5743e3` and the block `0x516a6e..0x516d97` with links, transporters and four maps. `engine::ai_map_way` answers all of them the same, with the number of draws. Replaced in the probe: the crossing (recorded; it has vectors of its own), `rand` (an input), the menu object nobody sees.

**Found on the way.**

* The search for a transporter reads the tile beyond as the record for places off the map, a copy of the world's first tile. Where the far map closes that terrain, no transporter is found. Ported.
* The map word of a Go To (`0x607c70`) is written only when this block sends a unit and read only here (*static*). Every other Go To means the place on the map the unit is on, also after a crossing. Ported.
* After a crossing the finishing block runs, which ends the turn of a unit without orders. So nobody goes to and fro in one turn.
* **Field B** of `@UNITS_ADVANCED` bars a type from maps, and the test what a city may build, `0x49ed55`, asks it (*static*: its only reader besides `0x57393c`). We did not. Now no city builds such a type in a game on several maps, a person's neither. Of the installed scenarios only Midgard bars any.
* A finished Palace took the Palace of cities on other maps too (`0x4c8cc6`). Repaired.

**Engine runs**, Midgard with its events, all seats, seeds 3 to 5, to turn 140: 83 to 103 crossings, 11 to 15 seconds, no local read before it was written, no refused production. Goblins and Stygians found cities on the surface. The Buteos stayed at one city; that was a fault of ours (6e).

**Policy.** The record off the map is the first tile as it is now, not as it was when the game was loaded. Barbarians do not ask (their unit AI `0x509a51` does the same at `0x50a322`; not wired).

**Still open:** 6d, building a transporter (`0x516d97..0x517000`, order 11; in Midgard two types can: Dwarf and Goblin Miner), and barbarians who cross; 6e, whole visits against the original.

**No correction bit:** games on one map run the same code with the same numbers; there was no game of this policy on several maps, and Midgard on all maps was offered by no released client.

**docs/evidence/README.md**

> [`ai-map-way.json`](ai-map-way.json) and [`ai-map-way-vectors.txt`](ai-map-way-vectors.txt) (`tools/ai_map_way_check.py`): how the original's AI sends a unit to another map, 3,000 contexts; replayed by `native_ai_map_way_vectors`.

**docs/evidence/mutations/README.md**

> `ai-map-way.json` (`crates/engine/src/ai_map_way.rs`, filter `ai_map_way`), `ai-map-way-goes.json` (`native_ai/run.rs`, `several_maps::tests::original`), `ai-map-way-goal.json` (`crossing.rs`, `a_transporter_is_found`), `maps-original-frame.json` (`native_ai/frame.rs`, `several_maps::tests::original`), `-air` (`ai_ferry/air.rs`), `-cities` (`several_maps.rs`) and `-near` (`site.rs`, all three `nobody_near`), `-turns` (`turn.rs`, `cities_take_turns`), `-notes` (`native_ai/saved.rs`, `a_note_keeps`), `-blocker` (`native_ai/saved.rs`, `or_says_why_not`), `-barred` (`founding.rs`, `a_city_builds_only`) and `-palace` (`production.rs`, `palace`), `-offer` (`totui/src/client/scenario.rs`, `plays_on_all_maps`).

**CHANGELOG.md**, Added

> The original's AI (experimental) can be chosen for Warring States and for Midgard on all its maps, where its units go from map to map as the original's do. No city builds a unit that the rules bar from its map.

**AGENTS.md / STATUS.md**: row 33, slices 6a to 6c done; 6d (building transporters) and 6e (whole visits) after them.

## Slice 6e: whole visits on four maps against the original (2026-12-28)

**What a player sees.** In Midgard the original's AI plays all seven peoples as the original does. The Buteos, whose Settlers fly, found cities: 12 to 14 at turn 140 in three games, one before.

**Native** (`tools/ai_visit_maps_check.py`, evidence `ai-visit-maps.json`; as of slice 6d): three watched games of 120 turns with events. All 1,249 visits are equal run by run and in what they left elsewhere, 291 of them to another map and 4 that begin a transporter. (As of the barbarians' way below; with 6d it was 1,418 of 1,422, the four others by the fault in Midgard's file, below.) Three games more, in which that fault is mended at the start, give 1,328 of 1,328. The original has the tiles, terrains, seeds and knowledge of four maps, changes the map by its own `0x56e2c3` and crosses by its own `0x571fa0`; only the loading of pictures is left out. `native_visits_on_every_map` plays 60 turns again and holds each visit against the hash of the confirmed one.

**Correction.** The first report of this slice, 1,339 of 1,339, left something out: the probe did not give the original the word `0x5f471c`, without which nobody builds a transporter. It has it now.

**Faults it found, all ours, all repaired:**

* Flying Settlers were refused every city: 309 visits of the first run, cut off after 21 tries. The founding `0x4a3201` asks for no domain.
* After a crossing the visit went on with the terrains of the map before.
* A crossing clears the mark to stand fortified, and an aircraft sees two squares there too.
* The finishing block runs after the crossing, not before: a rival in sight there ends the orders first, and the turn goes on differently.
* A crossing refused marks the unit as one that has tried to move (found with 6d).
* Settlers whose home is on another map work near its place on their own map, for the original looks up no map (found with 6d).

**A fault in Midgard's file, left as it is.** Every unit and city stands on a tile that belongs to nobody (nibble 15), 51 of 51; in no other installed scenario one does. The original does not mend it: its own save of turn 9 still has 42 of 56. So until somebody moves there, the original sees no zone of control around such units and no city on such a tile, whose whole garrison falls in one blow. Our rules ask the live units and the cities. Four of 1,422 visits differed by that with slice 6d, none of the last 1,249. To do it as the original would change battles for a person as well, so it stays as it is, and the manual says so (decided 2026-12-28).

**Flying Settlers on one map** are refused as before, for older games must replay. The original founds there too. It matters for *Alien* of the older editions (Eco Engineers); a correction bit would be needed. Open; decided 2026-12-28: not now.

**docs/evidence/README.md**

> [`ai-visit-maps.json`](ai-visit-maps.json) and [`ai-visit-maps-vectors.txt`](ai-visit-maps-vectors.txt) (`tools/ai_visit_maps_check.py`): whole visits of the original's AI on Midgard's four maps, 1,249 of 1,249 equal, and 1,328 of 1,328 where the ground of the file's units is theirs; replayed by `native_visits_on_every_map`.

**docs/evidence/mutations/README.md**

> `visits-maps.json` (`crates/engine/src/native_ai/run.rs`) and `visits-maps-sight.json` (`crossing.rs`), filters `native_visits_on` and `whoever_crosses`: 5.

## The event actions TRANSPORT and DELAYPERFLAG (2026-12-28)

**What a player sees.** On all maps, events can open and close ways between the maps for a unit type (Time Threat 1 and 2, Necrociv, Lost Colony), and Midgard's corruption comes the later the more of its flags are set, not at once. The start box names neither among the gaps of a game on all maps.

**Native** (`tools/event_ways_check.py`, 1,600 contexts): the parser, the effect `0x567874` and the delay `0x5760d6`.

* TRANSPORT wants a unit, `mode=` use, build or native, `state=` and a link `type=` 0 to 15, in any order; without all four the original refuses the whole file, we pass over the action. It sets or clears one bit of field E, C or F of the type (`WorldState::links_of`).
* DELAYPERFLAG waits `basedelay` and `perflagdelay` for each flag of the mask that any of the civs 1 to 7 has. With `randomize` the second part is drawn below its whole. It is found when the event first happens and kept.

**Policy.** The number is drawn from the game's seed and the event's number, as for a random DELAY, so a save needs no word for it. Both act in games on all maps only: in others they did nothing before, and older games go on so. ToTEngine's own bots learn the ways when a game begins and do not notice a later change of a transporter's; a unit that finds itself able to cross still does.

**Not tried:** the four scenarios of the audit are not here, so none of them has been played.

**docs/evidence/README.md**

> [`event-ways.json`](event-ways.json) and [`event-ways-vectors.txt`](event-ways-vectors.txt) (`tools/event_ways_check.py`): the event actions TRANSPORT and DELAYPERFLAG, 1,600 contexts; replayed by `native_event_ways_vectors`.

**docs/evidence/mutations/README.md**

> `event-ways.json` (`crates/engine/src/events.rs`, filter `native_event_ways`): 8; `event-ways-effect.json` (`effects.rs`) and `event-ways-asked.json` (`crossing.rs`), filter `an_event_opens`: 2.

**CHANGELOG.md**, Added

> In games on all maps the event actions TRANSPORT and DELAYPERFLAG work.

## Slice 6d: building transporters (2026-12-28)

**What a player sees.** On all maps, Settlers and Engineers that may build a transporter do so with **Q** (in Midgard the Dwarf and the G Miner, between the Surface and the Underworld): choose the world, four turns of work, and a passage stands on both maps for whoever may use it. The original's AI builds them too. Pillaging one, or founding a city on it, takes it away at both ends. Transporters are drawn with the original's three pictures; before they were not drawn at all, though the manual said so. The second kind has no picture in the fantasy game's sheet, so one of Midgard's own is seen by nobody; the line of the tile names it.

**Native** (`tools/map_building_check.py`, 1,500 contexts): from which maps a type builds (`0x5729e2`), the block of the unit AI (`0x516d97..0x517000`), a person's command with its menus (`0x5733a0`), the end of the work (job 11 in `0x4a2560`, `0x572ba9`) and the taking away (`0x572e57`). `engine::map_building` answers all the same, draws counted. Not reached: a link to a map that is not there, which the original takes for open.

**Static:** who takes one away besides pillage: a new city (`0x432a3c`) and CHANGETERRAIN (`0x4d2bff`); the pictures, three cells of `Cities` from x = 403 at y = 423 (`0x43dcd5`), chosen by the record's kind (`0x466129`).

**Policy.** The menus of maps and of kinds are one box. Who leaves it builds nothing; the original, left at its second menu, builds one of a kind 15. ToTEngine's own bots build none.

**Also here:**

* On ground that the Rules close there is no village (`0x5709c1`). Midgard has 297 such places among 620; an aircraft or a digger found one there. Games on one map stay as they were.
* The players of all maps learn it when a script changes the Rules (`Worlds::learn_rules`).

No change of a format: the order log and the checkpoint have one new word, `transporter`, as they got `cross`.



**`ai-visit-scenario.json` renewed.** It did not regenerate since `ecffd68b` (the barbarians' cities stop where more than sixteen of their units stand), which changes the play of new games on purpose. It did not at `9d710bbb` either, which wrote it: that commit plays 1,220 visits, the file said 1,252; why is not known. Now 1,202 of 1,216 are equal; before it was 1,238 of 1,252.

**docs/evidence/README.md**

> [`map-building.json`](map-building.json) and [`map-building-vectors.txt`](map-building-vectors.txt) (`tools/map_building_check.py`): building transporters between maps, 1,500 contexts; replayed by `native_map_building_vectors`. `client-atlas-v10.json` replaces v9 in `installed_atlas_matches_retained_numeric_manifest`: the same sprites and `transporter-0` to `-2`.

**docs/evidence/mutations/README.md**

> `map-building.json` (`map_building.rs`, filter `native_map_building`): 12; `map-building-world.json` (`crossing.rs`) and `map-building-job.json` (`terrain_work.rs`), filter `a_transporter_is_built`: 4; `map-building-village.json` (`huts.rs`, `closed_ground`), `visits-maps-home.json` (`ai_ferry/settler.rs`, `settlers_with_a_home`), `visits-maps-learn.json` (`ai/worlds.rs`, `the_players_learn`): 1 each.

**CHANGELOG.md**, Added

> In games on all maps Settlers build transporters (**Q**), for a person and the original's AI, and transporters are drawn.

**AGENTS.md / STATUS.md**: row 33, slices 6a to 6e done, Go To across maps, city Transporters and barbarians across maps too.

## Go To across maps (2026-12-28)

**What a player sees.** On all maps G lists the own cities of other maps that the unit can come to, with the map's name, and "Pick on map" takes a place on whatever map is shown. The unit walks to the passage, crosses and goes on, over as many turns as it takes. A Go To over water to another landmass goes by way of another map where that helps.

**Policy, all of it.** Static: the original's G (`0x5493c7`) lists the cities of the current map, and only its AI reads the map word of a Go To. `engine::journey` looks for the way with the fewest steps over all maps, by the true map as the original's own search, but only by transporters the person has seen. It hands the walk to the original's step finder in parts of 15 steps, which never fails it: without that 1 of the first 2 far walks of the test ended halfway. A crossing needs movement left and costs none, as by command. A unit that is not let in, or meets somebody, loses its orders. Computer players do not use it.

No new word in the order log: `goto` names the map of its place already. No format change.

**docs/evidence/mutations/README.md**

> `journey.json` (`crates/engine/src/journey.rs`, filter `journey::`): 6; `journey-list.json` (`goto_list.rs`) and `journey-goto.json` (`goto.rs`), same filter: 2.

**CHANGELOG.md**, Added

> Go To (**G**) leads to other maps in games on all maps.

## Out of a city by its Transporter (2026-12-28)

**What a player sees.** In a city N asks for one of the own cities on other maps with the building (improvement 35, Midgard's Astral Portal). One unit a turn for each city.

**Native** (`tools/city_transporter_check.py`, 800 contexts): the command `0x549ce7` in a city with the executor `0x4a8bdf`: the list, the marks of both cities, the unit's place. The unit keeps its movement and its orders, and no enemy interrupts, though the original has a question and a notice for that: it wants the enemy on the maps of both cities at once. **Static:** the original's menu asks for the building in the unit's own city (`0x4c0224`); the owner's city pass clears the marks (`0x470b5a`).

**Policy.** A unit without movement does not go. A ship's cargo stays in the city, awake.

One new word in the order log and the checkpoint, `transport`.

A computer's city fetches units by it, below.

**docs/evidence/README.md**

> [`city-transporter.json`](city-transporter.json) and [`city-transporter-vectors.txt`](city-transporter-vectors.txt) (`tools/city_transporter_check.py`): out of a city by its Transporter, 800 contexts; replayed by `native_city_transporter_vectors`.

**docs/evidence/mutations/README.md**

> `city-transporter.json` (`crates/engine/src/city_transporter.rs`, filter `city_transporter`): 10.

**CHANGELOG.md**, Added

> In games on all maps a unit leaves a city by its Transporter (**N**).

## Barbarians who go to another map (2026-12-28)

**What a player sees.** On all maps barbarians who can cross by themselves turn up on other maps, outside cities, by lot. In Midgard, a fantasy game, that is one chance in 250 a visit at first and one in two later: from turn 150 on the lowest level, 30 on the fifth, 25 on the sixth. They use no transporters, and end their turn over there.

**Native** (`tools/barbarian_way_check.py`, 1,000 contexts): the block `0x50a322..0x50a3c3` of the barbarians' `0x509a51`, the map and the number of draws. `ai_map_way::Way::by_itself` is it, and the first part of the block of the original's AI. **Static:** where the block stands, after ships with a hold and before aircraft and the march; and that a unit without orders has its movement spent.

**Policy.** The lot is drawn from the game's own numbers, as all of the barbarians' are. In an ordinary game the original reads a number that nothing wrote; 0 here, as before.

Games on all maps take another course from here on, for the lot is drawn from their numbers; `ai-visit-maps.json` is renewed.

Raids land on the first map alone, and so they do in the original: `0x46e6cd` writes a 0 for the map everywhere, for the ship (`0x46e885`), the city (`0x46ebf7`, `0x46ec78`, `0x46ecc8`) and the units (`0x46f420`), *static*. Nothing is missing there.

**docs/evidence/README.md**

> [`barbarian-way.json`](barbarian-way.json) and [`barbarian-way-vectors.txt`](barbarian-way-vectors.txt) (`tools/barbarian_way_check.py`): barbarians who go to another map, 1,000 contexts; replayed by `native_ai_map_way_vectors`.

**docs/evidence/mutations/README.md**

> `barbarian-way.json` (`crates/engine/src/barbarian_unit.rs`) and `barbarian-way-turn.json` (`barbarian_turn.rs`), filter `barbarians_go`: 2; `barbarian-way-lot.json` (`ai_map_way.rs`, filter `native_ai_map_way`): 1. Two more were tried and cannot show: the original asks twice whether the unit is in a city and whether somebody bars the place, and so do we.

**CHANGELOG.md**, Added

> In games on all maps barbarians go from map to map.

## A computer's city fetches a unit by its Transporter (2026-12-28)

**What a player sees.** On all maps the original's AI brings units from map to map by its cities' Transporters (Midgard's Astral Portal), one a turn for each city. It no longer flies units from one map to another by Airport, which it did by our fault.

**Native** (`tools/city_fetch_check.py`, 1,200 contexts on three maps): sales, airlift and Transporter of the production chooser (`0x47fc61..0x480c63`). A city whose land is not under the policies 4 (expand) or 5 and whose Transporter has not worked this turn takes, from the first own city on another map that has one and at least three units (two under policy 4; two defenders if it wants a defender), the first unit whose role is the number of the policy. A city that has none of that kind ends the search. The movement is spent, the orders stay. As by command nobody can interrupt; the probe would have stopped there. The airlift and the fighters it fears are of the city's own map (`0x47feda`, `0x4802d0`).

**docs/evidence/README.md**

> [`city-fetch.json`](city-fetch.json) and [`city-fetch-vectors.txt`](city-fetch-vectors.txt) (`tools/city_fetch_check.py`): what a computer's city fetches when it chooses production, on several maps, 1,200 contexts; replayed by `native_city_fetch_vectors`.

**docs/evidence/mutations/README.md**

> `city-fetch.json` (`crates/engine/src/original_production/effects.rs`, filter `native_city_fetch`): 8; `city-fetch-world.json` (`native_ai/production/queries.rs`) and `city-fetch-marks.json` (`city_transporter.rs`), filter `a_computers_city_fetches`: 2.

**CHANGELOG.md**, Fixed

> In games on all maps the original's AI (experimental) no longer airlifts units to another map; its cities use their Transporters.

## Order

Slices 1 to 3 with `builtin-1`, then the clients' switch between maps (5), then round and events (4), the original's AI (6) last. One SHA a slice, each green by itself. The bar for each: every game with one map stays the same to the last byte (goldens, saves, order logs, view hashes), shown on at least twelve scenarios and three generated games, and a test that fails when a use forgets its map.
