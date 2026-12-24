# Track T — crossing between maps, as kernels (owner, 2026-12-24)

Difficulty: H (reverse engineering). Model: the strongest available. Issues #22, #183.
Follow `docs/tracks/README.md`, its supplementary rules included.

## Owns

New files only: `crates/engine/src/<name>.rs` with the one `pub mod` line each needs in `lib.rs`; `tools/<name>_check.py`; `docs/evidence/<name>*`;
`docs/evidence/mutations/<name>*.json`; updates to `docs/evidence/tot-extensions.md`; `docs/tracks/fragments/T.md`.

## What

`docs/evidence/tot-extensions.md` ("First slices", item 3) names the next native pieces after `engine::map_transit`:

1. **The choice of map `0x573e89`**: how the human's command picks among several maps.
2. **The crossing `0x571fa0`**: cost, cargo and stack, sight, what happens with foreign units and orders. Split it if it is large.
3. **The transporter search `0x573c1f`**, only if the first two are done.

Each is a kernel over supplied maps, native-checked (1,000 to 2,000 contexts), replayed in Rust, with at least ten mutations and every reachable one killed.
Nothing calls them.

4. **A short design note** in `tot-extensions.md`: what `WorldState` must hold to play several maps, from what these kernels read and write. Checkpoints
   replay orders and store no world state, so the question is the state and its checksum, not the file.

## Rules

- No change to `WorldState`, saves, checkpoints, scenarios or clients. ToTPP may differ ("Native transport"): say so, claim nothing about it.
- Stop and report if a routine cannot be isolated.

## Done when

Kernels 1 and 2 are merged with probes and mutation records, and the note says what several maps would take.
