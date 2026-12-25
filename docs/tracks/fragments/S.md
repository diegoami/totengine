# Track S fragment: small confirmed defects

Slices 1 (#800) and 2 (#804), applied; slice 3 (#799) is at the end, with its own registry texts. Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1)
run under Unicorn; *static* = read in its disassembly; *engine run* / *engine reading* = our Rust run / read. No original game was run.

## Slice 1: a nuclear blast (#800)

* **The claim holds.** `nuclear.rs` rebuilt `map.road` from `0x04` (irrigation) and `map.rail` from `0x08` (mine). *Native probe and static*
  (`0x570b62`): the three draws clear `0x20`, `0x08` and `0x04`; nothing writes `0x10`, so a road always survives a blast. Fixed, with
  the constants and the module text. Two tests failed before the fix: the 2,000 old contexts, which now compare both maps on every tile hit, and
  `a_blast_keeps_the_road_and_rail_maps_with_their_bits`.
* **Impassable land: the native rule is used.** `0x570e21` asks `0x5706e4` (landing table `0x66f8c6` is -2) and skips the fallout `0x570aba`.
  *Native probe*, `tools/nuclear_impassable_check.py`: the whole blast `0x540a13`, 1,000 contexts with random closed terrains; of 1,441 closed land
  tiles hit, the 1,079 clean ones stay clean and the 362 polluted ones stay polluted; all 1,853 open ones end polluted.
* **One function.** `detonate` takes the rules and calls `engine::pollution::blast_tiles_around`; the second copy is gone. Closed terrain is
  `@TERRAIN` field 15 = `yes`, as `connections.rs` reads it.
* **Files beyond the brief**, approved by the orchestrator: `air.rs` (`missile_strike` passes its `rules`), `diplomat.rs` (`plant_nuclear` gets
  them), `pollution.rs` (`blast_tiles_around` is `pub(crate)`, its doc).

## Slice 2: waste while a city builds the only Palace (#804)

* **The claim holds.** `0x4c3c9e..0x4c3d17`: no waste for civ 0, governments 6 and 4, and when the city's item is -1 while `0x653880` is
  negative. `0x4c13fe` sets that word to another living city of the same owner that has a Palace. So the city's own Palace does not count, nor
  a razed city's, nor another civ's; one on another map does (*native probe*), and so does one at distance 32 or more (*static*, `0x4c1592`).
* *Native probe*, `tools/palace_waste_check.py`: 1,000 authored worlds through the original's own city totals, no call replaced. The Rust
  replay has 196 mismatches without the exemption and none with it (contexts set aside: below, finding 1).

## Integration levels (owner's supplementary rules, 1)

| | #800 blast | #804 waste |
| --- | --- | --- |
| A specification identified | partly: W05 covers the meltdown's tile effects; none was consulted | yes, C03 (track P's record) |
| B original behaviour established | yes, native probe | yes, native probe |
| C independent Rust | yes, `pollution::blast_tiles_around` | yes, `WorldState::city_output` |
| D checked against original execution | yes, 2,000 + 1,000 contexts | yes, 1,000 contexts, and the 312 + 140 stored totals still match |
| E called by the engine | yes: a missile's strike, Plant Nuclear Device | yes: production, finance, city phase, clients |
| F exercised in an ordinary turn or game | partly: through `missile_strike`, the mission handler and `move_unit_with_routes` in tests; no played game | partly: the existing campaign tests call it; none was checked to build a Palace |
| G exposed in the client | yes, by the existing orders; nothing new to show | yes, the city window's numbers |

The references contributed nothing new here; track P's C03 record gave the address and the condition of slice 2.

## Findings, not fixed (outside these slices)

1. **Two Palaces in one civ, under Communism.** *Native probe* (five contexts, which the Rust test counts apart; three differ) and *static* (`0x4c1771`): a city with
   its own Palace takes its connection from the *other* Palace city; `capital_connection` answers from the city's own. Waste differs by one to four shields there.
2. **A razed capital still counts as one for distance.** *Static*: `0x4c13fe` skips slots with a zero id (`0x4c14b4`). *Engine reading*:
   `capital_distance` does not, and `destroy_surface_city` leaves owner and buildings in the slot. The missing test also makes a Palace on
   another map count, which is right, so the fix is `city_id != 0 || map_id != 0`. Worth an issue; it changes corruption and waste.
3. **Tiles beyond the edge of a flat map.** *Native probe*: worth nothing. `tile_yield` always wraps. The engine's worker assignment refuses
   such tiles on a flat map, so only an imported worked bit could show it.
4. `tools/edition_corruption_check.py` (track P) holds a transcription of the *old* `city_output`, so its case still reports 14 engine
   differences. The case re-derives; the text is now out of date.
5. `tools/nuclear_check.py` and `docs/evidence/nuclear.json` (its `scope`) call bits 8 and 4 "rails/roads"; they are mine and irrigation.

## `docs/evidence/README.md`

In "Nuclear detonation", replace the sentence on the draws and the one on the landing table with:

> then `rand() & 1` clears the railroad `0x20`; with mine (`0x08`) and irrigation (`0x04`) both present (farmland) one draw clears the mine, else
> one draw clears the mine and one the irrigation; the road `0x10` always stays. Land the rules close to all units (`0x5706e4`, asked at
> `0x570e21`) gets no fallout: `tools/nuclear_impassable_check.py`, 1,000 contexts, `nuclear-impassable-vectors.txt` (#800).

In "T1-4 city totals", after the **Waste** line, add:

> No waste is charged in a city whose item is a Palace (-1) while no other living city of its civ has one (`0x4c3cf9..0x4c3d17`):
> `tools/palace_waste_check.py`, 1,000 authored contexts, `palace-waste-vectors.txt` (#804).

## `docs/evidence/mutations/README.md`

| `nuclear-blast.json` | `crates/engine/src/nuclear.rs` | `nuclear::` | 21 |
| `palace-waste.json` | `crates/engine/src/yields.rs` | `yields::` | 19 |

The ten `blast-*` entries of `pollution.json` were also run with the filter `nuclear::`: all ten killed.

## `CHANGELOG.md` (Unreleased)

- **Nuclear blasts** (#800): a road or railroad that survives a blast keeps working for movement, and a blasted irrigated or mined tile no longer
  acts as one. Land that a scenario's rules close to all units gets no fallout, as in the original.
- **Rebuilding the Palace** (#804): a city that builds its civilization's only Palace loses no shields to waste, as in the original.

## `Makefile` (`py_compile` list)

`tools/nuclear_impassable_check.py tools/palace_waste_check.py`

## `docs/scenario-engine-baseline.json`

No file pinned there changed in these two slices.

# Slice 3: NOSCHISM prevents the civil war (#799)

* **The way taken: the event engine is handed down** (`occupy_city`, `paradrop`, `capture_city`, `capital_phase_with_events`), so the original's order holds:
  the gate and the events' actions at `0x53cc00`, then the loot (`0x53cc52`), then the Palace; CITYTAKEN last. Fragment Q's second way was not needed.
* *Native probe*, `tools/no_schism_capture_check.py`: `0x53c765` up to `0x53d2ee` with an events file read by the original's own parser. 1,500 captures; 590 ask the
  gate, 353 are prevented, 237 go on to the war; the loot sees the treasuries the actions leave. This was only static in fragment Q.
* **New from the probe:** after a prevented war no Palace is bought, and the victim's central city gets the production byte `+0x3b` = -1, a Palace (346 of
  353; the rest have no other city). `capital.rs` called this "a byte the world lacks"; it is `City::building`. It is applied after a prevented war only.
* **Ways into a capture.** Step (human, `builtin-1`), paradrop and `original-units-1` go through `apply_order` and ask; each has a test. **Inciting cannot reach the
  gate**: `0x4a4d03` refuses a thief within one tile of the victim's Palace, and the thief stands next to the city. So `capture_for_incite` passes no events.
* **Engine policy:** when the event's own CHANGETERRAIN destroys the captured city, the capture ends as razed, without loot. The original goes on with the freed record.
* **Unchanged:** games without events, and scenarios with no event for the victim, end with the same checksum (`events_of_other_kinds_change_nothing`).
* **What a player sees:** in Midgard, Fantasy, Fall of Rome, AE 1200 BC, Constantine and Hannibal part 2, taking a computer civ's capital no longer splits it (tested with
  their own event files on an authored map).

| Integration level | #799 |
| --- | --- |
| A specification identified | partly: `Macro.txt`; no OpenCiv2 text was consulted |
| B original behaviour established | yes, native probe |
| C independent Rust | yes, `engine::no_schism`, `EventEngine::no_schism` |
| D checked against original execution | yes, 1,535 texts and 1,500 captures |
| E called by the engine | yes, `WorldState::capital_phase_with_events` |
| F exercised in an ordinary turn or game | partly: through `apply_order` and the unit AI in tests; no played scenario |
| G exposed in the client | yes: the events' texts come through the ordinary log; the preflight no longer lists the gap |

## Findings of slice 3, not fixed

1. **A war that finds no room for a new civ** also answers 0, so the original marks the central city to build a Palace there too (*static*, `0x53cc08`, `0x53d2e6`).
   The engine does not: it would change games without events.
2. **The loot after a real civil war.** *Static*: `0x53cc52` stands after the war; `capture_city` works the loot out before it, from the
   undivided treasury and population. It would change games without events.
3. **CHANGEMONEY has an upper limit of 30,000 gold** (*native probe*, `no-schism-vectors.txt`); `effects.rs` has only the lower one.

## `docs/evidence/README.md` (slice 3)

In "NOSCHISM and the civil war's gate", replace "**Not wired.**" with:

> Wired since #799: `WorldState::capital_phase_with_events`. `tools/no_schism_capture_check.py` runs the capture routine `0x53c765` up to `0x53d2ee` with an
> events file read by the original's parser (1,500 captures, 590 ask the gate, 353 prevented). Order: treaty bits, the gate and the events' actions
> (`0x53cc00`), the loot (`0x53cc52`). After a prevented war no Palace is bought and the victim's central city `0x53b6ba` starts one (`0x53d2e6`). A capital
> cannot be incited (`0x4a4d03`), so only a step and a paradrop reach the gate. Replaced: the war after its gate, MAKEAGGRESSION, notices, the player flags.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/no_schism_capture_check.py --report docs/evidence/no-schism-capture.json --vectors docs/evidence/no-schism-capture-vectors.txt
```

## `docs/evidence/mutations/README.md` (slice 3)

| `no-schism-capture.json` | `crates/engine/src/capital.rs` | `no_schism` | 15 |
| `no-schism-events.json` | `crates/engine/src/events.rs` | `no_schism` | 9 |
| `no-schism-effects.json` | `crates/engine/src/effects.rs` | `no_schism` | 2 |
| `no-schism-routes.json` | `crates/engine/src/capture.rs` | `no_schism` | 5 |

## `CHANGELOG.md` (Unreleased, slice 3)

- **Scenarios can forbid civil wars** (#799): a NOSCHISM event now prevents the split of a computer civilization that loses its capital, and its actions run, as in the
  original. Six installed scenarios use it. Games without such an event do not change. Replaces the two entries that say it is not applied.

## `Makefile` (`py_compile` list, slice 3)

`tools/no_schism_capture_check.py`

## `AGENTS.md` and `docs/evidence/tot-extensions.md`

`engine::no_schism` is called now (#799): take it off the list of kernels nothing calls, and off "BRIBEUNIT, NEGOTIATION, several actions" as an open trigger.

## `docs/scenario-engine-baseline.json` (slice 3)

Stale because of `events.rs`, `effects.rs`, `player.rs` and `scenario.rs`. Not refreshed. `triggers.NOSCHISM` can be added (`modelled_subset`, params `defender`): "civ2.bak 0x4d38ef, asked at
0x53cc00: prevents the civil war of a computer civ that loses its capital; actions run there, JUSTONCE and DELAY as elsewhere, @AND not asked."
