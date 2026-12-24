# Track O — OpenCiv2 specifications verified on ToT, then adapted (OpenCiv2 wave, 2026-12-24)

Difficulty: H (parity-sensitive). Model: the strongest available. Depends on nothing.
Issues #775, #777, #780. Follow `docs/tracks/README.md`.

## Owns

New files only: `crates/engine/src/<module>.rs` for each rule, with the one `pub mod` line it needs in
`crates/engine/src/lib.rs`; `tools/<module>_check.py`; `docs/evidence/<module>*.json` and
`docs/evidence/mutations/<module>*.json`. Changes to rows of `docs/evidence/openciv2-crosswalk.json`
and to the shared registries go into `docs/tracks/fragments/O.md`, one heading per target file.

## What

The Cleanroom's specifications are an index of rules, written for MGE. Take them in the order of
`ranked_opportunities` in `docs/evidence/openciv2-crosswalk.json`, skipping the AI families (A), the
scenario and editor families (S), networking (N) and presentation (P): those belong to other tracks or
wait for the owner.

1. **W05, pollution and global warming** (rank 2; epic #23). Today only clean-up exists.
2. Then the next eligible entry by rank that one native routine can settle, or say why none can.

## Method, for every rule

1. Read the specification as a reference and note its class: a claim about MGE.
2. Establish what ToT does with a native probe against `civ2.bak` (Unicorn; 1,000 to 2,000 contexts;
   new evidence file names, never overwrite vectors), then `tools/mutation_check.py` with at least ten
   mutations and every reachable one killed. The address of a routine comes from the ToT disassembly
   (`$TOTENGINE_DATA_DIR/t14/bak.asm`), never from the MGE addresses the specification cites.
3. Only then write Rust, with a replay test of the recorded contexts, wired into `make test`.
4. If MGE has the same routine, add one paired run in the pattern of `tools/edition_switch_check.py`
   and record the result for track P in the fragment. A difference is a finding, not a bug.
5. Copy no text. If a project-authored tool is adapted, add the attribution record of
   `docs/openciv2-reuse.md` to the evidence.

## Rules

- Never translate game code of the C/C++ reconstruction (`OPENCIV2_REFERENCE`): it is a reference and an
  index only, pending the owner's decision.
- No default rule changes beyond what the probe established; no AI wiring; no scenario formats.
- A claim enters `docs/evidence/README.md` only through the fragment.

## Done when

Each rule taken is merged with its probe, its vectors, its mutation record and its Rust test, and the
fragment updates the crosswalk row (implementation, evidence, issues) for it.
