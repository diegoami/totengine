# The spaceship, slices 1 to 3: a person's ship, from the first part to the end of the game

`crates/engine/src/spaceship.rs` has what the original's ship module computes: which parts count, the figures, the race, who fears it, the launch and what it does between the civilizations, which part a computer adds and when it launches, the loss with the capital, the arrival. The state is `SavedAiState::ships`, read from every file; El Aurens begins with a ship of three engines and three tanks.

* `tools/spaceship_check.py` runs the original's routines `0x5519b3`, `0x5515d0`, `0x55376f`, `0x5537c9`, `0x552c3e`, `0x551eb9`, `0x487d82` and `0x487d2b` in `civ2.bak` on 3,020 synthetic contexts; ours agree in all.
* What joins them is read, not run: who may build a part (`0x49f84d`), the finished part (`0x4c76a7`), the launch window (`0x5521e1`), the capital (`0x53d2bd`), the end of a round (`0x470672`, `0x4740f9`), ALPHACENTAURIARRIVAL (`0x5748d0`) and the score (`0x486be8`).
* Words 4 to 9 of the record are structurals, propulsion, fuel, habitation, life support, solar panels. A computer's ship carries one of each module at most, so its chance is about solar panels and the length of the flight.

## What a game does now (correction 4294967296, `spaceship::SPACESHIP`)

Asked for by every new game that has the race (`game_flags` bit 0x80 clear) and whose rules price the three rows. Older games, checkpoints and recordings go on as they began: there rows 36 to 38 are ordinary improvements, and no ship of a file is looked at or in the checksum.

* **Parts**: a person's city may build one when the Apollo Program has been built (destroyed since counts too), from the year 1 on or in any scenario, until the launch. A structural is one at once. Which component or module it is, the person says when their turn comes (`Decision::ShipPart`, input `ship-part DECISION KIND`; 1 propulsion, 2 fuel, 3 habitation, 4 life support, 5 solar panels). The original asks in the middle of the city's turn; nothing in between depends on it but the figures. Where no more of the group fit, the city keeps its shields.
* **Launch**: `launch-ship`, with any chance above 0. From the first launch of anybody a turn is a year.
* **Capital**: when it falls and no other takes its place, the ship returns or is destroyed, and parts not yet chosen are lost.
* **Arrival**, at the end of a round: the first ship of the game ends it (`Cause::Spaceship`, `Cause::RivalSpaceship`; reasons 1 and 2 for scripts), and one may play on. If the scenario has an ALPHACENTAURIARRIVAL event for this civ and size (the lesser of habitation and life support), its actions run instead and the game goes on; the civ is its TriggerAttacker. Later ships are only told of. There is no throw of dice for the chance in the original: it counts in the score.
* **Score**: colonists times chance; of the first ship that arrived it takes the citizens' place.
* **Computers**: a city that a file has at work on a part finishes it by the original's rule, and the ship is launched by it. **No computer chooses to begin one**: that is slice 4, with a correction of its own.
* For clients: `HumanSession::{has_ships, ship, ship_figures, ship_news}`. Here so far World > Spaceship, the question, and the news in the list of the turn; the window with a picture is slice 5. MCP and `seat` have the question and the launch.
* A game without the race cannot be chosen in the setup box yet (slice 4).

Mutations: `spaceship.json` (filter `spaceship`): 8; `spaceship-game.json` (filter `ship_tests`): 9; both `crates/engine/src/spaceship.rs`.

## Texts for the shared registries

CHANGELOG: **Spaceships.** With the Apollo Program built, your cities can build structurals, components and modules; World > Spaceship shows the ship's figures and launches it, and the first to reach Alpha Centauri ends the game. In The Lost Colony, Necrociv, El Aurens and Midgard the arrival does what their authors wrote. The computer players do not build ships yet. Games already begun go on as they were.
docs/evidence/README.md: `tools/spaceship_check.py`, `docs/evidence/spaceship.json`, `docs/evidence/spaceship-vectors.txt`: the original's spaceship, routine by routine.
Changed pinned files: `crates/tot-kit/src/sav.rs`, `crates/engine/src/`: `events.rs`, `player.rs`, `human.rs`, `human/checkpoint.rs`, `lib.rs`, `scenario.rs`, `movement.rs`; `crates/totui/src/client/`: `mod.rs`, `chrome.rs`.
