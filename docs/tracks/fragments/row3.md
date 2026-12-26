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

- **Native probe**, `site-fertility.json`: 60 whole maps, all 17,977 tiles, 1,497 contexts of the founding's writes, 1,501 of a worked tile's and 1,502 of a capture's; the Rust replay draws the same cases. 36 of 36 mutations killed (`mutations/site-fertility.json`), and those of the calls.
- **Saved games** (`crates/engine/tests/site_values_install.rs`). Midgard, a loaded map: all 9,747 tiles away from cities and the low bits of the other 196 equal the pass over its own terrain, and so do the landmass words. `Original/Ph_Auto.SAV`: all 231 radius tiles
  of its eleven cities carry the owner's claim and none has bit 8; nothing is claimed elsewhere. **The fertility of the games generated in this installation is not the unpatched pass's**: 95% of their tiles agree, and the others differ around hills, desert and coal.
  The likely reason is ToTPP, which this installation runs with `[Fertility] Enabled=1`; what that patch does was not examined. `civ2.bak` is our reference, as everywhere.
- **Whole decisions, native against ours**, `ai-settler-live.json`: one Settler decision in 47 of eight `original-units-1` games of 300 rounds and every one of six whole turns, 1,501 in all. Compared: answer, place, flags, movement, last direction, mission, work, orders, destination,
  random draws, and the changed orders, plans, notes, marks, treaties and attitudes; of a founding or a joining, that it happens. **Every one is equal.**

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

**Engine run.** `original_ai_games`, Original Rules, seeds 1 to 8, 520 rounds. Before: `a120d7b5`.

| Sum of seeds 1 to 8 | Before | Site values alone | This row, with rows 11 and 12 | **Final: with row 6 too** |
| --- | ---: | ---: | ---: | ---: |
| **Cities** / population | **185** / 742 | 263 / 1,326 | **264** / 1,379 | **243** / 2,458 |
| Cities by seed | 15, 25, 27, 22, 23, 26, 24, 23 | 40, 39, 27, 39, 33, 30, 25, 30 | 37, 35, 30, 38, 36, 31, 26, 31 | 36, 34, 24, 30, 35, 29, 28, 27 |
| Cities at round 100, 200, 300 | 105, 142, 165 | 142, 204, 234 | 129, 204, 226 | 133, 197, 227 |
| Fighters and defenders | 673 | 1,064 | 984 | 1,330 |
| Ships / Diplomats and caravans | 39 / 63 | 193 / 112 | 204 / 87 | 387 / 67 |
| Settlers | 205 | 317 | 258 | 281 |
| Civilizations alive, of 40 | 31 | 28 | 21 | 20 |
| Buildings / wonders | 912 / 110 | 1,914 / 162 | 1,783 / 161 | 2,406 / 189 |
| Advances | 784 | 1,049 | 814 | 1,076 |
| Cities that changed hands | 78 | 124 | 165 | 142 |
| Native foundings / joins / terrain jobs done | 259 / 10 / 2,821 | 334 / 21 / 6,251 | 334 / 14 / 6,538 | 312 / 42 / 8,299 |
| Passenger steps over water | 4,107 | 16,198 | 22,542 | 23,114 |
| Unit visits / cut off | 305,800 / 320 | 433,469 / 845 | 407,636 / 1,002 | 414,437 / 1,510 |
| Missing locals / exits to unported code | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

"Site values alone" is commit `2ae7492`, the last column the merge with `2862041f`. Games won by conquest count as they stood: in the last column seeds 2, 4 and 8, in rounds 467, 424 and 480. **With and without `tribes` the eight games are the same line for line**: every civ has its leader either way.
Row 6 alone, without this row, measured 166 cities and 1,316 people with leaders for all, 174 and 753 before it. Advances are those of the living civs.

## Why not 550: the room for cities, to be checked

550 were founded by `builtin-1`'s Settlers, which stand cities 3 apart on any land (235 of 343 cities of eight `builtin-1` games have a neighbour within 3). The original cannot. `cargo run --release -p engine --example city_capacity Rules.txt SEED` counts the room;
each part of it is a native rule with its replay:

| Part of the count | The original's rule | Replay |
| --- | --- | --- |
| Only plains and grassland, worth 8 to 15 | `0x40328f`; every other terrain is worth 0, and a Settler on worth 0 neither founds nor looks around (`0x5110d3`) | 60 whole maps; `ai-rest-site-vectors.txt` |
| Not on a claimed tile: the owner's number, 1 to 7, is its worth | `0x5703be`, the 21 tiles of `0x4326d7` | `site-helpers-vectors.txt`, `site-claims-vectors.txt` |
| Around a city worth at most 8, out to 45 tiles | `0x4326d7` clears bit 8; `0x5703be` lifts what is left to 8 | the same two |
| `15 - distance` to the nearest city at most the worth; within 3 the worth counts as 8 | the founding gate in `0x5110d3`, the clamp in `0x510ee4` | `ai-rest-site-vectors.txt`, `ai-rest-vectors.txt` |

Random open sites are founded until none is left, 40 times per map. Left out: the fifth wait of a turn, after which a Settler founds in spite of the distance (a few cities have a neighbour at 3), and that founding clears tiles for later cities in another order. So it is an estimate with a spread, not a bound:

| Seed | Plains and grassland, of 940 land tiles | Room: mean (range) | Cities at the end | Civs' cities at the end |
| --- | ---: | ---: | ---: | --- |
| 1 | 410 | 40.4 (38 to 43) | 36 | 11, 9, 8, 8 |
| 2 | 385 | 36.8 (33 to 41) | 34 | 34; won in round 467 |
| 3 | 262 | 32.7 (30 to 36) | 24 | 8, 7, 3, 3, 3 |
| 4 | 381 | 37.9 (33 to 41) | 30 | 30; won in round 424 |
| 5 | 357 | 36.7 (32 to 42) | 35 | 22, 13 |
| 6 | 255 | 28.1 (25 to 32) | 29 | 24, 4, 1 |
| 7 | 239 | 32.1 (28 to 36) | 28 | 19, 7, 2 |
| 8 | 258 | 29.9 (26 to 33) | 27 | 27; won in round 480 |
| Sum | 2,547 | **274.6** | **243** | 20 civs |

**How full the maps are**, eight games together (a game that is over keeps its last state; `city_capacity` with rounds):

| Round | Cities | Of the room | Civs with a city | Land tiles unclaimed, of 7,520 | Of them worth something | Open to the founding rule | On settled land |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 25 | 43 | 16% | 39 | 6,746 | 2,064 | 1,804 | 1,632 |
| 50 | 78 | 28% | 40 | 6,143 | 1,788 | 1,411 | 1,239 |
| 75 | 108 | 39% | 40 | 5,607 | 1,470 | 1,072 | 900 |
| 100 | 133 | 48% | 40 | 5,242 | 1,333 | 900 | 731 |
| 200 | 197 | 72% | 38 | 4,313 | 921 | 511 | 426 |
| 300 | 227 | 83% | 37 | 3,878 | 711 | 268 | 199 |
| 400 | 238 | 87% | 30 | 3,742 | 697 | 193 | 143 |
| 520 | 243 | 88% | 20 | 3,667 | 707 | 164 | 117 |

At the end half of all land is claimed by nobody, but four fifths of that is hills, forest, desert, mountains and the like, worth nothing to a founder.
Of the 164 tiles still open, 47 lie on landmasses without a city and need a ship.

**The Settlers themselves decide as the original's.** `tools/ai_settler_live_check.py` hands our generated worlds to `civ2.bak`: 1,501 decisions of eight games, among them every Settler decision of turns 50, 100, 150, 200, 250 and 300 (21, 61, 114, 157, 202 and 225). All 1,501 are equal.

**Is the opening too slow? Perhaps a little; this is open.** The only witness is one saved game of the original, `Original/Ph_Auto.SAV`: at turn 45 its four computer civs hold 10 cities, 2.5 each (difficulty 4, ToTPP with its own AI patches). At round 45 and the same difficulty our 24 games
have 1.98 cities per civ, from 1.4 to 2.6, and one reaches 2.5. The Settlers' decisions are not the cause (above). One difference is known: in `Original/Ca_Auto2.SAV` at turn 1 the civs have one Settler each, like ours, **but most already know an advance**, and ours know none. The rule that
gives them was not looked for; it belongs to the start of a game, not to this row.

**Civilizations fall from 31 to 20, by conquest.** Until round 300 nearly as many live as before (37 against 41); then the land is full, the cities of two civs stand side by side, and more are taken (174 captures against 104). And nobody comes back: the original restarts a destroyed tribe
only up to turn `350 - 35 * difficulty`, 280 here (`0x488499`, native: `new_civ.rs`). Whether the original's wars end as many civs is not known.

The visits cut off at the 21st run rose from 320 to 1,510; that is row 7's question.

## What changes for whom

- **Everybody's new games.** Start positions read the fertility (`placement.rs`), so the same seed starts elsewhere; the random streams are untouched. `builtin-1` and `ai-v1` read the leader for their research. Huts: a tile a citizen works belongs to its city, and a village there is gone, as in the original.
- **Older saves of generated games are refused.** They hold the setup and the orders, and the world they rebuild has another fingerprint. Of nine test saves written by `a120d7b5` (four games each of `builtin-1` and `original-units-1`, one of `ai-v1`, 40 rounds) **all nine are refused**, with "checkpoint Rules, setup or initial state differ"; the build that wrote them still loads them. Saves of scenarios are not affected. No format or version changed.
- **Staged scenario rounds: the same results.** They keep a city pass without the claims on worked tiles, as they do without pollution. Their recorded foundings (`scenario/opponent_founding.rs`) are now a check: the engine's own founding writes the world, the measured lists the saved record,
  and the round is refused unless both maps agree tile for tile.

## Changed goldens and expectations

| File or test | Why |
| --- | --- |
| `generated-campaign-v1.ctc`, `.json`, `generated-authored-campaign.tsv`, `generated-standard-campaign.tsv` | `ai-v1` on a new world: other starts, leaders with a research bent. Final fingerprint `c240edd2ef9c3176` (was `c58c699ec25f924a`), Original rules `8379344d34720d6c` (was `05a0554914995ceb`) |
| `original-units-campaign-v1.ctc`, `.json` | the same, and the native Settlers' sites: four fighting visits (were three), `ad834c8bc3299b0b` (was `563986c2165bef37`) |
| `ai-land-whole-vectors.txt`, `ai-settler-whole-vectors.txt` and their reports | native rows on exported worlds. The worlds are new, and the export now holds the landmass word, the rules' landing row and the leaders' table, which it had left at zero or closed. Of 2,000 Settlers 957 now reach the original's join gate (353 before) and 9 join (35 before) |
| `ai-caravan-whole.json`, `ai-diplomat-whole.json` | the hash of the exported input alone; the native rows are the same |
| `settler_whole_*` tests | new witnesses from those rows. The two tests that lived on the zero word are replaced by native rows with the real one: a Settler that stays (one city on 72 fertile tiles), and one that waits and founds at the fifth wait |
| `fallrome-50turn.txt` (made again on the final merge) | the claims are in the world's fingerprint: all 50 change, and every count of growth, builds and events is the same |
| `the_pass_runs_once_a_civ_and_turn` | a civ dies in that game now; the passes are held against the living civs of every round |
| `the_other_policies_play_as_before` | six fingerprints of `builtin-1` and `ai-v1`: a change for everybody |
| `a_default_game_is_the_same_as_before_the_choices`, `the_default_game_has_no_tribe_and_no_barbarians` | the initial fingerprint; leaders of the civs' colours in place of zeros |
| `the_kernels_are_told_the_truth` | the landing row: ocean open, a terrain the rules close shut |
| `a_destroyed_tribe_is_restarted_in_its_slot`, `the_landmass_tables_count_open_ground_and_cities`, `the_pass_is_told_the_truth`, `production_call_commits_one_emergency_defender_and_its_queue_row`, `adapted_fresh_world_filters_unavailable_slots_and_group_flags` | set-up that took leader 0, a live count or an empty rival for granted; the assertions are as strict as before |

## For the registries

**`docs/scenario-engine-baseline.json`**: `crates/engine/src/effects.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/movement.rs` (a new field in its test maps, nothing else) and `crates/engine/src/scenario/opponent_founding.rs`. `test_scenario_inventory.py` fails for these until they are refreshed; tried in a separate worktree, only `baseline_sha256` and `full_report_sha256` of the inventory change.

**`Makefile`** (`test`): `python3 -m py_compile tools/site_fertility_check.py tools/ai_settler_live_check.py`

**`docs/evidence/README.md`**, a new section "The original's site values", and in "generated-campaign-v1" the two fingerprints above, 25 cities, 35 population, 24 units and 35 advances (authored), 16, 43, 60 and 28 (Original rules):

> [`site-fertility.json`](site-fertility.json), [`site-fertility-vectors.txt`](site-fertility-vectors.txt) and [`site-claims-vectors.txt`](site-claims-vectors.txt): the pass `0x40328f` over 60 whole maps and 4,500 contexts of the writes of a founding (`0x4326d7`), a worked tile (`0x4c2b1f`) and a capture (`0x53dc97`), by `tools/site_fertility_check.py`; replayed by `engine::fertility`.
> [`ai-settler-live.json`](ai-settler-live.json): 1,501 whole Settler decisions of `original-units-1` games, native against the driver, all equal, by `tools/ai_settler_live_check.py`. [Row 3 fragment](../tracks/fragments/row3.md).

**`docs/evidence/mutations/README.md`**:

| List | File | Test | Killed |
| --- | --- | --- | --- |
| `site-fertility.json` | `crates/engine/src/fertility.rs` | `fertility` | 36 |
| `site-calls-founding.json` | `crates/engine/src/founding.rs` | `fertility` | 1 |
| `site-calls-capture.json` | `crates/engine/src/capture.rs` | `fertility` | 2 |
| `site-calls-city-phase.json` | `crates/engine/src/city_phase.rs` | `fertility` | 1 |
| `site-calls-effects.json` | `crates/engine/src/effects.rs` | `effects::` | 1 |
| `site-calls-newgame.json` | `crates/engine/src/newgame.rs` | `fertility` | 3 |
| `tribes.json` | `crates/engine/src/tribes.rs` | `tribes::` | 26 (one new, one moved) |

`native-ai-frame.json` has one entry changed ("closed terrain is open" for the ocean's landing row).

**`CHANGELOG.md`**, Unreleased, Rules:

> - New worlds carry the original's site values: only plains and grassland are worth a city, by the food, shields and trade around them. Start positions, huts and the experimental `original-units-1` Settlers read them, and foundings, worked tiles and captures claim their tiles as in the original.
>   Every civilization of a new game has one of its colour's leaders, also under the plain labels. The same seed gives another game; saves of generated games from earlier builds are refused (#117).

**`AGENTS.md`**:

> **Site values** (goal row 3, #117): `engine::fertility` holds the original's fertility pass and every write of the site bits. New maps, foundings, the worker assignment, captures and CHANGETERRAIN call it. Generated maps have room for about 275 cities in the eight measured games under the original's founding rule. [Row 3 fragment](docs/tracks/fragments/row3.md).

**`docs/codex-goal.md`** and **`STATUS.md`**: the table and the paragraph "Why not 550".
