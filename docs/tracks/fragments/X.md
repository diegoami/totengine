# Track X fragment: the original's production choices (#119)

Slice 1, the map: documents and a probe. No Rust, no rule, save, checkpoint or client changed. Everything is in
[`docs/evidence/original-production.md`](../../evidence/original-production.md). Labels as there: *native*, *static*, *judgement*.

## Integration levels (owner's supplementary rules, 1)

| | Chooser `0x47e26b` | Wrapper `0x434d81` |
| --- | --- | --- |
| A specification identified | no reference text used; track P's record of A02 was the lead | same |
| B original behaviour established | partly: scores, answers and changes native in 5,808 contexts, 1,360 of 1,448 branch ways; rules read statically | yes: a model gives every byte in 1,374 runs; network and windows not run |
| C independent Rust kernel | **no** | **no** |
| D kernel checked against original execution | no (no kernel) | no |
| E called by the engine | **no** | **no** |
| F exercised in an ordinary turn or game | **no** | **no** |
| G exposed in the client | no | not applicable |
| Production caller | the wrapper | the city phase, `StrategyReport::asks`, the purchase phase, captures, an advance gained |
| Missing | the last computed city's totals, the civ's best production, three city flags, the seas a landmass touches, eligibility | the count of cities building each type kept between passes |
| Would wiring change default behaviour | no, if only `original-units-1` calls it | no |
| Issue | #119 | #119 |

## `docs/evidence/README.md`

> ### The original's production choice, mapped (track X, #119)
>
> `0x47e26b` can be cut into fifteen parts and 14 inner seams: run part by part, with only the declared locals handed on, it gives the same scores, answer, memory and draws as the whole
> routine in 5,808 native contexts (`original-production.md`, `original-production.json`, `original-production-scores.txt`). It uses the totals of the **last computed city**, because
> `0x4c5268(city, 0)` compares its cache with itself. The lowest score wins. `tools/original_production_check.py --check docs/evidence` repeats everything in about two minutes.

**Correct** in "Built-in policy production comparison": those 918 choices, and track P's contexts of A02, were made with city totals of zero (no computation had run before the call). They stay valid regressions.
48 of the 918 (`std1` turns 1 and 10) cannot be repeated from the private fixtures: the saves are not in them.

## `docs/decisions/0010-unit-ai-wiring.md`

* `0x47e26b` has 8,020 instructions; the record says 8,145 (and `docs/remote-handoff.md` 8,632).
* The state list misses `0x5f7370` (the civ's best production, `0x4cb738`), the totals of the last computed city, city flags `0x800`, `0x80000` and `0x200000` for founded cities.

## `docs/tracks/X-original-production.md`

* Eligibility is not there yet: `can_build_unit` and `can_set_production` ask less than `0x49ed55`, `0x49f381` and `0x49f2ab`. It needs a slice of its own.
* Proposed slices 2 to 12: `original-production.md`, "Proposed order".

## `Makefile`

Add `tools/original_production_check.py` to the `py_compile` line that ends with `tools/ai_purchase_editions_check.py`.

## `docs/evidence/mutations/README.md`

Nothing: no kernel yet.

## `CHANGELOG.md`

Nothing a player sees. If the wave is listed: "Mapped the original computer players' production choice, for porting (#119)."
