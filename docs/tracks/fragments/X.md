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

## Slice 4, production effects

### Implementation and evidence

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

### Registry entries

#### `docs/evidence/README.md`

`original-production-effects.json` and `original-production-effects-vectors.txt` cover the ring gift, sales, airlift and interception order, and the carried city-slot counter. Run `tools/original_production_effects_check.py --check docs/evidence` with the original fixture and the probe Python.

#### `docs/evidence/mutations/README.md`

Register `original-production-effects.json` under `mutations/` with `crates/engine/src/original_production/effects.rs` and test filter `native_production_effects`. The Rust replay and refusal tests killed all 67 mutations.

#### `Makefile`

Add `tools/original_production_effects_check.py` to `py_compile`.

#### `AGENTS.md` and `docs/tracks/STATUS.md`

Record the unwired Track X slice 4 kernel, evidence and exact gates. The implementation uses the existing scenario baseline pins and has no player-facing changelog entry.

## Slice 5, home improvement scores

### Evidence and integration

**Static reading.** The home improvement candidates share the loop at
`0x480c63..0x48286c` with the later improvements. Home IDs are 1–26, 29 and 33.
Each eligible ID starts with 999 raw points and a clear mark. The native
selection records the negative item number in both the overall and building
bests when the weighted score strictly improves the corresponding best.

The score switch uses a signed census-tail size for Palace and Granary. An
Aqueduct or Sewer weighs the actual city size with an arithmetic half of
the cached food surplus. The site, cached city totals, active-wonder results,
and the leading human's native Temple and SDI fields are explicit inputs.

The weighting seam compares the candidate mark with the wartime state. At
400 raw points the score becomes 16,383. At smaller values the native
signed leader trait shifts the divisor by three. Barracks and Shakespeare
add to the running score in that order, including for a capped score. The
shared weight accepts any signed leader civilization byte except -3, the
zero divisor. The home scorer also validates that a Barracks count is
nonnegative.

**Native probe.** `tools/original_production_home_check.py` executes the
original recalculation, the chooser prefix and the home improvement loop
from unpatched ToT 1.1 (`civ2.bak`). It captures ordinary native eligibility
answers and uses selected eligibility and scalar boundary controls to reach
the individual candidate paths. Weight-only vectors set raw points and mark
at `0x48276f` and use the original's own weighting and best comparisons.
The recorded score inputs and outputs, executable hash, branch coverage and
rerun command are in `original-production-home.json` and the accompanying
vectors. The 1,317 admitted scoring contexts include 267 seeded contexts and
1,050 directed contexts, with 24,785 eligible home scores. An additional 80
vectors probe the weighting seam. The replay covers 143 of 152 conditional
branch outcomes. Eight remaining outcomes require a positive space pressure
and were reached in native-only controls. The other outcome is the switch's
fallback for IDs 37 to 39. The probe counted 624 excluded space-pressure
contexts and 43 returns before the home loop. The admitted home loop made no
recorded random draws or writes outside the stack.

Candidate IDs owned by other slices are skipped at the native loop entry for
that ID. Eligibility enforcement belongs to slice 3 and the composed chooser
joins both in slice 10.

**Engine policy.** The home scorer returns typed refusals for network,
several maps and active space-race contexts. The producer executes a separate
set of native-only space-pressure controls. The engine's city-phase adapter,
state capture, and experimental-policy wiring remain later Track X slices.

| Integration level | Result |
| --- | --- |
| A. Specification identified | The loop and weighting seams and item allocation in `docs/evidence/original-production.md`. |
| B. Original behaviour established | Native on the covered single-map contexts, with the unsupported space-pressure controls recorded separately. |
| C. Independent Rust kernel | `engine::original_production::home_improvements`. |
| D. Compared against the original | 1,317 scoring contexts and 80 weighting controls replay raw points, mark, weighted scores and both best choices. |
| E. Called by the engine | No. The production chooser composition is slice 10. |
| F. Exercised in ordinary play | No. Slice 11 supplies the retained city inputs and slice 12 is the opt-in call. |
| G. Exposed in either client | No. |

The future caller is the original-compatibility chooser in #119. It needs
the eligibility result for each candidate and the situation, ring and
defence state from slices 2–4. Calling it from the experimental policy is
slice 12. Neither OpenCiv2 reference contributed code or expected values.

### `docs/evidence/README.md`

> Track X slice 5 ports the home-improvement points and the improvement
> weighting and best-choice logic (#119). `original-production-home.json`
> identifies the executable and coverage. The numeric vectors check each
> eligible candidate's raw points, mark and weighted score, as well as both
> best choices. The kernel has no gameplay caller.

### `docs/evidence/mutations/README.md`

| `original-production-home.json` | `crates/engine/src/original_production/home_improvements.rs` | `native_home_improvement` | 61 |

One equivalent was excluded from the counted list. Marketplace clamps
`10 - (trade >> 1)` to 1 through 10. Truncating division by two agrees for
nonnegative trade. For negative trade both raw results reach the upper
clamp, so the change has no possible effect on points.

### `Makefile`

Add `tools/original_production_home_check.py` to the probe `py_compile` inputs.

### `AGENTS.md` and `docs/tracks/STATUS.md`

Register Track X slice 5 as the unwired home improvement and weighting kernel.
The evidence report identifies the executable, scoring contexts, weighting
controls and coverage. No pinned engine file or scenario inventory changed.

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

## Slice 7, wonder scoring

Part of #119. The unwired `engine::original_production::wonders` kernel runs the
wonder loop for items 40 through 67. It includes the opening gates, the difficulty
and technology gates, the item adjustments, obsolescence, rivalry, continuation
and production weights, and updates to both best slots. Eligibility, active-wonder
facts and the preceding chooser state come from its caller.

| Level | Result |
| --- | --- |
| A. Specification identified | Yes. The original loop `0x482928..0x483ef0` and the 28 switch destinations. |
| B. Original behavior established | Native on the covered single-map inputs. The stray-byte use has the policy described below. |
| C. Independent Rust kernel | Yes. It reads typed state and candidate boundary inputs. |
| D. Compared against the original | 1,418 framed contexts, 9,017 scored candidates and 207 of 208 branch outcomes. |
| E. Called by the engine | No. The production/chooser composition of slice 10 is the next consumer. |
| F. Exercised in ordinary play | No. Slice 11 supplies world state and slice 12 would enable the experimental policy's call. |
| G. Exposed in either client | No. |

**Static reading.** Before the first overall wonder winner, the loop uses strict
weighted-score comparisons. Afterwards it compares the raw points captured
before the continuation and production weights. When a smaller raw number wins,
both selected item IDs change, and each stored weighted score is kept if already
lower. Raw ties keep the earlier wonder even when the new weighted score is
smaller. A directed weighted tie with the earlier best improvement also keeps that
improvement. The native run recorded 20 contexts in which the winning item's
weighted score exceeded the score floor stored with it. The unvisited branch is
the jump-table guard for an index above 27, which the candidate loop excludes.

**Native probe and engine policy.** With a wonder in production the rivalry byte
comes from that wonder's array entry. For other production, the read overlaps
another frame local. The Rust seam takes a per-candidate defined byte, since one
such local can change within the loop, or uses zero for an undefined byte. The
probe records 5,167 defined non-wonder reads. They include the policy, landmass,
foreign-unit count and the type counter that can be changed by counting sea units.
The vectors use zero for 1,226 observed undefined reads. Poisoning the undefined
byte with the owner's bit changed a candidate or winner in all 91 original-only
controls. Those alternate outcomes are outside the Rust replay's zero policy.

The Rust API names network, several-map and space-race refusals, including a
current spaceship part. The scope is synthetic single-map behaviour. Neither
OpenCiv2 reference supplied any code or expected values.

### Register in `docs/evidence/README.md`

> Track X slice 7 replays the original wonder scoring loop (#119). The
> `original-production-wonders.json` report records 1,418 synthetic contexts,
> 9,017 scored candidates, 207/208 branch outcomes, and the defined and undefined
> rivalry reads. Each vector distinguishes raw points and marked from effective
> marked and weighted score, and compares both bests. No gameplay caller uses it.

### Register in `docs/evidence/mutations/README.md`

| `original-production-wonders.json` | `crates/engine/src/original_production/wonders.rs` | `native_wonders` | 82 |

### Register in `AGENTS.md` and `docs/tracks/STATUS.md`

Track X slice 7, unwired wonder scoring. Evidence is in
`docs/evidence/original-production-wonders.json`. The future composition must
provide a defined overlapping byte when the state specifies it. No scenario
baseline file or gameplay golden changed.

### Register in `Makefile`

Add `tools/original_production_wonders_check.py` next to the probes for the
original production chooser.

### Reproduce

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_wonders_check.py --check docs/evidence
cargo test -p engine --lib native_wonders
python3 tools/mutation_check.py crates/engine/src/original_production/wonders.rs native_wonders \
  docs/evidence/mutations/original-production-wonders.json
```

## Slice 8, envoy and trade-unit scores

### Evidence and integration

**Static reading.** The scoring block is `0x483ef0..0x484a01`. It scans
types 0 through 79, asks unit eligibility for roles 6 and 7, and can leave
without a score after an eligible result. A signed civilization unit total
of 512 or more takes the jump at `0x4862ee` directly to final choice,
bypassing both unit-scoring loops. The gate substitutes choice -39 only for
an incoming 999. It preserves the incoming scores and the other slots.

Diplomacy draws on the landmass census, rank/advance bytes, treaties with
other civilizations, their local forces, and the leading human's gold and
advances. The last qualifying civilization in index order is the target.
The post-loop `& 6` reads through the treaty array at index 8. This byte is
the first stored attitude, so the kernel receives that byte separately
from the target's treaty. The no-neighbour path uses the expansion policy,
difficulty, the global count of that unit type and local counts. The trade
role uses signed city routes, gross trade, the leader's expansion trait
and the landmass trade-unit count. The building-only human flag can skip
either role, and the `0x1000` flag can additionally skip the trade role.

At 400 raw points the score becomes 16,383. At smaller values the native
scale compares mark and wartime state, using the signed leader civilization
byte plus three as the divisor. Value -3 is a typed invalid input. Barracks
adds a quarter of the score even after the cap. The pass replaces the
overall and building slots independently on strict improvement and stores
the positive unit ID. The unit slot is carried through.

**Native probe.** `tools/original_production_envoys_check.py` executes the
original scoring range from unpatched ToT 1.1 (`civ2.bak`). Seeded worlds
execute the original city recalculation and chooser prefix. Directed seam
cases reuse native-prepared cities and set the carry, eligibility and numeric
facts at the boundary. All native callees execute. Directed eligibility
controls replace the result after the native call. Weight controls supply
raw points and mark at `0x48492f`. The vectors replay queries, raw points,
mark, weighted scores, all three best slots, and the limit jump.

The 1,173 admitted scoring contexts include 4,347 candidate scores and 31
unit-limit stops. The 80 weight controls add 160 checks. Admitted cases
reached 97 of 138 conditional outcomes. The 254 excluded space-pressure
contexts reached 38 additional outcomes. Three outcomes remained uncovered.
`0x484055` would take the space-only path for a civ with Space Flight and
the prerequisites for ship items 37 and 38 but lacking advance 32. The
`0x484331` branch wants zero
local cities after the earlier census gate already required a city total
above the nonnegative present count. `0x484924` would fall through for a
unit role above 7. A further 34 contexts ended or bypassed the range before
the envoy loop. The admitted pass had no recorded draws or writes outside
the stack.

**Engine policy.** The isolated scorer returns named refusals in network,
several-map and active space-race contexts. The producer executes a separate
set of native-only space-pressure controls. Slice 10 needs the situation,
census, eligibility and the currently carried choices to compose this pass.
Slice 11 supplies the state to the engine and slice 12 is the opt-in call.

| Integration level | Result |
| --- | --- |
| A. Specification identified | The envoy seam and score locals in `docs/evidence/original-production.md`. |
| B. Original behaviour established | Native on the covered single-map contexts, with separate native space-pressure controls. |
| C. Independent Rust kernel | `engine::original_production::envoys`. |
| D. Compared against the original | The vectors replay eligibility, both roles' scores and the carried slots in 1,173 admitted contexts plus 80 weight controls. |
| E. Called by the engine | No. The production chooser composition is slice 10. |
| F. Exercised in ordinary play | No. The state adapter and experimental call are slices 11 and 12. |
| G. Exposed in either client | No. |

Neither OpenCiv2 reference contributed code or expected values. The scorer
has no gameplay caller. The probe report gives the executable identity,
exact coverage and native rerun command.

### `docs/evidence/README.md`

> Track X slice 8 ports the original chooser's envoy and trade-unit scores
> (#119). `original-production-envoys.json` records results from unpatched
> ToT 1.1. The numeric vectors check eligibility, raw points, mark, weighted
> scores, the unit-limit jump and all three best slots. The kernel has no
> gameplay caller.

### `docs/evidence/mutations/README.md`

| `original-production-envoys.json` | `crates/engine/src/original_production/envoys.rs` | `native_envoy` | 62 |

### `Makefile`

Add `tools/original_production_envoys_check.py` to the probe `py_compile` inputs.

### `AGENTS.md` and `docs/tracks/STATUS.md`

Register Track X slice 8 as the unwired envoy and trade-unit scoring pass.
The evidence report identifies the executable and coverage, including
native-only space controls. No pinned engine file or scenario inventory changed.

## Slice 9, production unit scoring

### Implementation and evidence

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

### Registry entries

#### `docs/evidence/README.md`

`original-production-units.json` and `original-production-units-vectors.txt` cover unit roles 0–5, including eligibility query order, intermediate points, candidate scores and both best records. Run `tools/original_production_units_check.py --check docs/evidence` with the original fixture and the probe Python.

#### `docs/evidence/mutations/README.md`

Register `original-production-units.json` under `mutations/` with `crates/engine/src/original_production/units.rs` and test filter `native_production_units`. The Rust replay and refusal tests killed all 112 mutations.

#### `Makefile`

Add `tools/original_production_units_check.py` to `py_compile`.

#### `AGENTS.md` and `docs/tracks/STATUS.md`

Record the unwired Track X slice 9 kernel, evidence and exact gates. The implementation uses the existing scenario baseline pins and has no player-facing changelog entry.

## Slice 10, composed production chooser and wrapper

### Whole chooser

#### `crates/engine/src/original_production.rs`

Register `pub mod chooser;`. The independent chooser calls the slices 2–9 kernels on a single staged world, uses the pre-call city totals supplied by the state adapter, and consumes the wrapper's copy of the already-adjusted queue counts. The query adapter must be disposable. It stages the irrigation gift before later queries and the sale or airlift effects before the later army and final stack queries. The caller publishes the returned effect plan. The chooser also stages its RNG and publishes the resulting stream only after a successful call.

#### `docs/evidence/original-production.md`

The original's 512-unit ceiling jumps over ordinary unit scoring and enters the common final block at `0x485fba`. The earlier envoy and unit seam probes stopped on that jump. The complete native chooser writes any requested advice, then resolves human automation or the AI Palace before returning. Twelve directed native ceiling calls cover all four advice-pointer combinations for each of an AI Palace in progress (returns `-1`), human unit-only automation (returns `99`), and the ordinary ceiling (returns `-39`). All twelve have overall best `(-39, 999)` before final selection and requested advice slots at `999`. Barbarian and eligible retained-unit early returns bypass the final block and leave requested advice at `999`.

#### `docs/evidence/README.md`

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

#### `docs/evidence/mutations/README.md`

Register `docs/evidence/mutations/original-production-composed.json` for `crates/engine/src/original_production/chooser.rs` with test filter `native_composed`. All 15 were killed. A change from
`choice < 99` to `choice <= 99` was equivalent because returning choice 99
and returning no opinion produce the same code. The registered restriction
mutation exercises using the overall score for improvement-only automation.

#### `Makefile`

Add `tools/original_production_composed_check.py` to the compile gate next to the original production probes.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_composed_check.py --check docs/evidence
cargo test -p engine --lib native_composed
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_composed_check.py --legacy-out /tmp/chooser-legacy
TOTENGINE_COMPOSED_LEGACY=/tmp/chooser-legacy cargo test -p engine --lib legacy_native_composed -- --nocapture
python3 tools/mutation_check.py crates/engine/src/original_production/chooser.rs native_composed \
  docs/evidence/mutations/original-production-composed.json
```

#### `docs/tracks/STATUS.md`

| Level | Result |
| --- | --- |
| A. Specification identified | Yes. Whole chooser and final branch addresses are in the original production map. |
| B. Original behavior established | Yes for the admitted synthetic cases. The native overlap and world-query boundaries are described in the evidence. |
| C. Independent Rust kernel | Yes, `engine::original_production::chooser`. |
| D. Compared against the original | Yes, 2,881 direct whole-chooser contexts across the fresh and two install-backed regression corpora. |
| E. Called by the engine | No. The wrapper and state adapter are prepared independently. |
| F. Exercised in ordinary play | No. The next approved state work supplies persistent inputs. The later call needs owner approval and changes only the experimental policy. |
| G. Exposed in either client | No. |

### Production wrapper

### Implementation and evidence

`engine::original_production::wrapper` plans the original wrapper's ordered production, shield and wonder-notice writes. It decrements the current unit count in a private copy before calling the chooser. It increments the final unit count afterwards, using the original wrapping byte arithmetic. The chooser callback receives the decremented table and supplies a native choice code. A chooser error or invalid reply produces no plan and leaves caller state untouched. Chooser effects belong to a caller-owned snapshot and the wrapper has no gameplay caller.

The native probe runs `0x434d81` and records its application writes and callback arguments. It repeats the earlier 1,374 native wrapper calls against `wrapper_model` with zero differences. It adds 640 directed calls and 160 additional calls driven by the original chooser. The Rust replay covers 1,130 supported contexts, including 241 with an original chooser answer and 80 with a supplied answer. It uses the native wrapper's actual output fields and exact counts seen by the chooser. End-to-end use with the independent Rust chooser is a separate composition step. Presentation calls are stubbed and the native entry to a display request is recorded.

The native call can keep the current item, set a caller-supplied item, or ask for one. A no-change answer still restores the original unit count. An explicit human change uses the original cached category and low shield word, except when the native bypass flag is set. The Rust wrapper reuses the established retention helper. The high word of the original stock cannot affect the low word written back.

A computer switching from a non-wonder to a wonder halves its signed shield box. With a builder already on the new wonder, the wrapper leaves other cities alone. Otherwise old builders switch unless the old wonder is still available, in which case the wrapper can announce the start and leave those builders in place. Switching between wonders can also show the switch notice with no other builders. A zero shield box can get difficulty times cost when the owner has no wonder in that group and every human civilization from 1 to 7 has one.

The start and abandonment notices latch bits 1 and 2, respectively, including during autoplay. The switch notice instead comes from the change branch and uses no one-shot bit. Autoplay suppresses display requests without preventing the flag writes or wonder changes. The native ownership helper is called only when the last own builder leaves the wonder and the wonder is recorded somewhere other than that city. The fixture records this lookup even if the abandonment flag was already set. Original helper `0x444a61` reads wonder availability and the city's owner. The wrapper's pending production, shield and flag writes cannot affect the answer.

The Rust entry point names refusals for network games, multiple maps, space race, spaceship production and human automatic production. Explicit human changes are supported with their captured context. Wine, MGE and OpenCiv2 reference runs were outside this subtask. Neither OpenCiv2 reference contributed code or expected values.

The accepted vectors cover 98 of 106 conditional branch ways. The other ways require network messages, a production code outside the supported unit range, or a conflicting item sign inside a wonder branch. The replay compares count handoffs and ordered production, shield, notice flag and display effects.

| Level | Result |
| --- | --- |
| A. Specification identified | The wrapper at `0x434d81` and the captured switch penalty at `0x4c0f37`. |
| B. Original behavior established | Native on the covered application and notice paths. |
| C. Independent Rust kernel | Ordered production, shield and notice writes and count handoff. |
| D. Compared against the original | The numeric report and vectors record the compared states, callback arguments and coverage. |
| E. Called by the engine | No. The wrapper and composed chooser can exchange counts through a read-only callback boundary. |
| F. Exercised in ordinary play | No. State preparation and gameplay decisions are later work. |
| G. Exposed in either client | No. |

### Registry entries

#### `docs/evidence/README.md`

`original-production-wrapper.json` and `original-production-wrapper-vectors.txt` cover queued unit counts, chooser exposure, production and shield writes, wonder following, boosts and notices. Run `tools/original_production_wrapper_check.py --check docs/evidence` with the original fixture and probe Python.

#### `docs/evidence/mutations/README.md`

Register `original-production-wrapper.json` under `mutations/` with `crates/engine/src/original_production/wrapper.rs` and test filter `native_production_wrapper`.

#### `Makefile`

Add `tools/original_production_wrapper_check.py` to `py_compile`.

#### `AGENTS.md` and `docs/tracks/STATUS.md`

Record the unwired Track X slice 10 wrapper, evidence and exact gates together with the composed chooser results. The wrapper uses the existing scenario baseline pins and has no player-facing changelog entry.

### Chooser and wrapper together

`engine::original_production::chooser_wrapper::choose_and_apply` projects the wrapper's city, wonder-cost, ownership and group facts from the chooser snapshot. The application adds its pre-call unit counts, raw wonder locations, notice flags and autoplay status. The chooser receives the counts after the wrapper removes the queried city's old unit. Both outcomes survive the call, in application order, and the RNG is published after the wrapper accepts the chooser response. Queries operate on the caller's disposable staging view. The entry point has no gameplay caller.

The native probe runs `0x434d81` with the genuine chooser. It captures the original chooser's memory at entry and before the wrapper applies its answer. The independent chooser fact probe runs from that captured entry and reproduces all captured game data and scratch bytes at chooser return. The Rust test checks chooser scores, staged effects and RNG from that same entry, then checks the wrapper's final production counts and ordered writes against the complete original wrapper call. It uses no recorded chooser reply to drive the application.

Nine paired contexts cover the early unit and unit ceiling exits, a scored production change, wonder abandonment, irrigation, building sales and airlifts. The contexts include six old-unit queue decrements and five interception draws. A directed case crosses the high-attack unit's queue limit. The native chooser produces different unit scores with two queued before the call and one queued after the wrapper's decrement. Presentation stubs record notice requests. The comparison covers synthetic single-map computer contexts in the existing chooser scope. Wine, MGE and OpenCiv2 reference runs were outside this subtask.

### Registry entries

Register `original-production-chooser-wrapper.json` and `original-production-chooser-wrapper-vectors.txt` in `docs/evidence/README.md`. Run `tools/original_production_chooser_wrapper_check.py --check docs/evidence` with the original fixture and probe Python. Add the probe to the Makefile `py_compile` gate.

Register `docs/evidence/mutations/original-production-chooser-wrapper.json` with `crates/engine/src/original_production/chooser_wrapper.rs` and the test filter `native_chooser_wrapper`. The bridge mutations cover the decremented count handoff, the recommendation arguments, chooser effects and RNG, wrapper writes, and the wonder and presentation inputs.

In `AGENTS.md` and `docs/tracks/STATUS.md`, record the shared-world chooser-to-wrapper replay alongside the separate chooser and wrapper evidence. The repository-level module list registers `chooser_wrapper` for this unwired entry point.

## Slice 11, transient production state

### Evidence and integration

**Static reading.** The forced `0x4c5268` call replaces the city-total
globals and publishes its city in `0x5d75b8`. The unforced comparison
compares that marker with itself and reads the last numeric totals. City
phase finalization at `0x4cb6f4` compares the signed 32-bit value
`2 * shields - support` with the civilization's signed 16-bit record at
`0x5f7370`, stores the low word when the candidate reaches the record,
and clears the marker without clearing the totals. The start of that
civilization's round resets its record at `0x4709f1`.

**Engine projection.** `production_totals_snapshot` takes the result of the
engine's successful city refresh supplied by the caller. It restores the
pre-corruption trade field from net trade plus the separately computed
corruption and keeps waste separate from shields. The snapshot uses the
existing shield row routine. It counts every live owned homed unit of role
below 6 toward support, including units charged no shield. Armed units
count toward aggression outside the home city, other city tiles or nearby
friendly fortresses. Aircraft use the separately decoded role and game-family
gates. The new tracker stores the numeric totals and their source separately
from the native active marker.

The production counter row comes from `CivTables::building` after the
strategy pass and remains available between passes. It uses wrapping byte
decrement for the current unit before a chooser call and wrapping byte
increment for the production that remains after the answer. Negative
improvement codes have no unit counter. When slice 10's wrapper applies
both updates, the tracker accepts the returned row without applying its
own deltas a second time.

**Static reading.** Founding scans the eight neighbours and then the centre.
Any ocean sets `0x80`. The signed sea-size word at `0x61bcac` must exceed 1
to set `0x200000`. Overflow region 255 also requires that `0x80` was already
set at that step. A river or mountains sets `0x800`. The read-only map
projection uses the retained sea table and reports a missing sea-size row.

The work request at `0x4cad56` visits the twenty outer radius tiles in
order. A polluted tile without a city gets a kind-`0x15` note of value 6.
Any such note sets `0x80000` and bypasses the normal land search. The other
paths use advance 67, human ownership, the previously cached goal, the
size and the Palace. The advance's early failed search preserves the
incoming flag. The ordinary failed search clears it. `0x4ca873` site
search and insertion into the plan-note table remain explicit boundaries.
The adapter returns the flags, scratch and note requests without applying them.

**Native probe.** `tools/original_production_state_check.py` executes the
state seams in unpatched ToT 1.1 (`civ2.bak`). The vectors cover 1,088
contexts across the six state families. There are 256 founding cases, 256
work requests, 64 civilization resets, 128 best-production updates, 192
wrapper count updates, 32 last-city cache sequences and 160 support scans.
Eight work cases called the native site search and 137 called the directed
search boundary. Sixty-four used the pollution path. Note calls were
recorded at their insertion boundary. The original wrapper used a supplied
chooser result and the established UI entry stubs. The native count cases
witnessed 14 decrements wrapping from 0 and 24 increments wrapping from 255.
Every cache sequence changed the totals at its second forced computation.

**Engine policy.** Missing city totals have a named error until the caller
publishes a successful refresh. Network, several-map and active space-race
contexts also have named errors. The WorldState adapter is read-only. The
tracker is opt-in and transient, with no serialization or current call site.
No saved mid-round production cache is inferred. The native regression uses
the original city's computation. The adapter reuses the current engine
refresh and inherits its city-economy limits. The replay verifies the
state handoff.

| Integration level | Result |
| --- | --- |
| A. Specification identified | The native cache, state updates and flag seams in `docs/evidence/original-production.md`. |
| B. Original behaviour established | Native on the six sets of synthetic surface contexts. |
| C. Independent Rust kernel | `engine::original_production::state` and its read-only WorldState adapter. |
| D. Compared against the original | 1,088 native witnesses for the state logic; lookup adapters use the existing engine inputs. |
| E. Called by the engine | No. Slice 12 owns the experimental connection. |
| F. Exercised in ordinary play | No. The actual call order and site-search provider remain integration work. |
| G. Exposed in either client | No. |

Neither OpenCiv2 reference contributed code or expected values. Future
production needs explicit refresh publication, a civilization-round reset,
the wrapped counts and a work-site search provider at the native call points
in #119. The case report gives the executable identity and rerun command.

### `docs/evidence/README.md`

> Track X slice 11 adds an unwired production-state tracker and read-only
> WorldState adapter (#119). `original-production-state.json` identifies
> the native source of the last-city cache, best production, counter byte
> updates, founding flags, work requests and support ordinals.

### `docs/evidence/mutations/README.md`

| `original-production-state.json` | `crates/engine/src/original_production/state.rs` | `native_production_state` | 56 |

### `Makefile`

Add `tools/original_production_state_check.py` to the probe `py_compile` inputs.

### `AGENTS.md` and `docs/tracks/STATUS.md`

Register Track X slice 11 as the unwired production tracker and state
adapter. No pinned file, scenario inventory, checkpoint or save changed.

## Slice 12 — experimental production calls

The owner approved connecting the chooser and wrapper to `original-units-1`.
The ordinary generated round publishes forced city totals and retains the last
snapshot for unforced reads. It asks on growth to size two, after unit or
improvement completion, on a funded unavailable wonder, at wonder completion
and among its rivals, and at the mood transition points. The active city’s
civilization stays the actor during a wonder-rival scan. Ordinary city-phase
discoveries and new captures also ask for a project. The strategy pass replays
its reported requests in order after the pass. It can therefore see policy and
unit changes that the original's interleaved calls would have seen later.

`NativeAi` retains the last city cache, best production strength, queue counts
and wonder-notice flags. The wrapper's queue row is kept once per successful
choice. Founding, city transfers, civil wars, destruction and production
upgrades maintain that row between strategy passes. A build increments the
native active-unit counters before re-entry, and the chooser projects active
units from the live slots so losses and owner changes are visible. The live
world receives the staged irrigation, sales and airlift, followed by the
wrapper's production, shield and notice-flag writes. The speculative draws
use a copy of the experimental AI stream and commit with the successful plan.
An early request without a published cache leaves the project and stream as
they were.

**Native probe.** The slice 10 and 11 tools check retained chooser, wrapper,
combined-entry and state witnesses against unpatched ToT 1.1 (`civ2.bak`).
They reproduced the 151 composed chooser, 1,130 wrapper, nine combined-entry
and 1,088 state cases. The Rust chooser also matched the 870 available saved
contexts and 1,860 supported Track P contexts regenerated under Unicorn.
The probe coverage is at the call level. **Static reading.** The
city, wonder and capture call sites follow the table in
`docs/evidence/original-production.md`. **Engine policy.** Generated maps
derive sea connections from adjacent live map regions. The chooser projects
the available wonder overlap bytes, including the native type counter and
its reset at wonder index 12. It uses zero for unresolved bytes and tallies
decisions that score a wonder with that fallback. The normal land work-site search,
purchases, automatic player production, spaceship work, capital purchase,
and the battle-triggered regional request remain outside this call. Pollution
work requests use the ported note insert. Notifications stay suppressed in
headless autoplay. Government preference and SDI state are unavailable in
this projection. Neither OpenCiv2 reference supplied code or expected values.

**Engine run.** With installed Original Rules on a 40 × 30 map with four
civilizations, seeds 1 and 11 reached the 2020 date limit after 520 rounds.
Their final fingerprints were `0ea8203fa00ef6d5` and `778fba69435fa6d8`.
At seed 3, the `original-units-1` checkpoint at round 24 resumed to the
same round-48 report, checkpoint and order log as an uninterrupted run.
The engine rejected the pre-slice experimental checkpoint when deterministic
replay diverged. The `builtin-1` and `ai-v1` runs at seed 3 matched their
round-24 reports, checkpoints and order logs from pre-slice `main`.

| Integration level | Result |
| --- | --- |
| A. Specification identified | The chooser, wrapper, call table and cache seams in the original production evidence. |
| B. Original behaviour established | Native on the retained individual and composed contexts. |
| C. Independent Rust kernel | Existing chooser, wrapper and production-state kernels, with a generated-world adapter. |
| D. Compared against the original | Retained slice 10 and 11 replays. The live turn projection has the differences stated above. |
| E. Called by the engine | Yes, for the experimental policy on generated surface campaigns. |
| F. Exercised in ordinary play | By generated experimental campaigns and checkpoint replay. |
| G. Exposed in either client | No. |

### Registry entries

The experimental policy switches from built-in production orders to the
original production kernels in ordinary generated campaigns. The existing
policy identifier and checkpoint format are kept. Older transcripts of this
experimental policy can fail deterministic replay. The `builtin-1` and
`ai-v1` campaign outputs are checked separately.

The 70-round experimental golden was regenerated because replay now applies
the chooser and wrapper's city decisions and fingerprints their retained
state. The same seed and Rules had seven fighting visits, up from two. The
test still compares the complete checkpoint and asserts the exact fight count.

The only refreshed scenario source pin is `crates/engine/src/turn.rs`, where
the experimental round resets the production tracker. The compact inventory
changes `baseline_sha256` and `full_report_sha256` only.
