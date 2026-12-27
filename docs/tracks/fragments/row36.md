# Row 36: scenarios to watch, and how to win them

## (a) A watched game from the command line

`totplay` and `totdesktop` take `--watch=FILE`, `--seed=N`, `--bots=WHO`, `--follow=CIV`, `--speed=1..4` and `--film` (`crates/totui/src/client/start.rs`). It is what the start box does when *Watch* is chosen there, so the same file, seed and bots play the same game; a test compares the two. `--follow` moves the camera only.

- The file is found whatever its case and slashes, also by its whole path inside the Test of Time folder. A wrong one is answered with the files that have a part of its name, else with all scenarios; a wrong bot, civilization or number with what fits.
- What is wrong goes to the standard error, with exit code 2. `totdesktop` shows it in a box as well. On Windows `totplay` has no console, so it opens the browser and shows it there (*not tried on Windows*).
- Without `--watch` nothing changes. A word such as `--seed` alone is refused.
- The packaged download v0.16.0 does not know these words.

## Texts for the shared files

**`CHANGELOG.md`** (Unreleased): **Watch from the command line**: `totplay --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1`, the same for `totdesktop` (row 36).

**`docs/scenario-engine-baseline.json`**: part (a) changes `crates/totui/src/client/mod.rs` (one `mod` line).
