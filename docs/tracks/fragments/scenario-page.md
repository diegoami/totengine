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
- The start screen: those with a partner first (`Client::cards`), with a heading over each group, in one row. The words of the search stand beside the name of the game now. The list during a game keeps its order.
- If the program cannot be started, the sentence about it stays on the screen; before, Enter closed it at once.
- Tests: `client/tests/front.rs`, and `start_box.rs` (`assert_front` at 1024 x 768, 1366 x 768, 1600 x 900, 1882 x 1063 and 2560 x 1080 for every installed scenario). Mutations: `scenario-page.json`, `scenario-partner.json`, `start-screen.json`, `start-box.json`.
- Not seen: the page of the Falklands, which is a download and not installed where this was made.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The page of a scenario** is new and fills the window: play together with an AI partner that knows the scenario, with the number of test games it has won, play alone, or watch. Each button begins at once. Your side and the settings stand
  below with the author's values. The start screen puts the scenarios with a partner first and says how often it has won.
