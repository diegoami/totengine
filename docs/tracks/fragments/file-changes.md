# Scenarios whose files change

The audit of 2026-12-28, 155 start files: many authors exchange Rules or events during the game by a batch menu, or have sets of them for a side or a level; and the original draws the events of a new game by lot where a folder has several `EVENTS*.TXT` (*static*: `0x567d2b`, called by the parser `0x4d3e44`; lists the files, takes one by `rand() % n`).

**Step 0, the start box says so** (`crates/totui/src/resources/sets.rs`, client). Its first lines name what is not done yet, for a person's game and a watched one. A scenario is known by files in its folder; the table holds names and numbers of ours. No rule, save or recording changes.

* During the game: all done since, steps 2, 3, 7 and 8, and Napoleon by its scripts.
* By lot: done since, step 5.

**Step 1, the files for a side, a level or a start** (same file, `AuthorSet`). What the author's program copies before the game is taken by itself, for a person's game and a watched one:

| Scenario | Chosen by | Files |
| --- | --- | --- |
| Hannibal | level: Base, Advanced | events and Rules |
| Ancient Steel | civ and level: King, Imperator, Despot | events; it had none before |
| The Eurasian Wars | civ, six of seven | events and Rules |
| Bitterfrost V | civ, six of seven | events |
| Total War | start file, British or American | events and Rules |
| Iwo Jima | start files 2 and 3 | events |
| Cradle of Blood | start file COMPLETE | events |
| Kyokujitsu | start file kbrink, the 14th part | events and Rules |

* A set counts only when all its files are there, and not when it stands in its place already. A civ without one has the folder's own files.
* The files join the resource identity by their own names. A saved game says by its resource line which set it was begun with, so nothing is added to its format; one begun before goes on with the folder's files. `Events-X.txt` of the older editions' scenarios (row 35) is the same thing now.
* Not done: Bitterfrost V's picture of the people for four sides; Ancient Steel's events for several players; a level for `--watch` and for the tools, which take the first.

**Step 2, Hannibal's five parts** (correction 8388608, `engine::file_sets::FILES_CHANGE`; new games only). The author's message comes with the fall of Placentia, Hadria, Croton and Lilybaeum. The change follows that event: at once in the turn of the player who would do it, else when that player's next turn has begun, after the events of the round's start. The player is the person; in a watched game the civ the file names; when that one is dead, whoever comes next.

* **What the original keeps** (*native*, `tools/file_change_check.py`, evidence `file-change.json`, 600 contexts, vectors replayed by `native_change_of_files`): a save without its event block makes the load read the folder's file (`0x461d71`, `0x4638e8`), and SCENARIOLOADED is asked (`0x463fa7`). Events that have happened, flags and waiting delays stand in the old event records and are gone. That the authors' program (`delevent`) takes out the block is read from its own words and the menus; it was not run.
* **Nothing is added to a saved game.** It plays the inputs again, and the change follows from them. The resource identity has a line `parts N MARK` over all files; a game that has not asked for the correction is opened without it.
* **The table** is ours (`sets.rs`, `EXCHANGED`): the file names, their marks and the number of the event that ends each. With a file of another mark the scenario plays as before, and the start box says that only its first part is played.
* A line of ours stands in the list of events: "Part 2 of 5 of the scenario begins. Its files have been changed for you." The author's request to save and run the batch file is still shown, for it is their text.
* **In play:** with the original's AI in every seat, seeds 1, 7, 13 and 19 of those looked at went on to part 2, on turns 132, 116, 77 and 195. From part 2 on the author ends the game when the unit Hannibal is killed.

* **A city taken too early.** Croton or Lilybaeum may fall before their parts; then these cannot end any more, in the original neither. The author's ReadMe: "You have to go this certain path, or you can't win." So the parts go strictly by the events, and a line in the list tells it when a part begins whose city is taken already. The start box says to keep to the order.

**Step 3, the Rules change** (same correction). Eight scenarios more, `sets.rs`, `EXCHANGED`:

| Scenario | Sets | Changes |
| --- | --- | --- |
| Dictator VII | 11, with events | turns 7, 11, 19, 23, 31, 35, 43, 47, 55, 59 |
| A House Divided | summer, winter | turns 8, 13, 20, 25, 32, 37, 44, 49 |
| Battle of France | 4 | turns 14, 25, 41 |
| Burma | dry season, monsoon | two flags |
| Fortress Europe | winter, summer | turns 9, 19, 25, 33, 57, 73, 81 |
| Germanicus | summer, winter, summer | turns 5, 13, 29, 37 |
| Korean War Redux | summer, winter | turns 7, 10, 19, 22, 31, 34 |
| Vietnam | 4 | three advances of South Vietnam's, and turn 85 |

* Where only the Rules change, the saved game keeps its events in the original, and so they go on here. SCENARIOLOADED is asked at each change, as at a load; in these scenarios that plays a sound at most.
* Only cells that differ between the two sets are written, so that what a script has written elsewhere stays. The file's own lines stay as they are, by which a saved game knows its Rules. Both sets are brought into the game's own shape first: the grounds of other maps, sixteen grounds, the cut table of units.
* What a unit has spent of its movement stays spent, as the original's saved games have it (*static*, unit byte 10; the engine counts what is left).
* A new game asks from the start for the corrections that any of its sets needs: some have other road steps in winter alone.
* **Followed as the files have it:** Fortress Europe tells of November 1943 on turn 19, an evident slip for 49. Vietnam's Easter Offensive on turn 85 has other Rules if anybody has gone into Cambodia (events 285 and 365); an invasion of the North alone counts as none, as its menu has no choice for it.

**Step 4, names and pictures** (client). `HumanSession::way` says which part is in force and which of the author's messages have led on; `sets.rs`, `PICTURES`, has what the author's menu puts in place with each choice: the ground, the units, in two scenarios the cities. They go by the messages and not by the parts alone: Germanicus has five sheets of units for three sets of Rules, Fortress Europe one for each half-year. `Client::sync_files` takes them with the names of the part's Rules when the way has grown. They are for the eye: no part of the identity, nothing in a saved game, so that the table may grow. A watched game that is begun again has the first ones. A picture that is missing leaves the old ones, with a line in the messages.

**Step 5, the events by lot** (client; no correction needed). `0x567d2b` lists `EVENTS*.TXT` beside the start file and takes one by `rand() % n` (*static*). That the original does so in play is seen in a file of the Burma Campaign's author, `Report.txt`: eight lines of the form `Chose "Events4.txt" as events file`.

* Two scenarios have such a lot: Operation Market Garden (9 files) and the Burma Campaign (5). In Burma each file has the dry season and the monsoon by events of other numbers.
* `Resources::draw_events` draws by the game's seed, mixed, and not by the game's dice, so that a game that has drawn `Events.txt` goes as before. The file joins the resource identity by its own name, like an author's set; so a saved game knows it, nothing is added to its format, and one begun before goes on with `Events.txt`. The bit 16777216 that was set aside is not used.
* Not drawn: files for a side, level or part, which the author's program chooses; and scenarios of the older editions, which have no such lot (*static*: the text `EVENTS*.TXT` is not in Multiplayer Gold's program).
* A recorded game (`--replay`) does not draw either, for its file does not say which events it was played with; those recorded so far had `Events.txt`. The tools `arena`, `watch_scenario` and their like draw as the clients do, by their seed.

**1967 (Six Days and Six Hours)** goes on by itself too, with step 2 and 3: its four batch files name events 1 to 4 and Rules 1, 2, 3, 3; the messages come on turns 4, 39 and 47. As a scenario of an older edition its later Rules are completed from Test of Time's own, as the first ones are.

**Step 6, the start by lot** (client; no correction). Test of Time, and Multiplayer Gold too, take the `.scn` or one of the `*.ALT` in its folder, each as likely (*static*, `0x463cdf..0x463e5a`: `rand() * (n + 1) >> 15`).

* Germanicus has 5 starts, all different; Operation Market Garden 9, of three kinds; Burma 5 copies of one; and of MicroProse's own Verne 6 and Samurai 2.
* `sets::draw_start` draws by the game's seed, mixed otherwise than for the events. The game is one of the file drawn: a saved game holds the path and the bytes of its start as ever, so nothing is added. A copy of the scenario's own file counts as that file. The tables of parts, sets and pictures know an `.alt` by the name of its `.scn`.
* The start box says that there is a lot, and lets the person choose a file of the start or of the events instead, one click each. A line in the messages names what was drawn or chosen.
* Recorded games, `arena` and the other tools begin from the `.scn`.
* The boxes that some authors wrote for each start (`Germanicus3.txt`) are not shown.

**Step 7, the Korean War Alpha** (same correction). No event of its says when to change, but its `Readme.txt` does: "In each June turn of each game year (including the starting turn) ... select the Summer option for that year ... For each December turn of each year ... select the Winter option". It begins in June 1950, and a turn is a month. So a new game has the summer's Rules from the start, where `Rules.txt` in the folder is an older version of them, winter comes on turns 7, 19 and 31 and summer on 13, 25 and 37 (`Part::turns`). What an event says goes before a turn. In winter the ground costs up to twice as much.

**Step 8, Kyokujitsu** (same correction). A straight chain of fourteen parts, each with events, Rules and units, and by season cities and the ground of three maps. The first five end by one of up to three messages, for how well it went, all leading on; a lost part is ended by the file's own ENDGAME. Parts 6 to 13 end on turns 25, 29 ... 53.

* It is played on all four maps from the start, as the clients offer for such files; the army and the navy of Japan have no city on the first one. Its author means two persons at one computer; here one plays, and an AI has the other.
* The folder has no `Units.bmp`, `Cities.bmp`, `Terrain1`, `3`, `5` and `7`: its author has the player put the first part's there. So the pictures of a first part are taken too, if the folder has none; before, the ordinary game's were shown. `kbrink.scn`, the start of the last part, has its own as well.
* A watched game loses on turn 5, since no AI takes Shanghai in time. With the flag held up that its fall raises, a game with the original's AI in every seat went through all parts, each on its turn: 5, 9, 13 ... 53. A round with the original's AI takes 1 second at the start and 2.4 at the end, with 2,040 units, `builtin-1` 1.3 and `builtin-2` 4.2 (release build, as the clients play).
* The start box says that a missed aim ends the game and that Shanghai has to be taken before turn 5: the author's texts say that it must fall, but not by when.
* Its house rules (no wars of one's own, no planes over "the Void") are the player's to keep.

## Texts for the shared registries

**CHANGELOG.md**, Added

> The start box says so when a scenario's author changes its rules or events during the game and ToTEngine does not do it yet. The events of Operation Market Garden and the Burma Campaign are drawn by lot for each new game, as in the original, and so is the start of the scenarios that have several, like Germanicus, Verne and Samurai.
>
> Scenarios whose author made events or rules for each side, level or start have the right ones without a batch file: Ancient Steel, Total War, Iwo Jima, The Eurasian Wars, Bitterfrost V, Cradle of Blood, Kyokujitsu's second start, and Hannibal's Advanced version.

> In a new game of Hannibal the five parts follow each other by themselves, and in Dictator VII, A House Divided, the Battle of France, Burma, Fortress Europe, Germanicus, the Korean War Redux and Vietnam the rules change with the seasons and the war, and Kyokujitsu goes through its fourteen parts; no batch file is needed. The names and pictures follow.

**AGENTS.md**, bits of `corrections`: 8388608 is `file_sets::FILES_CHANGE`.

**docs/evidence/README.md**

> [`file-change.json`](file-change.json) (`tools/file_change_check.py`): what the original keeps when a saved game is loaded with another events file. [Fragment](../tracks/fragments/file-changes.md).

**docs/evidence/mutations/README.md**

> `file-parts.json` (`crates/engine/src/file_sets.rs`, test filter `file_sets`): 9; `file-rules.json` (same file and filter): 8; `file-pictures.json` (`crates/totui/src/client/maps.rs`, filter `pictures`, `-p totui --lib`, with the scenarios installed): 4; `file-pictures-table.json` (`crates/totui/src/resources/sets.rs`, the same): 3; `events-by-lot.json` (the same file, filter `resources::sets`): 6; `starts-by-lot.json` (the same file, filter `installed_starts`): 3; `kyokujitsu.json` (the same file, filter `installed_kyokujitsu`): 2; `kyokujitsu-pictures.json` (`crates/totui/src/client/maps.rs`, the same): 1; `file-parts-events.json` (`crates/engine/src/events.rs`, same filter): 4. All noticed.

> `file-changes.json` (`crates/totui/src/resources/sets.rs`, test filter `sets`, `-p totui --lib`, with `CIVTOT_HOME` holding the League's scenarios): 10. All noticed.
