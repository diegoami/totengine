# Changelog

All notable changes to ToTEngine. The format follows Keep a Changelog; releases
are tags `vX.Y.Z` gated by the [milestone review](docs/milestone-review.md).

## [Unreleased]

### Added

- **Eight partners on easier levels**, for sides that won nothing, or hardly ever, on Prince: the Axis of World War II (21 of 24 fresh games on Chieftain),
  the British of The American Revolution (24, Chieftain), the Spanish of The Spanish Armada (18, Chieftain), the Congolese (15) and the Rwandans (21, both
  Chieftain), the Francs of The Fall of Rome (19, Chieftain), the Boers (17, Warlord) and the Argentinians of the Falklands War (19, Warlord). Without an
  order none of them wins. The page names the level and begins on it; a partner on Prince goes before one on an easier level.
- **The Rise of Rome by peace and wonders**: the Seleucids win 24 of 24 fresh games on Prince, all decisive (their older program 16 on the same games), and the
  Macedonians, who had no partner, 19 of 24. The program asks everybody for peace and its caravans now reach the wonders (`docs/play/rise-of-rome/judged-peace.md`).
- **A partner for the Romans in The Rise of Rome**: 15 of 24 fresh games won on Prince, where the standard AI and a seat without orders won none
  (`docs/play/rise-of-rome/judged-romans.md`).
- **Three better AIs beside you** (quiet, no gold: below half of the games): the Japanese in East Wind, Rain 9 of 24 (standard AI 0), the West Romans in the
  Vandals' version of The Fall of Rome 10 of 24 (4), the Byzantines in Jihad 8 of 24 (6). The British in the American Revolution and the Revolutionaries of
  `HIDDEN.SCN` found no partner (`docs/play/nearest-sides-2/`).
- **A partner that wins standard games.** "Begin with the AI partner" on the page of a new game: a program that won 35 of 48 fresh games by spaceship, where
  the standard AI won none (Original Game, normal map, five civilizations, Prince, Restless Tribes, any people). It spreads fast, builds roads and libraries,
  changes its government, learns towards the spaceship and flies home. With other settings the page says what it was tested with (`docs/play/standard-games.md`).
- **Every new game is recorded** from its first turn, of all four kinds, with or without a partner, as games of scenarios are; `--replay` shows it again.
- Results of the standard AI for about 80 scenarios of the Scenario League.
- **Ancient Empires 1200 BC has one AI for five sides**, far better than the standard AI on 24 fresh games each on Prince: Babylonians 21.9 points against 6.2,
  Egyptians 20.2 against 9.4, Sea Peoples 17.6 against 8.0, Assyrians 11.9 against 0.6, Greeks 6.2 against 4.4. A victory needs 30, which one game of 120
  reached: so no gold, and the page says so. Sides that such an AI knows are marked with ◇.
- **A better AI for the Vandals** of The Fall of Rome's version made for them: 8 of 24 test games won on Prince, the standard AI 1. Too few for gold, so the page
  offers it quietly and says so.
- **Ten more sides have a partner, in six more scenarios**: The Great War (Russians 24 of 24 test games won on Prince, French 18), Zeus (The Believers 24, Cowards
  20), Hidden (G-Philes 20, Paranoids 19), WW79 (West Europeans 18), The Mongol Horde (Turks 16), East Wind (Americans 15), and the Huns in The Fall of Rome's
  Byzantine version (24). It is the standard AI itself; each was compared with a seat that only ends its turns on the same games, and five sides that win
  as often without an order were left out (`docs/play/standard-partners.md`).
- **The Americans of The American Revolution have a partner**: 23 of 24 test games won on Prince, the standard AI alone 14, a seat without an order 5. It is the
  standard AI with guards in the cities that count. A scenario's page opens with the side whose partner wins most.
- **Two more partners in The Rise of Rome**: the Seleucids, 17 of 24 test games won on Prince, and the Carthaginians, 12 of 24; the standard AI alone and a seat
  without any order win none of the same. With the Ptolemies three sides of that scenario have a partner.
- New common fixes in the library: `muster` gathers the attackers of a side before they march, `stay_in` keeps an army alive in the first turns.
- **A partner for the French of The American Revolution**, 14 of 24 test games won on Prince; who only ends the turns wins 8 of the same. It is the standard AI
  itself. The Iroquois win 21 of 24 with it and 23 without an order: that is said, and is no partner. Gold is for a side whose orders win something.
- **Every scenario has a result of the standard AI** on its card: 68 scenario files of Test of Time, Multiplayer Gold and the Scenario League, every side,
  on Prince (`docs/play/standard.md`, with the list of those nearest to a win).
- A partner's tests under the same conditions are shown with their sum. The clients can hold a partner for each side of a scenario, and a quiet card for one
  that is better than the standard AI without winning half of its games.
- Prompts for playing sessions in `docs/play/prompts/`.
- **The standard AI beside you, in every game**: "Play with the standard AI beside you" on a scenario's page where no partner is known, "Begin with the
  standard AI beside you" on the page of a new game, and the switch "AI plays for me" and the plan of the day in every game of your own. In standard games it
  sees only what you see.
- **Results on the cards of the scenarios**, also where nobody wins: points reached of the points needed, victories, draws and defeats, from your own seat
  where that was counted.
- Sample units in the list "Whose pictures". A new common fix, `finish_wonders`, and two pages on the points that are missing in World War II and The
  American Revolution (`docs/play/missing-points/`).
- **A fifth AI partner: the Ptolemaic Greeks of The Rise of Rome**, 14 of 24 test games won on Prince. Its plan to read says too how it fails.
- **A modpack's pictures for a scenario**: "Pictures" on the scenario's page. The rules, the game and its records stay the author's.
- An attack that the partner makes although defeat is almost certain is called a sacrifice, and "About the partner" gives the figures with and without.
- Programs are told where the wonders are in scenarios where each is a point; the common fixes count them. `take_objectives` and
  `tools/player/holding.py` are new in the library.
- Rounds on large worlds compute about three times as fast, with the same play.
- **The last choices of a new game**, as in the original. "Custom" in the box of the tribes makes a tribe of your own: its people, its adjective and its
  leaders' titles. "Select Computer Opponents" lets you choose each opponent's tribe. "Accelerated Startup" begins on turn 21 or 41, with cities,
  advances, units and worked ground.
- **Keep your armies off your neighbours' land.** In new games the original's AI notices your troops near its cities while you are at peace: it warns
  you, then demands that they leave. Yes sends them to your nearest city, no means war. The box says which unit would go where.
- **A neighbour's lone Diplomat or Spy** near a city of yours can be sent home, instead of attacked. In new games.
- **Play together with a program that knows the scenario**: with the West Romans of The Fall of Rome, the British of the Falklands War and the
  Carthaginians of Hannibal. A program proposes its orders with their reasons, with an arrow on the map and the chance of an attack. You say yes or
  no, say yes to all of a kind for the turn, play by hand and give control back, or let it play on until something matters. It never ends your turn by
  itself. [How it is played](docs/play/together.md). Needs Python 3.
- **The plan of the day**: each turn begins with a list of all that the program would do, with odds and reasons, and of every unit that stays. You tick
  what is to be done, or take a unit or a city over yourself. **Shift+L** makes a new one.
- **Who knows this scenario**: the scenario's page marks the sides that a program knows with ♦ and tells of each program how often it has won and under
  which conditions. Read its plan, play with it, or watch it play and take over at any key.
- At the end of a scenario with objectives the result is told for your own side first: "For you: Decisive Victory".
- **Every game of a scenario is recorded**, with a program or without: who gave each order, what you refused, and your remarks. **Game > Save the Record
  of This Game** says where the file lies; it can be watched again on the map and handed on to make the program better.
- **Emissaries in scenarios.** Against the original's AI you can send an emissary (F3) in a scenario too, unless its author forbids you to talk to
  that civilization; F3 then says so. It also shows the others' moods.
- **Barbarian aircraft, missiles and warships** that a scenario brings act as in the original: they hunt, bomb and fly home. Before, they rested.
  In new games.
- **Warnings in time**, an addition of ours. As your turn begins, the list of events says what the next turn will bring your cities if nothing changes: which runs out of food now, which will starve or fall into disorder, which could grow but for an aqueduct or a sewer, and which finishes something with nothing to build after it. A click leads to the city. The game's own rules are asked, not a guess. "Warn of what the next turn brings the cities" in Game Options turns it off.
- **Settlers and Engineers can join a city**, as in the original: **B** in it, or Orders > Join City. The city has one citizen more and the unit is gone. It works only below the size that needs an aqueduct (8 in the usual rules). A city that is not yours takes them too, after a question. Programs that play a seat have it as `join_city`.
- **A recorded game names the edition of its scenario.** If you watch a record and have other files under the same name, ToTEngine says which part
  differs, the rules or the events for example, and asks whether to show it all the same. Before, such a game just broke off somewhere.
- **A larger map of the world** at the top of the right column, in place of the small disc. Each town is one square in its owner's colour; small signs
  below show or hide towns, armies, fleets, objectives, lands, roads and resources. Drag its lower edge, fold it, or open it large with the names
  of the towns (**Shift+W**); a click takes you there.
- **Why the standard AI does not win**: `tools/player/why_lost.py` prints for a scenario and a side which objectives were lost, when and to whom, which
  were never attacked, and how many soldiers and how much gold lay idle ([how to read it](docs/play/why-lost.md)).
- **The page of a scenario** is new and fills the window: play together with an AI partner that knows the scenario, with the number of test games it
  has won, play alone, or watch. Each button begins at once. Your side and the settings stand below with the author's values.
- **The start screen has a scroll bar** and sorts the scenarios by when they were played last, by the time in which they play, or by name. Those with
  an AI partner come first and say how often it has won. Dates before Christ say so, and several versions of one scenario share a card.
- **What the standard AI achieves** stands on each counted scenario's card and page: how many of 12 games it won or drew with the side the scenario is
  made for, and with the others too. The start screen can sort by it.
- **The program plays by itself**: beside a program that knows the scenario, the switch "AI plays for me" lets it play this turn, until something
  important, or until you stop it. "Configure autoplay" says what it stops for. The plan of the day can be closed, made a strip and sized.
- **The panel at the right says what happens**, in every game: our moves and the others' with the odds before a fight and its result, the keys of a
  recorder with one pace for both sides, and one list with a scroll bar. The map has no words on it any more.
- **Pictures for great news** can be shown for a moment only, or not at all.
- **Six colour schemes**: Dark, Parchment, Light grey, Stone, Night blue and High contrast, under "Colours…" in the Game Options and in the start
  screen's Options. The letters are measured against their ground in every new one.
- **The standard AI can lead your side, corrected by a short file of tweaks** ([how to write one](docs/play/protocol.md)): "two soldiers stay in Carthage,
  take Saguntum first, keep 300 gold". Common remedies stand ready in a library, `tools/player/try_fixes.py` plays the same games with and without each,
  and [a table](docs/play/common-fixes.md) says what helped where. [What each level gives the computer](docs/play/levels.md) is written down.
- **Extended Original, Science Fiction and Fantasy** begin from the page of a new game, each with its own rules, peoples, pictures, sounds, events and
  worlds: two worlds, four and four. The further worlds are made as the original makes them.
- **Modpacks**: put a folder or a ZIP into "Mods" beside your saved games, and the page of a new game shows it with its name, its maker and what it
  changes. Your installation is never written to, and no program of a modpack is run. Saved games name their modpack.
- **The Original game's own event**: late in the game the fifth future advance may win it, as in the original. In new games.
- **A fourth AI partner: the Confederates of The American Civil War**, 24 of 24 test games won on Prince. It is the standard AI, corrected by three common
  remedies: it guards the towns that count, spends its gold and keeps the towns calm. Where a partner was tested on another level than the author's, the
  scenario's page opens on the partner's and says so.
- **Partners and the AI's figures are found in a folder of any name**, by what the scenario is.
- **The Rise of Rome is solved on Prince**: the Ptolemies, led by the standard AI with wonders, walls and guards, won 14 of 24 fresh games, the standard AI
  alone none of them (`docs/play/rise-of-rome/prince-judged.md`). `tools/player/wonder_points.py` is for every scenario in which wonders are points.
- Every game computes faster, and a program in a person's seat needs a third to a half less time; the play is the same.

### Fixed

- **Go To into an empty enemy city takes it**, as the original does. The unit had walked in and the city had stayed the enemy's. Under a treaty it stops
  beside the city. In new games; recordings go on as they were.
- The results on the scenarios' cards are those of the standard AI that changes its government.
- A scenario whose peoples all begin on its second or third map can be watched by the tools, as in the clients.
- **The standard AI beside you changes its government**, as the original's does: it never did, and stayed a Despotism to the end. Partners tested without this
  play on as they were tested.
- What a battle leaves in the list, and warnings, follow the colour scheme.
- The buttons of the recorder and the answers of the panel stand still while the AI plays: they moved with every attack. The newest message is always there.
- The partner's reasons and "Movement left" can be read in the light colour schemes.
- The desktop window draws only when something changes: about a tenth of a processor core while nothing happens, half a core before.
- A game no longer stops taking orders after 100,000 of them, which a long game led by an AI could reach.
- A recorded game of a scenario with several starts can be shown again, also from a folder with another name. Long figures of units no longer lie on other
  words in the list of what a city can build.
- The partner no longer fails when a scenario asks for the first research before the first day.
- The science panel and the Science Advisor name the same science a turn.
- **The Game menu opens with the mouse while a question must be answered**, to save before the answer; only F10 did. A click beside such a question no
  longer promises that Esc puts it aside.
- **A crash in scenarios of objectives**: when a foreign city you had seen was destroyed and stood last in the game's list of cities, the program
  ended. It came after 0.31.0.
- The words of the desktop client stood three to four pixels too low in their buttons, tabs and rows; they stand where the browser puts them now.
- Labels of low keys no longer reach over their edge, as PgUp and PgDn in the city window and the names in Choose production.
- The line at the bottom no longer runs into the list of events.
- The Orders menu says "Join City" to settlers in a city only, as in the original; a soldier there reads "Build New City", in grey.
- **You can build ships and aircraft.** The list of production left them out, although the game had long known them; only the computer players built any. Ships are offered in cities by open water, as in the original.
- **Productivity and land in Demographics (F11)**: productivity counts trade before corruption, as in the original, and your land has the tiles that your cities work from the first turn on. In The Fall of Rome the West Romans begin with 52 and 1,004,000, where it said 49 and 933,000.
- **Reports open while a choice is still to be made**, as that of the next advance. The menus Advisors and World seemed dead then: they said why only in the line at the bottom.
- The arrows `<` and `>` in the top bar are gone. They scrolled the map a little; in the original they go from map to map, for which there is a key at the overview.

### Changed

- **New Game is one page** with every setting and its value, and one button that begins. A click on a setting opens the original's box for it.
- **The original's AI plays against you in a new game** unless you choose ToTEngine's own, as in a scenario.
- **The plan of the day stands much sooner in the window**: The Fall of Rome's first list after 5.6 seconds where it took 17, loading included.
- **Each civilization's cities are worked as its turn begins**, as in the original, and no longer all at the round's end. A scenario therefore begins with
  your cities already worked once, and what you buy in its last turn is not built any more; the game says so. In new games.
- **A city without open water builds no ships**, as in the original. In new games.
- **The West Roman program is better**: 21 of 24 fresh games won, 19 of them decisively, where the older one won 14. It keeps its soldiers off its
  neighbours' land, goes into empty cities that are in danger, buys more cities back, and has a new plan for the last twenty turns.
- The plan of the day stands sooner late in Hannibal: the programs remember the ways they have searched, about 40% less thinking. They play the same games.
- The turns of large scenarios are faster again: what every unit sees costs 5% where it cost 21% (measured in The Fall of Rome).
- **The Civilopedia has pictures and links.** Every page shows its unit, improvement, wonder, advance or ground from your installation. What a thing needs, allows, replaces or becomes are links, by click or by Tab and Enter, and Esc comes back page by page. A unit's page says what it can do and until when it is built. The window is as wide as the reports, with 42 names at once instead of 12, in alphabetical order or as in the rules (O). The menu opens each of its seven parts, as in the original.
- **The report windows look as in the original.** F1 to F9 and F11 share one wide window with a tab for each report, and behind the rows stands the dark picture that Test of Time has for that report, from your installation. City Status has the cities, their food, shields and trade and what they build as pictures. Wonders of the World is grouped by age, each wonder with its picture and in the colour of its owner, lost ones dim and struck through. The Science Advisor shows all advances you know, page by page with the icon of their kind, the flasks gathered so far and how often a discovery comes. A click on a city opens it. The Defense Minister has the units' pictures with their special abilities, and the casualties on a page of their own, with those of the civs you have an embassy with. The Attitude Advisor shows every citizen's face, the Trade Advisor what each kind of building costs you, and on a second page what your cities supply and demand. The Foreign Minister names the leaders with their titles, each in the colour of their people. Without an installation the windows stand on plain stone.
- **Demographics (F11) are the original's**: approval, population, GNP, goods, land, literacy, disease, pollution, life expectancy, family size, military service, income and productivity, each with your rank, and whose the best is where an embassy tells. Before, there were five lines of our own.
- **The top five cities (F8) are chosen as in the original**: by size, happy and unhappy citizens, and ten for each wonder. Before, size alone counted. The window shows the citizens and the wonders as pictures.
- **Civilization Score (F9) is your own score**, with your citizens, your wonders and every part of it. In a scenario that decides by objectives it says how many there are, how many are yours, what each victory and defeat needs and how you stand. The table of all civilizations is the second page (V), and it tells the figures of others only where you have an embassy.
- In reports without cities, Enter closes the window.
- **Objectives are marked.** In a scenario that objectives decide, the city's window, Find City and City Status (F1) say "Objective", or "Objective x3" where a city counts for more, with its wonders where they count. Find City says whose the city is, too, and on the map a gold sign stands beside its name. Of cities you do not know nothing is told, and of others what you saw last.
- **The city's window has the original's rows of icons**: food, trade, tax, luxuries, science and shields, with surplus or hunger, support, waste and corruption, which were not told before. Every citizen has a face that shows the mood, and a specialist's face is clicked to change the work. Food and shields fill boxes with icons. Units supported and present stand there with their pictures, their home or place and their order, improvements with their pictures, seven to a page instead of five; the mouse wheel leafs on. The mood is shown step by step in faces. On a wide screen the improvements stand beside the units, always in view, and the map stays visible around the window, darkened.
- **Where does this number come from?** Rest the pointer on a figure in the city's window, and a box tells what it is made of: squares, trade routes, distance to the capital, buildings, wonders, units.
- **Choosing what to build shows what one needs to know**: pictures, the cost in shields and the turns of everything, attack, defence and moves of units, and with H the Civilopedia's page. Units, improvements and wonders stand apart in the original's order, and the list begins at what is built now. The list shows 19 things at once.
- **A city you found opens its window at once**, as in the original.
- **Units have names, not numbers.** Lists and tooltips show each unit's picture, name, veteran mark, home city, order and moves; "#62" and "moves 15" are gone. All units of a square can be chosen: the panel shows two and leads to the list of all. The panel tells the home city of the unit in hand.
- **The Orders menu greys what the unit in hand cannot do** and says why; outside a city it says "Go Home To Nearest City".
- **Answers are sentences** that say why: "The unit cannot go there: the ground, the coast or another people's units bar the way" for "move refused", and so for every refusal. After retiring, the panel says so and no longer "scenario event".
- **Type the first letters** in Find City, Go To and the airlift's list to go to a city.
- **Great news has a box with a picture** from your installation: a city lost or taken, a wonder finished, a civil war, a people destroyed. Several of a kind stand in one box, and it can show the place. Game Options > "Pictures for great news" turns the boxes off; the list of events tells everything as before.
- The tooltips of the map name the people whose a city or a unit is; before, they said "civ 2".
- **Leaders have their own titles**, as in the original: the Huns' Rugila is a warlord and West Rome's ruler an emperor under the same monarchy, by the leader's row in the rules or the scenario's file.

### Clients

- **The top bar tells much more, first of all the strength of the unit in hand**: attack and defence as they are where it stands, with the ground, a river, walls, its experience and its orders counted in, and every part of them where the pointer rests; its moves, health, firepower, abilities, order, home, fuel, the way of its Go To and what it carries, beside a larger picture. Then the ground with what it yields and adds to the defence and whose land it is, and all units of the square as pictures, to take in hand by a click. Your realm has the income of a turn and the turns to the next advance, and in scenarios the objectives held, what the next better result needs and the turns left. The overview is larger. The names of the unit and the ground open their pages of the Civilopedia. Of foreign units it says only what one can see.
- **"End turn" is always in the top bar** and says how many units still wait.
- **A new start screen.** The game you played last stands large above, with the picture of its scenario, your side, the date and the objectives you hold: **Continue** goes on, **Begin anew** starts it again. Below stand your scenarios as cards with their pictures and their own names, those played last first; type to search. New Game, Load, Watch and Options stand at the top right. What the first form asked for is under Options, and the boxes of a new game are as large as their words, each with a picture. Without an installation the screen asks for its folder. All of it works with the keys alone.
- **Scenarios begin against the original's AI.** It negotiates, sends emissaries and may see the whole map, as in the original. ToTEngine's own opponents are one click away under the scenario's options, and what you choose is offered again next time. Where the original's AI cannot play a scenario, ToTEngine's own takes its place and the page says why. New worlds and watched games are as before.
- **Saving proposes a name** from your side and the date and shows what is saved already. **Loading** names each game's scenario, side, date and when it was saved, the newest first; games of another version are shown and not offered.
- After the end of a game **Esc** goes back to the start screen.
- **Open Scenario** during a game lists the scenarios by their names and dates, those played last first. "Save pending choice" and "Load checkpoint" are called **Save game** and **Load game**.
- The files a scenario can begin from, as the eight of The Fall of Rome, are chosen on its page. The button of its options says who plays against you.
- In the desktop client small letters stand closer, as they should: lines were up to a seventh too wide and ran over what stood beside them.
- **You see your battles.** When you attack, are attacked, or a battle happens in your sight, the attacker moves toward the enemy, and round by round the bar of whoever is hit grows shorter under an explosion, until one falls. Then for some seconds it stands at the square who won, how much is left of the winner, what fell with the loser and whether the winner is a veteran now; the same stands in the messages. Aircraft, missiles, ships and bombardment too, and a nuclear strike has its cloud. A click, Esc, Enter or the space bar skips a battle and gives no order. "Show battles blow by blow" in Game Options leaves only the words.
- **An attack goes ahead at once.** Our own question before every attack, and before an undefended city is taken, is gone. Only what the original asks is asked, in its words and in a small box beside the unit: whether a tired unit shall fight, and whether a treaty shall be broken. "Ask before every attack" in Game Options brings the old way back.
- **The odds before an attack**, an addition of ours: rest the pointer on an enemy beside your selected unit, or go there with the keys, and a small panel tells the chance to win, both strengths, every modifier by name with its per cent, and what the winner is likely to keep. It stands in the boxes that ask too. What you cannot see it does not tell: who defends a city, and whether a unit is fortified. "Show the odds before an attack" in Game Options turns it off.
- **Your own units slide to the next square**; "Fast piece slide" makes that and the battles quicker.
- **The mouse moves the map**: drag it with the right or the middle button, or with the left one from anywhere but the selected unit; the wheel zooms where the pointer is, with Shift it moves the map, and a drag on the round overview takes the view along. In play, in Viewing Pieces, beside an open box and in watched games. The original's Go To by dragging now begins on the selected unit; before, it began anywhere.
- **The right button** marks a square, centres it and lists every unit seen on it with its picture, order, home and strength; a click takes one of yours in hand. The middle button centres.
- **One click opens your city**; beside a waiting unit it is the unit's step into it, as in the original. A click on a far square centres it instead of being refused.
- **A larger window shows more land**, not the same land larger, and the map is drawn up to the edges of its window, with parts of tiles.
- The map stays when the next unit stands well inside of it. C centres the marked square in Viewing Pieces, centring means the middle of the visible map, and the zoom keys keep that middle.
- A Go To's way and its number of turns are shown from the start; the switch stays under Settings.
- **Scroll bars** at the map's right and lower edge show which part of the world is in view, to drag and to click; on a round world the lower one goes round. Alt and the wheel move the map up and down.
- **The top bar and the side bar can be made larger or smaller** by dragging their borders; a double click gives the usual size back. Both clients keep the sizes.
- **The map alone** (Shift+H, or View): both bars go away, and one line below the map keeps the waiting unit, the news and the end of the turn.
- Dragging the map on the desktop is about twice as fast.
- In the desktop client's text fields the cursor stands behind the last letter with every font.
- **More Game Options**: let a turn end by itself after the last unit, watch the others' moves in your sight on the map (with or without a pause, slow or fast), lessons for beginners, and the Civilopedia's page for each new advance.
- **More choices for a new game**: Simplified Combat, Flat World and Don't Restart Eliminated Players, and a world of your own size (Custom: 20 to 250 each way, 1,000 to 10,000 squares).

### Rules

- **Units with extended sight see two squares far**, as aircraft, most warships, forts and scouts do in the original: from the air everything, on land and at sea what is of their own kind. In new games, for you and for the computer players; recorded games replay as they went (#1014).
- **Submarines are hidden** from those who cannot find them. A ship that runs into one stops, and has found it.
- **The edges of a flat world do not meet.** In new games on flat worlds, as most scenarios are, cities and units at one edge no longer see or work the opposite edge. Recorded games replay as they went.
- With Simplified Combat one round decides a battle, as in the original; it was fought to the death. No scenario known here uses it.

## [0.31.0] — Scenarios play as they are meant to — 2026-12-30

### Added

- **Lead a scenario under your own name**: before a scenario begins you choose your leader's name and whether a man or a woman, as in the original; the ruler's title goes with it, and the reports name both.
- **Choose a scenario's difficulty and barbarians**: the box before a scenario begins offers both, with the author's levels chosen beforehand, for playing and for watching; the barbarians' is an addition of ours. The game, its last screen and every recorded game say at which levels it was played. A save of a game at other levels cannot be read by an older ToTEngine; all others are as before.
- **More than 100 advances.** Scenarios made for ToTPP with up to 253 advances can be played, by you and by the computer players, and their Lua scripts know all of them. An advance that a scenario's rules misspell no longer keeps the computers from playing it.
- **Send an emissary.** Against the original's AI you can begin a talk yourself from the Foreign Minister (F3): ask for peace, an alliance, tribute or that troops withdraw, end an alliance, give an advance, gold or a unit, exchange knowledge, or pay for a war against another.
- **A new game without spaceships.** Under the barbarians' activity in New game… you can turn on the original's "Bloodlust (No spaceships allowed)". In scenarios whose authors left the space race out, as The Fall of Rome, the parts of a spaceship are no longer on offer in new games.
- **Spaceships.** With the Apollo Program built, your cities can build structurals, components and modules; World > Spaceship shows the ship's figures and launches it, and the first to reach Alpha Centauri ends the game. In The Lost Colony, Necrociv, El Aurens and Midgard the arrival does what their authors wrote. The original's AI builds and launches spaceships as well, and fears yours. Games already begun go on as they were.
- **Playing scenarios goes on outside of Claude**: `docs/play/handover` has what was won and how, what was tried in vain, and a prompt for whoever takes over.
- `builtin-2`, for watched games, sends soldiers over the sea in waves: 10.4 to 12.1 points a seat by the sea, 48 seeds; Carthage gains a marginal victory in 44 of 48 games of Hannibal, without ships in one.
- The characters of West Rome and the Falklands were judged again on today's rules: 54 and 56 of 60 games won, by the original's AI in their seats 11 and 33.
- **Go To leads to other maps** in games on all maps (Midgard, Kyokujitsu): **G** lists your cities there, and "Pick on map" takes a place on whatever map is shown. The unit walks to a passage it knows, crosses and goes on. **N** in a city with a Transporter sends a unit to another such city. Barbarians cross by themselves too, as in the original; games on all maps saved before may play otherwise.
- **Hannibal, a character to watch**: Carthage follows the author's road through all five parts, `--bots=original-units-1,6=character-1`. Judged on fresh seeds it won 60 of 60 and 23 of 24 games by the author's own ending; the original's AI in its place won none. It is ToTEngine's own army with the author's plan.
- **Passages between the maps**: in games on all maps Settlers who may build transporters (Midgard's G Miner and Dwarf) do so with **Q**, and the original's AI does too. Passages are drawn; before, they were on no map. Pillaging one, or founding a city there, removes it at both ends.
- `tools/stored_values.py` holds what scenario files store of their cities against the engine and against the original's own routines: 82,548 of 82,845 values are equal.
- **Hannibal's road, judged**: a program won 24 of 24 fresh games by the author's own ending, counted by replay, and 22 of 24 in a second run by the letter of its criterion (`docs/play/hannibal/road.md`).
- **Midgard on all four maps**, by you and by the computer players, who cross between the worlds. The start box offers all maps or the first alone, and as opponents our own or, as an experiment, the original's AI; Warring States offers it too. Watched games of both play with the original's AI by default. Settlers build passages, and a city with a Transporter sends its units to another map.
- No city builds a unit that the rules bar from its map.
- **Napoléon's seasons:** the rules change by themselves in November and April, where the author has you save, run a program and load. New games only.
- **Pictures in the boxes of scripts** (BMP and GIF files of the scenario's own folder), in both clients; and scripts hear at once of the unit you take in hand.
- **Scenarios with scripts have room for 1,024 cities**, as ToTPP has them; Warring States stopped founding cities around turn 47. Other games keep 255. Scripts can make trade routes and take them away, and `builtin-2` plays these scenarios at a bearable speed.
- **Lua scripts of scenarios** (experimental, first part): scenarios made for ToTPP, the Test of Time Patch Project by TheNamelessOne, run their `events.lua` in new games, shut in and with a limit of work. Told so far: that the scenario has begun, each new turn, deaths in battle, cities taken, founded and lost, what cities complete, bribes, each civilization's turn and its cities, the unit that acts; they are asked about talks and civil wars, what a city may build, how battles go, and whether the game ends, what cities yield, who defends, where cities may be founded and what it costs to buy. Their questions are put to you, and they hear the keys you press on the map. In these games a civilization's cities are worked at the start of its own turn, as in the original. Games saved before go on without scripts.

- Settlers and engineers work on all of ToTPP's sixteen grounds and can make them: in Caesar's Gallic Wars Detachments build defences and prepared sites. New games only.
- A unit without movement left is no longer in hand for a scenario's keys: Napoléon's guns could fire without end.
- Scripts hear of a new turn after the events that were put off until then, as with ToTPP. Programs that play by the seat are told each map's own terrain.

### Performance

- Warring States plays about twice as fast: a round against `builtin-1` takes about 4 seconds instead of 7 to 8.
- ToTEngine's own AI is shown what its cities bring in only while it decides what to build: another 1.5 to 4.5 times as fast.
- Games with many cities or trade routes play about twice as fast with ToTEngine's own AI.
- The computer's turns are faster, most of all with ToTEngine's own AI: the tree of advances is built once.
- Large scenarios play about three times as fast against the built-in computer players (#868).
- Large scenarios spend less time on opponent turns by resolving wonder
  expiry advances once per ruleset (#822).

### Fixed

- **A scenario's Lua script goes through a table in one order also where tables or functions are its keys** (review of v0.31.0, #997); before, such a script could make another game of the same moves. Two keys that cannot be told apart are refused, with the reason.
- **Computer players see a city in the fog as it was when they last saw it** (#998): its size, its walls and its owner. `builtin-1`, `builtin-2` and the characters knew all three at once. The original's AI may see the whole map, as before. The characters' judged games, played again on the same seeds: West Rome wins 58 of 60 (54 before), Hannibal 58 of 60 by the author's ending (60 before), and the 60 of the Falklands are the same games. The other figures of watched games in this section are from before this change.
- The box before a scenario said that passages and a city's Transporter were missing in games on all maps. They are there (#1000).
- The original's AI plays Mafia, Warring States, Napoleon I and Frederick the Great as it should: its cities stood still or units lost their turn. Numbers in a scenario's Rules that the original does not accept are read as the original reads them, for roads, food and the like, in new games. *Constantine* plays differently by it: its cities grow faster.
- A scenario opens although a city's name has a typographic apostrophe, an Œ or another such letter of Windows.
- A scenario opens although its folder holds a text of more than 16 MiB, such as the log in *Sobieski*'s.
- **Lost with their town**: units that vanish with their home town or by a scenario's script are no longer reported as attacked.
- The player programs in `tools/player` stopped at their first battle since pull request 955; they play again.
- Messages of the very beginning of your turn are shown at once and no longer after your next order.
- **You move first.** A new game of a scenario begins with your civilization, as in the original; those before it in the list wait a round. Austria used to attack Napoléon before he could do anything.
- In new games of Napoléon the allies' recruits, marshals and most French units can go from one map to the other: who may is written in the scenario's file, not in its rules.
- In new games of many scenarios (the Fall of Rome, Hannibal and Napoléon among them) the first city lost could cost all your gold.
- In new games of scenarios with sixteen kinds of ground (made for ToTPP: Hannibal, the American War, Napoléon, Caesar, Warring States) whales, wheat, iron and the other special resources give what their own rows of the rules say. They were read from the wrong rows, and cities went hungry that the author had fed.
- **A slow computer can no longer change a game with scripts.** The clock that stops a script without an end could cut an honest one short on a very busy machine; the game then went another way, and a saved game might not load. Scripts are now stopped by counted work alone, the same everywhere. Where only the clock can stop one, after two minutes, the game ends with a sentence and the last save before it still loads.
- In new games of scenarios whose land units carry others, the Boer War and the Fall of Rome among them, the computer orders these as the original does, and those asleep on one that falls wake up.
- In new games the barbarians' cities bring them no taxes, as in the original. They used to grow rich and buy units.
- Ending the turn over a required choice that was closed with Esc opens the choice again and says why; it used to ask about movable units and then refuse. Other orders say what has to be answered first.
- The twelfth to sixteenth kind of ground of a scenario made for ToTPP has its name in the panel and at the pointer; "(Terrain)" stood there.
- In new games the computer's generals and other land units with a ship's or an aeroplane's role keep its treaties like all its units; in the Roman Civil Wars Egypt broke its alliance with the Senate in the first turns.
- In new games the barbarians' cities stop building where more than 16 of their units stand on a landmass, as the original's do.
- In new games a ship disbanded at sea takes the units on its square with it, as in the original, and the question says how many. They used to stay on the water.
- `?` opens the help on keys in the desktop client, on English and German keyboards. Text input is switched off while no field is open, so it never did.
- A scenario watched at the fastest speed on a fast machine always shows its result at the end; it could play on past the last turn without it.
- Watching at speed: a scenario's message from the middle of a round could be missing from the log and the list on a fast computer.
- The notes before a scenario no longer call misspelt event words missing features: the original passes over them too.
- **The original's AI remembers who has noticed a unit**, as the original does, instead of asking who sees it now. Its games take another course; one saved before may no longer load.
- In a space race the original's AI chooses buildings as the original does. Parts of a ship are still nobody's to build.
- The original's AI no longer looks for villages, city sites, coasts and new lands on ground that a scenario closes to units. A saved scenario game with that AI and such ground may no longer load.
- Warring States says before it starts that it cannot be played as it was meant: it needs its Lua scripts.
- Scenarios of the last version of Multiplayer Gold (0x2c) open and are played by both AIs, as the older ones are.
- The original's AI goes on building when the Apollo Program stands or a city makes a spaceship's part. Computer cities could choose nothing from then on. No part of a ship is built. A saved game with that AI in which this is so may no longer load.
- City pictures of older scenarios no longer show a dull purple edge.
- The original's AI builds in scenarios with more than 80 unit types. No computer city chose anything there before: American War of Independence, Napoleon I, the Spanish Civil War, Korea, Burma and others. A saved game with that AI in such a scenario no longer loads.
- The original's AI plays scenarios of several maps where no unit stands on the others: Napoleon I, Battle World War II, Lost Colony.
- A scenario's folder may bear an accent.
- Watching: nations read as such ("France takes Ulm from Austria"), a calendar of turns is not written twice, long names fit the Follow button, long event texts keep their lines and show where they are cut.
- Scenario events can give a city an improvement or a wonder, and open or close groups of advances. A saved Fantasy or Midgard game in which that is due may no longer load.
- Scenario events answer to what a city completes and to a city's end, and can change a civ's reputation. A saved Midgard or Fantasy game in which such an event is due may no longer load.
- A scenario's events can lift or renew a ban on talks (Negotiator), as in the Roman Civil Wars for the Gauls.
- A new scenario runs the events of the turn it begins on, as the original does; games saved before play on without them.
- Events for a fallen unit heed `Defender Only` and `Map=`. A saved scenario game where such an event ran against its option may no longer load.
- A scenario's `InCapital` units arrive in the capital even when none of the listed places will do, as in the original. A saved scenario game that met this case may no longer load.
- **Scenario reinforcements** no longer appear on terrain the rules close to units; ships appear at sea whoever is there, and units killed earlier no longer block a place (#873).
- **A scenario can forbid talks** (#870): the civs its NEGOTIATION events bar no longer offer peace talks. Talks in older checkpoints replay as they went.
- **Scenarios**: the protagonist and the four objective thresholds are read from the scenario's parameters and kept with the world (#888). Nothing decides by them yet (#856).
- **The barbarians act** (#876): they march, attack, spoil land, take cities, and ask a person for a ransom before they walk into an undefended city, in the original's words. Games saved before this play on without them until the next End Turn. Computer players of a headless campaign do not get this.
- Scenario pictures no longer show their purple background, in both clients: transparency follows the original's rule, the colour of each picture's corner (#878). Swamp, jungle and pollution pictures are no longer clipped, and city portraits lose their grid lines.
- **Scenarios**: both clients show the date a scenario ends on ("Dec 429 to Mar 476"); the limit is read from the scenario's own parameters (#875).
- **A save of a scenario you were playing resumes** (#874): your map, your units' movement and the events that have happened come from the save. A save that cannot resume says why. Older checkpoints load as before.
- Under Fundamentalism a Cathedral brings 3 gold in tithes, 2 with Communism, 1 more with Theology; it brought 1 too little without Communism and 1 too much with it.
- A computer civ in unrest under a Republic or Democracy gives up a land unit abroad, never a ship or an aircraft.
- New game setup: a version 2 setup line has one accepted spelling (#784); "New game…" keeps the remembered custom-world choices (#785); Random on Land Form follows the Land Mass, as the original does (#787); the setup screen and the guide
  say "Villages Only" instead of "no barbarians" (#788).

### Rules

- **New games on a small or a large world have the original's pace**: years, price of advances, caravans and score go by the size of the world. Barbarians who land later bring Pikemen, Musketeers and their successors. Communism's palace distance is the original's.
- **Units lost in battle count in the score**, as in the original, and the Defense Minister tells them by type. An older game that is loaded again shows the new score.
- In games on all maps the original's AI (experimental) no longer airlifts units to another map; its cities fetch them by their Transporters, as in the original.
- **Kyokujitsu goes through its fourteen parts by itself**, on all four maps, and has its own pictures; it was shown with those of the science-fiction game. The start box says what its first part asks for.
- **The Spanish Civil War and the Korean War Redux have their own grounds**: ToTPP lets a scenario have any number from 11 to 16, and ToTEngine knew the two ends alone. New games read their special resources from the right rows; the pictures of ground, roads and towns are whole.
- **The Korean War Alpha** changes with the seasons by itself, on the turns its ReadMe gives.
- In new games specialists beyond a city's sixteenth bring in nothing, and advances do not make the barbarians' temples, cathedrals and colosseums work, as in the original.
- In new games of scenarios with ships of unusual roles, Hannibal and Constantine among them, the original's AI orders these ships too. Before, our own simple AI did.
- In new games a submarine is turned back from units on land, ports included, as in the original. The flag also stops a scenario's land units and aircraft that have it, such as the Scout of the Fall of Rome.
- New games of Germanicus, Market Garden, Verne and Samurai begin from one of the scenario's start files by lot, as in the original; the start box lets you choose one.
- `builtin-2` keeps a unit safe whose death would end its game, Hannibal for one.
- **Midgard: the Buteos spread.** Their flying Settlers were refused every city under the original's AI; now they found them as in the original. Games on Midgard's four maps with the original's AI that were saved on the version before do not load.
- In games on all maps the event actions TRANSPORT and DELAYPERFLAG work.
- **Events drawn by lot** (#937): a new game of Operation Market Garden has one of nine files of events, one of the Burma Campaign one of five, by its seed, as the original draws them; the start box and the messages say so. Six Days and Six Hours (1967) goes through its four parts by itself.
- **Eight more scenarios change by themselves** (#937): in new games of Dictator VII, A House Divided, the Battle of France, Burma, Fortress Europe, Germanicus, the Korean War Redux and Vietnam the rules change with the seasons and the war when the author's message comes; no batch file is needed. Dictator VII changes its events too.
- In Hannibal a line in the list of events says so when a part begins whose city is taken already; the author wants the cities taken in the order of the events.
- **No event is lost** (#937). New games read a scenario's events as the original does, whatever slips its author has made: Warlords of China has 75 events more, Red October 37, the Korean War 25, and in Fortress Europe and the Spanish Civil War the units arrive where a remark stands behind the place. Games saved before go on as they began.
- **Attacks of a turn**: where a scenario's rules have ToTPP's table of numbers (`@ATTACKS`, the Korean War Redux), a unit attacks no oftener than it says. It goes with "ToTPP rules" in the start box.
- **Hannibal plays all its five parts** (#937): in a new game the author's next events begin by themselves when Placentia, Hadria, Croton or Lilybaeum falls, with a line in the event list. The original wants a menu program for it. From the second part on the death of Hannibal himself loses the game. What a change of files loses in the original is lost here too; a game saved before goes on as it began.
- **Scenarios have the right files for a side, level or start**: Ancient Steel (it had no events at all), Total War, Iwo Jima, The Eurasian Wars, Bitterfrost V, Cradle of Blood, and Hannibal's Base or Advanced. "Level" in the start box chooses where the author made more than one.
- Scenarios made for ToTPP also get what ToTPP mends everywhere: an advance taken away is no longer counted, the Pikemen flag holds against hurt riders, two cities across the date line share no square, global warming counts the sea rightly, events may lower a reputation, and a disbanded ship takes only its cargo along.
- **More of ToTPP's rules** (#916), in new games of scenarios that ask for them: production that was bought cannot be changed or bought again the same turn, shields left over stay for the next item, Leonardo's Workshop keeps veterans, what caravans bring in gold and science, how many units a computer's civilization builds, and ground closed to aeroplanes. The start box says for which civilizations the author made the scenario; all can still be taken.
- In every new game the shields left over after a unit are dropped in a person's city, as the original does.
- **Scenarios play by the rules they ask ToTPP for** (#916), in new games: in the Fall of Rome, Ancient Empires, Constantine, Hannibal and others a beaten defender dies alone, a city keeps its citizens, a wall is worth what its author wanted, and roads, railroads and rivers carry as far. "ToTPP rules" in the start box, or `--totpp=off`, plays as `civ2.bak` does, without the patch. The box names what a scenario asks for and does not get yet.
- New games of six scenarios, the American Civil War among them, forbid and allow advances to each side as the scenario's file says, and not only as its Rules file does.
- In new games scenario events that ask for a flag and an advance happen, and a delay of random length is drawn, as in the original (Midgard, Fantasy, Necrociv, American Civil War and others).
- The scenario event DESTROYACIVILIZATION wipes a civilization out, in new games (War of 1812, the Falklands War, Yom Kippur and others).
- The scenario event MOVEUNIT sends a computer civilization's units on their way, in new games; a named unit type is heeded, as ToTPP mends it.
- New games of Constantine keep two events apart that a typing error in its file ran together, as in the original.
- Barbarians and the original's AI pillage tiles with several improvements near a person's city, the mine before the road, as in the original (barbarians in new games).
- **The unit table ends where the original ends it**: a remark in the shipped `Rules.txt` was taken for a unit that computer cities built and never finished. New games of every AI, and all games against the original's, play without it; no choice list shows it.
- A computer civilization whose first city comes late gets the original's help with it, in new games (#884).
- **A unit whose type is destroyed after attacking** (the Assassin of the Fall of Rome) is gone after a victory too, as in the original, in new games and against the original's AI.
- New games of scenarios with another number of road steps to a move than three count movement in those steps, as in the original.
- **New cities bear the names of their tribe's list**, as in the original; the name box proposes the next one. Games started before number them as they did.
- New scenario games: units keep off terrain the scenario's rules close, as in the original. Aircraft, exempt types and paradrops excepted.
- A Diplomat or Spy can bribe a unit that stands alone outside a city: step onto it, see the price, pay or not. A Spy may sabotage it instead in games where damage lasts (#883). Scenario events for a bribed unit now run.
- **A Go To goes round the units that stand in the way now** (#803), as in the original. It searched with the places units had at the start of the game. Saved games open as they were and play the new way from their next Go To on.
- Ships find their way over the sea in Go To and along the coast; any ground unit, Settlers too, may walk into an empty enemy city; land units that lost their ship can be attacked; founding a city removes a fortress. All four as in the original (#803).
- The experimental `original-units-1` moves units as the original's loop does: whole visits were compared with it, and the 21-run limit is the original's own.
- New games even out the starts as the original does: a civilization in a worse place knows some advances from the first turn, and in a much worse one has a second Settlers. On Deity a person has two Settlers, on Chieftain 50 gold. One advance counts from the start, so early science costs a little more. Saves of generated games from earlier builds are refused.
- The first civilization to learn Philosophy gets another advance at once; a person chooses it (#863).
- A finished Palace is the only one of its civilization: the old capital loses it, and corruption follows (#862).
- New worlds carry the original's site values: only plains and grassland are worth a city, by the food, shields and trade around them. Start positions, huts and the experimental `original-units-1` Settlers read them, and foundings, worked tiles and captures claim their tiles as in the original.
  Every civilization of a new game has one of its colour's leaders, also under the plain labels. The same seed gives another game; saves of generated games from earlier builds are refused (#117).
- **`totctl boot`** says how many units and cities a file holds on each of its maps, and names what is not supported: further maps, ToTPP's own sections, Lua events (#864).
- **Scenario events** with `unit=ANYUNIT` or `city=ANYCITY` fire, as in the original (#866): Midgard's and Roman Civil Wars' do now. `ANYONE` is no longer a wildcard; the original never knew it.
- **Every treasury** is cut to 30,000 gold at the start of its civilization's turn, as in the original (#865).
- A saved game in which one of these happened can be refused; all others load.
- **A long Go To asks "Continue moving unit?"**, as the original does, instead of stopping by itself. The open question survives a save.
- **The zoom has the original's sixteen steps**; Max Zoom Out shows a whole world. **Show Hidden Terrain** shows the bare land, without roads, rivers and improvements, and its box no longer covers the map (#610).
- **Taking a capital** follows the original after a civil war (row 12): the loot comes from the half the war leaves the old owner, who may also buy a new Palace. When no civilization is free for
  the rebels, the old owner's most central city starts a Palace.
- **Scenario events that change money** stay within 0 and 30,000 gold, as in the original, and leave barbarians and destroyed civilizations out.
- A saved game in which one of these happened can be refused; all others load.
- Aircraft and missiles use the original's flight and launch decisions in experimental `original-units-1` games (#117, #114).
- Computer ships in experimental `original-units-1` games choose ports and landing sites with the original's naval decisions, and can take land units aboard when they leave port (#117, #114).
- Experimental `original-units-1` city turns send pollution work directly to
  the owning AI. Pillage, surviving captures and submarine battles update the
  original AI or plan table at the action. Its city turns also request land
  road work, and moving and created units write sightings to the AI (#117).
- An unwalled city can lose one population when its defender is defeated by
  an attack launched from land (#824). The defender's active Great Wall and
  the lowest difficulty for human defenders also protect the population.
  A city reduced to zero is destroyed. Checkpoints whose recorded battles
  resolve differently can fail replay.
- A nuclear missile attacking a defended tile now detonates, unless SDI
  Defense intercepts it (#823). Earlier saves whose order logs contain a
  strike resolved by the old logic can fail replay.
- **Battles use every strength modifier of the original** (#815): Coastal Fortress doubles the defence against ships, SAM Missile Battery against aircraft and missiles, SDI Defense against missiles; an AEGIS ship defends
  three times as well against aircraft and five times against missiles; Fighters halve a Helicopter's defence; Partisans attack units without attack with eight times their strength; a paratrooper attacks with half more in
  the turn of its drop. The improvements list of the city window and the manual say so. A saved game in which such a battle was fought does not load any more; all others do.
- **A Go To over railroads no longer freezes the game** (#818). A unit that goes round in circles on free steps now stops and asks for orders, where the original asks "Continue moving
  unit?". Constantine can be played past its first turns as civ 5.
- **A destroyed capital no longer lowers corruption and waste** (#809), and a civilization with two Palaces gets the original's waste.
- **Citizens can work a tile with an airbase or a transporter** (#813), as in the original.
- **Steps cost and refuse what the original does** (#803, the owner's decision of 2026-12-24), for people and computer civilizations: roads and railroads need one, or a city, at both
  ends; a diagonal step along a river costs a third; a unit short of movement rolls to enter a square; and a step from one square in a rival's zone of control to another is refused, with the
  original's box in both clients. **Games saved by v0.30.0 may not reopen:** a save replays its orders, and one in which a step now goes differently is refused.
- **Nuclear blasts** (#800): a road or railroad that survives a blast keeps working for movement, and a blasted irrigated or mined tile no longer
  acts as one. Land that a scenario's rules close to all units gets no fallout, as in the original.
- **Rebuilding the Palace** (#804): a city that builds its civilization's only Palace loses no shields to waste, as in the original.
- **Pollution and global warming** (#23): a person's industrial cities pollute the squares around them, a Nuclear Plant in a city in disorder can melt down, and a polluted world warms: coasts turn to swamp and
  jungle and some land dries out. Computer civilizations' cities never pollute, as in the original, and games between computers alone are unchanged.
  **Games saved by an earlier build may not reopen:** a save replays its orders, and the random numbers now go differently.
- **Scenarios can forbid civil wars** (#799): a NOSCHISM event now prevents the split of a computer civilization that loses its capital, and its actions run, as in the
  original. Six installed scenarios use it. Games without such an event do not change.

### Clients

- **See your spaceship grow**: World, Spaceships (F12) shows every civilization's ship as the original draws it, with its figures, and the launch.
- **Your cities speak up**: disorder and order restored, celebrations, hunger, low stores, growth that waits for an Aqueduct, units without support and improvements sold for want of money stand in the list of events, in the original's words, each with its city to click.
- **Reports with names**: the top cities, the score and the demographics name the civilizations, and F7 lists all wonders of the world, the lost ones too.
- **What it costs and can do**: the production list shows turns and each unit's attack, defence, moves and hit points, and a change that would cost shields asks first.
- **A Civilopedia of the scenario you play**: names, costs, needs, effects and yields come from the Rules in force, and the effects in the words of the scenario's author.
- **A scenario's own messages**: boxes that its author rewrote in `Game.txt` are now shown in the author's words.
- **The Foreign Minister reports**: your power and reputation, each civilization's attitude and treaty, and through an embassy its government, gold, advances and cities.
- **Autosave each turn**: this turn and the one before are kept in files of their own, never over yours. Game Options switch it off.
- **City Report Options**: choose which messages of your cities you want.
- **A tired unit is asked for before it attacks**, and a promotion to veteran is told.
- **The author's ReadMe** can be read on the start box and in the menu Game: plain texts, web pages, RTF and old Word documents. Whom to play, the house rules and how a scenario is won often stand only there.
- **The start box chooses a side the author means a person to play.** For 72 start files it knows them; more than 20 began as a side for the computer, Korea and Vietnam as the North. Every side can still be taken. `docs/scenario-readmes.md` holds what the authors ask against ToTEngine.
- Quotation marks and dashes of Windows are shown in events, no longer as empty boxes. Total War's British start has its own events in every game.
- **Special resources are on the map**: whales, wheat, coal, gold and the others, in both clients and in the city window; no version drew them before. So are villages, the shield on grassland and the palisade before your fortified units. The panel, the foot line and the tooltips name them ("Ocean, Whales"). `docs/map-pictures.md` lists what is drawn and what is not yet.
- A scenario's title picture stands beside its author's introduction. The start screen has the original's sound until a game begins; Game > Pick Music chooses a piece.
- **The box before a scenario begins** has the scenario's name, its author's introduction, the sides and a large button to begin. Options and what is different from the original have pages of their own. Game > About This Scenario shows the introduction again.
- **Recorded games keep playing on later builds**: a recording names the corrections of the engine it was played by, and `--replay` and `seat.py` ask for no others.
- **Music in both clients** (#322): the pieces of the scenario's folder `Music`, or of `Music` in your installation under ToTPP's names, and what scenarios ask for by events and scripts. Of the scenarios of Test of Time only Warring States brings any. Shift+M switches it, Game > Game Options has a volume of its own.
- Two scenario folders whose names differ in case alone (`NAPOLEON`, `Napoleon`) no longer keep each other from starting.
- **The guide to scenarios counted anew** on the rules as they are now: 30 scenarios, 24 games for each line-up (`docs/scenario-guide.md`).
- The hint that sound waits for the first key or click stands small in the corner, no longer in the red strip of errors.
- **When a scenario's author ends the game**, a screen shows the author's last words, the objectives and the points. Before, a line in the list was all.
- **Sound**: an audience has its fanfare, drums and answers; partisans, a second sale, a city that a unit cannot take, the city window's pages and the Manhattan Project are heard too.
- **Scenarios that change during the game change their looks too**: the names and pictures of units, ground and cities follow the author's files, so A House Divided has snow and winter coats in January.
- **Scenarios with scripts are about twice as fast**: a person's round in Warring States takes 3.7 seconds instead of 7.2, the longest wait without a new picture 1.7 instead of 3.3. The games are the same.
- **Hannibal's road won by hand**: `docs/play/hannibal/road-diary.md` has the plan in ten points and the diary, `road-hand-seed51.orders` the game.
- **Sound**: a "Test sound" button beside the volume, a line that says what to do when no device opens (WSL needs `libpulse0`), a limit on the loudness when several sounds fall together, and the attack sounds of the rules in force where a scenario changes them.
- **Hannibal on its author's road**: `docs/play/hannibal/road-seed41.orders`, a program's game through all five parts to the author's own end on turn 64.
- **Sound in both clients** (#322): the WAV files of your installation and of the scenario, for steps, fights, cities, wonders and more, chosen as the original chooses them, and what scenarios play by events and scripts. Shift+S switches it, Game > Game Options has the volume. No music yet.
- In the browser the upper row's 1 to 4 set a watched game's speed again.
- **Winter on the map**: the scripts of Napoléon I and Caesar's Gallic Wars choose other pictures of the ground for the season, and the client shows them.
- The keys of a stack name their units ("Activate unit 195" stood there), paused opponents say how to go on, the strip "Opponents are moving" no longer covers an open box, and a unit without an attack is not asked to confirm one.
- **"British, our character"**: when the Falklands War is watched, a computer player that strikes from the air can take the British seat. Its aircraft attack what they can beat, only as far as they can come home from, and a helicopter takes a town that nobody holds; the original's AI does the rest. Of 24 fresh games it won 23, the original's AI in the same seat 8.
- **`builtin-2` takes strong cities better**: it buys soldiers by the garrisons they will meet and storms in waves.
- The start box says so when a scenario's author changes its rules or events during the game (eleven scenarios beside Hannibal) or leaves them to the lot, and ToTEngine does not do it yet.
- **A scenario's opening** can be read in one box, page by page, before the first choice, and an entry of the list that is cut says "… more".
- **The result of a watched scenario stays** until it is answered. It closed after 20 seconds, and the game played on.
- **"West Romans, our character"**: when the Fall of Rome is watched, a computer player with a plan can take West Rome's seat. It sells the buildings that do not earn their keep and sends Diplomats to buy cities, what was lost first; then the original's AI plays the rest of the turn. It sees what its civilization sees and pays what a person pays. Of 60 fresh games it won 54, the original's AI in the same seat 9. ◊ in *Who plays whom*, or `--bots=original-units-1,1=character-1`.
- **The American Revolution won by hand as the British**, a marginal victory with 28 points: plan, diary and recorded game in `docs/play/independence`.
- **A better computer player of our own to watch, `builtin-2`**: it guards its border cities, gathers its armies and weighs its battles, and spends its gold. In one seat among the original's AI it ends with about three times the points of `builtin-1`. For scenarios nobody plays yet: `totplay --watch=FallRome/ROMFALL.scn --seed=1081 --bots=original-units-1,7=builtin-2 --follow=Huns`, or a click on a seat in *Who plays whom*.
- **Midgard has the pictures of the fantasy game** for its units, cities and people; older saved games show them too.
- **Hannibal won by hand as the Carthaginians**, a decisive victory with all 46 points, by the ToTPP rules the scenario asks for; no computer player had won it. The plan, the diary and the recorded game are in `docs/play/hannibal`, and `tools/player/hannibal.py` is a program that follows the plan: it wins 24 of 24 fresh games, 23 of them with every point, where the original's AI in the same seat wins none. These wins were against the first of the scenario's five parts; with all of them it won 4 of 4 in a first look. To watch: `--replay=docs/play/hannibal/program-seed9402.orders`.
- **A program that wins the Fall of Rome as the West Romans** (`tools/player/rome.py`), by the ToTPP rules the scenario asks for: 21 of 24 fresh games, where the original's AI in the same seat wins 4. Its best game can be watched: `--replay=docs/play/rome/program-seed4021.orders`.
- **The list of events in your own game**: what your civilization saw and heard while the others moved, against either computer player, with the scenario's messages and your cities' news, every name in its owner's colour; a click goes there. Boxes open only where something is asked.
- **Who is who on your own map**: cities stand over their garrisons with their size and a plate in their owner's colour, units bear a shield with orders, health and stack, and a civilization has the same colour everywhere.
- **One title line** says whose game it is, the date and the turn of how many, and **the menus** have Test of Time's own words, with lines between kinds of entries and underlined letters that work.
- **Questions stand in small boxes** at a corner of the map, clear of the unit or city they are about, with the answers right below; the Game menu saves and loads over a question that must be answered.
- **You are told what the original's AI does to you**: a city bought to revolt and not stormed, the wonder and the advance that went with a lost city, Partisans, embassies, envoys sent home, pillage and trade that ended, and the other civilizations' wonders, treaties, wars and conquests as far as the original tells of them.
- **Moving through a watched game**: G goes to a turn, before or after this one, N to the next thing that matters, End to the end; `--turn=N` does it at the start. Nothing is told on the way, and it is the same game.
- **A list of events beside a watched game**: fights, cities, armies, wars, treaties and the scenario's messages, every name in its owner's colour, with a heading for each turn; a click takes the camera there and pauses, the wheel goes back through the game.
- Watching a game begins at the capital of the side you follow, at every speed; at the fastest the camera goes to its cities that change hands.
- **Watch a recorded win**: `totplay --replay=docs/play/falklands/program-seed1001.orders`, the same for `totdesktop`: a side played to a plan, on the map, to the recorded board.
- **[A scenario won to a plan](docs/play/README.md)**: the Falklands War as the British against the original's AI, first by hand, then by a program that plays the seat by itself. A program can sit in any seat of a scenario and sees what a person there sees.
- **[Scenarios to watch, and who comes out ahead](docs/scenario-guide.md)**: computer players among themselves in 28 scenarios, 24 games for each choice of players, with the commands to watch them.
- A scenario that sets thresholds and marks no city says that nobody can win.
- Watching a game: nothing lies on the map any more. It has the room of the top band and reaches its frame, the civilizations stand beside it and what is told above it. In the film view both lie on a see-through ground; **L** hides the list and **M** the messages.
- Words keep to their boxes with a wide system font (DejaVu Serif), in both clients.
- A scenario that sets no objectives says so in its start box and in its result: nobody can win it by them.
- **Cities are drawn in the style of their people and age**, with walls and the larger capital, as in the original, in every game.
- Scenarios of Test of Time's first version (0x31) and of ToTPP's older releases (0x33) open, and so do files with a city that has no name.
- **Watch from the command line**: `totplay --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1` starts a watched game without a click, and `totdesktop` takes the same words.
- An older edition's scenario with an events file for each civilization (Ancient Empires 3500 BC) uses the one of the civilization you play or look from, and says which. Small blue digits of some sheets no longer show at river mouths.
- **Scenarios of the older editions** (Multiplayer Gold, Fantastic Worlds, Conflicts in Civilization) can be opened, watched and played: put a scenario's folder into the Test of Time installation. ToTEngine converts them, plays them by Test of Time's rules and says so; the original Test of Time refuses them.
- The desktop client draws the pictures of a map tile as one; the film view is up to a third faster.
- **Soft edges**: two kinds of ground run into each other as in the original, and known land fades into the unexplored, in every game and with the sheets of sixteen terrains. The browser map draws faster.
- Event texts no longer show the original's layout mark `^`; a watched unit reads "Tribe Gallic Warriors", not "The Tribe Gallic Warriors".
- A new world that is watched can have another computer player in each seat too, from the setup screen.
- **Scenario sheets with sixteen terrains** (Hannibal, Warring States) are drawn by their own layout, mountains and coasts included (#886); woods, hills and mountains join up as in the original, in every game; wonders from the 47th on have their own pictures (#885).
- The scenario page says which civilizations have no city on the map that is played (Midgard, Warring States).
- Watching: a fight's labels no longer cover city names, a unit type that names its civilization says it once, and in a scenario without a protagonist F chooses whose result is shown, with every other civilization's verdict below it.
- **Who plays whom**: a watched scenario can have another computer player in each seat, the original's AI or ToTEngine's own, chosen on a page of the start box; the legend shows who is who.
- **AE 1200 BC** can be played against, and watched with, the original's AI (experimental).
- **Each civilization's own version of the Fall of Rome** (`FallRome/SCN`) opens, plays and can be watched, with that civilization's victory conditions; its rules, events and pictures come from the folder above, which is ours and said so.
- The original's AI (experimental) also goes on from the saves of the Fall of Rome and from Hannibal1.sav, for the seat that made them.
- **Watch a scenario, or a new world, play itself** in both clients: a computer player in every seat, with pause, single step, four speeds, the whole map or one civilization's, and a camera that follows (row 28).
- **A scenario's result** is shown when its last turn is reached, with the objectives, the verdict and the counting rule, and a warning comes five turns before (#856).
- Both clients: the original's AI (experimental) can also be chosen in the preflight of the Fall of Rome, Hannibal, Roman Civil Wars and Constantine; the civilizations begin with the plans in the scenario's file (#117).
- The news tells a person whose unit a computer civilization has bribed (#883).
- Both clients: a new game can be played against the original's AI (experimental, never preselected). Its civilizations send emissaries who demand gold, offer a cease-fire or peace, or declare war; the news tells of attacks, lost cities and Diplomats (#117).
- **Automate Settler** (**K**, #560): the original's unit AI works your Settlers and Engineers, in both clients. They build roads, irrigation and mines, and found no cities, as in the original. Activate a unit to take it back.
- The browser accepts the click that restores window focus once the game acknowledges focus, provided the screen and text under the click stay the same (#786). A poll that started before typing preserves the text while the edit is in flight.
- Both clients tell of pollution near your cities, meltdowns and global warming in the original's words (#23): each is a line of World > Messages, and meltdowns and warming also open one Newspaper box a turn. The player guide has a section on
  what pollutes, how to prevent it and how to clean it.
- Both clients: the city window's Info panel lists the city's trade routes, as the original does: the first letters of
  the partner city, the goods and the trade arrows, or the food a food route costs (#566).
- Both clients: the capture confirmation, and the player guide, no longer say that capital relocation, civil war,
  technology plunder and new tribes are missing; all four run (#793). Text only.

### Research infrastructure (no change to play, rules or saves)

- Track E8 probes five native land-caravan exits and replays the existing caravan decision kernel (#117).
- Track E8 probes five native land-diplomat exits, observes the original advisor and replays the diplomat decision kernel (#117).

- Track E4 replays native Settler decisions and tests the dispatcher effects of founding and joining a city (#117).
- Track E6 replays 2,000 native city work requests through AI-note insertion (#117).

- **A second edition.** Multiplayer Gold Edition can be installed beside Test of Time and selected per run with `CIVMGE_HOME`; ToT stays the default and needs nothing from MGE. `tools/install_inventory.py` identifies an installation by content (hash, PE facts, embedded version string), never by file name, and reports the two editions apart.
- **Private fixtures for both.** `docs/private-artifacts.json` lists what the fixture Drive holds; MGE was uploaded separately from the ToT snapshot (#791). `tools/cloud_setup.sh` takes `tot` (the old behaviour), `mge`, `references` or `all`, and verifies every part and archive before extracting.
- **OpenCiv2 references.** Two different projects share the name: the owner's fork of the C/C++ reconstruction and the C# Cleanroom built from 65 specifications. `tools/openciv2_reference.py` pins both, and [docs/openciv2-reuse.md](docs/openciv2-reuse.md) records their provenance, a per-file reuse procedure and one question for the owner (#776).
- **Binaries on the fixture Drive** (owner, later the same day): the built OpenCiv2 binaries, the toolchain its build downloads, the .NET SDK 11.0.101 the Cleanroom pins, the official MGE and ToT patch installers and the MGE disc image. `tools/cloud_setup.sh tools` restores the first three and `disc` the image; the packer keeps the links a toolchain needs.
- **First paired experiment.** The production-switch routines of ToT 1.1 and MGE 5.4.0f are the same instructions apart from addresses, the city record size and one number: improvement 35 is the Transporter, which only ToT has. No engine rule changed (#792, [docs/comparison-method.md](docs/comparison-method.md)).
- **Pollution and global warming, and the computer civs' purchases, are decoded and ported as kernels** (#23, #792): 2,000 native contexts of `civ2.bak` each, compared with MGE. Nothing calls them yet, so no game changes.
- **Scenario preflight text** (#793): MAKEAGGRESSION now says that a human party's treaty-break consequences apply and that the original's notices of them are not shown. Text only.
- **Eight more rule families compared in both originals.** The same native routines of ToT 1.1 and MGE 5.4.0f run on one authored state (#778, #779). Corruption, moods, food and growth, plain battles and the production switch agree within stated bounds. One-shot events, an airbase's road discount and the round's event phases differ, and a computer city's build advice can differ through a stray byte. A matrix covers all 65 specification families. No engine rule changed ([docs/comparison-method.md](docs/comparison-method.md)).
- Research: `engine::map_transit` (who may cross to another map without a transporter), checked
  against the original and not yet used by the game.
- Research: `engine::map_choice`, `engine::map_crossing` and `engine::map_transporter` (where a unit crosses to, what the crossing does, who may use a
  transporter), checked against the original and not yet used by the game (#22, #183).

### Experimental AI

- Civilizations of the original's AI exchange advances with you, demand them, offer alliances, call on you for help as allies and end alliances, in new games. Games begun before go on without.
- The original's AI plays scenarios with the option for civilizations whose friends and foes are given (0x8000): Cradle of Blood, Ancient Steel, WWII and others. Its rules for talks with an ally are complete, but have no effect yet: such talks are not held.
- **Characters**, a first step (`character-1`): the original's ported AI with settings of ours for a civilization, for watched scenarios only and never called the original's AI. No setting tried so far made a civilization play better, so none is offered; the original's AI itself never reads one.
- `original-units-1`: caravans on a ship step ashore or go on to choose a city; a city without food to spare may be given an irrigated tile; a surprise attack on a person counts double and may cost a republic or democracy its government. A saved game in which one of these came up is refused.
- A transport of the experimental `original-units-1` no longer gets stuck when it comes to the sea a second time in one turn (14 of 96 long games had one).
- Computer civs of the experimental `original-units-1` bribe units as the original's do (#883). This changes how the policy plays: a checkpoint of this policy from an earlier build is refused when loaded if an envoy met a unit in the open in it.
- Computer civs of the experimental `original-units-1` meet, make war, peace and alliances and exchange advances by the original's rules, and their units keep to treaties (#117). Older checkpoints of this policy no longer replay.
- Computer civs of the experimental `original-units-1` choose governments, tax, luxuries and science, and what to research, by the original's rules (#117, #121). They change government without Anarchy, as in the original. Older checkpoints of this policy no longer replay.
- The experimental policy `original-units-1` runs the original AI's turn-start strategy pass (#117): garrisons stand fortified, units are sent where they are asked for, and obsolete units are disbanded or upgraded.
- **Experimental: the original's unit AI in headless campaigns** (#117). `totctl campaign Rules.txt --policy original-units-1` (and `totctl experiment`) plays with the ported unit AI for land fighters and
  defenders. Research and other units use `builtin-1`. The clients do not offer this policy.
- **Experimental city production** (#119): `original-units-1` uses the native-derived chooser and production wrapper in generated campaigns. Older checkpoints for this policy can fail deterministic replay.
- The experimental `original-units-1` policy budgets gold for city production and reconsiders the current item before buying in an empty city or after defender loss (#117, Track E7).
- In generated `original-units-1` games, land diplomats and caravans use the original destination decisions and reach diplomatic missions and trade deliveries (#117, Track E8).
- Generated `original-units-1` Settlers use the original site, founding, joining and terrain-job decisions (#117, Track E4). The dispatcher advances a job once and spends the unit's remaining movement.

## [0.30.0] — New-game choices — 2026-12-24

### New-game choices

- A generated game can be started with the original's choices: barbarian activity, tribe, leader name and gender, city style, and the world's land
  mass, land form, climate, temperature and age (#567). Both clients ask them one box after another, with Back ("New game…" and "Customize World…");
  Quick Start and "Start game" are unchanged. The world settings are ToTEngine's own, as its generator is.
- The tribe and leader show in the title, report titles, contacts and the ending screen (the women's title list included), and cities are drawn in
  their style, changing with Invention, Industrialization and Automobile with Electronics.
- `totctl campaign` (`--barbarians`, `--tribes`, `--tribe`, `--female`, `--city-style`, `--leader-name`, `--land-form`, `--climate`, `--temperature`,
  `--age`), experiment manifests and the MCP tools (`choices`) accept the same settings.
- A game with no new choice has the same setup text, world, order log and fingerprint as before.
- A civil war's new civilization in a game without tribes is named `Civilization N` like the others; before, it had no name and was missing from the contacts (#771).
- The inspection picker does not offer a save the player may not read (#768).

## [0.29.0] — Ending a game — 2026-12-23

### Review round 2 of v0.29.0 (#760) fixes

- A civilization that loses its last units while its turn is being set up (a Go To that sinks its ship) gives no order: the end is noticed there, in
  the plain game loop and in human sessions, and gets an order-log line of its own so that a replay repeats it. A retirement before the first order
  of a turn replays the turn's start too (#764).
- The inspection picker uses the inspector's own lookup on disk, so two saves whose names differ only in case, or a link out of `Original`, are not
  offered (#765). The browser check records the notice it waits for as it appears (#766).

### Review round 1 of v0.29.0 (#760) fixes

- In the plain game loop (`totctl play`, `observe`, campaigns) a civilization destroyed for good gives no more orders: it gets no turn later in the
  same round, and one that destroys itself stops there (#762). Human sessions already checked this before every order.
- The inspection picker and the inspector share one path rule, so a save with a name the inspector refuses is not offered (#761).

### Ending a game

- A game is won by conquest, lost when your civilization is destroyed, ended by the date limit (warning in 2000,
  end in 2020) or retired from (`Ctrl+R`, Game > Retire), and shows the original's final score and rating
  (#97, without the spaceship).
- A destroyed computer civilization is restarted by a new tribe in its slot, as in the original, unless the
  scenario forbids it, the game is too far on or there is no leader or start position for it (#97). Saved
  checkpoints of games in which a computer tribe was destroyed no longer restore.
- A generated campaign stops at the date limit: no empty rounds are counted after 2020, and the outcome and a recording's stop reason say
  `DateLimit` / `date-limit`.

### City window

- Both clients: the city window's Info panel lists the three commodities the city supplies and demands once the owner knows Trade, a
  commodity already carried by a route in parentheses (#566).
- Both clients: a unit in the city window's Support list or among the units present can be activated (closing the window) or disbanded
  after a confirmation (#561).
- Both clients: the radius map shows worked squares' yields as the original's food, shield and trade icons (other squares no longer show
  figures; the Info panel has the selected square's), and the Improvements panel shows each improvement's picture (#568).
- Both clients: a city can be renamed from its window (1 to 15 Latin-1 characters, as the original's record holds); the new name shows
  on the map and in the reports and survives a checkpoint (#610).
- Both clients: Game Options (`Ctrl+O`, Game menu) turns mouse movement and "Enter closes the city window" on or off (#610); the
  choice is saved beside the saves.

### Follow-ups

- Both clients: paging inside a save inspection report keeps the file list's page (#372); the inspection picker lists only the SAV files directly in `Original`
  (#373); the citizen strip pages the sixteen editable specialist slots and says that later slots stay entertainers (#349); the city-window refusal no longer says
  "surface" (#347).
- The preflight names the 0x33 variant, not the whole layout, as unsupported (#348).
- Evidence: the city population figure is native at every size (#463); the dependency-capture limits are current (#370); a scripted route restores a scenario
  checkpoint in Chromium and SDL after the source save is replaced and removed (#371). Observations have a test for own-unit orders only (#462).

## [0.28.0] — Browser reliability, experiment batches and the unit AI in sequence — 2026-12-22

### Browser client

- **Review round 2 of v0.28.0 (#748) fixes:** a key pressed while a request is pending is sent only if the dialog, its focused button and the text in its field are still what the
  player saw, so a queued Enter can no longer confirm a name another tab put there; text waiting to be sent goes out before any later key, and neither a key nor a click confirms
  text the game has not received (#752). The browser route's helpers wait for a resize to be acknowledged (#753).
- **Review round 1 of v0.28.0 (#748) fixes:** a second press whose double click is no longer valid is held to the same rule as any other click, so it cannot
  act on a screen that appeared while the button was down (#749); a stale tab leaves every key to the browser, so the F5 its message asks for reloads the page,
  and sends nothing more (#750). `tools/check_browser_order.cjs` checks the rule over random orderings of presses, polls and answers.
- **A click or key applies only to the screen on show** (#498). While a newer screen is loading its artwork, gameplay input is refused, never
  queued or replayed. A press counts when the picture is unchanged at the release, so the click that brings the window into focus still works.
- **A failed artwork request is retried** every few seconds instead of staying failed until the page is reloaded (#499).
- **A tab left open across a server restart asks to be reloaded**, and the page shows the version and short commit it was built from (`unknown`
  without git) (#291, browser parts).
- `make check-browser` runs the new Chromium checks of these (`tools/check_browser_paint.cjs`, `tools/check_browser_order.cjs`; they need Node and Playwright, so they are not part of `make test`).

### Both clients

- **Keyboard help clear of its buttons** (#743): the help overlay's rows end above both Close buttons. The City window section moved to the
  right column and Orders to the left, so the columns hold 28 and 29 rows; the layout test checks every row against the canvas and both buttons.

### Experiments

- **Experiment batches** (#204, generated worlds): `totctl experiment resume` finishes an interrupted run byte-identically and refuses a changed
  manifest; `compare` names the first round and order where two campaign recordings diverge; `report` lists stop reasons, stalls and failures, with
  objectives left unknown. `run` now also writes `batch.json`; recordings and summaries are unchanged. Scenario starts stay open (#197). See
  docs/experiment-manifests.md.

### The original unit AI (groundwork, not wired: no change to the built-in AI)

- **The unit AI replays in sequence from the role-`0x15` settler block `0x517c24` to its return**, as one run of the block kernels over a carried frame
  (`engine::ai_ferry::compose`, `tools/ai_whole_check.py`): 2,000 native contexts, no mismatch in a block kernel, 267 mutations killed.
- **The human player's unit loop, wait loop and turn are ported**: `0x473127`, `0x4734b9` and `0x47355b` (`engine::ai_ferry::human_loop`), 4,000 native contexts
  (`tools/ai_human_loop_check.py`, `tools/ai_human_turn_check.py`), 183 mutations killed. An automated unit of the human player runs the unit AI at most
  twenty-one times before its movement is spent.
- **Unit slot 0 in the unit-AI evidence** (review #741): every probe group now places live units in slot 0, which the native allocator can hand out; no
  kernel mismatch was found. `ai-missile.json` had counted its two documented survivors as killed; the list and the counts are corrected.
- **The AI unit loop's transport retry is documented in the first pass** (#744), and its movement bound as a run count above twenty (the twenty-first
  run); prose only, the kernel and its vectors already had both.

## [0.27.0] — The original unit AI ported block by block (native-checked, unwired) — 2026-12-22

- **Review round 1 of v0.27.0 (#738) fixes** (#739-#742): the 100-round campaign golden and the two import checkpoint hashes carry the
  0.27.0 header (the world fingerprint and the order log are unchanged); 33 mutation entries in 12 lists (and 3 in
  `region-step-finder.json`) were re-anchored to the current source and re-run, all killed; the computer civ's unit-loop vectors put a live unit in
  slot 0 (the slot-0 bound mutation is now killed, and the other slot-0 equivalences are scoped to the probe worlds in
  `docs/evidence/mutations/README.md`); the keyboard help overlay fits its rows inside the 768-pixel canvas.

- **The unit AI's settler section is ported whole, the air-unit routine is ported whole and composed, and the AI note tables are
  ported** (groundwork, not wired): the settler section `0x5161da`..`0x518349` (site look, found-aboard orders, multi-map blocks over
  an empty link table, the go-to and ferry request, the terrain-work value `0x56cf7a`, the terrain-work orders, the work-site
  search, the role-0x15 block), the air function `0x50d562` (flight budget, target search, strike and landing, role-3 loop,
  approach, flight, raid; `air_routine` replays 2,000 native calls of the whole function), and the note writers `0x4792e5`,
  `0x479afc` and `0x4796d0`. 2,000 native contexts per block (`tools/ai_settler_*_check.py`, `tools/ai_air_*_check.py`,
  `tools/ai_notes_check.py`), every reachable mutation killed, the equivalents documented in `docs/evidence/mutations/README.md`.
  The air target search's city-tile branch is proven unreachable; the raid's scenario special case at the tile (45, 53) cannot
  be shown on the 20x20 harness map.
  The unit AI's shared tails are ported too (the finishing block `0x51add9` and the direction apply `0x51aca2`; `tools/ai_tail_check.py`, `tools/ai_apply_check.py`).
  The first four blocks of the generic role code (`0x518349`..`0x518c2a`: go-to, role-1 want mask, join-a-city, walk set-up) are ported as well.
  Most of the direction loop (`0x518c2f`..`0x51abec`: tile gate, tile score, direction penalty, territory score, foreign-stack checks, standing and capture blocks, best-direction update, the pick) is ported too.
  The generic role code `0x518349`..`0x51aca2` is complete with the empty-tile scoring, the landing and airbase terms and the lookahead terms.
  The dispatcher `0x51b2bf` and the computer civ's unit loop `0x51b414` are ported too, so the unit AI is block-complete; still open: the human player's unit loop `0x473127` (UI), a composed whole-function replay and the wiring.
- **The unit AI's role-5 city-founder branch is ported** (groundwork, not wired): a role-5 unit whose nearest city
  is human-owned with a higher rates byte, on difficulty above 0, more than a tile away and clear of the busy-city
  flag, standing on ground worth at least 9 (the fertility, zeroed by pollution) and far enough
  (`14 - distance <= value`), founds a city (`0x4a3201`, reported). 2,000 native contexts
  (`tools/ai_rest_founder_check.py`), 19 mutations killed.
- **The unit AI's shared site-search path is ported** (groundwork, not wired): after the rest head's gates, a ring
  search over the static offset tables `0x5d1620`/`0x5d1650` (20 entries for role 5, 8 otherwise) adopts the
  highest-quality land neighbour (replacing the head's tile value); a hut neighbour takes a low-role unit at once
  (orders byte `0x55`); a role-5 unit with no site waits on the record counter `+0x10` (or founds outright when the
  land count is empty or the counter runs out — `0x4a3201`, reported) and with a site writes orders `0x32` (short
  hop under direction 8, else the go-to mission); a non-role-5 unit on a good site writes a role-5 plan slot
  (`0x479afc`, reported). 2,000 native contexts (`tools/ai_rest_site_check.py`), 24 mutations killed.
- **The unit AI's rest head and the role-5 turn-1 founder branch are ported** (groundwork, not wired): the rest
  block's head writes `-0x150`/`-0x154` and the tile value `-0x34` — the quality `0x5703be` (a zero fertility
  answers 0, else raised to at least 8) clamped to 8 within 3 of a same-landmass city, zeroed by ocean or a
  polluted flag byte — and a role-5 unit founds its first city when the civ has none, on turn 1, standing exactly
  on its leader's preset tile, with a value of at least 8 (`0x4a3201` → the founding helper `0x432810`, reported).
  The plan-slot consumer `0x4792e5` is not modelled (zeroed in the harness). 2,000 native contexts
  (`tools/ai_rest_check.py`), 20 mutations killed.
- **The unit AI's role-7 land logic, the caravan destination choice, is ported** (groundwork, not wired): the
  dispatch's role-7 branch reads the home city from the record byte `+0x12` (`Unit::home`; none → the own nearest
  city; still none → the caravan is disbanded, reported) and scores every live city sharing the unit's landmass as
  a value (strictly greatest wins, init 0) — the diamond distance to the home city times the two cities' cached
  trade over 24, an own city halved, a foreign city scaled by `(200 − attitude)/100`, a city already in the home
  city's trade routes halved (new destinations preferred), `(5 − route_count)/5`, and the near-city ÷3 (÷2 human)
  when the nearest city's owner differs. The winner takes the establish-trade-route go-to (`0x505b1f`, arg `0x63`);
  no winner falls to the record byte's mission city (landmass permitting). The ocean disembark ring is decoded and
  not ported (unreachable in the probe). 2,000 native contexts (`tools/ai_caravan_check.py`), 39 mutations killed.
- **The unit AI's role-6 section, the diplomat-target selection, is ported** (groundwork, not wired): the dispatch's
  role-6 branch scores every live city within the count word that shares the unit's landmass — own cities
  `99 - distance`, foreign cities 100 adjusted by treaty/human/flag-8/rank/goodwill gates (the `0x5537c9` halve
  jumps past the gates), the strategic wants/fears halve-or-drop, the peace bonus and the distance divisor — and
  sends the unit to the best city (`0x505b1f`, arg `0x53`) or disbands a useless diplomat (`0x56c652`, reported).
  2,000 native contexts (`tools/ai_diplomat_check.py`), 30 mutations killed.
- **The AI's missile launch `0x50cdf5` is ported** (unit-AI groundwork, not wired): the dispatch's branch for a type
  with attack byte 0x63 or more scores every live city as a nuclear target (population gate `2 * word > 3 * word`
  or peace, with a `0x5f69ad`-gated re-test against the plain word; SDI Defense excludes a city; an embassy without
  the alliance bit required), prices the 3x3 around it **including the city's own tile** (my holder −2, an embassy
  holder's stack +its size, any other holder −99, plus the signed size `>> 1`), demands my first live city within
  `allowance / move-unit` and a held-back second missile of the type, then teleports the missile beside the chosen
  city (`0x569afe`) and returns the direction towards it. A human victim takes treaty `0x20000`, peace `0x10`
  cleared, `0x4545d2(me, c, 0x10000)` — or, already marked, the stamp word drops by 2. Checked against 2,000 native
  contexts (`tools/ai_missile_check.py`, evidence §The AI's missile launch); 22 breakages killed, 2 documented
  equivalents. The missile's own move and the record byte `+0xb` clear belong to the later wiring slice.
- **Aircraft Go To no longer builds the coarse-region maps** (#727): the step finder asked for the walk's lazy
  `RegionCache` inside the tuple it matched, so an aircraft's Go To built the full land and sea region maps it never
  reads before taking the greedy step. The ask is now guarded by the domain; the maps stay unbuilt and the answers are
  unchanged.
- **View menu: zoom presets and the map grid** (#610): Max Zoom In (Ctrl+Z), Medium Zoom Out (Shift+X), Max Zoom Out (Ctrl+X)
  and Show Map Grid (Ctrl+G) on both clients, from the menu and the keys (the browser and the SDL adapters forward them).
  Presentation only; the preset factors are the client's (the original's tile sizes per zoom level are not decoded). The user
  guide's zoom line said Z/X zoomed out/in; Z zooms in.
- **Find City and Show Hidden Terrain** (#610): Kingdom > Find City (Shift+C) opens the original's "Where in the heck is . . ."
  list with its "Zoom To City" button and centres the map on the chosen city; View > Show Hidden Terrain (t) opens the
  original's "Hidden Terrain" box and draws the map without units and cities while it is open (the effect is an
  interpretation of the dialog text). Both clients, presentation only.

- **The Defense Minister (F2) shows its support lines** (#202): below the unit-type table both clients now say how many
  own units are homed in which cities and what the cities pay for them in shields a turn (`HumanSession::defense_support`,
  `engine::human::DefenseSupport`, from the home city byte and the verified `WorldState::unit_support`), and how many
  units have no home city. The casualty list is **not** shown: the engine keeps no record of lost units (see
  `docs/ui/reports-milestone.md`). Presentation and a filtered own-civ view only; no gameplay or checkpoint change.

## [0.26.0] — Conquest, civil war and Go To's fallback; the unit AI's groundwork

A captured city now goes through the original's whole capture dispatcher
(the victim's partisans, a human captor's production, Incite a Revolt's
transfer with its mode), a computer civ that loses its Palace city can split
in a civil war whose new civ is hosted with the original's setup, breaking an
alliance sends units home and a human's war brings the victim's allies in,
and a human's Go To uses the original's coarse-region fallback for long and
unreachable routes. Behind them, from routines executed in unpatched
`civ2.bak`, the engine gains the new-civ initializer, unit creation,
placement, refresh and integrity check, the palette routines and map selector,
Automate Settler's command, the stack walkers, and the unit AI's prologue
(parts A-F), the AI's pillage blocks and its ship coast, go-to and port-search
routines: all checked natively and **not wired** into the built-in AI (see
`docs/remote-handoff.md`, "Wiring prerequisites of the unit-AI kernels"). See
the readiness record.

- **Review round 1 of v0.26.0 (#719) fixes** (#720, #721, behaviour changes; #722, #723): a human captor's captured
  production is chosen **after** the conquest advance is granted (the dispatcher takes the technology at `0x53e702`
  before the production part `0x53e8b5`), so a build the new advance unlocks is kept (test
  `a_captured_build_the_conquest_advance_unlocks_is_kept`); the civil war's world adapter links units **per tile and
  owner** (the original's placement joins the stack of a unit's own owner), so a third civ's unit sharing a tile with a
  rebel unit stays its own (`losing_the_palace_city_splits_a_large_civ_in_a_civil_war` now has such a tile); sixteen
  mutation recipes were refreshed against the current source (`docs/evidence/mutations/`, none stale now); the Go To
  region probe's scope states its 50 x 34 worlds.

- **A captured city's lone defender is rehomed by its own stack** (#566, behaviour change): when a computer civ's city is
  captured, a unit supported by it that stands in another city is rehomed there only if it is the only role-1 unit of its own
  stack (as the dispatcher's unit pass `0x53e6db` counts); the engine counted the role-1 units of every owner on the tile. A
  differential test against the native-verified `capture_units` kernel on 600 random worlds pins the whole pass.

- **The unit AI's prologue, part F, is ported** (#560, #561): `0x50ee31` from `0x50fc6d` to `0x50fd77`
  (`engine::unit_ai::WorldState::unit_ai_part_f`, `tools/unit_ai_prologue_f_check.py`, 3,000 native contexts, every local written compared;
  15 of 15 breakages killed): the early-game rest of civ 1 in an option game and the "land unit in its own city" mark. Not wired.

- **The unit AI's prologue, part E, is ported** (#560, #561, #114): `0x50ee31` from `0x50fa48` to `0x50fc6d`
  (`engine::unit_ai::WorldState::unit_ai_part_e`, `tools/unit_ai_prologue_e_check.py`, 3,000 native contexts, every local written compared,
  evidence §Unit AI prologue, part E; 21 of 21 breakages killed): a damaged sea unit goes home, a land unit rests or fortifies, a class 3 unit
  goes home (`engine::go_home`, checked on 3,000 more worlds). Not wired.

- **The AI's search for the own port to ferry to is ported** (#114): `0x50ee31` from `0x512950` to `0x512dba`
  (`engine::ferry_search`, `tools/ferry_search_check.py`, 3,000 native contexts comparing every local written, evidence §Ferrying port
  search; 22 of 22 observable breakages killed): the own port city with the lowest score gets the ship's go-to orders. Not wired.

- **Three helpers of the AI's ferrying blocks are ported** (#114): `0x435ca5` (two cities share a body of water),
  `0x50cd73` (a weight of the civ's city count on a landmass) and `0x5691ed` (the head of the stack on a tile)
  (`engine::ferry_helpers`, `tools/ferry_helpers_check.py`, 1,500 native contexts, evidence §Ferrying helpers; 10 of 10 observable
  breakages killed). Not wired.

- **The AI's go-to-the-coast routine `0x505b6f` is ported** (#560, #561, #114) with the go-to orders `0x505b1f`
  (`engine::coast_goto`, `tools/coast_goto_check.py`, 4,000 native contexts, evidence §Coast go-to; 16 of 16 observable breakages
  killed): a ship's land target is replaced by the first ocean tile beside it that the type may stand on. Not wired.

- **The AI's ship coast direction `0x5057b1` is ported** (#560, #561, #114) with its hostility test `0x45485b`
  (`engine::explore`, `tools/explore_dir_check.py`, 3,000 native contexts, evidence §Coast direction; 17 of 17 observable breakages
  killed): the direction of the nine tiles around a ship with the most unclaimed, unoccupied land to see, 12 more for a hostile city.
  Not wired.

- **The unit AI's prologue, part D, is ported** (#560, #561): `0x50ee31` from `0x50f88e` to `0x50fa48`
  (`engine::unit_ai::WorldState::unit_ai_part_d`, `tools/unit_ai_prologue_d_check.py`, 3,000 native contexts, every local written
  compared, evidence §Unit AI prologue, part D; 19 of 19 reachable breakages killed): a damaged land, sea or air unit goes to heal
  (byte `+0xe` = 100, exit `0x51b297`) by the domain's tests. Not wired.

- **The unit AI's prologue, part C, is ported** (#560, #561): `0x50ee31` from `0x50f716` to `0x50f88e`
  (`engine::unit_ai::WorldState::unit_ai_part_c`, `tools/unit_ai_prologue_c_check.py`, 3,000 native contexts, every local written
  compared, evidence §Unit AI prologue, part C; 15 of 15 reachable breakages killed): the resting of a damaged air unit
  (word bit `0x8`, byte `+0xe` = 100, exit `0x51b29c`). Not wired.

- **The original's stack walkers and sums are ported** (#560, #561, #114): `0x56909a`, `0x568fdf`, `0x56b64b` (twelve sums
  over a stack), `0x56b92f` and `0x56b0d3` (`engine::stack_walk`, `tools/stack_walk_check.py`, 1,500 native contexts and 8,508
  unit queries, evidence §Stack walkers and sums; 19 of 19 reachable breakages killed). The helpers every unit-AI block counts "the
  units with me" with. Not wired; Pillage keeps its approximation.

- **The unit AI's prologue, part B, is ported** (#560, #561): `0x50ee31` from `0x50f377` to `0x50f716`
  (`engine::unit_ai::WorldState::unit_ai_part_b`, `tools/unit_ai_prologue_b_check.py`, 3,000 native contexts comparing every
  local written, the stop, the unit's orders, the global `0x6673f4` and the goto call, evidence §Unit AI prologue, part B; 20 of
  20 breakages killed): the "next to a foreign city" busy block, the health class, the hold exit, the reputation test and the exits
  to healing and to `0x505b1f`. Not wired into the built-in AI.

- **The unit AI's prologue, part A, is ported** (#560, #561): `0x50ee31` from its first instruction to `0x50f377`
  (`engine::unit_ai::WorldState::unit_ai_prologue`, `tools/unit_ai_prologue_check.py`, 3,000 native contexts comparing every
  local written, the stop, the unit's flag word, the treaty words, the attitudes, the replaced calls and two globals, evidence §Unit AI
  prologue, part A; 28 of 28 breakages killed): the frame the later blocks read (the unit, its owner, tile, type, the zone-of-control
  enemy, the nearest city of any civ and of its own with their distances and landmasses, the effective role, the type's flags and
  domain, the civ's landmass counter), the clearing of the far flag `0x200` and the peace-time attitude raise and treaty bit `0x20`.
  Not wired (the built-in AI has none of this frame): no behaviour changes.

- **A civil war now creates its new civ with the original's setup** (#566, behaviour change): the civ creation `0x488499`
  runs as slice A (`WorldState::host_new_civ`), because the war calls it with the new civ's alive bit clear and the routine
  returns before the start search and the starting units. The new civ gets the original's mirrored attitudes with the other civs
  (drawing from the CRT generator), cleared treaty rows, and a leader of its own slot instead of "the first free leader"; the war's
  copies of the victim's technologies, rates and treasury share still follow. Without a civil war nothing changes.

- **The palette routines and the map selector are ported** (#566): the civ colour `0x48c820`, the sprite recolour `0x58bc6d` and
  the map selector `0x56e2c3` (`engine::palette`, `engine::map_select`, `tools/palette_selector_check.py`, 2,500 native
  contexts, evidence §Palette routines and map selector; 28 breakages killed): civ 0 takes palette entry 0, the recolour's row
  walk and lock, and the selector's saves, loads, 18 block copies and 22 window redraws (recorded). Nothing calls them; no
  behaviour changes.

- **The Automate Settler command is ported, and the mark it sets found** (#560): `0x549c81` sets bit `0x8000` of the unit record's
  word `+6` for a Settlers-role unit (role byte 5) and `0x56d0eb` clears it with the orders (`engine::automate`,
  `Unit::automated`, `tools/automate_check.py`, 1,500 native contexts, evidence §Automate Settler; 11 of 11 breakages killed). The
  mark is what the human's unit loop `0x473127` tests before it runs the unit AI for the unit; the unit AI is not ported, so an
  automated unit does nothing yet and no client offers the command: no behaviour changes.

- **The civil war runs when a Palace city falls** (#566, behaviour change): the capture dispatcher's first part now
  calls the verified civil war `0x53b99f` (`WorldState::run_civil_war`, on the world's own cities, units and tiles, with
  the kernel's writes applied) when a computer civ with more than four cities loses its Palace city to a captor it
  outranks, and takes the victim's central city when the war aborts, as the original does. The new civ is the highest
  free slot; it inherits the victim's technologies, research progress, government and rates and half its treasury, takes
  the cities of the smaller landmasses (or those farthest from the capital), the units on or homed to them, the treaty
  words `0x2001`/`0x82801`, the victim's view of the map, and gets a Palace in its most central city. Engine policy:
  the gate `0x4d38ef` always passes and the civ creation `0x488499` is not run (no start search, no first units; the
  leader is the first one no other civ holds). A `Campaign` gives a living civ without a player the campaign's policy
  player after each round, and a human session gives it the opponents' policy when its turn comes (`HumanSession::adopt_new_civ`; the
  civs living at the session's start are never adopted).

- **The stack integrity check is ported** (#566): `0x568860` whole with its unlink `0x569547`
  (`engine::stack_integrity::check_stack`, `tools/stack_check_check.py`, 2,000 native contexts, evidence §Stack integrity
  check; 17 breakages killed, seven documented): the cycle test and repair (unlink and place again), the four walks that cut
  links to dead units and to units on another tile, the log calls and the answer. Nothing calls it (the refresh and the
  placement still record it); no behaviour changes.

- **Incite a Revolt's transfer runs the capture dispatcher** (#566, behaviour change): `0x4a4e19` calls `0x53c765`
  with the choice (1 or 2) as the mode, and the engine now does too (`WorldState::capture_for_incite`, the same
  `capture_city` as an occupation with its mode). The incited city loses a size point above size 1 (no draw; a size-1 city
  stays), loses improvements 1, 4, 7 and 11 unless the thief counts as the old owner (the pay-twice choice marks it first,
  as the original does), keeps its other improvements (the half-mask is mode 0 only), is stripped of flags `0x3b` and its
  shield box, and the thief takes the loot `0x53adc6` from the victim like any capture; the city's original owner then reads
  the victim (the dispatcher's mark, which overwrites the pay-twice mark). A human thief's production is kept when buildable,
  and the victim's partisans rise at half number. The probe's incite vectors replaced the dispatcher, so the vector test now
  expects the loot on top of the recorded gold.

- **A human captor's captured city keeps or replaces its production** (#566, behaviour change): `capture_city` runs the
  rule of the dispatcher's production part `0x53e8b5` (`engine::capture_production`, 2,000 native contexts, 29 breakages
  killed) for a human captor: the city gets flag `0x1` (disorder) when the captor's or the victim's government is 5 or
  higher at a non-zero difficulty, the production is kept when the captor can build it, else it becomes the first
  buildable defender scanned from type 0x50 down when its value `defence * 8 / cost` is above 0, else type 0. Computer
  captors are unchanged (production 0, the AI chooses). Engine policy: the unit-type flag `+5 & 4`'s extra point, the eight
  tiles shown (inside the city radius already seen), the per-type unit count and the city window are not modelled.

- **A captured city now raises the victim's partisans** (#566, behaviour change): `capture_city` (occupation and a paradrop's
  capture) runs the verified count and tile rules of `0x53ed5f` (`engine::capture_partisans::{partisan_count, partisan_tile}`,
  split out of the kernel, same 2,000 native contexts and 51 breakages): a victim under government 3 or 6 or knowing advance
  `0xf`, with the advance rules and the governments' and ranks' differences, gets type-9 units on the best free tiles of the
  20 around the city, one to a tile (each unit marks its tile before the next is chosen). Engine policy, as the world lacks
  the inputs: the civ-elimination test `0x48bb52` is "the victim holds no other city", the captor's reputation byte and the
  option byte are 0 (so the veteran roll is never drawn) and no screen civ is set; the unit byte `+0x11`, notices and the
  wonder-14 hook are not modelled. Incite a Revolt's transfer does not run it yet.

- **The unit refresh is ported** (#566): `0x41f704` whole, from its first instruction (`engine::refresh::refresh_unit`,
  `tools/refresh_check.py`, 4,000 native contexts, evidence §Unit refresh; 46 breakages killed, two documented survivors): the
  civ-0 visibility prologue, the 25-tile sight sweep (explored bits, remembered improvements), the neighbours' city
  knowledge, stack visibility, sentry/goto wakes, contacts and AI sighting notes, the outer ring for extended sight and the
  "newly seen" message value. The messages, conversation, AI notes and the integrity check `0x568860` are recorded, not run.
  Nothing calls it yet; no behaviour changes.

- **Go To's coarse-region fallback is ported and wired into the human's Go To** (#562): the region builder `0x523e40` and the
  fallback `0x48dd22` with `0x48e33b`, `0x48e297` and `0x48dbe4` under it (`engine::region`: `RegionMaps`, `build_region_maps`,
  `region_fallback`, `RegionCache`; `WorldState::step_finder_regions`; `tools/region_check.py`, 300 native contexts on 50 x 34
  worlds: both region maps byte for byte, 1,670 fallback queries and 894 step finder queries, evidence §Coarse regions and the
  Go To fallback; 36 of 36 reachable breakages killed, seven unreachable ones listed). **Behaviour change:** a Go To whose
  destination is 23 or more steps away, or that the route search cannot reach, now steers through a waypoint in the next
  4 x 4 block of land (or sea) towards it, as the original does, where before it took the greedy choice alone and gave up at a
  wall of ocean. The maps are built from the map on the walk's first need (the original builds them at game start and saves
  them); `step_finder` without maps is as before. Found on the way: the distance routine `0x48dbe4` leaves its stand-in unit type
  in the search's global, and answers 0 when the search's cache answered.

- **The original AI's second pillage block is ported** (#561): the block `0x515af3`..`0x515cfa` of the unit AI `0x50ee31`
  (`engine::pillage::WorldState::ai_pillage_block_2`, `AiPillageFrame`, `tools/ai_pillage2_check.py`, 3,000 native contexts
  entering at the block's first instruction with the nine locals it reads, 261 reaching the worker, evidence §AI pillage block, the
  second; 25 of 25 breakages killed): a one-move land unit with an attack, whose nearest city is a human civ's and at war with the
  AI civ, pillages on foreign-owned ground or on irrigation, a mine or a fortress near, or on any improvement far from the civ's
  own cities, unless the unit AI is busy with it. Found on the way: `0x570169` answers "no owner" for the nibble 15, and a civ
  number of 8 or more is never human (the original shifts by the whole byte). Nothing calls it (the built-in AI is another AI);
  no behaviour changes.

- **The capture dispatcher is ported in full** (#566): the last part of `0x53c765`, `0x53ed5f` to `0x53f5db`
  (`engine::capture_partisans::capture_partisans`, `tools/capture_partisans_check.py`, 2,000 native contexts entering mid-way
  with a fabricated frame, evidence §Capture partisans; 51 breakages killed): the victim's partisans (their number, their tiles,
  their flags), the city's original-owner and turn marks and wonder 14's hook. With the first part (`capital_phase`) and the
  second to fifth (`capture_effects`, `capture_notices`, `capture_units`, `capture_production`) the whole routine is checked
  natively; nothing calls the parts yet and `capture_city` keeps its own policy, so no behaviour changes.

- **The capture dispatcher's production part is ported** (#566): `0x53c765` from `0x53e8b5` to `0x53ed5f`
  (`engine::capture_production::capture_production`, `tools/capture_production_check.py`, 2,000 native contexts entering
  mid-way with a fabricated frame, evidence §Capture production; 29 breakages killed): the human captor's flag, the kept or
  replaced production (the first buildable unit type) and the tiles shown, or a computer captor's production reset, count and
  rebuild call. Nothing calls it; no behaviour changes.

- **The capture dispatcher's technology and units part is ported** (#566): `0x53c765` from `0x53e6db` to `0x53e8b5`
  (`engine::capture_units::capture_units`, `tools/capture_units_check.py`, 2,000 native contexts entering mid-way with a
  fabricated frame, evidence §Capture units; 22 breakages killed, three equivalent survivors): the technology pick call and the
  fate of the victim's units supported by the captured city (type 9 loses its home; a human victim's units are deleted; a computer
  victim's lone ships are rehomed, the rest deleted with a flag on the city they stood in). The deletion and the pick are recorded.
  Nothing calls it; no behaviour changes.

- **The capture dispatcher's notices are ported** (#566): `0x53c765` from `0x53dee9` to `0x53e6db`
  (`engine::capture_notices::capture_notices`, `tools/capture_notices_check.py`, 2,000 native contexts entering mid-way
  with a fabricated frame, evidence §Capture notices; 30 breakages killed): who is told of a capture (the human captor or
  victim, else each human ally or informed civ by the treaty words and the wonder tests), in which order, and by box or
  network message. It writes nothing and is only the ordered list of the callees reached. Nothing calls it; no behaviour changes.

- **The capture dispatcher's second part is ported** (#566): `0x53c765` from `0x53d2ee` to `0x53dee9`
  (`engine::capture_effects::capture_effects`, `tools/capture_effects_check.py`, 2,000 native contexts that enter the
  routine mid-way with a fabricated frame, every byte written and every callee not run, evidence §Capture effects; 48
  breakages killed): the wonder notices, the loot, the city's reset, the lost improvements and size point (with the
  chain of tests and its `rand()`), the destruction of a size-0 city, the captor's stamp, the 21-tile sweep, the new owner
  and the final claims. Nothing calls it yet (`capture_city` keeps its own policy); no behaviour changes.

- **The civil war is ported** (#566): the whole routine `0x53b99f` (`engine::civil_war::civil_war`,
  `tools/civil_war_check.py`, 2,000 native contexts with every byte written and every callee not run, evidence
  §Civil war; 42 breakages killed): the free civ slot, the Palace city and the per-landmass tally, the split of
  treasury and records, the treaty words and turn stamps, the tile sweep, the hand-over of cities by landmass or by
  distance from the capital, the units of the war's cities and the two new Palaces. The gate, the civ creation, the
  notices, the knowledge marks, the tile claims and the Palace placement are recorded, not ported. Nothing calls
  the war yet: the capture dispatcher still only reports the civil-war test. No behaviour changes.

- **Unit placement is ported** (#566): `0x569856` with its stack search and head walk (`engine::unit_place`,
  `tools/unit_place_check.py`, 2,000 native contexts with every byte written, evidence §Unit placement; 33
  breakages killed). A new unit joins a stack of its own owner only, is linked in front of its head, and on an
  empty tile claims it. **Behaviour:** every unit the engine creates (hut mercenaries, barbarians, events,
  production) now gives its tile to its owner when no unit of that owner stands there, as the original does (a
  barbarian landing marks its tile as the barbarians'); the staged-round quiet check ignores the arrival tiles'
  owner nibbles. The campaign goldens and the install-backed staged rounds do not change; the 50-turn FallRome
run's fingerprints change from turn 18 (33 rows, the checksum covers tile owners) and every count stays the same.

- **Unit creation is ported** (#566): the whole routine `0x56a1c0` (`engine::unit_create`,
  `tools/unit_create_check.py`, 2,000 native contexts with every byte it writes, evidence §Unit creation; 50
  breakages killed): the slot, the civ's counters, the unit-id counter, the 40-byte record, the home city (the
  nearest city when it is the civ's own) and the first-unit notices' flags. Placement and refresh are
  recorded, not ported. No behaviour changes: a human's hut mercenary keeps the home city it had, now through
  the native-checked rule (`hut_mercenary_home`). The nearest-city search `site::nearest_city_in` takes a map.

- **The new-civ initializer is ported to its return** (#566): slice C of `0x488499`, from the end of the
  start-position search: the turn-0 preset position, the failure rules (a civ that cannot be placed is
  removed, the game ends with fewer than two), the clearing of barbarian units within 8 tiles, the starting
  units (more after turns 20 and 40), the civ's colour and the 21-tile sweep (`engine::new_civ::finish_civ`,
  `tools/new_civ_end_check.py`, 2,400 native contexts of the whole routine with every byte it writes, evidence
  §New civ initializer, slice C; 57 breakages killed). The routine's unit, palette and tile-reveal callees are
  recorded, not ported. Found on the way: the leader pick's random remainder stays in a stack slot that slice C
  tests as its failure flag, so a computer civ whose leader was used before fails at once. Nothing calls the
  routine yet: the civil war that does is not ported.

- **The start-position search's map helpers are ported** (#566): the tile accessor `0x56fff0` with
  its bounds test and the eight routines built on it (tile quality, landmass, ocean, the owner readers,
  the landing-table test and the goody-hut tile test `0x57093f`) plus the nearest-city search `0x42fffc`
  (`engine::site`, `tools/site_helpers_check.py`, 2,000 native contexts, evidence §Map helpers of the
  start-position search; 54 breakages killed). `SiteMap` implements the search's `StartHelpers`, so
  `new_civ::start_search` can now run on a world's own tiles. The decoded hut test is the engine's `hut_at` plus a
  landing-table condition it lacked (no effect while the table is "ocean only"). Nothing calls
  the search yet: the civil war that does is not ported.

- **Breaking an alliance clears it and sends the units home** (#566): the alliance cascade `0x454cc7`
  and its unit expulsion `0x454917` are ported (`engine::cascade`, `tools/alliance_cascade_check.py`,
  2,000 native contexts of the whole routine, evidence §Alliance cascade; 24 breakages killed). When a
  human breaks an alliance (the treaty-break consequences' alliance case: MAKEAGGRESSION, the loss
  incident, Pillage), the alliance bit leaves both words and each civ's units standing nearer to the
  other civ's cities than to their own go to their own nearest city (ships to the nearest port on
  their water). The engine shows no box and does not move the selection cursor.

- **A human's war brings the victim's allies in** (#566): the war cascade `0x44ab7d` is ported
  (`engine::cascade`, `tools/war_cascade_check.py`, 2,000 native contexts, evidence §War cascade;
  26 breakages killed) and runs after the treaty-break consequences in every caller (MAKEAGGRESSION
  of a human's attack, a capture or an event; the loss incident; Pillage). When a human declares war
  on a civ, each ally of the victim that has met the human and is neither at war with nor allied to it
  joins the war (attitude +100, treaty bits, the turn stamp). The engine shows no message. Not ported:
  the alliance cascade `0x454cc7`.
- **Mutation lists for the Spy missions** (#669): lists for Steal Technology, Industrial Sabotage,
  Poison Water Supply and the technology pick, written at the v0.25.0 sources, with the survivors and
  their reasons; the two short lists gained a breakage.

## [0.25.0] — Air units, Spy missions, treaties and nuclear weapons

Air units fly, refuel, crash, heal and capture (helicopters), with Airlift
and Paradrop, from routines executed in unpatched `civ2.bak`; Go To, Pillage
and the city list (G) are the original's; and the diplomatic incident check
guards a human's step and attack. The Spy Options menu has its missions
(Establish Embassy, Investigate City, Steal Technology, Industrial Sabotage,
Poison Water Supply, Incite a Revolt, Plant Nuclear Device) with the human's
technology and improvement lists; the nuclear blast, the missile's strike,
the loss incident, the treaty-break consequences and the capture
dispatcher's first part (treaty bits, the new capital, technology plunder)
are ported and wired into every caller that has a human party except the
battle and `0x5490e9`. See the readiness record.

- **Review fixes for v0.25.0** (#663-#667): Incite a Revolt's plain payment and a computer
  Diplomat's mission now raise the loss incident (before the transfer, as `0x4a7b5e` does);
  the probe reports declare their replaced callees; the mutation lists are committed; the
  missile-strike counts and the "Not ported" notes are corrected.

- **Captures and Paradrop break the treaty with its consequences** (#566): the capture
  dispatcher's MAKEAGGRESSION (a conquest, a Paradrop onto an empty city, Incite a Revolt's
  transfer) now runs the treaty-break consequences `0x44af04` for a human party
  (`CaptureContext::consequences`; the native replay still turns them off, as the probe only
  records the call). 4 breakages killed.

- **Attacks and MAKEAGGRESSION end treaties with their consequences** (#566): a human's attack under
  a treaty, and the event engine's MAKEAGGRESSION with a human party, now run the treaty-break
  consequences `0x44af04(who, whom, -1)` at their place in `0x53ac50` (between its two treaty
  clears, `effects::make_aggression_with`), as the original does. The capture path
  (`capital_phase`) still only records it. 5 breakages killed.

- **Pillaging next to a foreign city breaks the treaty** (#566): the player's Pillage command now
  runs the treaty-break consequences `0x44af04(civ, owner, -1)` for a civ not at war with the
  city's owner, before the work declares the war (`pillage::WorldState::pillage`); the native probe
  path still only reports it. Checked against the verified `treaty_break` in the same order;
  4 breakages killed.

- **Nuclear missiles strike a city** (#564, #566): a ship or an air unit of range above 0 with an
  attack of 99 or more that steps into an undefended foreign city now detonates (`0x54e6e8`:
  `air::missile_strike`, `MoveOutcome::strike`), as the original does instead of `OCCUPY`; an SDI
  city turns it back and ends it. 600 native contexts (`tools/missile_strike_check.py`), replayed by
  `native_missile_strike_vectors`; 12 breakages killed. Not modelled: the byte `0x5f68f8[civ][victim]`
  the original clears, and the interception message.

- **Technology taken with a conquered city** (#566): the pick of `0x53b26b(captor, victim)` is
  ported for every thief (`steal::WorldState::steal_pick`, `tools/steal_pick_check.py`, 2,000 native
  contexts, replayed by `native_steal_pick_vectors`; 12 of 13 mutations killed, the survivor is an
  unreachable guard): the rows of the Spy's list, a computer taking the highest value (a later row
  wins a tie, values below -999 never count) and a human choosing from the menu. A captured city now
  gives its conqueror an advance (`conquest_tech::conquest_technology`, the value from the verified
  research valuation `0x49c95d` through the world adapter; a human takes what a computer would),
  skipped under the scenario switch `0x607640 & 0x80` with `0x5f5e50 & 0x20`. Capture and Incite a
  Revolt both call it.
- **Capture: treaty bits and the new capital** (#566): the first part of the original's capture
  dispatcher `0x53c765` (to `0x53d2ee`) is ported (`capital::WorldState::capital_phase`,
  `tools/capital_check.py`, 2,000 native contexts, replayed by `native_capital_vectors`; 19 of 19
  mutations killed). A conquest with a human on either side sets the treaty bits `0x10000`, the
  Democracy/rank `0x400000` rule and the size-15 bit `0x10`; a city holding the Palace makes its
  owner search its other cities of size 8 or more and buy the Palace there for 1000 gold (a human
  accepts, a computer decides from difficulty 3 on); otherwise the capital is lost. The civil war
  `0x53b6ba` and the notices are reported, not run. Capture and Incite a Revolt both call it; the
  loot is worked out before the payment.
- **The Spy's improvement list** (#566): a human Spy sabotaging a city that holds an improvement
  picks the target from the list the original builds at `0x4a69b4` (the city's improvements in id
  order, then the production) instead of a random one (`sabotage::WorldState::sabotage_list`,
  `Order::SabotageSpecific`, `tools/sabotage_list_check.py`, 2,000 native contexts, 1,567 listing,
  replayed by `native_sabotage_list_vectors`; 17 of 17 mutations killed). Improvement 17 only shows
  a notice; improvement 1 or a pick of 8 asks the danger box, each with its escape pre-check; the
  pick is the target and the production roll is skipped. Both clients show the list.
- **The Spy's technology list** (#566): a human Spy stealing at a city not robbed before picks the
  advance from the list `0x53b26b` offers (the ones the victim knows and the thief lacks that
  exist, are not one of the scenario's five and are allowed by both civs' groups), instead of
  getting a random one (`steal::WorldState::steal_list`, `Order::StealSpecific`,
  `tools/steal_list_check.py`, 2,000 native contexts, 554 opening the list, replayed by
  `native_steal_list_vectors`; 19 of 19 mutations killed). The pick is granted, the Spy escapes
  with mode 1 and the city is marked; an empty list still marks the city and runs the escape.
  Both clients show the list. The computer's best-value pick of the same routine is ported too
  (see "Technology taken with a conquered city").
- **Treaty-break consequences** (#566): the original's `0x44af04(who, whom, third)` is ported
  (`treaty_break::WorldState::treaty_break`, `tools/treaty_break_check.py`, 2,000 native
  contexts, replayed by `native_treaty_break_vectors`; 22 of 22 mutations killed): the breaker's
  reputation, the third civ's attitude (-25 / -15 / -5), the war word and the human's `0x80800`
  bits. The loss incident's cascade now runs. The alliance clearing `0x454cc7` and the allies'
  joining `0x44ab7d` (both UI heavy) are reported, not run.
- **Loss incident** (#566): when a Diplomat or Spy mission loses its thief, the original calls
  `0x4a411a(civ, victim)`. The whole routine is ported (`incident::WorldState::loss_incident`,
  `tools/loss_incident_check.py`, 3,000 native contexts, replayed by `native_loss_incident_vectors`;
  22 of 22 mutations killed): war does nothing, no treaty raises the victim's attitude by 20, a
  human victim or thief gets the INCIDENT/PRETEXT boxes with their treaty clears and war, the
  WIMPOUT and INCIDENTTERROR paths, and the senate. `Order::DiplomatMission` applies it with the
  boxes answered no; the treaty-break cascade `0x44af04`, `0x44729b`, `0x448c78` and the senate
  `0x52588e` are reported, not run.
- **Nuclear detonation and Plant Nuclear Device** (#566), the seventh Spy Options mission, after the
  original's blast `0x540a13` with its tile effects `0x570b62` (`tools/nuclear_check.py`, 2,000
  native contexts, replayed by `nuclear::tests::native_nuclear_vectors`; 20 of 20 mutations
  killed) and the handler `0x4a7247` (`tools/plant_nuclear_check.py`: the whole mission routine,
  2,500 native contexts, 760 in the handler, replayed by `native_plant_nuclear_vectors`; 13 of 13
  mutations killed). The blast kills every unit on the nine tiles around the target (a whole stack
  at a time, the attacker's own too), halves the cities there, strips fortresses, rails and roads
  by coin flips, leaves fallout on land and gives the victims treaty bits against the attacker;
  an SDI city of another civ within three tiles turns a missile back (the engine's missiles do not
  take the nuclear path yet). Plant Nuclear asks a yes/no question, runs the Spy's escape check three
  times (four at a Palace), blasts the city, and with a government other than the one the original
  spares may make every other civ an enemy. Both clients show the Spy Options item with its
  question; no new order type (it is `DiplomatMission` with `sure`). Not ported: the notices and
  the global fallout counter's use. (The missile's nuclear path and the incident `0x4a411a` came
  later in this release; see their bullets.)

- **Incite a Revolt** (#566), the sixth Spy Options mission, after the original's handler
  `0x4a7596` with the palace distance `0x4a4d03` and the transfer `0x4a4e19`
  (`tools/incite_check.py`: the whole mission routine, 1,800 native contexts plus 269 gold-boundary
  variants, replayed by `incite::tests::native_incite_vectors`; 27 of 27 mutations killed). The
  price is `(victim gold + 1000) / (distance to the victim's Palace + 3) * city size`, halved by
  disorder, an empty city tile and a former city of the thief, and cut for a Spy; a Democracy
  cannot be incited, a Palace within one tile refuses it, a computer thief that cannot pay twice
  the price steals technology instead. Both clients show a price menu (pay, or pay twice under a
  treaty to avoid the incident); the city and the victim's units on or beside it change hands.
  New `Order::InciteRevolt`/`Command::InciteRevolt` (checkpoints, MCP). Engine policy: the
  capture dispatcher `0x53c765` was not ported when this landed (its first part, the technology
  plunder and the treaty-break consequences are ported later in this release; the city keeps its
  size and buildings). The plain payment now raises the loss incident `0x4a411a` before the
  transfer, as the original does (`0x4a7b5e`; #663). Not ported: the notices and the per-type unit
  counts.

- **Poison Water Supply** (#566), the fifth Spy Options mission, after the original's handler
  `0x4a7053` (`tools/poison_check.py`: the whole mission routine, 2,000 native contexts, 520 in the
  handler, replayed by `poison::tests::native_poison_water_vectors`; 16 of 16 mutations killed). The
  city shrinks by one (at size 1 its food box is emptied instead; only the computer's choice can
  reach that), the thief's civ now knows the city at its new size, and the Spy escapes or is lost
  as in the other missions, its chance depending on a draw's parity. There is no defender roll
  and no human gate. Both clients ask the INCIDENT question under a treaty. The incident
  `0x4a411a` after a lost thief is applied by the order layer (later in this release). Not
  ported: the messages and notices.

- **Industrial Sabotage** (#566), the fourth Spy Options mission, after the original's handler
  `0x4a67b2` (`tools/sabotage_check.py`: the whole mission routine run from its first
  instruction, 2,000 native contexts, replayed by `sabotage::tests::native_industrial_sabotage_vectors`;
  16 of 16 mutations killed). A random improvement of the city is destroyed (never the Palace or
  ids 1 and 17), or, with a shield box in the city, the production is wrecked instead with chance
  1/2 (1/3 for a Spy, 1/4 for a veteran Spy); a Diplomat is used up and a Spy may escape as in
  Steal Technology. As in the original, nothing is damaged when neither the thief's nor the
  victim's civ is a human's. Both clients ask the INCIDENT question under a treaty. The human Spy's
  improvement list and the incident `0x4a411a` after a lost thief are ported later in this
  release. Not ported: the messages and notices.

- **Steal Technology** (#566), the third Spy Options mission, after the original's
  handler `0x4a5f29` with the Spy escape `0x4a46c6` (`tools/steal_tech_check.py`: the
  whole mission routine run from its first instruction, 2,000 native contexts in 24
  random worlds; 1,283 reach the handler and are replayed by
  `steal::tests::native_steal_technology_vectors`; 17 of 18 mutations killed, the
  survivor equivalent). A random technology the victim has and the thief lacks (the
  group test reads the loop counter, as the original does; while the space race is on
  only the spaceship parts' prerequisites and Fusion Power pass, except for a computer
  thief on the two lowest difficulties); defenders of role 6 on the city tile foil it
  (20%, a Spy 40%, a veteran Spy 60%); a city stolen from before makes it much more
  dangerous (a pre-check roll); a Diplomat is used up, a Spy escapes to the nearest own
  city with some chance, and a computer thief with nothing to steal goes on to Establish
  Embassy or Industrial Sabotage. Both clients ask the INCIDENT question under a treaty
  and the STEALHARD question at a city stolen from before (`Command::DiplomatMission`
  and the order gain a `sure` flag; MCP `DiplomatMission` takes `sure`; checkpoint text
  `... sure`). The diplomatic incident `0x4a411a` after a lost thief and the Spy's choice of a
  specific technology (`0x53b26b`) are ported later in this release. Not ported: the messages and
  the owner's notices.

- **Diplomats and Spies meet the Spy Options menu at a foreign city** (#566), after the
  original's mission routine `0x4a53ab` (`tools/diplomat_check.py`, 1,500 native
  contexts with the menu, its greyed item, the computer's choice and its draws, and the
  first two missions' effects, replayed by `diplomat::tests::native_diplomat_vectors`;
  14 of 15 mutations killed, the survivor equivalent). A land unit of role 6 stepping
  onto another civ's city marks contact and, for a human, opens the menu
  (`Modal::Diplomat` on both clients, `Order::DiplomatMission`); a computer civ chooses
  its mission as the original does. **Establish Embassy** and **Investigate City** are
  ported; the other missions are refused as not available yet, and the embassy report
  and the investigated city's window are not shown. **Behaviour change:** a Diplomat
  no longer attacks a foreign city.

- **A caravan stepping onto a foreign city establishes the trade route at once**
  (#566), as the original's move routine does: it asks the Caravan Options routine
  `0x54bf25` for a land unit whose step ends on a city (`0x54cf62`) before its attack,
  capture and allied-rest branches, and the routine's flag, without a menu, takes the
  route for a foreign city or for a computer civ's caravan. `Order::Move` (every civ)
  and the Go To walk now do so (`WorldState::caravan_route_on_step`); the step is no
  attack and asks no treaty question, and both clients send it without a confirmation
  (`Human::preview_caravan_route`). The zone-of-control refusal of a step onto an empty
  tile (`0x54ccd3`) still comes first, asked with the engine's zone test. Read from the
  disassembly; the arrival routine itself is the 1,500 native vectors of
  §Caravan arrival. **Behaviour change:** a caravan no longer attacks a defended
  foreign city or is refused at an undefended one.

- **Cities supply and demand commodities** (#566), after the original's refresh
  `0x430232` (`tools/supply_demand_check.py`, 1,500 native contexts with both score
  arrays and the final bytes, replayed by
  `supply_demand::tests::native_supply_demand_vectors`; 11 of 12 mutations killed, the
  survivor equivalent). `engine::supply_demand` counts the radius terrain, rivers, roads
  and special resources, scores sixteen commodities each way, keeps the larger of each
  pair, picks the top three, applies the position hash and negates what the city's
  routes and its caravans already carry. It runs where the original calls it: at
  founding (so founded cities now have lists and no pending refresh flag), in the
  city-totals pass every turn (when the flag `0x20000` is set or on the city's turn in
  sixteen) and after a route slot is written (both cities, before the return route
  picks its commodity; the slot writer now sets `0x20000`). The landmass size comes from
  the saved table word `+0` (`MapState::landmass_sizes`), which some scenario games
  carry as 0; maps without a table count land tiles (engine policy). The road count
  starts at 0, where the original reads an uninitialised stack slot (engine policy). Not
  shown in either client's city window yet.

- **Holding the left button for 400 ms on the map starts the map drag** (#623), as
  the original's left-press timer does (`0x40deb9` arms `0x190` ms, `0x40de0d`
  enters drag mode; read from the disassembly). Shift still starts it at once, and
  the second press of a double click never does. Both clients decide on the release
  through the shared `client::map_drag_press` (`MAP_DRAG_HOLD_MS`, mirrored in
  `play.js`). **Behaviour change:** the SDL client now acts on every left click when
  the button comes up, like the original's click handler `0x40e3b6` and the browser.
  A drag released on the unit's own tile stays a click. 9 of 10 mutations killed (the
  survivor is equivalent in the test fixture).

- **A Caravan's Go To meets the Caravan Options menu at its destination** (#566).
  The original's move routine asks `0x54bf25` on every step (`0x54cf62`), and its
  Go To branch (pass through an own city that is not the destination) is already in
  the 1,500 native caravan contexts. The engine's Go To now passes through cities on
  the way and stops before the destination city with its orders cleared, and both
  clients open the menu after the Go To command (`Human::preview_goto_gate`,
  `WorldState::goto_caravan_gate`; 10 of 10 mutations killed). A gate met at a later
  turn start only wakes the unit (engine policy); a Go To into a foreign city still
  does not establish a route.

- **Establish trade route works** (#566), after the original's `0x4338a8`
  (`tools/trade_route_check.py`, 1,500 native contexts, replayed by
  `trade_route::tests::native_trade_route_vectors`, 17 of 17 mutations killed). The
  Caravan Options menu's second item delivers the caravan: the one-time bonus (distance,
  both cities' trade, commodity and demand, techs, the research-cost cap and a roll) goes
  into the treasury and the research box, both civs' attitudes fall by 10, and the route
  is put into the slots of both cities, replacing the weakest when they are full; a food
  caravan feeds the city instead. The destination also gets a return route for its best
  supply. New `Order::EstablishRoute`, `Command::EstablishRoute` (checkpoint text
  `establish-route`, MCP `establish_route`). Cities now carry their supply and demand
  commodities (record @61..66, read from saves; not part of the checksum); the
  supply/demand refresh `0x430232` is not ported, so founded cities have none.

- **A Caravan entering its own city meets the Caravan Options menu, and Help build
  wonder works** (#566), after the original's `0x54bf25` (`tools/caravan_check.py`,
  1,500 native contexts, replayed by `caravan::tests::native_caravan_arrival_vectors`,
  12 of 12 mutations killed). Stepping a Caravan or Freight onto one of your cities
  offers "Keep moving" and, when the city builds a wonder, "Help build wonder": the
  unit's cost in shields (times the shield-row factor, like Disband) goes into the
  wonder's box, the client says how many shields are still needed and the unit is
  used up. New `Order::HelpWonder`, `Command::HelpWonder` (checkpoint text
  `help-wonder`, MCP `help_wonder`). Establish trade route, the delivery bonus and
  the Go To arrival menu are not ported yet; the route item stays hidden.

- **G's city list shows the original's item decoration** (#623), after the list
  routine `0x5493c7` (`tools/goto_check.py`, 400 `list` contexts, replayed by
  `goto_list::tests::native_g_list_vectors`, 4 of 4 mutations killed): for a
  unit whose type has the Settlers role the count of polluted tiles in the
  city's work area, and for any unit an Airport in a city of its own civ. Both
  clients append it to the row ("Roma (3 polluted) [Airport]"); the wording is
  the client's own. `GotoOffer` gains `marks`.

- **The built-in AI harasses with Pillage near a human civ's city** (#561), after
  the original AI's block `0x50b3ca` (`tools/ai_pillage_check.py`, 1,500 native
  contexts, replayed by `pillage::tests::native_ai_pillage_vectors`, 8 of 8
  mutations killed): a computer civ's land unit that can attack, has one move
  or less left and stands outside a city on irrigation, a mine or a fortress (a
  road for Partisans) with no enemy beside it, destroys it when a human civ's
  city is the nearest it knows. `Observation` gains `human_mask`. Games with no
  human civ (campaigns, headless runs) are unchanged. `WorldState::ai_pillage_block`
  is the native block (stay / pillage / pass); the engine policy is the
  observation-limited approximation of its best-score and nearest-city inputs.

- **Fortresses and airbases are drawn with the original's pictures** (`Cities`
  sheet, labelled FORTRESS and AIRBASE; the airbase shows its aircraft when one
  is in view on it), found by the tile byte's `& 0xC2` as the original tests it.
  This also fixes the provisional marks, which never drew an airbase.

- **Treaties in a human's step and attack** (#564), from the move routine
  `0x54c69b` and battle `0x541425` run natively on 1,500 contexts
  (`tools/treaty_move_check.py`, replayed by
  `engine::treatymove::tests::native_treaty_move_vectors`, 8 of 8 mutations
  killed). Attacking a civ you hold a peace treaty or alliance with
  (diplomatic-incident mask `0xD`), or taking its undefended city under any
  treaty (`0xE`), asks the original's question on both clients first
  (`ANNOYPEACE`/`ANNOYVASSAL`/`ANNOYCEASE`), an alliance is refused, and the
  senate may overrule; every attack you make then ends the treaties
  between the two civs (MAKEAGGRESSION `0x53ac50`) and marks the word
  `0x200`. New `Order::MoveSure`/`OccupySure` and `Command::MoveSure`/
  `OccupySure` (checkpoint text `move-sure`/`occupy-sure`, MCP `move`/`occupy`
  with `sure`), preview `Human::preview_step`. AI attacks keep ignoring
  treaties (engine policy: the campaigns do not change). Found on the way: the
  incident check's callers are the move (`0x54e8e6`, mask `0xE`), the battle
  (`0x541e86`, mask `0xD`, not `0xE` as `engine::incident` said), Pillage
  (`0x549094`, `0x4a368c`) and Paradrop (`0x4a9207`); the original's battle
  calls MAKEAGGRESSION for every fight. A land unit's step onto
  an ally's city is now the original's rest (`ALLIEDREPAIR`): it heals its
  hit points (doubled by Barracks), spends its movement, and loses its orders
  and its "tried to move" flag instead of attacking or capturing
  (`OrderResult::Rested`). Only land units rest (helicopters and ships beside an ally's
  city took the incident or OCCUPY paths in every native context). Not
  ported: the treaty-break consequences `0x44af04`.

- **The map draws the original's terrain-improvement pictures** (#560/#568,
  both clients with the original sheets). Roads and railroads use the
  `Terrain1` Roads and RRs rows (a hub and eight direction pieces, one per
  connected neighbour; a neighbouring road, railroad or city connects, a
  railroad draws rail toward railroads and cities), and irrigation, farmland,
  mines and pollution their `Terrain1` pictures, and rivers the sixteen
  `Terrain2` river cells (chosen by which diagonal neighbours hold a river or
  ocean, indexed as the sheet's "tile connections" diagrams show), and ocean
  tiles the coastline's four diamonds each (32 `Terrain2` crops, one of eight
  pictures per diamond by the three neighbours beside it, read from the
  sheet's land/water legend markers; an unseen neighbour counts as water), plus
  the four river mouths on an ocean tile beside a land river (toward NE, SE,
  SW or NW). Which neighbours connect is a
  presentation rule, not decoded from the original's draw routine; the crops
  and the piece directions are measured (`client-atlas-v3.json`, 74 new
  crops, the earlier 153 unchanged; test
  `installed_road_pieces_point_where_the_sheet_order_says`). The Open demo keeps the
  provisional marks.

- **Pillage (Shift+P, Orders > Pillage) is the original's** (#561), ported from
  the command `0x548c61` and the worker `0x4a35da` it ends in
  (`tools/pillage_check.py`, 2,400 native contexts, replayed by
  `engine::pillage::tests::native_pillage_vectors`, 25 of 25 mutations
  killed). A land unit with attack strength destroys one thing on its tile and
  spends all its movement; a city square or a square with nothing to destroy
  shows the CANTDO box; from two things up the original's "What should we
  destroy?" menu (farmland, irrigation, mine, airbase, transporter, fortress,
  railroad, road) lets the player pick, otherwise the worker picks (Partisans
  only a road or railroad). Next to another civ's city the pillager's and the
  owner's remembered tile are refreshed and the two civs go to war
  (`0x4545d2`); a human first answers the diplomatic-incident question
  (`engine::incident`), once where the original asks it twice. New
  `Order::Pillage`/`Command::Pillage` (checkpoint text `pillage`, MCP command
  `pillage`), on both clients. Not ported: the treaty-break consequences
  `0x44af04`, the AI's note of the act `0x4796d0`, the other-map end of a
  transporter and the AI's own use of the worker. Found on the way: the base
  probe harness clears 0x18 bytes of city slot 0 with its diplomacy table
  (fixed in the new probe; slot-0 cities are now covered), and the unit
  placement claims a tile for its civ after the tile's owner is written.

- **Shift + drag on the map is the original's map drag** (#623, #562), bound on
  both clients. With a unit selected in Moving Units mode, hold Shift, press on
  the map and release over a tile: the unit gets a Go To to that tile and takes
  its first step at once, like the original's release handler (`0x40e83b`:
  destination words, orders `0x0c`, one `0x4a3369`; replayed by
  `goto_check.py`'s map-drag contexts). A new shared input `Input::Drag`
  carries it (browser: Shift at the press, sent on release; SDL: sent on the
  button-up). Outside Moving Units mode, or off the map, a drag is an ordinary
  click at the release point. The original also starts a drag after the left
  button has been held for 400 ms (timer `0x40de0d`); that route is **not
  bound**, because the clients act on a press at once and deferring every map
  click to its release would change their timing. The list's "Pick on map"
  button stays as an opt-in stand-in.
- **G is the original's city list** (#623, #562), ported from `0x5493c7`
  (`tools/goto_check.py`, 400 new `list` contexts beside the 200 `city` ones,
  replayed by `goto_list::tests::native_g_list_vectors`, 13 of 13 mutations of
  the filter killed). The Orders > Go To command and **G** on both clients open
  "Select Destination for <unit>": the owner's cities the unit can reach, or
  the known cities when it has none, with the original's "All Players"
  toggle. Land units need the city on their landmass, aircraft the city
  within their fuel, ships a city on the same water (or one the port they are
  in touches). Choosing a city sends the unit there; **behaviour change:** G no
  longer waits for a map click. Kept as an opt-in stand-in until the original's
  map drag is bound, the list has a "Pick on map" button. Not ported: the
  Settlers pollution count in the list text.

- **The human's Go To uses the original's step finder** (#562). **Behaviour
  change.** `goto::advance_goto` and `start_goto` ask `step_finder` for every
  step and the engine's own Dijkstra route (`goto_step`, which read only the
  tiles the owner had explored and walked around foreign units) is gone. As in
  the original the finder reads the true map, so a Go To can head through
  ground the player has not seen, plans only 23 steps ahead with the route
  search and otherwise walks greedily; a unit it cannot move on is refused
  ("no known route") instead of being routed over explored land only. Kept
  as engine policy: a step onto a foreign unit is refused and clears the
  orders (a Go To never attacks), a refused move clears the orders, the cost
  map lives for one walk (the original keeps one for the whole game), and the
  finder's last direction is the previous step of the same walk. The path
  preview on the clients is its own planner and is unchanged.

- **The original's Go To step finder** (#562, #564), ported from `0x48e615`
  (`tools/gotostep_check.py`, 800 native contexts and 2,355 queries replayed by
  `step_finder::tests::native_step_finder_vectors`: the answer and the
  changes to the unit). `WorldState::step_finder` answers the direction of the
  next step for the unit's destination: the direction by signs for an adjacent
  destination, the route search `0x48c9c5` within 23 steps, else the greedy
  choice among the eight neighbours (scores from the straightness of the rest
  of the way, zones of control, own cities, rails, roads and rivers), giving up
  by clearing the orders and spending the movement. The coarse-region
  fallback `0x48dd22` is not ported (its region maps have no engine
  counterpart; the probe runs it on empty maps). The human's Go To now calls
  it (next entry).

- **The original's route search** (#562, #564), ported from `0x48c9c5`
  (`tools/pathfinder_check.py`, 800 native contexts and 1,566 searches
  replayed by `pathfinder::tests::native_pathfinder_vectors`: the answer,
  whether it flooded and the cost map after every call). The search floods
  from the destination over a 48 x 48 cost map and answers the direction of
  the best first step; its cost map is cached between calls, so a second call
  for the same destination whose start was reached floods nothing, whatever its
  budget, unit type or civ. `WorldState::route_search` takes the caller's
  `PathCache`; the post-victory reinforcement now asks it
  (`reinforcement_search`) instead of the `goto_step` stand-in.

- **The post-victory reinforcement** (#564), from the original's `0x540f35`
  (`tools/reinforce_check.py`, 2,000 native contexts replayed by
  `reinforce::tests::native_reinforcement_vectors`): after an AI civ's attack
  the original drops one of its paratroopers on the tile (from a city within
  range) or, with none, sends its land units nearby (and its allies'
  non-human ones) Go To the tile when its pathfinder finds a route. This is
  not only a nuke's aftermath: the battle routine calls it after every such
  attack. `WorldState::reinforcement` is the omniscient port; nothing calls
  it from the engine's battle yet (full-AI gate), and the pathfinder
  `0x48c9c5` is ported by the next entry up.

- **The diplomatic-incident check** (#564), from the original's `0x53aede`
  and the senate `0x5250c8` (`tools/incident_check.py`, 3,000 native
  contexts replayed by `incident::tests::native_incident_vectors`): a
  Paradrop onto an empty city of a civ you hold a treaty with now asks
  first, on both clients (a cease-fire, peace or vassal question; an alliance
  is refused outright), and a Republic or Democracy's senate may overrule the
  drop, as the original's does. Taking the city breaks the treaty
  (MAKEAGGRESSION now begins every capture, as in the original). The
  order's `sure` flag records the answer (old logs replay as before). The
  senate's per-turn roll is an engine stand-in (the original draws it from
  the combat generator). Not ported: the check's call sites in the move,
  attack and Go To routines (the engine's movement ignores treaties) and
  the treaty-break consequences `0x44af04`.

- **AI Paradrop** (#564), from the original's unit AI `0x50ee31`
  (`tools/ai_paradrop_check.py`, 1,500 native contexts replayed by
  `airdrop::tests::native_ai_paradrop_vectors`): the built-in AI's
  paratroopers now drop on empty enemy cities in range, once a turn, as
  the original's block does (an own unit next to the city gives it up). It
  works from what it sees (no treaties, no hidden units), so the engine
  may refuse a drop. The original AI never uses Airlift: only the human
  command reaches its executor. `WorldState::ai_paradrop_target` is the
  omniscient port of the block; what precedes the block in `0x50ee31` and
  the post-victory reinforcement `0x540f35` (next entry up) are not covered by it.

- **Go home and the aircraft's fuel budget** (#564, #562), on both clients,
  from the original's go-home routine `0x4a3a6f`
  (`tools/go_home_check.py`, 1,000 native contexts replayed by
  `go_home::tests::native_go_home_vectors`). **H** outside a city no longer
  sends the unit to its home city: it goes to the nearest city of yours
  (on its landmass, for a land unit); an aircraft also considers the
  nearest airbase and Carrier (a missile, a Submarine), and a human's
  aircraft only goes when its fuel reaches (the figure the unit panel
  shows). Otherwise nothing happens, silently, as in the original; a
  refuge on the unit's own tile ends its movement. The orders take effect
  at the next order pass (no step is taken at once). Go To itself has no
  fuel limit in the original (nothing in its pathfinder reads the range).

- **Fuel on the unit panel** (#564), on both clients, from the original's
  panel redraw `0x533329` (`tools/unit_fuel_panel_check.py`, 1,000 native
  contexts replayed by `air::tests::native_unit_fuel_panel_vectors`): the
  Moving Units panel writes ` (N)` after `Moves:` for a unit whose type has
  a range, N the whole moves it can still fly before its fuel runs out
  (`Moves: 8 (16)`). Land units, most ships and helicopters show none.
- **Airlift and Paradrop** (#564), on both clients, from the unpatched
  original's commands `0x54a474`/`0x4a8e2c` and `0x549316`/`0x4a9014`
  (`tools/airlift_paradrop_check.py`, 2,000 native contexts replayed by
  `airdrop::tests::native_airlift_paradrop_vectors`). **P** (Orders >
  Paradrop) drops an unmoved paratrooper standing in a city or on an
  airbase onto an empty land tile within the Rules' range, taking an empty
  enemy city; **L** (Orders > Airlift) lists the other cities with an
  Airport and moves the unit there, once per city per turn, with the
  original's refusals and the *enemy fighters may intercept* question. The
  unit-record flag `0x10` (dropped) and the city flag `0x10000`
  (airlifted) are tracked and cleared each turn. A human drop onto a city
  under treaty is refused (engine policy; the incident check is not ported).
- **Helicopters take cities** (#564), on both clients: an air unit of range
  0 occupies an undefended enemy city like a land unit (`occupy`; the
  clients ask *Confirm capture of the undefended city?*). Ships are now
  refused like other aircraft ("only ground units may occupy an enemy
  city"), and that refusal wakes the unit, as the original's does. A unit
  that takes a city enters with its damage cleared and, since the original
  keeps movement spent, with the movement its damage had cut. From the
  unpatched move routine with the capture routine `0x53c765` replaced
  (`tools/helicopter_capture_check.py`, 500 native contexts replayed by
  `air::tests::native_helicopter_capture_vectors`).
- **Units heal, and helicopters wear down** (#564), from the unpatched
  original's turn-start unit pass `0x471cdf` (`tools/unit_upkeep_check.py`,
  1,000 native contexts replayed by
  `upkeep::tests::native_unit_upkeep_vectors`). Each civ's turn start, just
  before its cities, a damaged unit that did not try to move last turn
  heals: a tenth of its hit points, more on a fortress, near or in its
  civ's cities and with Barracks, and completely in a city with the
  building for its domain (Barracks, Airport, Port Facility) or, for
  aircraft, on an owned airbase. A sentried unit healed to full wakes up
  unless it is aboard a ship. A helicopter that moved loses a tenth of its
  hit points outside a city, never its last one. Units carry the record's
  "tried to move" flag (`Unit::moved`, `0x40`), read from saves and set by
  every move attempt. Before, damage never healed.
- **Air units fly, refuel and crash** (#564), on both clients, from the
  unpatched original's move routine (`tools/air_units_check.py`, 1,000
  native contexts replayed by `air::tests::native_air_unit_vectors`).
  Aircraft pay one movement point a step and ignore zones of control. A
  city, an owned airbase or a Carrier refuels them and ends their move;
  elsewhere a turn ended with no moves left counts against the range, and
  at the range they crash with a notice (`OrderResult::OutOfFuel`, log
  token `out-of-fuel`). Skip Turn takes the same check. A surviving
  attacker of range other than 1 spends its movement; a missile is used up
  by its attack. Only Fighters attack Bombers in the open (`FIGHTER`);
  fixed-wing aircraft do not take undefended cities (`OCCUPY`). A Carrier sails with
  the aircraft on its square, a Submarine with its missiles. A land unit
  no longer attacks units at sea. Airlift, paradrop and a fuel display are
  still to come.

- **A plain move never enters an undefended enemy city** (#640). `Order::Move`
  (and MCP `move`) onto a foreign city with no defenders is refused with
  "undefended enemy city: occupy it instead"; the capture is `occupy`, which
  both clients already send. Before, the unit walked in, the city kept its
  owner and the tile owner flipped. A defended city is still an attack.
  Whether the original captures when a land unit enters such a city is not
  probed; the engine keeps capture an explicit order.
- **Client tests for ships** (#637): a loaded ship steered onto empty land
  offers landfall (Stay With Ships sends nothing; Make Landfall lands one
  unit), U makes the woken cargo active, an enemy ship asks for a naval
  attack, the map draws a ship above its cargo, and a lost Trireme opens the
  notice. They run on the fixture rules with one unbuildable placeholder
  unit turned into a ship, through a test-only world hook (engine feature
  `test-hooks`, enabled only by `totui`'s dev-dependencies).

## [0.24.0] — Ships: sea transport, naval battles and unit losses

Ships, on both clients, from routines executed in unpatched `civ2.bak`:
boarding, carrying, landfall and Unload; naval battles; cargo lost with its
ship; Trireme loss; and Marines attacking from ships. Executing the battle
routine also corrected the engine's land combat to the unpatched original:
stack kill (the old rule came from a ToTPP install with NoStackKills),
battle firepower, the difficulty adjustment and one UNITKILLED per reported
death. Also included: the v0.23.0 review follow-ups (#627). See the
readiness record.

- **Attacks from ships** (#563, both clients): only units with the
  amphibious flag (Marines) attack from a ship; any other is refused with
  the original's `AMPHIB` rule and woken. 200 more native contexts in
  `tools/unit_loss_check.py` (now 1,300 with the coast kind below; the
  first 800 unchanged).
- **Ships steered onto land** (v0.24.0 review, #633/#634/#635, both
  clients). 300 native contexts of the coast kind (evidence §Unit losses):
  - A ship, loaded or not, attacks foreign units on the shore; landfall is
    offered only on land with no city and no foreign unit. Before this fix
    a loaded ship's landfall dialog hid the attack, and Make Landfall could
    put its cargo into an undefended enemy city without capturing it.
  - A ship attacks the defenders of an enemy city; an undefended one still
    refuses it (`OCCUPY`).
  - Only a ship can make landfall (the `landfall` order and MCP command).
  - A Trireme ending its move in port no longer sinks: the original's land
    test covers the ship's own tile, and a city is land.
- **Stacks on the map** (#563, both clients): the stack's head is drawn
  (the active unit stays on top), so a ship shows above its cargo. The human
  view carries each visible unit's stack place (`HumanView::unit_stack`).
- **Unit losses and naval battles** (#563, both clients). From 800 native
  contexts of the move `0x54c69b` reaching the battle `0x541425`, run with
  the real CRT generator (`tools/unit_loss_check.py`, evidence §Unit
  losses), replayed by `engine::losses` and `WorldState::attack`:
  - **Stack kill.** A defender beaten outside a city, fortress or owned
    airbase takes every unit on its tile with it, as unpatched `civ2.bak`
    does. The engine used to kill only the defender, after a live FallRome
    battle on the reference install, which runs ToTPP's NoStackKills patch.
  - **Ships.** Ships attack ships (with their cargo) and land units on the
    shore, in both clients. A ship that loses an attack takes its cargo
    down; units sentried for it that did not fit are woken.
  - **Firepower** as the battle routine sets it: 1 on both sides when a
    ship attacks a land unit (native-checked); read from the same code but
    not exercised by the vectors, 1 for a Submarine-flagged defender, and a
    ship defending in port fights at 1 while its attacker's doubles.
  - **Difficulty.** A civilized attacker's strength is halved against a
    human defender at difficulty 0–1 and doubled for a human attacker at
    difficulty 0 (`0x5424da`).
  - **Trireme loss.** A Trireme of the human player that ends a move or a
    won attack with no movement left, at sea with no land next to it (a
    ship in port is safe) and without the Lighthouse, sinks on a 1-in-x roll (`@COSMIC`, doubled by Seafaring and
    by Navigation), with everything on its tile. Both clients say so;
    the order result is `lost-at-sea`.
  - **UNITKILLED** fires once per death the original reports: every unit of
    a stack kill, head first, and a sunk attacker's cargo before the ship.
  The 100-round campaign golden and scenario baselines are refreshed for
  the new battle rules.
- **Sea transport** (#563, both clients): land units board an own ship
  with room by stepping onto its tile; ships carry them, enter their own
  cities, and offer **landfall** when steered onto land ("Stay With Ships"
  / "Make Landfall"). **U** (Unload) wakes the cargo and activates one
  unit. From 800 native contexts of the move `0x54c69b` and the Unload
  command `0x549b3d` (`tools/sea_transport_check.py`, evidence §Sea
  transport), replayed by `engine::transport`. Covered: room, carrier and
  cargo selection, the cargo word `+0x14`, stack order, and wakes on
  arrival in port. Entering a tile now puts a unit at the head of its stack
  (native, also for land moves). Ships pay one movement point per step and
  skip the partial-move roll. MCP `unload` and `landfall`.
- **Go To evidence correction.** `tools/goto_check.py` wrote the G city
  list's city owner at record `+8`. The native owner byte is `+0x0a`, read
  by the list filter at `0x5495a2`. So every v0.23.0 G context took the "no
  own cities" branch, and the recorded lists did not reflect the case's
  owners. The 200 G contexts are regenerated. G's writes (orders `0x0c` and
  the chosen city's tile) are unchanged. `goto.json` now lists `0x56b0d3`
  as executed and watched, not replaced (#625). The step, drag and dispatch
  vectors are byte-identical.
- **Terrain-work test** (#626): the `work` vectors now run through the
  production `work_terrain_job`, so the Engineers' rate, pooling and
  completion are checked on the shipped path.

## [0.23.0] — Core play loop: unit orders, terrain work, map wrap and Go To

The everyday unit orders of the original, on both clients, from native
evidence: a feature coverage matrix checked against the install's `Menu.txt`,
standing orders (fortify, sleep, clear, disband, home city), Settlers and
Engineers terrain work, east-west map wrap and Go To. Each order's rules come
from routines executed from unpatched `civ2.bak` (the map wrap from the
verified x correction); engine-policy parts (Go To's route choice and its
refused-step handling) are labelled as such. Also included from `main`
since v0.22.0: the Milestone 17 turn-51/52 staging slices and the project
guide refresh (see the readiness record).

- **Go To** (#562, both clients): **G** and a map click (Esc cancels) send a
  unit to a destination over several turns; H outside a city goes home the
  same way. Orders `0x0c`, the destination fields (kept after the order
  ends), the dispatch of orders 12/`0x1c`, the step's orders rule and
  clearing on arrival follow the native step `0x4a3369`, checked by 900
  native contexts (`tools/goto_check.py`, evidence §Go To). The route itself
  is engine policy (cheapest route over explored tiles, wrap-aware) until
  the pathfinder `0x48e615` is ported. The original's G is a city list and
  its tile Go To a map drag; the clients' G-then-click is the drag's effect
  (#623). MCP `goto`; the path preview now wraps too.

- **East-west map wrap** (#565, both clients): units move, attack and capture
  across the seam, zones of control reach across it, and the map draws both
  edges side by side; a flat world (game-flags `0x8000`) keeps its edges
  closed. From the native x correction `0x566ae2`. The sentry, wake and
  irrigation-water neighbour tests wrap too.

- **Settlers and Engineers terrain work** (#560, both clients): **R** road and
  railroad, **I** irrigation and farmland, **M** mine, **O** transform, **E**
  airbase, **F** fortress (Settlers) and **P** pollution clean-up (Settlers),
  with the original's refusals, turns of work, Engineers' double rate, work
  pooling on a stack and completion effects. From the native job command
  `0x548073` and progress `0x4a2560` (1,680 vectors). Jobs run in the owner's
  turn-start pass. New `Order::TerrainJob`, `Unit::work`, the observation's
  per-tile `improvements`, the MCP `terrain_job` command and provisional map
  markers for irrigation, farmland, mines, fortresses, airbases and pollution.

- **Standing unit orders** (#561, both clients): **F** Fortify (Fortifying,
  then Fortified from the owner's next turn; movement spent), **S** Sleep
  (sentry; no movement spent), and *Clear orders* when the player chooses
  such a unit. Fortified and sleeping units leave the unit rotation; sleeping
  units wake when a foreign unit arrives nearby. Legality follows the native
  human commands `0x54895b`/`0x548a6e` (1,200 native vectors); the
  turn-start pass follows the native order dispatch `0x4a399a`; the wake
  ports the observation kernel's order writes and matches all 2,696 native
  observation vectors. **Shift+D** Disband asks first and refunds half the
  unit's cost to a city on its tile; **H** Set Home City rehomes in a city
  (a Caravan keeps an existing home); both from the native commands
  `0x547c1d`/`0x54884e` (300 vectors each). New
  `Order::{Fortify, Sentry, ClearOrders, Disband, SetHomeCity}`, session
  commands, checkpoint tokens and MCP agent commands
  (`fortify`/`sentry`/`clear_orders`/`disband`/`home_city`).
- **Coverage matrix** (#559): `docs/ui/coverage-matrix.md` with
  `tools/coverage_matrix_check.py` against the installed `Menu.txt`.

## [0.22.0] — Original top-band UI on both clients

- **The original top-band UI** (#439, decision 0009): both clients draw the
  menu bar and three stone panels — status (population, cities/units, date,
  gold, rates, research), info (mode, location/terrain, active unit,
  end-of-turn prompt, scroll keys) and the circular overview — over a
  full-width map. The provisional right column, its city buttons and the
  bottom status bar are gone; cities open from their tile as in the original.
  Opt-in panels and the wide-screen message column keep their owner decisions.
  Serif type and the capture-measured dark install stone replace the
  sans/flat chrome. See `docs/ui/original-frame.md`.
- **Floating city window** (#443): City Resources with the measured
  `Icons.bmp` markers, Build with progress and buy price, the 120×66 radius
  map, Info/Support/Improvements/Happy/Close with the same lists and edits,
  Food Storage with famine/deficit/blocked-growth states, and the citizen
  strip. Population uses the native triangular table (1→10,000, 2→30,000,
  3→60,000, 5→150,000).
- **Moving Units band** (#445): unit icon and health, `Moves:`, the measured
  order names (`0xff` none, 1 fortifying, 2 fortified, low-nibble 12 go to),
  the viewer's own nationality only, and `Unit (Terrain)`; `Loc:` and the
  bottom prompt stay out of this mode.
- **Stone dialogs** (#446): loaded-game modals use the install's raised stone
  panel; the setup screen keeps its flat frame. Required-choice titles stay
  on the shared heading line so header buttons never overpaint them.
- **Band focus and End target** (#439): keyboard focus in the band draws a
  gold ring; the lower-left End Turn hit area exists only while its prompt is
  shown. `Frame.turn` gives the real-input routes a turn source independent of
  the title, restoring the Open Demo walkthroughs.
- **Isotrident/Open Demo fallbacks** (#439): the shared adapter authors the
  `band`/`panel-mid` stone and resource markers, and every UI tile key in both
  atlases is checked.
- **User guide** (#432): `docs/manual.md` walks through setup, the map screen,
  units, cities, science/rates/government, reports, messages, saving and the
  experimental scenario entry, with screenshots of both clients. Its reference
  section carries the five owner-scoped original captures (`launch`, `map`,
  `city`, `moving-units`, `research`); no other original art is committed.

- **Client design direction** ([decision 0009](docs/decisions/0009-client-design-direction.md)):
  the original game is the look-and-layout target for both clients, with the
  original's top-band frame chosen over Layout B's right column. The v0.11
  prototype and shipped chrome are marked provisional where sessions read
  them. Documentation only.

- **Scenario previews suspend opponents** (#198). The running game stays at
  the same point through file selection, preflight, and failed confirmation.
  Cancelling resumes opponent work only if it was running before.

- **Scenario confirmation checks the previewed inputs** (#198): if the save,
  resolved resources, or Lua presence changes after preflight, the player
  must select the file again. The running session remains available.

- **Native saved-phase and research-entry boundaries** (#197): native-executed
  loader/round/science kernels and a conservative saved-context check. The pinned
  prefix reaches unit setup with record state intact and the transient active
  slot reset; empty-target science reaches its measured selection boundary.
  Existing factories, checkpoints and client routes are unchanged; full
  pending-choice/UI coverage and faithful admission remain gated.

- **First Original dependency capture** (#197): a separate immutable capture
  checks the known twelve-file rules/events/text/BMP set by SHA-256, retaining
  the exact raw and parsed/decoded inputs. Missing, changed, ambiguous, escaped
  or Lua inputs reject; revalidation detects source changes. Current loaders,
  checkpoints and client routes keep their behavior; no profile is admitted.

- **Classic snapshot preparation checks** (#197): a separate read-only checker
  rejects inconsistent live record identities, references, occupancy and stack
  links before boot. Installed-input field/full-world measurements retain city
  stores/caches, civ state and saved knowledge, with movement as the only
  declared world normalization. Native tail/pending-state semantics and faithful
  admission remain gated; existing constructors/checkpoint recipes are unchanged.

- **Saved initial human view in the experimental clients** (#197): eligible
  saved rounds start from stored tile/improvement, unit-visibility and city-size
  knowledge without an initial sight refresh. A separate schema-2 initializer
  replays that view and its declared transition to engine observation after
  gameplay begins. Existing schema-1/format-2 recipes remain unchanged; no
  faithful profile is admitted by this change.

- **Submarine and mixed-stack observation kernels** (#197): native-tested
  adjacent detector/stack-size gates and distinct outer-range visibility,
  including reversed stack heads and per-member order wakes. Runtime import
  and faithful-profile admission remain gated.

- **Post-processing city-memory kernel** (#197): native-tested remembered-size
  refreshes for alliance/Apollo contexts, without discovering cities or
  changing tile knowledge. Explicit snapshot and WorldState adapters prepare
  versioned import; legacy scheduling and checkpoints remain unchanged.

- **Native observation continuation kernels** (#197): stack visibility resets,
  sentry/goto wakes and an atomic stop at native contact-call boundaries. A
  pending conversation returns no partially changed snapshot. These kernels
  remain separate from runtime import and do not implement diplomatic outcomes.

- **Classic unit knowledge-update kernel** (#197): native-tested exploration,
  remembered city sizes and reciprocal stack visibility in a bounded normal
  context. Unsupported contacts, invisible/sleeping units and incoherent
  stacks reject. Runtime integration and faithful entry remain gated.

- **Classic saved-map knowledge projection** (#197): a read-only native-tested
  view of explored tiles, remembered improvements/city sizes and saved unit
  visibility. Experimental preflight now discloses the one unexplored tile
  current engine sight adds on Ph_Auto2 load. Continuing native visibility and
  faithful entry remain gated.

- **Saves resume their saved turn** (#197, first slice of milestone 17), as
  the original's loader does (static decode of `civ2.bak`, evidence §Saved
  round position).
  - **Which files:** plain single-player saves played by their own player,
    such as `Original/Ph_Auto2.SAV`.
  - **What changes:**
    - the human moves first, because earlier civilizations already moved
      that round;
    - each unit keeps its saved spent movement;
    - no turn-start step or turn events run again;
    - the map knowledge starts from the player's saved visibility and
      remembered roads.
  - **Still a fresh engine turn:** scenario files, multiplayer saves, another
    civilization, and Rules with a road multiplier other than 3. The
    preflight says which applies.
  - Experimental-path checkpoints of such saves made before this change no
    longer replay.
## [0.21.0] — Layout B and experimental scenario play on both clients

Everything since v0.20.0; the owner directed the release on 2026-11-19.
- **Layout B milestone** (#310–#316): a menu bar, a right column with
  minimap, status and unit box, the classic city window and science advisor,
  an optional order strip and message dock, the whole screen with full-screen
  mode (#321), and a side column for messages on wide screens (#337). The
  owner accepted it on both clients (#316).
- **Experimental scenario entry** (#325, owner decision 2026-11-18): open
  installed `.scn`/`.sav` files in both clients behind a preflight that lists
  every known gap.
- **Scenario support behind that entry:**
  - events (#326–#328): TEXT pop-ups, GIVETECHNOLOGY, flags and @AND,
    actions and triggers decoded from `civ2.bak`;
  - advances resolved by fixed slot ids, so the built-in AI plays more
    scenario Rules (#329);
  - scenario dates and labels (#330);
  - multi-map and ToTPP `0x33` scenarios opening on their first map (#331).

This is not faithful scenario import: #197/#198 remain the target. Source
release without new client archives.

- **Multi-map scenarios open on their first map** (#331). Save files carry
  header `raw[7] + 1` maps, as the original's own writer and loader loop them;
  Midgard (four maps) now decodes and starts in both clients and headless.
  The engine still plays one map: units and cities on the other maps are left
  out, and the preflight says how many. The walk goldens for Midgard
  were regenerated.
- **ToTPP-extended `0x33` scenarios open too** (#331). Their maps are 14 bytes
  per tile instead of 13; units, cities and the scenario parameter block are
  where classic files have them. The earlier "different 0x33 unit layout" was
  a misframing and its walker is removed. Warring States starts on its first
  map (the armies; its cities are all on map 1) with its own calendar, which
  reproduces the years the game saved; its Lua is not run. The Warring States
  walk goldens were regenerated.
- **Scenario dates** (#330), on both clients: the status panel, title bar,
  reports and Science advisor show the date the way the original writes it
  (`4000 B.C.`, `A.D. 1500`, and month calendars such as FallRome's
  `Dec 429`), using the game folder's own `Labels.txt` (Constantine's
  "Anno Domini", Fantasy's ages). The status panel's first line is now
  `date · Turn N` and the second `government · N gold`; a narrow title drops
  the turn, then the date. The scenario preflight shows the starting date.
  AE 1200 BC's scenario file is flagged 0x40 rather than 0x80; the engine now
  promotes it as the original's loader does, so its scenario calendar (and
  scenario research costs) apply: it starts in 1200 B.C., not 4000 B.C.
- The **built-in AI now plays Roman Civil Wars, AE 1200 BC and
  Constantine** (#329). Advance references in Rules now resolve against the
  original's fixed slot identifiers, exactly as the executable does, instead
  of the row comments. Those scenarios rename advances and annotate the
  comments, so the AI used to fall back to AI v1, and the research tree
  marked some advances unresearchable. The scoring tables also read only
  the first 80 unit rows, as the original does.
- **Side column on wide screens** in both clients (#337). From 16:9, a second
  column left of the right column holds this turn's messages in full and the
  earlier ones, with All messages. It replaces the message dock and the
  new-messages overlay at that width, and is on by default there. 4:3 and
  16:10 are unchanged, and so are the city window and dialogs.
- Layout B accepted on both clients (#316, owner, 2026-11-19). The browser
  (`tools/check_client_browser.cjs`) and Linux desktop
  (`tools/check_client_linux.py`, private Xvfb with XTest) real-input scripts
  play ten rounds through the menu bar and right column and write seven
  checkpoints that are byte-identical across the two clients. The owner
  reviewed the map, city window and science advisor at 1024×768 and
  1920×1080, and played the Windows desktop build. The Windows real-input
  script (`tools/check_client_windows.ps1`) was not run, and the optional
  fixture routes (unit selection, government, city panels) had no fixtures.
- Turn triggers now follow the original executable (#328):
  - RANDOMTURN rolls the original's C runtime `rand()`, the same generator
    combat uses, and already-spent events still use up their roll. The
    FallRome 50-turn reference run changed as a result.
  - TURN with `Continuous` fires on every turn after its turn. On turns 22
    and 42, a JUSTONCE TURN event whose turn has passed without it firing
    fires then.
  - TURNINTERVAL with `interval=0` fires every turn.
  - The preflight now explains the remaining event gaps:
    - BRIBEUNIT and NEGOTIATION need bribery and diplomacy, which the engine
      doesn't have yet.
    - Event sounds and videos are not played.
    - NOSCHISM has nothing to prevent, because the engine has no civil war.
- More scenario event support, decoded from the original executable (#328):
  - **Actions:**
    - TAKETECHNOLOGY, including `Collapse`.
    - DELAY timers.
    - CHANGETERRAIN, which also destroys cities and units on the changed
      tiles.
    - MAKEAGGRESSION, using the original's treaty and attitude changes.
    - CREATEUNIT now honours `Randomize`, `InCapital` and `homecity`, and
      follows the original's placement rules.
  - **Triggers:**
    - RECEIVEDTECHNOLOGY, checked at every turn start.
    - SCENARIOLOADED, fired once when a scenario starts.
  - The preflight lists the remaining partial cases. AE 1200 BC's floods and
    wars and Roman Civil Wars' delayed leaders now happen.
- Scenario events now support **flags**: FLAG, CHECKFLAG, `Continuous`,
  `@INITFLAG` and one `@AND` per event (#328). They follow a static decode
  of the original:
  - CHECKFLAG is tested once at each turn start, after TURN, TURNINTERVAL
    and RANDOMTURN.
  - Flags set without `Continuous` are cleared after that test.
  - Somebody runs the event once per matching civilization; Everybody
    combines all the civilizations' flags into one test.
  - `Count` acts as a minimum, as in the original.

  Two event-file parsing fixes come with this:
  - `@AND` second triggers no longer merge into the first trigger.
  - Parameters after a `continuous`, `InCapital` or `Randomize` line stay
    with their action.

  Parameter names now match case-insensitively. Roman Civil Wars' Gaulish
  revolt, for example, now builds up from the cities the Gauls lose.
- Scenario events now apply **GIVETECHNOLOGY** (#327): the receiver gets the
  advance through the same grant as research completion. A static decode of
  the original executor shows that it calls the same routine for a living
  civilization 1–7. A gift to the human during the round shows a discovery
  notice, and the preflight no longer lists it as skipped.
- Scenario event **TEXT messages** now open as pop-up dialogs in both clients
  (#326). Boxes fired during opponents' moves or the round wait for the human's
  turn (after any required choice); boxes the human's own moves fire open at
  once. Enter or Esc closes each, and every box is also kept in the message
  log. Macro.txt's `No Broadcast` limits a box to the triggering civilization.
  The preflight no longer lists event messages as a gap.
- **Open scenario (experimental)** in both clients (owner decision,
  2026-11-18; decision 0008). The setup screen and **Game > Open scenario…**
  list the installation's `.scn`/`.sav` files; a preflight shows the playable
  civilizations, the opponents' policy and every known gap (fresh engine turn,
  engine AI, unsupported event triggers and actions, Lua) before anything
  starts. The scenario folder's Rules, Events and art are used, with missing
  interface sheets from `Original`. Engine checkpoints of scenario games
  record the file's path and fingerprint and reload only against the same
  file. FallRome, Hannibal, Roman Civil Wars, AE 1200 BC and Constantine
  start; extended multi-map files are rejected. This is not faithful scenario
  import (#197/#198 stay the target). Sound effects (#322) are paused behind it (#325).
- Player-facing names drop the internal word "surface" (owner decision,
  2026-11-17). The title and menu bar read **ToT Engine — Original rules ·
  Turn N**, the start button **Start game (Original rules)**, the setup note
  "Generated games: …", and the desktop window and browser page are titled
  **ToT Engine**. Engine internals and historical records keep their wording.
- Use the whole screen (#321), on both clients. The logical stage stays 768
  high and widens with the window up to 21:9, so a 16:9 full screen no longer
  shows black side bars: the map screen's map grows, the right column and menu
  bar follow the right edge, and dialogs, the city window and setup stay
  centred. **Alt+Enter** or **View > Full screen** toggles full screen
  (desktop: borderless full screen; browser: the Fullscreen API). Adapters
  report the stage width and full-screen state through a presentation-only
  `display` input; 4:3 windows are unchanged.
- Two more opt-in Settings options for the map screen (#312, #313), off by
  default, on both clients. *Order buttons under the map* adds a strip with
  the selected unit's orders the client supports (Move/View, Wait, Skip,
  Found city, Activate), each sending exactly what its key sends; the map
  gets shorter by the strip. *Message log in the right column* docks the
  latest messages, newest first, with **All messages** opening the full log;
  the minimap shrinks to make room. Settings now lists seven options.
  Presentation only.
- Layout B city window and science advisor (#314, #315), on both clients. The
  city window is one framed window under the menu bar: a title bar with
  Previous/Next city, a citizens strip (workers, then the specialists to
  click), City resources, Food storage and production on the left, the radius
  map in the middle, the Info/Support/Improvements/Happy panels on the right
  and the window buttons in a footer. The F6 science advisor shows the running
  project with a progress bar, the goal, the advances available next and the
  ones you know. A new option under **Settings**, off by default, *Goal
  estimates in the science advisor*, adds the path to the goal, a turn
  estimate (a lower bound at today's science rate) and name sorting of the
  available list. Presentation only; research rules and goals are unchanged.
- Layout B map screen (#310, #311; owner choice recorded in
  `docs/ui/layout-b.md`), on both clients. A **menu bar** (Game, Kingdom, View,
  Orders, Advisors, World, Civilopedia) replaces the two button bars: every
  map command is in a menu with its key, F10 opens the bar from the keyboard,
  and an entry that cannot run right now is greyed and says why. The **right
  column** now has a minimap of the known world (a click centres the map), a
  status box (turn, government, treasury, rates, research progress), the
  selected unit, the selected city with Manage city / Choose production, and
  the end-of-turn prompt with End turn. Keys are unchanged. Presentation only:
  no orders, rules, checkpoints or recordings change. The real-input checks
  close the client through the Game menu (F10 on Linux, mouse on Windows).

## [0.20.0] — Client polish and opt-in conveniences on both clients

Owner-called milestone, 2026-11-16. Everything since v0.19.0: UI quality
package U1 (#281–#283: crisp scaling, one styling system, typography ladder,
turn feedback, overlap and click fixes) and UI package U2 (#284, all six
shortlist items from #266: message log, map tooltips, path preview with turn
counts, keyboard help, list scrolling and sorting, and the enhancements
settings screen that holds the opt-in conveniences, all off by default).
Every change is presentation-only: no orders, rules, checkpoints or
recordings change. Source release without new client archives.

- Path preview with turn counts (#284, UI package U2), a new option under
  **Settings**, off by default: with a unit selected to move, resting the
  pointer on a known tile shows the cheapest route there as gold dots, a
  number where each turn's moves run out, and "Path: arrives this turn" or
  "arrives in N turns" (or "no known route"). The search uses only what your
  civilization knows: unseen tiles are impassable, and only the foreign units
  it can see block the way or exert zone of control. It follows the engine's
  move costs (terrain, road, railroad, land/sea, zone of control) and is an
  estimate: damage, expired wonders and anything unseen can change the real
  moves. Works with or without map tooltips, on both clients; it sends no
  input, and there is no goto order yet.
- Map tooltips (#284, UI package U2), a new option under **Settings**, off by
  default: resting the pointer on a known map tile for about half a second
  shows its terrain and coordinates, river/road/railroad, any city (size,
  yours or which civ) and the units there (type, veteran, your units' number
  and moves left). It uses only what your civilization knows, and unknown
  tiles have no tip. Any click, key or wheel hides it. Both clients draw the
  same box. Showing a tip sends no input, so it never changes the game.
- Scrolling and sorting for long lists (#284, UI package U2): the mouse
  wheel pages the list under the pointer on both clients: reports, the
  Civilopedia (lists and articles), the message log, choice lists (research,
  production, government…), the checkpoint list and the city window's
  panels. Over the map the wheel does nothing. The city window's Info,
  Support and Improvements panels get a **Sort** button (listed order, name,
  shields, food or upkeep; numbers largest first). The checkpoint dialog now
  pages past eight saves; before, the ninth and later checkpoints could not
  be reached from it. Short choice lists no longer show page buttons.
  Presentation-only: no orders, checkpoints unchanged.
- Enhancements settings screen (#284, the opt-in B layer of #266): **Settings**
  in the bottom bar, or **Enhancements…** on the setup screen, holds the
  optional improvements that differ from the original, all off by default.
  They are saved in `enhancements.json` beside the saves folder and shared by
  both clients. First options: *New-messages overlay on the map* (the
  overlay from the message log, now opt-in) and *Confirm every move* (moved
  here from the bottom-bar toggle). None of them reach the game, checkpoints
  or recordings.
- Message log (#284, UI package U2): each turn's notices (growth,
  starvation, completed production, discoveries, losses, anarchy) are now
  kept for the session instead of overwriting one line. When a turn brings
  new notices, a small overlay on the map lists them, with **Open messages**
  and **Dismiss**. The side-panel **Messages (N)** button opens the full log,
  newest first, with paging. Production notices name the completed item.
  Presentation-only: checkpoints do not store messages.
- The browser client loads again (#298): since #285 its script threw at load,
  because a variable was read before its declaration, so the page stayed
  blank. It also now uses the same sans face as the desktop client (DejaVu
  Sans) instead of Georgia, so both clients share the same type ladder.
- Keyboard help (#284, UI package U2): press **?** on the map or in a city
  window, or click **Keys [?]**, to see every key: the original map orders,
  advisors (F1–F11, Shift+T, Shift+R), city-window and dialog keys, plus our
  additions. On desktop `?` comes from text input, so it works on any
  keyboard layout.
- Button labels are sized per row (#283): when any label in a row would clip
  at body size, the whole row uses the small step, so toolbars never mix two
  sizes.
- Typography ladder (#283, UI quality U1c): every client text size now comes
  from one of five steps in the shared `style` module: display 24, title 20,
  body 16, small 13 and fine 11. This replaces twelve ad-hoc sizes that were
  often one point apart. Button labels fall back to the small step instead of
  clipping. Report tabs wrap onto two rows that fit the dialog (the eighth tab
  used to run past its edge), and column headers match the table cells.
- Two overlaps fixed: the research chooser title ("Choose research") is no
  longer covered by its Civilopedia / Save pending choice buttons, which now
  fit their labels, and the setup screen's scope line no longer runs under
  the Load engine checkpoint button.
- The toolbar **Cities** button opens a city window (#292, owner choice
  2026-11-16): each click opens the next own city's workspace. With no
  cities, a small notice explains how to found one. Before this, the button
  only selected a city and scrolled the map, so it looked dead.
- Desktop clicks land where the pointer is again at every window size (#292):
  SDL already maps mouse events onto the 1024×768 logical stage when a
  logical size is set, so the extra mapping added for #281 scaled every click
  a second time. At the 1.5× and 2× default windows, toolbar buttons such as
  Research and Cities were effectively unclickable. The toolbar Research
  button also stops being a silent no-op once a topic is chosen: it now opens
  the Science advisor (current topic, progress, goal), like F6.
- Turn-transition feedback (#283, UI quality U1c first slice): the title bar
  now always carries the current round (`… · Turn 12`), and while the
  opponents run a framed strip over the map says what is happening and that
  waiting or reconnecting is safe — the end-of-turn wait is no longer a
  silent status line. The typography ladder consolidation from #283 remains
  for a visually verified follow-up.
- One styling system for every screen (#282, UI quality U1b): a single
  `style` module now owns the palette (parchment/olive tokens, the
  near-duplicate golds and text shades consolidated), the shared modal frame
  (a gold hairline around the panel fill) and focused-button chrome (a gold
  hairline so keyboard focus is always visible). Screens reference tokens
  instead of literal colors; game-data colors (civ palette, terrain accents)
  remain literal by design.
- Crisp client scaling (#281, UI quality U1a): the browser now renders at
  native device resolution at any window size (text vector-crisp, pixel art
  nearest-neighbour) instead of CSS-upscaling a fixed 1024×768 canvas; the
  desktop opens at the largest comfortable default for the display (2× on 4K,
  1.5× on 1440p, logical size on 1080p and below) and remains freely
  resizable. Logical coordinates and input mappings are unchanged.

## [0.19.0] — MCP agent interface, session recordings, headless experiments and the reports slice

Owner-called milestone, 2026-11-15. Everything since v0.18.0: the experimental
MCP agent interface (decision 0008 §MCP follow-up decisions; owner-relaxed
gate for headless generated campaigns), versioned session recording bundles,
the first headless experiment manifests, the eight-family reports slice with
the Civilopedia on both clients, MCP save tools for original saves, and client
setup memory. Source/CLI release without new client archives.

- Client setup memory (#266 shortlist): both clients remember the
  last successfully started setup — ToT directory, civilization count, human
  civilization, difficulty and map size — in a host-side `setup.json` beside
  the saves, prefilled on the next launch. `CIVTOT_HOME` still wins over the
  remembered directory; the seed is not remembered; a corrupt or out-of-range
  file quietly falls back to defaults.
- Agent report outcome (#263): every per-turn summary now records
  the living civilizations and the phase (`your-turn`/`opponents`/
  `eliminated`/`turn-limit`), so a report shows how the game ended, not just
  the agent's own economy. Recordings made before this change simply lack the
  two fields in their notes.
- Agent opponent policy choice (#261): `agent_start` accepts
  `opponents: "builtin-1"` (default) or `"ai-v1"`. The choice is recorded in
  human checkpoints (`policy ai-v1`), restored on resume — which refuses to
  re-choose it — and replayed exactly; pre-#261 checkpoints are unchanged.
- MCP save tools (#254): `save_observe` returns observer v1 frames
  of an original `.SAV`/`.SCN` AI run — with `view: "all"` byte-identical to
  `totctl observe --stream` lines, CLI-matching defaults and the same
  window/view options as `campaign_observe` — and `save_replay_verify`
  re-drives a save from an inline order log, returning the CLI replay line.
  Install-backed stdio tests compare both against the CLI on the corpus save;
  the scenario inspector stays a CLI-only Python tool, documented as such.
- Headless experiment manifests, format 1 (#203 generated-world slice):
  `totctl experiment check|run`.
  - A JSON manifest declares a generated start, a policy, rounds, seeds (random
    variation) and named variants (deliberate changes).
  - Running it writes a verifiable `.totrec` per run and deterministic
    `summary.json`/`summary.txt` into a new folder; it never overwrites.
  - Scenario starts (#197) and mixed per-civilization policies are refused
    rather than approximated.

  See docs/experiment-manifests.md.
- Agent play follow-ups (#259, #260, #263):
  - a quickstart for registering `totctl mcp` in Claude Code and Claude
    Desktop;
  - agents can buy, sell and close production at the quote shown in
    `agent_view`, refused as "quote changed" otherwise;
  - `agent_quote` previews a production switch;
  - `agent_report` gives per-turn civilization summaries and command
    statistics, live or from a recording's inert notes.

  Crates now inherit the workspace lints and repository field.
- Experimental MCP agent play (#256,; owner-relaxed gate for
  headless generated campaigns only): `agent_start`, `agent_view`, `agent_map`,
  `agent_submit`, `agent_checkpoint`, `agent_close`. An MCP client plays one
  civilization against builtin-1 opponents through the human session driver:
  filtered view only, validated revision/request-ID commands, a 200-command
  per-turn budget, and checkpoints/recordings that replay without the agent.
- MCP recording and session tools (#250 stage 1): `recording_info`,
  `recording_verify` and `recording_log` (order-log slices by turn/civ) over
  `.totrec` bundles; live in-memory campaign sessions (`session_start`,
  `session_advance`, `session_observe`, `session_checkpoint`, `session_close`)
  whose reports and checkpoints equal straight `totctl campaign` runs. Design
  proposal for the client-attached advisor (stage 2): docs/mcp-client-attach.md.
- Session recording bundles, format 1 (#206 first slice): new crate
  `tot-record` with versioned `.totrec` bundles that separate reproducible
  gameplay checkpoints, derived observer frames (perspective-labelled) and inert
  presentation notes, and bind engine/Rules/resources identities. Saves are
  atomic and never overwrite; a journal kept while recording makes interrupted
  runs recoverable. CLI: `totctl campaign --record`, `totctl record
  info|verify|recover`. Human bundles are supported in the library; client
  controls are #207. See docs/recording-bundles.md.
- Headless MCP server `totctl mcp` (#250 stage 1): stdio JSON-RPC
  transport with six read-only tools (`rules_summary`, `map_summary`,
  `events_summary`, `save_summary`, `run_turns`, `campaign_run`) whose results
  are byte-identical to the equivalent CLI invocations; campaign checkpoints and
  logs are returned inline for resume. Filesystem reads are bounded to
  `--root`/`CIVTOT_HOME`; the server writes nothing. No client attach or acting
  tools yet — see docs/mcp-server.md.
- MCP observation follow-up (#250 stage 1): `campaign_observe` returns observer
  v1 frames of a generated campaign, as all views (byte-identical to the new
  `totctl campaign --stream OUT` NDJSON), the spectator view or one civ's
  fogged view; `worldgen_summary` generates a world in memory. Existing CLI
  output is unchanged.
- Own-civilization reports on both clients (#201/#202,; owner acceptance pending):
  City status (F1), Defense (F2), Attitude (F4), Trade (F5) and Wonders (F7) with sortable columns, row selection, paging
  and drill-down into an own city that returns to the report. Engine views
  (`HumanSession::report`) are derived from the filtered view only and are inert.
- Public-figure reports on both clients (#201/#202): Ranked cities
  (F8), Score (F9) and Demographics (F11). Like the original's public reports
  (U23/U24) they list every living civilization; the score is the engine's
  native power score with its standard components, demographics give your
  value, the best civilization's and your rank. Built through
  `HumanSession::any_report` from public world figures only, and as inert as
  the own-civ views.
- Civilopedia reference lookup on both clients (#201/#202): `tot_kit::Pedia` decodes the
  profile's own `Describe.txt` (checked against an independent inventory of all nine installed files),
  with category browsing, reading, and a help button in the required research prompt that returns to
  the same choice. Unavailable in the open demo; text is never committed.

## [0.18.0] — science, rates and government on both clients

- Add the shared science/rates/government client routes to the browser and the
  standalone desktop client (#194–#196): a rates dialog (Shift+T) with the native
  caps and slider rule, session-long locks and an engine quote of treasury, taxes,
  upkeep, science and disorder; a revolution question (Shift+R; Esc cancels); a
  **required** government chooser and rate review that persist through checkpoints
  (Save and Load stay reachable); and a small science advisor (F6) with a research
  goal that only steers the suggested topic. Rates are validated by the engine
  (`Command::Rates`, `Command::ReviewRates`); read-only view fields and
  `HumanSession::preview_rates` supply goal choices, chooser turns and quotes.
- Engine (#195): voluntary revolution, native government eligibility and anarchy
  resolution (turn counter multiple of four, or the Statue of Liberty), validated by
  executed native vectors; `Phase::UnsupportedGovernment` is removed. The human
  research prompt and `SetResearch` use the native candidate list (tech-group gate
  `== 0` and the human thinning rule) and a checkpointed research goal.
- Native reference (#194): caps, slider redistribution (including the remembered
  opening value), eligibility, anarchy resolution and the research list are
  documented in `docs/evidence/` with reproducible vectors; the second-government
  fixture author is `tools/government_fixture.py` (a live original-game load of it
  is untested).
- Suppress angle-bracketed trailing prose in scenario diagnostic tokens (#235),
  retaining structural failures, inactive counts and bounded reports.
- **Compatibility:** the workspace/engine version changes, so engine checkpoints
  from earlier releases do not load (as at every release); human-session research
  lists change (the open demo offers nine topics instead of twelve), so human
  checkpoints taken in an unfinished research prompt, or that chose a thinned-out
  advance, may not replay. All-AI campaigns, hut grants and goldens are unchanged
  except for the golden's exact-version header. Preserve v0.15/v0.16 binaries and
  saves.
- **Limits:** no Windows input run, no packaged archives and no owner acceptance
  are claimed by the candidate; native prompt timing, the recommender's random
  consumption, the exact "enabled" research byte, the revolution scenario
  restriction and AI government choice remain undecoded.

## [0.17.0] — scenario inspection and entry boundary

- Add a bounded read-only scenario/corpus inspector with pinned input/resource
  hashes, distinct support levels, macro line diagnostics and compact evidence.
  Freeze a conditional first native-entry contract; no gameplay import or
  simulation is admitted by inspection (#192, #193).
- Report malformed event structures as incomplete inspection; bound coordinate
  tokens and scanner work, retain reports on input errors, and validate audit
  metadata and directive placement (#225–#230). Reject stray payload terminators
  and diagnose bounded trailing content after ENDEVENTS (#232, #233).
- Correct fallback sprites for Elephant, Stlth Ftr. and Stlth Bmbr.; clarify
  campaign-version and client/AI dependency prose (#217–#219).

## [0.16.0] — client resources and recovery

- Add a prominent Quick Start button and fresh random setup/new-game seeds,
  retaining editable fixed seeds and deterministic checkpoints.
- Give Open demo research readable presentation names and show the current
  topic without changing existing rules/checkpoint identities.
- Add an optional, separately licensed Isotrident artwork pack to both clients,
  retaining original-resource precedence; blank setup can run the small authored
  Open demo. Keep Freeciv game code/rules out of the MIT engine (#181).
- Reorganize mission/backlog and named planning milestones around ToT scenario
  compatibility, AI choice, observation, author tools, recording and optional
  queues/rally points (#191). No new release or complete-client claim.
- Preserve a queued invalid browser second click against a later third event,
  and clear obsolete pending edits so opponent reconnect recovery keeps working
  (#176, #177).
- Default city panels to Info after map/setup checkpoint loads while retaining
  the panel and list page inside an open workspace (#178).
- Document and test second tabs completing an already advancing opponent round
  through bounded tick POSTs; reads remain inert and never end another human
  turn (#179).

## [0.15.0] — city information panels

- Add own-city Info/Support/Improvements/Happy panels to both development clients
  (#157–#159). Filter supported/present units, show actual support/upkeep and
  normalized mood stages, retain panel choice across city navigation and route
  building sales through the existing explicit confirmation.
- Retain a fresh original UI panel study and 1,280 original happiness-stage
  snapshots. The owner approved the requested both-client panel route;
  independent milestone review agreed in round three (#162).
- Open own cities by double-clicking their map sprite or garrison in both
  clients. Bind the gesture to its inert first click, including delayed browser
  responses and multiple SDL events in one frame.
- Resume opponent turns across delayed browser gestures, cancel queued gestures
  on newer input, and consume invalid second clicks. Correct city-list paging
  after sales and show tile shortcut hints only where the keys apply (#163–#169).
- Cancel stale city gestures within SDL event batches while rejecting their
  gameplay actions, recover opponent turns after reconnect, and strengthen panel
  reload/upkeep/wonder integration checks (#171–#174).

## [0.14.0] — city production decisions

- Add city production progress, current-output estimates and quoted category
  switching with captured shield budgets, restoration and checkpoint continuation
  (#148–#150).
- Add explicit purchases and single-city improvement sales to both clients,
  with treasury/refund/effect previews and stale/ownership/funds guards. Paid
  items complete in the next production phase; sale effects refresh immediately.
- Retain 4,091 original-executable comparisons and recorded-play regression
  routes. The owner confirmed the requested both-client production routes work
  (#151); independent review gates publication.

- Preserve browser focus-event order when an older asynchronous state refresh
  completes after a newer blur (#146); retain the v0.13.0 tag unchanged.

## [0.13.0] — city workers and specialists

- Replace the rejected preview's selection handling with shared render/hit
  selection in both modes, stable stack choices, selected-unit sprite blinking
  and ready/exhausted/new-turn selection transitions. Different-unit actual mouse
  routes and sprite-body pixel checks now cover the missed owner interaction;
  owner confirmed both clients and the new city route pass.
- Add immediate worker/specialist commands and own-city radius/storage/detail
  views through the recorded human-session boundary (#135). Native packed edit
  branches match 1,548 original-x86 cases; wrong/stale/blocked input is inert.
- Address first-review findings: include excess entertainers in finance/mood,
  preserve same-city keyboard input within SDL batches and browser focus while
  busy, move the Viewing cursor visibly, and correct acceptance/reference docs.
- Make current city production explicit and focus End turn for Enter after unit
  exhaustion, preserving explicit button navigation and stale-input protection.
- Add a shared city workspace to browser and native desktop: worked-radius
  inspection, citizen roles, food/finance/mood feedback, city navigation,
  production picker and persistent immediate edits (#136).
- Pass real-input continuation checks in browser and native Windows/Linux,
  including a population-five fixture generated through 72 ordinary recorded
  turns (#137). Owner acceptance passed; independent milestone review agreed in round two
  on #138 at the exact tagged SHA.


## [0.12.0] — first playable human turn, browser and desktop

- Add `totplay`, a packaged loopback Rust host/browser client, and `totdesktop`,
  a standalone SDL2 Windows/Linux window. Both use the shared atlas/controller,
  validated human session and local checkpoint slots (#128–#131).
- Support generated Original surface setups, map inspection/pan/zoom, stack/unit
  activation, adjacent land movement/combat and limited city occupation, wait/
  skip, named founding, own-city inspection/production, required research and
  explicit end-turn/opponent processing. Confirm attacks/capture and optionally
  every move; required choices are never silently answered.
- Retain last-seen terrain and foreign-city information in human views, keeping
  later hidden changes private. Human checkpoint format 2 binds reconstructed
  knowledge as well as world/log/resources. Preserve pending research/founding,
  partial opponents, private policies and retry receipts. Invalid loads preserve
  the current game; existing slots cannot be overwritten.
- Prove native SDL2 feasibility on Windows/Linux (#126), add the shared driver
  and resource decoder (#127), and retain dependency/runtime notices. Packages
  contain no game artwork, Rules, original saves or fonts.
- Verify both renderers through real browser/OS input, generated combat/capture
  routes, checkpoint continuation and cross-platform byte comparisons. Owner
  confirmed ten rounds in both clients with no blockers. Candidate review and
  tagging follow docs/milestone-review.md; readiness: docs/v0.12.0-readiness.md.
- Full city/government/diplomacy, SAV/scenario import, multi-map and sustained
  campaign acceptance remain later work. Full original-AI reconstruction stays
  behind completion of the playable-client track.

## [0.11.0] — UI discovery, reviewed design and client planning

- Inventory 33 representative original UI/workflow groups across standard,
  FallRome, Fantasy transfer and a classic custom scenario, including unsupported
  Lua and invalid-import diagnostics. Retain numeric source/capture identities,
  explicit unknown branches and no original screenshots/assets in Git (#107).
- Add a nine-screen interactive design prototype, detailed decision/view
  contracts and an owned-install artwork preview. The latter reads BMP/GIF
  resources locally; all prototype gameplay remains simulated. Six install-free
  resource/HTTP tests and an optional real-browser artwork/interaction check
  cover the preview. No playable-client or native-renderer parity claim.
- Record owner acceptance of both a playable browser and ordinary standalone
  desktop client, together in the first playable milestone; local browser hosting,
  generated standard-game scope, immediate movement with attack/capture
  confirmation, and immediate city edits like the original.
- Audit shared human-session, visibility, asset and checkpoint gaps; create
  milestone 10 and stories #126–#131 for desktop feasibility, shared driver/views/
  resources, both adapters and human checkpoint acceptance. Later import,
  city/government/diplomacy, reports, scenarios and sustained campaign validation
  remain separately scoped; release versions/counts are unassigned.
- This release is discovery/design/planning. Full original-AI completion and
  pluggable AIs remain gated behind playable-client work. Toolkit adoption still
  requires Windows/Linux feasibility. Existing campaign checkpoints require the
  exact engine version, so v0.10 checkpoints are rejected by v0.11; no migration
  or human-session checkpoint is delivered here.

## [0.10.0] — built-in opponent: research and land campaigns

- Add the original research selection kernel, including CRT consumption and
  human recommendation filtering, checked against 512 isolated native contexts.
  Add full advance valuation: leader/context adjustments, dependency priorities,
  wonder expiry, growth and naval development; 12,800 values and 128 complete
  choices match original execution without callee replacements (#106).

- Add parsed Rules/world research adapters and the native selector eligibility
  gate, checked against 1,400 saved-input scores and 84 complete choices across
  Original/FallRome positions and six difficulties. Verify leader trait loading
  and annotated technology references; retain the existing player boundary.

- Integrate observation-only `builtin-1` research, expansion and military policy
  through saved-game play/browser observation and generated campaigns. Default
  generated campaigns and browser observation to this policy; retain
  explicit policy identity and deterministic checkpoint continuation/replay.

- Add validated surface city occupation through the player interface, including
  CITYTAKEN effects, ownership, plunder, building/population loss, displaced
  units and destruction. Retain 843 native capture-kernel vectors; complete
  capital/diplomacy/technology/transport capture handling remains outside scope.

- Remove the stale "comparison pending" label from `totctl worldgen`
  (non-blocking v0.9 review follow-up #111); retain its engine-designed caveat.

## [0.9.0] — generated-world campaigns

- Add deterministic engine-designed surface worlds and `totctl worldgen` MP
  export, with calibrated climate/relief and sea-connected basin drainage.
  Decoder round trips do not claim original-game MP import.

- Complete the controlled generator coverage comparison (#90): ten original
  worlds versus 64 engine holdout seeds pass the frozen land/biome/river mean
  budgets. Record source/RAM checks, native region inputs, inspected renders
  and the substantial remaining coastline/patch-coherence differences.

- Add fresh generated-world AI campaigns (#91): `totctl campaign`, explicit
  initialization policy, versioned engine replay checkpoints, strict Rules/setup
  identity, deterministic continuation and a scheduled 32-seed autoplay suite.
  Retain an authored-rules 100-round checkpoint golden and numeric trajectories
  using authored and user-supplied Original Rules. No native SAV compatibility
  or original new-game/AI parity is claimed.

- Correct the historical framing table to show native-verified u32 unit/city
  identities and point to the superseding evidence (review follow-up #109).

## [0.8.0] — AI v1 + economy depth

- Refresh hut-facing landmass flags from current surface military, cities and
  diplomatic state; 512 native contexts match the World/Rules adapter.
- Add Great Library follow-on grants, globally expiring Colossus/King Richard
  tile bonuses, naval wonder/advance movement and damage rounding, and the
  one-shot veteran exemption. Correct the name of wonder slot 20 to Eiffel Tower.
  New checks cover 512 Library, 168 tile-yield, 1,024 movement and 512 veteran cases.
- Verify recurring positive route trade together with final corruption and all
  city totals: 140 complete original-executable cases, including 40 with corruption.

- Verify 64 sustained live barbarian phases: 200 allocated units and all
  mechanics CRT states match. Correct sea-arrival admission to import landmass
  word +4; regenerate fingerprints for that field.
- Reuse civ-wide improvement prerequisite resolution in economic observations;
  preserve AI behavior while avoiding repeated tree parsing per city/item.
- Integrate combat walls/fortresses, Palace protection and active wonders;
  add native-checked air defence and land modifiers (1,536 + 1,024 contexts).
  Casualties retain stable slots, and dead units no longer obstruct movement.
- Verify the surface turn loop against 50 original-written Wine saves: 500
  controlled city transitions and civ treasuries match exactly. Numeric evidence
  retains source/save hashes; raw saves stay outside the repository.
- Extend AI v1 with food/support-aware expansion, economic investments,
  upkeep budgeting, stable garrisons and cautious visible-target unit handling.
  Own-city economic observations respect privacy; production honors unit civ
  masks. Fifty-turn runs are deterministic and replay; derived original/engine
  power curves document development and policy differences.
- Reuse deleted city slots, apply the original 255-slot append limit and
  last-slot deletion extent; retain city identity counters across removal.
  Native checks cover 46 allocations, 15 deletions and four identity writes.
- Replace the old city-growth approximation with the decoded surface city phase:
  signed food debt/growth, workers, collection, support/disbands, post-production
  totals, unrest/celebration and forced human anarchy. The actual round loop
  matches 500 controlled native city transitions over 50 rounds; the live-save
  acceptance gate remains open. New Libraries affect post-production science;
  newly detected unrest stops the following production phase.
- Decode original worker allocation and radius availability; check 1,024
  synthetic allocations, 156 saved radii and 3,276 tile yields. Combined
  city totals match 312 native executions with fixed/automatic workers.
  Food transfers now affect
  city food totals; stored caches are distinguished from native recomputation.
- Implement Leonardo's last-candidate upgrades (clearing veteran), Eiffel Tower's
  diplomatic changes, Manhattan's reputation adjustment and Apollo's surface
  map/city knowledge refresh. Native comparisons cover 256 Leonardo cases,
  256 diplomatic mutations and 32 Apollo maps. Research and hut grants now
  invoke Leonardo, and obsolete production respects civilization masks.
- Decode civilization flags/reputation/attitudes, city knowledge and the map's
  seven remembered-improvement arrays; retain them in deterministic state.

- Refresh population/city landmass caches and original power scores/ranks at
  round close, so hut and late AI-row inputs change during play. Ranking
  matches 256 synthetic and two saved-input native executions; city cache
  accumulation matches 128 native cases. Landmass strategy flags and original
  full city-phase ordering remain open.

- Round-end surface barbarian arrivals now use the original timing, site search,
  treasury chance, technology-selected ships/raiders and CRT stream. Native
  comparisons cover 1,024 synthetic contexts (successful allocation and UI
  boundaries); sustained live-game arrival parity remains open.

- **Calendar:** turns now update the raw date using the original difficulty
  tables and decoded scenario increments/start dates (324 native vectors,
  both reference dates exact). Undecoded 0x33 scenario calendars retain
  their date. Runtime research now respects leader-group restrictions,
  checked against both original research/hut gates.

- **Hut outcomes (#79, in progress):** original global-tech mercenary
  choices, late-year gold doubling, tribe site gates and late tribe
  population/buildings, saved landmass dispatch, leader-specific nomads,
  scroll legality and surface barbarian rings. 1,664 native vectors cover
  outcomes, conditional CRT draws and spawn requests. Tribe creation
  preserves the explorer without a temporary settler; new hut units get
  full movement. Eight controlled live entries now match outcomes, gameplay
  CRT and mutations; runtime AI-cache refresh remains open.
- **Unit creation:** reuse deleted slots and apply original capacity
  reservations (124 native cases), insert at the stack head and retain
  human mercenaries' nearby home city. Unit/city identities are full
  32-bit fields; engine-issued identities remain unique after deletions.

- **Treasury and upkeep:** city taxes now credit the civ treasury outside
  anarchy/disorder; original human-mask upkeep, Barracks adjustments,
  Fundamentalism/Adam Smith exemptions and bankruptcy building sales are
  implemented. Formula checks cover 1,000 synthetic and 490 saved-input
  original-x86 cases, plus the original bankruptcy mutation path.
- **Happiness and disorder (#86):** decoded happiness stages, luxury and
  specialist balancing, improvements/wonders and military inputs; city
  happiness now refreshes after production and controls the following phase.
  The arithmetic matches 1,000 original-x86 cases and native recomputation
  on 156 saved city inputs. Fifteen FallRome stored values also differ
  when original bytes recompute them; full-turn parity remains open.
- **Wonder lifecycle (#88, in progress):** player orders can select unbuilt
  wonders; completion registers the city, discards overflow and prevents
  duplicate or destroyed wonders from being rebuilt. Darwin grants two
  discoveries with subsequent choices left to the player. Human ordinary
  improvement completion now also discards overflow, as the original does.
- **AI production rows (#89):** corrected default difficulty rows and
  decoded the turn-200 adjustment using the saved power leader, wonder
  state and live knowledge masks. All 1,108 arithmetic cases match the
  original x86 fragment, including signed masks for civ 7.
- **Recurring trade-route income (#85 slice):** decoded partner trade caches,
  commodity/partner slots, domestic rounding and connection/building bonuses;
  route arrows now enter city trade and finance. The original x86 loop agrees
  on 288 synthetic cases. Route creation, delivery rewards, supply/demand
  refresh and non-surface routes remain open.
- **Roadmap amendment:** v0.10.0 targets a built-in AI resembling the
  original game's behavior. External AI protocols and tournaments move
  after the playable client; their version is unassigned. v0.11.0 begins
  UI discovery, owner-reviewed design and milestone decomposition; client
  implementation spans later milestones whose count/versions remain open.
- **Science and tax split (#87):** decoded city rates, specialist slots,
  rounding, improvement/wonder multipliers, Fundamentalism and
  Capitalization; city science/tax outputs refresh each turn. Every
  FallRome science/tax record (146 cities) and the current standard save
  (10 cities) match from stored trade/shields; route income and maintenance
  are integrated in the completed city phase.
- **Per-civ research (#82 dependency):** decoded research targets,
  progress, cost counters and cost calculation; `SetResearch` orders,
  discoveries from city science, and shared hut advance bookkeeping.
  The cost formula matches the original x86 routine on 1,014 cases;
  recorded saves check 20 increments and four discovery resets.
- **AI v1, first increment:** `totctl play/observe --ai-v1` adds
  deterministic research choices to AI v0. A 50-turn real-save run gains
  14 advances and replays identically; the final policy adds expansion and
  economy handling described above. Original power rankings now refresh.
  Late spaceship bonuses, further discovery hooks and unlocated ToTPP
  scenario-tail research remain outside this release.
- **Capital connections (#84):** road/rail paths and airport fallback now
  scale shield waste. The decoded land-path calculation matches original
  x86 execution on 123 saved city/capital pairs and 12 invented cases.
  FallRome shield totals improve from 143/146 to 145/146 exact; Aventicum
  has a stale saved cache: all 156 fixed-worker native shield recomputations
  now match. Non-surface paths and scenarios replacing the
  hard-coded land pathfinding unit type remain open.
- **Review follow-up #105:** replace the stale autosave diff reproduction
  with the existing T4PAIR inputs and remove its dead golden mapping.

## [0.7.0] — Browser observer

- **Observation stream (#80):** read-only boot/per-turn snapshots with
  spectator and per-civ fog views, canonical orders/results and checksums;
  verified order-log replay emits the same frames.
- **Browser observer (#81):** `totctl observe` serves a local viewer with
  original geometric tiles, units, cities, turn stepping, play/pause,
  timeline, fog selection, and portable NDJSON replay download/import.
  A new seek or restart cancels pending generation after the current turn;
  malformed archives leave the current replay intact.
  `--replay` watches a verified order log; `--stream` exports offline.
- Synthetic and real-save 100-turn stream/replay equality checks;
  optional Playwright control/render smoke test. See
  [browser observer](docs/browser-observer.md).

### Known limits

- Surface map only, with the existing engine fog rules.
- Events in frames are canonical orders/results and turn records, not an
  exhaustive list of internal simulation effects.
- The local server and browser cache history in memory; very long games
  and large maps can use substantial memory.
- Replay from an order log needs the same save, rules, events and build;
  portable archives contain every fog view and the full map by design.

## [0.6.0] — AI v0

An all-AI game now runs headless. AI v0 (an engine-designed player)
explores, founds cities and builds; production switches obsolete units
and makes veterans; goody huts pay out. A 100-turn all-AI game on a
standard save grows 10 cities to 50, and replays bit-exact from its log.

### Engine

- **Goody-hut outcomes** (#79, `engine::huts`), decoded in part from
  `hut_outcome` (`0x54ab80`):
  - **decoded and implemented:** the CRT draws, `rand()%5` with the
    human `rand()%3`, the case dispatch and its redirects, metals (25/50/
    100 by difficulty) and scrolls (`rand()%100`, then a scan for a
    researchable advance);
  - **simplified, flagged:** tribe (a size-1 city), mercenaries (the best
    defender), nomads (Settlers), barbarians/nothing (nothing);
  - entering a hut applies the outcome (`MoveOutcome::hut_outcome`).

- **Obsolete units** (#77) and **veterans** (#78), decoded from the
  production step (`0x4c63b0`, `0x4c6728`):
  - a unit build switches to the same-role successor once the civ knows
    the obsoleting advance;
  - new units are veteran from Barracks (or wonder 7) on land, from a
    Port Facility (or wonder 3) at sea, and from an Airport in the air.

- **AI v0** (`engine::ai::AiV0`, #75/#76):
  - a deterministic engine-designed player: it explores, founds cities,
    garrisons them, and builds defenders and Settlers;
  - a 100-turn all-AI game on the standard save takes 10 cities to 50,
    every civ founds cities, and the game replays bit-exact
    (`crates/engine/tests/ai_install.rs`);
  - `totctl play --ai`.
- **`FoundCity` order** (`engine::founding`), decoded in part from
  `create_city` (`0x432810`):
  - decoded: the record's initial values, the first city's Palace, and
    the first build (the best defender per cost). Flag `0x20000` is a
    transient refresh-pending bit: the city-totals pass clears it, so the
    engine clears it in the turn's production step (review #102);
  - engine rules, flagged: the name, the first worked tile, founding
    validity and the Settlers population cost.

### Known open

- **Hut outcomes (#79), partly:** tribe city size/buildings, the
  mercenary unit, case 3 (barbarians vs nothing), the landmass-claim
  forcing and the site-value redirect. Barbarians go with RG-9 (#83).
- **City founding:** the name lists, the first worked tile, founding
  validity and the Settlers population cost are engine rules. The
  large-water flag `0x200000` is not set (the engine map has no landmass
  table).
- **Type-table bytes not yet mapped to Rules:** +0x14 (availability) and
  +5 & 0x10 (veteran exemption).
- **AI v0:** simple by design. Research choice waits for per-civ
  research progress (v0.8.0).

## [0.5.0] — Player interface

Every civ is now driven by a player behind a headless interface. A player
gets an observation of what its civ sees and returns validated orders; a
game is recorded as an order log and replays bit-exact from save + seed +
log (decision 0003, story #74). This is the boundary that AI v0, the
browser observer, external AIs and the SDL2 client plug into.

### Engine

- **`engine::player`:** every civ is driven by a `Player`.
  - **Observation:** own units and cities (with output), what the civ
    sees (per-civ visibility, tile byte +4), and foreign units in sight.
  - **Orders:** `Move` (or attack), `SetProduction` and `EndTurn`, each
    validated; a rejected order changes nothing.
  - **`Game`:** drives turns and writes a text order log (orders, results,
    per-turn checksums). `Game::replay` re-drives a game from the save,
    seed and log, and stops at the first divergent line.
- **`RandomPlayer`:** random orders, legal and not; its own generator,
  so it cannot change the world's dice.
- **Replay tests:** all-random play replays bit-exact on the synthetic
  save (CI), FallRome with events, and a standard-game save.
- **`totctl play` / `totctl replay`.**
- Fog is the engine's rule, not decoded: a civ sees distance 1 around its
  units and the city radius, and seen tiles stay seen. Visibility is in
  the checksum (run50 regenerated, checksums only).

### Known open

- **Orders not yet available:** `FoundCity` and `SetResearch` come with
  AI v0 (#75). Founding a city needs a city-creation decode.
- **Fog:** the engine's own rule, not the original's reveal rules.
- **Turn order:** civs act in index order, an engine choice.
- **Logs:** the order log is text; the JSON protocol is #92.
- Carried from v0.4.0: see the issues on milestones v0.6.0 and v0.8.0.

## [0.4.0] — Minimal production

Cities now produce headless: tiles yield food, shields and trade as the
original computes them, corruption, waste and unit support are applied,
and shields fill the box until units and improvements complete. Every
formula is decoded from the unpatched `civ2.bak` and replayed against
game-written city records (evidence §T1-4).

### Engine

- **Tile yields** (`engine::yields`), decoded from the original's tile
  yield function (`civ2.bak 0x4c22a7`):
  - the inputs: special resources, the grassland shield, irrigation,
    mines, roads, rivers, railroads, pollution, and the buildings,
    wonders, government and despotism penalty that apply;
  - a city's worked-tile sum matches the game-written records: 9/10
    standard-game cities exact, ROMFALL food 144/146.
- **City totals** (`WorldState::city_output`): corruption (`0x4c35a2`:
  capital distance, government factor, difficulty for human despots,
  Courthouse/Palace), production multipliers and waste (`0x4c3919`).
  - Trade after corruption is exact in 145/145 ROMFALL cities without
    routes and 10/10 standard-game cities.
  - Shields, after unit support (`unit_support`: free units by
    government from @COSMIC): 143/146 and 10/10. The road connection to
    the capital and trade routes are still open.
- **Production** (`engine::production`, in `run_turn`):
  - net shields fill the box; units and improvements complete at
    `cost × rows`;
  - human rows come from @COSMIC; AI rows from difficulty
    (runtime-confirmed);
  - the std-lab one-turn box transitions match 53/70 (the misses are
    stale stored shields, see T1-10);
  - `totctl run` prints a `built` count; FallRome 50-turn golden
    regenerated.
- `City` gains worked tiles, buildings, flags and the build item. The world gains
  per-civ government and advances, and the raw tile improvement byte (all
  in the checksum).

### Oracle

- `tools/oracle/load_save.sh`: load a save through the launcher.
- `tools/oracle/corrhook.py`: log calls of the corruption function.

### Known open

- **Road connection to the capital** (`0x471a13`): it scales waste.
  ROMFALL shields replay 143/146 without it.
- **Trade routes.**
- **Fundamentalism's free-unit flag.**
- **Production gaps:**
  - obsolete-unit switching;
  - wonders (ids ≥ 40);
  - veteran units;
  - the AI rows adjustment after turn 200;
  - AI build choice: an item, once chosen, repeats.
- **Turn order:** the original recomputes shields at processing time,
  after growth; exact turn-pair parity is T1-10.
- **Not modelled yet:** happiness/disorder, science and tax.

## [0.3.0] — Reproducible new game

A new standard game in the original is now reproducible, and the engine
reproduces its start:
- the oracle pins the four entropy inputs;
- `engine::placement` places every civ draw for draw like the original;
- goody huts come from the map seed;
- tile records and the unit/city tables are read in the game's own
  framing.

Two decoder errors from v0.2.0 are fixed: the road/rail bits (they were
fog bits) and city-chain framing on fresh games.

### Oracle / RG-2

- **Reproducible new-game starts.** A new standard game depends on four
  inputs:
  - the NR state;
  - the CRT state;
  - the five world parameters (drawn before City Style);
  - the map resource seed (`GetTickCount() & 0x7fff`).

  `tools/oracle/seeded_start.sh` pins all four, so the same pins give the
  same turn-1 autosave (evidence §RG-2 reproducible starts). The
  "seed word" at save 686/688 is the civs-in-play mask.
- `tools/oracle/randhook.py`: call-site logger for the CRT `rand`.
- `tools/oracle/launcher_pick.py`: picks the launcher's game type from the
  screen. Replaces the `Up×4` key count, which flipped between two game
  types on alternate runs.

### Formats / engine

- **Map tile records are read in the game's framing.**
  - Records start right after the 7 B/tile block; the 2 bytes after the
    maps are a trailer.
  - Index = `y·w + x/2`.
  - Terrain, river and special were already right.
  - Road and rail were not: the old bits were the next tile's fog
    (ROMFALL roads 461, not 3,497).
  - New tile accessors: unit, city, landmass, visibility, fertility, owner.
  - `SaveFile` gains `barbarian_level`, `civs_mask` and `landmass_table`.
- **`engine::placement`** (RG-2): civ start placement, decoded from the
  original. Three oracle worlds replay draw for draw (568 CRT draws,
  15 starts).
- **Goody huts** (RG-2): derived from the map seed (oracle-checked). Any
  unit entering a tile makes its civ the tile owner, which takes the hut;
  `MoveOutcome::hut` reports entries (outcomes not decoded yet, RG-11).
  The engine tracks tile owners and the resource seed (in the checksum).
- **Units and cities are framed by the save's own counts** (i16@698 /
  @700), in tot-kit and the Python walker. Fresh games with few cities now
  parse.

- City and civ names decode as Latin-1, and the save editor encodes renames
  as Latin-1 (#69).
- `engine` example `headless_demo`: boots FallRome, fights one battle and
  narrates N turns.

### Planning

- Decision 0002: every civ is driven by a player behind an interface; an
  all-AI game is the default. Observing and playing are the two main
  goals.
- Release ladder (BACKLOG.md): small releases, one theme each:
  - v0.4.0 minimal production;
  - v0.5.0 player interface;
  - v0.6.0 AI v0;
  - v0.7.0 browser observer;
  - … v0.11.0 minimal SDL2 playable client.
- `civ2.bak` in the install is the original unpatched executable
  (`docs/environment.md`).

### Known open

- Goody-hut outcomes (RG-11): the engine reports a hut entry and applies
  no effect.
- Barbarians (RG-9). The per-map huts-enabled bit (RAM `0x5f5ed6`) is not
  located in saves; the engine assumes huts on.
- Multi-map files (Midgard) still do not frame units and cities.
- Placement branches decoded but not oracle-exercised: hut and occupancy
  rejections, the 2000-try relaxations, the flat-world margin, and preset
  Earth starts (not modelled).
- Carried from v0.2.0: tile yields and production, per-civ techs, special
  combat cases, east-west wrap in movement, T1-10 parity.

## [0.2.0] — Headless game loop

ToTEngine boots the original's scenarios **and standard-game saves** into a
world state and runs them headless: movement, combat, macro events and city
growth, each checked against the original game (Wine oracle + RAM access) or
against its own documentation (`Macro.txt`). **Scope (owner decision,
2026-11-03):** RG-2 (start placement from the game seed) moved to v0.3.0.
The new-game entropy source is not found yet; see evidence §RG-2.

### Engine

- **Turn loop** (`engine::turn::WorldState::run_turn`): city growth,
  TURN/TURNINTERVAL/RANDOMTURN events with their effects applied, and
  movement reset. Deterministic: same save + seed + rules gives the same
  fingerprints. Checks: asset-free 50-turn test in CI, FallRome 50-turn
  golden (`docs/evidence/fallrome-50turn.txt`), and a standard-game save
  (`standard_game_install.rs`).
- **Movement** (T1-3): Rules columns oracle-proven; thirds, roads/rail,
  ZOC, domains. One step per request: the destination must be one of the
  8 diamond-grid neighbours, for moves and attacks alike. East-west map
  wrap is not modelled.
- **Combat** (T1-6): the original's two generators, decoded and shipped:
  - the NR LCG `rand_int`, runtime-verified;
  - the MSVC CRT `rand()`, which drives combat.
  Round formula, attack/defence strength (incl. ToTPP's hooks),
  promotion, defender choice and damage persistence. **Six oracle battles
  are bit-exact, three of them predicted from seeds we wrote.** Combat is
  wired into `move_unit`.
- **Events** (T1-7): `@IF/@THEN` parser and interpreter. Matching and
  CREATEUNIT/CHANGEMONEY/GIVETECHNOLOGY/CITYTAKEN semantics were corrected
  against `Macro.txt`. Effects change the world (`engine::effects`):
  treasuries (oracle-proven field), units created. Kills fire UNITKILLED.
- **Cities** (T1-4): economics fields oracle-verified. The growth model
  replays the standard-game lab series: of 126 checked transitions (10 of
  them growths), 125 match exactly, including 9 of the growths. The one
  mismatch (Ur, turn 40→41) is listed.
- **Research/wonders** (T1-5), **rules model** (T1-1), **world state +
  checksum** (T1-2).

### Formats

- **Unit and city records are read in the game's own framing.** Both
  walkers had units 6 B late and cities 34 B late, so every city carried
  the next city's coordinates and boxes. Proof: a unit standing on a city
  is homed there 349/349 (evidence §Record framing FIXED). City owner is
  u8@10, size u8@11. Unit fields decoded: veteran, damage, orders, home,
  stack links.
- Save fields: game flags @652, human mask @687, treasury (civ block
  i32@10), civ-name slots.
- **Save writer** (T1-8): surgical `0x32` edits, a byte-identical round
  trip, and an edited save loaded by the original.
- Standard-game setup byte-map (RG-1).

### Oracle rig

- RAM-level unit driver (`unitram.py`), RNG slot tools (`rngslot.py`),
  live combat-frame polling, and `/proc/<pid>/mem` writes for `.text`
  patches.
- Standard-game lab scripts, and the derived growth series generator
  (`tools/growth_series.py`).

### Known open

- RG-2 (moved to v0.3.0).
- Combat special cases: pikemen bonus, ships, air, improvement-dependent
  bonuses (fortress, walls, coastal fortress, SAM, SDI). Wonder
  obsolescence needs per-civ techs.
- GIVETECHNOLOGY is reported but not applied (no per-civ techs).
  CREATEUNIT's "valid location" rule is the engine's own.
- Tile yields, production items, unrest. The turn-loop step order is the
  engine's choice. Parity with the original's per-turn saves is T1-10.
- The `0x33` record framing was not re-checked.

## [0.1.0] — Tier 0: format toolchain & reconnaissance

First release: ToTEngine reads the original game's data — every claim proven
against real game files, evidence committed under `docs/evidence/`.

### Formats decoded & proven

- **`Rules.txt`** — all 22 sections to JSON (`totctl rules`).
- **`.MP` maps** — both flavors: stock ToT 3-byte slots *and* the ToTPP-era
  paired-slot variant (AnticChina); terrain/river/specials/improvements/void;
  renders as PNG (`totctl map`, `--scale`, overlays via `scnmap`).
  World.mp renders as Earth with correct biome latitudes; river bit 0x80
  corrected from an earlier mis-attribution.
- **`.SAV`/`.SCN` base (`0x32`) front** — section walk verified byte-exact:
  settings, civs, transporters, turn/year; embedded map (visibility 7 B +
  6-B-stride tile fields: terrain &0x3F, special 0x40, river 0x80; road
  0x40 / rail 0x80); unit records (x/y, type→@UNITS,
  owner with 0x10 leader bit, per-save re-assigned ids — garrisons-on-cities
  145/146 measured per file by the walker); city records (name, x/y;
  the city-size-like short sits in the two bytes before each name —
  exact field boundary open).
- **ToTPP `0x33` extension** — tail framing (`LUAE` + serialized Lua state
  as plain text + `EVNT` trailer) and the mid-region, with an exact
  decomposition on the four-file Warring States ladder and falsifiable
  structural checks in the walker: `[32+15×surface per-tile arrays][40 B
  units][4 B][92 B cities][fixed post-city]`; 0x33 unit layout differs from
  the 0x32 base (id@0 sequential, logical signed coords, type@18, owner@19).
  ToTPP writes plain 0x32 for non-Lua scenarios (oracle-verified).

### Toolchain

- Rust workspace `tot-kit | engine | lua-host | totctl | totui`; MP decoder
  ported and cross-validated against the Python probe on the corpus maps —
  enforced by `make test` via `docs/evidence/crosscheck-mp.json`; terrain
  mask is per-layout (stock `0x7F`, ToTPP paired `0x3F`); CI on
  fmt + clippy + tests.
- `tools/totctl.py` — reference probe (rules/map/save/diff/scnmap),
  stdlib-only, `CIVTOT_HOME` for the install root.
- Golden-file harness (`make test`): 21-entry evidence corpus (all 8
  FallRome variants + Midgard ×2 + Warring States ×4 + maps/rules/diff),
  machine-
  normalized, self-skipping in CI.
- **Wine oracle rig** (`tools/oracle/`): the original game driven headless
  under Xvfb (custom XTest tool + Win32 SendInput injector), automated turn
  loop harvesting same-session saves; annotated diffs. Findings documented
  (launcher listbox needs double-click; X-level keys never reach the
  DirectDraw surface; classic exe's cdaudio CD-check is unrunnable headless).

### Project

- Language decision (Rust) recorded; prior art license-audited; MIT license;
  ToTPP Lua API vendored for Tier 3; public at `github.com/diegoami/totengine`.
- Docs: feasibility (evidence discipline), plan (tiers), backlog (T0 complete,
  12/12), milestone-review process, environment/provisioning guide.

### Known open (not defects)

- 0x33 refinements: per-tile band sub-layout, post-city internals, unit flag
  bytes; unit-start formula proven on one map.
- Multi-map (Midgard-style) unit scan in the 0x32 walker.
