# Track X slice 5 — home improvement scores (#119)

## Evidence and integration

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

## `docs/evidence/README.md`

> Track X slice 5 ports the home-improvement points and the improvement
> weighting and best-choice logic (#119). `original-production-home.json`
> identifies the executable and coverage. The numeric vectors check each
> eligible candidate's raw points, mark and weighted score, as well as both
> best choices. The kernel has no gameplay caller.

## `docs/evidence/mutations/README.md`

| `original-production-home.json` | `crates/engine/src/original_production/home_improvements.rs` | `native_home_improvement` | 61 |

One equivalent was excluded from the counted list. Marketplace clamps
`10 - (trade >> 1)` to 1 through 10. Truncating division by two agrees for
nonnegative trade. For negative trade both raw results reach the upper
clamp, so the change has no possible effect on points.

## `Makefile`

Add `tools/original_production_home_check.py` to the probe `py_compile` inputs.

## `AGENTS.md` and `docs/tracks/STATUS.md`

Register Track X slice 5 as the unwired home improvement and weighting kernel.
The evidence report identifies the executable, scoring contexts, weighting
controls and coverage. No pinned engine file or scenario inventory changed.
