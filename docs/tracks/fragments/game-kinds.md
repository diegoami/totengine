# The kinds of new game: Extended Original, Science Fiction, Fantasy

The owner asked for a page to begin a new game with other units and rules. This fragment has the facts first, then the slices.

## Slice 0: what the original does (2027-01-01)

Sources: **static** = read in the unpatched `civ2.bak`; **file** = the installed text files; **save** = `Fantasy/Ya_Auto.SAV`, which the installation ships: a new Fantasy game of the original on turn 1, world Small. Nothing of this was watched in a running original.

### Which files

| Kind | Folder of its texts | Second folder | Kind byte `0x607782` | Source |
| --- | --- | --- | --- | --- |
| Original | `Original` | the same | 0 | static, `0x4191ab` |
| Science Fiction | `SciFi` | the same | 1 | static |
| Fantasy | `Fantasy` | the same | 2 | static |
| Extended Original | `ExtendedOriginal` | `Original` | 0, and the mark `0x5cecd0` | static |

Each folder has its own Rules, Labels, Cities' names (`City.txt`), Describe, Pedia, Game.txt and Events. Extended Original has no unit, people or icon pictures of its own and takes `Original`'s; its own are `Cities`, `Terrain3` and `Terrain4`. Where a folder has no rules the menu greys out Science Fiction, or Fantasy together with Midgard (`0x419735..0x41980b`).

### Maps

* `@SECONDARY_MAPS` of the Rules has a row for each further map, at most three, of the same size as the first (static, `0x414079`, `0x417533`): Extended 1, Science Fiction 3, Fantasy 3; Original none.
* Each begins **as a copy of the first map** (`0x56ef8b`), and its first number says by which routine it is made (`0x405cf6`): 1 undersea `0x407443`, 2 underground `0x407a4f`, 3 floating `0x405e74`, 4 mostly land `0x408a0d`, 5 gas giant `0x406746`, 6 ordinary `0x4037a5`. The other numbers are sizes, bridges, rooms and ranges. Routines 1 to 5 with their helpers are some 3,500 instructions of plain rules, which draw from the C library's `rand`.
* In the underground the original leaves one way to the first map, a transporter of kind 2 (`0x4084cd`; save: at 23, 17), and a guarded place of four squares (`0x408689`). In a Fantasy game with the map, one Frost Giant of the barbarians stands on its first square of terrain 2 (`0x488e71`, `0x40893e`; save: type 59 at 10, 8 on map 2).
* Afterwards land numbers, regions and fertility are made for every map; on the Fantasy underground and sky other terrains are fertile (`0x40328f`).
* Names of the maps, `@TRANSPORTOPTIONS` (file): Earth, Centaurus; Funestis, Orbit, Naumachia, Nona; Surface World, Undersea World, Underworld, Cloud World.

### Peoples and their beginnings

* `@INITIAL_SETTINGS` has for each leader **the map it begins on, its settler and its defender** (static, `0x413aac`, read at `0x489290`, `0x489afd`, `0x489c40`). That also settles the byte `0x606f80` which `plan-several-maps.md` leaves open: it is the leader's home map.
* **Only the three alien peoples of Extended Original begin elsewhere**: Gazpichi, Brr'til and Treg, all of colour 7, on Centaurus, with a Chon-ee as defender, and the settler of row 0. In the other kinds everybody begins on the first map, with a settler of the people's own: Nidus for the alien half of the Science Fiction peoples; Goblin, Stygian, Merfolk, Elvish and Buteo settlers in Fantasy (file; save).
* Fantasy's events give Merfolk, Goblins, Stygians and Buteos a second settler on their own world on turn 2, and peoples their city style as an advance on turn 1 (file).
* The place is searched as in the Original game, on the people's map (`0x488499`); distances are to units of that map. Second units and first advances by the same balance (`0x487ea9`; kinds 1 and 2 give everybody a second unit on the highest level). `@LEADERS2` says which groups of advances a leader may have or research (`0x4a2098`, `0x4a2111`; known before).
* 21 leaders each. Fantasy has seven peoples, three leaders each (Readme, point 18).

### Ways between the maps

`@MAP_TRANSPORT_RELATIONSHIPS` and the fields B, D, E, F of `@UNITS_ADVANCED`, as in Midgard, where all of it is ported. Science Fiction has 12 links in use, and its events teach settlers to build transporters as advances 66, 13 and 79 are found (TRANSPORT). In Extended Original nobody reaches Centaurus before a ship has arrived or a transporter is built (Colonist, Mupbu).

### How it is won

| Kind | The ship | Besides conquest |
| --- | --- | --- |
| Extended Original | its arrival does not end the game: events land Colonists and Marines on Centaurus and open advance 63 to all | advance 99, Transcendence: ENDGAME. Bloodlust cannot be chosen (`0x4160c2`) |
| Science Fiction | no event takes it up, so the first arrival ends the game as in the Original | advance 81, the EarthGate: ENDGAME |
| Fantasy | the siege engine: an event for each size 1 to 4 tells the victory and ends the game | future advance 8, by lot one in 35: ENDGAME |

Source: the three event files; that an arrival without an event ends the game, `0x4740f9`.

### Calendar and boxes

The same turns and years as in the Original (no reader of the kind byte in the date; static). The words are those of `Labels.txt`: First Age and Second Age in Fantasy; A.P. in Science Fiction. The boxes are the same with other words (`Game.txt`): difficulty from Species to Phylum, barbarians from Wreckage Only to Wrath of Gaia.

**Not known:** anything that only a running original shows, such as how the page of starting years looks there.

### Everything else that asks for the kind

Some forty routines read the byte. Ported already: villages, barbarians, diplomats, city styles, production, the way between maps, second units. Not: the accelerated start of kinds 1 and 2 (`0x48a428` has lists of its own), and windows that look otherwise.

### How large the slices are

| Slice | What is missing | Size |
| --- | --- | --- |
| 2. Extended | a second map from our own generator with its own terrain table, a start on it, events in a generated game, resources by kind | middle: everything after the start is there from Midgard |
| 3. Science Fiction | the routines 3, 4 and 5 of the further maps with vectors, sixteen links | middle to large, nearly all in the generator |
| 4. Fantasy | the routines 1 and 2, the barbarians' giant, fertility by map | middle, after slice 3 |

The first map of every kind comes from our generator, as in the Original game.

## Slice 1: the page of a new game (2027-01-01)

**New Game** opens one page instead of a chain of boxes: the band with the kind of game, its picture and two lines, nine settings in one row, each with its value, and one gold button. `client/anew.rs` is the page, `client/setup.rs` the choices and the original's boxes, which a click on a setting opens.

* `Chosen` holds every choice. A setting keeps a copy before its first box: Esc out of it brings back all of it, OK leads to the page.
* Where the old boxes went: the custom features stand under Rules, but for the choice of opponents, which is beside their number, and the accelerated start, which is the setting "Begins in". "Customize World" is a link that asks for the five boxes of land and climate.
* Changed on purpose: the land and climate chosen last hold for the next game too, now that the page shows them. "All as usual" brings the original's defaults back. Before, "New game…" had the usual world and kept the others for "Customize World…".
* Where there is one kind (the open demo, or an installation without the other folders), no card is shown: a card that is the only one chooses nothing.
* The setup line is what it was for the same choices; the tests of the boxes compare the same lines as before.

> `client-new-page.json` (`crates/totui/src/client/setup.rs`, filter `kinds`, target `-p totui --lib new_game`, needs the installation): 8.
>
> CHANGELOG, Changed: **New Game is one page** with every setting and its value, and one button that begins. A click on a setting opens the original's box for it.

## Slices 2 to 4: the three other kinds (2027-01-01)

**What a player sees.** Extended Original, Science Fiction and Fantasy begin from the page, each with its own rules, peoples, pictures, sounds, events and worlds. They are played, saved and loaded in both clients, against ToTEngine's own AI or the original's.

**Native** (`tools/further_maps_check.py`): the whole of `0x405cf6` in the unpatched program on 240 first maps of our making, 484 further maps of all five kinds. `engine::further_maps` makes the same: every terrain, landmass number and fertility, the way up from the underworld, and the state of the lot at the end. Replaced in the probe: Windows' memory, the pictures, the message loop and the coarse regions of the Go To. Two native quirks are kept and named in the module: two routines look at twenty squares by a table of eight and read on into the next one, and a river draws numbers for the woods about its spring and writes nothing.

**Static:** who begins where and with what (`engine::kinds`); the giant; that the starts are balanced on the map of the civ placed last, so that an Extended game with an alien people helps nobody on the Earth; that the events of turn 1 run at the start and SCENARIOLOADED does not (`0x4638e8`; the installed first turn has the three advances of turn 1). All maps have one resource seed (that save).

**Engine runs**, seven computers, world Small, every level of difficulty and barbarians: see the table. No fault, no refused production, and whichever game was played twice had the same order log.

| Kind | AI | Further worlds: first city (turn) | Fights there | Ways between the worlds | How the 12 games ended |
| --- | --- | --- | --- | --- | --- |
| Extended | `builtin-1` | Centaurus 17 to 22, by the alien people that begins there | 16 | nobody crosses | 12 by the date |
| Extended | `original-units-1` | Centaurus 11 to 14, the same | 26 | nobody crosses; no ship is launched | 12 by the date |
| Science Fiction | `builtin-1` | none | none | none built, nobody leaves Funestis | 12 by the date |
| Science Fiction | `original-units-1` | Orbit 185 to 348, Naumachia 331 to 505, Nona in 4 games 370 to 440 | 410, 159, 1 | transporters in every game; some 9,000 crossings | 11 by the date; 1 by a ship that arrives on turn 405, 2004 A.D. |
| Fantasy | `builtin-1` | underworld 11 to 29 (11 games), clouds 12 to 30, sea floor 12 to 60 (7 games, in 6 of them by the Merfolk) | 5,340, 121, 62 | by units that can; builds none | 12 by the date |
| Fantasy | `original-units-1` | underworld 8 to 103, clouds 8 to 18, sea floor 8 to 365 | 7,648, 193, 586 | by units that can and by transporters of its own | 12 by the date |

72 games, seeds 1 to 12, seven computers, each played twice. Crossings and fights are counted between one turn and the next, by where a
unit stood when the turn began, so a few are missed. **No computer wins by conquest, Transcendence, the EarthGate or the fortress of
Loki.** In the Extended game no computer launches a ship before the calendar ends, so the two worlds never meet unless a person makes
them: that decides what its card promises, which speaks of what can be done and not of what the others will do. The box of the
opponents says the rest. One more game of Science Fiction had a ship under way when the years were over.

**The Original game is what it was**: 30 games of 120 turns with all settings of the setup line, by the build before this branch and by this one, have the same order logs to the byte, with the sum of the world at the start; saves of three games by the one load in the other.

**What is different from the original**

* The first map, and Centaurus, come from our generator. The lot of the further maps is a stream of its own.
* `builtin-1` builds no ways between maps: in Science Fiction, where none is there at the start, it stays on Funestis. In the other two it goes where ships and passages lead. `original-units-1` lives on all maps of each kind.
* No accelerated start for Science Fiction and Fantasy: `0x48a428` has lists of its own for them, not ported. The page does not offer it there.
* Videos and the original's end screens are not shown; nothing else in the three event files is left out (`what_the_events_of_the_kinds_lack`).
* Lua files in these folders (`Scifi/events.lua`, from ToTPP) are not run, as by the unpatched original.
* Watching such a game is not offered by the clients; `kind_games` plays them.

**No correction bit:** these games did not exist, and the word `kind=` marks them.

## The Original game's `Events.txt` (correction 2^43, `player::STANDARD_EVENTS`)

The original runs `Original/Events.txt` in its standard game as the other files in theirs (static: one loader for all folders). The installed file has
one event: RECEIVEDTECHNOLOGY with `futuretech=5` and RANDOMTURN with `denominator=3`, then the words and ENDGAME. A new game asks for it,
played or watched; one that was saved before has no such bit and goes on without. The file is no part of the identity of a game, for then no
older game would load; a game with other events than it was played with is refused by its checksum when it is played again. Its film is not
shown. `a_standard_game_runs_its_events_if_it_asked_for_them`.

**AGENTS.md**, bits of `corrections`: 8796093022208 is `player::STANDARD_EVENTS`; the next free one is 17592186044416 (2^44).

## The usual opponents of a new game are the original's AI (the owner, 2027-01-01)

`setup::USUAL_OPPONENTS`. It holds for the page of a new game, the quick start, a watched world, every kind and every modpack. Where the original's AI cannot
play by the rules ([`native_ai::supported`]: a road three times as fast), `setup::able` takes ToTEngine's own and the setting says so. A choice of other opponents is
kept with the rest of the page (`opponents` in `setup.json`). Saves and records name their players and keep them. `totctl campaign` and the MCP server keep
`builtin-1` as the default: recorded commands and manifests without `--policy` must give the same game.

**The wait after End Turn** (`person_against_ai`, one world of 75x120, a person and six of them, on a machine that was busy with other work): 0.05 seconds on turn
100, 0.06 on 200, 0.10 on 300, 0.25 on 400, 1.1 on 500, 1.6 on 520 and at most 3.1. It is played in steps of at most 0.3 seconds, so the window
goes on answering.

With four worlds of that size and seven computers (Science Fiction, `kind_games … large`): 0.3 seconds a round in the first half of the game, 0.7 in the
third quarter, **5.7 in the last and at most 9.2**, for some 2,000 units.

## Slice 6: the same play in less time (2027-01-01)

A profile of turns 480 to 505 of that world (Science Fiction, 75x120 four times, seven computers) took 3.57 seconds a round with the last row of this table alone done, and takes 1.52 with all. What was
done over and over, and is now done once:

| What | Share before | Now |
| --- | --- | --- |
| `Rules::unit_domain`, `unit_role`, `unit_flags` and the other numbers of `@UNITS` were read from the text each time | 12 % | read once, forgotten when a section changes (`UnitNumbers`) |
| `asking_live_units` copied and compared two bytes for every square of every map at each question of the unit AI | 12 % | one comparison of the whole |
| `region_water_sets` went round every land square for every ship | 10 % | kept until the ground or its regions change |
| `note_submarines` asked for each submarine whether any unit sees it | 7 % | what `reveal` has just found out |
| `tile_stack` and the walks through a stack went through all units | 8 % | `units::Units`: a table of who stands where, made at the second question after a change |

Three smaller ones after that: the head of a stack by the same table, and the records of all squares made without looking each up.

**Seconds a round**, by quarters of the whole game on that world (`kind_games … large`, seed 1, this machine with nothing else to do): 0.07, 0.12, 0.32, 1.47 and
at most **2.20**. Before, by the same build side by side with the new one while the machine was busy, 6.75 in the last quarter and at most 13.1, against 2.24 and
4.2 after the first five. Fall of Rome, 480 turns side by side: 0.79 and at most 2.2 before, 0.51 and at most 0.9 after.

**Order for order the same:** by the build before and this one, the same hash of the order log, which has the sum of the board at the end of every round:
18 generated games of the three further kinds to their end, 2 of the Original; 46 scenario games with 1.6 million lines of orders by either AI (`totui --example order_log`);
and the whole game on the largest Science Fiction world.
Of the 116 recorded games in `docs/play` 16 replay to their recorded board (`seat.py replay`); the other 100 are refused by both builds with the same words: most
are of scenarios that are not installed here, and `hannibal/hand-seed31` belongs to an older build, as `docs/play/README.md` says.

> `units.json` (`crates/engine/src/units.rs`, filter `units::tests`): 4; `unit-numbers.json` (`crates/tot-kit/src/rules.rs`, filter `rules::`, target `-p tot-kit --lib`): 5;
> `kept-water.json` (`crates/engine/src/native_ai/run/naval.rs`, filter `the_kept_water`): 2. `scenario-pictures.json` (`crates/totui/src/client/scenario.rs`) 4 and
> `scenario-pictures-packs.json` (`resources/packs.rs`) 2, both with filter `a_scenario_is_shown`, target `-p totui --lib`, and the installation.

> CHANGELOG, Changed: **The original's AI plays against you in a new game** unless you choose ToTEngine's own, as in a scenario.
>
> CHANGELOG, Added: **The Original game's own event**: late in the game the fifth future advance may win it, as in the original.

## Slice 5: modpacks (2027-01-01)

**What a player sees.** A row "Modpacks" on the page of a new game and a page of their own behind it, with a card for each: name, maker,
what it changes, what of it is not used, its ReadMe, some of its units. A click plays with it; an archive can be unpacked.

* `resources/packs.rs` finds and reads them, `resources/packs/zip.rs` unpacks, `client/packs.rs` shows them. Folders: `Mods` beside the saved
  games, and `Mods` in the installation, which is only read. Links are not followed.
* The folder that counts is the first one, four deep, with a `Rules.txt` or one of the game's pictures. More than one Rules file is more than
  one kind of game: by `@SECONDARY_MAPS`, else by name. What is missing is the kind's own; rules without `@UNITS_ADVANCED` are completed by
  `old_save::modern_rules`, as an older scenario's are.
* `Kind::check_pack` says whether rules can begin a game. With rules of its own a game of one world begins as the others do, by
  `@INITIAL_SETTINGS` (`0x413aac` reads it for every kind), for a modpack may have a settler for each people.
* **Saves:** `pack=<mark>:<name>` in the setup line. The mark is made as that of an edition ([`resources/edition.rs`]): rules, events, names of
  cities. Nought is a modpack of pictures, which decides nothing: a game goes on without it. A folder with another name is found by its mark.
* **Untrusted:** every file goes through the readers and bounds of scenarios. Numbers beyond 16 bits, binary files and lines without end are
  refused with their line. The unpacker refuses the whole archive for one name that leads elsewhere, leaves out links and 24 kinds of
  programs, holds to the sizes that the list names and to 5,000 files and 800 MB, and leaves nothing behind when it fails. No Lua is run.
* No new dependency but `flate2`, which the pictures had brought already. For `.7z` there is `sevenz-rust2` (Apache-2.0, pure Rust); for `.rar`
  only wrappers of the non-free `unrar`. Neither is built in: the card asks to unpack such a file by hand. **A question for the orchestrator.**

**The owner's eleven**, unchanged; nothing of them is in the repository. Played by computers from turn 1 to the end, twice each, with the
same log (`cargo run --release -p totui --example packs`).

| Pack | What it is | Recognised | Played |
| --- | --- | --- | --- |
| EmpireEarthMod | a whole mod, maker named | rules, events, pictures, city names, Civilopedia, sounds; not used: 13 saves, 32 films, 4 programs | by ToTEngine's AI until its own event ends it on turn 451; its roads shut the original's AI out |
| Triumph and Tragedy for ToTPP | a whole mod that tells its story by 133 Lua scripts | the same and music; not used: the scripts, 2 saves, 8 programs, 34 unit types beyond 80 | by ToTEngine's AI to the last year, **without its story**, which the card says; its roads shut the original's AI out |
| ToT Original Graphics | pictures and two Rules | both kinds, Original and Extended; its `Install.bat` is not run | both kinds by both AIs to the last year |
| Modern Nations (older edition) | rules, names, GIF pictures | completed from Test of Time's rules; from its ZIP file | by both AIs to the last year |
| Nations at War (older edition) | the same, 8 maps, 2 scenarios | completed; the scenarios not used here | by both AIs to the last year |
| 100y, Hellas | pictures and rules for one scenario each | yes, and for which scenario | by ToTEngine's AI to the last year; their roads shut the original's AI out |
| Casus Belli | the same | yes | no: its leaders have no settlers to begin with, which the card says |
| Sengoku, ZWK, Imperium | pictures for one scenario each | yes | pictures alone, read for all four kinds |

"Remove Static.spr", which one ReadMe asks for, needs nothing: ToTEngine draws from `Units.bmp` and never opens a `.spr` file.

Six of the eleven are pictures for one scenario each, and say so in their ReadMe. They are offered with a new game, with a sentence that their
units are that scenario's. On the page of a scenario they can be chosen for it: slice 7.

**Not done:** Lua for a new game (Triumph and Tragedy lives by it), moving pictures, `Improvements.bmp`, unit types beyond 80 as something to build,
"the rules of this scenario" from the list of scenarios.

## Slice 7: somebody else's pictures for a scenario (2027-01-01)

A setting **Pictures** on the page of a scenario, where there is a modpack with any (`brief::Page::Pictures`). `Resources::paint` takes the sheets alone: the
identity, the rules and the sources stay, so that a saved game does not know of it, and `a_scenario_is_shown_with_the_pictures_chosen_for_it` compares the
checkpoints. Every way into a scenario goes through `paint_the_scenario`: a new game, a saved one, a watched one and a recorded one. The choice is
`scenario_pictures` in `setup.json`. Where an author exchanges the pictures during the game (`file_sets`), the author's new ones are shown.

**Not tried:** a pack with the scenario that it was made for. None of those six scenarios is in this installation; the figures of the packs stand where
Test of Time has them, and were looked at on their cards.

## Texts for the shared registries

**docs/evidence/README.md**

> [`further-maps.json`](further-maps.json) and [`further-maps-vectors.txt`](further-maps-vectors.txt) (`tools/further_maps_check.py`): the further maps of a new game, 240 worlds of up to four maps; replayed by `native_further_maps`.

**docs/evidence/mutations/README.md**

> `packs.json` (`crates/totui/src/resources/packs.rs`, filter `packs`, target `-p totui --lib`): 10; `packs-zip.json` (`resources/packs/zip.rs`, filter
> `resources::packs`, the same target): 15; `usual-opponents.json` (`client/setup.rs`, filter `opponents`, target `-p totui --lib gives_way`): 5;
> `standard-events.json` (`crates/engine/src/player.rs`, filter `a_standard_game`, needs the installation): 3. `further-maps.json` (`crates/engine/src/further_maps.rs`, filter `native_further_maps`): 25; `kinds.json` (`kinds.rs`, filter `kinds::`, needs the installation): 7; `client-new-page.json`: 8.

**Makefile**, the list of `py_compile`: `tools/further_maps_check.py`

**CHANGELOG.md**, Added

> **The other three games of Test of Time can be begun**: Extended Original, Science Fiction and Fantasy, each on its two or four worlds, with its peoples, events and victories.
>
> **Modpacks for a new game**: put a folder or a ZIP file into `Mods` beside the saved games, and it has a card.
