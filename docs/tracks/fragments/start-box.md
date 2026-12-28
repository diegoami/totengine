# The box before a scenario begins

Owner, by way of the coordinating session, 2026-12-28: the first thing one reads is the scenario and the button to begin.

- The original (`civ2.bak`, read statically): once a scenario is chosen it takes the text file with the scenario's name and the ending `.TXT` (`0x45e78b`) and shows its box `@SCENARIO` (`0x437740..0x437876`, the same at `0x41cb27` and `0x4fae28`). `%STRING0` is the scenario's name (64 bytes at `0x5f5e52`, word 2 of the file's scenario parameters), `%STRING1` and `%STRING2` are the first and the last date. The bit `0x04000000` of the call keeps empty lines in the text (`0x5615be`, `0x561640`). Without such a file comes `@SCENARIOLOADED` of `Game.txt`: the name and the dates. It is one box; Cancel goes back. Behind it stands `TITLE.GIF` of the folder, if there is one (`0x41c94a`, `0x463fdc`).
- Here: `resources/intro.rs` reads that box, with bounds; the older editions' scenarios have the same one. `^` begins a line, `^^` a centred one. A line broken by hand at the edge of the original's box goes on, since ours is wider: this is a guess by its length and how the next one begins. Market Garden's text stands as a list; it is read too.
- `client/brief.rs` is the box: name, dates, the author's words, what must be known before, the sides, and Begin, which has the frame. Options and "What is different here" are pages of it. The options do what they did and go into a recording as before.
- The preflight's lines are unchanged for the tools that read them (`tools/scenario_survey.py`); the box says them in plain words, and leaves out words of an events file that are nothing to the original either.
- Enter now presses the button in the frame there. Before, it began the game whatever Tab had chosen.
- Game > About This Scenario reads the author's words again, also after a save is loaded, from the installation.
- The title picture (`Title.gif` beside the scenario) stands at the right of the author's words, and "Larger" shows it as large as the box; the box is wider for it. The original has it behind its box; ours would hide the most of it. It is read under the bounds of the sheets, scaled once, and served only while the box is open (`Client::picture`, names `title-<mark>-small|large`). Both clients scale it smoothly, unlike the sheets.
- Entries of a list (`@options`) keep their lines; one goes on only if the first word of the next had hardly any room.
- A start or a file of events that the person has chosen is not said to be drawn by lot.
- `installed_art_shows_no_background_colour`: Caesar's and Napoleon's numbers came from whole sheets that their scripts name for summer and winter. They are not drawn whole: a season's sheets are cut like the scenario's own, which the test now does and checks. What is left are three specks in Caesar's support arrows and in a painted portrait, two in Germanicus' arrows. Seen on the screen: Caesar and Napoleon, their first turn; nothing wrong.
- The setup screen's button is still "Open scenario (experimental)".
- Checks: `docs/evidence/mutations/start-box.json` (`crates/totui/src/client/brief.rs`, `-p totui --lib`, filter `start_box`), `docs/evidence/mutations/start-box-words.json` (`crates/totui/src/resources/intro.rs`, filter `intro`); `every_start_box_has_room` goes through all pages of all installed scenarios.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The box before a scenario begins** has the scenario's name, its author's introduction and title picture, and a large button to begin. Options and what is different from the original have pages of their own. Game > About This Scenario shows the introduction again.
