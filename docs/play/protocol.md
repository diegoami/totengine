# The seat: how a program or a person at a prompt plays

`crates/totui/examples/seat.rs` opens a scenario as the clients do and lets another program sit in one seat. They
talk in JSON lines over standard input and output, near to OpenCiv2's protocol for bots (`docs/BOTS.md` there): the
same words `hello`, `turn`, `state`, `result`, `question`, `message`, `game_over`, and the same actions `move`,
`goto`, `build`, `buy`, `fortify`, `end_turn` and so on, with `unit` and `city` as the `index` of the last `turn`.
Nothing goes out that the seat does not see in a client.

What differs:

- `new:KIND:SIZE:CIVS` in the scenario's place, as `new:original:normal:5`, is a [standard game](standard-games.md) on a new world: no scenario's file (`hello.scenario.file` is null), no objectives, no last turn. `game_over` has the cause as
  `verdict` (`Conquest`, `Spaceship`, `RivalSpaceship`, `Defeat`, `DateLimit`), and `won` is true for the first two.
- `ships`, once anybody has begun a spaceship: for each its civ, parts, chance, flight and arrival, as F10 shows them to everybody. `hello.advances` names for each advance those it `requires`.
- `seat ... tally=FILE` writes after each round how all sides stand, for a judge. The player is told nothing of it.
- `hello.scenario` has the civs, the last turn, the objective cities with their points and the thresholds.
- `hello.difficulty` (0 Chieftain, 1 Warlord, 2 Prince, 3 King, 4 Emperor, 5 Deity) and `hello.barbarian_level` (0 Villages Only,
  1 Roving Bands, 2 Restless Tribes, 3 Raging Hordes) are the levels the game is played at; `difficulty_of_file` and
  `barbarian_level_of_file` are the scenario's own.
- `wonders`, in every `turn` and `state` of a scenario where **each wonder is a point** for whoever has its city (and in no other): `wonder` is its number, `in` its city (`index`, `city`, `owner`), null
  for one that was lost. It is what F7 shows to everybody. `hello.scenario.objectives` has only the towns that the file marks, so such a town can be worth points and not stand there.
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
- `would_rates` (`rates`: a list of `{"tax", "science"}` in tenths, 1 to 66 of them) asks what each of these rates would bring, all at once.
  **It is no order**: nothing changes, it stands in no record, and beside a person it is no proposal. The `result` has `rates`, a row for each in the
  same order: `tax`, `science` and `luxury`; `taxes`, what the towns would credit a turn; `disorder`, the indices of our towns that would
  riot; `taxes_lost`, what these would bring if they did not (a rioting town credits none); `upkeep`, `research` and `luxuries`. So
  `taxes + taxes_lost` is the sum of the cities' `tax` in `state`, and `research` that of their `science`. Rates that the government does not allow have `error` in
  place of figures. Towns on other maps than the first are not counted. In Python: `seat.would_rates((4, 6), (3, 7))` gives the rows.
- `save` and `load` write and read an engine checkpoint. It derives from private files: keep it out of git.
- `game_over` comes at the scenario's deadline, with the verdict by its thresholds and the checksum of the board.

`tools/player/seat.py` is the other end: a class `Seat` for player programs and `replay`,
which gives the orders of a finished game again and must end on the same board. Files `*.orders` hold a scenario's
path, seat, seed, difficulty/barbarian levels and orders, and the checksum of the board it ended on (`board`) and
the commit of the engine's build (`commit`), not in older files; that is how a win
is shown again: as a result by `replay`, and on the map by both clients with `--replay=FILE`. The orders stand in their
order, and an answer stands before the order that brought the question. `crates/totui/src/seat.rs` reads them for all.
`hand.py` is a prompt for a person.

**The edition of the scenario** (`edition`, also in `hello`): an installation can have other files under the same path, as the Scenario
League's Ancient Empires and Test of Time's, and then the orders soon fit no more. So a record has a mark of 16 hex digits for each part that
decides the game, never a word of the files or where they lie:

| Key | What it is made of |
| --- | --- |
| `scenario` | the scenario's file, byte for byte. A copy staged with other levels in its header is another file |
| `rules` | the `Rules.txt` that is read: the scenario's own, the one its author made for this side or level, the folder's above, or the installation's. With a scenario of an older edition of the game also the `Rules.txt` it is completed from |
| `events` | the events file of this side, level or lot, and the files that its author puts in place during the game |
| `scripts` | the Lua files, and of the texts beside them those that one of them names; only where the game runs scripts |
| `names` | the `City.txt` that new cities are named from: they play the same with another, but a board counts their names |

A part that the scenario does not have is left out, and one that nobody knows is `null`, which fits everything: a game saved from a converted
file of an older edition has the converted one alone. Pictures, sounds, `Game.txt`, `Labels.txt` and the Civilopedia are in no mark. In a
text it makes no difference whether its lines end as on Windows (CR LF) or as on Unix, nor what blanks follow the last line; a remark in `Rules.txt` does make one,
since the engine finds some rows by theirs. The marks are FNV-1a (64 bits), against mistakes and not against deceit.

`seat.py replay` and `resume`, `together.py`, `campaign_trace.py`, `campaign_checkpoints.py` and `advisor_replay.py` stop before the first order when the
files here are of another edition, and say which part differs; `--anyway` goes on, and if the game then breaks, the message names that as the likely cause.
Both clients say it and ask. For this `seat ... edition=JSON` takes the record's, and `hello` answers with `other_edition` (`said`, `cause`) if
it is another. Where there is no file at the record's path, `seat ... edition=JSON` and both clients look for one with its `scenario` mark
in any folder. A record without `edition` is an older one: it plays as ever, and only when it breaks the message adds that it names none.

**A new game on a generated world** has its word in `scenario`, as `new:original:normal:5`: kind, size (`small`, `normal`, `large` or
columns x rows) and the number of civilizations. A program's game is whole with that, the seed and the two levels. A person's has more settings, so
its record has `world` as well: `setup`, the line with all of them that a saved game has too (size, land, seed, sides, level, and then what differs
from the plainest game: kind, barbarians, people, names of one's own in hex digits, climate, rules, start, modpack), and `city_names`, whether cities are
named from the installation's lists. `seat ... world=JSON` begins that very game.

**With a modpack:** `seat new:original:normal:5 CIV SEED POLICY pack=NAME`, in Python `more=["pack=NAME"]`, and `world_games.py ... --pack NAME`. It is looked for in the installation's `Mods` and in the folder that the environment variable
`TOTENGINE_MODS` names, by its name or its card's title. The files are read as the client reads them, and nothing in them is ever run. `hello` then has `world`, and the record with it, for `setup` names the pack and a mark of all of it that decides the game: rules,
events, names of cities. A replay takes the pack of that name and mark, or another folder with the same mark; it says so if it is missing or another edition. Where the original's AI cannot play by a pack's rules, POLICY is `builtin-1`.

**What the standard AI would order** (`standard`): see [below](#the-standard-ai-in-your-seat-and-a-file-of-tweaks).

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

## The standard AI in your seat, and a file of tweaks

The standard AI is the original game's (`original-units-1`), the one that plays the computer's sides. It can also lead **your** side: the engine says what it would
order next, and a small Python file says where it is to do otherwise. So one begins with a player that can play any scenario, and mends only what
goes wrong. Nothing else has to be written.

### Write one, step by step

```sh
cargo build --release -p totui --example seat --example whole_game
export CIVTOT_HOME=/path/to/CIVTOT                                   # the installation with the scenario, in every shell
python3 tools/player/why_lost.py Scenario/Hannibal/Hannibal.scn 6 1-4 --keep /tmp/games     # 1. where it goes wrong
python3 tools/player/standard.py Scenario/Hannibal/Hannibal.scn 6 1-4                       # 2. what it is worth in your seat as it is
$EDITOR tools/player/tweaks/hannibal.py                                                     # 3. the tweaks
python3 tools/player/judge.py tweaks.hannibal 1-4 --log                                     # 4. what they are worth
```

The words are the scenario's file in the installation, the number of the side (`hello.scenario.civs`, or the scenario's page in the
[guide](../scenario-guide.md)) and the seeds. What step 1 prints is explained in [why-lost.md](why-lost.md). `--log` shows what each tweak did and each order of the AI that
it stopped; `--orders DIR` keeps the games as records, which `seat.py replay` and both clients show again. Compare on the same seeds, and change one thing at a time.
How a win rate is proved is in [the handover](handover/player.md#3-how-a-judgement-is-made): on seeds nobody has looked at, by a rule written down before.

The example, `tools/player/tweaks/example.py`:

```python
from standard import *

SCENARIO, CIV = "Scenario/Hannibal/Hannibal.scn", 6

TWEAKS = [
    Targets(["Saguntum", "Messana"], at_once=2),        # the AI leaves both alone for a long time
    Garrison(2, ["Carthage", "Carthago Nova"]),         # and these two are not to be lost
    Keep(300, but=["City Walls"]),                      # gold for bad days, but walls may be bought
]
PLAYER = led(TWEAKS)
```

`[1] Saguntum is ours` is the first line of its log that matters. It is no winning player.

### The ready-made tweaks

They stand in `tools/player/standard.py`. Cities are named by their names, or by their place `(x, y)` where two have the same; units and improvements by the names in the
scenario's rules; sides by name or number. Of two tweaks that speak about the same order the first in the list decides.

| Tweak | What it does |
| --- | --- |
| `Garrison(n, cities=None, reach=12, give_every=1)` | at least `n` soldiers stay in each of these cities of ours, without a list in every objective we hold. Who is missing comes from a place with more, at most `reach` steps away by land |
| `Stay(city, ...)` | nobody who fights leaves them |
| `Targets(cities, at_once=1, reach=14, leave=1, start=0, force=1.5, treaties=True)` | takes these cities in this order: gathers in our nearest city, marches together, attacks by the odds. Land only. With `treaties=False` also those of a side we have a treaty with, and that is a breach |
| `Send(n, kind, to, frm=None, start=0, until=...)` | so many units of a kind (`None`: who fights) go there by land and stay |
| `Keep(gold, but=())` | nothing is bought that leaves less gold |
| `NoSale()` | no building is sold |
| `Sell(things, below=..., cities=None)` | these buildings are sold, one a turn in each city, while there is less gold than `below`, and not built again. In The Fall of Rome it did not help |
| `Peace(side, ...)` | peace that they offer is signed, they are asked for it every sixth turn, and no order breaks a treaty with them. Without a name: everybody |
| `Build(things, cities=None, once=None)` | the first of these units and improvements that can be built, before what the AI wants |
| `Rates(tax, science)` | fixed shares, in tenths |
| `Only(tweak, first, last)` | another tweak for these turns alone |

**Common fixes** from the library `tools/player/fixes` come after them: `PLAYER = led(TWEAKS, use=["rehome", {"hold_conquered": {"guards": 3}}])`. They look at each order of the AI
that the tweaks had no opinion about, and have the last word of the turn.

### One of your own

```python
class NoBoats(Tweak):
    reason = "ships stay in port before the storm is over"          # said beside a person, and in the log

    def judge(self, p, order, part):                                # an order the AI would give, before it is given
        unit = p.unit(order["unit"]) if "unit" in order else None
        if unit and p.kind(unit)["domain"] == 2 and p.state["turn"] < 10:
            return False                                            # no; True: yes; None: no opinion; another order: that one instead
```

Besides `judge` there are `morning(p)` before the AI's first order and `evening(p)` after its last, in which the tweak orders what it likes (`p.act("fortify", unit=3)`,
`p.go(unit, place)`, `p.attack(unit, place)`), and `question(p, q)` for what the game asks. A unit that the tweak leads itself goes into `p.mine` (by
index): the AI then keeps its hands off it in this turn. `p` is the player of `skills.py`: `p.units`, `p.cities`, `p.state` (the last `turn`), `p.place("Messana")`, `p.fighters(place)`,
`p.odds(unit, place)`. All of it is what the seat sees. `part` is `cities`, `realm`, `talks` or `units`.

### In JSON

- `{"action": "standard"}` asks for the next order, and gives none. The `result` has `order`, one that can be sent as it stands, or null when the AI is through with this turn, and its
  `part`. Then send that order, or another, or nothing; ask again, and it looks at the board as it has become.
- `"no": true` in the next question says that the last order was not wanted: the unit is left alone in this turn. An order that nobody gave counts as a no too.
- `"sees": "seat"` in the **first** question keeps the AI from everything that the seat does not see (not in a game with scripts).
- `"governs": true` in the **first** question lets the AI change the government. It thinks of that in every eighth turn alone, and an older rule here, which asked for three turns in a row, kept every
  side that it led in the government it began with. `standard.py` says it (`led(..., governs=False)` does not); the programs judged without it are pinned to that until they are judged anew.
  Since 2 January 2027 it also means: with `"sees": "seat"` the AI says what to learn (before, the seat got the game's default there: the first advance by its number), and the others' advances count only where the seat
  is told of them, by an embassy or a wonder; it chooses the parts of a spaceship and launches it, by the rule of the computer's own ships.
- from the first question on, every `question` of the game has the AI's answer in `standard`, where it has an opinion: research, government, emissaries, and the
  audiences that it has asked for itself.
- These questions are no orders: they stand in no record, and a game led so is replayed without the AI.

`load` begins it anew. In a client the same is `totui::seat::standard::Adviser`: `hear` for the action, `answer` for a question. A client that lets a day begin again keeps a copy of it from the morning.

### How near it comes to the computer's own side

**It thinks the same.** On the same board and with the same dice every unit goes where the computer would send it (the test `the_standard_ai_says_what_a_computer_does`), and the cities are asked by the
same chooser. **It is not as strong**, since a person's side goes by a person's rules:

- a computer's side **pays nothing for its buildings**, above King it **builds cheaper**, its cities are calmer and barbarians hit it less hard. It puts a part of its gold into an item each
  turn and loses no shields when it changes its mind; a person buys all or nothing and loses half. So on Deity a led side gets a third to a half of the new units. The whole list, level by level: [levels.md](levels.md).
- it changes its government **without an anarchy**, upgrades units and fetches some over the map. A person cannot, so those are left out; a revolution is only made with `governs`, when the AI has wanted the same
  one twice in a row at the turns when it thinks of it, and not twice in 25.
- on Chieftain and Warlord a computer's attack on a person's units counts half, and some events of a scenario are for a person's side alone.
- two computer sides settle war and peace at once. A person has to ask for an audience, and the other may say no.

So that this alone does not ruin a side, the engine keeps house by a person's rules: taxes that pay the upkeep, luxuries when cities riot, one turn's upkeep that is never spent, and of the purchases the AI wants
those first that save a city, then those where a shield costs least.

| Scenario, side | Games | Led in the seat: points, won | The computer's own side: points, won |
| --- | ---: | ---: | ---: |
| The Fall of Rome, West Romans (Deity) | 8 | 9.4, 0 | 25.5, 1 |
| The Fall of Rome, Byzantines (Deity) * | 8 | 3.0, 8 | 37.8, 6 |
| Constantine, Western Dyarchy (King) | 8 | 15.1, 7 | 17.1, 8 |
| Hannibal, Carthaginians (Emperor) | 4 | 15.5, 0 | 19.2, 0 |
| Bronze Age, Egyptians (Deity) | 8 | 6.6, 0 | 17.1, 0 |
| Roman Civil Wars, Senate (Deity) | 4 | 14.0, 0 | 14.8, 0 |

\* The West Romans' objectives decide that one, and the Byzantines win when those fall: their victories say nothing here, their points do.

No tweak, the other sides the standard AI too, the author's level, the seeds from 1 on, mean points at the end. Played before `governs`, so without a change of government.

**It knows more than you see.** As in the original, the AI reads the whole board: every unit and city, and the plans of the other sides. `led(TWEAKS, sees="seat")` takes that away: it is then given a board without
anything hidden. Whoever shows such a player must say which of the two it is. The tweaks never know more than the seat.
