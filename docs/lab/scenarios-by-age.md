# Scenarios for Test of Time, by age

What ToTEngine makes of 129 scenario files, asked by `tools/scenario_survey.py` on 2026-12-27: seed 1, nobody in any seat, each game with 120 seconds, four games at a time on four cores with other work beside them. A second run of the same day, with whole talks, terrain a scenario bars, and who has noticed a unit: the original's AI on `dde5d9e7` (American Civil War on `9b3c6aa0`), our own bot on `bfdb1cfa`; between them lie only the two event rules, which no other scenario here has that this AI plays. The scenarios are their authors'; here are names and numbers only. As data, with civs, units, wiki pages and downloads: [scenarios-by-age.tsv](scenarios-by-age.tsv), and for the older ones [older-scenarios.tsv](older-scenarios.tsv).

| | Files | Open | the original's AI plays | our own bot plays | to an end in 120 s, by both |
| --- | ---: | ---: | ---: | ---: | ---: |
| Made for Test of Time (Scenario League, all 60 of its category) | 66 | 53 | 44 | 53 | 33 |
| Made for Fantastic Worlds or Multiplayer Gold (Scenario League, 24 chosen) | 24 | 24 | 24 | 24 | 17 |
| Installed with Multiplayer Gold | 39 | 39 | 39 | 39 | 36 |

In 223 games there was no crash and no hang, and nothing the port of the original's AI lacks: `unported_reads`, with the choices of cities it had to refuse, is 0 in every one. Before the repairs of the same day no computer city built anything in the scenarios with more than 80 unit types, nor where a space race had begun; what an earlier edition of this page said of those ("to its end") was true and empty.

Of the 60 scenarios made for Test of Time 48 can be had from the wiki, as 54 files. Seven lie on the forum behind its bot check, of two more the wiki has only the fixes, two pages have no file, and "Congo!" is the same as "Great War of Africa". One file, Escape from Sol, does not open: no civilization that is alive has a city or a unit in it for the engine.

The nine that the original's AI does not play have units on other maps, and that AI moves on one map here. Our own bot plays the first map of them.

## For every age, with both AIs

| Age | Made for Test of Time | Older, converted |
| --- | --- | --- |
| Ancient Ages | Ancient Steel, Caesar's Gallic Wars, Cradle of Blood, Germanicus on the Rhine, Roman Civil Wars | - |
| Middle Ages | Mongols ToT v3.1a | Hundred Years' War, Reconquista, The Age of Crusades, The Teutonic Knights, The Viking Age, War of the Roses |
| Age of Discovery | American War of Independence, Frederick the Great | Sengoku Jidai v2.0, The English Civil War v2.3, The Habsburg Bid for Mastery v2.0, The Italian Wars, The Spanish Armada v1.4, The Thirty Years' War v2.3 |
| Napoleonic | Napoléon I | Bonaparte II, The Age of Napoleon v1.2, War of 1812 v1.2 |
| Industrial | A House Divided 1861 -1865, American Civil War, The River War v4.0, Warlords of China | Blood and Iron v2.01, The Boer War v1.4, The Great Game - Russia and England in Central Asia v2 |
| First World War | Red October - The Russian Civil War | The First World War v2.0, World War One v2.0 |
| World War II | Battle World War II, Battle of France 1944, Burma Campaign, Dictator II - Final Battle v2.1, Dictator V, Dictator VI - Nations of Steel, Dictator VII v2, Fortress Europe, Operation Market Garden, Operation Sea Lion, The Eurasian Wars, The Spanish Civil War ToTPP, Total War 1941 - 1945 | - |
| Atomic | Great War of Africa, The Korean War, The Korean War Redux, The Yugoslav Wars v2.0 | Iron Curtain v1.2, Six Days and Six Hours, The Falklands War v2.1, Yom Kipur -Day of Treason v2.0 + Mod |
| Fictional | Bitterfrost II, Bitterfrost III - Darkest Aeon, Bitterfrost IV - Age Of The Warrior, Bitterfrost V - Thunder on the Tundra, Extermination, Lost Legions v1.1, SubWar, The Lost Colony, Xarthage | - |

"Age of Discovery" is the wiki's name for all from the Renaissance to the 18th century.

## How to read the tables

* **to its end**: to the deadline the file sets. **ended by its own event**: an `EndGame` of its events. **no limit, stopped**: the file sets no last turn. **only turn N**: the time was up, which says how slow it is, not that it hangs. A limit of 0 is none.
* **Missing**: what the scenario asks for and does not get, from the preflight; what no scenario gets (sounds, films, notices) is left out. Words the original does not know either (misspelt ones mostly) are no longer counted: it passes over them too, and a block without its `@ENDIF` ends there as here ([what was checked](../tracks/fragments/row35-totpp-scenarios.md#what-of-the-event-files-is-really-missing-2026-12-27)). `NEGOTIATION` of The Falklands War is an action that does nothing in the original.
* **Unported** would be the count for the original's AI and our bot, were it not 0 everywhere.
* The authors' own fixes from the wiki are applied, where they are files. Programs, batch files and DLLs were not run and not used. Kyokujitsu has its first phase's rules and events; its batch file changes them during the game. Older scenarios are converted by ToTEngine and played by Test of Time's rules.

## What stands on the other maps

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

## Made for Test of Time

| Scenario | Age | Version | Maps | Limit | original's AI | own bot | Missing | Unported |
| --- | --- | --- | ---: | ---: | --- | --- | --- | --- |
| American War of Independence | Age of Discovery | 0x33 | 1 | 91 | to its end, turn 91, 11 s | to its end, turn 91, 8 s | Lua |  |
| Frederick the Great | Age of Discovery | 0x32 | 1 | 89 | only turn 80 in 120 s | to its end, turn 89, 84 s |  |  |
| Napoléon I | Age of Discovery | 0x33 | 2 | 120 | to its end, turn 120, 42 s | to its end, turn 120, 52 s | the other maps, Lua |  |
| Ancient Steel | Ancient Ages | 0x32 | 1 | 0 | only turn 142 in 120 s | only turn 184 in 120 s |  |  |
| Battle of Alesia 52 BC | Ancient Ages | only on the forum, behind its bot check |  |  |  |  |  |  |
| Caesar's Gallic Wars | Ancient Ages | 0x33 | 1 | 106 | to its end, turn 106, 105 s | to its end, turn 106, 32 s | Lua |  |
| Cradle of Blood (COMPLETE) | Ancient Ages | 0x32 | 1 | 0 | only turn 136 in 120 s | only turn 221 in 120 s |  |  |
| Cradle of Blood (HEARTLAND) | Ancient Ages | 0x32 | 1 | 0 | only turn 163 in 120 s | only turn 236 in 120 s |  |  |
| Germanicus on the Rhine | Ancient Ages | 0x32 | 1 | 53 | to its end, turn 53, 14 s | to its end, turn 53, 9 s |  |  |
| Roman Civil Wars | Ancient Ages | 0x32 | 1 | 164 | to its end, turn 164, 41 s | to its end, turn 164, 38 s |  |  |
| Congo! | Atomic | no file; the page of Great War of Africa has it |  |  |  |  |  |  |
| Great War of Africa (congo[C]) | Atomic | 0x32 | 1 | 60 | to its end, turn 60, 11 s | to its end, turn 60, 13 s |  |  |
| Great War of Africa (congo[R]) | Atomic | 0x32 | 1 | 60 | to its end, turn 60, 12 s | to its end, turn 60, 12 s |  |  |
| The Korean War (Alpha) | Atomic | 0x33 | 1 | 38 | to its end, turn 38, 16 s | to its end, turn 38, 8 s |  |  |
| The Korean War Redux | Atomic | 0x33 | 1 | 38 | ended by its own event, turn 6, 3 s | to its end, turn 38, 13 s |  |  |
| The Korean War ToTPP | Atomic | the page has no file |  |  |  |  |  |  |
| The Yugoslav Wars v2.0 | Atomic | 0x32 | 1 | 126 | to its end, turn 126, 20 s | to its end, turn 126, 29 s |  |  |
| Vietnam 1965- 1975 | Atomic | 0x33 | 3 | 123 | it has 3 maps | to its end, turn 123, 52 s | the other maps, CHANGETERRAIN on other maps |  |
| American Kingdoms | Fictional | only fixes on the wiki, the scenario is on the forum |  |  |  |  |  |  |
| Battle of Zarklaw | Fictional | only fixes on the wiki, the scenario is on the forum |  |  |  |  |  |  |
| Battle of Zarklaw II | Fictional | only on the forum, behind its bot check |  |  |  |  |  |  |
| Bitterfrost II | Fictional | 0x32 | 1 | 600 | only turn 209 in 120 s | only turn 289 in 120 s |  |  |
| Bitterfrost III - Darkest Aeon | Fictional | 0x32 | 1 | 500 | only turn 233 in 120 s | no limit, stopped at turn 401, 81 s |  |  |
| Bitterfrost IV - Age Of The Warrior | Fictional | 0x32 | 1 | 250 | only turn 131 in 120 s | only turn 164 in 120 s |  |  |
| Bitterfrost V - Thunder on the Tundra | Fictional | 0x32 | 1 | 360 | only turn 140 in 120 s | only turn 153 in 120 s |  |  |
| Dalek Tyranny | Fictional | only on the forum, behind its bot check |  |  |  |  |  |  |
| Escape from Sol v1.2 | Fictional | No civilization has units or cities in this file |  |  |  |  |  |  |
| Extermination | Fictional | 0x32 | 1 | 50 | ended by its own event, turn 49, 5 s | ended by its own event, turn 49, 2 s |  |  |
| Lost Legions v1.1 | Fictional | 0x32 | 1 | 0 | only turn 234 in 120 s | only turn 120 in 121 s |  |  |
| Necrociv - The Rise of the Necromancer | Fictional | 0x32 | 2 | 300 | it has 2 maps | to its end, turn 300, 12 s | the other maps, ALPHACENTAURIARRIVAL, ENDGAMEOVERRIDE, TRANSPORT |  |
| SubWar | Fictional | 0x32 | 1 | 0 | no limit, stopped at turn 401, 114 s | no limit, stopped at turn 401, 94 s |  |  |
| The Horror of Dracula | Fictional | 0x31 | 4 | 0 | it has 4 maps | no limit, stopped at turn 406, 8 s | the other maps |  |
| The Lost Colony | Fictional | 0x32 | 4 | 3000 | no limit, stopped at turn 402, 92 s | no limit, stopped at turn 402, 30 s | the other maps, ALPHACENTAURIARRIVAL, ENDGAMEOVERRIDE, TRANSPORT |  |
| The Time Threat Paradox (Time) | Fictional | 0x31 | 4 | 450 | it has 4 maps | only turn 348 in 120 s | the other maps, TRANSPORT, CHANGETERRAIN on other maps |  |
| The Time Threat Paradox (Time2) | Fictional | 0x31 | 4 | 450 | it has 4 maps | only turn 211 in 120 s | the other maps, TRANSPORT, CHANGETERRAIN on other maps |  |
| War of the Ring v1.11 | Fictional | only on the forum, behind its bot check |  |  |  |  |  |  |
| Xarthage | Fictional | 0x32 | 1 | 0 | only turn 303 in 120 s | only turn 340 in 120 s |  |  |
| A House Divided 1861 -1865 | Industrial | 0x32 | 1 | 51 | ended by its own event, turn 44, 11 s | ended by its own event, turn 44, 6 s |  |  |
| African Colonies | Industrial | only on the forum, behind its bot check |  |  |  |  |  |  |
| American Civil War | Industrial | 0x32 | 1 | 60 | to its end, turn 60, 29 s | to its end, turn 60, 24 s |  |  |
| El Aurens v2 | Industrial | 0x32 | 4 | 237 | it has 4 maps | to its end, turn 237, 11 s | the other maps, ALPHACENTAURIARRIVAL, CHANGETERRAIN on other maps |  |
| Red October - The Russian Civil War | Industrial | 0x32 | 1 | 48 | to its end, turn 48, 8 s | to its end, turn 48, 13 s |  |  |
| The River War v4.0 | Industrial | 0x32 | 1 | 60 | to its end, turn 60, 7 s | to its end, turn 60, 7 s |  |  |
| Warlords of China | Industrial | 0x32 | 1 | 126 | to its end, turn 126, 8 s | to its end, turn 126, 8 s |  |  |
| Mongols ToT v3.1a | Middle Ages | 0x32 | 1 | 159 | to its end, turn 159, 55 s | to its end, turn 159, 54 s |  |  |
| Battle World War II | World War II | 0x32 | 2 | 120 | only turn 89 in 120 s | to its end, turn 120, 68 s | the other maps |  |
| Battle of France 1944 | World War II | 0x32 | 1 | 47 | to its end, turn 47, 23 s | to its end, turn 47, 17 s |  |  |
| Battle of Italy 1943 - 1945 | World War II | only on the forum, behind its bot check |  |  |  |  |  |  |
| Battle of Iwo Jima 1945 | World War II | 0x32 | 3 | 27 | it has 3 maps | to its end, turn 27, 1 s | the other maps, CHANGETERRAIN on other maps |  |
| Burma Campaign | World War II | 0x33 | 1 | 68 | ended by its own event, turn 18, 4 s | to its end, turn 68, 6 s |  |  |
| Dictator II - Final Battle v2.1 | World War II | 0x32 | 1 | 120 | to its end, turn 120, 117 s | to its end, turn 120, 107 s |  |  |
| Dictator V | World War II | 0x32 | 1 | 72 | to its end, turn 72, 119 s | to its end, turn 72, 56 s |  |  |
| Dictator VI - Nations of Steel | World War II | 0x32 | 1 | 68 | to its end, turn 68, 105 s | to its end, turn 68, 92 s |  |  |
| Dictator VII v2 | World War II | 0x32 | 1 | 67 | to its end, turn 67, 55 s | to its end, turn 67, 87 s |  |  |
| Fortress Europe | World War II | 0x32 | 1 | 85 | ended by its own event, turn 12, 27 s | to its end, turn 85, 108 s |  |  |
| Kyokujitsu beta (kbrink) | World War II | 0x32 | 4 | 97 | it has 4 maps | to its end, turn 97, 8 s | the other maps, CHANGETERRAIN on other maps |  |
| Kyokujitsu beta (kjitsu) | World War II | 0x32 | 4 | 97 | it has 4 maps | ended by its own event, turn 5, 0 s | the other maps, CHANGETERRAIN on other maps |  |
| Operation Market Garden | World War II | 0x32 | 1 | 50 | to its end, turn 50, 6 s | to its end, turn 50, 4 s |  |  |
| Operation Sea Lion | World War II | 0x33 | 1 | 68 | ended by its own event, turn 10, 12 s | ended by its own event, turn 17, 27 s |  |  |
| The Eurasian Wars | World War II | 0x32 | 1 | 60 | to its end, turn 60, 61 s | to its end, turn 60, 35 s |  |  |
| The Spanish Civil War ToTPP | World War II | 0x33 | 1 | 42 | to its end, turn 42, 18 s | to its end, turn 42, 54 s |  |  |
| Total War 1941 - 1945 (TotalWar) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 45 s | to its end, turn 47, 21 s |  |  |
| Total War 1941 - 1945 (TotalWar_BR) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 36 s | to its end, turn 47, 22 s |  |  |
| Total War 1941 - 1945 (TotalWar_US) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 42 s | to its end, turn 47, 21 s |  |  |
| A Divided Nation - US Civil War |  | the page has no file (its text is another scenario's) |  |  |  |  |  |  |
| The Age of Reformation |  | only on the forum, behind its bot check |  |  |  |  |  |  |

## Older, from the Scenario League

| Scenario | Age | Version | Maps | Limit | original's AI | own bot | Missing | Unported |
| --- | --- | --- | ---: | ---: | --- | --- | --- | --- |
| Iron Curtain v1.2 | Cold War | 0x32 | 1 | 200 | only turn 52 in 120 s | only turn 72 in 120 s |  |  |
| Six Days and Six Hours | Cold War | 0x32 | 1 | 200 | to its end, turn 200, 78 s | only turn 115 in 120 s |  |  |
| The Falklands War v2.1 | Cold War | 0x32 | 1 | 12 | to its end, turn 12, 1 s | to its end, turn 12, 0 s |  |  |
| Yom Kipur -Day of Treason v2.0 + Mod | Cold War | 0x32 | 1 | 37 | to its end, turn 37, 11 s | to its end, turn 37, 54 s |  |  |
| The First World War v2.0 | First World War | 0x32 | 1 | 53 | to its end, turn 53, 27 s | to its end, turn 53, 18 s |  |  |
| World War One v2.0 | First World War | 0x32 | 1 | 60 | to its end, turn 60, 58 s | to its end, turn 60, 26 s |  |  |
| Blood and Iron v2.01 | Industrial | 0x32 | 1 | 296 | only turn 103 in 120 s | only turn 169 in 120 s |  |  |
| The Boer War v1.4 | Industrial | 0x32 | 1 | 187 | to its end, turn 187, 19 s | to its end, turn 187, 19 s |  |  |
| The Great Game - Russia and England in Central Asia v2 | Industrial | 0x32 | 1 | 168 | to its end, turn 168, 54 s | to its end, turn 168, 34 s |  |  |
| Hundred Years' War | Middle Ages | 0x32 | 1 | 0 | only turn 337 in 120 s | no limit, stopped at turn 401, 118 s |  |  |
| Reconquista | Middle Ages | 0x32 | 1 | 200 | to its end, turn 200, 24 s | to its end, turn 200, 32 s |  |  |
| The Age of Crusades | Middle Ages | 0x32 | 1 | 500 | no limit, stopped at turn 400, 31 s | no limit, stopped at turn 400, 104 s |  |  |
| The Teutonic Knights (Die Ordensritter) | Middle Ages | 0x32 | 1 | 200 | to its end, turn 200, 11 s | to its end, turn 200, 40 s |  |  |
| The Viking Age | Middle Ages | 0x32 | 1 | 350 | to its end, turn 350, 76 s | to its end, turn 350, 73 s |  |  |
| War of the Roses | Middle Ages | 0x32 | 1 | 365 | to its end, turn 365, 56 s | only turn 257 in 120 s |  |  |
| Bonaparte II | Napoleonic | 0x32 | 1 | 75 | to its end, turn 75, 76 s | to its end, turn 75, 46 s |  |  |
| The Age of Napoleon v1.2 | Napoleonic | 0x32 | 1 | 228 | only turn 139 in 120 s | only turn 141 in 120 s |  |  |
| War of 1812 v1.2 | Napoleonic | 0x32 | 1 | 48 | ended by its own event, turn 41, 3 s | to its end, turn 48, 2 s |  |  |
| Sengoku Jidai v2.0 | Renaissance and early modern | 0x32 | 1 | 120 | to its end, turn 120, 19 s | to its end, turn 120, 27 s |  |  |
| The English Civil War v2.3 | Renaissance and early modern | 0x32 | 1 | 77 | to its end, turn 77, 4 s | to its end, turn 77, 2 s |  |  |
| The Habsburg Bid for Mastery v2.0 | Renaissance and early modern | 0x32 | 1 | 406 | only turn 309 in 120 s | to its end, turn 406, 90 s |  |  |
| The Italian Wars | Renaissance and early modern | 0x32 | 1 | 200 | to its end, turn 200, 15 s | to its end, turn 200, 14 s |  |  |
| The Spanish Armada v1.4 | Renaissance and early modern | 0x32 | 1 | 61 | to its end, turn 61, 7 s | to its end, turn 61, 6 s |  |  |
| The Thirty Years' War v2.3 | Renaissance and early modern | 0x32 | 1 | 122 | to its end, turn 122, 31 s | to its end, turn 122, 30 s |  |  |

## Installed with Multiplayer Gold

By file name; no age is given.

| Scenario |  | Version | Maps | Limit | original's AI | own bot | Missing | Unported |
| --- | --- | --- | ---: | ---: | --- | --- | --- | --- |
| ALIEN.SCN |  | 0x32 | 1 | 150 | to its end, turn 150, 12 s | to its end, turn 150, 4 s |  |  |
| ATLANTIS.SCN |  | 0x32 | 1 | 400 | only turn 353 in 120 s | to its end, turn 400, 43 s |  |  |
| ATOLON.SCN |  | 0x32 | 1 | 201 | to its end, turn 201, 5 s | to its end, turn 201, 4 s |  |  |
| Alexandr.scn |  | 0x32 | 1 | 150 | to its end, turn 150, 6 s | to its end, turn 150, 6 s |  |  |
| BATTLE.SCN |  | 0x32 | 1 | 400 | only turn 311 in 120 s | to its end, turn 400, 74 s |  |  |
| BEARS.SCN |  | 0x32 | 1 | 0 | no limit, stopped at turn 406, 36 s | no limit, stopped at turn 406, 36 s |  |  |
| BIO.SCN |  | 0x32 | 1 | 451 | no limit, stopped at turn 401, 16 s | no limit, stopped at turn 401, 10 s |  |  |
| BRITAIN.SCN |  | 0x32 | 1 | 72 | to its end, turn 72, 1 s | to its end, turn 72, 2 s |  |  |
| CROSCRES.SCN |  | 0x32 | 1 | 200 | to its end, turn 200, 28 s | to its end, turn 200, 47 s |  |  |
| DINOSAUR.SCN |  | 0x32 | 1 | 436 | ended by its own event, turn 331, 19 s | no limit, stopped at turn 401, 77 s |  |  |
| DISCOVER.SCN |  | 0x32 | 1 | 250 | to its end, turn 250, 55 s | to its end, turn 250, 35 s |  |  |
| EASTWIND.SCN |  | 0x32 | 1 | 46 | to its end, turn 46, 8 s | to its end, turn 46, 13 s |  |  |
| GULFWAR.SCN |  | 0x32 | 1 | 50 | to its end, turn 50, 11 s | to its end, turn 50, 6 s |  |  |
| HIDDEN.SCN |  | 0x32 | 1 | 400 | to its end, turn 400, 36 s | to its end, turn 400, 15 s |  |  |
| ICEPLNET.SCN |  | 0x32 | 1 | 200 | to its end, turn 200, 67 s | to its end, turn 200, 71 s |  |  |
| KESH.SCN |  | 0x32 | 1 | 300 | to its end, turn 300, 92 s | to its end, turn 300, 106 s |  |  |
| MAMMOTH.SCN |  | 0x32 | 1 | 351 | to its end, turn 351, 64 s | to its end, turn 351, 54 s |  |  |
| MARS.SCN |  | 0x32 | 1 | 400 | to its end, turn 400, 19 s | to its end, turn 400, 10 s |  |  |
| MIDGARD.SCN |  | 0x32 | 1 | 400 | to its end, turn 400, 87 s | to its end, turn 400, 95 s |  |  |
| MOM_JR.SCN |  | 0x32 | 1 | 492 | ended by its own event, turn 314, 3 s | no limit, stopped at turn 401, 2 s |  |  |
| MOO_JR.SCN |  | 0x32 | 1 | 501 | no limit, stopped at turn 401, 99 s | no limit, stopped at turn 401, 88 s |  |  |
| NEWWORLD.SCN |  | 0x32 | 1 | 0 | no limit, stopped at turn 401, 83 s | no limit, stopped at turn 401, 40 s |  |  |
| PARADISE.SCN |  | 0x32 | 1 | 392 | to its end, turn 392, 34 s | to its end, turn 392, 24 s |  |  |
| REBEL.SCN |  | 0x32 | 1 | 200 | to its end, turn 200, 3 s | to its end, turn 200, 5 s |  |  |
| SAMURAI.SCN |  | 0x32 | 1 | 225 | to its end, turn 225, 10 s | to its end, turn 225, 25 s |  |  |
| Santa.scn |  | 0x32 | 1 | 0 | no limit, stopped at turn 407, 29 s | no limit, stopped at turn 407, 33 s |  |  |
| USA2010.SCN |  | 0x32 | 1 | 350 | to its end, turn 350, 96 s | only turn 304 in 120 s |  |  |
| VERNE.SCN |  | 0x32 | 1 | 300 | to its end, turn 300, 83 s | to its end, turn 300, 49 s |  |  |
| WW1.SCN |  | 0x32 | 1 | 66 | to its end, turn 66, 12 s | to its end, turn 66, 11 s |  |  |
| WW79.SCN |  | 0x32 | 1 | 65 | to its end, turn 65, 31 s | to its end, turn 65, 31 s |  |  |
| X-COM.SCN |  | 0x32 | 1 | 325 | ended by its own event, turn 182, 14 s | to its end, turn 325, 24 s |  |  |
| ZEUS.SCN |  | 0x32 | 1 | 250 | to its end, turn 250, 12 s | to its end, turn 250, 14 s |  |  |
| apocalyp.scn |  | 0x32 | 1 | 250 | to its end, turn 250, 75 s | to its end, turn 250, 77 s |  |  |
| civilwar.SCN |  | 0x32 | 1 | 84 | to its end, turn 84, 7 s | to its end, turn 84, 5 s |  |  |
| crusades.scn |  | 0x32 | 1 | 125 | to its end, turn 125, 6 s | to its end, turn 125, 14 s |  |  |
| independ.scn |  | 0x32 | 1 | 78 | to its end, turn 78, 2 s | to its end, turn 78, 8 s |  |  |
| jihad.SCN |  | 0x32 | 1 | 125 | to its end, turn 125, 10 s | to its end, turn 125, 12 s |  |  |
| mongol.SCN |  | 0x32 | 1 | 120 | to its end, turn 120, 8 s | to its end, turn 120, 19 s |  |  |
| napoleon.SCN |  | 0x32 | 1 | 120 | to its end, turn 120, 12 s | to its end, turn 120, 19 s |  |  |
