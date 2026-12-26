# Row 3 — the original's city sites in generated worlds

Row 3 of [the goal list](../../codex-goal.md), reopened because Settlers found few cities. New maps now carry the original's site values, foundings and their like write them,
and the other inputs of the Settler path were checked one by one. Kernel: `engine::fertility`. Probe: `tools/site_fertility_check.py`. Live comparison: `tools/ai_settler_live_check.py`.

## What the original does

**Static reading, then native probe** of each routine.

| Routine | What it leaves | Our caller |
| --- | --- | --- |
| `0x40328f`, called at the end of a map's making (`0x404c1a`, `0x405e65`, its only callers) | Fertility 8 to 15 on plains and grassland, from the 21 tiles of a city radius; **0 on every other terrain**; the owner nibble none; per landmass the count of plains and grassland (word `0x61bcaa`) | `newgame::generate` |
| `0x4326d7`, called by the city creation at `0x43334e` | Bit 8 of the fertility cleared on 45 tiles, the site bits of the first 21 set to the owner | `create_city`: people, computer players, huts, events |
| `0x4c2b1f(city, tile, 1)`, called by the worker assignment `0x4c2c14` for each tile it gives a citizen | The site bits of the tile, and its owner where no city and no unit stands | `refresh_city_totals` |
| `0x53dc97..0x53dd54` in the capture routine | The 21 tiles' site bits become the captor's | `capture_city`, for a city that survives: by land, by paradrop, by revolt |
| `0x4d2d75..0x4d2de3`, end of a CHANGETERRAIN event (static) | After the changed tiles lost their site bits, `0x4326d7` again for every city of the map | `change_terrain` |
| `0x434a0b`, a city's removal | Bit 8 set on the 45 land tiles, the owner's site bits cleared | was there (`removal.rs`) |

A tile's fertility is the worth of its radius: three times the food, twice the shields (not for grassland), the trade, 1 for a mine (3 on hills) or else 2 for irrigation, 2 for a grassland shield, 1 for a river; the first special's row where a resource
lies (never the centre); the inner eight tiles twice, the centre four times and half as much again on a river; 16 less for grassland without its shield. Then `8 + clamp((sum - 120) >> 3, 1, 15) / 2`.

The setters `0x57131f` and `0x5716d5` have three more callers, none of which this engine has: the removal of a whole civ (`0x4bc9..0x4bcd23`), a city handed over in a treaty (`0x4b98db`) and the network's receivers (`0x46bbf5`, `0x46bc88`, `0x571e58`, `0x571eb5`).
**Terrain jobs, pollution, warming and civil war write neither value** (static): a forest turned into plains stays worth 0, and the word of its landmass does not grow. A civil war's cities claim with their next worker assignment.

## Evidence

- **Native probe**, `site-fertility.json`: 60 whole maps, every tile, 1,500 or so contexts each of the founding's, the worked tile's and the capture's writes (4,500 together); the Rust replay draws the same cases. @MUT@
- **Saved games** (`crates/engine/tests/site_values_install.rs`). Midgard, a loaded map: all 9,747 tiles away from cities and the low bits of the other 196 equal the pass over its own terrain, and so do the landmass words. `Original/Ph_Auto.SAV`: all 231 radius tiles
  of its eleven cities carry the owner's claim and none has bit 8; nothing is claimed elsewhere. **The fertility of the games generated in this installation is not the unpatched pass's**: 95% of their tiles agree, and the others differ around hills, desert and coal.
  The installation runs ToTPP with `[Fertility] Enabled=1`, which patches this routine. `civ2.bak` is our reference, as everywhere.
- **Whole decisions, native against ours**, `ai-settler-live.json`: one Settler decision in 47 of eight `original-units-1` games of 300 rounds, @LIVE@. Compared: answer, place, flags, movement, last direction, mission, work, orders, destination,
  random draws, and the changed orders, plans, notes, marks, treaties and attitudes. **Every one is equal.**

## Every input of the Settler path

| Input | Source now | Is it the original's? |
| --- | --- | --- |
| Fertility, site bits, tile owner | the table above | yes, native |
| Plains and grassland per landmass (`0x61bcaa`) | counted once, `MapState::fertile_land`; a loaded save keeps its own words | yes. It was a live count, which grew with every forest turned into plains |
| Leader (`0x5f68ae`) and its bent for expansion (`0x606f49`) | the new-civ initializer's pick, from the stream that games with tribes use | the rule is (static), the stream is ours. **Every civ of a game without tribes had leader 0** |
| Landing row (`0x66f8c6`) | the rules' last terrain column | yes, static (`0x41440b`). It said "closed" for the ocean, and the rules do not; ships and ferrying read it too |
| Landmass ids and sizes (`0x494515`) | the engine's fill | the original's own labelling, run on the eight maps, gives the same bodies and the same counts, but for seed 8, where it joins two land bodies (696 and 103 tiles) under one id. The numbers differ; only equality is read. Left as it is |
| Cities per landmass and civ (`0x5f6e70`), landmass marks | the strategy pass's own count | yes, native (E5) |
| Resource seed | the world seed's low word | the original draws it; any word is as good |
| Leader's preset place (`0x5d1508`, `0x5d1538`) | none | yes: a random map clears them (static, `0x40390f`) |
| Plan notes, AI notes | the strategy pass and the unit AI | yes, native (E5, E6) |
| Wait byte (`+0x10`), cleared at the turn's start | `UnitMemory::wait` | yes, static |
| The loop's 21 runs | `RUN_LIMIT` | yes, native (E1) |
| Who has noticed the unit (`+0x0b`) | the engine's sight rule | engine policy (E1) |

## Eight generated games

**Engine run.** `original_ai_games`, Original Rules, seeds 1 to 8, 520 rounds. Before: `a120d7b8`.

@TABLE@

## Why not 550

550 was never the original's number: those cities were founded by `builtin-1`, which needs only a distance of 2 and founds on any terrain. The original founds where the tile's worth reaches 8 **and** `15 - distance` to the nearest city, so on plains and grassland only,
outside every city's radius and hardly ever nearer than 4. **These maps have room for about 275 such cities**: `city_capacity` fills each map with random sites the rule allows, 40 times over.

@ROOM@

What is left is not a Settler's: @LEFT@

## What changes for whom

- **Everybody's new games.** Start positions read the fertility (`placement.rs`), so the same seed starts elsewhere; the random streams are untouched. `builtin-1` and `ai-v1` read the leader for their research. Huts: a tile a citizen works belongs to its city, and a village there is gone, as in the original.
- **Older saves of generated games are refused.** They hold the setup and the orders, and the world they rebuild has another fingerprint. @SAVES@ Saves of scenarios are not affected. No format or version changed.
- **Staged scenario rounds: the same results.** They keep a city pass without the claims on worked tiles, as they do without pollution. Their recorded foundings (`scenario/opponent_founding.rs`) are now a check: the engine's own founding writes the world, the measured lists the saved record,
  and the round is refused unless both maps agree tile for tile.

## Changed goldens and expectations

@GOLDENS@

## For the registries

@REG@
