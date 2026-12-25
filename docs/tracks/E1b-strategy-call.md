# Track E1b — the strategy pass is called (owner, 2026-12-24: "yes, wire it")

Difficulty: H. Model: the strongest available. Issue #117. Follow `docs/tracks/README.md`, its supplementary rules included.
Starts when E1 is merged. The calling halves of slices E3 and E5 of [decision 0010](../decisions/0010-unit-ai-wiring.md).

## What

`native_ai::strategy_pass` is the one marked place. Call there, in the original's order, `strategy_drops`, `strategy_tables` and `strategy_missions`, as
`docs/tracks/fragments/E3.md` and `E5.md` say ("What E1 must supply and call"), so that `original-units-1` plays with real policies, notes and missions, and its
garrisons can become Fortified.

## Owns

`crates/engine/src/native_ai.rs`, `crates/engine/src/native_ai/**`; `strategy_tables.rs` and `strategy_missions.rs` only for their interface; `turn.rs` and `statistics.rs` only so that the round's close does not wipe what the
unit AI keeps; `restart.rs` only to read the leader's expansion column and the landmass counts; the golden of `original-units-1`; new evidence and mutation files `native-ai-strategy*`; `docs/tracks/fragments/E1b.md`.

## Decisions already made

1. **Only games of this policy change.** `builtin-1` and `ai-v1`: goldens and fingerprints byte for byte, as a test.
2. **The pass reads every civ's tables**, so it must be computed for all of them. For a person's civ compute the tables and change nothing else: no order, no unit, no city, no
   government of a person is touched, although the original does touch some. That is engine policy; label it.
3. **Government calls are ignored** while `builtin-1` chooses governments, and the liked governments are not ported. **Production asks are ignored** until #119. Count both.
4. **Disbanding and upgrading are native and stay on.** Nothing replaces a disbanded unit yet. Measure it: units disbanded and upgraded, army size and cities lost over time. If a civ's defence
   collapses, report it before merging rather than adding a rule.
5. The new state joins the block's digest. No save, checkpoint or client change.

## Report also

The comparison E1 made (its fragment has the table), three ways on the same seeds: `builtin-1`, `original-units-1` before, `original-units-1` after. Fortified units, idle units in the open and
units cut off are the numbers to watch. Numbers, no claim about strength.

## Done when

The pass runs in campaigns over 8 seeds to the date limit, everything replays, the kernels' vectors still pass through the engine's own call, and the whole gate is green (baseline and inventory excepted).
