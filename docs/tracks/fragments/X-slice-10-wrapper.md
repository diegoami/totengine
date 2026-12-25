# Track X slice 10, applying the production choice (#119)

## Implementation and evidence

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

## Registry entries

### `docs/evidence/README.md`

`original-production-wrapper.json` and `original-production-wrapper-vectors.txt` cover queued unit counts, chooser exposure, production and shield writes, wonder following, boosts and notices. Run `tools/original_production_wrapper_check.py --check docs/evidence` with the original fixture and probe Python.

### `docs/evidence/mutations/README.md`

Register `original-production-wrapper.json` under `mutations/` with `crates/engine/src/original_production/wrapper.rs` and test filter `native_production_wrapper`.

### `Makefile`

Add `tools/original_production_wrapper_check.py` to `py_compile`.

### `AGENTS.md` and `docs/tracks/STATUS.md`

Record the unwired Track X slice 10 wrapper, evidence and exact gates together with the composed chooser results. The wrapper uses the existing scenario baseline pins and has no player-facing changelog entry.
