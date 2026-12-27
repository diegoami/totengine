# Row 30: names of new cities

Branch `claude/row9-original-ai-clients`. No format or version change. Labels as in the [row 9 fragment](row9.md): *static* = read in the disassembly of the unpatched `civ2.bak`, *file* = read in installed files.

## The original's rule

**Native** (`tools/city_names_check.py`, 1,500 contexts of four to eight new cities each, on city files the probe writes): steps 1 to 5. *Static:* the rest.

`0x4323af(city)`, called for every new city by the routine that creates one (`0x432e91`):

1. Each of the 21 leaders has a counter, byte `0x606f4d + 60 * leader`. It goes up by one, before anything is read.
2. The list is the section of `City.txt` named by the plural of the civ's **leader row** (word `+0x54` of `0x606f00 + 60 * leader`). The file is that of the game's own folder; the common one (`0x606a30`) counts only where the folder has none, and a tribe the folder's file leaves out gets nothing from it. The counter is the line to take. It is the row's name also where a scenario calls the civ something else (*static*).
3. Past the list's `@STOP` it counts on in `@EXTRA`. Past the end of that, the counter goes to 0 and it begins again with the first name; it gives up after a second try.
4. **It never asks whether a city has that name already**: not after a capture, a loss or a renaming. After the end of `@EXTRA` names come twice.
5. Without a section for the tribe it writes no name: the record keeps what stood there. The creating routine has cleared it by then (*static*). The counter goes up all the same.
6. A person sees the name proposed (`NAMECITY`). Cancelling takes the city back and the counter goes down by one (`0x547a57`), so the same name is proposed next time.
   A counter that runs round past 255 stands on the title's line: the city is called `@HUNS` (native).
7. A new civ's leader starts at 0 (`0x4890c9`).

A name is cut at 15 characters. The section's title is compared without regard to case. **The original crashes** (null pointer at `0x48655e`) when a tribe comes to the end of its list and the file has no `@EXTRA`, or the list ends with the file and no `@STOP`. The installed files have both; here such a file will simply begin again.

## Saves keep the counters (static and file)

After the city records a file holds three bytes for each of the 21 leaders: byte `+3` (the leader is taken), **the name counter `+5`**, byte `+4` (loader `0x4600ff`, `0x46013c`, `0x460179`). `crates/tot-kit/src/sav.rs` skipped them as terrain bytes and reads the counters now. In `Hannibal.scn` they are 45, 31, 8 and 18 for the four civs, which own 45, 31, 8 and 18 cities.

So a scenario goes on where its author's game stopped, and not with the first name.

## Here

* **The lists come with the rules** (`tot_kit::Rules::city_lists`, the text), read by the clients when they load a game: `City.txt` of the scenario's or game's folder, else of `Original`, else of the root.
* **A game asks for them** at its start: `Command::CityNames { lists }`, `city-names <mark>` in the checkpoint, `Q <turn> <civ> city-names <mark>` in the order log. The mark is the 64-bit fingerprint of the text; **no text of the installation is in a save**. On a replay the lists at hand must have the same mark, else the game is refused: "This game names its cities from a City.txt that is not here any more, or was changed since. It cannot be continued without that file."
* The mark stands in the command and **not in the resource identity**: the identity is compared as a whole, so another line in it would have refused every older save.
* Both clients ask for a new game with tribes and for every scenario or `.sav` opened; watched games use the lists too (they have no journal). A game from the setup screen's **Start game** has no tribes and does not ask. Older saves, `totctl` and its MCP server, campaigns and the demo are as before.
* `WorldState::next_city_name` serves the proposal (`HumanSession::proposed_city_name`) and `create_city`, so settlers of all policies, villages and the native unit AI name alike. The counters come from the file; a new tribe in a dead one's place starts at 0 (`restart.rs`).

**Engine policy**
* A tribe without a list keeps "Huns 23". The original leaves such a city **nameless** (*static:* `0x432e85` clears the name just before `0x4323af`).
* So in **Hannibal** nobody gets names: its `@LEADERS` table is garbled (the Romans' plural reads "President"), and its `City.txt` has no such section. *Static:* the original looks the same word up. The row of the seat that was the person's is read back from the file, which the engine does not do; what it holds there is open. In Constantine the Armenians and the Persians have no list either (their rows say Bulgars and Drevljans).

## Evidence

`city-names.json`, `city-names-vectors.txt`; replay `native_city_names_vectors`, 1,500 of 1,500. Mutations: `mutations/city-names.json`, 13 of 13 killed. `a_game_names_its_cities_from_the_lists` (proposal, cancel, another name typed, the computer civs' cities, checkpoint, log, other lists refused, a game that does not ask), `a_new_tribe_names_from_the_first`, `installed_files_keep_the_counters`; in the client `a_new_game_proposes_the_tribes_names` and `installed_new_scenarios_ask_for_their_opening_events`.

## Open for the lab stream

A client checkpoint with `city-names` can only be replayed with rules that carry the lists. `totctl` and `tot-record` parse `Rules.txt` alone, so they refuse such a game with the sentence above. To replay one, set `rules.city_lists` after `parse_rules`.

## To try by hand

New game, found a city: the box proposes the first name of the tribe (Romans: Rome). Cancel and found again: the same name. Fall of Rome: the Huns' next city is Khorasan, the Visigoths' Gordium. Rename `City.txt` and load the game: it is refused, with the reason.

## Texts for the registries

* `CHANGELOG.md`: "New cities bear the names of their tribe's list, as in the original; the name box proposes the next one. Games started before number them as they did."
* `docs/evidence/README.md`: "City names (`city-names.json`, `tools/city_names_check.py`): the original's routine `0x4323af` on authored lists, 1,500 contexts, replayed by `native_city_names_vectors`; 13 mutations."
* `docs/evidence/mutations/README.md`: `city-names.json`, `crates/engine/src/city_names.rs`, test `native_city_names`.
* Pinned files that changed (`docs/scenario-engine-baseline.json`): see the list `test_scenario_inventory.py` prints.
