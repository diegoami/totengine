# Production with figures, and the Civilopedia by the Rules in force

By the coordinating session's order, 2026-12-28: lines 2 and 3 of `docs/screens.md`. In a scenario every unit is new, and nothing said what it can do.

- The list of what a city builds has the turns (`0x4eb188`) and a unit's attack, defence, moves, hit points and firepower at the end of its row (`0x4ec21a`), with the original's star for double defence against horse.
- A change that costs shields asks first, in the words of `@PRODCHANGE` (`0x4ecb46`), and says how many are lost. "Continue" goes back to the list. The rule was there before; only the question is new.
- The Civilopedia lists advances, improvements, wonders, units and grounds by the names and figures of the Rules in force: cost, upkeep, needs, what leads on, what goes out of date, yields, work, resources. What nobody can have is left out unless somebody has it.
- The effects come from the installation's `Pedia.txt`, line by line where the program has them (`0x52d3f1`, unit flags in order). A scenario's own has its author's words: Hannibal says who built a wonder.
- `Describe.txt` is the ordinary game's for most scenarios; its text is shown where the thing still bears its name. Without the file (open demo) the figures stand alone.
- Found on the way: a scenario's own text files were looked for in a folder that does not exist, so its `Game.txt` never spoke in our boxes. Now each box is sought in the scenario's folder, then `Original`, then the root (`0x486659`), in whatever letters the file is written.
- Tests: `client/tests/facts.rs`; mutations `docs/evidence/mutations/figures.json` (`crates/totui/src/client/figures.rs`) and `pedia-facts.json` (`crates/totui/src/client/facts.rs`), `-p totui --lib`, filter `facts`.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **What it costs and can do**: the production list shows turns and each unit's attack, defence, moves and hit points, and a change that would cost shields asks first.
- **A Civilopedia of the scenario you play**: names, costs, needs, effects and yields come from the Rules in force, and the effects in the words of the scenario's author.
- **A scenario's own messages**: boxes that its author rewrote in `Game.txt` are now shown in the author's words.
