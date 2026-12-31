# The original's windows and ours

Every window of the original beside what the clients have. 2026-12-28; corrected on 2026-12-31 where the client showed something else ([comparison with OpenCiv2](tracks/fragments/openciv2-comparison.md)).

**How it was made.** The original: its menus (`Menu.txt`), the words of its windows (`Labels.txt`, numbers in brackets), its 610 boxes
that both stand in `Game.txt` and are named in the program, and for some windows the caller in `civ2.bak` (*static*). Nobody has compared them
on the original's screen for this table. Ours: seen in Hannibal, turn 1, in the browser; the boxes and messages read in the code. Of the
610 boxes 246 have their name in our code and 364 do not. That is no count of what is missing: many of the 364 belong to network games, the editor
and cheats, and some are done in our own words. "None found" means that a search of the code for the box and its words gave nothing.

**The words of the table.** *There*; *lacking*: there, but it says or does less; *missing*; *never*: cannot come up in this program.

## Windows

| Original | What it shows | Ours | State |
|---|---|---|---|
| Main menu (`MAINMENU`, `MAINMENU2` in `Game.txt`) | a list of ways to begin or go on, one line each | the start screen: the last game with its scenario's picture, the scenarios as cards, New Game, Load, Watch, Options. A design of ours, and not the original's; no Hall of Fame, no network | like it |
| Saving and loading | not looked at for this table | a name from the side and the date, and the saved games with scenario, side, date and age | there |
| **City** | resources with waste and corruption (71–78, 97–101), citizens, the squares, units supported and present, improvements, food | the same panels, with the rows of icons of the original's own rows (`0x4df300..0x4e0d20`, *static*) and a face for each citizen; what each figure is made of when the pointer rests on it is ours | there |
| City: *Happy* (461) | the happiness of the citizens step by step, with what causes it | a panel with the steps | there |
| City: *Map* (460) | where the city's supported units stand | none | missing |
| City: change production (177–179, 354) | each item with its turns; units with attack, defence, moves and hit points; help for the item; it begins at the present item (`0x4ec3ea`, *static*) | the same, with the cost and the kinds apart | there |
| City: a change of kind (`PRODCHANGE`) | asks before shields are lost | the same, and how many | there |
| City: automatic production (`AUTOMODE`, `ADVICE`) | an advisor chooses | none | missing |
| **City Status F1** | cities as pictures with food, shields, trade and what they build | the same on the original's picture, with more figures, sortable | there |
| **Defense Minister F2** (344–363) | statistics by unit type with pictures and abilities; a page of casualties, one's own and those that an embassy tells of | the same, and the support | there |
| Foreign Minister F3 (141–158, 336; `REPORTFOREIGN`, `INTELLCITY`) | our power and reputation; each civ in contact with its leader's title and name, attitude, treaty, treasury, and at the two lowest levels its army; an audience | the same but the size of the armies; the attitude where the original's AI plays, in scenarios too. The intelligence report is words alone | there |
| Attitude F4 (337) | each city with the faces of its citizens | the same, and in figures | there |
| Trade F5 (338, 364–369) | trade by city, the cost of each kind of building, the totals; on demand who supplies and demands a commodity | the same; supply and demand by city, not by commodity | there |
| Science F6 (374–379) | the project with its flasks, turns to a discovery, all advances with their icons, the goal | the same, and what can be taken up next. The original's second colour for the advances one was first to discover is not there: the engine does not keep who was first | there |
| Wonders F7 (`WONDERS`) | all wonders by age with picture, city and owner, also those lost; it says nothing of those out of date (`0x427ecb`, *static*: no question about an advance in it) | the same | there |
| Top five F8 (341) | the five with their owners' names, their citizens and wonders as pictures; chosen by size, mood and wonders (`0x42954b`, *native*) | the same | there |
| **Score F9** (403–411, 433–439) | citizens and wonders as pictures, each part of the score, the total; by objectives how many there are, whose, what each outcome needs and which it would be now | the same; a second page of ours compares all civs | there |
| **Demographics F11** (373–402) | 13 lines with the rank, and the best other where an embassy tells (`0x429d77`, *native*) | the same | there |
| Spaceships F12 (`SPACESHIPS`, 206–221) | the ship as a picture and in figures, its parts, the launch, everybody's ship | the same, without the films | there |
| Casualty Timeline Ctrl+D | the losses of all over time | none | missing |
| Tax rate | rates with their effect | the same, with locks | there |
| Find City | the list, with "OBJECTIVE" at a city that counts (`0x40bc28`, *static*) | the same, and whose the city is | there |
| Research, goal, government | the choice, with help for each (`HELPON`) | the choice; help for research alone | there |
| Civilopedia (128–141, 667–678) | the text and the figures: cost, attack, defence, moves, what it needs, what it allows, what a ground yields | the same, by the Rules in force, with pictures and links from page to page | there |
| The panel of the unit | moves, home, terrain, stack | the same, and more of our own: attack and defence where the unit stands with their parts, health, firepower, abilities, the way of a Go To, its load; the ground's yield, defence and owner; the stack as pictures | there |
| Audience (`DIPLOMACYMENU`, `FAVORMENU`, `GIFTMENU`) | one asks for one: alliance, peace, tribute, withdrawal, exchange, maps, gifts of gold, advances and units | the same against the original's opponents, in a scenario where its author allows it, without the exchange of maps; elsewhere the offer of peace | like it, but maps |
| Historians (`HISTORIANS`, `HISTORYRANK`, `0x4705ef`) | now and then the civs in order of wealth, power ... | none | missing |
| End of the game: rating, hall of fame (420–422, 450) | the rating with a title, the table of past games | our own last screen with objectives and points, after retiring also the rating with its title; no hall of fame | lacking |
| Archaeologists after one's defeat (`ARCHAEOLOGISTS3`) | a scene | none | missing |
| Films of wonders and events | AVI | none (docs/sounds.md) | missing |
| **Throne room** (`0x43e790`) | | | **never**: the routine leaves at its first step (`0x43e7b5`) |
| **High council** (`0x4f42c0`) | | | **never**: the same (`0x4f42e5`), and no menu names it |

## Messages of the turn

The original has a box for each; most can be switched off (`MESSAGEOPTIONS`).

| Message | Ours | State |
|---|---|---|
| Civil disorder in a city (`DISORDER`), order restored (`RESTORED`) | in the list, with the city to click | there |
| "We love the king" day (`WELOVEKING`), and its end | the same | there |
| Food runs low (`FOODSHORTAGE`) | the same | there |
| Hunger, and the unit, people or food route lost (`FAMINE0` to `FAMINE2`) | the same | there |
| A unit cannot be supported (`SUPPORT`) | the same | there |
| An improvement sold because the treasury is empty (`INHOCK`) | the same | there |
| Hunger, disorder, a limit to growth, nothing left to build: before it happens | nothing in the original but three turns of falling stores (`FOODSHORTAGE`); in the list | an addition of ours |
| Settlers in a city that is too large for them (`ONLY10`) | the box, in the original's words | there |
| A city needs an aqueduct to grow (`FURTHERGROWTH`) | the same, also at the size where the original opens a tutorial page | there |
| Something is built; a wonder begun, finished, lost | in the list; a wonder finished has a box with a picture | there |
| Production moved on to a later unit (`UPGRADED`) | none found | missing |
| Another civ learns an advance (`CIVADVANCE`) | none | missing |
| A new order can be given now (`NEWFORTRESS`, `NEWRAILROAD` ...) | none | missing |
| A unit is promoted (`PROMOTED`) | in the list, with its place to click, and at the square after the battle | there |
| A battle (`0x541425`) | round by round on the map, then what happened at its square, then in the messages; [battles](tracks/fragments/battles.md) | there |
| A tired unit is to attack (`FATIGUE`) | asked in the attack's own box | there |
| Enemies land near a city (`LANDING`) | none found | missing |
| "Withdraw your troops" (`ADMIRECITY`, `INTRUDERS`, `VIOLATOR`) | the same, with the units and where they would go, in new games against the original's AI | there |
| Pollution, warming, meltdown, envoys, treaties | in the list | there |
| Cities taken (`CITYCAPTURE`, with picture 70 or 71, `0x4c558f`, *static*), civil war (`SCHISM`), a people destroyed (`DESTROYED`) | in the list, and a box with a picture for one's own cities, civil war and the end of a people | there |

## Menus

| Menu | Not in ours |
|---|---|
| Game | Game Profile; three of the four Graphic Options, which mean nothing here; two of the City Report Options (invalid build instructions, "Zoom-to-City"); of the 11 Game Options one, instant advice |
| Kingdom, View, Orders | nothing but Arrange Windows and the two Layouts |
| Advisors | Chat with Kings (network), Casualty Timeline |
| World | nothing (Spaceships are there) |
| Cheat, Map, editors | all of it. The editor makes scenarios and does not play them |
| Network games, hot seat, mail | all of it |

## Proposal: in what order a player of scenarios would miss them

1. **Messages of the turn**: done (`docs/tracks/fragments/city-told.md`).
2. **Production with figures**, and the question before shields are lost: done (`docs/tracks/fragments/figures.md`).
3. **Civilopedia with the figures of the scenario's Rules**: done with 2.
4. **Names instead of numbers** in F8, F9 and F11, and all wonders in F7: done with 1.
5. **Foreign Minister**: done (`docs/tracks/fragments/minister-and-saves.md`).
6. **Before the attack**, the question to a tired unit, and promotion: done with 5.
7. **Autosave each turn, City Report Options**: done with 5.
8. **An audience of one's own**: exchange, gifts, alliance, tribute. Large, and it touches rules: how a computer civ answers must be read in the program first. Plan: `docs/tracks/audience-plan.md`.
9. Demographics as in the original: done (`docs/tracks/fragments/report-windows.md`); the city's waste and corruption: done (`docs/tracks/fragments/city-window.md`); the map of supported units.
10. Historians, rating and hall of fame.
11. Films, automatic production, archaeologists.

1 to 7 change no rules, 1 perhaps the engine's notices. 8 and 10 do more.
