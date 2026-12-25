# Track X slice 9, production unit scoring (#119)

## Implementation and evidence

`engine::original_production::units` scores eligible units of roles 0–5 in slot order. Inputs include the preceding chooser's census, defence and city-total values, the observer's eligibility answer, cached civilization counts and the city's sea lookup. The kernel produces the updated overall choice and the separate unit recommendation, with a named early return at the 512-unit ceiling. It does not update the production tables or call the simulation.

The native probe enters `0x484a01` and stops at `0x485fba` or the early return at `0x4862e9`. It uses original city recalculation and optional seam controls on synthetic single-map contexts. The original runs its eligibility and other callees without substitutions. The Rust fixture uses the resulting answers and checks eligibility query order, the count gate, intermediate points at all five scoring seams, the final score, and the outgoing choice records. The native run observed zero writes outside its stack and zero random draws.

The probe scored 15,807 candidates across 1,536 contexts and reached 298 of 302 branch ways. It observed 32 ceiling returns, including 16 Capitalization fallbacks, and 67 defence overrides of the overall choice.

Static reading and the replay distinguish local `2 × queued + present` from nonland pressure, which scales the global counts by regional military and the caller's total units. The fantasy variant uses local counts for some air roles. Unit type 42 can pass the native eligibility call and is then rejected by scoring. A missile changes role after counting, so its original role can affect earlier gates. The sea path checks coast and the sea identifier, then requires two touching landmasses or enough sea tiles for a non-transport. Role-specific adjustments happen before the cost, strength and movement weighting. The final support and defender adjustments use the cached city totals.

A tie preserves each best record. A building choice can still be replaced by a higher-scored unit when the defence conditions allow it. The separate unit recommendation keeps the lowest score. At the military ceiling an empty overall choice becomes Capitalization and the routine skips the unit loop and the ordinary final choice step.

The four uncovered ways inside the unit range have upstream guards. `48556b->485571` requires a ship in a city whose coast flag made unit eligibility fail. `4855d1->4855d7` requires sea 63 after the earlier sea-63 exclusion. `4857fc->485802` requires a settler to pass the earlier size-two gate with a smaller city. `485d14->485ec5` requires a role above 5 after the initial role cutoff and after an optional change to role 0.

Network games, space race and multiple maps return named kernel errors. No Wine, MGE or OpenCiv2 reference runs informed the evidence. Neither OpenCiv2 reference contributed code or expected values.

| Level | Result |
| --- | --- |
| A. Specification identified | The unit range and its seams in the Track X production map. |
| B. Original behavior established | Native on the covered single-map cases, with the four untouched ways described above. |
| C. Independent Rust kernel | Unit candidate gates, points, weighted scores and both best records. |
| D. Compared against the original | The numeric report and vectors record the comparisons, outcomes and branch coverage. |
| E. Called by the engine | No. Slice 10 runs the kernels in sequence. |
| F. Exercised in ordinary play | No. Slice 11 prepares state, and slice 12 is a separate gameplay integration decision. |
| G. Exposed in either client | No. |

The intended caller is the production wrapper for the experimental policy. It needs the city and landmass state adapter, including the cached city totals, city flags, per-type queued counts and the sea lookup with its connected landmass count. The current policies keep their existing production.

## Registry entries

### `docs/evidence/README.md`

`original-production-units.json` and `original-production-units-vectors.txt` cover unit roles 0–5, including eligibility query order, intermediate points, candidate scores and both best records. Run `tools/original_production_units_check.py --check docs/evidence` with the original fixture and the probe Python.

### `docs/evidence/mutations/README.md`

Register `original-production-units.json` under `mutations/` with `crates/engine/src/original_production/units.rs` and test filter `native_production_units`. The Rust replay and refusal tests killed all 112 mutations.

### `Makefile`

Add `tools/original_production_units_check.py` to `py_compile`.

### `AGENTS.md` and `docs/tracks/STATUS.md`

Record the unwired Track X slice 9 kernel, evidence and exact gates. The implementation uses the existing scenario baseline pins and has no player-facing changelog entry.
