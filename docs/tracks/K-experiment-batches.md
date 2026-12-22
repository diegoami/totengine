# Track K: experiment batches for generated worlds

Owner-approved 2026-12-22, from the track F triage ([triage-report.md](triage-report.md)). Issue: #204, generated worlds only.

**Goal.** Resume an interrupted experiment and show where two runs first differ (#204, without scenario starts).

**Owns.** `crates/totctl/src/experiment.rs`, `crates/totctl/tests/experiment.rs`, the experiment lines of the usage text in `crates/totctl/src/main.rs`, `docs/experiment-manifests.md`, `docs/tracks/fragments/K.md`.

**Method.**
1. Resume a partly finished batch: verify finished recordings, rerun the rest, reject a changed manifest.
2. Compare two recordings and report the first differing round and order.
3. Outcome reports with stall and stop reasons; unknown objectives stay unknown.

**Done when.** An interrupted and resumed batch is byte-identical to an uninterrupted one, and the comparison finds a planted divergence. The scenario half of #204 stays open.

## Notes from the orchestrator

- Read #204 and `docs/experiment-manifests.md` in full first. Existing manifests and their outputs keep their meaning; a new output field or file needs a version note in that document.
- `crates/tot-record` and the engine are read-only for this track. If resume or comparison needs a change there, stop and report what is missing.
- Interrupt at more than one point in the test: between two runs, and inside a run (a partial recording must be detected and rerun, never trusted or silently deleted without saying so).
- Never overwrite a finished recording that fails verification: report it and stop that case, without losing the other cases' evidence.
- The scenario half of #204 (manifests that start from a scenario) stays open: it waits for #197.
