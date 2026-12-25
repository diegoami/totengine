# Track E8 — composed land-diplomat evidence

Part of #117 and [decision 0010](../../decisions/0010-unit-ai-wiring.md). This slice observes the original land role-6 decision within the full unit AI and replays the role boundary through the existing Rust diplomat kernel.

## Inputs and comparison

**Engine policy.** Start on the 40 × 30 generated surface for seed 3 with four civilizations and the authored E2 campaign rules. The export removes the starting settlers and gives the active computer civilization one authored land diplomat of type 46. The directed cases supply positions, cities, diplomatic words and standing orders. The later cases mark the rival as human and supply government, rank, research, strategy and landmass values to isolate treaty gates. These are authored overlays on a generated surface.

**Projection.** The E2 export supplies ranks, governments, diplomacy, attitudes, the map and its landmass values, city records, and the mover's native order, home and destination bytes. The role-6 overlays also project the research acquired byte at civilization-record `+0x18` and the E3 military and attack-strength tables at `+0x1d0` and `+0x3d0`. The latter supply the role's wants and fears for the current landmass. The probe verifies the mover inputs at role entry after the original prologue.

**Native probe.** Unpatched Test of Time 1.1 (`civ2.bak`) runs in Unicorn from unit AI entry `0x50ee31` through return `0x51b2be`. The probe watches role entry `0x50fe86`, its five land exits, aligned frame writes, orders, mission, destination and ordered calls. The original executes `0x5537c9` and `0x505b1f` directly. A hook at the former routine's return records its result. The disband call `0x56c652(unit, 1)` is observed and returns without removing the unit.

| Land exit | Cases | Native result at the role boundary |
| --- | ---: | --- |
| `0x51b242` | 8 | Issues Go To for the chosen city, including replacement of a standing order |
| `0x51b247` | 1 | Chooses an own city and keeps the original Go To |
| `0x51b24c` | 1 | Finds no city and requests disband |
| `0x51b251` | 1 | Finds no city and keeps Go To to a non-city tile |
| `0x51b25b` | 1 | Keeps Go To to an untreatied foreign city before calling the advisor |

With one own city and one rival city, a computer treaty holder was skipped. For a human treaty holder, the equal-wants-and-fears overlay selected the foreign city at score 102. Lowering wants by one selected the own city at score 99. In a separate pair with actor government 6 and holder rank 6, the acquired-byte gap of 9 selected the own city and a gap of 10 selected the foreign city.

The advisor returned zero on all 15 live calls. No random draws occurred through the role exit. The continuation made 40 draws across 10 cases and returned 0 in 11 cases and 1 for the disband request. The recorded full function sometimes cleared an order that the role had just issued to the unit's own tile.

**Engine run.** Call `WorldState::diplomat_city_choice` with the recorded extent and landmass, the projected frame inputs and the native advisor answer. The replay compares the role exit, its final frame writes, resulting orders and destination, selected target and score, and the reported disband. The native mission `0x53` is compared against the observed native Go To call. The native mission byte and whole-unit return are outside the Rust kernel.

**Campaign observation.** A separate installed-rules census at the E7 candidate `282dd07d` saw type 46 Diplomat in seed 8 from game turn 79, with 83 unit-round observations through the 160-round limit. It used the fixture's `Original/Rules.txt`, a 40 × 30 map, four civilizations, difficulty 2 and `original-units-1`. The [E8 caravan fragment](E8.md) records the census command. The census counts live units at sampled round boundaries. The native vectors are the directed cases described above.

**Scope.** The evidence admits land type 46, surface cities and an active computer diplomat. The ocean exit `0x51b256`, positive spaceship advisor results, spies, destination arrival, diplomacy actions, unit removal and dispatcher integration are outside this slice. Neither OpenCiv2 reference supplied code, positions or expected results.

## Reproduction

Use the unpatched ToT fixture and Unicorn from the cloud setup.

```bash
"$TOTENGINE_PROBES_VENV/bin/python" tools/ai_diplomat_whole_check.py --check
cargo test -p engine --lib diplomat_whole_land_replay
python3 tools/mutation_check.py crates/engine/src/ai_diplomat.rs diplomat_whole_land_replay \
  docs/evidence/mutations/ai-diplomat-whole.json
```

[Native report](../../evidence/ai-diplomat-whole.json) · [Native vectors](../../evidence/ai-diplomat-whole-vectors.txt) · [Mutation list](../../evidence/mutations/ai-diplomat-whole.json)

| Integration level | Result |
| --- | --- |
| A. Specification identified | The role-6 request and its five land exits. |
| B. Original behaviour established | Twelve directed native calls reach the land exits inside the original unit AI. |
| C. Independent Rust kernel | Existing `diplomat_city_choice`. |
| D. Compared against the original | At the land role-6 boundary across all twelve cases. |
| E. Called by the engine | Runtime admission would need the role dispatch, mission, removal and arrival routing through the step executor. |
| F. Exercised through ordinary play | The native decisions run in generated surface overlays. The separate campaign census records a naturally produced unit. |
| G. Exposed in either client | The experimental policy is headless. |

## Registry text

### `docs/evidence/README.md`

> Track E8 composes the land diplomat's role-6 decision inside the original unit AI. [The probe report](ai-diplomat-whole.json) records the directed surface inputs, live advisor results and five land exits. The Rust kernel replays the role boundary, while the mission byte and full-function return are native observations.

### `docs/evidence/mutations/README.md`

| `ai-diplomat-whole.json` | `crates/engine/src/ai_diplomat.rs` | `diplomat_whole_land_replay` | 10 |

### `Makefile`

Add `tools/ai_diplomat_whole_check.py` to the Python probe compile list.

### `AGENTS.md`

> **Composed land diplomat decisions** (Track E8 evidence, #117): the original unit AI reaches all five land role-6 exits on directed surface inputs. The existing Rust diplomat kernel replays the role exit. [Land diplomat evidence](docs/tracks/fragments/E8-diplomat.md) records the cases, inputs and remaining runtime work.

### `docs/tracks/STATUS.md`

> Track E8 land-diplomat evidence observes the live native advisor and replays all five land role-6 exits at the Rust kernel boundary. Runtime wiring has a separate scope.
