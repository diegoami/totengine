# The page of a scenario

Owner, 2027-01-01, before the Fall of the Roman Empire: the page did not tell that there is an AI that can win the game. It stood behind "Play with: nobody". The draft is the coordinating session's.

- `client/front.rs` is the first page, over the whole window. `Client::front` is its whole layout: a head (a third of the window, with the scenario's picture in the right 45 of a hundred; without a picture as high as its words),
  the cards for the ways to play, the sides, the settings and the links. It places a button and draws it in one step. The height is always 768, the width 1024 to 1792; what is left over goes between the parts.
- `client/brief.rs` keeps the pages behind it, in the box they had.
- **Who is a partner:** `Program::is_partner`, a program that can sit beside a person and has won in its newest measurement. It alone gets the gold card, the ♦, and the gold line on the start screen's card. Of the table's eight that is Rome, the Falklands and Hannibal's
  road. The others are named on the card for watching with their record, and have their page.
- **What opens:** the side of the partner, and Enter plays together. With another side the card says who has one, and Enter plays alone. `ScenarioChoice::usual` is the side without that, for `--play=` and `--watch=`, which sit nobody beside the person either.
- **Each button begins at once** (`front::Way`, `begin_this_way`). The row "Play with" is gone. Playing together does not change the opponents any more. The line under the figure says what is otherwise than in the test games: the difficulty, the
  barbarians, the opponents, the options; of several only that it was not measured so.
- Seeds, build, day and notes stand in "About the partner and its plan" only.
- **The author's words:** two lines of the running text; headings that stand in the middle and repeat the title are left to "Read more".
- The settings show their value; what the person has changed is gold, and the line above names the author's. "More options" has what has no place of its own.
- The start screen: those with a partner first (`Client::groups`), each group with a heading and rows of its own. The words of the search stand beside the name of the game now. The list during a game keeps its order.
- **A scroll bar** in place of the pages: the cards scroll by rows (`card_row`). It is the map's `Bar`, and `Client::hand` gives it to the adapters, so dragging it needed nothing new in either. The arrows go from the end of a row to the next and draw the rows along.
- **Sort** (`gallery::Sort`, kept as `scenario_sort` in `setup.json`): the date is the scenario's first turn by the engine's calendar (`resources/dates.rs`, `Scenario::when`, in months). "No date" is a calendar whose era or month is called otherwise than
  in the installation or in our list of eras. Of those installed here that is Midgard alone (Hel, Bor). Warring States stands at 116 B.C., for so its calendar counts; its script writes 351 BC over it, which no file tells without running the script.
- **B.C.**: the original writes months without an era, and in a game we do too. The cards, the page and the list of saved games say it where the number is below zero.
- **Versions** (`in_versions`): more than two scenarios with one name and one first year are one card, by the names of their folders; "Version" on the page is the list of starts. `first_start` opens the one played last.
- **The standard AI** (owner, 2027-01-01: "so that the splash screen shows what the AI can do"): `docs/play/standard.json`, read by `standard.rs`, has the original's AI on every side. Without a partner the card has a quiet line, the page a sentence about the side chosen, and `Page::Standard`
  the whole count with build and day. Where the file names a side whose objectives decide (`Scenario::decides`), the card speaks of the side that one is meant to play (`Scenario::meant`), and turns the count round where that is another (`Counted::ended`): in Constantine the Western Dyarchy decides and wins, so the Romans never win. Where each side is judged by its own it is the best one. The page says whose objectives decide. Draws are said with their number. The figures are those of a computer's side, and the page says so (`Counted::footing`): no upkeep at any level, and cheaper building above King; on King it costs the same, below it more. The table in the repository is empty until the count is done; then
  nothing is said. Tests bring their own (`standard::made_up`).
- **Sort by what the AI wins**: partners by their share, then the standard AI's share of games won, then drawn; who has not been counted stands last.
- Two scenarios with one name say from where on their folders differ; that with a picture comes first.
- The desktop client puts the edges of every area on whole pixels (`on_pixels`); thin lines lost a side in windows of some sizes.
- If the program cannot be started, the sentence about it stays on the screen; before, Enter closed it at once.
- **What a scenario is, whatever its folder is called** (owner's installation, 2027-01-01: `MGE CIVILWAR` had no partner). Each row of `players.json` and `standard.json` has a `mark`: FNV-1a over the scenario's file with its difficulty and barbarians' level (bytes 684 and 685) at zero, a file of an older edition as it is converted (`resources::edition::known_by`). So a copy with other levels written into it is the same scenario, and a loaded game, which has only the converted file, as well. `programs::Which` looks for the mark first, and for folder and file where no row has it: a file changed in any other way is known only there. Name, sides and first turn are not used, for the seven versions of the Fall of Rome have those in common. A new row gets its mark from `every_row_whose_scenario_is_here_has_its_mark`, which fails and names it. Without one, for want of the files: Caesar, Falklands, WWII, ROME and both of Ancient Empires 3500 BC.
- Tests: `client/tests/front.rs`, and `start_box.rs` (`assert_front` at 1024 x 768, 1366 x 768, 1600 x 900, 1882 x 1063 and 2560 x 1080 for every installed scenario). Mutations: `scenario-dates.json`, `scenario-versions.json`, `standard.json`, `scenario-page.json`, `scenario-partner.json`, `scenario-mark.json`, `start-screen.json`, `start-box.json`.
- Not seen: the page of the Falklands, which is a download and not installed where this was made.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The page of a scenario** is new and fills the window: play together with an AI partner that knows the scenario, with the number of test games it has won, play alone, or watch. Each button begins at once. Your side and the settings stand
  below with the author's values. The start screen puts the scenarios with a partner first and says how often it has won.
- **The start screen has a scroll bar** and sorts the scenarios by when they were played last, by the time in which they play, or by name. Dates before Christ say so.
- **What the standard AI can do** stands on the cards and pages of scenarios without a partner, where it has been counted, and the cards can be sorted by it.
