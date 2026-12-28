# What ToTPP mends without being asked (correction 524288)

`totpp::UNASKED`, `crates/engine/src/totpp/unasked.rs`: `TakeTechnology`, `PikemenFlag`, `ModifyReputation`, `GlobalWarming`, `CityWorkingTiles` and `ShipDisband`, in a new game of a scenario whose rules have a row that differs from the original, while "ToTPP rules" is on. What each does and what was left out stands in [docs/totpp.md](../../totpp.md), section 5.

**Evidence, native.** `tools/totpp_unasked_check.py` runs the original with the library's own patches in it, and without where the two are compared (`totpp-unasked-vectors.txt`, 1,498 lines):

| Part | Contexts | Other than the original |
| --- | ---: | ---: |
| battles against the Pikemen flag | 360 | 20 |
| terrain passes of the warming | 240 | 86 |
| squares of two cities near the date line | 384 | 115 |
| advances taken away | 200 | 92 |
| lines of MODIFYREPUTATION | 14 | 4 |
| ships disbanded at sea | 300 | |

All are replayed by `totpp::unasked::tests`. The ship's cargo is what `WorldState::select_cargo` already takes along when a ship sails.

**Judged otherwise than first reported:** `Fertility` changes nothing in a scenario, for the pass runs only when a map is generated or loaded as a plain map. It is not built.

**Known difference, in every game:** our reader of events takes `modifier=+5`, which the original refuses. No scenario installed here writes a plus sign.

## Texts for the shared registries

**docs/evidence/README.md**

> [`totpp-unasked.json`](totpp-unasked.json) (`tools/totpp_unasked_check.py`): what ToTPP mends without being asked, in the original with its patches. [Fragment](../tracks/fragments/totpp-unasked.md).

**docs/evidence/mutations/README.md**

> `totpp-unasked.json` (`crates/engine/src/totpp/unasked.rs`, test filter `unasked`): 2; `totpp-unasked-effects.json` (`crates/engine/src/effects.rs`, same filter): 3; `totpp-unasked-warming.json` (`crates/engine/src/pollution.rs`): 1; `totpp-unasked-squares.json` (`crates/engine/src/workers.rs`): 1; `totpp-unasked-battles.json` (`crates/engine/src/combat.rs`): 1; `totpp-unasked-ships.json` (`crates/engine/src/losses.rs`): 1. All noticed.

**CHANGELOG.md**, Added

> Scenarios made for ToTPP also get what ToTPP mends everywhere: an advance taken away is no longer counted, the Pikemen flag holds against hurt riders, two cities across the date line share no square, global warming counts the sea rightly, events may lower a reputation, and a disbanded ship takes only its cargo along.

**Makefile**, `py_compile`: `tools/totpp_unasked_check.py`. **AGENTS.md**, bits of `corrections`: 524288 is `totpp::UNASKED`.
