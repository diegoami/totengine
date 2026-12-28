# Scenarios whose files change

The audit of 2026-12-28, 155 start files: many authors exchange Rules or events during the game by a batch menu, or have sets of them for a side or a level; and the original draws the events of a new game by lot where a folder has several `EVENTS*.TXT` (*static*: `0x567d2b`, called by the parser `0x4d3e44`; lists the files, takes one by `rand() % n`).

**Step 0, the start box says so** (`crates/totui/src/resources/sets.rs`, client). Its first lines name what is not done yet, for a person's game and a watched one. A scenario is known by files in its folder; the table holds names and numbers of ours. No rule, save or recording changes.

* During the game: Hannibal 5 parts, Dictator VII 11, Kyokujitsu 14, A House Divided 9, Fortress Europe 9, the Korean Wars 7, Germanicus 5, Battle of France 4, Napoleon I 4, Vietnam 4, Burma 2.
* By lot: every folder with several such files, unless they are one for each civ.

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

## Texts for the shared registries

**CHANGELOG.md**, Added

> The start box says so when a scenario's author changes its rules or events during the game, or the original draws them by lot, and ToTEngine does not do it yet.
>
> Scenarios whose author made events or rules for each side, level or start have the right ones without a batch file: Ancient Steel, Total War, Iwo Jima, The Eurasian Wars, Bitterfrost V, Cradle of Blood, Kyokujitsu's second start, and Hannibal's Advanced version.

**docs/evidence/mutations/README.md**

> `file-changes.json` (`crates/totui/src/resources/sets.rs`, test filter `sets`, `-p totui --lib`, with `CIVTOT_HOME` holding the League's scenarios): 10. All noticed.
