# Let the AI play, and a list that can be closed and sized

Owner, 2027-01-01, in front of the first plan of the day: "Now I have started, I cannot resize the plan of the day, or close it for that matter. What if I want to just start the bot".
[How it is used](../../play/together.md).

- **What was wrong.** With the list open Shift+J set the mode to playing on, but the open list kept the program still: nothing happened, and nothing said why. It was not offered there either. And everything stopped
  the program until about a dozen things were unticked.
- **`client/together/play.rs`** has the three spans (`Span`), the box that asks, the speeds (`watch::Speed`, the same as of a watched game), and what stops a program that plays on. `let_it_play` begins from any state: the
  list (its ticks hold for the day), a list being made, a proposal (it is taken), and the person's own play (the program begins its day anew).
- **`Mode::PlaysOn` with `Span::Always` is what "Watch it play" was**; the flag for that is gone.
- **What is important from the start:** `Treaty`, `Danger` and `CityLost`. New beside the old matters are `Danger`, `Threat` (an enemy comes near a city) and `CityLost` (before it was one with the loss of a unit).
  `Threat` was the first choice and is off: in 25 turns of The Fall of Rome (seed 26241) it made 37 stops, `Danger` makes 19 (`how_often_something_important_comes`, ignored; it prints and proves nothing).
- **`together.json` has form 3.** Of form 2 only the choice of matters is dropped, for everything was ticked there; older ones are not read, as before.
- **Closing does nothing.** `View` says how a list that waits is shown: in full, as a strip, or away. `plan_waits` is for the program (it does nothing), `plan_open` for the screen. Escape only closes; "One by one" is a key of its own.
- **A plan whose program was stopped** (`Plan::halted`) asks for what is left, and what was refused stays refused. Before, a stop in the middle of a plan would have gone on with the plan.
- **The matters are for the playing alone.** While a plan is carried out step by step, a loss or a new enemy is always a surprise that is asked about, whatever is ticked.
- **A battle on the screen no longer eats a key or click while the program plays** (`begin_play`): it would have taken the first press on "Stop, I play".
- **Width:** `Enhancements::list`, `Input::ListEdge`, `Hand::list_edge`, between 290 px and what leaves the map 420 px. On a stage of 1024 px both cannot be had, and the list keeps its 290.
- **The record** has `together.plays_on`: how, from which order and turn, to which. Orders in between had nobody's yes, and are no agreement of the person's.

## Checks

- `cargo test -p totui --lib client::together`. The three choices from the list, a closed list, a list being made, a proposal and by hand (`it_is_let_play_…`); four turns until stopped are the program's own game and replay to the same board
  (`until_it_is_stopped_it_plays_its_own_game`); closing, strip, edge (`the_list_can_be_put_away_and_sized`); no key on another at five widths in eight states (`nothing_overlaps_beside_the_list`).
- A whole game, ignored because it takes minutes: `TOTENGINE_LET_PLAY=1 TOTENGINE_OWN_GAME=FILE cargo test --release -p totui --lib -- --ignored a_whole_game`. The Fall of Rome, seed 26240, all 111 turns: order for order and with the same last
  board as the game that `judge.py --orders` wrote.
- `tools/check_play_input.js`: the edge of the list in the browser. `tools/check_let_it_play.cjs OUT`: The Fall of Rome in the real browser client, from the first list over strip, closing and one turn to turn 2 and the stop. It found
  two faults that no other test had: the browser did not keep the new width, and at the fastest speed it refused the click on "Stop, I play" because the picture had changed under it.
- Mutations: `together-play.json`, `together-strip.json`, and the new rows of `together-plan.json`.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Let the AI play**: beside a program that knows the scenario a large key lets it play for this turn, until something important, or until you stop it, at four speeds. The plan of the day can be closed, made a strip and
  sized, and units that stay are closed headings.
