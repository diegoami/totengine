# Track X slice 8 — envoy and trade-unit scores (#119)

## Evidence and integration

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

## `docs/evidence/README.md`

> Track X slice 8 ports the original chooser's envoy and trade-unit scores
> (#119). `original-production-envoys.json` records results from unpatched
> ToT 1.1. The numeric vectors check eligibility, raw points, mark, weighted
> scores, the unit-limit jump and all three best slots. The kernel has no
> gameplay caller.

## `docs/evidence/mutations/README.md`

| `original-production-envoys.json` | `crates/engine/src/original_production/envoys.rs` | `native_envoy` | 62 |

## `Makefile`

Add `tools/original_production_envoys_check.py` to the probe `py_compile` inputs.

## `AGENTS.md` and `docs/tracks/STATUS.md`

Register Track X slice 8 as the unwired envoy and trade-unit scoring pass.
The evidence report identifies the executable and coverage, including
native-only space controls. No pinned engine file or scenario inventory changed.
