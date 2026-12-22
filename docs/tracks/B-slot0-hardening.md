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

### How to use the option (from track B0)

1. **Probes built on `base_case`:** add `slot0_rate=...` to the `rc.base_case(...)` call in `random_case`. Nothing else is needed: the slot is given when the unit is created, so slot-keyed
   tables stay right. `ai_apply` takes it from `ai_tail`; `ai_settler_city` and `ai_settler_site2` take it from `ai_settler_dest`.
2. **Realised share.** The pick is half "mover", half "lone unit", and half slot 0, half slot 1. Slot 1 does not tell `>= 0` from `> 0`, so at rate 0.25 only about one case in eight has a unit in slot 0.
   Probes that never add a unit on an empty tile get only the mover, about half the rate: `ai_air_budget`, `ai_apply`/`ai_tail`, `ai_dir`, `ai_dispatch`, `ai_empty`, `ai_ferry_explore`,
   `ai_ferry_own`, `ai_ferry_trade`, `ai_join`, `ai_pick`, `ai_ring_act`, `ai_ring_flag`, `ai_ring_scan`, `ai_ring_tail`, `ai_role1`, `ai_settler_found`, `ai_settler_maps`, `ai_settler_maps2`,
   `ai_settler_site`, `ai_settler_work`, `ai_terr`. Use about 0.5 there.
3. **Stacks.** The lone unit is alone when it is placed; units added later may join its tile (the mover's too). To put a stack mate in slot 0, call `rc.move_to_low_slot(case, unit, 0)` after the last
   `add_unit` and before any slot-keyed table is drawn, in cases where no unit holds that slot (it asserts this).
4. **Probes not built on `base_case`** (the option does not reach them; the brief lists them in B1 and B6): `ai_ferry_city`, `ai_ferry_entry`, `ai_ferry_role4`, `ai_ferry_role4b`, `ai_ferry_stack`,
   `ai_ferry_war_city`, `ai_rest*` (8 probes), `ai_diplomat`, `ai_caravan`, `ai_missile`. Import `ai_ring_common as rc` and call `rc.move_to_low_slot` as in 3, guarded by the probe's own draw. Importing the
   module alone leaves the vectors of these 17 probes unchanged (checked with `cmp`). Check that the vector line carries each unit's slot before relying on it in the Rust replay.
5. `case["slot0"]` is an older, unrelated flag (the first *city* in city slot 0).
6. `ai_loop` places its own unit in slot 0; do not turn `slot0_rate` on there without removing that code (both may pick slot 0).

Two more notes from B0: `docs/evidence/ai-rest-drop.json` differs from a regeneration on `main` in its `scope` text only (B6 refreshes it), and
slot 1 cannot kill a `>= 0` / `> 0` mutation, so state the share of cases with slot **0** live, not of the two slots together.

## Done when
Every probe in the group regenerates with slot 0 live in a stated share of cases, every reachable mutation killed, the Rust replay green, `cargo test -p engine --lib` green, report sent.
