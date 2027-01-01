# Playing together with a program

Owner, 2026-12-31: a decent AI for a scenario, play with it, record it, and improve the AI from the record. [Design](../../ui/advisor-mode.md),
[how to play and how a session uses the record](../../play/together.md).

- **One voice.** `totui::seat::voice` is all that a seat hears, for `examples/seat.rs` and the clients. The example says the same bytes as before the move: The Fall
  of Rome 4 turns and Hannibal 3 turns, 104 MB compared line by line.
- **The program beside the client.** `client/together/link.rs` starts `python3 -I` without a shell and gives it the text of `docs/play/players.json`'s programs, which are built
  in (`totui::programs`). Three threads read and write; the window asks whether something has come. After 60 seconds of silence, counted by ticks, it is ended.
- **`tools/player/beside.py`** runs an unchanged program. It keeps a copy of the program's memory as each day begins; `again` puts that back, for half a day's
  plan (`commissions`, `alarm`, `sent`, `lurking`, an answer prepared for a talk) is none. After a No the unit or city has nothing left to do for the day.
  Two traps it knows: a day that begins twice pays twice (the client says where something was bought today), and an order repeated for ever ends the day.
- **Refused beforehand.** `HumanSession::refusal` tries an order on a copy of the world and tells only the refusal; what the game would not take is no proposal.
- **The record** is made from the session's own journal (`HumanSession::given`), so every order of a person is in it; `seat::words` names every `Command`
  without a wildcard. Marks over the journal find the record again after loading.
- **Nothing is lost at a close.** The file is written after every input that adds an order, an answer, a No or a remark, under another name and then renamed; while the
  program plays on once a second. So no signal and no closing code is needed: a window ended by SIGTERM had its last No in the file.
- **The end of the turn stops the program** until the person chooses otherwise. "Yes to all of this kind today" (`Sort`) holds for one turn, until a No or an order by hand.
- **Ticks have no receipts** beside a program, as in a watched game: a client takes 100,000 inputs, half an hour of ticks.
- **Enter never ends a turn** while a program sits there; `required()` opens no box while the program is asked.
- **The plan of the day** (`client/together/plan.rs`, `plan_draw.rs`, `seat/draft.rs`, `engine::human::Draft`). The program plays its day on a copy. The copy has no unit, city, building,
  coffer or dice that the person does not see or know, and an order that comes to dice, to wider sight (whatever is there), to something of another civ or to a question ends
  the draft of that unit. A civ of which nothing is known keeps one unit beyond the map, or the copy would end the game by conquest. Then the program begins its day again (`again`)
  and the plan answers for the person. All ticked is the program's own game, order for order.
- Measured before it was built, two games of rome.py, 20 turns each: 97.8 % of the drafted orders are given in the real day, 94 % of the units do what the draft has as far as it goes, 86 % of
  the cities come to the same. City orders come in at most two blocks a turn.
- All ticked, against the program's own game: the Falklands to the end 766 of 766 orders, The Fall of Rome 3,101 of 3,101 and Hannibal 6,504 of 6,504 over 20 turns (`whole_plans`, ignored). About
  ten orders a turn are asked besides, of 155 in Rome and 325 in Hannibal.
- **Who knows this scenario** (`Page::Knowers`, `Page::Plan` in `client/brief.rs`; `programs::about`): all rows of the table for the scenario. "Watch it play" runs the program live and nothing
  stops it: a recorded game belongs to its build and would soon play otherwise.
- How long a list takes: on a busy machine 1 to 2 s in the late Fall of Rome (100 to 134 rows) and 3 to 8 s in the late Hannibal (333 to 451 rows), 16 s at most. About two thirds of it is the program's own
  thinking, as long as in its own games; the copies of the game are a twentieth.
- **Ways are remembered** (`Roads` in `tools/player/skills.py`): what the step to each neighbour costs is kept until one of the two squares or the rules change. A late day of Hannibal takes the program 2.2 s in place
  of 3.6 s on a free machine; 1.4 s of both is the game's. `test_ways.py` compares it with the plain search. 12 whole games of the Falklands, one of Rome and one of Hannibal are as before, order for order.
- All ticked to the end, with the list on the last turns: Rome 7,358 of 7,358 orders, Hannibal 29,854 of 29,854.
- **Reasons**: `Seat.because` in a program; only `beside.py` passes them on.
- **What held only for rome.py**: the runner's names clashed with a program's own (`day` of hannibal.py), hence `beside_…` and a test over the whole table; and a program that learns from the
  day's news (`hear`) hears them again when its day begins again.
- Not covered: a game with scripts has no draft, so no plan. Cities left to the person are forgotten when the program goes or a game is loaded.
- Not covered: games of generated worlds have no record; a program that is brought back after loading remembers nothing.

## Checks

- `cargo test -p totui --lib`: `client::together`, `client::tests::replay::a_persons_game_is_recorded_and_shown_again`, `seat::words`, `programs`; `cargo test -p engine --lib human::given`.
- `python3 -m unittest discover -s tools/player -p 'test_beside.py'` and `test_ways.py`.
- A whole game, ignored because it takes minutes: `TOTENGINE_OWN_GAME=FILE cargo test --release -p totui --lib -- --ignored a_whole_game`, or `whole_plans` with `TOTENGINE_TURNS=20`.
- Mutations: `together.json`, `together-record.json`, `together-words.json`, `together-given.json`, `together-keeper.json`, `together-plan.json`, `together-draft.json` (`human/draft.rs`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Play together with a program that knows the scenario**: for the West Romans of The Fall of Rome, the British of the Falklands War and the Carthaginians of Hannibal a program proposes its orders, with an arrow and the chance of an
  attack; you say yes or no, play by hand, or let it play on until something matters. Every game of a scenario is recorded with your remarks, to be watched again or handed on.

- **The plan of the day**: each turn begins with a list of all that the program would do, with odds, reasons and an arrow on the map, and of every unit that stays. You tick what is to be done,
  or take a unit or a city over yourself.

### `AGENTS.md`

**Playing together** (owner, 2026-12-31): `client/together.rs` holds a program's orders as proposals, `seat::voice` is the one voice of the seat for it and `examples/seat.rs`, `seat::record` writes every scenario game as `*.orders`. A new `Command` needs words in `seat::words`. [How it is used](docs/play/together.md), [fragment](docs/tracks/fragments/play-together.md).
