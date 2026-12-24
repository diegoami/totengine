# Track Q — what only Test of Time has (OpenCiv2 wave, 2026-12-24)

Difficulty: H. Model: the strongest available. Issues #22, #183, #16, #117's map work.
Follow `docs/tracks/README.md`. Start in wave 2, after track N's first slice is merged.

## Owns

New `crates/engine/src/<name>.rs` for ToT-only kernels with the one `pub mod` line each needs in
`crates/engine/src/lib.rs`; `tools/<name>_check.py`; `docs/evidence/<name>*.json`;
`docs/evidence/tot-extensions.md` (the design note); after track N's slice 1, the engine's scenario
side: `crates/engine/src/scenario*.rs` and `tools/scenario_*.py`. Everything else through
`docs/tracks/fragments/Q.md`.

## What

Neither OpenCiv2 reference covers ToT's additions: several maps with transfers between them, the 0x33
saves, the extended units and advances, scenario overrides, and Lua events.

1. **The design note first** (`docs/evidence/tot-extensions.md`): what exists in the engine for each,
   what the original does that is known with evidence, what is unknown, and one bounded first slice.
2. **The map-link transit test `0x57393c(unit, x, y, map)`**: decoded whole but not ported
   (`docs/remote-handoff.md`, "Findings after the prologue"). Port it as a kernel that nothing calls
   yet, native-checked like the other kernels (the probe supplies the link table, since the engine has
   one map).
3. **One piece of the event language's semantics** on the engine side, chosen from what #16 lists as
   open and from the native result track P reports for S02.

## Rules

- No scenario is admitted by this work: the gates of #197 and #198 stay; experimental entry stays
  experimental. No Lua. No checkpoint or save format change.
- Every format or mechanics claim needs evidence under `docs/evidence/` or a check that re-derives it.
- Report unsupported behaviour; never substitute a rule to make a scenario run.

## Done when

The design note is merged, the transit kernel is merged with its probe and mutation record, and the
fragment says what the engine now knows about ToT's extensions and what it still does not.
