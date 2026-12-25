# Track V — the Go To freeze, then two city defects (owner, 2026-12-25)

Difficulty: H for slice 1 (parity of a loop), bounded for 2 and 3. Model: the strongest available. Issues #818, #809, #813.
Follow `docs/tracks/README.md`, its supplementary rules included.

## Slices, each its own pull request

1. **#818, first and alone.** A Go To over railroads never ends. Settle natively how the original's Go To ends when steps are free (`0x4a3369`, the finder `0x48e615`, its callers for a person's unit and for a
   computer civ's), and follow it. Whatever the probe finds, the walk must be **bounded on every map**; if the original itself could loop, bound it by a rule of ours and label it. Report as soon as this slice is ready; go on with the next
   without waiting.
2. **#809.** A razed capital no longer counts for distance; the connection of a city that has a Palace while another has one too. Mind that a Palace on another map does count (the issue says how such cities are kept).
3. **#813.** Citizens can work an airbase's and a transporter's tile, by the original's test.

## Owns

Slice 1: `crates/engine/src/{goto,step_finder,pathfinder,region}.rs`, `movement.rs` only if the native answer needs a step's result. Slices 2 and 3: `crates/engine/src/{yields,workers}.rs`, and `connections.rs`
if the connection rule lives there. All: tests whose expected numbers change, new `tools/<name>_check.py`, `docs/evidence/<name>*`, `docs/evidence/mutations/<name>*.json`, `docs/tracks/fragments/V.md`.

## Rules

- The reproduction of #818 becomes a test that cannot hang the suite: count steps and fail. A longer railroad loop, a person's and a computer civ's unit, and `Const.scn` as civ 5 past turn 4 (self-skipping without the installation) too.
- The policy `original-units-1` uses the same step finder: its golden, and those of `builtin-1` and `ai-v1`, change only for a native reason, each named.
- Expected values come from the original. Nothing is loosened.
