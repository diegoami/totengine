# The original's windows and ours

Every window of the original beside what the clients have. 2026-12-28; a table only, nothing is built from it yet.

**How it was made.** The original: its menus (`Menu.txt`), the words of its windows (`Labels.txt`, numbers in brackets), its 610 boxes
that both stand in `Game.txt` and are named in the program, and for some windows the caller in `civ2.bak` (*static*). Nobody has compared them
on the original's screen for this table. Ours: seen in Hannibal, turn 1, in the browser; the boxes and messages read in the code. Of the
610 boxes 246 have their name in our code and 364 do not. That is no count of what is missing: many of the 364 belong to network games, the editor
and cheats, and some are done in our own words. "None found" means that a search of the code for the box and its words gave nothing.

**The words of the table.** *There*; *lacking*: there, but it says or does less; *missing*; *never*: cannot come up in this program.

## Windows

| Original | What it shows | Ours | State |
|---|---|---|---|
| **City** | resources with waste and corruption (71–78, 97–101), citizens, the squares, units supported and present, improvements, food | the same panels; waste and corruption are not shown | lacking |
| City: *Happy* (461) | the happiness of the citizens step by step, with what causes it | a panel with the steps | there |
| City: *Map* (460) | where the city's supported units stand | none | missing |
| **City: change production** (177–179, 354) | each item with its turns; units with attack, defence, moves and hit points; help for the item | names alone | **lacking** |
| City: a change of kind (`PRODCHANGE`) | asks before shields are lost | changes at once | missing |
| City: automatic production (`AUTOMODE`, `ADVICE`) | an advisor chooses | none | missing |
| **City Status F1** | cities with food, shields, trade and what they build | the same and more, sortable | there |
| **Defense Minister F2** (352–355) | statistics by unit type; a page of casualties | statistics; no casualties, the engine keeps none | lacking |
| **Foreign Minister F3** (153–165, 344; `REPORTFOREIGN`, `INTELLCITY`) | our power and reputation; each civ with embassy, attitude, treaty, government, treasury, advances, cities; an audience | the names and the treaty | **lacking** |
| Attitude F4, Trade F5 | the mood of each city; trade, upkeep, supply and demand | tables; no supply and demand there, but in the city | there |
| Science F6 (374–379) | advances, goal, turns to the next | the same | there |
| **Wonders F7** (`WONDERS`) | all wonders, in whose city, also those lost | one's own alone | **lacking** |
| **Top five F8** (348) | the five with their owners' names and their wonders | owners are numbers: "1", "6 (you)" | lacking |
| **Score F9** (411–422) | citizens, achievements, wonders, objectives; the total | a table of all civs; owners are numbers | lacking |
| **Demographics F11** (381–411) | 13 lines: approval, population, income, land area, literacy, disease, pollution, life expectancy ... with the rank | five lines of our own choice; owners are numbers | lacking |
| Spaceships F12 (`SPACESHIPS`, 206–221) | the ship, its parts, launch | none | missing; seldom in scenarios |
| Casualty Timeline Ctrl+D | the losses of all over time | none | missing |
| Tax rate | rates with their effect | the same, with locks | there |
| Find City | the list | the same | there |
| Research, goal, government | the choice, with help for each (`HELPON`) | the choice; help for research alone | there |
| **Civilopedia** (128–141, 667–678) | the text **and the figures**: cost, attack, defence, moves, what it needs, what it allows, what a ground yields | the text alone, from `Describe.txt`. In Hannibal the text is the ordinary game's ("Advanced Flight") | **lacking** |
| The panel of the unit | moves, home, terrain, stack | the same | there |
| Audience (`DIPLOMACYMENU`, `FAVORMENU`, `GIFTMENU`) | one asks for one: alliance, peace, tribute, withdrawal, exchange, maps, gifts of gold, advances and units | one answers their emissary; of oneself only peace | **lacking** |
| Historians (`HISTORIANS`, `HISTORYRANK`, `0x4705ef`) | now and then the civs in order of wealth, power ... | none | missing |
| End of the game: rating, hall of fame (420–422, 450) | the rating with a title, the table of past games | our own last screen with objectives and points; no hall of fame | lacking |
| Archaeologists after one's defeat (`ARCHAEOLOGISTS3`) | a scene | none | missing |
| Films of wonders and events | AVI | none (docs/sounds.md) | missing |
| **Throne room** (`0x43e790`) | | | **never**: the routine leaves at its first step (`0x43e7b5`) |
| **High council** (`0x4f42c0`) | | | **never**: the same (`0x4f42e5`), and no menu names it |

## Messages of the turn

The original has a box for each; most can be switched off (`MESSAGEOPTIONS`).

| Message | Ours | State |
|---|---|---|
| **Civil disorder in a city** (`DISORDER`), order restored (`RESTORED`) | the sound of the disorder alone. No words, and nothing says where; F1 has the city in orange | **missing** |
| "We love the king" day (`WELOVEKING`) | its music alone | missing |
| Food runs low (`FOODSHORTAGE`) | none | missing |
| Hunger, and the unit or people lost (`FAMINE0`) | "Rome starved" | lacking |
| A unit cannot be supported (`SUPPORT`) | "Unit 73 disbanded for support", a number | lacking |
| **An improvement sold because the treasury is empty** (`INHOCK`) | the engine sells it; I found no message | **missing** |
| A city needs an aqueduct to grow (`FURTHERGROWTH`) | in the city window alone | missing |
| Something is built; a wonder begun, finished, lost | in the list | there |
| Production moved on to a later unit (`UPGRADED`) | none found | missing |
| Another civ learns an advance (`CIVADVANCE`) | none | missing |
| A new order can be given now (`NEWFORTRESS`, `NEWRAILROAD` ...) | none | missing |
| A unit is promoted (`PROMOTED`) | the word "veteran" in the panel alone | missing |
| **A tired unit is to attack** (`FATIGUE`) | no question before the attack | **missing** |
| Enemies land near a city (`LANDING`) | none found | missing |
| "Withdraw your troops" (`ADMIRECITY`, `INTRUDERS`) | none, as the manual says | missing |
| Pollution, warming, meltdown, envoys, treaties, cities taken, civil war | in the list | there |

## Menus

| Menu | Not in ours |
|---|---|
| Game | Graphic Options, **City Report Options**, Game Profile; of the 11 Game Options seven: always wait at end of turn, **autosave each turn**, show enemy moves, no pause after them, fast piece slide, instant advice, tutorial |
| Kingdom, View, Orders | nothing but Arrange Windows and the two Layouts |
| Advisors | Chat with Kings (network), Casualty Timeline |
| World | Spaceships |
| Cheat, Map, editors | all of it. The editor makes scenarios and does not play them |
| Network games, hot seat, mail | all of it |

## Proposal: in what order a player of scenarios would miss them

1. **Messages of the turn**: disorder and order restored, food, hunger, what was sold or disbanded and where, each in the list with its city to click. A player of Hannibal loses a turn's work without knowing why. Small, for the engine knows it all.
2. **Production with figures**: turns, and attack / defence / moves / hit points of units; the question before shields are lost. In a scenario every unit is new.
3. **Civilopedia with the figures of the scenario's Rules**: cost, needs, allows, grounds and their resources. For the same reason.
4. **Names instead of numbers** in F8, F9 and F11, and all wonders in F7. A morning's work, and it looks unfinished now.
5. **Foreign Minister**: power and reputation, attitude, government, treasury, advances and cities where one has an embassy.
6. **Before the attack**: the question to a tired unit; and promotion.
7. **Autosave each turn, City Report Options.** The first saves tears; the second is needed once 1 speaks.
8. **An audience of one's own**: exchange, gifts, alliance, tribute. Large, and it touches rules: how a computer civ answers must be read in the program first.
9. Demographics as in the original; the city's waste and corruption; the map of supported units.
10. Casualties (the engine must keep them, and saved games with it), historians, rating and hall of fame.
11. Spaceships, films, automatic production, archaeologists.

1 to 7 change no rules, 1 perhaps the engine's notices. 8 and 10 do more.
