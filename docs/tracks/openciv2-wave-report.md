# OpenCiv2 wave: result and proposed next wave (2026-12-24)

Tracks N to Q, from `2320f4a0`. Sessions, branches and merge SHAs: [STATUS.md](STATUS.md). No original game was run: everything
below is a native probe under Unicorn, a static reading, or a run of our own programs, and each record says which.

## Before and after

| | Before | After |
| --- | --- | --- |
| Rule families run in both originals | 1 (the production switch) | 10 (5 shared within stated bounds, 5 divergent) |
| Specifications classed in a ToT/MGE matrix | none | all 65, with 6 ToT-side rows |
| Pollution, meltdown, global warming | unknown in ToT | native-checked kernel, **not in play** |
| Computer civs' purchases | unknown in ToT | native-checked kernel, **not in play** |
| NOSCHISM | taken for an action, not applied | known to be a trigger; native-checked kernel, **not in play** |
| Crossing to another map without a transporter | decoded | native-checked kernel, **not in play** |
| City window's trade routes | not shown | shown on both clients; owner acceptance open |

## Distance to play

Levels: A specification, B original behaviour, C Rust kernel, D checked against the original, E called by the engine, F exercised in a
game, G in the client.

| Mechanic | A | B | C | D | E | F | G | Next caller | What is missing | Changes play? | Issue |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pollution and warming, `engine::pollution` | yes | yes | yes | yes | no | no | no | `run_city_phase`, `finish_round` | a place for the counters in `WorldState` and its checksum | yes, and the random sequence | #23 |
| Computer purchases, `engine::ai_purchase` | yes | yes | yes | yes | no | no | n/a | `production_step` | slices E3 and E7 of [decision 0010](../decisions/0010-unit-ai-wiring.md) | yes | #792 |
| NOSCHISM, `engine::no_schism` | partly | yes | yes | yes | no | no | no | `run_civil_war` | the event engine at a capture | only scenarios that use it | #799 |
| Map-link transit, `engine::map_transit` | no | yes | yes | yes | no | no | no | the human's crossing command | several maps in `WorldState`: a checkpoint change | no | #22, #183 |
| Trade-route rows | yes | static | yes | arrows only | yes | partly | yes | done | the owner's acceptance | display only | #566 |

The smallest wiring step of each is in `fragments/O.md` and `fragments/Q.md`.

## What the references gave

- **Cleanroom specifications.** Ten were worked through against the originals: A02, C03, C04, C05, C06, F04, S02, U02, U06 and W05. They
  gave the rules to test, boundary values and MGE entry points. Their text matched native MGE wherever it was evaluated (not for A02).
  Five families differ in ToT, so S02's consumption order and lasting wildcard, U02's airbase discount, F04's list of passes and
  W05's fallout draw and single set of counters must not be adopted.
- **C/C++ reconstruction.** An index of names and entry points for track P. Nothing was copied, translated or run. Track O did not open it.
- **Neither** helped track Q or the client work: ToT's own additions still need original analysis, as do the 36 matrix rows classed unknown.
- **Existing Rust.** Readings agree with ToT for events, growth, moods, plain battles, the calendar and the city order. Defects found: #800 (roads
  after a nuclear blast), #803 (the cost of ordinary steps), #804 (waste while a Palace is built), #799 (NOSCHISM ignored).

There is no measure of effort saved, so none is claimed.

## Proposed next wave (R started 2026-12-24 on the owner's word; S and T approved the same day)

At most three children at once.

| | R. Steps cost what the original charges | S. Small confirmed defects | T. Crossing between maps, as kernels |
| --- | --- | --- | --- |
| Issue | #803, near #562 | #800, #804, then #799 | #22, #183 |
| Benefit | every land move in every game | roads after a blast; rebuilding a capital; scenarios that forbid a civil war | the last native piece before several maps can be planned |
| Evidence ready | 2,400 native contexts (U02); the Go To search already uses native costs | native values for all three; `engine::no_schism` | `engine::map_transit`, the design note |
| Uncertain | exceptions to the zone refusal; how much computer play shifts | where a capture reaches the event engine | the cost of a crossing, cargo, sight |
| Difficulty | H, strongest model | #800 and #804 E; #799 H | H, strongest model |
| Files | `movement.rs`, `goto.rs`, move messages in the clients | `nuclear.rs`, `yields.rs`, `events.rs`, `capital.rs`, `capture.rs` | new files only |
| Parallel | yes; S must leave `move_unit_with_routes` alone | yes | yes |
| Needs from the owner | agreement that ordinary moves change and recorded games replay differently | nothing for #800, #804 | nothing |

**Deferred, in this order**

1. **Wire pollution and warming** (W05, #23). The largest missing rule in long games. Needs S's `nuclear.rs` fix first, because a
   blast's fallout feeds the counters, and comes after R, because both change `turn.rs`'s random sequence or its callers.
2. **Scenario turn limits and objective scores** (#97; V08). A gap ordinary scenario players meet; independent of the rest.
3. **Paired cases for C02, W04 and U05** (#778): tile yields, terrain work, sea and air moves, the unknown rows a player meets most.
4. **Computer purchases and the unit AI**: only after the owner's decision on track E.

## Open decisions for the owner

1. ~~May non-game parts of the C/C++ reconstruction be adapted with notice?~~ **Yes (owner, 2026-12-24)**, its own tools only: `docs/openciv2-reuse.md`.
2. ~~Ask~~ **No (owner, 2026-12-24)**: do not ask the Cleanroom's author which `civ2.exe` is its reference (`edd3cead…`)? Ours is `fc8af192…`: same version and patch level.
3. ~~Track E: wire the original unit AI, and with it the computer purchases?~~ **Yes (owner, 2026-12-24)**: [track E](E-wiring-design.md), design first.
4. ~~A checkpoint field for the pollution counters.~~ **Not needed (corrected 2026-12-24)**: human and campaign checkpoints hold the recorded orders and
   fingerprints, and rebuild the world by replay (`human/checkpoint.rs`, `campaign.rs`), so the counters need a place in `WorldState` and in its checksum, not in
   the file. The same holds for several maps. Pollution still changes play.
5. ~~#803 changes ordinary movement for everyone. Fix it as the default?~~ **Yes (owner, 2026-12-24)**: [track R](R-movement-costs.md).
6. Acceptance by hand of the trade-route rows and the capture text, on both clients (`fragments/N2.md` has the steps).
