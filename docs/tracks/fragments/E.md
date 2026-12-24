# Track E fragment: the design for wiring the unit AI

The record is [decision 0010](../../decisions/0010-unit-ai-wiring.md). Documents only: no code, tool, evidence or baseline changed. Text ready to paste, one heading per file.

## `docs/tracks/README.md` (track table, row E)

```
| E. Wiring design (docs only) | [E-wiring-design.md](E-wiring-design.md) | done: [decision 0010](../decisions/0010-unit-ai-wiring.md); its slices E1 to E12 follow, E1 after track R | none for the design |
```

## `AGENTS.md` (after "Kernels of the OpenCiv2 wave that nothing calls")

```
**Wiring the original unit AI**: [decision 0010](docs/decisions/0010-unit-ai-wiring.md) is the plan, with slices E1 to E12. It is a new policy, `original-units-1`; `builtin-1` stays
unchanged. Three facts to know before touching it: the turn-start strategy pass `0x505df1` writes most tables the unit AI reads and is mostly unported; `0x4a399a`, which the dispatcher
kernel calls a test, carries out the orders; and the tile's unit bit (`improvements & 1`) is not kept by ordinary moves, though the kernels read it.
```

In the paragraph above it, replace "`engine::ai_purchase` (C06's computer purchase phase) waits for the owner's AI decision and three undecoded inputs" by "`engine::ai_purchase` (C06's
computer purchase phase) is slice E7 of decision 0010; its three inputs come from `0x505df1` and `0x473ac9`".

## `docs/remote-handoff.md`

Above "Wiring prerequisites of the unit-AI kernels":

```
**Superseded by [decision 0010](decisions/0010-unit-ai-wiring.md), §State and §Inputs.** The list below predates steps 75 to 117.
City counts `0x5f6e70`, marks `0x5f7170` (the hut-facing bits), reputation `0x5f68c6` and ranks `0x607772` are in `ai_state`; the
note writers and the tails are ported; checkpoints replay and store no state.
```

Above "Where the unit-AI chain stands":

```
**Superseded by [decision 0010](decisions/0010-unit-ai-wiring.md), §What is ported.**
```

In "Findings after the prologue", replace the last sentence of the `0x512067` item by: "Exit `0x51b2a6` is a jump to `0x512067` (static)."

## `docs/tracks/fragments/O.md` (if still present) and `docs/tracks/openciv2-wave-report.md`

The computer purchase's "three undecoded inputs": `0x5f7270` and `0x5f68bf` are written by the strategy pass `0x505df1`; `0x6287e8` and `0x6287ec` by `0x473ac9` at the start of
each round, over the human civs (static, decision 0010).

## GitHub issues (the orchestrator decides)

* Suggested: one issue per slice E1, E3 and E5 under #117, and a note on #119 that E8 to E10 depend on it in generated games.
* The Go To search reads the stale unit bit in people's games too (`pathfinder.rs:314`); track R lists it as its follow-up 1.

## Integration levels (supplementary rule 1)

| | Unit AI, land path | Strategy pass `0x505df1` | Computer purchases |
| --- | --- | --- | --- |
| A specification | static reading | partly | yes |
| B original behaviour | yes, native, by block; 28% of the routine in sequence | static outline only | yes, native |
| C Rust kernel | yes, but the 57-instruction dispatch glue | city counts and hut marks only | yes |
| D checked against the original | yes, by block | those parts | yes |
| E called by the engine | no: slice E1 | those parts yes; the rest E3, E5 | no: slice E7 |
| F ordinary game | no | those parts yes | no |
| G client | no: E11 | not applicable | not applicable |

## Checks

`python3 tools/openciv2_crosswalk_check.py`, `python3 tools/coverage_matrix_check.py` and the links of both files. `make test` was not run: documents only.
