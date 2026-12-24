# Track P — MGE against ToT, rule by rule (OpenCiv2 wave, 2026-12-24)

Difficulty: H. Model: the strongest available. Depends on nothing. Issues #778, #779, #775.
Follow `docs/tracks/README.md`.

## Owns

`tools/edition_*_check.py`, `docs/evidence/editions/**`, `docs/comparison-method.md`, and a new
`docs/evidence/editions/editions-matrix.json`. Row changes to
`docs/evidence/openciv2-crosswalk.json` (its `tot_difference` fields only) and the shared registries go
into `docs/tracks/fragments/P.md`.

## What

`tools/edition_switch_check.py` is the pattern: the same native routine run in `civ2.bak` and in the MGE
`civ2.exe`, every address read from the bytes, the Cleanroom's text and the engine evaluated separately.

1. **A case record** first, for #779: a versioned JSON record per case (profile, executable digests,
   initial state, supplied inputs, observation boundary, expected and actual per source, first
   difference), used by every probe of this track, with an offline check on synthetic data.
2. **Cases**, in this order: an AI production choice among controlled candidates (A02; verification
   only, nothing is wired), an event consumed once (S02; the native side, the engine side belongs to
   track Q), city growth and food at a turn transition (C05), corruption (C03), happiness (C04), combat
   with fixed draws (U06), a move's cost (U02), turn ordering (F04). Stop at a case whose routine
   cannot be isolated, and say why.
3. **The matrix**, for #778: every family of the catalogue classified as verified shared within stated
   bounds, likely shared, divergent, MGE-only, ToT-only, outside scope or unknown, each with its
   evidence path, in `editions-matrix.json` and as a table in `docs/comparison-method.md`. Only a
   paired observation earns "verified shared" or "divergent".

## Rules

- The rules of `docs/comparison-method.md` hold: agreement between the two modern implementations
  proves nothing about the original; an MGE/ToT difference is not a bug; no raw address comparison
  without correspondence; no assumed save or random-state compatibility; a missing observation is
  unknown.
- No engine change. Nothing runs under Wine here: native probes and static reading are the evidence.
- Installations are read-only; `CIVMGE_HOME` and `CIVTOT_HOME` name them.

## Done when

Each finished case has its probe, its record (reproducible with `--check`) and a row in the matrix; the
fragment lists the crosswalk rows whose label should change; the report names what stayed unknown.
