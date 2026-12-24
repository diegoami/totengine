# Track E1 — the original unit AI plays a headless campaign (owner, 2026-12-24)

Difficulty: H (architecture, parity). Model: the strongest available. Issue #117. **Starts when track R is merged.**
Follow `docs/tracks/README.md`, its supplementary rules included. The design is [decision 0010](../decisions/0010-unit-ai-wiring.md): build its slice E1 as written there. Where
the code disagrees with it, the code is right: say so, and stop if the disagreement changes the design.

## Owns

New `crates/engine/src/native_ai.rs` and `crates/engine/src/native_ai/{frame,run,step}.rs`; `crates/engine/src/{campaign,player,human,unit_orders,combat}.rs` and the one `pub mod`
line in `lib.rs`, with the new block's field and checksum domain; the draw inputs of the kernels the record names (`hold`, `penalty`, `score`, `seize`, `strike`, `pickers`, `unit_ai`,
`ai_ferry`), their caller `ai_ferry/compose.rs` (added 2026-12-24: a callee trait and countable missing locals, no block logic) and the unit-bit readers in `step_finder.rs`; `crates/totctl/**` only to accept the policy's name; new `tools/ai_odds_check.py` and its evidence and
mutation record; a new small golden for the new policy; `docs/tracks/fragments/E1.md`.

## What must hold

1. `builtin-1` and `ai-v1` play byte for byte as before: their goldens, fingerprints and recorded games do not move. This is a test.
2. The new policy is a choice, never a default, and is not offered in the clients (slice E11).
3. The owner allowed this policy's unit AI to see the whole world (decision 0003 as amended). `Observation` does not change for anybody, and no order result, notice or log line may
   tell a person something their civ could not see. This is a test.
4. Campaigns over 8 seeds reach the date limit with no panic, no missing local and no endless visit; order log and checkpoint both replay.
5. Every kernel's native vectors still replay with the changed draw inputs. The combat-odds mode gets its own native vectors and mutations.
6. The tile's unit bit is asked from the live units, not written into the world.

## Report also

How the policy compares with `builtin-1` over the same seeds (cities, population, captures, idle units, units cut off at 21 runs, speed), as numbers and without a claim about
strength; and which parts of a unit's turn are engine policy, not native.

## Done when

Everything above holds, the whole gate is green (baseline and inventory excepted), and the pull request is ready.
