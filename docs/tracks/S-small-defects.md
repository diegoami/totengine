# Track S — three confirmed engine defects (owner, 2026-12-24)

Difficulty: slices 1 and 2 are bounded parity fixes; slice 3 is H. Model: the strongest available. Issues #800, #804, #799.
Follow `docs/tracks/README.md`, its supplementary rules included.

## Owns

- Slices 1 and 2: `crates/engine/src/{nuclear,yields}.rs`; tests elsewhere whose expected numbers the fixes change; new `tools/<name>_check.py`,
  `docs/evidence/<name>*` and `docs/evidence/mutations/<name>*.json`; `docs/tracks/fragments/S.md`.
- Slice 1 also (approved by the orchestrator, 2026-12-24): passing `rules` through `missile_strike` in `air.rs` and at `diplomat.rs:516`, and `blast_tiles_around` in
  `pollution.rs` made `pub(crate)`, so that the engine has one blast rule.
- Slice 3, **only after track R is merged**: `crates/engine/src/{events,effects,capital,capture,civil_war,no_schism,scenario,player,airdrop,incite}.rs`, as far as the wiring needs.

## Slices, each its own commit and fragment section

1. **#800.** After a blast, `map.road` and `map.rail` follow bits `0x10` and `0x20`. Correct the constants' names and the text that mixes them up. The regression
   test fails first. Settle the impassable-tile difference (`0x570e21`; `engine::pollution::blast_tiles_around` has the exact version): use the native rule
   if the evidence covers it, and prefer one shared function over two.
2. **#804.** No waste in a city whose current production is a Palace while no other city of its civ has one (`0x4c3cf9`..`0x4c3d17`). Take the exact condition from the
   native routine, with a probe or track P's harness (`tools/edition_corruption_check.py`), and replay native values in Rust. `tools/city_totals_check.py` must still match.
3. **#799, after R.** Wire the NOSCHISM gate as `docs/tracks/fragments/Q.md` describes; native order and actions as recorded there. Correct the preflight text. Only
   scenarios with NOSCHISM events may change.

## Rules

- Expected values come from the original. A changed expectation or golden is listed with its native reason; nothing is loosened.
- Nothing else changes: no other rule, no format, no AI wiring, no scenario admitted.

## Done when

Each issue's acceptance is met and its tests are green; after slice 2, report and stop. The orchestrator says when slice 3 may start.
