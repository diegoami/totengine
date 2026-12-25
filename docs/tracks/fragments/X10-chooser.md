# Track X slice 10 chooser

### `crates/engine/src/original_production.rs`

Register `pub mod chooser;`. The independent chooser calls the slices 2–9 kernels on a single staged world, uses the pre-call city totals supplied by the state adapter, and consumes the wrapper's copy of the already-adjusted queue counts. The query adapter must be disposable. It stages the irrigation gift before later queries and the sale or airlift effects before the later army and final stack queries. The caller publishes the returned effect plan. The chooser also stages its RNG and publishes the resulting stream only after a successful call.

### `docs/evidence/original-production.md`

The original's 512-unit ceiling jumps over ordinary unit scoring and enters the common final block at `0x485fba`. The earlier envoy and unit seam probes stopped on that jump. The complete native chooser writes any requested advice, then resolves human automation or the AI Palace before returning. Twelve directed native ceiling calls cover all four advice-pointer combinations for each of an AI Palace in progress (returns `-1`), human unit-only automation (returns `99`), and the ordinary ceiling (returns `-39`). All twelve have overall best `(-39, 999)` before final selection and requested advice slots at `999`. Barbarian and eligible retained-unit early returns bypass the final block and leave requested advice at `999`.

### `docs/evidence/README.md`

> Track X slice 10 compares the independent chooser to whole ToT 1.1 calls using
> [the composed report](original-production-composed.json). Of 196 synthetic
> contexts, 151 ran in scope and 45 were excluded at the active space-race
> gate. The matching Rust replay compares 1,588 scored improvements, 223
> wonders, 295 envoys, 722 units, all score slots, requested advice, final
> selection, and stopping point. It also compares 14 irrigation gifts, 44
> sale cases, 48 airlifts with 19 losses, 60 RNG draws, and the final RNG state.
> The corpus reached 1,063 native conditional branch ways and includes 13
> ceiling exits, 12 early returns, and one final stack query. The preserved
> older native seam regressions still compare the original with its cut-up
> execution. The optional direct legacy replay uses their original memory and
> chooser arguments as a separate corpus.

The legacy collector uses the retained snapshots from `saved_contexts` and
`authored_contexts`. It checks the original saved answer and RNG states,
preserves Track P's as-built and zero-supplied phases, and writes only local
numeric chunks under 5 MB. No legacy input chunk is checked in. Off-map live
records, several maps, active space races and human player preferences are
reported by name. One standard save has an inactive unit slot with a stale
map number. The collector ignores that dead-slot word while reading the
single-map inputs and restores it before running the native chooser.

All 2,860 Track P contexts were evaluated. The active space-race gate excluded
1,000. The Rust replay matched all 1,860 admitted contexts, with 930 as-built
and 930 zero-supplied-byte runs. The 870 available saved contexts all matched
the original recorded answer and RNG states and the direct Rust replay. The
48 cases from the two unavailable saves remain outside the replay.

The reference is the whole chooser `0x47e26b` in unpatched ToT 1.1 (`civ2.bak`). The earlier cut map supplied the address, score observation points and already verified arithmetic kernels. The OpenCiv2 Cleanroom and reconstruction supplied neither this code nor expected values. The probe reads original stack/map helper answers before the call, restores that state, records the native chooser and suppresses only its UI notice. Rust plans the effects and accesses the staged facts. The final score/choice/draw rows are assertions. The native run covers the derived policy overlap for the wonder-rivalry byte. The other overlapping frame facts remain an explicit adapter input, with zero used where undefined according to the agreed policy. Retention of an existing wonder below 40 shields is a direct Rust boundary test. The native corpus reached its late stack query with one defender and did not retain the wonder. Network games, several maps, active space races and human player preferences are refused. No ordinary turn, live oracle or client ran for this composition.

### `docs/evidence/mutations/README.md`

Register `docs/evidence/mutations/original-production-composed.json` for `crates/engine/src/original_production/chooser.rs` with test filter `native_composed`. All 15 were killed. A change from
`choice < 99` to `choice <= 99` was equivalent because returning choice 99
and returning no opinion produce the same code. The registered restriction
mutation exercises using the overall score for improvement-only automation.

### `Makefile`

Add `tools/original_production_composed_check.py` to the compile gate next to the original production probes.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_composed_check.py --check docs/evidence
cargo test -p engine --lib native_composed
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_composed_check.py --legacy-out /tmp/chooser-legacy
TOTENGINE_COMPOSED_LEGACY=/tmp/chooser-legacy cargo test -p engine --lib legacy_native_composed -- --nocapture
python3 tools/mutation_check.py crates/engine/src/original_production/chooser.rs native_composed \
  docs/evidence/mutations/original-production-composed.json
```

### `docs/tracks/STATUS.md`

| Level | Result |
| --- | --- |
| A. Specification identified | Yes. Whole chooser and final branch addresses are in the original production map. |
| B. Original behavior established | Yes for the admitted synthetic cases. The native overlap and world-query boundaries are described in the evidence. |
| C. Independent Rust kernel | Yes, `engine::original_production::chooser`. |
| D. Compared against the original | Yes, 2,881 direct whole-chooser contexts across the fresh and two install-backed regression corpora. |
| E. Called by the engine | No. The wrapper and state adapter are prepared independently. |
| F. Exercised in ordinary play | No. The next approved state work supplies persistent inputs. The later call needs owner approval and changes only the experimental policy. |
| G. Exposed in either client | No. |
