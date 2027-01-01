# Autoplay, and the panel that says what happens

Owner, 2027-01-01, in front of the first plan of the day: "I cannot resize the plan of the day, or close it for that matter. What if I want to just start the bot". Later the same day: everything is to be told in the panel at the
right "instead of putting the messages in the map", slowly enough to read, with the keys of a recorder. [How it is used](../../play/together.md).

- **What was wrong.** With the list open Shift+J set the mode to playing on, but the open list kept the program still: nothing happened, and nothing said why. And everything stopped the program until about a dozen
  things were unticked.
- **`client/teller.rs` is the panel.** A `Deed` is one thing that happens, in the same form for everybody; `tell` shows it and has the game wait. `may_go_on` is the one gate before the next move, for the program's orders
  (`together_tick`) and for the others' (`Input::Tick`). `Pace` has six steps. It is only how long a tick does nothing: one game at two paces has the same orders and the same board (`a_pace_changes_nothing`).
- **One pace, one thing.** In a game without a program the original's "Show enemy moves" says whether their moves are shown, and the slider's right end is that option off. "No pause after enemy moves" and "Fast piece slide" still
  do what they say. The speeds of a watched game (`watch::Speed`) are another matter and stay.
- **An attack of a program is announced before it is fought** (`Together::auto`), with the same forecast as the card that asks. Of an attack by the others the engine tells only when it is over, so no chance is shown.
- **Heaps** (`teller::Heap`): sales in a row, and what is built and bought in a row, are one deed; each is given to the game at once, and the heap stands for the time of one move. What comes after waits for that
  (`Together::untold`). The steps of one unit are one deed (`goes_further`).
- **Taken off the map:** the plate at a battle's square (who won, hit points, promotion), now in the panel and the list; the box "Opponents are moving", now "The others move …" in the panel; the large keys and the card of the
  program. Still over the map: what asks for an answer, the boxes for great news, the panel with the odds beside an enemy and the map's tips, which the person asks for with the pointer. Two switches of the
  Enhancements, off from the start, still lay a list over the map where the list of events is hidden. Film and watching have their own captions and are unchanged.
- **`client/shapes.rs`** draws switch, recorder, gear, ticks and knob as pictures in the screen's own pixels, for both clients, by the way of the small map's symbols.
- **Three spans** (`together/play.rs`): this turn, until something important, until stopped. `let_it_play` begins from any state: the list (its ticks hold for the day), a list being made, a proposal, the person's own play.
- **What is important from the start:** `Treaty`, `Danger` and `CityLost`. `Threat` (an enemy comes near a city) was the first choice: in 25 turns of The Fall of Rome (seed 26241) it made 37 stops, `Danger` makes 19.
- **`together.json` has form 3.** Of form 2 only the choice of matters is dropped, for everything was ticked there.
- **Closing the list does nothing.** `plan_waits` is for the program, `plan_open` for the screen; "One by one" is a key of its own. A plan whose program was stopped (`Plan::halted`) asks for what is left.
- **Great news** (`GameOptions::great`): wait, a moment (from the start), or not. Under it are the boxes of `great.rs`: a city lost or taken, a wonder, a civil war, a people destroyed. Advances, a scenario's texts and what asks are
  none of them; a scenario's own texts stand in the list and have no box while that is there.
- **The record** has `together.plays_on`: how, from which order and turn, to which. Orders in between had nobody's yes.
- **How long a turn lasts** (`how_long_turns_last`, ignored): see [the page](../../play/together.md). Counted are waits, steps and fights, not the machine's own time.

- **A partner that is led by the standard AI** (`tools/player/standard.py`): its sentence "the standard AI would do this" is no reason. `words::standard_alone` takes it out; the list, a proposal and one move of each turn
  say it instead. A test holds the sentence and the program's text together.
- **A question of the game can be given back.** With "No" the game's own box opens, and the panel's "Let it propose", its switch, J and Shift+J were refused over it. They work now (`hands_the_question_over`).
  Before the first day (The American Civil War asks at once what to learn) the program fell over it; `beside.py` hears the question again there.
- **The Rise of Rome has a partner** for the Ptolemaic Greeks, `tools/player/tweaks/rise_of_rome.py`, on Prince. The client tells it its side; `RISE_OF_ROME_CIV` is for `judge.py` alone. Seed 52104, a judged game of 250 turns: the
  client's orders are those of the program's own game to the last one, played on by itself and with the list of every day.
- **The page opens at the partner's difficulty** (`ScenarioChoice::settle`), until the person chooses one. The command line keeps the author's.

- **The standard AI beside a person in every game** (`programs::standard`, no row of `players.json`): `program_here` gives it where no program knows the side. `Voice::of_a_world` tells a program of a generated world, which has no
  file. `Adviser::of_the_seat` keeps it to what the person sees, whatever the program asks for; not in a game with scripts. Without the column at the right the panel comes only when it has been called.
- **Results** (`standard.rs`): an entry of `standard.json` is a scenario, a level and a seat. For a side the person's seat comes first, then the level of the page, then the newest. A card says points and how the games ended, or the place
  and the cities where no points decide. The sorting is by won, drawn, and the share of the points needed.
- How the seat's sight compares: `how_it_fares_with_the_seats_sight`, ignored, a minute. Seeds 1 to 8, 150 turns, a mean of 6.5 cities against 7.1, 19 citizens against 23, 13.3 advances against 14.4. Eight worlds, no proof.

- **The desktop window draws only what has changed** (`desktop.rs`, `Shown`): after an event, when the game is another, while something moves or a button is held, when a tip comes or goes, and with each half second, in which the unit
  in hand blinks. Idle at 1366 x 768 under Xvfb, drawn in software: start page with 50 cards 47 % of a core before and 5 % after, a scenario's page 55 and 7, the plan of the day 52 and 6, the map with a unit in hand 52 and 5. Six
  seconds each, one run.

## Checks

- `client::together::tests::led`, `a_question_can_be_given_back`, `the_page_opens_at_the_partners_level`, and `test_beside.py`. The American Civil War is no part of the usual installation: its whole games
  (`a_whole_game`, `whole_plans`, with `docs/play/civil-war-south/program-seed28601.orders`) need `SCENARIO/CIVILWAR` of Multiplayer Gold in `Scenario`.

- `cargo test -p totui --lib client::together` (`tests/playing.rs`), `client::tests::battles`, `client::tests::great`, `client::shapes`.
- A whole game, ignored because it takes minutes: `TOTENGINE_LET_PLAY=1 TOTENGINE_OWN_GAME=FILE cargo test --release -p totui --lib -- --ignored a_whole_game`. The Fall of Rome, seed 26240, all 111 turns: order for order and with the same last
  board as the game that `judge.py --orders` wrote.
- `tools/check_let_it_play.cjs OUT [TOTPLAY] [TURN] [TITLE]`: The Fall of Rome, or the scenario of that title, in the real browser client, from the first list over strip, closing, gear, switch, pause, step, back and slider to turn 2. It found what no other test had: the
  browser did not keep the new width, and at the fastest pace it refused the click that stops the program, because the picture had changed under it. `tools/check_play_input.js` has the edge of the list.
- Mutations: `together-play.json`, `together-strip.json`, `teller.json`, and the new rows of `together.json`, `together-plan.json` and `together-keeper.json`.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The program plays by itself**: beside a program that knows the scenario the switch "AI plays for me" lets it play this turn, until something important, or until you stop it. The plan of the day can be closed, made a strip
  and sized.
- **The panel at the right says what happens**, in every game: our moves and the others' with odds and results, the keys of a recorder with one pace for both sides, and one list with a scroll bar. The map has no words on it any more.
