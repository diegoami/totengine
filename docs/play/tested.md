# Scenarios tested here

Each row records a run of `tools/scenario_survey.py` with both computer players (`original-units-1` and `builtin-1`) on the listed date and engine commit. The 2026-12-29 survey allowed 60 seconds per bot. The 2026-12-30 retests allowed 120 seconds per bot and also covered 15 turns by hand and the browser start. Names and numbers only.

| Scenario | Age | Date | Engine | Opens | Original's AI | Own AI | Missing |
| --- | --- | --- | --- | --- | --- | --- | --- |
| All Under Heaven | Ancient | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 163 (20 s) | only turn 284 (60 s) | - |
| Ancient Empires 1200 BC | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 139 (60 s) | yes — to its end, turn 150 (44 s) | - |
| Ancient Empires 3500 BC | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 340 (60 s) | yes — to its end, turn 352 (45 s) | - |
| Britain 53 AD | Ancient | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 125 (5 s) | yes — to its end, turn 125 (4 s) | - |
| Celts and Iberians | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 105 (60 s) | only turn 114 (60 s) | - |
| Classical World | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 411 (60 s) | only turn 433 (60 s) | - |
| Classical World (obj) | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 416 (60 s) | only turn 390 (60 s) | - |
| Constantine | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 118 (60 s) | only turn 169 (60 s) | - |
| Hannibal | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 98 (60 s) | only turn 192 (60 s) | - |
| Hellas | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 151 (60 s) | only turn 76 (60 s) | - |
| Imperium Romanum | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 223 (60 s) | only turn 192 (60 s) | - |
| Quest for Asia | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 83 (60 s) | only turn 80 (60 s) | - |
| Spartacus | Ancient | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 11 (4 s) | yes — ended by its own event, turn 39 (11 s) | - |
| The Fall of Rome | Ancient | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 111 (60 s) | yes — to its end, turn 111 (24 s) | - |
| The Fall of Rome (Anglo-Saxons) | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 105 (60 s) | yes — to its end, turn 111 (22 s) | - |
| The Fall of Rome (Byzantines) | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 108 (60 s) | yes — to its end, turn 111 (22 s) | - |
| The Fall of Rome (Franks) | Ancient | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 111 (60 s) | yes — to its end, turn 111 (20 s) | - |
| The Fall of Rome (Huns) | Ancient | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 111 (60 s) | yes — to its end, turn 111 (19 s) | - |
| The Fall of Rome (Vandals) | Ancient | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 111 (59 s) | yes — to its end, turn 111 (20 s) | - |
| The Fall of Rome (Visigoths) | Ancient | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 111 (57 s) | yes — to its end, turn 111 (20 s) | - |
| The Fall of Rome (West Romans) | Ancient | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 111 (59 s) | yes — to its end, turn 111 (20 s) | - |
| Warring States | Ancient | 2026-12-29 | `4faedf20` | yes | only turn 15 (61 s) | only turn 24 (60 s) | Lua |
| American War of Independence | Age of Discovery | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 91 (55 s) | only turn 80 (60 s) | Lua |
| Colonialism | Age of Discovery | 2026-12-30 | `230301fd` | yes | yes — to its end, turn 274 (99.8 s) | only turn 251 (120 s) | - |
| Conquista | Age of Discovery | 2026-12-29 | `4faedf20` | yes | only turn 249 (60 s) | only turn 242 (60 s) | - |
| Frederick the Great | Age of Discovery | 2026-12-29 | `4faedf20` | yes | only turn 49 (60 s) | only turn 38 (60 s) | - |
| Napoléon I | Age of Discovery | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 25 (37 s) | only turn 14 (60 s) | Lua |
| Cross and Crescent ToT | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 217 (60 s) | only turn 130 (60 s) | - |
| Daroae | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 156 (60 s) | only turn 168 (60 s) | - |
| Fading Lights | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 39 (60 s) | only turn 54 (60 s) | - |
| Hammer of the North | Middle Ages | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 102 (32 s) | yes — to its end, turn 102 (40 s) | - |
| Hundred Years War | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 115 (60 s) | only turn 51 (60 s) | - |
| Hundred Years' War | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 179 (60 s) | only turn 220 (60 s) | - |
| Mongols ToT v3.1a | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 77 (60 s) | only turn 80 (60 s) | - |
| Reconquista | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 196 (60 s) | yes — to its end, turn 200 (42 s) | - |
| Seize the Crown | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 335 (60 s) | only turn 275 (60 s) | - |
| The Age of Crusades | Middle Ages | 2026-12-29 | `4faedf20` | yes | yes — no limit, stopped at turn 400 (53 s) | only turn 204 (60 s) | - |
| The Teutonic Knights (Die Ordensritter) | Middle Ages | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 200 (19 s) | only turn 172 (60 s) | - |
| The Viking Age | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 288 (60 s) | only turn 276 (60 s) | - |
| War of the Roses | Middle Ages | 2026-12-29 | `4faedf20` | yes | only turn 292 (60 s) | only turn 159 (60 s) | - |
| Blood and Sieges | Renaissance to 18th century | 2026-12-29 | `4faedf20` | yes | only turn 54 (60 s) | only turn 23 (60 s) | - |
| Carolus | Renaissance to 18th century | 2026-12-29 | `4faedf20` | yes | only turn 73 (60 s) | only turn 99 (60 s) | - |
| Casus Belli | Renaissance to 18th century | 2026-12-29 | `4faedf20` | yes | only turn 92 (60 s) | only turn 93 (60 s) | - |
| Sengoku Jidai | Renaissance to 18th century | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 120 (38 s) | yes — to its end, turn 120 (58 s) | - |
| Sobieski | Renaissance to 18th century | 2026-12-30 | `230301fd` | yes | yes — ended by its own event, turn 37 (3.5 s) | yes — to its end, turn 174 (64.1 s) | - |
| Struggle for Empire | Renaissance to 18th century | 2026-12-29 | `4faedf20` | no — the unit/city counts (@698/@700) do not frame valid city records | - | - | the unit/city counts (@698/@700) do not frame valid city records |
| Thirty Years War | Renaissance to 18th century | 2026-12-29 | `4faedf20` | yes | only turn 98 (60 s) | only turn 101 (60 s) | - |
| Bonaparte II | Napoleonic | 2026-12-29 | `4faedf20` | yes | only turn 41 (60 s) | only turn 59 (60 s) | - |
| Bonaparte II (older edition) | Napoleonic | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 75 (40 s) | yes — to its end, turn 75 (38 s) | - |
| The Age of Napoleon v1.2 | Napoleonic | 2026-12-29 | `4faedf20` | yes | only turn 74 (60 s) | only turn 91 (60 s) | - |
| War of 1812 v1.2 | Napoleonic | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 46 (3 s) | yes — to its end, turn 48 (4 s) | - |
| A House Divided 1861 -1865 | Industrial | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 15 (9 s) | yes — ended by its own event, turn 44 (17 s) | - |
| African Colonies | Industrial | 2026-12-29 | `4faedf20` | no file | - | - | only on the forum, behind its bot check |
| American Civil War | Industrial | 2026-12-29 | `4faedf20` | yes | only turn 47 (60 s) | only turn 51 (60 s) | - |
| Blood and Iron v2.01 | Industrial | 2026-12-29 | `4faedf20` | yes | only turn 53 (60 s) | only turn 78 (60 s) | - |
| Brown Man's Burden | Industrial | 2026-12-29 | `4faedf20` | yes | only turn 118 (60 s) | only turn 81 (60 s) | - |
| El Aurens v2 | Industrial | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | yes — to its end, turn 237 (38 s) | the other maps, CHANGETERRAIN on other maps |
| Imperialism 1870 | Industrial | 2026-12-29 | `4faedf20` | yes | only turn 49 (60 s) | only turn 31 (60 s) | - |
| Red October - The Russian Civil War | Industrial | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 48 (40 s) | yes — to its end, turn 48 (53 s) | - |
| The Boer War v1.4 | Industrial | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 187 (30 s) | yes — to its end, turn 187 (29 s) | - |
| The Great Game - Russia and England in Central Asia v2 | Industrial | 2026-12-29 | `4faedf20` | yes | only turn 161 (60 s) | yes — to its end, turn 168 (44 s) | - |
| The River War v4.0 | Industrial | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 60 (18 s) | yes — to its end, turn 60 (29 s) | - |
| Warlords of China | Industrial | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 126 (33 s) | yes — to its end, turn 126 (27 s) | - |
| Age of World Wars | First World War | 2026-12-29 | `4faedf20` | yes | only turn 21585 (60 s) | only turn 21560 (60 s) | - |
| Great War Highway to Hell | First World War | 2026-12-29 | `4faedf20` | yes | only turn 46 (60 s) | only turn 45 (60 s) | - |
| Kaiser | First World War | 2026-12-29 | `4faedf20` | yes | only turn 53 (60 s) | only turn 42 (60 s) | - |
| The First World War v2.0 | First World War | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 53 (28 s) | yes — to its end, turn 53 (29 s) | - |
| World War One v2.0 | First World War | 2026-12-29 | `4faedf20` | yes | only turn 56 (60 s) | yes — to its end, turn 60 (32 s) | - |
| 2194 Days | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 41 (60 s) | yes — to its end, turn 49 (58 s) | - |
| Battle of Italy 1943 - 1945 | Second World War | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 91 (39 s) | yes — to its end, turn 91 (26 s) | Lua |
| Cruel Sea | Second World War | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 48 (46 s) | yes — to its end, turn 48 (38 s) | - |
| Dainichi Sekai Taisen | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 93 (60 s) | only turn 103 (60 s) | - |
| Dainichi Sekai Taisen (Indochina) | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 97 (60 s) | yes — to its end, turn 104 (44 s) | - |
| Dainichi Sekai Taisen (Pearl Harbor) | Second World War | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 104 (48 s) | yes — to its end, turn 104 (33 s) | - |
| Epic Casual WWII Europe (Italian) | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 13 (60 s) | only turn 15 (60 s) | Lua |
| Epic Casual WWII Europe (Nazi) | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 13 (60 s) | only turn 15 (60 s) | Lua |
| Epic Casual WWII Europe (Turc) | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 13 (60 s) | only turn 15 (60 s) | Lua |
| Fortress Sevastopol | Second World War | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 32 (4 s) | yes — to its end, turn 32 (4 s) | - |
| Red Front | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 30 (60 s) | yes — to its end, turn 55 (46 s) | - |
| Spanish Civil War GCE | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 65 (60 s) | only turn 73 (60 s) | - |
| Zweiter Weltkrieg | Second World War | 2026-12-29 | `4faedf20` | yes | only turn 97 (60 s) | only turn 47 (60 s) | - |
| Cold War Flashpoint | Cold War and after | 2026-12-29 | `4faedf20` | yes | only turn 48 (60 s) | only turn 132 (60 s) | - |
| Soviet Steel | Cold War and after | 2026-12-29 | `4faedf20` | yes | only turn 28 (60 s) | only turn 59 (60 s) | - |
| Mafia | Modern and near future | 2026-12-29 | `4faedf20` | yes | only turn 42 (60 s) | only turn 81 (60 s) | - |
| Raging Dragon | Modern and near future | 2026-12-29 | `4faedf20` | yes | only turn 24 (60 s) | only turn 38 (60 s) | - |
| American Kingdoms | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 162 (60 s) | only turn 157 (60 s) | - |
| Battle of Zarklaw | Fictional | 2026-12-29 | `4faedf20` | no file | - | - | only fixes on the wiki, the scenario is on the forum |
| Battle of Zarklaw II | Fictional | 2026-12-29 | `4faedf20` | no file | - | - | only on the forum, behind its bot check |
| Bitterfrost II | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 130 (60 s) | only turn 100 (60 s) | - |
| Bitterfrost III - Darkest Aeon | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 137 (60 s) | only turn 132 (60 s) | - |
| Bitterfrost IV - Age Of The Warrior | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 42 (60 s) | only turn 37 (60 s) | - |
| Bitterfrost V - Thunder on the Tundra | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 113 (60 s) | only turn 124 (60 s) | - |
| Cruzan Colony | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 372 (60 s) | only turn 276 (60 s) | the other maps, TRANSPORT |
| Dalek Tyranny | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | only turn 101 (60 s) | the other maps |
| Escape from Sol v1.2 | Fictional | 2026-12-29 | `4faedf20` | no — No civilization has units or cities in this file | - | - | No civilization has units or cities in this file |
| Extermination | Fictional | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 49 (13 s) | yes — ended by its own event, turn 49 (6 s) | - |
| Lost Legions v1.1 | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 127 (60 s) | only turn 41 (60 s) | - |
| Midgard (Test of Time) | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | yes — no limit, stopped at turn 401 (52 s) | the other maps, DELAYPERFLAG, CHANGETERRAIN on other maps |
| Mordor | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 35 (60 s) | only turn 41 (60 s) | CHANGETERRAIN on other maps |
| Mordor (Extended Version) | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 2 maps, and the original's AI plays on all of them or not at all | only turn 59 (60 s) | the other maps, CHANGETERRAIN on other maps |
| Mordor (German Extended Version) | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 2 maps, and the original's AI plays on all of them or not at all | only turn 57 (60 s) | the other maps, CHANGETERRAIN on other maps |
| Mordor (German) | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 33 (60 s) | only turn 36 (60 s) | CHANGETERRAIN on other maps |
| Necrociv - The Rise of the Necromancer | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 2 maps, and the original's AI plays on all of them or not at all | yes — to its end, turn 300 (36 s) | the other maps, ENDGAMEOVERRIDE, TRANSPORT |
| SubWar | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 88 (60 s) | only turn 95 (60 s) | - |
| The Horror of Dracula | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | yes — no limit, stopped at turn 406 (39 s) | the other maps |
| The Lost Colony | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 295 (60 s) | only turn 233 (60 s) | the other maps, ENDGAMEOVERRIDE, TRANSPORT |
| The Time Threat Paradox (Time) | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | only turn 119 (60 s) | the other maps, TRANSPORT, CHANGETERRAIN on other maps |
| The Time Threat Paradox (Time2) | Fictional | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | only turn 57 (60 s) | the other maps, TRANSPORT, CHANGETERRAIN on other maps |
| War of the Ring v1.11 | Fictional | 2026-12-29 | `4faedf20` | no file | - | - | only on the forum, behind its bot check |
| Xarthage | Fictional | 2026-12-29 | `4faedf20` | yes | only turn 53 (60 s) | only turn 67 (60 s) | - |
| A Divided Nation - US Civil War | - | 2026-12-29 | `4faedf20` | no file | - | - | the page has no file (its text is another scenario's) |
| The Age of Reformation | - | 2026-12-29 | `4faedf20` | no file | - | - | only on the forum, behind its bot check |
| Ancient Steel | Ancient Ages | 2026-12-29 | `4faedf20` | yes | only turn 48 (60 s) | only turn 37 (60 s) | - |
| Battle of Alesia 52 BC | Ancient Ages | 2026-12-29 | `4faedf20` | no file | - | - | only on the forum, behind its bot check |
| Caesar's Gallic Wars | Ancient Ages | 2026-12-29 | `4faedf20` | yes | only turn 24 (60 s) | only turn 42 (60 s) | Lua |
| Cradle of Blood (COMPLETE) | Ancient Ages | 2026-12-29 | `4faedf20` | yes | only turn 46 (60 s) | only turn 43 (60 s) | - |
| Cradle of Blood (HEARTLAND) | Ancient Ages | 2026-12-29 | `4faedf20` | yes | only turn 49 (60 s) | only turn 34 (60 s) | - |
| Germanicus on the Rhine | Ancient Ages | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 53 (58 s) | yes — to its end, turn 53 (42 s) | - |
| Roman Civil Wars | Ancient Ages | 2026-12-29 | `4faedf20` | yes | only turn 114 (60 s) | only turn 106 (60 s) | - |
| Congo! | Atomic | 2026-12-29 | `4faedf20` | no file | - | - | no file on the wiki; the page of Great War of Africa has it |
| Great War of Africa (congo[C]) | Atomic | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 60 (32 s) | yes — to its end, turn 60 (45 s) | - |
| Great War of Africa (congo[R]) | Atomic | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 60 (32 s) | yes — to its end, turn 60 (38 s) | - |
| The Korean War (Alpha) | Atomic | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 38 (30 s) | yes — to its end, turn 38 (24 s) | - |
| The Korean War Redux | Atomic | 2026-12-29 | `4faedf20` | yes | only turn 15 (60 s) | only turn 33 (60 s) | - |
| The Korean War ToTPP | Atomic | 2026-12-29 | `4faedf20` | no file | - | - | the page has no file |
| The Yugoslav Wars v2.0 | Atomic | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 126 (46 s) | only turn 82 (60 s) | - |
| Vietnam 1965- 1975 | Atomic | 2026-12-29 | `4faedf20` | yes | no — it has 3 maps, and the original's AI plays on all of them or not at all | only turn 57 (60 s) | the other maps, CHANGETERRAIN on other maps |
| Iron Curtain v1.2 | Cold War | 2026-12-29 | `4faedf20` | yes | only turn 25 (60 s) | only turn 32 (60 s) | - |
| Six Days and Six Hours | Cold War | 2026-12-29 | `4faedf20` | yes | only turn 163 (60 s) | yes — to its end, turn 200 (51 s) | - |
| The Falklands War v2.1 | Cold War | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 12 (0 s) | yes — to its end, turn 12 (0 s) | - |
| Yom Kipur -Day of Treason v2.0 + Mod | Cold War | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 37 (19 s) | only turn 27 (62 s) | - |
| Alexandr.scn | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 150 (13 s) | yes — to its end, turn 150 (12 s) | - |
| ALIEN.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 150 (31 s) | yes — to its end, turn 150 (9 s) | - |
| apocalyp.scn | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 178 (60 s) | only turn 100 (60 s) | - |
| ATLANTIS.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 266 (60 s) | only turn 234 (60 s) | - |
| ATOLON.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 201 (11 s) | yes — to its end, turn 201 (7 s) | - |
| BATTLE.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 210 (60 s) | only turn 208 (60 s) | - |
| BEARS.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 375 (60 s) | only turn 341 (60 s) | - |
| BIO.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — no limit, stopped at turn 401 (44 s) | yes — no limit, stopped at turn 401 (24 s) | - |
| BRITAIN.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 72 (3 s) | yes — to its end, turn 72 (5 s) | - |
| civilwar.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 84 (15 s) | yes — to its end, turn 84 (12 s) | - |
| CROSCRES.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 189 (60 s) | only turn 97 (60 s) | - |
| crusades.scn | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 125 (17 s) | yes — to its end, turn 125 (38 s) | - |
| DINOSAUR.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 331 (52 s) | only turn 224 (60 s) | - |
| DISCOVER.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 170 (60 s) | only turn 194 (60 s) | - |
| EASTWIND.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 46 (18 s) | yes — to its end, turn 46 (24 s) | - |
| GULFWAR.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 50 (25 s) | yes — to its end, turn 50 (11 s) | - |
| HIDDEN.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 376 (60 s) | yes — to its end, turn 400 (41 s) | - |
| ICEPLNET.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 135 (60 s) | only turn 68 (60 s) | - |
| independ.scn | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 78 (6 s) | yes — to its end, turn 78 (15 s) | - |
| jihad.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 125 (27 s) | yes — to its end, turn 125 (36 s) | - |
| KESH.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 105 (60 s) | only turn 81 (60 s) | - |
| MAMMOTH.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 228 (60 s) | only turn 158 (60 s) | - |
| MARS.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 370 (60 s) | yes — to its end, turn 400 (23 s) | - |
| MIDGARD.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 258 (60 s) | only turn 202 (60 s) | - |
| MOM_JR.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 314 (6 s) | yes — no limit, stopped at turn 401 (6 s) | - |
| mongol.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 120 (22 s) | only turn 107 (60 s) | - |
| MOO_JR.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 230 (60 s) | only turn 224 (60 s) | - |
| napoleon.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 120 (27 s) | yes — to its end, turn 120 (58 s) | - |
| NEWWORLD.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 344 (60 s) | only turn 294 (60 s) | - |
| PARADISE.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 343 (58 s) | only turn 353 (60 s) | - |
| REBEL.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 200 (7 s) | yes — to its end, turn 200 (7 s) | - |
| ROME.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 250 (45 s) | yes — to its end, turn 250 (40 s) | - |
| SAMURAI.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 225 (28 s) | only turn 211 (60 s) | - |
| Santa.scn | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 373 (60 s) | only turn 356 (60 s) | - |
| USA2010.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 144 (60 s) | only turn 87 (60 s) | - |
| VERNE.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 170 (60 s) | only turn 156 (60 s) | - |
| WW1.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 66 (30 s) | yes — to its end, turn 66 (30 s) | - |
| WW79.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | only turn 57 (60 s) | only turn 48 (60 s) | - |
| WWII.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 46 (26 s) | yes — to its end, turn 46 (27 s) | - |
| X-COM.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 182 (28 s) | only turn 309 (60 s) | - |
| ZEUS.SCN | Multiplayer Gold | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 250 (26 s) | yes — to its end, turn 250 (34 s) | - |
| Sengoku Jidai v2.0 | Renaissance and early modern | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 120 (21 s) | yes — to its end, turn 120 (44 s) | - |
| The English Civil War v2.3 | Renaissance and early modern | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 77 (5 s) | yes — to its end, turn 77 (4 s) | - |
| The Habsburg Bid for Mastery v2.0 | Renaissance and early modern | 2026-12-29 | `4faedf20` | yes | only turn 214 (60 s) | only turn 264 (60 s) | - |
| The Italian Wars | Renaissance and early modern | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 200 (28 s) | yes — to its end, turn 200 (26 s) | - |
| The Spanish Armada v1.4 | Renaissance and early modern | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 61 (9 s) | yes — to its end, turn 61 (10 s) | - |
| The Thirty Years' War v2.3 | Renaissance and early modern | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 122 (34 s) | yes — to its end, turn 122 (44 s) | - |
| Battle of France 1944 | World War II | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 47 (35 s) | yes — to its end, turn 47 (40 s) | - |
| Battle of Iwo Jima 1945 | World War II | 2026-12-29 | `4faedf20` | yes | no — it has 3 maps, and the original's AI plays on all of them or not at all | yes — to its end, turn 27 (4 s) | the other maps, CHANGETERRAIN on other maps |
| Battle World War II | World War II | 2026-12-29 | `4faedf20` | yes | only turn 21 (60 s) | only turn 49 (60 s) | the other maps |
| Burma Campaign | World War II | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 23 (8 s) | yes — to its end, turn 68 (28 s) | - |
| Dictator II - Final Battle v2.1 | World War II | 2026-12-29 | `4faedf20` | yes | only turn 39 (60 s) | only turn 37 (60 s) | - |
| Dictator V | World War II | 2026-12-29 | `4faedf20` | yes | only turn 21 (60 s) | only turn 32 (60 s) | - |
| Dictator VI - Nations of Steel | World War II | 2026-12-29 | `4faedf20` | yes | only turn 18 (60 s) | only turn 19 (60 s) | - |
| Dictator VII v2 | World War II | 2026-12-29 | `4faedf20` | yes | only turn 31 (60 s) | only turn 26 (60 s) | - |
| Fortress Europe | World War II | 2026-12-29 | `4faedf20` | yes | only turn 11 (60 s) | only turn 15 (60 s) | - |
| Kyokujitsu beta (kbrink) | World War II | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | yes — to its end, turn 97 (33 s) | the other maps, TRANSPORT |
| Kyokujitsu beta (kjitsu) | World War II | 2026-12-29 | `4faedf20` | yes | no — it has 4 maps, and the original's AI plays on all of them or not at all | yes — to its end, turn 97 (33 s) | the other maps |
| Operation Market Garden | World War II | 2026-12-29 | `4faedf20` | yes | yes — to its end, turn 50 (19 s) | yes — to its end, turn 50 (18 s) | - |
| Operation Sea Lion | World War II | 2026-12-29 | `4faedf20` | yes | yes — ended by its own event, turn 10 (22 s) | only turn 11 (60 s) | - |
| The Eurasian Wars | World War II | 2026-12-29 | `4faedf20` | yes | only turn 30 (60 s) | only turn 43 (60 s) | - |
| The Spanish Civil War ToTPP | World War II | 2026-12-29 | `4faedf20` | yes | only turn 21 (60 s) | only turn 23 (60 s) | - |
| Total War 1941 - 1945 (TotalWar) | World War II | 2026-12-29 | `4faedf20` | yes | only turn 29 (60 s) | yes — to its end, turn 47 (50 s) | - |
| Total War 1941 - 1945 (TotalWar_BR) | World War II | 2026-12-29 | `4faedf20` | yes | only turn 28 (60 s) | yes — to its end, turn 47 (47 s) | - |
| Total War 1941 - 1945 (TotalWar_US) | World War II | 2026-12-29 | `4faedf20` | yes | only turn 26 (60 s) | yes — to its end, turn 47 (46 s) | - |
