# Track O fragment: OpenCiv2 specifications verified on ToT, then adapted

W05 (pollution and global warming, #23) and C06's missing piece, the computer purchase phase (#792). Both are native-checked kernels
that **nothing calls yet**: `crates/engine/src/pollution.rs` and `crates/engine/src/ai_purchase.rs`. No rule, save, checkpoint or
client changed. Labels: *native probe* = `civ2.bak` run under Unicorn; *static* = read in the disassembly; *engine run* = our Rust.

Next eligible entry after W05: rank 1 (S02) is a scenario family, rank 3 is C06, and its open piece, the purchase phase, is one block of
one native routine. The track ends there.

## Integration levels (owner's supplementary rules, 1)

| | W05 pollution and warming | C06 computer purchase phase |
| --- | --- | --- |
| A specification identified | yes | yes |
| B original behaviour established | yes, native probe; the order of calls in the turn is a static reading | yes, native probe of the block; the producers of three inputs are not decoded |
| C independent Rust kernel | yes, `engine::pollution` | yes, `engine::ai_purchase` |
| D kernel checked against original execution | yes, 2,000 contexts | yes, 2,000 contexts |
| E called by the engine | **no** | **no** |
| F exercised in an ordinary turn or game | **no** | **no** |
| G exposed in the client | **no** | not applicable (computer civs) |
| Production caller | `run_city_phase` (city, tally), `finish_round` (pressure, terrain) | `production_step`, computer civs |
| Missing | the counters' place in the world, save import and checkpoint | landmass policy, wonder groups, the humans' fewest and most |
| Would wiring change default behaviour | yes: play and the random sequence | yes: computer civs spend gold |
| Smallest wiring task | hold `Warming` in the world and the checkpoint, then the call in `finish_round`; with no polluted tile it does nothing visible | decode the producers of the three inputs |
| Issue | #23 (epic; none of its own) | #792 for the pair; the wiring is track E |

## What the references contributed (supplementary rules, 6)

* **Cleanroom**: the list of rules to test and their boundary values (the risk limit 255, the pressure's equality at 12, the doubled
  sea directions, the reversed clamp of the purchase), the names of buildings, advances and flags, and the MGE entry points. Everything that
  the two editions share was as it says. Leads that are wrong for ToT, being MGE's: one set of counters, pollution tested by the bit
  `0x80` alone, the fallout draw, no impassable terrain, and the first wonder's number.
* **Reconstruction**: nothing; it was not opened.
* **Existing Rust**: the neighbour and city-radius tables, `offset_tile`, `city_at` and `CrtRand` held in these contexts. `nuclear.rs` was
  found wrong (below).

## Wiring left (nothing below is done)

### Pollution and warming (W05)

1. **State.** `Warming` (a live copy, the current map, one `Counters` per map) needs a home beside `WorldState`. The original keeps it in
   the saved game block: live bytes at save offsets 690 (pressure) and 691 (times warmed), words at 692 (tally) and 694 (polluted tiles);
   per map 984, 988 (bytes), 992, 1000 (words), four each. *Static*: the block is the one the loader puts at `0x607638` (save 652); none
   of the installation's 46 readable saves holds a non-zero value, so no file confirms the offsets. Four saves of `Scenario/china` have 27
   polluted tiles on their second map and a counter of 0, so an import must read the counter, not count tiles.
   A checkpoint must carry the counters too: **a checkpoint format change, which this track may not make.** *(Corrected 2026-12-24: checkpoints replay orders and
   store no world state, so no format change is needed; the counters belong in `WorldState` and its checksum.)*
2. **City phase** (`city_phase.rs`, `run_city_phase`). Order, *static* at `0x4cb2d3..0x4cb6ec`: production, unit support, the totals
   again, disorder, research, then for a human civ's city `0x4ca17c`, then the upkeep. So call `city_pollution(index, intensity, ..)`
   between `add_research` and `process_city_treasury`, when `human_mask` has the owner, with `pollution_intensity` taken at the second
   `refresh_city_totals`; add `counted` to `live.polluted` (wrapping).
3. **Computer cities.** The flag `0x5d75a8` is on around that second totals pass only (`0x4cb2ee`..`0x4cb792`), so add
   `tally_pollution(index)` to `live.tally` once there. Whether later steps of the phase run a further pass was not traced.
4. **Round close** (`turn.rs`, `finish_round`). `0x4702fc`: when the turn is not 0, power, then warming, then the turn number. So call
   `global_warming` between `refresh_power` and `advance_turn`.
5. **Clean-up and pillage.** `terrain_work.rs` job 9 must lower `live.polluted` by one when the tile was `& 0x82 == 0x80` (`0x4a2e87`).
   A nuclear blast must add `Blast::fallout`.
6. **Inputs.** `impassable`: bit `t` for each `@TERRAIN` row whose field 15 is `yes` (as `connections.rs` reads it). `message`: the option
   bit `0x100` of `0x607642`. `Watch::quiet`: a game that plays itself.
7. **Score.** `victory.rs` counts polluted tiles and passes 0 for computer cities' pollution; with the counters it can pass both.
8. **Clients.** Notices `POLLUTION`, `CHERNOBYL`, `FEARWARMING`, `GLOBALWARMING`; the redraw lists are in the results.

**What the player would see:** a human civ's industrial cities start polluting tiles near them; a Nuclear Plant in a city in disorder can
melt down, halving the cities around it; in long games coasts turn to swamp and jungle and lose their irrigation and mines. Random draws
move: every human city takes at least one draw a turn from `combat_rng` (unless its advances and the difficulty rule it out), so
**recorded games replay differently** once this is on. The computer civs' cities never pollute (*static*: `0x4cb6ca`).

### Computer purchase phase (C06)

It belongs at the end of `production_step` for a computer civ, before the unit support (`0x4c821f`, inside `0x4c6208`). It waits for the
owner's decision on AI wiring (track E) and for three inputs the engine does not hold: the civ's landmass policy `0x5f7270`, its wonders
per group of seven `0x5f68bf`, and the human civs' fewest and most per group `0x6287e8`/`0x6287ec`. Their producers are not decoded.
**What the player would see:** computer civs spend gold on wonders, spaceship parts, defenders and Palaces, and finish them sooner.

## For the orchestrator

* **Defect in `crates/engine/src/nuclear.rs` (not this track's file), worth an issue.** `blast_tile` rebuilds `map.road` from bit `0x04`
  and `map.rail` from bit `0x08`. In the engine's map (`lib.rs`, `terrain_work.rs`) those are irrigation and mine; road is `0x10`, rail
  `0x20`. *Engine run*: after `detonate` over tiles with `0x14` (road and irrigation), four of the eight tiles hit keep the road
  bit in `improvements` but have `map.road == false`. The native bytes are right; only the two mirrors are wrong. The section's text and names
  ("clears the rail", "the road") carry the same mix-up: `0x20` is the rail, `0x08` the mine, `0x04` the irrigation.
* **Same file, smaller.** The original leaves an impassable land tile without fallout (`0x570e21`; *native probe*,
  `pollution.json` `impassable_blast`); `nuclear.rs` states "ocean only" as engine policy. `pollution.rs` has the exact version
  (`blast_tiles_around`); the two could become one.
* `docs/scenario-engine-baseline.json` is stale because of `lib.rs` (two `pub mod` lines), and
  `test_scenario_inventory.py` fails until it is refreshed.

## `docs/evidence/README.md`

### Pollution and global warming (W05, #23)

`tools/pollution_check.py` executes six routines of the unpatched `civ2.bak` on synthetic maps, 2,000 contexts in all:

| Contexts | Routine | What it settles |
| --- | --- | --- |
| 300 `shield` | `0x4c3919(city)` | the pollution intensity `0x653804` |
| 800 `city` | `0x4ca17c(city)`, with `0x570aba` and `0x570b62` | risk, candidate tile, placement, meltdown and its blast |
| 150 `tally` | `0x4c109f(city)` | the polluted tiles a computer civ's city adds to `0x607660` |
| 350 `update` | `0x46fa3e()`, with the map switch `0x56e2c3` | the warming pressure on one to four maps |
| 100 `warm` | `0x46fa3e()` with `0x46f6a7` | the same on one map, terrain included |
| 300 `terrain` | `0x46f6a7(severity, map)` | the terrain pass |

Run unchanged: the tile and city accessors and setters, the improvement, advance and wonder tests, the clamps and the CRT `rand()`
(seeded; its state after the call is compared). Replaced: notices, view and window calls, redraws, the blast's animation, the picture
loop of the map switch and, in `shield`, the waste stage after the intensity is stored.

* **Intensity**: the shields before waste over 1, 2 (Hydro or Nuclear Plant, Hoover Dam) or 3 (Recycling Center), less 20, or 0 with a
  Solar Plant; plus size x factor / 4. The factor counts Industrialization, Automobile, Mass Production and Plastics; when not 0, one more
  without Sanitation, one less with Environmentalism, one less with a Solar Plant; 0 with Mass Transit. It can be negative.
* **City** (human civs only): `rand() % (256 - advances * difficulty / 2)` must be below twice the intensity; then one of the twenty
  tiles around the city is drawn, and nothing happens when it is off the map, ocean, impassable, a city or airbase, or polluted. A scenario with
  its no-pollution flag sets both numbers to 0 but still draws. Then, in disorder, with a Nuclear Plant and without Fusion Power,
  `rand() % (6 - difficulty) == 0` (always from difficulty 5) melts the plant: tile effects as for a nuclear weapon, no unit dies.
* **Pressure**, per map: `p = polluted - tally + tally / 2`, shared by the human civs (rounded up); the target is
  `2p - 4 x times warmed - Solar Plants on the map`; the pressure moves one step towards it, stays in 0..99, warns at 12 when `p > 6`
  and warms the map above 16, back to 0.
* **A native quirk with several maps**: the map switch before a notice writes the old live counters over the step just made on the map
  that was current, so that map loses the step (and, if it had just warmed, the count of it).
* **Terrain**: a desert, plains, grassland or forest tile whose sea neighbours count at least `7 - severity` (four of the eight
  directions count twice) becomes swamp, forest jungle, and loses irrigation and mine; otherwise tiles with
  `(3x - 3y) & 7 == severity` dry to desert or plains. An unowned tile it changes gets owner 0.

*Static*: the order of these calls in the turn, and the arguments of the drying branch's setters, which are passed in another order than
the coast's (the current map where the map belongs). The only caller switches to the map first, so both are the same map there.

`engine::pollution` replays all contexts (`native_*` tests). Mutations: 81 of 81 killed.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/pollution_check.py --report docs/evidence/pollution.json \
  --vectors docs/evidence/pollution-vectors.txt
```

**Both originals** (`tools/pollution_editions_check.py`; *native probe*): the same contexts in MGE 5.4.0f, Patch 3, stored in track P's
case format as `pollution-editions-<case>.json`. Verified shared: `intensity` (300), `pressure` (149, one map), `pressure-and-terrain`
(100), `terrain` (300). Divergent: `blast-fallout` (ToT pollutes every land tile of a blast, MGE spares each on `rand() % 3 == 0`; 98
of 100 blasts differ), `tally` (25 of 150: ToT takes flags `& 0x82 == 0x80` for pollution, MGE the bit `0x80` alone) and `city` (173 of
800: 158 contain a blast, 15 agree once impassable terrain and flags `0x82` are taken out). ToT counts per map, MGE has one set.

### Computer purchase phase (C06, #792)

`tools/ai_purchase_check.py` executes the block `0x4c821f..0x4c8b58` of the city production routine `0x4c6208` with the routine's frame
supplied: 2,000 contexts. Run unchanged: the landmass `0x5701fc`, the occupant `0x57054f`, the clamp `0x566a30`. Answered by the case and
recorded: the production chooser `0x434d81(city, 99)`, asked when the city is empty or lost a defender (flag `0x20`), the spaceship test
`0x487cfd` and the space-race test `0x5537c9`.

* The budget is a share of the civ's gold; later rules replace earlier ones: 1/64 for a unit whose role is the landmass policy (0, 1 or 4)
  when shields came in; for a wonder 1/64 behind the humans in its group of seven, 1/128 level, 1/256 ahead, doubled from 2,500 gold;
  1/128 for a spaceship part or Capitalization when a human has a ship, doubled in a space race; 1/8 for a started improvement in disorder, a
  started unit in an undefended city or a started Palace; 1/16 for a started Nuclear Missile when the civ has none. Above 2,000 gold, 1/512 more.
* It is cut to what the item still needs. **An overfull box is cut back and paid for**: the clamp's lower bound is the budget.
* One gold per shield, less `difficulty x shields / 10 / (8 - rank)`; when richer than the civ in `0x607771`, half of that
  from 1,000 gold and none from 2,000.

`engine::ai_purchase` replays them (`native_ai_purchase_vectors`). Mutations: 43 of 44 killed, one equivalent. The block in MGE
(`0x4ee5eb..0x4eeecf`, `tools/ai_purchase_editions_check.py`, `ai-purchase-editions.json`, track P's format) gave the same result in all 1,841 shared
contexts, with the improvement numbers from ToT's 36th on one lower. Left out: 159 contexts with an item MGE lacks.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/ai_purchase_check.py --report docs/evidence/ai-purchase.json \
  --vectors docs/evidence/ai-purchase-vectors.txt
```

## `docs/evidence/mutations/README.md`

| `pollution.json` | `crates/engine/src/pollution.rs` | `pollution` | 81 |
| `ai-purchase.json` | `crates/engine/src/ai_purchase.rs` | `ai_purchase` | 44 |

The computer purchase's equivalent (`ai-purchase.json`): `space-ship`, the spaceship rule adding to the budget instead of replacing it. The budget is
always 0 there: the rule before it needs a unit, the wonder rule an improvement from 40 on, and this rule improvements 36 to 39.

## `docs/evidence/openciv2-crosswalk.json`

Row W05, `totengine`:

* `basis`: "pollution intensity, placement, meltdown, the computer cities' tally, the warming pressure and the terrain pass are ported as native-checked kernels (2,000 contexts) that the turn does not call yet; the clean-up order works"
* `difference_note`: "native probe of both originals: intensity, pressure and terrain agree; ToT's blast always leaves fallout where MGE draws for it, ToT's pollution test excludes flags 0x82, refuses impassable terrain and counts per map"
* `evidence`: add "docs/evidence/README.md#Pollution and global warming (W05, #23)", "docs/evidence/pollution.json", the seven "docs/evidence/pollution-editions-*.json"
* `modules`: add "crates/engine/src/pollution.rs"; `probes_and_tests`: add "tools/pollution_check.py", "tools/pollution_editions_check.py"
* `issues`: 23; `evidence_quality`: "native-probe"; `implementation`: "partial" until it is wired
* `required_verification`: "none for the rules; the turn wiring and the counters' saved state"; `tot_difference`: "known-divergent"

Row C06, `totengine`:

* `basis`: replace "ai.rs issues no purchase order, so the AI purchase phase does not exist" by "the AI purchase phase is a native-checked kernel (2,000 contexts) that the built-in AI does not call"
* `evidence`: add "docs/evidence/README.md#Computer purchase phase (C06, #792)", "docs/evidence/ai-purchase.json", "docs/evidence/ai-purchase-editions.json"
* `modules`: add "crates/engine/src/ai_purchase.rs"; `probes_and_tests`: add "tools/ai_purchase_check.py", "tools/ai_purchase_editions_check.py"
* `required_verification`: "the paired probe extended to buying, selling and completion; the purchase phase is done"

`ranked_opportunities`: rank 2's `why` ("a core rule is absent") and `benefit` ("today only clean-up exists") need the same update.

## For track P (paired results)

The records are in the format of `tools/edition_case_check.py` as of track P's branch at `7f59d679`, which accepts all eight. That file is not in
this branch, so **the two `*_editions_check.py` probes write a record only after track P is merged** (they say so when it is missing). P's
default glob is `docs/evidence/editions/case-*.json`; these files lie in `docs/evidence/`, where this track may write.

| Rule | ToT | MGE | Result |
| --- | --- | --- | --- |
| Pollution intensity | `0x4c3919` | `0x4e9c14` | same, 300 of 300 |
| Warming pressure, one map | `0x46fa3e` | `0x486c2e` | same, 149 of 149, and 100 of 100 with terrain |
| Warming terrain | `0x46f6a7` | `0x4868fb` | same, 300 of 300 |
| City pollution and meltdown | `0x4ca17c` | `0x4efd44` | 627 of 800 the same; 15 differ by impassable terrain or flags `0x82`, 158 contain a blast |
| Blast tile effects | `0x570b62` | `0x5b9179` | differ: MGE draws `rand() % 3` for the fallout (`0x5b93e8`) |
| Computer cities' tally | `0x4c109f` | `0x4e7641` | 125 of 150 the same, the rest by flags `0x82` |
| Computer purchase phase | `0x4c821f` | `0x4ee5eb` | same, 1,841 of 1,841 |

## `CHANGELOG.md` (under `[Unreleased]`, research infrastructure)

- **Pollution and global warming, and the computer civs' purchases, are decoded and ported as kernels** (#23, #792): 2,000 native contexts of `civ2.bak` each, compared with MGE. Nothing calls them yet, so no game changes.

## `Makefile` (`py_compile` list)

`tools/pollution_check.py tools/pollution_editions_check.py tools/ai_purchase_check.py tools/ai_purchase_editions_check.py`

## `docs/ui/coverage-matrix.md`, row `MECH/Pollution and global warming`

partial | clean-up in `engine::terrain_work`; generation, meltdown and warming in `engine::pollution`, native-checked, not wired | evidence
§Pollution and global warming | — | [#23](https://github.com/diegoami/totengine/issues/23)

## `AGENTS.md`

`engine::pollution` (W05) and `engine::ai_purchase` (C06's computer purchase phase) are native-checked and **not wired**: the first waits for
saved state and a checkpoint field, the second for the owner's AI decision and three undecoded inputs.
