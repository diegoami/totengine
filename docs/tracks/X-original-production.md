# Track X — the original's production choices (owner, 2026-12-25)

Difficulty: H, and long (`0x47e26b` alone is about 8,000 instructions). Model: the strongest available. Issue #119, under #117.
**Starts when track E1b is merged.** Follow `docs/tracks/README.md`, its supplementary rules included.

**Owner's decision (2026-12-25):** port the original computer players' production choices next, before ships and aircraft (slices E9 and E10 of [decision 0010](../decisions/0010-unit-ai-wiring.md)). It lifts, for
production, #119's old condition that the clients be complete first.

Slices 1 through 11 are merged. The Rust chooser, wrapper and transient state adapter have no gameplay caller. The owner decides when slice 12 may connect them to `original-units-1`. The tested commits, native counts and workspace gates are in [STATUS.md](STATUS.md).

## Starting point of the port

- The whole chooser runs natively: `tools/ai_production_compare.py` (918 cases, regressions to keep) and `tools/edition_ai_build_check.py` (2,860 contexts; what it reads outside its wonder table is recorded in
  `docs/evidence/editions/case-A02-ai-build.json`).
- Its inputs: the strategy pass's tables (`engine::strategy_tables`), notes, attitudes, ranks; eligibility `0x49ed55`, `0x49f381`, `0x49f2ab`.
- Not ported: the chooser itself; its wrapper `0x434d81(city, mode)`, which the strategy pass, the purchase phase and captures ask; hurrying and selling.

## Slices, each its own pull request

1. **The map** (documents and a probe, no kernel). Cut `0x47e26b` into parts at addresses where few locals pass, with each part's inputs, outputs, callees, draws and size; say what `0x434d81` and its callers do. Extend the harness so that
   **the score of every candidate** can be read, not only the choice. Propose the order. Stop and report: the orchestrator confirms the cut before the porting begins.
2. **The parts**, one kernel slice each: 1,000 to 2,000 native contexts, a Rust replay on scores and choice, mutations. Nothing calls them.
3. **The whole chooser in one sequence**, and the wrapper `0x434d81`: the 918 cases, track P's 2,860 contexts and fresh contexts not used while porting.
4. **The call** (a slice of its own, after the owner sees the numbers): in games of the experimental policy only.

**The cut is confirmed (orchestrator, 2026-12-25)** after slice 1: 5,808 contexts, part by part and whole, 0 differ. [The map](../evidence/original-production.md) holds the parts and slices 2 to 12, which replace items 2 to 4 above. Accepted with it:

- the stray byte of the wonder part is read as 0 where the state does not define it (engine policy), and such contexts are counted;
- new contexts have **computed** city totals; the 918 and track P's ran with zero totals and stay as regressions;
- eligibility (slice 3) is part of this track; the call (slice 12) changes the city phase and waits for the owner.

## Owns

New `crates/engine/src/original_production.rs` or a directory of that name, with its one `pub mod` line in `lib.rs`; new `tools/original_production_check.py`; `docs/evidence/original-production*`;
`docs/evidence/mutations/original-production*.json`; `docs/tracks/fragments/X.md`. Slice 4's files are listed when it is briefed.

## Rules

- `builtin-1`, `ai-v1` and every client keep their behaviour. No scenario is admitted; no save, checkpoint or version change.
- Expected values come from `civ2.bak`. The read outside the wonder table is reproduced where it is defined by the state and reported where it is not.
- Unsupported contexts (network, several maps, spaceships while #97 is open) fail by name; they are not guessed.
- Vector files stay under 6 MB each and are committed once, when final.

## Done when

The whole chooser and its wrapper replay natively with scores, choices and random state, and the fragment says what calling them changes: ships, aircraft, replacement of retired units.
