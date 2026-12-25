# Track X slice 4, production effects (#119)

## Implementation and evidence

`engine::original_production::effects` has two independent entry points. `ring` reports the weighted ocean tiles, foreign stack count, farmland, nearest-port distance and any irrigation gift. `after_defence` reports the ordered sales, their gold, a possible airlift and its interceptions, and the city-slot counter that reaches scoring. The effects describe callers' future actions. The simulation has no call to either entry point.

The native probe enters `0x47e704` for the ring and `0x47fc61` for the post-defence effects, stopping at census and scoring respectively. The frames use synthetic cities and units, the original's recalculation, and deliberate inputs at the two seams. The original applies the writes and consumes the gameplay RNG. The harness records the notice without showing a window. The replay receives the original's answers for the nearest-port, irrigation, stack, active-wonder, movement and distance queries.

The original gave 229 gifts across 512 ring contexts. Across 1,024 post-defence contexts it sold buildings in 664 and airlifted a unit in 850. The lifts include 311 units shot down, 497 that survived an attack and 42 that flew without interception. The original scanned the transporter in 127 contexts.

Branch coverage is 42/44 for the ring, 18/18 for sales, 66/68 for airlift and 15/64 for the transporter. The two unobserved ring branches require an inconsistent tile marker and unit stack. The two unobserved airlift branches require a city or fighter on another map. The remaining transporter branches follow its cross-map test.

Static reading and the native replay distinguish a last eligible tile from the first plains resource, which ends the gift search. The selected tile is checked for visibility only after that search. The original gift adds irrigation and, off a river, a road. The ocean, stack and farmland counts continue even after the gift search stops.

Sales check four improvements in order and credit the original cost byte times the cached shield row. The original queries the receiving city's airport, current civilization and policy before looking for a donor. The first donor whose stack passes the preconditions ends the search, even if none of its units has the requested role. The native old `-0x270` slot initially comes from the census. Airlift may leave the donor's slot there. An eligible single-map transporter scan visits the slots and leaves the city-slot count there without a transfer. This value is an input to later Palace, Granary and Offshore Platform scoring. It may name a slot different from the one whose production was queried.

A successful lift spends a unit's movement and sets both cities' airport-used flags before moving the unit. Human fighters at war with the receiving owner are considered in slot order and may intercept in range of either end. The replay compares fighter slot, inclusive RNG bounds, result, final gameplay RNG and notice. A zero result deletes the arriving unit and ends the draws. The city flags remain set after the loss. Translating native move, wake and delete operations to world changes is later integration work.

Network games, space race and multiple maps return named kernel errors. No Wine, MGE or OpenCiv2 reference runs informed the evidence. The two OpenCiv2 references contributed no routines or expected values.

| Level | Result |
| --- | --- |
| A. Specification identified | The ring, sales, airlift and transporter ranges in the Track X production map. |
| B. Original behavior established | Native on the covered single-map cases. Multi-map transfer is outside the kernel. |
| C. Independent Rust kernel | Ring summaries and declarative sales and airlift effects. |
| D. Compared against the original | The numeric report and vectors record the comparisons, observed effects and remaining branch outcomes. |
| E. Called by the engine | No. Slice 10 consumes the kernels in sequence. |
| F. Exercised in ordinary play | No. Slice 11 prepares state and slice 12 is the separate gameplay integration decision. |
| G. Exposed in either client | No. |

The intended caller is the production wrapper for the experimental policy. It needs the map and stack adapter, a checked application of the selected writes, and the original draw order preserved across the whole chooser. The default policies keep their existing production.

## Registry entries

### `docs/evidence/README.md`

`original-production-effects.json` and `original-production-effects-vectors.txt` cover the ring gift, sales, airlift and interception order, and the carried city-slot counter. Run `tools/original_production_effects_check.py --check docs/evidence` with the original fixture and the probe Python.

### `docs/evidence/mutations/README.md`

Register `original-production-effects.json` under `mutations/` with `crates/engine/src/original_production/effects.rs` and test filter `native_production_effects`. The Rust replay and refusal tests killed all 67 mutations.

### `Makefile`

Add `tools/original_production_effects_check.py` to `py_compile`.

### `AGENTS.md` and `docs/tracks/STATUS.md`

Record the unwired Track X slice 4 kernel, evidence and exact gates. The implementation uses the existing scenario baseline pins and has no player-facing changelog entry.
