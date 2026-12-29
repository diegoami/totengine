# The spaceship's window (slice 5)

By the coordinating session's order, 2026-12-28, on the lab session's slices 1 to 3 ([spaceship.md](spaceship.md)).

- **World, Spaceships (F12)**: the ship as the original draws it, put together from the pictures of the installation's `ss.dll` by the program's own table of 88 rows (`0x4adef5`): the hull by the number of structurals, the other parts at their places, those the hull does not carry yet as shadows, and the engines burning after the launch (`0x5d6ac0`). Checked by eye against all kinds of ships, not against a running original.
- Beside it the figures of the Spaceship Report (`0x5521e1`) by the installation's `Labels.txt`. Without `ss.dll` they stand alone. Nothing of the file is in the repository.
- **Everybody's ship** that has been begun can be looked at, as there (`0x553626`; no embassy is asked): `HumanSession::ships`, which only reads.
- **Launch…** asks as `LAUNCH` does; nothing is chosen beforehand, and the ship is shown again afterwards.
- `COMPONENT`, `MODULE`, `LAUNCHED`, `SPACERETURNS`, `SPACEDESTROYED`, `EAGLEHASLANDED` and `CENTAURI` (at the end of the game) have the installation's words, else ours.
- Not here: the other family of pictures (500 on, for the Fantasy game), the films, the picture's opening movement.
- The library is read with bounds (8 MiB, no offset is trusted); damaged ones have no picture.
- Tests: `client/tests/ship.rs`, `resources/ship_picture.rs`; mutations `docs/evidence/mutations/ship-window.json` (`crates/totui/src/client/ship.rs`) and `ship-picture.json` (`crates/totui/src/resources/ship_picture.rs`), `-p totui --lib`, filter `ship`. El Aurens, looked at by the lab session, has its author's names for the parts from its `Labels.txt`; it is not in the installation used here, where its test passes over it.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **See your spaceship grow**: World, Spaceships (F12) shows every civilization's ship as the original draws it, with its figures, and the launch.
