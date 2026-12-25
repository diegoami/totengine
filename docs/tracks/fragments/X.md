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

## Slice 2, the situation

Part of #119. The new `engine::original_production::situation` kernel prepares the initial
situation, city and unit census, room, early decision and defence. The probe executes
ToT 1.1's unpatched `civ2.bak` up to sales or an early return. Each row supplies the
original's cached city totals, active-wonder results, ring summary and stack queries.
The early branch also replays the original eligibility calls in order. The expected
counts, masks, recommendations, shortages and early return come from the original's
locals, outputs and register.

| Level | Result |
| --- | --- |
| A. Specification identified | Yes. Five parts of `0x47e26b..0x47fc61`, bounded by the seams in [the production map](../../evidence/original-production.md). |
| B. Original behavior established | Native on the covered single-map contexts. The disassembly describes the branches outside that coverage. |
| C. Independent Rust kernel | Yes. Counters, wants and early-choice policy work from typed inputs. |
| D. Compared against the original | 1,536 native contexts. The vector file includes all compared values at the five seams. |
| E. Called by the engine | No. The next consumer is the composed chooser and wrapper in slice 10. |
| F. Exercised in ordinary play | No. The city-phase/state adapter belongs to slice 11 and the experimental-policy call is slice 12. |
| G. Exposed in either client | No. |

The intended caller is `0x434d81`'s engine counterpart, on the experimental policy and
at the original city-phase call sites. It needs the kernels from slices 3–10, then the
retained city totals, inter-pass production tables and founding flags of slice 11.
Switching production is the owner's later decision in #119. Neither OpenCiv2 reference
contributed code or expected values to this slice.

### Register in `docs/evidence/README.md`

> Track X slice 2 ports the initial situation, census, room, early decision and defence
> of the original production chooser (#119). `original-production-situation.json`
> identifies the executable and coverage. The numeric vectors replay 1,536 synthetic
> single-map situations, with the original's cached totals. The ring, unit eligibility
> and stack/map queries enter the Rust replay as native boundary answers. The kernel
> has no gameplay caller.

### Register in `docs/evidence/mutations/README.md`

| `original-production-situation.json` | `crates/engine/src/original_production/situation.rs` | `native_situation` | 28 |

### Register in `AGENTS.md` and `docs/tracks/STATUS.md`

Track X slice 2, unwired situation kernel, native comparison in
`docs/evidence/original-production-situation.json`. The library registration required
refreshing its scenario-baseline fingerprint. Only `baseline_sha256` and
`full_report_sha256` changed in the compact inventory.

The existing `Makefile` line already compiles the extended probe. This slice has no
player-facing changelog item.

## Slice 3, production eligibility

Part of #119. The new `engine::original_production::eligibility` kernel checks a
unit or improvement for a city or a civilization and a wonder for a civilization.
It models ToT's civilization and map masks, advance prerequisites and obsolescence,
unit comparisons, building dependencies and replacement, and wonder scenario flags.
The active-wonder results are an explicit input.

| Level | Result |
| --- | --- |
| A. Specification identified | Yes. Three routines named in [the production map](../../evidence/original-production.md). |
| B. Original behavior established | Native on the covered single-map cases, including all 199 non-spaceship branch ways. |
| C. Independent Rust kernel | Yes. Uses typed inputs for the rule tables, civilization, settings and optional city. |
| D. Compared against the original | 1,510 native queries, plus 18 original-only spaceship controls. |
| E. Called by the engine | No. The production/chooser composition of slice 10 is the next consumer. |
| F. Exercised in ordinary play | No. Slice 11 supplies world state and slice 12 would enable the experimental policy's call. |
| G. Exposed in either client | No. |

The intended caller is the composed chooser, which needs the rule table's full
eligibility fields, founding flags, and active wonders. Calling it from the
experimental policy would require the owner's approval for slice 12. Neither
OpenCiv2 reference supplied any code or expected values.

### Register in `docs/evidence/README.md`

> Track X slice 3 replays production eligibility (#119) from the original's unit,
> improvement and wonder routines. `original-production-eligibility.json` records
> 1,510 synthetic queries and 199/210 branch ways. The 11 spaceship ways were reached
> by 18 additional native-only controls. The kernel has no gameplay caller.

### Register in `docs/evidence/mutations/README.md`

| `original-production-eligibility.json` | `crates/engine/src/original_production/eligibility.rs` | `native_eligibility` | 72 |

### Register in `AGENTS.md` and `docs/tracks/STATUS.md`

Track X slice 3, unwired eligibility for units, improvements and wonders, native
comparison in `docs/evidence/original-production-eligibility.json`. No pinned
scenario-baseline file or existing golden changed.

### Register in `Makefile`

Add `tools/original_production_eligibility_check.py` next to
`tools/original_production_check.py` in the Python compilation gate.

## Slice 6, war and coastal improvement scores

Part of #119. The new `engine::original_production::war_coast_improvements`
kernel returns raw points and the separate marked flag for eligible items 27,
28, 30–32, 34, 35 and 39. The shared chooser loop in slice 5 owns weighting and
the strict comparison. Items 36–38, an active space race, network games, games
with several maps, and player production preferences get named refusals.

| Level | Result |
| --- | --- |
| A. Specification identified | Yes. Item cases in `0x481780..0x48226e` and the default dispatch for item 39. |
| B. Original behavior established | Native on single-map contexts with synthetic earlier locals. |
| C. Independent Rust kernel | Yes. Cached values, active unit counts and tile/region facts enter as typed inputs. |
| D. Compared against the original | 1,544 native contexts, 6,385 item scores, and 101 of 104 owned branch outcomes. |
| E. Called by the engine | No. The production/chooser composition of slice 10 is the next consumer. |
| F. Exercised in ordinary play | No. Slice 11 supplies world state and slice 12 would enable the experimental policy's call. |
| G. Exposed in either client | No. |

**Static reading.** Coastal Fortress and Port Facility ask whether the city
touches the water body numbered 1. Offshore Platform reads the size at the
inherited city slot rather than the focal city record. In a zeroed empty slot
that size is zero. When an earlier effect leaves a nonempty inherited slot,
the adapter must supply the size held by that record. The raw defence value
uses the leading human's unit counts for a computer city and other civilizations'
counts for a human city. Incoming and outgoing treaty bits apply asymmetrically.

**Native probe.** The harness supplies cached shield totals and earlier frame
locals at `0x480c63`. The real eligibility checks, item bodies, sea query,
weighting and choices run. Sea-1, sea-2 and adjacent land-1 controls verify the
water query. Records distinguish raw points, marked, weighted score, and the two
best slots. The 343 comparisons tied with the running score keep the prior
choice. The three unreached outcomes belong to two tests of a flag just set to
one, and a test for nonpositive points immediately after a clamp to at least
two. Three spaceship controls and a player preference override run only in
the original.

Neither OpenCiv2 reference supplied any code or expected values. Wiring the
experimental policy remains a separate owner decision.

### Register in `docs/evidence/README.md`

> Track X slice 6 replays the war and coastal improvement scores (#119). The
> `original-production-war-coast.json` report records 1,544 synthetic framed
> chooser contexts, 6,385 scored candidates, 343 ties, and 101/104 owned
> conditional branch outcomes. The Rust kernel computes only raw points and
> marked. No gameplay caller uses it.

### Register in `docs/evidence/mutations/README.md`

| `original-production-war-coast.json` | `crates/engine/src/original_production/war_coast_improvements.rs` | `native_war_coast` | 63 |

### Register in `AGENTS.md` and `docs/tracks/STATUS.md`

Track X slice 6, unwired raw war and coastal improvement points. Evidence is
in `docs/evidence/original-production-war-coast.json`. No scenario-baseline
file or gameplay golden changed.

### Register in `Makefile`

Add `tools/original_production_war_coast_check.py` next to the probes for the
original production chooser.

### Reproduce

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_war_coast_check.py --check docs/evidence
cargo test -p engine --lib native_war_coast
python3 tools/mutation_check.py crates/engine/src/original_production/war_coast_improvements.rs native_war_coast \
  docs/evidence/mutations/original-production-war-coast.json
```
