# Track I fragment: follow-up sweep

## CHANGELOG.md (under [Unreleased])

### Follow-ups

- Both clients: paging inside a save inspection report keeps the file list's page (#372); the inspection picker lists only the SAV files directly in `Original`
  (#373); the citizen strip pages the sixteen editable specialist slots and says that later slots stay entertainers (#349); the city-window refusal no longer says
  "surface" (#347).
- The preflight names the 0x33 variant, not the whole layout, as unsupported (#348).
- Evidence: the city population figure is native at every size (#463); the dependency-capture limits are current (#370); a scripted route restores a scenario
  checkpoint in Chromium and SDL after the source save is replaced and removed (#371). Observations have a test for own-unit orders only (#462).

## docs/evidence/README.md

### City population figure (#463)

`tools/population_text_check.py` executes unpatched `civ2.bak` `0x42fb9b` (a city's count: the sum 1..size, at least 1), `0x42fc04` (a civilization's total,
1..32000), `0x42fd7d` and `0x42fcc9` (the text: the count, with a thousands comma from 100 on, followed by `0,000`) on synthetic city records, for sizes 0..127
and four civilizations: `population-text.json`, `population-text-vectors.txt`. So the figure is 10,000 × n(n+1)/2 at every size (10,000 at size 0, which no live
city has). `city_population_matches_the_native_text_at_every_size` holds the client to it. The client does not clamp the civilization total at 32000.

### Scenario source recovery through both clients (#371)

`tools/check_scenario_recovery.py` (with `check_scenario_recovery.cjs`) copies the install to a private folder, saves an `Original/Ph_Auto2.SAV` checkpoint in
Chromium, overwrites the save and restores in Chromium, removes it and restores in SDL on a private Xvfb; both re-saved checkpoints equal the first byte for byte,
and without the private `.scenario-inputs` copy the restore fails. `scenario-source-recovery.json` records lengths and SHA-256 values of one run; the checkpoint
hash differs between runs because scenario entry draws a random seed.

## Makefile (test target, with the other py_compile lines)

`python3 -m py_compile tools/population_text_check.py tools/check_scenario_recovery.py`

## docs/manual.md (Requirements)

The sentence "Without a ToT installation you can still run the small ... Open demo profile, optionally with the separately licensed Isotrident artwork pack" is
wrong: the demo does not start without the pack. Proposed:

> Without a ToT installation you can still run the small, independently authored **Open demo** profile. It needs the separately licensed
> [Isotrident artwork pack](ui/freeciv-assessment.md), which the v0.16.0 download includes; a build from source does not (see the README's "Play it").

## docs/plan.md (Baseline and remaining work)

It still says "Latest release: **v0.18.0**". Replace that paragraph with: latest release v0.28.0 (2026-12-23), see `v0.28.0-readiness.md`; packaged clients v0.16.0.

## AGENTS.md (proposal for the owner, #569; not applied)

`AGENTS.md` is 2,050 lines; lines 117 to the end ("Status shorthand") are release history that every session loads.

1. Move everything from `## Status shorthand` to the end, unchanged, into `docs/history/agents-status.md`.
2. Before that, lift any standing owner decision that exists only in the history into "Hard rules" (this track did not audit the history for them).
3. Put this block in its place and keep it current, replacing it rather than appending:

```markdown
## Current work (2026-12-23)

- Latest release: v0.28.0 (source). Newest packaged clients: v0.16.0.
- Open milestone: 33, v0.29.0 "Ending a game". Parallel tracks: `docs/tracks/README.md`, state in `docs/tracks/STATUS.md`.
- Queue: GitHub issues; scoping in `BACKLOG.md` and `docs/milestones.md`.
- Owner decisions open: the spaceship (#97), wiring the ported unit AI (`docs/tracks/E-wiring-design.md`), per-turn staging against general mechanics (#570).
- History: `CHANGELOG.md`, `docs/v*-readiness.md`, `docs/history/agents-status.md`.
```

A check that fails `make test` when `BACKLOG.md` does not name the newest tag (the issue's optional item) is not written.
