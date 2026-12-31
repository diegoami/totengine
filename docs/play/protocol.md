# The seat: how a program or a person at a prompt plays

`crates/totui/examples/seat.rs` opens a scenario as the clients do and lets another program sit in one seat. They
talk in JSON lines over standard input and output, near to OpenCiv2's protocol for bots (`docs/BOTS.md` there): the
same words `hello`, `turn`, `state`, `result`, `question`, `message`, `game_over`, and the same actions `move`,
`goto`, `build`, `buy`, `fortify`, `end_turn` and so on, with `unit` and `city` as the `index` of the last `turn`.
Nothing goes out that the seat does not see in a client.

What differs:

- `hello.scenario` has the civs, the last turn, the objective cities with their points and the thresholds.
- `hello.difficulty` (0 Chieftain, 1 Warlord, 2 Prince, 3 King, 4 Emperor, 5 Deity) and `hello.barbarian_level` (0 Villages Only,
  1 Roving Bands, 2 Restless Tribes, 3 Raging Hordes) are the levels the game is played at; `difficulty_of_file` and
  `barbarian_level_of_file` are the scenario's own.
- a unit also has `hp_most`, `fuel` and `name`; a foreign unit in sight has `index` and `hp`.
- a city of `seen_cities` has `walled`, as the map's picture shows it.
- a city of ours also has `price`, `required`, `turns` and `support`; the items of `building` are named.
- `sure: true` on `move`, `paradrop` or `pillage` is the yes to a treaty question. Without it the order is refused.
- `question` for `ransom`, `rates`, `emissary` and `talks` are this engine's own; `messages` are the news before it.
- `emissary` with the `section` `VIOLATOR` or `VIOLATORS`: a neighbour at peace wants our troops away from its `city`. `troops` has each
  `unit`, where it stands (`at`) and the city it would go to (`goes_to`, null: it stays). Yes, the `default`, withdraws them; no is a war.
- `expel` (`unit`, `to`) sends home a lone foreign Diplomat or Spy beside the unit, near a city of ours, in a cease-fire or a peace.
- an answer that the game does not take is told as `error`, and the same `question` comes again. It is no part of a record. `hand.py`
  then gives the proposed answer and says REFUSED; a program's seat stops with the reason (`Seat.on_refused`).
- `key` (`key`: a letter or digit, or `code`: ToTPP's number; `unit`: the one in hand, if any) presses a key that the
  scenario's scripts listen to, and `pick` (`unit`) takes a unit in hand. The result has `active`, the unit in hand after it:
  a unit without movement left is in nobody's hand, and both refuse it. In Napoléon `k` with a gun makes its shells, which are then the active unit. A box of the script is the question `script`.
- `join_city` (`unit`) makes Settlers or Engineers citizens of the city they stand in, as `B` does there: only below the size
  that needs an aqueduct, and also in a city that is not ours.
- `cross` (`unit`, and `map` if there is a choice) goes to another map from a square where a way begins. `map.maps` says how
  many there are; the rows of another map count on from 1024 times its number. `terrain_of_maps` has the terrain of each map in
  such a game, since another map has its own names, costs and closed squares by the same numbers; `terrain` is the first map's.
- A `turn` or `state` has `rules`: the tables of `hello` that have changed since (`move_fragments`, `ways`, `unit_types`,
  `improvements`, `terrain`, `terrain_of_maps`), as a scenario's seasons change them. Movement is counted in the new parts then.
- `price` (`unit`, `city`) is what the menu of Incite a Revolt shows a Diplomat beside the city.
- `save` and `load` write and read an engine checkpoint. It derives from private files: keep it out of git.
- `game_over` comes at the scenario's deadline, with the verdict by its thresholds and the checksum of the board.

`tools/player/seat.py` is the other end: a class `Seat` for player programs and `replay`,
which gives the orders of a finished game again and must end on the same board. Files `*.orders` hold a scenario's
path, seat, seed, difficulty/barbarian levels and orders, and the checksum of the board it ended on (`board`) and
the commit of the engine's build (`commit`), not in older files; that is how a win
is shown again: as a result by `replay`, and on the map by both clients with `--replay=FILE`. The orders stand in their
order, and an answer stands before the order that brought the question. `crates/totui/src/seat.rs` reads them for all.
`hand.py` is a prompt for a person.

The others: POLICY is one for all of them, or with exceptions by civilization number, as `original-units-1,6=character-1` or
`original-units-1,2=builtin-2`. Characters are those ToTEngine ships for the scenario. A record names the line-up (`policy`) and, if a
character plays, the mark of its settings (`characters`, 16 hex digits; also in `hello`). `replay` and both clients refuse a record
whose characters play by other settings now, and one with a character that names no mark. The seat's own entry does not count.

**A person's game** has the same kind of record ([playing together](together.md)), written by the clients. Beyond a program's it has:

- `by` in each order (`program` or `person`), `proposal` with the number of the proposal it was, and `instead_of` with that of the
  proposal it came instead of. Readers may pass over all three.
- the orders only a person gives: `occupy`, `landfall`, `steal`, `sabotage`, `city_transport`, `transporter`, `job`, `wait`,
  `close_production`, `rename`, `audience`, `retire`, `keep_playing`, `ask_long_moves`, `live_units`, `wake_barbarians`; `plain: true` on `move`
  is the step itself, whatever a menu would offer instead. `during: true` marks an order given while a question stood open; it stands among the answers.
- `question` for `long_move` ("Continue moving unit?", 1 is yes) comes only in a game that was told `ask_long_moves`.
- an answer stands after the order that brought its question, not before it as in a program's file. Every reader takes the two apart.
- `position` instead of `board`, with `unfinished`, where the record stops before the scenario does: the checksum of the board there.
- `settings`, where the person chose other than the scenario's own (all maps, without ToTPP's rules, the author's level, the leader, the
  files drawn by lot), and `together` with the refused proposals, remarks and turns. `seat ... settings=JSON again` takes the former and lets
  the reader ask for the board's checksum with `board`.

`tools/player/beside.py` is the other end when a client runs a program beside a person. Two words more go there: a result with `refused: true` is
the person's No, and `again` (`count`, `paid`) says that the person has played by hand; it is answered with `begun` and a `turn` follows. With `draft: true` the day that begins is played on a copy, for the plan of the day, and the next `again` ends it. An order may carry
`why`, a sentence for the person; neither the game nor the record has it.

Other levels than the file's: `seat SCENARIO CIV SEED POLICY difficulty=2 barbarians=0`,
`Seat(..., difficulty=2, barbarians=0)`, `hand.py serve SOCKET SCENARIO CIV SEED [POLICY] difficulty=2 barbarians=0`,
`judge.py MODULE SEEDS --difficulty 2 --barbarians 0`. Every record names both levels (`difficulty`, `barbarian_level`), also when
they are the file's own, and `replay` and both clients play it at those. A record without them is an older one and means the
file's own.

    cargo build --release -p totui --example seat
    python3 tools/player/hand.py serve /tmp/a.sock Scenario/Falklands/falkland.scn 6 1 &
    echo 's' | python3 tools/player/hand.py ask /tmp/a.sock      # `?` lists the orders
    python3 tools/player/seat.py replay docs/play/falklands/GAME.orders
    python3 tools/player/seat.py resume UNFINISHED.orders /tmp/a.save      # then `load /tmp/a.save` in hand.py
