# Units lost in battle

The original keeps a byte for each civilization and unit type at `0x5f69d0` (save: 304 bytes into the civilization's block) and adds one for everyone whom a battle takes off the map (`0x53fd49`): the loser, its stack, the cargo of a sunk ship. A byte stays at 255. The score adds them up and multiplies them with the scenario's number (`0x486d9d`); a new tribe in the seat begins at 0.

* `SavedAiState::casualties`, `WorldState::count_casualty`, and in the score `kills`, which was always 0. The formula itself had been checked before (`tools/victory_check.py`).
* The counts of the file go on: Kyokujitsu's late start brings 1,188 for one side.
* `tools/casualties_check.py` runs the 1,300 moves of `unit_loss_check.py` again in `civ2.bak` and reads the counters; the engine agrees in all, 741 of them with losses. My first reading left out the cargo; the probe showed it.
* No correction and nothing new in a save, a recording or the checksum: the counts follow from what was played, and no player looks at them. Only the score at the end differs. An older game that is loaded again shows the new score.
* The Defense Minister's report says the person's losses by type instead of "not recorded yet".

Mutations: `casualties.json` (`crates/engine/src/combat.rs`, filter `native_casualties`): 1; `casualties-byte.json` (`crates/engine/src/losses.rs`, the same): 1; `casualties-score.json` (`crates/engine/src/victory.rs`, filter `the_score_counts_the_lost`): 1.

## Texts for the shared registries

CHANGELOG: Units lost in battle count in the score, as in the original; the Defense Minister tells them.
docs/evidence/README.md: `tools/casualties_check.py`, `docs/evidence/casualties.json`, `docs/evidence/casualties-vectors.txt`: whom the original counts as lost in battle.
Changed pinned files: `crates/tot-kit/src/sav.rs`.
