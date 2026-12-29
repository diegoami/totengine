# The spaceship, slice 1: state and figures

`crates/engine/src/spaceship.rs` has what the original's ship module computes: which parts count, the figures, the race, who fears it, the launch and what it does between the civilizations, which part a computer adds and when it launches, the loss with the capital, the arrival. The state is `SavedAiState::ships`, read from every file; El Aurens begins with a ship of three engines and three tanks. **Nothing plays otherwise yet**: the following slices call these functions (plan: `spaceship-plan.md`).

* `tools/spaceship_check.py` runs the original's routines `0x5519b3`, `0x5515d0`, `0x55376f`, `0x5537c9`, `0x552c3e`, `0x551eb9`, `0x487d82` and `0x487d2b` in `civ2.bak` on 3,020 synthetic contexts; ours agree in all.
* Words 4 to 9 of the record are structurals, propulsion, fuel, habitation, life support, solar panels.
* A computer's ship carries one of each module at most, so its chance is about solar panels and the length of the flight.
* Left out of the replay: the original clears seven words at `0x5f7380` of each person when a computer begins a ship; what they mean is for slice 4.
* The state is not part of the checksum yet; that comes with the correction of slice 2, for older games have ships in their files that they never looked at.

Mutations: `spaceship.json` (`crates/engine/src/spaceship.rs`, filter `native_spaceships`): 8.

## Texts for the shared registries

CHANGELOG: nothing for players yet.
docs/evidence/README.md: `tools/spaceship_check.py`, `docs/evidence/spaceship.json`, `docs/evidence/spaceship-vectors.txt`: the original's spaceship, routine by routine.
Changed pinned files: `crates/tot-kit/src/sav.rs`, `crates/tot-kit/src/lib.rs`.
