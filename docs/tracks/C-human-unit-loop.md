# Track C: the human player's unit loop `0x473127`

**Goal.** Port the routine that runs the unit AI for automated units of the human player (and the routines beside it) as an unwired, native-checked kernel, in the same style as `ai_ferry::units_loop`
(`tools/ai_loop_check.py` is the closest template).

**Owns.** a new module `crates/engine/src/ai_ferry/human_loop.rs`, new probes `tools/ai_human_loop_check.py` (and, if you split it, `tools/ai_human_turn_check.py`), their vectors/json in `docs/evidence/`,
a mutation list `docs/evidence/mutations/ai-human-loop.json`, `docs/tracks/fragments/C.md`. The orchestrator adds the `pub mod` line, the Makefile `py_compile` entry and the registries from your fragment.

## What is known
`0x473127`..`0x4734b8` (about 190 instructions): saves the active unit `0x60764e` and the slot count `0x607666`; when the debug flag `0x60763b & 1` is set it handles the active unit's special cases
(`0x56c960`, `0x472ce8`, `0x477090` with the string at `0x5d5180`); then loops over units: the active unit with the automate flag (`+6` bit `0x8000`) runs the dispatcher `0x51b2bf`, counts runs and at the twentieth spends the
movement (`0x56cddc`); otherwise a unit with no job (`0x4a399a`) is flagged and the idle `0x40bf70` is called; the view calls `0x45abc1`, `0x490851`, `0x5b0a5c`/`0x468ade` appear in network games (`0x607652` at least 3);
globals `0x5d1574`, `0x5dd1c4`, `0x5f5a6c`, `0x5d156c`, `0x67a6e0` gate the passes. It returns `-0x10`. Next to it: `0x4734b9` (a UI wait loop) and `0x47355b` (turn start). Disassemble with `tools/disasm.py 0x473127 0x500`.
Read first: `tools/ai_loop_check.py`, `tools/ai_dispatch_check.py`, `crates/engine/src/ai_ferry/units_loop.rs` (stubbing pattern: base-harness stubs such as `0x40d510`, `0x467c89`, `0x490851` are already installed by
`unit_loss_check.EXTRA_STUBS`; do not hook them again: a second hook pops a second return address).

## Method (per the repo's slice workflow)
1. Decode from the unpatched `civ2.bak`; write the probe that calls the routine whole (`Original.call`) over 2,000 deterministic random worlds with the UI calls and the dispatcher replaced by recorded, scripted stubs.
2. Implement the kernel; replay test `native_human_loop_vectors`; run the mutation list; kill every reachable mutation; document true equivalents (note slot 0: allow a live unit in slot 0 from the start, see track B).
3. If the routine is bigger than one slice, port it in blocks (entry from a sentinel frame, as the unit-AI blocks do) and say so in your fragment.

## Done when
Probe regenerates bit-identically, replay green, mutations killed or documented, fragment written (evidence README section text, mutation rows, Makefile entry, AGENTS step text), report sent.
