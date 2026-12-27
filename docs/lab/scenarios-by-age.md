# Scenarios for Test of Time, by age

What ToTEngine makes of 129 scenario files, asked by `tools/scenario_survey.py` on 2026-12-27: seed 1, nobody in any seat, each game with 120 seconds, four games at a time on four cores with other work beside them. Engine: `c2940bb6`. The scenarios are their authors'; here are names and numbers only. As data, with civs, units, wiki pages and downloads: [scenarios-by-age.tsv](scenarios-by-age.tsv), and for the older ones [older-scenarios.tsv](older-scenarios.tsv).

| | Files | Open | the original's AI plays | our own bot plays | to an end in 120 s, by both |
| --- | ---: | ---: | ---: | ---: | ---: |
| Made for Test of Time (Scenario League, all 60 of its category) | 66 | 53 | 44 | 53 | 15 |
| Made for Fantastic Worlds or Multiplayer Gold (Scenario League, 24 chosen) | 24 | 24 | 24 | 24 | 7 |
| Installed with Multiplayer Gold | 39 | 39 | 39 | 39 | 20 |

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
* **Missing**: what the scenario asks for and does not get, from the preflight; what no scenario gets (sounds, films, notices) is left out. "events not closed" are blocks without their `@ENDIF`. The words behind it are the actions lost by that, misspelt or not known here.
* **Unported** would be the count for the original's AI and our bot, were it not 0 everywhere.
* `DESTROYACIVILIZATION` was still missing in this run and is played since `351385a5`; it is left out of the lists.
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
| American War of Independence | Age of Discovery | 0x33 | 1 | 91 | to its end, turn 91, 12 s | to its end, turn 91, 22 s | Lua |  |
| Frederick the Great | Age of Discovery | 0x32 | 1 | 89 | only turn 67 in 120 s | only turn 58 in 120 s |  |  |
| Napoléon I | Age of Discovery | 0x33 | 2 | 120 | to its end, turn 120, 66 s | only turn 68 in 120 s | the other maps, Lua |  |
| Ancient Steel | Ancient Ages | 0x32 | 1 | 0 | only turn 139 in 120 s | only turn 109 in 120 s |  |  |
| Battle of Alesia 52 BC | Ancient Ages | only on the forum, behind its bot check |  |  |  |  |  |  |
| Caesar's Gallic Wars | Ancient Ages | 0x33 | 1 | 106 | only turn 74 in 120 s | only turn 91 in 120 s | Lua |  |
| Cradle of Blood (COMPLETE) | Ancient Ages | 0x32 | 1 | 0 | only turn 79 in 120 s | only turn 78 in 120 s |  |  |
| Cradle of Blood (HEARTLAND) | Ancient Ages | 0x32 | 1 | 0 | only turn 111 in 120 s | only turn 46 in 120 s |  |  |
| Germanicus on the Rhine | Ancient Ages | 0x32 | 1 | 53 | to its end, turn 53, 24 s | to its end, turn 53, 78 s | NEGOTIATION, events not closed |  |
| Roman Civil Wars | Ancient Ages | 0x32 | 1 | 164 | to its end, turn 164, 78 s | only turn 135 in 120 s | BROADCAST |  |
| Congo! | Atomic | no file; the page of Great War of Africa has it |  |  |  |  |  |  |
| Great War of Africa (congo[C]) | Atomic | 0x32 | 1 | 60 | to its end, turn 60, 26 s | to its end, turn 60, 61 s |  |  |
| Great War of Africa (congo[R]) | Atomic | 0x32 | 1 | 60 | to its end, turn 60, 14 s | to its end, turn 60, 35 s |  |  |
| The Korean War (Alpha) | Atomic | 0x33 | 1 | 38 | to its end, turn 38, 36 s | to its end, turn 38, 31 s |  |  |
| The Korean War Redux | Atomic | 0x33 | 1 | 38 | ended by its own event, turn 5, 6 s | only turn 33 in 120 s | CITYTAKEN, events not closed |  |
| The Korean War ToTPP | Atomic | the page has no file |  |  |  |  |  |  |
| The Yugoslav Wars v2.0 | Atomic | 0x32 | 1 | 126 | to its end, turn 126, 37 s | only turn 73 in 120 s | NEGOCIATION |  |
| Vietnam 1965- 1975 | Atomic | 0x33 | 3 | 123 | it has 3 maps | only turn 101 in 120 s | the other maps |  |
| American Kingdoms | Fictional | only fixes on the wiki, the scenario is on the forum |  |  |  |  |  |  |
| Battle of Zarklaw | Fictional | only fixes on the wiki, the scenario is on the forum |  |  |  |  |  |  |
| Battle of Zarklaw II | Fictional | only on the forum, behind its bot check |  |  |  |  |  |  |
| Bitterfrost II | Fictional | 0x32 | 1 | 600 | only turn 251 in 120 s | only turn 168 in 120 s |  |  |
| Bitterfrost III - Darkest Aeon | Fictional | 0x32 | 1 | 500 | only turn 257 in 120 s | only turn 294 in 120 s |  |  |
| Bitterfrost IV - Age Of The Warrior | Fictional | 0x32 | 1 | 250 | only turn 199 in 120 s | only turn 83 in 120 s |  |  |
| Bitterfrost V - Thunder on the Tundra | Fictional | 0x32 | 1 | 360 | only turn 185 in 120 s | only turn 124 in 120 s |  |  |
| Dalek Tyranny | Fictional | only on the forum, behind its bot check |  |  |  |  |  |  |
| Escape from Sol v1.2 | Fictional | No civilization has units or cities in this file |  |  |  |  |  |  |
| Extermination | Fictional | 0x32 | 1 | 50 | to its end, turn 50, 16 s | to its end, turn 50, 13 s | NEGOTIATION, RECEIVEDTECHNOLOGY, events not closed |  |
| Lost Legions v1.1 | Fictional | 0x32 | 1 | 0 | only turn 176 in 120 s | only turn 86 in 121 s |  |  |
| Necrociv - The Rise of the Necromancer | Fictional | 0x32 | 2 | 300 | it has 2 maps | to its end, turn 300, 41 s | the other maps, ALPHACENTAURIARRIVAL, RECEIVEDTECHNOLOGY, CHECKFLAG, CITYPRODUCTION, ENDGAMEOVERRIDE, TRANSPORT, events not closed |  |
| SubWar | Fictional | 0x32 | 1 | 0 | only turn 263 in 120 s | only turn 107 in 120 s |  |  |
| The Horror of Dracula | Fictional | 0x31 | 4 | 0 | it has 4 maps | only turn 390 in 120 s | the other maps |  |
| The Lost Colony | Fictional | 0x32 | 4 | 3000 | only turn 371 in 120 s | only turn 336 in 120 s | the other maps, ALPHACENTAURIARRIVAL, ENDGAMEOVERRIDE, TRANSPORT |  |
| The Time Threat Paradox (Time) | Fictional | 0x31 | 4 | 450 | it has 4 maps | only turn 122 in 120 s | the other maps, TRANSPORT |  |
| The Time Threat Paradox (Time2) | Fictional | 0x31 | 4 | 450 | it has 4 maps | only turn 44 in 120 s | the other maps, TRANSPORT |  |
| War of the Ring v1.11 | Fictional | only on the forum, behind its bot check |  |  |  |  |  |  |
| Xarthage | Fictional | 0x32 | 1 | 0 | only turn 75 in 120 s | only turn 86 in 120 s |  |  |
| A House Divided 1861 -1865 | Industrial | 0x32 | 1 | 51 | ended by its own event, turn 15, 8 s | ended by its own event, turn 44, 41 s |  |  |
| African Colonies | Industrial | only on the forum, behind its bot check |  |  |  |  |  |  |
| American Civil War | Industrial | 0x32 | 1 | 60 | to its end, turn 60, 66 s | only turn 57 in 120 s | MAKEAGRESSION |  |
| El Aurens v2 | Industrial | 0x32 | 4 | 237 | it has 4 maps | only turn 224 in 120 s | the other maps, ALPHACENTAURIARRIVAL, events not closed |  |
| Red October - The Russian Civil War | Industrial | 0x32 | 1 | 48 | to its end, turn 48, 20 s | to its end, turn 48, 41 s | RECEIVEDTECHNOLOGY, RANDOMTURN, ARMOURED, TRAIN, events not closed |  |
| The River War v4.0 | Industrial | 0x32 | 1 | 60 | to its end, turn 60, 9 s | to its end, turn 60, 69 s |  |  |
| Warlords of China | Industrial | 0x32 | 1 | 126 | to its end, turn 126, 14 s | to its end, turn 126, 14 s |  |  |
| Mongols ToT v3.1a | Middle Ages | 0x32 | 1 | 159 | to its end, turn 159, 114 s | only turn 111 in 120 s |  |  |
| Battle World War II | World War II | 0x32 | 2 | 120 | only turn 66 in 120 s | only turn 88 in 120 s | the other maps |  |
| Battle of France 1944 | World War II | 0x32 | 1 | 47 | to its end, turn 47, 24 s | only turn 45 in 120 s |  |  |
| Battle of Italy 1943 - 1945 | World War II | only on the forum, behind its bot check |  |  |  |  |  |  |
| Battle of Iwo Jima 1945 | World War II | 0x32 | 3 | 27 | it has 3 maps | to its end, turn 27, 2 s | the other maps, RANDOM |  |
| Burma Campaign | World War II | 0x33 | 1 | 68 | ended by its own event, turn 12, 2 s | to its end, turn 68, 22 s | @ENDIFY, CITYTAKEN, DELAY, UNITKILLED, RANDOMTURN, events not closed |  |
| Dictator II - Final Battle v2.1 | World War II | 0x32 | 1 | 120 | only turn 52 in 120 s | only turn 45 in 120 s | events not closed |  |
| Dictator V | World War II | 0x32 | 1 | 72 | only turn 22 in 120 s | only turn 41 in 120 s | FLAG, NEGOTIATION, events not closed |  |
| Dictator VI - Nations of Steel | World War II | 0x32 | 1 | 68 | only turn 13 in 120 s | only turn 18 in 120 s | NEGOTIATION, events not closed |  |
| Dictator VII v2 | World War II | 0x32 | 1 | 67 | only turn 31 in 120 s | only turn 14 in 120 s | events not closed, NEGOTIATION |  |
| Fortress Europe | World War II | 0x32 | 1 | 85 | only turn 30 in 120 s | only turn 13 in 120 s | CITYTAKEN, events not closed |  |
| Kyokujitsu beta (kbrink) | World War II | 0x32 | 4 | 97 | it has 4 maps | to its end, turn 97, 35 s | the other maps, MAKEAGRESSION |  |
| Kyokujitsu beta (kjitsu) | World War II | 0x32 | 4 | 97 | it has 4 maps | ended by its own event, turn 5, 0 s | the other maps, MAKEAGRESSION |  |
| Operation Market Garden | World War II | 0x32 | 1 | 50 | to its end, turn 50, 17 s | to its end, turn 50, 12 s | CHECKFLAG, CITYTAKEN, events not closed |  |
| Operation Sea Lion | World War II | 0x33 | 1 | 68 | ended by its own event, turn 10, 89 s | only turn 6 in 120 s |  |  |
| The Eurasian Wars | World War II | 0x32 | 1 | 60 | only turn 45 in 120 s | only turn 35 in 120 s |  |  |
| The Spanish Civil War ToTPP | World War II | 0x33 | 1 | 42 | to its end, turn 42, 58 s | only turn 18 in 120 s | CUSTONCE |  |
| Total War 1941 - 1945 (TotalWar) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 106 s | to its end, turn 47, 75 s |  |  |
| Total War 1941 - 1945 (TotalWar_BR) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 90 s | to its end, turn 47, 78 s |  |  |
| Total War 1941 - 1945 (TotalWar_US) | World War II | 0x32 | 1 | 47 | to its end, turn 47, 117 s | to its end, turn 47, 68 s |  |  |
| A Divided Nation - US Civil War |  | the page has no file (its text is another scenario's) |  |  |  |  |  |  |
| The Age of Reformation |  | only on the forum, behind its bot check |  |  |  |  |  |  |

## Older, from the Scenario League

| Scenario | Age | Version | Maps | Limit | original's AI | own bot | Missing | Unported |
| --- | --- | --- | ---: | ---: | --- | --- | --- | --- |
| Iron Curtain v1.2 | Cold War | 0x32 | 1 | 200 | only turn 27 in 120 s | only turn 10 in 120 s | RECEIVER, TRIGGERDEFENDER |  |
| Six Days and Six Hours | Cold War | 0x32 | 1 | 200 | only turn 151 in 120 s | only turn 29 in 120 s |  |  |
| The Falklands War v2.1 | Cold War | 0x32 | 1 | 12 | to its end, turn 12, 1 s | to its end, turn 12, 1 s | NEGOTIATION |  |
| Yom Kipur -Day of Treason v2.0 + Mod | Cold War | 0x32 | 1 | 37 | to its end, turn 37, 46 s | only turn 24 in 121 s |  |  |
| The First World War v2.0 | First World War | 0x32 | 1 | 53 | to its end, turn 53, 101 s | to its end, turn 53, 103 s |  |  |
| World War One v2.0 | First World War | 0x32 | 1 | 60 | to its end, turn 60, 93 s | only turn 46 in 120 s | RANDOMTURN |  |
| Blood and Iron v2.01 | Industrial | 0x32 | 1 | 296 | only turn 71 in 120 s | only turn 25 in 120 s |  |  |
| The Boer War v1.4 | Industrial | 0x32 | 1 | 187 | to its end, turn 187, 38 s | to its end, turn 187, 95 s |  |  |
| The Great Game - Russia and England in Central Asia v2 | Industrial | 0x32 | 1 | 168 | to its end, turn 168, 114 s | only turn 129 in 120 s | MAKEAGRESSION, CREATEUINT |  |
| Hundred Years' War | Middle Ages | 0x32 | 1 | 0 | only turn 284 in 120 s | only turn 114 in 120 s |  |  |
| Reconquista | Middle Ages | 0x32 | 1 | 200 | to its end, turn 200, 43 s | only turn 150 in 120 s |  |  |
| The Age of Crusades | Middle Ages | 0x32 | 1 | 500 | no limit, stopped at turn 400, 42 s | only turn 111 in 120 s |  |  |
| The Teutonic Knights (Die Ordensritter) | Middle Ages | 0x32 | 1 | 200 | to its end, turn 200, 24 s | only turn 145 in 120 s |  |  |
| The Viking Age | Middle Ages | 0x32 | 1 | 350 | to its end, turn 350, 84 s | only turn 129 in 120 s |  |  |
| War of the Roses | Middle Ages | 0x32 | 1 | 365 | only turn 334 in 120 s | only turn 143 in 120 s |  |  |
| Bonaparte II | Napoleonic | 0x32 | 1 | 75 | only turn 65 in 120 s | only turn 24 in 120 s |  |  |
| The Age of Napoleon v1.2 | Napoleonic | 0x32 | 1 | 228 | only turn 82 in 120 s | only turn 63 in 120 s |  |  |
| War of 1812 v1.2 | Napoleonic | 0x32 | 1 | 48 | to its end, turn 48, 3 s | to its end, turn 48, 6 s |  |  |
| Sengoku Jidai v2.0 | Renaissance and early modern | 0x32 | 1 | 120 | to its end, turn 120, 35 s | only turn 118 in 120 s |  |  |
| The English Civil War v2.3 | Renaissance and early modern | 0x32 | 1 | 77 | to its end, turn 77, 5 s | to its end, turn 77, 9 s |  |  |
| The Habsburg Bid for Mastery v2.0 | Renaissance and early modern | 0x32 | 1 | 406 | only turn 227 in 120 s | only turn 174 in 120 s | MAKEAGRESSION, GIVETECHOLOGY |  |
| The Italian Wars | Renaissance and early modern | 0x32 | 1 | 200 | to its end, turn 200, 47 s | to its end, turn 200, 66 s |  |  |
| The Spanish Armada v1.4 | Renaissance and early modern | 0x32 | 1 | 61 | to its end, turn 61, 25 s | to its end, turn 61, 16 s | MAKEAGRESSION |  |
| The Thirty Years' War v2.3 | Renaissance and early modern | 0x32 | 1 | 122 | to its end, turn 122, 43 s | only turn 112 in 120 s |  |  |

## Installed with Multiplayer Gold

By file name; no age is given.

| Scenario |  | Version | Maps | Limit | original's AI | own bot | Missing | Unported |
| --- | --- | --- | ---: | ---: | --- | --- | --- | --- |
| ALIEN.SCN |  | 0x32 | 1 | 150 | to its end, turn 150, 28 s | to its end, turn 150, 10 s |  |  |
| ATLANTIS.SCN |  | 0x32 | 1 | 400 | only turn 328 in 120 s | only turn 302 in 120 s |  |  |
| ATOLON.SCN |  | 0x32 | 1 | 201 | to its end, turn 201, 11 s | to its end, turn 201, 17 s |  |  |
| Alexandr.scn |  | 0x32 | 1 | 150 | to its end, turn 150, 8 s | to its end, turn 150, 13 s |  |  |
| BATTLE.SCN |  | 0x32 | 1 | 400 | only turn 253 in 120 s | only turn 166 in 120 s |  |  |
| BEARS.SCN |  | 0x32 | 1 | 0 | only turn 396 in 120 s | only turn 330 in 120 s |  |  |
| BIO.SCN |  | 0x32 | 1 | 451 | no limit, stopped at turn 401, 65 s | no limit, stopped at turn 401, 39 s |  |  |
| BRITAIN.SCN |  | 0x32 | 1 | 72 | to its end, turn 72, 6 s | to its end, turn 72, 7 s |  |  |
| CROSCRES.SCN |  | 0x32 | 1 | 200 | to its end, turn 200, 75 s | only turn 57 in 120 s |  |  |
| DINOSAUR.SCN |  | 0x32 | 1 | 436 | no limit, stopped at turn 401, 94 s | only turn 255 in 120 s |  |  |
| DISCOVER.SCN |  | 0x32 | 1 | 250 | only turn 237 in 120 s | only turn 188 in 120 s |  |  |
| EASTWIND.SCN |  | 0x32 | 1 | 46 | to its end, turn 46, 23 s | only turn 45 in 120 s |  |  |
| GULFWAR.SCN |  | 0x32 | 1 | 50 | to its end, turn 50, 39 s | to its end, turn 50, 21 s |  |  |
| HIDDEN.SCN |  | 0x32 | 1 | 400 | to its end, turn 400, 91 s | to its end, turn 400, 67 s |  |  |
| ICEPLNET.SCN |  | 0x32 | 1 | 200 | only turn 149 in 120 s | only turn 62 in 120 s |  |  |
| KESH.SCN |  | 0x32 | 1 | 300 | only turn 180 in 120 s | only turn 90 in 120 s |  |  |
| MAMMOTH.SCN |  | 0x32 | 1 | 351 | to its end, turn 351, 102 s | only turn 220 in 120 s |  |  |
| MARS.SCN |  | 0x32 | 1 | 400 | to its end, turn 400, 71 s | to its end, turn 400, 26 s |  |  |
| MIDGARD.SCN |  | 0x32 | 1 | 400 | to its end, turn 400, 118 s | only turn 205 in 120 s |  |  |
| MOM_JR.SCN |  | 0x32 | 1 | 492 | no limit, stopped at turn 401, 16 s | no limit, stopped at turn 401, 18 s |  |  |
| MOO_JR.SCN |  | 0x32 | 1 | 501 | only turn 359 in 120 s | only turn 241 in 120 s |  |  |
| NEWWORLD.SCN |  | 0x32 | 1 | 0 | only turn 397 in 120 s | only turn 346 in 120 s |  |  |
| PARADISE.SCN |  | 0x32 | 1 | 392 | ended by its own event, turn 284, 69 s | to its end, turn 392, 61 s |  |  |
| REBEL.SCN |  | 0x32 | 1 | 200 | to its end, turn 200, 12 s | to its end, turn 200, 11 s |  |  |
| SAMURAI.SCN |  | 0x32 | 1 | 225 | to its end, turn 225, 26 s | only turn 206 in 120 s |  |  |
| Santa.scn |  | 0x32 | 1 | 0 | no limit, stopped at turn 407, 71 s | only turn 362 in 120 s |  |  |
| USA2010.SCN |  | 0x32 | 1 | 350 | only turn 187 in 120 s | only turn 107 in 120 s | MAKEAGRESSION |  |
| VERNE.SCN |  | 0x32 | 1 | 300 | only turn 261 in 120 s | only turn 259 in 120 s |  |  |
| WW1.SCN |  | 0x32 | 1 | 66 | to its end, turn 66, 30 s | to its end, turn 66, 49 s |  |  |
| WW79.SCN |  | 0x32 | 1 | 65 | to its end, turn 65, 69 s | only turn 60 in 120 s |  |  |
| X-COM.SCN |  | 0x32 | 1 | 325 | ended by its own event, turn 78, 6 s | to its end, turn 325, 92 s |  |  |
| ZEUS.SCN |  | 0x32 | 1 | 250 | to its end, turn 250, 28 s | to its end, turn 250, 72 s |  |  |
| apocalyp.scn |  | 0x32 | 1 | 250 | to its end, turn 250, 95 s | only turn 113 in 120 s |  |  |
| civilwar.SCN |  | 0x32 | 1 | 84 | to its end, turn 84, 19 s | to its end, turn 84, 25 s |  |  |
| crusades.scn |  | 0x32 | 1 | 125 | to its end, turn 125, 20 s | to its end, turn 125, 104 s |  |  |
| independ.scn |  | 0x32 | 1 | 78 | to its end, turn 78, 6 s | to its end, turn 78, 26 s |  |  |
| jihad.SCN |  | 0x32 | 1 | 125 | to its end, turn 125, 19 s | to its end, turn 125, 44 s |  |  |
| mongol.SCN |  | 0x32 | 1 | 120 | to its end, turn 120, 14 s | to its end, turn 120, 84 s |  |  |
| napoleon.SCN |  | 0x32 | 1 | 120 | to its end, turn 120, 18 s | to its end, turn 120, 103 s |  |  |
