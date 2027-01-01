# The standard AI as a base with a file of tweaks, and the page of facts

## For CHANGELOG.md

- `tools/player/why_lost.py` makes a page of facts from games that the standard AI plays by itself: points by turn, which objectives were lost to whom and how
  they were held, which were never attacked, idle soldiers, unused gold, and whose objectives decide ([why-lost.md](docs/play/why-lost.md)).
- The standard AI (`original-units-1`) can lead a **person's** seat: the seat answers `{"action": "standard"}` with the order it would give next, and a short Python file says where it is to do otherwise.
  Eleven ready-made tweaks, a worked example, a guide for somebody new ([protocol.md](docs/play/protocol.md)). Its orders are ordinary ones and stand in the record.
- What a computer's side is given at each level and a person's is not, from the rules, with measured games ([levels.md](docs/play/levels.md)).

- A program's step in a seat costs a third to a half less time: the seat no longer works out all cities after each of thousands of steps
  (`HumanSession::glance`), and the movement ways of the rules are read once and not at every step, which makes every game faster (arena: The Fall of Rome a sixth). The same games and, byte for byte, the same words.

## For docs/evidence/mutations/README.md

- `standard-seat.json`: `crates/engine/src/native_ai/lent.rs`, filter `standard`, `-p engine --lib`, 13 rows, all killed

## For the Makefile

- `tools/player/why_lost.py tools/player/standard.py tools/player/tweaks/example.py` in the list of `py_compile`.

## Pinned files changed

- `crates/engine/src/human.rs`: the new module, and the view that leaves out the cities. `crates/engine/src/player.rs`: an observation without what the cities make. `crates/tot-kit/src/rules.rs`: two derived things are kept with the rules. Computer sides play as before: the new field `told` of the AI's state is empty for them.

## For the client, later

- "Play with: the original's AI" in every scenario: `tools/player/standard.py --beside` is the program, and the client answers the action `standard` and adds `standard` to a question with
  `totui::seat::standard::Adviser` (`hear`, `answer`; `forget` after a load; it can be cloned, so a day that begins again takes the morning's copy).
