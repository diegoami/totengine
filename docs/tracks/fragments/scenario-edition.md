# A record names the edition of its scenario

33 sound records of Ancient Empires 3500 BC stopped partway on another computer: the same path, the same opening, and the Scenario League's file instead of
Test of Time's. A record now has a mark of each part of the scenario's files that decides the game, and whoever plays it again with others is told.

* **Where:** `crates/totui/src/resources/edition.rs` (what the parts are made of, the words, the comparison). The marks are taken as the files are read,
  so they are of the files in force: the author's set for a side, the lot, the folder above, the installation's own `Rules.txt` and `City.txt`.
* **Written by** `seat.py` (`recorded`, `resume`), `judge.py --orders`, the save of `hand.py`, and both clients. A record that is taken up again with a saved game
  keeps what it says; an old one still names none.
* **Read by** `seat.py replay` and `resume`, `together.py`, `campaign_trace.py`, `campaign_checkpoints.py`, `advisor_replay.py` (`--anyway` goes on), and `--replay`
  of both clients, which ask.
* **A fifth part, beyond the order:** `names`, the `City.txt`. It changes no rule, but the board's checksum counts the cities' names, so that the replay would end
  "on another board" without a word about why.
* **Texts beside scripts:** of a scenario with scripts only those count that one of its Lua files names. A name that a script puts together from pieces is
  not seen.
* The form, in words: `docs/play/protocol.md`. No rule, AI, save or checkpoint changes, and no correction.

## Tests

`resources/edition/tests.rs` and `client/tests/edition.rs` with small editions of our own making: the same, other events, rules, city names, scenario file, two at once, CR LF, no mark, an
unknown part, scripts. With an installation: the record of a new game of each scenario, for its first and last side, is known as of the edition here. `tools/player/test_together.py` with a small program in
the engine's place. Mutations: `edition.json`.

## Text for the shared registries

**CHANGELOG**

> **A recorded game names the edition of its scenario.** If you watch a record and have other files under the same name, ToTEngine says which part differs, the rules or the events for example, and asks whether
> to show it all the same. Before, such a game just broke off somewhere.

**docs/evidence/mutations/README.md** (under `crates/totui/src/`)

> `edition.json` (`resources/edition.rs`, filter `edition`, `-p totui --lib`): 11.
