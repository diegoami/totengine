# Row 28: watching a scenario play itself

Row 28 of `docs/codex-goal.md`, part A of the lab's Fall of Rome work. Labels: *static* = read in the disassembly of the unpatched `civ2.bak`; *lab report* = seen by the lab in the running original (`https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/fall-of-rome-pilot.md`); *engine run* = our Rust; *engine policy* = our choice. No original game was run here.

## What there is now

- **`engine::human::watch`**: `HumanSession::watch_scenario` and `watch_generated` start a session with nobody's seat. `human_mask` is 0, every civ has a player of the chosen policy, the opening events run and the barbarians move. Nothing is asked and `submit` refuses every command. `watch_step` runs one step and says what there was to see (moves, losses, cities). `watch_from` chooses the whole map or one civ's knowledge; it reaches no rule and no random number (tested by checksum).
- **`client::watch`**: both clients share it. Start buttons in the scenario box and on the setup screen, a control strip, captions, marks, the camera, boxes that close by themselves.
- **`client::result`** (#856): the warning five turns before a scenario's limit, and the result at the deadline on `Deadline::board`. It is shown in a person's game as well.
- **`victory::scenario_result`**: 1000, 750, 500, 250 or 0 points for the verdict, ten for each objective of the seat, twice that with nobody else left (*static*, `0x4870ec..0x487192`). The formula gives the 840 points of the *lab report* for a stalemate with 34 objectives. The lines and their order are those of the score window (*static*, `0x42b99e..0x42bc93`).

- **`client::watch::show`** tells a round after it was played: the weightiest places of the followed civ (cities taken, battles, armies near a city) become scenes on a stage of their own, which catches up with the game. **`client::watch::draw`** draws it: one figure a tile, plates and shields in the civs' colours, at whole multiples of the installed pictures (`Input::Pixels` tells the client the window's device pixels).
- **`WatchStep`'s `Sight::Battle`** names an attack from what it left behind, for every policy and for the barbarians alike: engine policy, not a reading of the original.

**Which bot.** One choice in the start box. For watching `original-units-1` is proposed where `scenario_blocker` lets it play; a person who plays gets it only by choosing it. A watched scenario takes over the file's plans (`take_over_plans`).

**No checkpoint, no format change.** A watched game cannot be saved; the same seed and bot play it again.

## Speed (#868)

`WorldState::observe` asked `sees_now` for every foreign unit, and `city_happiness_stages_with_luxuries` parsed the rules' text for every unit before it looked where the unit was. Both now do the cheap part first. Twelve turns of Fall of Rome went from 11.5 s to 3.2 s (*engine run*, a person's seat with End Turn only).

Old and new are equal to the byte: a 35-turn Fall of Rome game (checkpoint and view), and generated campaigns of 60 turns with `builtin-1` and with `original-units-1` (checkpoint and order log). `the_two_sight_rules_agree_on_every_tile` holds the two sight rules together.

## Runs (*engine run*, `builtin-1`, `FallRome/ROMFALL.scn`, every seat a computer's)

| Seed | West Rome at turn 111, ToTPP's count | Verdict | Turn reached |
| --- | --- | --- | --- |
| 7 | 13 of 86 | decisive defeat | 113 |
| 1 | 16 of 87 | decisive defeat | 113 |
| 23 | 8 of 83 | decisive defeat | 113 |

These say how the bot plays, nothing about the original.

The other scenarios that have their `Rules.txt` beside them, seed 7, 250 turns, no panic and no stall:

| Scenario | Went to | At its deadline, ToTPP's count, for the seat the file names |
| --- | --- | --- |
| Midgard (first map only) | turn 221, game over | none reached |
| Hannibal | turn 251 | turn 204: 16 of 46, marginal defeat |
| Roman Civil Wars | turn 251 | turn 164: 14 of 53, stalemate |
| AE 1200 BC | turn 251 | turn 150: 6 of 47, decisive defeat |
| Constantine | turn 254 | turn 189: 1 of 50, marginal defeat |
| Warring States (first map only) | turn 251 | none reached; no city changed hands in 418 attacks |

The variants in subfolders (`FallRome/SCN`, `Hannibal/Part1`) have no `Rules.txt` beside them and were not run.

```sh
cargo run --release -p totui --example watch_scenario -- "$CIVTOT_HOME/FallRome/ROMFALL.scn" builtin-1 7 113
CIVTOT_HOME=... NODE_PATH=$(npm root -g) node tools/check_watch_browser.cjs /somewhere/outside target/release/totplay FallRome/ROMFALL.scn 7 111
```

The second one drives the browser client as a person would and writes screenshots. They show the original's art: keep them out of the repository.

## Pace (four cores, `ROMFALL.scn`, desktop client filmed at 1920x1080)

Sampled: Fast 7.1 s a turn over 15 turns from turn 84; Normal about 40 s a turn over the first three. Fastest about two turns a second. Slow is an estimate.

## Open

- The scenario's name table holds scraps where an adjective should stand ("ls" for the Huns). `client::result::adjective_of` mends it for the watched game and the result; `HumanSession::adjective` and `names_of` still give the scrap, so row 9's news can show it.
- Cities founded late are called "Huns 23". The engine knows no city names from `City.txt` for any game, and the scenario has no `City.txt` of its own; the installed one lists the stock tribes. Naming them is a change of the founding rule and of what a session binds, so it is left to the engine stream.

- The preflight still lists "original ending and scoring screens" as a gap for some files (`crates/engine/src/scenario.rs`).
- The power graph and the Hall of Fame are not shown. From turn 200 on an ordinary score at a scenario's deadline lacks its peace part, which the deadline's board does not hold.
- Resuming a save on the very turn of its deadline shows no result: the engine does not make that date test then.

## To try by hand

Either client, **Open scenario**, `FallRome/ROMFALL.scn`, **Watch: the computer plays every civ**. Then Space, S, V, 4.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Watch a scenario, or a new world, play itself** in both clients: a computer player in every seat, with pause, single step, four speeds, the whole map or one civilization's, and a camera that follows (row 28).
- **A scenario's result** is shown when its last turn is reached, with the objectives, the verdict and the counting rule, and a warning comes five turns before (#856).
- Large scenarios play about three times as fast against the built-in computer players (#868).
- A scripted West Rome for Fall of Rome, with replayed results against both computer players and what they teach: [lab report](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/fall-of-rome-pilot.md) (#855).

### `AGENTS.md`

**Watching** (row 28): `engine::human::watch` is a session with nobody's seat, `client::watch` its controls, `client::result` a scenario's result at the deadline. A watched game has no checkpoint. [Fragment](docs/tracks/fragments/lab-fall-of-rome.md).

### `docs/codex-goal.md`, `docs/tracks/STATUS.md`

Row 28: works with `builtin-1`; the original's AI follows when the engine lets it play scenarios.

### `docs/scenario-engine-baseline.json`

Stale and not refreshed; `test_scenario_inventory.py` has one failure for it: `crates/engine/src/player.rs`, `crates/engine/src/human.rs`, `crates/totui/src/client/mod.rs`, `crates/totui/src/client/scenario.rs`, `crates/totui/src/client/routes.rs`, `crates/totui/src/client/chrome.rs`, `crates/totui/src/client/play.js`.
