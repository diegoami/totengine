# Track E4 — Settler decision effects

This slice uses the role-5 evidence from the original's composed unit AI. The regular `original-units-1` selector still assigns Settlers to `builtin-1`. [Probe PR #842](https://github.com/diegoami/totengine/pull/842) · [Driver PR #844](https://github.com/diegoami/totengine/pull/844) · [Decision 0010](../../decisions/0010-unit-ai-wiring.md)

**Native probe.** `1/1:0` asks to found at `(20, 26)` and returns 1. `12/28:4` increments wait from 0 to 1, raises city 2 from size 1 to 2, asks to remove the unit and refresh the city, and returns 1. The probe stubs founding and removal. `13/1:3` selects the adjacent site `(39, 17)` across the map seam. `17/1:3` issues a site Go To to `(0, 12)`. These witnesses are individual decisions from four campaign snapshots. [E4 vectors](../../evidence/ai-settler-whole-vectors.txt)

**Static reading.** The founding exits `0x51b21a` and `0x51b224` and the join exit `0x51b0da` jump to the same return without replacing `-0xe8`. The call `0x4ee094` refreshes an open city window. The subsequent `0x467c89` redraws the map. The wait condition after `0x511360` reads the incremented byte as signed.

**Engine run.** The focused dispatcher tests replay the founding and joining decisions and verify the host effects. Founding consumes the unit through the engine's checked founding path, after the AI state is attached so the new city's production enters the queue. Composition reports the join's city and size. Dispatch validates them against the live unit and city before applying both size and removal. The directed join test verifies that a stale size or unit identity leaves both records intact. The record's wait byte survives a run, and the fifth wait switches to the founding exit in the directed test. That test stands in an existing city and verifies that the refused founding leaves the unit and city records intact. The direction and Go To tests exercise the decision entry point, before dispatcher movement. The road test exercises the normal turn-start pass and native unit loop for an excluded Settler with an existing road order.

## Runtime gate

Before generated Settlers can enter the native unit loop, the driver needs the role-5 continuation from `0x511491`, the plan and note effects, and the worker inputs and effects around `0x516a6e..0x517c24`. The current `ComposeInputs.work` is empty for land fighters. The E4 decision probe supplies terrain-work inputs and captures 174 road orders. It ends before `0x4a399a` executes the jobs, so it leaves the cadence of the dispatcher and visit unverified. The generated join witnesses all have a zero region limit at `0x61bcaa`. Any future admission needs a single owner of standing work and a fallback before the decision has changed orders, notes or RNG state. Preset founding and multi-map routes remain outside generated admission.

```sh
cargo test -p engine --lib settler_whole_
cargo test -p engine --lib native_whole_vectors
python3 tools/mutation_check.py crates/engine/src/native_ai/run.rs settler_whole_ docs/evidence/mutations/ai-settler-driver.json
```

## Registry entries

### `docs/evidence/README.md`

E4 driver preparation reuses four campaign witnesses from the composed Settler probe. The driver carries the wait byte through decisions, hands sites to the direction and Go To paths, and applies founding and joining after the AI state is attached. Settlers retain their existing policy and road-work pass. The boundaries are recorded in `docs/tracks/fragments/E4-driver.md`.

### `docs/evidence/mutations/README.md`

Use `ai-settler-driver.json` against `crates/engine/src/native_ai/run.rs` with the `settler_whole_` filter. It checks effect timing, removal on join, persisted wait input and increment, and rejection of a stale city size.
