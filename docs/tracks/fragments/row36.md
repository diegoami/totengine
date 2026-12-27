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

## (b) The arena opens files as the clients do

`arena` and `watch_scenario` are examples of `totui` now (`cargo run --release -p totui --example arena`) and open a scenario through `totui::watched`, which the clients use as well: older files converted, their Rules completed, their events read their way and by the seat, folders above lending what is missing. A file has to lie in the installation of `CIVTOT_HOME`. A test holds the client's `--watch` game against the arena's for a converted file, with and without an events file for the seat, and for one of today's. Sixteen games of the bench on `6089c79f` came out as they were (the Fall of Rome, AE 1200 BC, Hannibal, Constantine; seeds 1 to 4).

**`docs/scenario-engine-baseline.json`**: part (b) changes `crates/totui/src/lib.rs` (one `mod` line) and `crates/totui/src/client/scenario.rs` (the seat chosen first, moved into `watched`).

**`Makefile`** (`test`): `python3 -m unittest discover -s tools -p 'test_scenario_guide.py'`, and `tools/scenario_guide.py` in a `py_compile` line.

## No objectives, no winner

Many scenarios, most of them of the older editions, set no objectives, or count some and leave every threshold at 0. The start box says "No objectives: nobody can win.", and the result box says it at the end. `watched::can_be_won` agrees with the count of objectives in a started game for every installed scenario of both editions. Changes `crates/totui/src/client/scenario.rs` (pinned) and `result.rs`.
