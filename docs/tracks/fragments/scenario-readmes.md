# The authors' ReadMes

The table is `docs/scenario-readmes.md`: what each author asks and promises, held against ToTEngine, with the faults in the order of how many players meet them.

* `resources/readme.rs` finds the ReadMes beside a scenario (or, for a start in a folder of starts, in the folder above) and reads `.txt`, HTML, RTF and Word 97 `.doc`, with bounds and for their letters alone. The start box has the button "Its author's ReadMe" (`Page::Manual`), the menu Game "Read Me" (`Action::ReadMe`).
* `resources/meant.rs` names the sides that an author means, for 72 start files. The start box chooses the first of them if the file's own side is none. Watching from the command line follows the file's side as before, and the lab's tables are unchanged.
* `client::text` shows the letters 0x80 to 0x9f as Windows does. Stored texts and recordings keep them as they were.
* `sets::before_the_game` says whether an author's set stands in place already; then no lot is drawn. This changed Total War's `TotalWar_BR.scn` and `TotalWar_US.scn` in the wiki's flat archives.
* Checked in `civ2.bak`, static: the step's price (`0x54eb07`) and the defence (`0x53f6bd`, `0x53fa8a`) read the terrain table by the ground's number alone (`0x5700ff`), not by the resource, as here.
* No correction bit, no change of a save, a checkpoint or a recording.

Mutations: `readmes.json` (`crates/totui/src/resources/readme.rs`, filter `readme`): 4; `meant-sides.json` (`crates/totui/src/client/scenario.rs`, filter `the_side_chosen_first`): 1; `own-events-in-place.json` (`crates/totui/src/resources.rs`, filter `installed_british_start`): 1; all with `-p totui --lib` and killed.

## Texts for the shared registries

CHANGELOG: The start box and the menu Game show a scenario's ReadMe. The box chooses a side that the author means a person to play. Quotation marks and dashes of Windows are shown in events. Total War's British start has its own events wherever its files lie.
docs/evidence/mutations/README.md: the three files above.
