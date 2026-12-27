# Scenarios made for Test of Time, by age

The 60 scenarios of the Scenario League wiki's category "Civilization II: Test of Time", asked by `tools/scenario_survey.py` on 2026-12-27: seed 1, nobody in any seat, each game with 120 seconds, four games at a time on four cores. Engine: `8986a4a6` with the reader of commit `88bc4aa3`. The scenarios are their authors' and are not in this repository; the ages are the wiki's. No game was started in the original.

* **to its end**: to the deadline the file sets. **ended by its own event**: an `EndGame` of its events. **only turn N**: the time was up, which says how slow it is, not that it hangs. A limit of 0 is none.
* **Missing**: what the scenario asks for and does not get, from the preflight; what no scenario gets (sounds, films, notices) is left out. "events not closed" are blocks without their `@ENDIF`. The words behind it are the actions lost by that or not known here.
* The authors' own fixes from the wiki are applied, where they are files. Programs, batch files and DLLs were not run and not used. Kyokujitsu has its first phase's rules and events; its batch file changes them during the game.

| Scenario | Age | Version | Maps | Limit | original's AI | own bot | Missing |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| American War of Independence | Age of Discovery | 0x33 | 1 | 91 | to its end, turn 91, 6 s | to its end, turn 91, 23 s | Lua |
| Frederick the Great | Age of Discovery | 0x32 | 1 | 89 | to its end, turn 89, 119 s | to its end, turn 89, 95 s | MOVEUNIT |
| Napoléon I | Age of Discovery | 0x33 | 2 | 120 | it has 2 maps | only turn 76 in 120 s | the other maps, Lua |
| Ancient Steel | Ancient Ages | 0x32 | 1 | 0 | it has the option for civilizations that wait (0x8000) | only turn 86 in 120 s |  |
| Battle of Alesia 52 BC | Ancient Ages | only on the forum, behind its bot check |  |  |  |  |  |
| Caesar's Gallic Wars | Ancient Ages | 0x33 | 1 | 106 | only turn 83 in 120 s | only turn 94 in 120 s | Lua |
| Cradle of Blood (COMPLETE) | Ancient Ages | 0x32 | 1 | 0 | it has the option for civilizations that wait (0x8000) | only turn 46 in 120 s |  |
| Cradle of Blood (HEARTLAND) | Ancient Ages | 0x32 | 1 | 0 | it has the option for civilizations that wait (0x8000) | only turn 51 in 120 s |  |
| Germanicus on the Rhine | Ancient Ages | 0x32 | 1 | 53 | to its end, turn 53, 9 s | to its end, turn 53, 55 s | NEGOTIATION, events not closed |
| Roman Civil Wars | Ancient Ages | 0x32 | 1 | 164 | to its end, turn 164, 54 s | only turn 148 in 120 s | BROADCAST |
| Congo! | Atomic | no file; the page of Great War of Africa has it |  |  |  |  |  |
| Great War of Africa (congo[C]) | Atomic | 0x32 | 1 | 60 | to its end, turn 60, 15 s | to its end, turn 60, 43 s | MOVEUNIT |
| Great War of Africa (congo[R]) | Atomic | 0x32 | 1 | 60 | to its end, turn 60, 12 s | to its end, turn 60, 38 s | MOVEUNIT |
| The Korean War (Alpha) | Atomic | 0x33 | 1 | 38 | to its end, turn 38, 16 s | to its end, turn 38, 24 s | MOVEUNIT, DESTROYACIVILIZATION |
| The Korean War Redux | Atomic | 0x33 | 1 | 38 | only turn 37 in 120 s | to its end, turn 38, 53 s | all events (unreadable) |
| The Korean War ToTPP | Atomic | the page has no file |  |  |  |  |  |
| The Yugoslav Wars v2.0 | Atomic | 0x32 | 1 | 126 | to its end, turn 126, 51 s | only turn 89 in 120 s | NEGOCIATION |
| Vietnam 1965- 1975 | Atomic | 0x33 | 3 | 123 | it has 3 maps | only turn 114 in 120 s | the other maps, MOVEUNIT |
| American Kingdoms | Fictional | only fixes on the wiki, the scenario is on the forum |  |  |  |  |  |
| Battle of Zarklaw | Fictional | only fixes on the wiki, the scenario is on the forum |  |  |  |  |  |
| Battle of Zarklaw II | Fictional | only on the forum, behind its bot check |  |  |  |  |  |
| Bitterfrost II | Fictional | 0x32 | 1 | 600 | only turn 218 in 120 s | only turn 150 in 120 s | DESTROYACIVILIZATION |
| Bitterfrost III - Darkest Aeon | Fictional | 0x32 | 1 | 500 | only turn 246 in 120 s | only turn 233 in 120 s |  |
| Bitterfrost IV - Age Of The Warrior | Fictional | 0x32 | 1 | 250 | only turn 172 in 120 s | only turn 80 in 120 s |  |
| Bitterfrost V - Thunder on the Tundra | Fictional | 0x32 | 1 | 360 | only turn 199 in 120 s | only turn 123 in 120 s |  |
| Dalek Tyranny | Fictional | only on the forum, behind its bot check |  |  |  |  |  |
| Escape from Sol v1.2 | Fictional | No civilization has units or cities in this file |  |  |  |  |  |
| Extermination | Fictional | 0x32 | 1 | 50 | to its end, turn 50, 5 s | to its end, turn 50, 7 s | NEGOTIATION, RECEIVEDTECHNOLOGY, DESTROYACIVILIZATION, events not closed |
| Lost Legions v1.1 | Fictional | 0x32 | 1 | 0 | only turn 207 in 120 s | only turn 329 in 120 s | MOVEUNIT, DESTROYACIVILIZATION |
| Necrociv - The Rise of the Necromancer | Fictional | 0x32 | 2 | 300 | it has 2 maps | to its end, turn 300, 38 s | the other maps, ALPHACENTAURIARRIVAL, RECEIVEDTECHNOLOGY, CHECKFLAG, CITYPRODUCTION, ENDGAMEOVERRIDE, TRANSPORT, events not closed |
| SubWar | Fictional | 0x32 | 1 | 0 | it has the option for civilizations that wait (0x8000) | only turn 172 in 120 s |  |
| The Horror of Dracula | Fictional | 0x31 | 4 | 0 | it has 4 maps | no limit, stopped at turn 406, 71 s | the other maps, DESTROYACIVILIZATION |
| The Lost Colony | Fictional | 0x32 | 4 | 3000 | it has 4 maps | research scoring requires 1..100 advances | the other maps, ALPHACENTAURIARRIVAL, ENDGAMEOVERRIDE, TRANSPORT |
| The Time Threat Paradox (Time) | Fictional | 0x31 | 4 | 450 | it has 4 maps | only turn 140 in 120 s | the other maps, TRANSPORT |
| The Time Threat Paradox (Time2) | Fictional | 0x31 | 4 | 450 | it has 4 maps | only turn 50 in 120 s | the other maps, TRANSPORT |
| War of the Ring v1.11 | Fictional | only on the forum, behind its bot check |  |  |  |  |  |
| Xarthage | Fictional | 0x32 | 1 | 0 | only turn 75 in 120 s | only turn 72 in 120 s |  |
| A House Divided 1861 -1865 | Industrial | 0x32 | 1 | 51 | ended by its own event, turn 44, 20 s | ended by its own event, turn 44, 25 s | MOVEUNIT |
| African Colonies | Industrial | only on the forum, behind its bot check |  |  |  |  |  |
| American Civil War | Industrial | 0x32 | 1 | 60 | to its end, turn 60, 63 s | to its end, turn 60, 96 s | MAKEAGRESSION, MOVEUNIT |
| El Aurens v2 | Industrial | 0x32 | 4 | 237 | it has 4 maps | to its end, turn 237, 35 s | the other maps, ALPHACENTAURIARRIVAL, events not closed, DESTROYACIVILIZATION, MOVEUNIT |
| Red October - The Russian Civil War | Industrial | 0x32 | 1 | 48 | to its end, turn 48, 13 s | to its end, turn 48, 26 s | MOVEUNIT, RECEIVEDTECHNOLOGY, RANDOMTURN, ARMOURED, TRAIN, events not closed |
| The River War v4.0 | Industrial | 0x32 | 1 | 60 | to its end, turn 60, 14 s | to its end, turn 60, 33 s | MOVEUNIT, DESTROYACIVILIZATION |
| Warlords of China | Industrial | 0x32 | 1 | 126 | to its end, turn 126, 17 s | to its end, turn 126, 24 s |  |
| Mongols ToT v3.1a | Middle Ages | 0x32 | 1 | 159 | to its end, turn 159, 75 s | only turn 76 in 120 s |  |
| Battle World War II | World War II | 0x32 | 2 | 120 | it has 2 maps | only turn 72 in 120 s | the other maps |
| Battle of France 1944 | World War II | 0x32 | 1 | 47 | to its end, turn 47, 29 s | to its end, turn 47, 99 s | MOVEUNIT |
| Battle of Italy 1943 - 1945 | World War II | only on the forum, behind its bot check |  |  |  |  |  |
| Battle of Iwo Jima 1945 | World War II | 0x32 | 3 | 27 | it has 3 maps | to its end, turn 27, 2 s | the other maps, RANDOM |
| Burma Campaign | World War II | 0x33 | 1 | 68 | crash: index out of bounds: the len is 80 but the index is 82 crates/engine/src/strategy_missions.rs:610:25: | to its end, turn 68, 39 s | MOVEUNIT, @ENDIFY, CITYTAKEN, DELAY, UNITKILLED, RANDOMTURN, events not closed |
| Dictator II - Final Battle v2.1 | World War II | 0x32 | 1 | 120 | it has the option for civilizations that wait (0x8000) | only turn 46 in 120 s | MOVEUNIT, events not closed |
| Dictator V | World War II | 0x32 | 1 | 72 | it has the option for civilizations that wait (0x8000) | only turn 48 in 120 s | FLAG, NEGOTIATION, events not closed |
| Dictator VI - Nations of Steel | World War II | 0x32 | 1 | 68 | only turn 17 in 120 s | only turn 29 in 120 s | NEGOTIATION, events not closed |
| Dictator VII v2 | World War II | 0x32 | 1 | 67 | only turn 41 in 120 s | only turn 22 in 120 s | events not closed, NEGOTIATION |
| Fortress Europe | World War II | 0x32 | 1 | 85 | it has the option for civilizations that wait (0x8000) | only turn 38 in 120 s | MOVEUNIT, CITYTAKEN, events not closed |
| Kyokujitsu beta (kbrink) | World War II | 0x32 | 4 | 97 | it has 4 maps | to its end, turn 97, 23 s | the other maps, MAKEAGRESSION, DESTROYACIVILIZATION |
| Kyokujitsu beta (kjitsu) | World War II | 0x32 | 4 | 97 | the chosen civilization has no units or cities in this scenario | the chosen civilization has no units or cities in this scenario | the other maps, MAKEAGRESSION, DESTROYACIVILIZATION |
| Operation Market Garden | World War II | 0x32 | 1 | 50 | to its end, turn 50, 10 s | to its end, turn 50, 12 s | CHECKFLAG, MOVEUNIT, CITYTAKEN, events not closed |
| Operation Sea Lion | World War II | 0x33 | 1 | 68 | ended by its own event, turn 10, 53 s | only turn 9 in 120 s | MOVEUNIT |
| The Eurasian Wars | World War II | 0x32 | 1 | 60 | only turn 57 in 120 s | only turn 48 in 120 s |  |
| The Spanish Civil War ToTPP | World War II | 0x33 | 1 | 42 | crash: index out of bounds: the len is 80 but the index is 114 crates/engine/src/strategy_missions.rs:610:25: | only turn 41 in 120 s | MOVEUNIT, CUSTONCE |
| Total War 1941 - 1945 (TotalWar) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 85 s | to its end, turn 47, 112 s | MOVEUNIT |
| Total War 1941 - 1945 (TotalWar_BR) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 110 s | to its end, turn 47, 80 s | MOVEUNIT |
| Total War 1941 - 1945 (TotalWar_US) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 91 s | to its end, turn 47, 109 s | MOVEUNIT |
| A Divided Nation - US Civil War |  | the page has no file (its text is another scenario's) |  |  |  |  |  |
| The Age of Reformation |  | only on the forum, behind its bot check |  |  |  |  |  |

## What it says

* **48 of the 60 can be had** from the wiki, as 54 files. Seven lie on the forum behind its bot check, of two more the wiki has only the fixes, two pages have no file, and "Congo!" is the same as "Great War of Africa".
* **53 of the 54 files open.** Escape from Sol does not: no civilization that is alive has a city or a unit in it for the engine.
* **To their end in the time given:** 18 scenarios with the original's AI, 21 with ToTEngine's own bot, 14 with both. Another 11 and 25 were still running.

### What stops the original's AI, by the scenarios it would free

| Stopper | Scenarios |
| --- | --- |
| More than one map | 10: Battle World War II, Napoléon I, Necrociv, Iwo Jima, Vietnam, El Aurens, Kyokujitsu, Dracula, Lost Colony, Time Threat Paradox |
| Option 0x8000 | 6: Ancient Steel, Cradle of Blood, Dictator II, Dictator V, Fortress Europe, SubWar |
| A unit type past the 80th (ToTPP) | 2: Burma Campaign, Spanish Civil War |

### What they miss while they play

`MOVEUNIT`, the event that sends a computer's units somewhere, is asked for by 18 scenarios, more than anything else that is missing, among them most of the industrial age and the World Wars. Lua carries the design of American War of Independence, Napoléon I and Caesar's Gallic Wars: without it they open and play, but not as their authors meant.

### What stands on the other maps

Living cities and units in the file, for the ten scenarios with several maps. Only the first map is played here, by either bot. Wars that go over several maps need more than the AI: the maps are not joined in the engine.

| Scenario | First map: cities, units | The others |
| --- | --- | --- |
| Battle World War II | 210, 1,644 | the second is empty |
| The Lost Colony | 29, 79 | the three others are empty |
| Napoléon I | 198, 521 | 14 cities without a unit, named after states: its script keeps them |
| Battle of Iwo Jima | 1, 283 | 6 cities with 14 units; the third is empty |
| The Horror of Dracula | 10, 40 | 16 units on three maps, no city |
| Necrociv | 33, 124 | one city with 20 units |
| Vietnam | 83, 262 | 39 cities without a unit, and 2 with one unit |
| The Time Threat Paradox (two files) | 39, 182 and 38, 79 | 18 cities with 76 units, and 23 with 63, on three maps: whole civs of other times |
| Kyokujitsu (two files) | 97, 454 and 97, 127 | 158 cities with 1,105 units, and 158 with 464, on three maps: most of the war |
| El Aurens | 113, 1,174 | 142 cities with 426 units on three maps |

The data behind both tables, with each scenario's page and downloads: [`scenarios-by-age.tsv`](scenarios-by-age.tsv).
