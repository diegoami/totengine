# Track E6 — city road work and sighting notes

Part of #117 and row 2 in the [standing goal](../../codex-goal.md). This part adds the land-work search and sighting notes to the [first live calls](E6-live-notes.md).

## City road work

**Native probe.** `tools/ai_work_site_check.py` runs the original `0x4ca873` with its native route search `0x48c9c5`. Its 2,000 surface overlays find 875 sites and make 3,264 native route calls. Cases cover same-owner and treaty cities, the regional census and range, road and railroad, bridge technology, a wrapping seam, blocked sites, and the order of targets.

**Native probe.** `tools/ai_work_scratch_check.py` runs the original `0x4c2b1f` over 2,000 worked-tile groups in city-phase mode. It finds 1,784 cached sites, including 846 groups with pollution weights. The Rust replay compares the cached site and accumulated weight.

**Static reading.** `0x4cb2f3` resets the site and weight before the city’s post-production totals. Each worked tile can supply a road or railroad site to `0x4c2a7b`, or accumulate pollution weight. The city phase at `0x4cb6ec` uses that scratch through `0x4cad56`. The land search walks toward same-civilization cities first, then eligible treaty cities, using route type 2 and a budget of 99. A candidate work tile held by another civilization or subject to a peaceful foreign claim refuses that city’s route.

**Engine policy.** The surface search reads the existing city census and projects live unit occupancy for the duration of the request. The pathfinder’s cache starts empty for each land search. The ordinary city phase calculates worked-tile scratch at the post-production refresh and passes it to the later work request. The request inserts into the owning AI table from the first live slice.

## Sighting notes

**Native probe.** The 4,000 retained unit-refresh overlays include 743 with sightings through `0x4796d0`. The Rust replay compares the original’s writes and call order, then compares the note-only result to the original’s ordered AI-note argument lists on the same overlays.

**Static reading.** The surface movement return calls unit refresh at `0x5500e2`, the unit placement wrapper calls it at `0x56a683`, and the paradrop capture continuation calls it at `0x4a9a08`. In ordinary occupation, the note refresh follows the change of city ownership. The original also refreshes on crossings between maps and has presentation paths for active-unit selection. Several maps are parked in the standing goal, and the generated AI has no active-unit screen. The engine’s bribery and lone-stack transfer remain open under #117 and #566.

**Engine policy.** The game supplies the 25-tile neighbourhood, the live stacks and the local cities to the existing refresh rules. The unit’s owner supplies the acting civilization for moves and creation. The refresh feeds the owning experimental AI table with the original call order. The existing engine owns contact, visibility and wake effects in play.

## Experimental campaign golden

**Engine run.** The seed-7, 70-round checkpoint keeps its authored setup, format and four fighting visits. The new city-work and sighting tables change the replay fingerprint after the opening city phases. The first changed order is on turn 51 and the final fingerprint is `862e9e53a3273bfb`, previously `1816cbdd27e895b3`. The test still compares the complete checkpoint byte for byte. The two legacy policy controls retain their existing fingerprints.

## Reproduction

```sh
python3 tools/ai_work_site_check.py --check docs/evidence
python3 tools/ai_work_scratch_check.py --check docs/evidence
cargo test -p engine --lib native_e6
cargo test -p engine --lib native_unit_refresh_vectors
```

## Eight installed campaigns

**Engine run.** Seeds 1–8 used the installed Original Rules, the example’s default map and five civilizations, and the 520-round limit. Every run reached round 520. The baseline uses the first E6 slice. The measured runtime tree uses `b553215c`. The later changes preserve the refresh result’s public type and refresh the experimental golden, with the same gameplay.

| Sum across eight seeds | Before | With work sites and sightings |
| --- | ---: | ---: |
| Fighters and defenders | 1,255 | 1,274 |
| Ships | 230 | 279 |
| Aircraft | 0 | 0 |
| Settlers | 406 | 448 |
| Diplomats and caravans still alive | 116 | 191 |
| Civilizations alive | 30 | 30 |
| Cities | 525 | 550 |
| Population | 2,171 | 2,331 |
| Buildings | 3,163 | 3,571 |
| Wonders | 154 | 163 |
| Advances | 1,066 | 1,081 |
| Cities changing hands | 149 | 120 |
| Unit visits | 414,958 | 423,052 |
| Visits cut off | 19 | 209 |
| Missing locals | 0 | 0 |

Seed 3’s two additional exits followed the losses of the last cities at `(65, 7)` and `(23, 35)` on rounds 418 and 517. In seed 8 the diagnostic counted 59 → 18 new ship IDs and 48 → 12 losses between round boundaries. Seeds 4 and 7 account for 198 of the 209 visits reaching the run limit. The standing goal tracks those visits in row 7.

## Gate

- `make fmt clippy` passed.
- Install-backed `make test` passed with 1118 Rust tests, 0 failed and 19 ignored, 186 Python tests and 27 golden cases. `builtin-1` and `ai-v1` replay controls passed.
- `cargo test -p totui --features desktop` passed with 187 tests, 0 failed and 12 ignored.
- `make check-browser` passed with 23 scripted paint cases and 25000 seeded inputs.
- GitHub CI passed all four checks.

The 19 mutations were caught and `totctl campaign` regenerated the complete experimental checkpoint byte for byte.
