# Scenarios whose files change

The audit of 2026-12-28, 155 start files: many authors exchange Rules or events during the game by a batch menu, or have sets of them for a side or a level; and the original draws the events of a new game by lot where a folder has several `EVENTS*.TXT` (*static*: `0x567d2b`, called by the parser `0x4d3e44`; lists the files, takes one by `rand() % n`).

**Step 0, the start box says so** (`crates/totui/src/resources/sets.rs`, client). Its first lines name what is not done yet, for a person's game and a watched one. A scenario is known by files in its folder; the table holds names and numbers of ours. A line about a side stands only while `Events.txt` is not that side's file. No rule, save or recording changes.

* During the game: Hannibal 5 parts, Dictator VII 11, Kyokujitsu 14, A House Divided 9, Fortress Europe 9, the Korean Wars 7, Germanicus 5, Battle of France 4, Napoleon I 4, Vietnam 4, Burma 2.
* For a side or a level: Ancient Steel, Total War, Iwo Jima, The Eurasian Wars, Bitterfrost V, Cradle of Blood, and the second start of Kyokujitsu.
* By lot: every folder with several such files, unless they are one for each civ.

## Texts for the shared registries

**CHANGELOG.md**, Added

> The start box says so when a scenario's author changes its rules or events during the game, or has others for your side, and ToTEngine does not do it yet.

**docs/evidence/mutations/README.md**

> `file-changes.json` (`crates/totui/src/resources/sets.rs`, test filter `sets::`, `-p totui --lib`): 5. All noticed.
