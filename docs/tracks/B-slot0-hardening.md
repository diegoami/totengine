# Track B: slot-0 hardening of the AI probes (review #741, scoped limitation)

**Why.** The unit-AI probes allocate units from slot 2 (`tools/ai_ring_common.add_unit`), so every equivalence that rests on "unit slot 0 is unused" (`head >= 0` vs `> 0`, stack-head and mover-slot tests, ...)
is only proven over those worlds. The native allocator can hand out slot 0 (`docs/evidence/unit-create-vectors.txt`), and only the loop probe (`tools/ai_loop_check.py`) places a live unit there.
The paragraph "Scope of the slot-0 equivalents" in `docs/evidence/mutations/README.md` records the limit. This track removes it block by block.

## B0 (first, one session): the harness helper
**Owns:** `tools/ai_ring_common.py`, `docs/tracks/fragments/B0.md`. Add an opt-in to `add_unit` / `base_case`: a case option `slot0_rate` (default 0.0, so every existing vector stays bit-identical) that, with that probability,
reassigns one lone unit (or the mover) to slot 0 or slot 1 exactly as `tools/ai_loop_check.py` does (`case["placement"]` and `u["slot"]`). Prove: every existing probe regenerates identically (`cmp` of the vector files for all
`tools/ai_*_check.py` with default arguments; write the loop in your report). Document the option in the module docstring. Small; merge before B1-B6.

## B1-B6 (after B0 is merged; up to three at a time, each owns its blocks only)
For each probe in the group: set `slot0_rate` (about 0.25) in its `random_case`, regenerate the vectors and the report json, update the count assertions in the Rust replay test (the numbers printed by the failing
assertion; the tests were written with placeholder counts first, same pattern), re-run the **whole** mutation list for that block (`tools/mutation_check.py`; the runner edits the source file, so run one list at a time
and let it finish or SIGINT it), kill every mutation that now becomes reachable, fix the kernel if the replay finds a real mismatch (that is a real finding: report it), and move each former "slot 0 is unused" equivalent
to "killed" in your fragment (give the new breakage count per list for the registries).

| Group | Probes (`tools/`) | Kernels | Mutation lists (`docs/evidence/mutations/`) |
|---|---|---|---|
| B1 ring and ferry | `ai_ring_*`, `ai_ferry_*` | `ai_ferry.rs`, `ai_ferry/ring.rs`, `ai_ferry/pickers.rs` | `ai-ring-*`, `ai-ferry-*` |
| B2 settler | `ai_settler_*` | `ai_ferry/settler.rs` | `ai-settler-*` |
| B3 air and notes | `ai_air_*`, `ai_notes_check.py` | `ai_ferry/air.rs`, `ai_ferry/notes.rs` | `ai-air*`, `ai-notes` |
| B4 role blocks | `ai_tail`, `ai_apply`, `ai_goto`, `ai_role1`, `ai_join`, `ai_walk` | `tail.rs`, `goto_block.rs`, `role1.rs`, `join.rs`, `walk.rs` | the same names |
| B5 direction loop | `ai_tile`, `ai_score`, `ai_dir`, `ai_terr`, `ai_foe`, `ai_hold`, `ai_seize`, `ai_strike`, `ai_empty`, `ai_shore`, `ai_ahead`, `ai_pick`, `ai_dispatch` | the matching modules | the same names |
| B6 rest, diplomat, caravan, missile | `ai_rest_*`, `ai_diplomat`, `ai_caravan`, `ai_missile` | `ai_rest.rs`, `ai_diplomat.rs`, `ai_caravan.rs`, `ai_missile.rs` | `ai-rest*`, `ai-diplomat`, `ai-caravan`, `ai-missile` |

**Owns (per group):** the group's probes, vectors (`docs/evidence/ai-*-vectors.txt` and `.json`), kernels' test-count assertions and mutation lists (anchors only if the source text changes), and `docs/tracks/fragments/B<n>.md`.
A kernel logic fix needs a note in the fragment; do not widen scope to other blocks. If a block's world cannot hold slot 0 (a probe that fixes slot numbers by design), say why in the fragment and keep the limit documented.

## Done when
Every probe in the group regenerates with slot 0 live in a stated share of cases, every reachable mutation killed, the Rust replay green, `cargo test -p engine --lib` green, report sent.
