# Row 36: scenarios to watch, and how to win them

## (a) A watched game from the command line

`totplay` and `totdesktop` take `--watch=FILE`, `--seed=N`, `--bots=WHO`, `--follow=CIV`, `--speed=1..4` and `--film` (`crates/totui/src/client/start.rs`). It is what the start box does when *Watch* is chosen there, so the same file, seed and bots play the same game; a test compares the two. `--follow` moves the camera only.

- The file is found whatever its case and slashes, also by its whole path inside the Test of Time folder. A wrong one is answered with the files that have a part of its name, else with all scenarios; a wrong bot, civilization or number with what fits.
- What is wrong goes to the standard error, with exit code 2. `totdesktop` shows it in a box as well. On Windows `totplay` has no console, so it opens the browser and shows it there (*not tried on Windows*).
- Without `--watch` nothing changes. A word such as `--seed` alone is refused.
- The packaged download v0.16.0 does not know these words.

## Texts for the shared files

**`CHANGELOG.md`** (Unreleased): **Watch from the command line**: `totplay --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1`, the same for `totdesktop` (row 36).

**`docs/scenario-engine-baseline.json`**: part (a) changes `crates/totui/src/client/mod.rs` (one `mod` line).

## (b) The arena opens files as the clients do

`arena` and `watch_scenario` are examples of `totui` now (`cargo run --release -p totui --example arena`) and open a scenario through `totui::watched`, which the clients use as well: older files converted, their Rules completed, their events read their way and by the seat, folders above lending what is missing. A file has to lie in the installation of `CIVTOT_HOME`. A test holds the client's `--watch` game against the arena's for a converted file, with and without an events file for the seat, and for one of today's. Sixteen games of the bench on `6089c79f` came out as they were (the Fall of Rome, AE 1200 BC, Hannibal, Constantine; seeds 1 to 4).

**`docs/scenario-engine-baseline.json`**: part (b) changes `crates/totui/src/lib.rs` (one `mod` line) and `crates/totui/src/client/scenario.rs` (the seat chosen first, moved into `watched`).

**`Makefile`** (`test`): `python3 -m unittest discover -s tools -p 'test_scenario_guide.py'`, and `tools/scenario_guide.py` in a `py_compile` line.

## No objectives, no winner

Many scenarios, most of them of the older editions, set no objectives, or count some and leave every threshold at 0. The start box says "No objectives: nobody can win.", and the result box says it at the end. `watched::can_be_won` agrees with the count of objectives in a started game for every installed scenario of both editions. Changes `crates/totui/src/client/scenario.rs` (pinned) and `result.rs`.

A file that sets thresholds and marks no city counts as one without objectives as well (the Teutonic Knights): `watched::can_be_won`.

## (c) The guide

`docs/scenario-guide.md` is made by `tools/scenario_guide.py` from `docs/scenario-guide.json`; both are generated, `page --check` compares them and the test runs it. To bring it up to date:

1. `search HOME OUT` plays 24 seeds a line-up and goes on where it stopped. HOME is a copy of the Test of Time folder with the older scenarios put in as the page says.
2. `gather HOME OUT` counts. A scenario goes in when all its line-ups are played. Games with `gaps` count for nothing and are shown as faulty. A conquest of everybody before the last turn is a decisive victory.
3. `replay HOME` plays every game the page names once more on the commit checked out, and writes that commit down. If any differs it names them and writes nothing.
4. `page`.

The games were counted between pull requests 902 and 909. After each merge some seeds of the line-ups counted before were compared, and what had changed was played again; the 52 games named are replayed on the commit at the head of the page. So a count can be off by a game where the page's own games are not.

**`CHANGELOG.md`** (Unreleased): **[Scenarios to watch, and who comes out ahead](docs/scenario-guide.md)**, computer players among themselves: 28 scenarios, 24 games for each choice of computer players, with who wins them and the commands to watch that; 35 that set no objectives, with the command to watch them (row 36).

**`README.md`**: a link to the guide beside the one to `docs/scenarios.md`.

The search for wins by seeds and line-ups ended with this version (owner, 2026-12-27): it shows computer players among themselves, and learning to win is a work of its own. The scenarios left are named on the page. A game in which an event of the scenario removes every civilization counts as lost for all (War of 1812). `search --later` plays the line-ups with `builtin-2`.

**`docs/codex-goal.md`**, row 36: done but for what `builtin-2` adds.

## (d) A recorded win in the watching screen

`totplay` and `totdesktop` take `--replay=FILE` with a file of orders (`tools/player/seat.py`, `docs/play/*/*.orders`), and with it `--follow`, `--speed` and `--film`. One side is played by the orders; the screen, its keys and the telling are those of a watched game.

- **One reader.** What an order means, how a seat is opened and the reading of a file are `crates/totui/src/seat.rs`; `examples/seat.rs` and the clients share it, and a game begun from the start box begins there too. The 24 judged games of the Falklands end on their boards as before the move.
- **Nobody notices the onlooker.** The game runs in a session of its own, as it was played. The screen's session borrows its world between two steps (`HumanSession::look_on`, `played_step`, engine policy) and only looks. No rule, no play and no saved format changed. A test plays one game with and without an onlooker: 1,200 steps, the same checksum after each.
- **The end.** The result box is that of the played side, with its own verdict, and says whether the board is the recorded one. Files name it since now (`board`); without it the box says that it does not know. They name the commit of their build as well (`commit`), and where play differs the box says which one to check out. `hand-seed1.orders` was played before the original's AI changed; it names `4e8d53db`, which has that play and can show it, and `program-seed1001.orders` a build with the new play. Where an order does not fit, the show stops and says at which.
- **A file is anybody's.** Its scenario has to be one of the installation's list; sizes are bounded; bad files and orders are refused with a sentence. A test gives every order with numbers from the smallest to the largest there are.

- **Where one looks.** Every watched game begins at the capital of the side that is followed, else at a city or a unit of it, and never beyond the map's edge. At the fastest speed, where nothing glides, the camera is put on the city of the followed side that the caption tells of. In a recorded game what the played side does comes first when a round has more than fits.

### Texts for the shared files

**`CHANGELOG.md`** (Unreleased): **Watch a recorded win**: `totplay --replay=docs/play/falklands/program-seed1001.orders`, the same for `totdesktop`: a side played to a plan, on the map, to the recorded board (row 36).

**`docs/evidence/mutations/README.md`**:

| `look-on.json` | `crates/engine/src/human/watch.rs` | `looking_on` (`-p engine --lib`) | 4 |
| `recorded-win.json` | `crates/totui/src/client/watch/replay.rs` | `replay` (`-p totui --lib`) | 6 |
| `recorded-orders.json` | `crates/totui/src/seat.rs` | `replay` (`-p totui --lib`) | 5 |
| `watch-home.json` | `crates/engine/src/human/watch.rs` | `it_begins_where` (`-p totui --lib`) | 1 |
| `watch-places.json` | `crates/totui/src/client/watch/show.rs` | `watch::` (`-p totui --lib`) | 5 |
| `watch-begins.json` | `crates/totui/src/client/watch.rs` | `it_begins_where` (`-p totui --lib`) | 1 |

**`docs/scenario-engine-baseline.json`**: part (d) changes `crates/totui/src/client/scenario.rs` (a game begins in `seat::begin`).

## (e) Moving through a watched game

G asks for a turn, N goes to the next thing that matters, End to the end, `--turn=N` starts at a turn; for `--watch`, `--replay` and a new world, in both clients (`crates/totui/src/client/watch/jump.rs`).

- **The same game.** On the way the same steps are played and only nothing is told. A test goes through a mixed game and a recorded one by a turn, back, to the end and beyond it, and compares each board with the game told in full. The message log keeps every city and event.
- **Back** is played again from the start, by the recipe the game began with. A running game cannot be copied (its players hold plans of their own), so no boards are kept on the way; the box says how long it takes, by the rounds played so far. Fall of Rome with the original's AI: 40 turns in about five seconds, alone on the test machine.
- **What matters**: a city of the followed side changes hands or falls (any city, if everybody is followed), a civilization is gone, an event speaks. It is told even at the fastest speed.
- **Two keys never came through**: both clients pass on a fixed list of keys, and N and End were in neither. A test holds the browser's list against the keys of a watched game.

A test in `tools/test_scenario_guide.py` holds the commits named in `docs/play/*/*.orders` against git: one had been written down wrongly.

**`CHANGELOG.md`** (Unreleased): **Move through a watched game**: to a turn (G, `--turn=N`), to the next thing that matters (N), to the end (End), and back (row 36).

**`docs/evidence/mutations/README.md`**: | `watch-jump.json` | `crates/totui/src/client/watch/jump.rs` | `jump` (`-p totui --lib`) | 7 |

Found on the way and mended: a scenario event of the opening turn was neither told nor kept in the log where a game was started from the command line, for the first round was played before anybody had read it.

**`docs/scenario-engine-baseline.json`**: part (e) changes `crates/totui/src/client/mod.rs` (the box that asks for a turn) and `crates/totui/src/client/desktop.rs` (two keys).

## (f) The short way

`docs/watching.md` is one page for a newcomer: install, start, the few keys, a win to see. Issue 905 has the same text with whole links; it is made from the page, so change the page first. Every command on it was run as printed, and every key pressed.

**`README.md`**: a link to `docs/watching.md` where issue 905 is named.
