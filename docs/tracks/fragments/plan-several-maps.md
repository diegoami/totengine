# Plan: several maps in play (Midgard, Warring States)

**A plan only; whether and when is the owner's decision** (`docs/codex-goal.md`, last row of the table). Asked for by the orchestrator, 2026-12-27. Sizes are counts in this tree (`crates/engine/src`, tests left out), not days.

> **After the probe (2026-12-27): Warring States is no case for this plan.** Read from the files. Its first map is the board: each of the 120 cities has a stand-in unit there at the same x, y, of the same civ. The second is a register: its terrain says whose territory a tile is, and the cities lie there with a guard each. Nothing native joins them: no transporter, none of 189 unit types may use one or crosses by itself, no link names the first map, no `Events.txt`. Its Lua does (about 5,500 lines on ToTPP's interface, 20 hooks): it teleports a city's new unit to the board and hands over the city when its stand-in falls, and it holds the borders, supply, culture, combat rounds and building rules. Slices 1 to 3 would give it cities whose units never reach the war. It needs a Lua machine first.
> **Midgard is the case**: four maps, 8 cities on all of them (4, 1, 2, 1), 12 transporters, 6 links (surface to underground four times, to the sea and the sky once each), 75 of 80 types barred from some map, 50 may use a transporter, 42 cross by themselves, 20 of 151 events name a map, no Lua. The table and the recommendation below are as they were written before.

## What is lost today

The engine loads the first map and plays that alone, for every policy.

| Scenario | Maps | On the first map | On the others |
| --- | --- | --- | --- |
| Midgard | 4 | civs 1, 2 and 6 with a city each, 51 of 75 units | civs 3, 4, 5 and 7 with all their cities (4 of 8) |
| Warring States | 2 | about 1,320 of 1,441 units, **no city at all** | **all 120 cities**, a unit in each |

So Warring States cannot be played in earnest by anybody today, not only not by the original's AI, and in Midgard four of seven civs are out of reach.

## What is there already

Ported with native vectors, called by nothing: who may cross and where (`map_transit.rs`, `map_choice.rs`), the transporters (`map_transporter.rs`), the crossing itself (`map_crossing.rs`, 2,000 contexts), which map a turn shows (`map_select.rs`). The save reader reads every map and the links. The harnesses of the probes write a map number into every record, so the original can be asked about any map.

## What it takes

| Slice | What | Size | Risk |
| --- | --- | --- | --- |
| 1. The world | `Unit` gets its map; `WorldState::map` becomes one of up to four. About 1,140 uses of the map in 96 files, 200 of a city's `map_id`. Most ask about the map of *their* unit or city; the way with the least change is a "current map", as the original has (`0x6762f8`), set by whoever begins a unit's or a city's work | the largest | a forgotten switch reads the wrong map and says nothing. Everything with one map must stay as it is to the last byte: goldens, saves, logs |
| 2. Rules by map | terrain rows, impassable terrain, sight, adjacency, city radius, zones of control, `unit_at` and `city_at` must ask for the map too | middle | two units on the same x, y of two maps are no stack |
| 3. Crossing | wire the four ported modules into orders, Go To, ships with cargo, transporters; a new order for a person | middle | the unknowns are in the callers |
| 4. Round and events | growth, production, supply, happiness, trade between maps, pollution by map; events with a map number (`MOVEUNIT`, `CREATEUNIT`, `CHANGETERRAIN`) | middle | trade and distance across maps need probes |
| 5. The clients | a switch between maps, one picture and one overview each, what is known by map; the watching mode's camera | middle | - |
| 6. The original's AI | its unit loop walks all units and makes each one's map current; the notes carry a map; the tables of landmasses exist once for each map. The blocks `0x516a6e..0x517000` are ported and unreachable with one map. Production and the strategy pass count by map | large | probes as for one map, with whole visits on the two scenarios as the test |
| 7. Save format | a checkpoint replays inputs and needs no new format. The world's sum has to take in the other maps in such games only | small | - |

Slices 1 to 3 already make both scenarios playable against `builtin-1`, once that knows how to cross; 6 is what the original's AI needs. For comparison: slice 6 is about the work of rows 9 and E4 together, less what is ported; slice 1 touches more files than any change so far, and no other stream should work in the engine while it is made.

## Recommendation

If the owner wants one of them: **Warring States first.** Two maps of the same kind, no transporters to speak of, and a game that is empty now. Before anything is built, one probe should settle how its cities and armies belong together (how units pass between the two maps there), because the scenario may use its second map in a way of its own. If not: the preflight should say of Warring States plainly that its cities are missing here.
