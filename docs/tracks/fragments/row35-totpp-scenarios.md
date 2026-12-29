# Row 35, second half: scenarios made for Test of Time

The files are the Scenario League wiki's; none is in the repository. Names and numbers only.

## Two framings the reader did not know

`tot_kit::sav`, branch `claude/lab-fall-of-rome`.

* **Version 0x31** is 0x32 without the 168 bytes before the transporters' count. The original opens it (row 9's session, `0x45f0f8`); we refused it.
* **Version 0x33 of ToTPP's older releases** has the extra byte a tile on all maps but the last, so a file with one map has none. The reader took it for granted on every map. Both forms are tried, and the units and cities say which one holds.
* **A living city may have no name** (the first byte cleared; Lost Legions, two of Korea). It is accepted where it stands on a tile marked as a city's.

*Native*, by row 9's harness for the original's loader `0x461033`, on 45 downloaded files of versions 0x31 and 0x32: every one is read to its last byte, and every unit's place, kind and owner, every city's first 54 bytes and every tile of the first map stand in the original's memory as this reader has them. The files are not installed, so this is no check others can repeat; version 0x33 is ToTPP's, which the original refuses, and rests on the framing: all 6 such files have every living city on a city's tile.

Mutations: `save-frames.json`, `crates/tot-kit/src/sav.rs`, test filter `sav::`, 16 of 16.

## MOVEUNIT: a computer's army goes where the scenario sends it

18 of the 48 scenarios have it, 477 actions in all, most of the industrial age and the World Wars among them. Of the installed ones two spare files of Hannibal have it, and of Multiplayer Gold's the American Independence, the Crusades, World War I and the American Civil War: their games go otherwise since.

**What the original does** (*native*, `tools/move_unit_check.py`, evidence `move-unit.json`, `move-unit-vectors.txt`: 3,000 event files read by its parser `0x4d3e44` and run by its handler `0x4d26e2`): it goes through the units from the last slot down. A unit of the named civ between the four corners gets the orders "Go to", the destination and the mission `0x37`, which the strategy pass then leaves alone (`0x508799`). Left out are units asleep, at work, under way or on alert, and missiles. A person's units and a dead civ's are not sent. `numbertomove` is required: without it, or with a remark behind a name, the original refuses the whole file.

**A defect of the original, and whom we follow.** It compares the unit type of the event with the number of the unit's *slot* (`0x4d284c`), so that `unit=` with a name sends whoever stands in that slot; only ANYUNIT works. In 456 of 1,419 contexts with a name that makes a difference. ToTPP mends it (`[MoveUnitEvent]`, on in the installed `TOTPP.ini`) by comparing the unit's type. The engine does as ToTPP, for which the scenarios that name a type were made.

**Which games.** A correction bit of new games, 64, asked for only where the events have the action; older games go on without. The bit itself is asked, not `WorldState::corrected`, which holds in every game with the original's AI: found by replaying the listed wins, for with it every computer unit with Go To orders marched in scenarios that lack the action. It is asked for before the opening events now, for one of them may need it; `may_run_opening_events` allows that.

**What becomes of the order.** With the original's AI the unit's visit carries it out, as in the original: units in the open march, a city's defenders stay (Frederick the Great, 25 turns: of 3,198 unit turns without a step 2,830 were in cities). `builtin-1` does not know the order, so the turn's order pass walks it (`WorldState::march`, engine policy); a defender in a city and the last unit of one stay.

**Not done:** units on other maps than the first.

Mutations: `move-unit.json`, `crates/engine/src/effects.rs`, `native_move_unit`, 15 of 15.

## Unit types past the 80th

The original has 80 rows: a civ's record counts its units by type in 80 bytes, and its own parser knows no further type. ToTPP's `[Units]` adds some, and Burma Campaign and the Spanish Civil War use them. The strategy pass already passed over their count; when it disbanded such a unit it asked for the count all the same and crashed. Now the living units are asked (`strategy_missions.rs`). `a_unit_of_a_type_past_the_table_is_disbanded_too` takes the native cases in which a unit is disbanded and gives its type the number 82. Both scenarios play since, the Spanish Civil War to its deadline.

## Smaller stoppers

* **Several maps of which only the first is lived on** (Battle World War II, The Lost Colony): the original's AI plays them, and the preflight says that nobody lives on the others. Where somebody does, it refuses as before.
* **A row after the hundredth advance** (The Lost Colony has 101): not read, as the original has room for 100. It stopped both AIs.
* **No last turn:** the preflight says so. `ARENA_TURNS`, and `--turns` of `tools/arena.py run`, stop a game after that many rounds.

* **Cities without a unit on the other maps** (Napoléon I, 14 that its script keeps): played as well, and the preflight names how many are left out and whose.
* **A unit without hit points** (Napoléon I's placeholder "DO NOT USE", which only its script forbids to build): the defender's rating divides by them, in the original too (`0x53fb60`). Such a unit counts as having one point here.

## Registry texts

### `docs/evidence/mutations/README.md`

| `save-frames.json` | `crates/tot-kit/src/sav.rs` | `sav::` (`-p tot-kit --lib`) | 16 |
| `staged-talks.json` | `crates/engine/src/native_ai/parley.rs` | `native_staged_talks` | 18 |
| `staged-loop.json` | `crates/engine/src/native_ai.rs` | `the_loop_visits` | 5 |
| `further-types.json` | `crates/engine/src/original_production/situation.rs` | `types_past_the` | 2 |
| `further-types-answer.json` | `crates/engine/src/original_production/chooser_wrapper.rs` | `types_past_the` | 1 |
| `further-types-checksum.json` | `crates/engine/src/original_production/state.rs` | `further_types_are` | 2 |
| `old-save-numbered.json` | `crates/tot-kit/src/old_save.rs` | `old_save` (`-p tot-kit --lib`) | 7 |
| `sent-units.json` | `crates/engine/src/unit_orders.rs` | `goto::` | 2 |
| `no-ships.json` | `crates/engine/src/native_ai/production/inputs.rs` | `the_apollo` | 4 |
| `space-race.json` | `crates/engine/src/original_production/home_improvements.rs` | `space_race` | 7 |
| `destroy-civ.json` | `crates/engine/src/removal.rs` | `wiped_out` (needs `CIVTOT_HOME`) | 9 |
| `destroy-civ-event.json` | `crates/engine/src/effects.rs` | `an_event_destroys` | 2 |
| `road-search.json` | `crates/engine/src/connections.rs` | `connections` | 6 |
| `move-unit.json` | `crates/engine/src/effects.rs` | `native_move_unit` | 15 |

### `CHANGELOG.md` (Unreleased)

- Scenarios of Test of Time's first version (0x31) and of ToTPP's older releases (0x33) open, and so do files with a city that has no name.
- The original's AI plays scenarios with the option for civilizations whose friends and foes are given (0x8000): Cradle of Blood, Ancient Steel and others.
- The scenario event MOVEUNIT sends a computer civilization's units on their way, in new games.
- The original's AI builds in scenarios with more than 80 unit types. No computer city chose anything there before: American War of Independence, Napoleon I, the Spanish Civil War, Korea, Burma and others.
- The original's AI plays scenarios of several maps where no unit stands on the others: Napoleon I, Battle World War II, Lost Colony.
- Scenarios of the last version of Multiplayer Gold (0x2c) open and are played by both AIs, as the older ones are.
- The original's AI goes on building when the Apollo Program stands or a city makes a spaceship's part. No computer city chose anything from then on, in long new games too.
- The scenario event DESTROYACIVILIZATION wipes a civilization out, in new games.
- Games with many cities or trade routes play faster, most with our own AI.
- A scenario's folder may bear an accent.
- Watching: nations read as such ("France takes Ulm from Austria"), a calendar of turns is not written twice, long names fit the Follow button, long event texts keep their lines and show where they are cut.

## The Apollo Program stopped all building

Counted over the 86 installed, Multiplayer Gold and downloaded scenarios that `original-units-1` plays (25 seconds each, seed 1): nothing missing and nothing off the map, and refused choices of cities in ten of them, all for one reason, `SpaceRace`: Apocalypse, Hidden, Battle, Atolon, Gulf War, Zeus, American Independence, Napoleon (Multiplayer Gold's), World War 79 and the Thirty Years' War. Five of them built nothing at all from the first turn. The chooser's space race was not ported, and it refused **every** city as soon as one city anywhere made a part of a ship, or wonder 25 was not to be had any more and the civ knew what a part takes. An ordinary long game gets there as well.

*What the original does.* Its chooser `0x47e26b` keeps in the local `-0x54` how much of a race there is: `0x55376f()` (option 0x80 not set, and wonder 25 not to be had any more or a person knows Space Flight) and `0x5537c9(civ)` (a person may be first).

* **Option 0x80 set, as in eight of the ten**, Multiplayer Gold's Napoleon and American Independence among them: the value is 0, everything is chosen as without a race, and a part cannot be built (*native*, `spaceship_controls` in `original_production_eligibility_check.py`). So the original picks a part in none of Napoleon's choices.
* **Not set** (Hidden, Zeus, usual new games): the value is 1 or 2. It changes six buildings and nothing else but the parts: University and Research Lab only while the civ does not know Space Flight; at 2 no Stock Exchange without a mood that asks for it, and no Sewer; Supermarket 2 and Superhighways 6 points later for each.

*Native*: 600 contexts of the home improvements with the value at 1 and 2 (`original_production_home_check.py --race`, `original-production-race-vectors.txt`), and the whole chooser in 193 worlds with Apollo built and no part to be had, 119 with 1 and 74 with 2 (`original_production_composed_check.py --race`, `original-production-race-composed-vectors.txt`). All replayed; the older vectors are unchanged.

*Ours (engine policy)*: there are no ships in the engine, so a part is nobody's to build and the original's next choice holds; a city whose item is a part, as a scenario's file can have it, counts as at the Capitalization. **Open:** the points of the parts themselves (`0x4823af..0x482544`) and so how often the original would pick one where the race is on.

## MOVEUNIT sends whom it sends

Two faults of the first version, `aa3c4c49`: the march of a computer's units began in games without the action (found and mended by the orchestrator, `0181814b`), and where the action is, it also moved units that had Go To orders from the scenario's file. The world keeps the units an event has sent (`WorldState::sent`, by slot and own number, rebuilt by replay), and only those march.

*Against main* (`59e4f045`, before MOVEUNIT), the checksum of the world after every round, 140 games of seed 1 (one of 16): all 62 installed scenarios of both editions with `builtin-1` (10 rounds) and the 60 of them that `original-units-1` plays (40 rounds), and longer ones of Alexander (`builtin-1,1=original-units-1`, 201 rounds), the Fall of Rome (seed 16, 121), 1200 BC (61), Cradle of Blood (13), Mongols (26 and 61), Warlords of China (61). 111 are equal to the last round. The others differ for three reasons, and no other:

* **MOVEUNIT** is played: American Independence, Crusades, World War I, American Civil War, Jihad, Battle of France 1944. From the first round where an event of the first turn has it.
* **The space race** no longer stops the building: Battle, Hidden, Atolon, Gulf War, Zeus, Napoleon, World War 79, only with `original-units-1`.
* **Constantine**, from the first round: a new game asks for its corrections before the opening events and not after them, so those are read apart as well. Main with only that order changed gives the same 60 checksums, with both AIs.

*Then the space race and DESTROYACIVILIZATION against `c2940bb6`, and again on row 9's talks and barred ground against `078a5492`*, the same 140 games: 139 equal to the last round both times, with Multiplayer Gold's Napoleon and American Independence among them. New World with `original-units-1` differs from round 36, where its event wipes the Africans out. Hidden and Zeus, where the race is on, do not differ in 40 rounds.

## One scenario of each age in the client

Watched in the browser client at 1920 × 1080, start box, normal, film and fast: Cradle of Blood (bronze), Mongols (medieval), American War of Independence (18th century), Napoléon I, American Civil War, Red October (First World War), Battle of France, Vietnam, Bitterfrost V (fantasy). Terrain, units, cities, names, dates and tables are each scenario's own. Repaired, in `watch/show.rs`, `watch/draw.rs` and `resources.rs`: "France take Nürnberg from the Austria"; "Turn 2 · Turn 2"; a cut "Follow Khaarov Commonwe"; event lines broken after a word or two; an event text cut without a sign; a folder with an accent was listed and then refused.

## More than 80 unit types: nobody built anything

The American War of Independence ran 90 rounds without one city changing hands. Every one of its cities starts on Capitalization, where the original's city phase leaves it (`0x4c62b2`, `0x4c7760`), until the chooser `0x434d81` is asked: after a discovery, a lost defender, a change of the landmass's policy. It was asked 1,064 times in 90 rounds and **refused each time by our port** (`InvalidFacts`): a living unit of a type from 80 on, anywhere in the world, was outside its tables. The refusal was counted and shown nowhere.

Of the scenarios looked at, those with units of ToTPP's further types were hit: American War of Independence, Napoléon I, Spanish Civil War, Korean War Redux, Vietnam, Burma, Caesar's Gallic Wars, Kyokujitsu, Operation Sea Lion, El Aurens have more than 81 rows. What this file and the table said of them before ("plays to its end") was true and empty.

* The tables by type have 127 rows (`UNIT_TYPES`). Rows past the Rules' own are of a type nobody can build. *Ours*: how ToTPP itself walks its longer tables is not known here; they are walked as the original walks its 80.
* The original takes 99 and more for "no answer" of the chooser. ToTPP has types there; the chooser's own word for nothing is 999, so its answer is read before the wrapper.
* The checksum of a game has the further rows only where one is set. Four games of the Fall of Rome begun before replay to the same board. A saved game of `original-units-1` in one of these scenarios goes otherwise now, and is refused with the usual sentence.
* `HumanSession::unported_reads`, which `watch_scenario` and the survey print, counts these refusals from now on. 0 in every scenario tried since.

American War of Independence, seed 1, 90 rounds: 47 attacks and no city before, 567 attacks and 9 cities now.

Three tests of the vectors' code refused type 80 or 81 as past the table; the limit they hold is 127 now, and 81, 99 and 126 are tested as answers.

## Option 0x8000: Cradle of Blood and five others for the original's AI

The option is made for one design: the civs 1, 3, 6 and 7 have their friends and foes given. The policies that run the ported AI refuse it no longer. What it does, each part in shared code and only in a scenario that has the bit:

| Part | Where | Evidence |
| --- | --- | --- |
| Civ 6 means war with 3, with its ally 7, and with nobody else; civ 3 with 1 and 6 | `0x448977` | here |
| No tribute between 3 and 6, nor by 6 of an allied 7; a talk asked for between 1 and 3 or 3 and 6 is not remembered | `0x450972`, `0x450fa3` | here; the allied case is in no vector |
| 1 and 3 have no dealings up to turn 4; 6 and 7 look for no third from turn 2 | `0x527664`, `0x527ecb` | before, `civ-talks` |
| Civ 3's units in the strategy pass; civ 1's rest before turn 6 | `0x50853b`, `0x50fc6d` | before, `strategy-missions`, `unit-ai-prologue-f` |
| Turn 1 of the civ the scenario is about: aircraft first | `0x51b42e` | the kernel `units_loop` before, wired here |
| and they fly to (45, 53) if a unit stands there | `0x50e9f1` | the kernel before; **the civ was handed to it as -1**, now the scenario's. No vector shows it |
| Wonder 23 stays allowed where wonders are not | `0x49f2e9` | before |

*Native*, `tools/staged_talks_check.py`, evidence `staged-talks.json`, `staged-talks-vectors.txt`: 1,000 whole talks `0x450421`, of which 222 end otherwise without the option, and 304 times the weighing `0x44729b` for itself, half of them of allies. All replayed.

**Found by it:** the weighing left out five places for allies, in every game: an ally's missiles are not feared, its civ is 25 points calmer and never above 74, asks firmly only when it means war, and does not break its treaties. They are ported now, and **no game shows it yet**: talks of allies are not ported, so the engine holds none (`WorldState::open_window`), and nothing else weighs a person. The same holds for what the option says of an allied 7. A build that differs in these five places alone played eight games of 60 turns to the same byte.

**Saved games.** 24 games of `original-units-1` saved at `6089c79f`, before other changes of that AI's play, are all refused with the usual sentence ("This game was saved by a build of ToTEngine in which the original's AI (experimental) played differently …"); four of `builtin-1` load and end with the same board.

Played with seed 1 for 110 seconds, four at a time: Ancient Steel to turn 125, Cradle of Blood to 99 and 86, Dictator II to 63, Dictator V to 31, Fortress Europe to 29, SubWar to 279, nothing unported met.

**`builtin-1` in Cradle of Blood is slow, not endless.** The file has no limit of turns. Alone on a core a round takes 1.8 seconds, 1,400 orders of 1.3 ms. Of 40 samples 22 were in `WorldState::observe`, which computes every city's output again before each order. See below for what became of it.

Mutations: `staged-talks.json`, `crates/engine/src/native_ai/parley.rs`, `native_staged_talks`, 18 of 18; `staged-loop.json`, `crates/engine/src/native_ai.rs`, `the_loop_visits`, 5 of 5.

## Faster observations

`WorldState::observe` asked 72 of 100 instructions of a round of `builtin-1` in Cradle of Blood. Nothing is kept from one order to the next that an order could make wrong:

* The search for the shortest way (`0x48c9c5`, `connections.rs`) ran anew for each city's road to the capital and each trade route, for each observation: 71 of 100 instructions in the Mongols. It reads the terrain, the size and edge of the map, the closed kinds and the target, and nothing else; so its result is kept with a copy of just that, and taken only when all of it is equal. From a place on the water, and in worlds narrower than 96, the place itself matters to the search, and it runs for itself as before.
* The units are gone through once for the civ's cities instead of four times for each.
* Tiles in sight are marked, not sorted; the Rules' advances are read once instead of twice.

Eight rounds each, results equal but for the time: Cradle of Blood 11.8 to 7.2 seconds, Mongols 10.2 to 4.3, the Fall of Rome 4.1 to 1.9 (`builtin-1`). The original's AI, which looks at the world itself, gains little.

## Multiplayer Gold's last version, 0x2c

`row35-old-scenarios.md` refused it for want of files. 14 scenarios of the Scenario League have the number. It is 0x28 with a number behind each unit (4 bytes, and 2 more that are 0 in every file) and each city (4 bytes): the unit's or city's own, and **0 for one that is gone**. Measured, not read anywhere: each file then ends at its last byte, all 2,036 cities have their names in place, the units of number 0 are the ones off the map, and the units counted by type and civ are the file's own tables, without one difference in 14 files. We keep the number, so what is gone stays gone.

*Native*, `tools/old_save_check.py --folder`, evidence `old-saves-league.json`: civ2.bak's loader reads our conversion of 27 downloaded files (15 of 0x2c, 12 of 0x28) to the last byte, and its memory agrees with the old files in all 45 kinds of comparison. 14 cities stand on a tile that is another's in the author's own file; both are carried over, and the check names their number.

Refused: a saved game with events under way, as before, and a game of several people of number 0x2c, whose form nobody has seen here.

24 scenarios for the ages that Test of Time's own are thin in, each opened with both AIs:

| Age | Scenarios |
| --- | --- |
| Middle Ages | Hundred Years' War, The Age of Crusades, The Viking Age, Reconquista, War of the Roses, The Teutonic Knights |
| Renaissance and early modern | The Italian Wars, The Spanish Armada, The Thirty Years' War, The English Civil War, Sengoku Jidai, The Habsburg Bid for Mastery |
| Napoleonic | The Age of Napoleon, Bonaparte II, War of 1812 |
| Industrial | Blood and Iron, The Boer War, The Great Game |
| First World War | The First World War, World War One |
| Cold War | Iron Curtain, The Falklands War, Yom Kipur, Six Days and Six Hours |

Looked at in the client: Hundred Years' War, Italian Wars, Spanish Armada, Age of Crusades, Age of Napoleon, Iron Curtain. Repaired: a dull purple (135, 84, 135) stood behind the cities; 13 of the 23 `Cities` sheets have it where the installed ones have grey, and it is cleared the same way.

## DESTROYACIVILIZATION

Eight Test of Time scenarios of the Scenario League and three of the older ones (War of 1812, Falklands War, Yom Kipur) name it, and three of Multiplayer Gold's own (Ice Planet, Midgard, New World). The handler `0x4d1f1b` takes the civ named, or the trigger's (-3, -4), leaves one that is dead, and calls `0x4bc2d3(civ, 1, 1)`. Played now (`WorldState::wipe_out`), in new games: correction bit 512 (`CIVS_DESTROYED`), asked for only where the events have the action and read as the bit itself, so an older saved game goes on as it did.

*Native*, `tools/destroy_civ_check.py`, evidence `destroy-civ.json`, `destroy-civ-vectors.txt`: all 30 living civs of five installed worlds, each wiped out by the original. Cities, units, counts, routes, wonders (destroyed for good, -2), and four kinds of mark on every tile agree. Two oddities are kept as they are:

* After the first unit that does not stand alone, a tile's "unit here" mark is no longer cleared: the flag `-0x28` is never reset. Marks without a unit stay behind, which the original's path finders read.
* At the end the sweep over all city slots left enters the **fallen** civ around each as the one that has the land (`0x4bcc14`).

What follows is what follows any fall: a new tribe in the slot where there is room (`0x488499`, evidence of its own), or a person's defeat. *Not carried over:* the spaceship (`0x487c18`), and a mark on other civs' units that stood under a treaty with the fallen (`0x4bc4af..0x4bc53e`), which the engine does not have.

## What of the event files is really missing (2026-12-27)

The preflight, and with it the column "Missing" of [`scenarios-by-age.md`](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenarios-by-age.md), counted words as ours to do that are nothing to the original either, and read the events in the way of older games, which runs two events together at a lacking `@ENDIF`.

*Native* (`tools/event_misspelt_check.py`, evidence `event-misspelt.json`): the original's parser `0x4d3e44` takes a file with a misspelt or unknown word among the actions, and the event's record is the same, byte for byte, as without the word: 18 words as the scenarios have them, before and after another action (`MAKEAGRESSION`, `CREATEUINT`, `GIVETECHOLOGY`, `HASTRIGGERED`, `NO BROADCAST`, `CUSTONCE` …). An event with an unknown trigger (`NEGOCIATION`, `TURNTURN=11`, `TURN=20`) is there and never happens. A block without its `@ENDIF`, or with `@ENDI`, `ENDIF`, `@END`, ends at the next `@IF`, which new games do since correction 32. MOVEUNIT's rectangle must stand on the one line after `maprect`; four lines with a corner each (Burma Campaign) send nobody, and neither does a block that lacks the word MOVEUNIT (Operation Sea Lion, Total War).

So these scenarios play as in the original there. The preflight says so in lines of their own ("Words in the events that the original passes over too, misspelt mostly", "Events that never happen, in the original neither"), and reads the events as a new game does.

**Left of the 116, then, were two rules, and both are kept now** (*native*, `tools/event_rules_check.py`, evidence `event-rules.json`, `event-rules-vectors.txt`: 1,500 event files with CHECKFLAG through the parser and the evaluator `0x574c3e`, 400 delays; replayed by `native_event_rules_vectors`):

* **CHECKFLAG with `technology=`**: a named civ must know the advance too (`0x574d5b`); for Everybody and Somebody the word means nothing. Before, such an event never happened. Necrociv has 12, The Time Threat Paradox 6; of the installed games Midgard 16 and Fantasy 7.
* **DELAY with Randomize**: `rand() % delay`, drawn once when the file is read, so never the whole delay (Macro.txt says "between zero and the delay"). Before, the whole. Necrociv has 4, American Civil War 3, The Time Threat Paradox 1, Midgard 2, Fantasy 2. *Engine policy:* the original's generator stands wherever the program left it, so there is no draw to copy; ours comes from the game's seed and the event's number. The original takes the word only before the line `delay=`, where every one of these files has it; the engine does not see a difference.

Correction 1024 ("event rules") of new games whose events have one of the two; older games go on as they were.

**Not missing after all:** the two NEGOTIATION events with an action, in The Falklands War, forbid the talk, which is done, and their `MAKEAGGRESSION` on `anybody` begins no war in the original (same report). For ships only: ENDGAMEOVERRIDE (Necrociv, The Lost Colony), ALPHACENTAURIARRIVAL (Necrociv 32, The Lost Colony 17, El Aurens). For several maps: TRANSPORT, CHANGETERRAIN on other maps.

A difference left: with an empty line between `maprect` and its corners the original sends nobody; the engine looks past the line. No scenario of the 116 was seen to have it.

**Registry texts.** docs/evidence/README.md: "`event-misspelt.json` (`tools/event_misspelt_check.py`): what the original makes of words in an event file it does not know, of a block without `@ENDIF` and of MOVEUNIT's rectangle on several lines." CHANGELOG.md, Fixed: "The notes before a scenario no longer call misspelt event words missing features: the original passes over them too." Makefile, `py_compile`: `tools/event_misspelt_check.py`, `tools/event_rules_check.py`. docs/evidence/README.md also: "`event-rules.json`, `event-rules-vectors.txt` (`tools/event_rules_check.py`): CHECKFLAG with an advance, DELAY with Randomize", and at "**DELAY**" the sentence "The engine does not model this and uses the full delay; the preflight lists it. No installed scenario uses it." is to go: Midgard and Fantasy use it. docs/evidence/mutations/README.md: "`event-rules.json`, `crates/engine/src/events.rs`, test filter `events::tests`: 11". CHANGELOG.md, Fixed: "New games of scenarios keep two rules of the events that were left out: a flag asked together with an advance, and a delay of random length."
