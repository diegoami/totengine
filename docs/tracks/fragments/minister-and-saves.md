# The Foreign Minister, the tired unit, autosave and the City Report Options

By the coordinating session's order, 2026-12-28: lines 5, 6 and 7 of `docs/screens.md`.

- F3 has the person's power and reputation in the original's words (`0x4271e1`), and of every civ in contact the treaty, its attitude and, with an embassy (or Marco Polo's or the United Nations), government, gold and cities; "Intelligence" lists the advances that one side lacks and every city with its size, the capital and a wonder it builds (`0x426d1a`). `HumanSession::foreign_report` only looks: the attitude is weighed on a copy of the world. Civs without moods (scenarios and games of the older opponents) show none.
- Governments bear the names of the Rules in force in every window: Hannibal's Romans are a Republic.
- An attack by a unit with less than a whole move says with what part of its strength it fights, in the words of `@FATIGUE` (`0x54e2b7`), inside the box that asks for the attack anyway.
- A unit that has become a veteran is told once (`@PROMOTED`), found by the client from the view; the engine is unchanged.
- "Autosave each turn" is a Game Option and on: the game as the turn begins in `NAME.auto`, the turn before in `NAME.auto2`, `NAME` being the scenario's file or `game`. A person cannot type a dot in a name, so none of their saves is written over. The scenario's private copy goes with the save that drops out. Loading writes nothing.
- "City Report Options" (Game Options): nine of the original's eleven, by its own bits (`0x607642`) and names. Hunger, units without support and sales are always told, as there. Two have no counterpart here: invalid build instructions, and "Zoom-to-City".
- The preferences are in `game-options.json` as before; files without the new fields are read.
- Tests: `client/tests/valor.rs`, `client/tests/reports_and_saves.rs`; mutations in `docs/evidence/mutations/`: `minister.json` (`client/minister.rs`), `valor.json` (`client/valor.rs`), filter `valor`; `autosave.json` (`client/autosave.rs`), `autosave-files.json` (`client/storage.rs`), `city-reports.json` (`client/city_reports.rs`), filter `reports_and_saves`; all `-p totui --lib`.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The Foreign Minister reports**: your power and reputation, each civilization's attitude and treaty, and through an embassy its government, gold, advances and cities.
- **Autosave each turn**: this turn and the one before are kept in files of their own, never over yours. Game Options switch it off.
- **City Report Options**: choose which messages of your cities you want.
- **A tired unit is asked for before it attacks**, and a promotion to veteran is told.
