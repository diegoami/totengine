# ToTEngine user guide

ToTEngine is a work-in-progress recreation of **Civilization II: Test of
Time** that runs on your own original installation. It ships none of the
original game's files; the art, rules text and Civilopedia you see come
from your ToT directory at runtime. This guide explains how to install,
start and play the game with today's clients, and what is implemented and
what is not.

For the rules of the game itself, use the in-game **Civilopedia** (from
your installation) and the original printed manual — MicroProse/Hasbro,
1999 ([reference copy](https://manuals.plus/m/0a903e975f22c7da36286b990be87bba1bd2c491a617c786f0280d99353c5fa8.pdf)).
This guide describes ToTEngine's own clients and features; it does not
reproduce the original manual.

Developer and contributor documentation lives alongside this file
([playable clients](playable-clients.md), the [controls
reference](ui/original-controls.md) and the [evidence
index](evidence/README.md)).

This guide carries two kinds of screenshots: the **original game's**
screens (the look-and-feel target, captured from a real installation
during the interface study) and **ToTEngine's current implementation**
of the same screens (captured from the real browser client on Linux,
Chromium, by [tools/manual_screenshots.cjs](../tools/manual_screenshots.cjs);
the desktop client shows the same screens in its own window).

## The look and feel: the original game

ToTEngine recreates **Civilization II: Test of Time**, and its look and
feel target is the original game. These are screenshots of the original,
captured from a real installation during the November 2025 interface
study — this is the game you know, and the standard the clients aim at.

The original's main menu and its map screen after founding a city:

![The original Test of Time main menu with the comet artwork and the single-player, multiplayer, hall of fame, credits and ToTPP entries](manual/screenshots/original/launch.png)

![The original map screen: stone-textured interface, the Game/Kingdom/View/Orders/Advisors/World/Cheat/Map/Civilopedia menu bar, the population/date/treasury panel, the End of Turn prompt and the circular minimap, with Madrid founded on the river](manual/screenshots/original/map.png)

The original's city window and one of its Civilopedia research pages:

![The original city window for Madrid: City Resources, the Build box with Warriors at 4/10 and the Buy price, the citizen-occupied radius map, the Info/Support/Improvements/Happy buttons and the Food Storage box](manual/screenshots/original/city.png)

![The original Civilopedia research page for Pottery: prerequisites, what it allows with Map Making, the Granary and Hanging Gardens, with Go Back, Tree, Description and Close](manual/screenshots/original/research.png)

The engine screenshots that follow show **ToTEngine's current
implementation** of the same flow. Where a screen still looks different,
that difference is the remaining work, not the intent
([design direction](decisions/0009-client-design-direction.md)).

## Requirements

- Your original **Test of Time** installation with the Original profile
  and its standard art (a typical Windows path is `D:\games\CIVTOT`).
  The installation is never modified; missing or incompatible resources
  produce an error instead of touching your game.
- **Windows**: Windows 10 or later, x86-64. SDL2 is included in the
  package.
- **Linux**: x86-64, glibc 2.34 or later, plus your system's SDL2
  runtime for the desktop client.
- No original artwork, Rules, saves or fonts are included with the
  packages. The desktop client reads a system font (DejaVu Sans on
  Linux, Arial on Windows); `TOTENGINE_FONT` can point at another
  font you own.

Without a ToT installation you can still run the small, independently authored **Open demo** profile. It needs the separately licensed
[Isotrident artwork pack](ui/freeciv-assessment.md), which the v0.16.0 download includes; a build from source does not (see the README's "Play it"). The demo is a tiny
three-unit profile — it is not full Test of Time balance.

## Starting a game

Two programs are shipped:

- **totplay** — starts a local host and opens the game in your web
  browser. Close it from **Game > Close client** in the menu; closing a
  browser tab alone keeps the session available for reconnecting.
- **totdesktop** — a standalone game window; no browser or server is
  involved.

### The start screen

- **Above stands the game you played last**, with the picture of its scenario, your
  side, the date and the objectives you hold. **Continue** (Enter) goes on where it
  was saved last, by you or by itself at the beginning of a turn; **Begin anew**
  opens the scenario's page again. Before your first game a scenario stands there
  with **Play**, if possible one with an AI partner.
- **Below stand your scenarios as cards**. First come those that you can **play with an
  AI partner**, a program that knows the scenario; a gold line on the card says how often
  it has won. In each group those you played last stand first, then the others by name. Type
  a part of a name or of a side, as `rome` or `huns`, to see only those that have it; Esc
  shows all again. The arrows go from card to card, and Enter opens a scenario's page. The
  mouse wheel, Page Up and Page Down, or the scroll bar at the right, show the others. A
  scenario without a picture has its first letters. Where a scenario has several files to
  begin from, as The Fall of Rome, it has one card, and **Start** on its page shows them all.
  Two with the same name say in which folder they lie. Three or more that also begin in the same year share a card, as
  "8 versions": **Version** on the page chooses among them, and the one you played last opens first.
- **Where no partner knows a scenario**, a quiet line says how the standard AI fares in it, the original's, when it plays
  every side: how many games it wins or draws, or that no AI wins it yet. It speaks of the side you are meant to play; where
  each side is judged by itself, of the best one. In some scenarios another side's objectives decide for all: its defeat is your victory,
  and the page says whose they are.
  Scenarios that nobody has counted have no such line.
- **Sort** at the right over the cards: **last played** is the order above, **by date** the time in which a
  scenario plays, with the oldest first, a second click the other way round, **by name**, and **what the AI
  wins**: first those with a partner, then those that the standard AI wins most often. Those whose calendar is
  none of this world, as Midgard's, stand at the end under **No date**. Warring States counts
  from 116 B.C. in its file, though its script writes 351 BC, and stands there. Your choice is kept.
- **New Game** (Ctrl+N) asks the original's questions, **Load** (Ctrl+L) shows your
  saved games, **Watch** lets the computer play every side, and **Options** (Ctrl+O)
  has everything else: the folder of your installation, the settings of a quick game
  and its seed, who plays whom, single files, Enhancements, sound and music.
- **Without an installation** the screen asks for the folder of Test of Time. Type
  it and press Enter. The `CIVTOT_HOME` environment variable names it as well. The
  open demo needs none.
- What was played last is kept in `last-game.json` next to your saves folder; delete
  it to forget it.

### A new game

- **New Game** opens a page with everything that is chosen for the game, each setting
  with its value, and **Begin**. Enter begins at once. Click a setting, or go to it with the arrows
  and press Enter, and the original's box asks for it; **OK** brings you back to the page with the
  new value, **Esc** leaves it as it was. What is not as usual is golden.
- **World size**, **Land** (how much, how it lies, how old it is), **Climate** (with the
  temperature), **Difficulty**, **Opponents** (how many, and which AI plays them),
  **Barbarians**, **You are** (man or woman, tribe, leader's name, city style; the tribe decides your
  colour and place in the turn order), **Rules** and **Begins in**. **Customize the world** asks for land
  and climate one after the other. The world generator is ToTEngine's own, so what these
  settings do is our design, not the original's.
- The page opens with your last choices, the first time with the original's own defaults
  and barbarians ("Restless Tribes"). **All as usual** brings those back. **Quick Start** and
  **Start game** under Options ask nothing: barbarian activity is "Villages Only", and
  civilizations are called `Civilization N`.
- As in the original, a civilization that starts in a worse place than the best
  one knows some advances from the first turn, and in a much worse place it has a
  second Settlers. On Deity you always have two Settlers, on Chieftain 50 gold.
- As in the original, the size of the world sets the pace: on a small one years
  pass and advances cost otherwise than on a large one, and caravans and the
  score go by it too.
- **Custom** in the box of the world's size asks for a size of your own, as in the original: two
  numbers such as `60x90`, each from 20 to 250, with 1,000 to 10,000 squares in
  all.
- The original's six custom features are off for every new game, whatever you chose the last
  time. Four of them stand under **Rules**; click one to turn it on.
  - **Simplified Combat**: one round decides a battle, and the winner is unhurt.
    Barracks also train ships and aircraft.
  - **Flat World**: the world has an east and a west edge that do not meet.
  - **Bloodlust (No spaceships allowed)**: the game has no space race.
  - **Don't Restart Eliminated Players**: no new tribe takes the place of a
    destroyed one. A conquest before turn 250 then scores as one in turn 250.
  - **Select Computer Opponents**, under **Opponents**: you are then asked
    for each opponent: one of the three tribes of its colour, or **Random**. Not
    offered where the rules have no full table of leaders.
  - **Accelerated Startup**, under **Begins in**: in the later two years the
    game begins on turn 21 or 41, and every civilization has made something of
    the years: four advances or seven, a city of size 3 or 5 with a Temple,
    units, worked ground and some gold. On turn 41 there is a second city too,
    or, where there is no room for one, a larger first.
- As in the original, your cities work as your turn begins, before you give orders.
  In a scenario they have done so once when you first see the map. What you buy
  or finish in the last turn before a scenario's deadline is not built any more;
  the city window says so.
- "Villages Only" means that no barbarians arrive by themselves at the end of a
  round. A village (hut) that one of your units enters can still release
  barbarian units, and they stay in the world.
- **Random** draws within the original's limits. For land form it usually gives
  "Varied", and one time in three the land form that goes with your land mass
  (Small: Archipelago; Large: Continents). With a Normal land mass it always
  gives "Varied".
- Not offered: custom rules and ready-made maps.
- **Custom** in the box of the tribes gives your people a name of their own: what
  they are called ("Romans"), what is theirs ("Roman") and, behind **Titles**, how
  their leader is addressed under each government. Up to 23 characters each; an
  empty field keeps the tribe's own. New cities are still named from the tribe's
  list. These names are not remembered for the next game.
- **Quick Start — random map** (Options) starts immediately with the settings there
  and a fresh random seed.
- The **seed** field is what makes a world reproducible: the same seed
  with the same setup generates the same map. The seed is deliberately
  not remembered between launches; type it back to replay a world.
- Setup remembers your last successful settings (in a `setup.json` next
  to your saves) and prefills them next time. Delete that file to reset.
- **Opponents** says who plays the other civilizations: the built-in players, or
  the original's AI, described next. It stands under Options
  and in the box that asks for the number of civilizations.
- **Enhancements…** under Options opens the optional settings described
  below; everything there is off by default.

Both clients scale the 1024×768 picture to any window size. Full screen
is **Alt+Enter** or **View > Full screen**.


### The other kinds of game

Where the installation has their folders, the page of a new game shows a card for each of the original's four games. They have
their own advances, units, peoples, pictures and events, and more than one world. Each further world is as large as the first.

| | Worlds | You win |
| --- | --- | --- |
| **Original** | the Earth | with the first spaceship at Alpha Centauri, or when no other civilization is left; late in the game also by chance, with the fifth future advance (*) |
| **Extended Original** | Earth, Centaurus | with Transcendence, the last advance. A spaceship that arrives does not end the game: it lands Colonists and Marines on Centaurus |
| **Science Fiction** | Funestis, its Orbit, Naumachia, Nona | with the first ship home, or with the EarthGate |
| **Fantasy** | Surface, Undersea World, Underworld, Cloud World | with a siege engine against the fortress of Loki; rarely, late in the game, by the rainbow bridge |

(*) As in the original, which has it in the file `Original/Events.txt`: while a civilization knows five future advances, each turn has one chance in
three that it wins, whoever it is. Games saved by a version before this do without.

- In the Extended game the Gazpichi, Brr'til and Treg live on Centaurus; whoever plays one of them begins there. All others, in
  all kinds, begin on the first world. In the Fantasy game Goblins, Stygians, Merfolk and Buteos get a second settler on a world
  of their own on turn 2. On a small world there may be no room for it at the places its author named.
- How to look at another world and how units go there is told below, where Midgard's four worlds are.
  In the Science Fiction game your settlers learn to build ways between the worlds with three advances; the game tells you.
- The further worlds of the Science Fiction and the Fantasy game are made exactly as the original makes them. The first
  world, and Centaurus, come from ToTEngine's own generator, as in the Original game.
- **What your opponents do on the further worlds**, by 72 games that computers played against each other on small worlds:

  | | ToTEngine's own AI | The original's AI |
  | --- | --- | --- |
  | **Extended Original** | stays where it began: on the Earth, and the alien people on Centaurus | the same |
  | **Science Fiction** | stays on Funestis, for it builds no ways between the worlds | builds transporters, settles the Orbit from about turn 200 to 350 and Naumachia a hundred turns later, and fights there; seldom Nona |
  | **Fantasy** | settles the Surface, the Underworld and the clouds, crosses between them and fights there; the sea floor in about half of the games, mostly by the Merfolk | lives, crosses and fights on all four worlds; the sea floor comes last |

  One of these games was won, a Science Fiction game by a ship that came home in the year 2004. All others went on to their last
  year. The other victories of the table above are yours to try: no computer player reached one.
- Not there: the accelerated start of the Science Fiction and the Fantasy game, the videos, and the original's own pictures for
  the end of the game. To watch a game of these kinds play itself is not offered yet.

### Modpacks

A modpack is a folder with rules, pictures, sounds or texts that somebody has made for a new game. The page of a new game
shows those you have; **All of them, or add one** leads to a page with a card for each: who made it, what it changes, what of
it is not used here, and its ReadMe.

- **To add one**, put its folder or its ZIP file into the folder `Mods` that the page names; it lies beside your saved games, and
  **Open the folder** shows it.
  **Unpack it** makes a folder of a ZIP file. A `7z` or `rar` file you unpack yourself. Then press **Look again**. A folder `Mods`
  in your Test of Time installation is looked at as well. ToTEngine never writes anything into the installation, and never
  runs or keeps a program that comes with a modpack.
- **To play with one**, click its card. Its rules decide which kind of game it is; one with pictures alone goes with all four.
  A second click leaves it out again. What it does not bring is the game's own.
- **Older rules**, made for Civilization II before Test of Time, are completed from your installation.
- **Not used:** Lua scripts, films, saved games, moving pictures, and unit types beyond the original's 80 cannot be built.
  A modpack that tells its story by scripts plays as its rules alone have it. Its card says that the story is missing.
- If something in it cannot be read, the card says what, and in which line.
- **The original's AI** cannot play by rules with other roads than the original's; then ToTEngine's own AI can.
- A saved game keeps the name of its modpack and a mark of its rules, events and city names. Without them, or with others, the
  game cannot go on, and says so. With other pictures, or without them, it can.
- Some packs of pictures were made for one scenario. Their cards say so: a new game then has that scenario's units in its pictures.
- **Pictures for a scenario**: on the page of a scenario, **Pictures** lists the modpacks that have any, those first whose ReadMe names this
  scenario. Only the pictures are taken, never the rules. Your choice is kept for the scenario and holds for its saved games too, which do not know
  of it: if the modpack is gone or does not fit, its author's pictures are shown and the messages say so.

### Playing against the original's AI

**Opponents: the original's AI** lets the computer civilizations play by
the original's own rules: where they settle, what they build and study, how their
units move, and with whom they make war and peace. It negotiates and sends emissaries,
and like the original it may see the whole map. ToTEngine's own, the built-in opponents,
send nobody. **A new game begins against the original's AI**, and so does a scenario
([below](#experimental-scenario-play)). ToTEngine's own is the easier one: it learns less than half as many advances in a game. It is one
click away under **Opponents**, and your choice is kept for the next new game; **All as usual** brings the original's back. By a
[modpack](#modpacks)'s rules that the original's AI cannot play, ToTEngine's own takes its place, and the setting says so.

- **You can send an emissary yourself**: press F3 and choose **Send Emissary** beside a
  civilization you have met. Ask for peace, an alliance, tribute or that its troops
  withdraw, end an alliance, give gold, an advance or a unit, exchange knowledge, or pay
  it for a war against another. Every request costs its patience; when none is left it
  ends the talk or throws your envoy out. A tribute can be asked for once in a talk, and
  is paid only if the last talk was at least eight turns ago. In a scenario it is the same,
  unless its author forbids you to talk to a civilization, as in the original: Constantine
  allows no talks at all, and Hannibal hardly any. F3 says so. The built-in opponents have no such talks;
  there F3 offers peace.
- **Keep your troops off their land.** At peace, land units within two squares of a
  neighbour's city bring first a warning and then a demand that they leave. The box says
  which unit would go to which of your cities. If you refuse, it is war, and a Democracy's
  government falls (a Republic's in one case of two); Esc is no answer there. Without a
  treaty nobody demands anything, but troops near their cities sour their mood.
- **Their Diplomats and Spies**: step at one that stands alone near your city while you
  have a cease-fire or a peace, and you can send it home instead of attacking it.
- **An emissary may ask to see you** when units of the two of you come to stand side by
  side, yours or theirs. You can send him away. If you receive him he may offer or demand
  advances, ask for gold, offer a cease-fire or a lasting peace, sometimes with gold or an
  advance on top, or declare war. **Esc** always means no. The game waits for the answer, and
  you can save with the question open. The same civilization speaks to you again after sixteen
  turns at the earliest.
- **An exchange of advances** is offered by a civilization that knows no more than you do. If
  you agree you choose what to learn from a list; it goes on while both of you have something
  to give. You may offer another advance than the one they ask for; only friends take a lesser one.
- **Their enemies**: they may demand that you break with a civilization they are at war with.
- **A demand for gold or for an advance you refuse can mean war**, as in the original.
- **Alliances.** A civilization at peace with you may offer one, when it is afraid or when
  others lead after turn 200, and may ask you to go to war for it first. An ally whose war
  begins, or who is attacked, **calls on you for help**, and offers gold if you hesitate. Say no
  and it may end the alliance, or remember it. An ally who is tired of you wants gold or an advance
  for going on, else he ends the alliance; the units of both go home from the other's cities.
- Once in 32 turns a civilization that has fought a stronger one may ask you for an alliance
  against it, for gold and perhaps an advance, or invite you to a crusade.
- **A cease-fire is short**: it runs out when the two of you talk again. A peace treaty stays until
  somebody breaks it.
- As a Republic or a Democracy your **Senate** may sign a treaty you have refused. So
  does the other side's Great Wall or United Nations; your own keep them from
  declaring war.
- How a civilization feels about you changes from turn to turn: broken treaties, your
  strength and your place among the powers count.
- **News of the other civilizations** opens when your turn begins: declarations of war, attacks on
  your units, units they bribed, cities you have lost, and what their Diplomats did. A city whose people
  were bought to revolt says so: no battle was lost there. You also hear which wonder or advance went
  with a city, of Partisans, of a new embassy, of your envoy sent home, of works pillaged near your
  cities and of trade that ended with a city's fall. Of the others you hear when they begin, change, give up
  or finish a wonder, move their capital, split or perish; and of their treaties, wars and conquests as long as you have an
  embassy with one of the two, Marco Polo's Embassy or the United Nations, and of your allies' in any case. It is kept in
  **World > Messages**. **Advisors > Foreign Minister** (F3) shows how you stand with each.

A game you began before these talks of allies and advances were there goes on without them.

**Saved games last only as long as this opponent stays the same.** A saved game holds your moves, and
loading plays them again. A later version, in which these civilizations play differently, cannot continue it and says so. Finish such
a game with the version it was started in.

Not there yet: these civilizations do not complain about your troops near their cities. Nor can
you ask them for anything but peace: you cannot offer them gifts, an exchange or an
alliance yourself, nor end one except by refusing what they ask. After End Turn the wait stays short: a fraction of a second late in a
game on a usual map, a second or two on the largest one.

## The map screen

The map screen follows the original's frame: a **menu bar** along the
top, then a stone **top bar** with your realm, the unit in hand, the ground, the units of the square,
and the key that ends the turn, with the map below. At the right stands a column with the **small map** of the
known world at its top and the list of events below it.

**The top bar** tells, from the left to the right:

- **Your realm**: the gold and what comes in or goes out in a turn, the advance in work with its bar and the turns it
  takes, the rates, the date, cities, units and people. In a scenario that objectives decide: how many are held of all,
  how many the next better result needs, and how many turns are left.
- **The unit in hand**, large: its name, whether it is a veteran, and its **attack** and **defence as they are where it
  stands now**, with the ground, a river, a fortress, city walls, being fortified and the rest counted in. Green is more
  than the Rules' figure, red less. Beside them the moves and hit points it has left, and its firepower. Below stand its
  order, home and fuel, or where a Go To leads and how many turns that takes; what it carries, or which ship carries it;
  what the strengths are made of; and what it can do. **Rest the pointer on a figure**, and a box lists every part of it.
- **The ground** under it: what it is and yields, how much it adds to the defence, what is built there, whose land it is,
  and the city that stands there.
- **All units of the square** with their bars. A click takes one of yours in hand; the last, **+3** for example, opens the
  list of all.
- **End turn**, always there. It says how many units still wait, and asks before it ends the turn while they do. When a
  choice waits for you, the same key leads to it.

**The small map**, at the top of the column at the right, shows the whole world as far as your side knows it, and nothing
else. A city is one square in its owner's colour, your capital a little larger; a city that the scenario counts has a bright
line above it. Your unit in hand blinks. The white line is around what the large map shows, and a round world turns so that this
is in the middle. Below it is a row of switches; rest the pointer on one for its name. What you choose is kept:

| Sign | Shows or hides | At first |
|---|---|---|
| Two houses | the cities | shown |
| A shield | land units, as small dots | hidden |
| A ship | ships, as small triangles, and aircraft, as small crosses | shown |
| A star | the cities that the scenario counts; only in scenarios that have them | shown |
| A divided field | the land around each known city, in its owner's colour | hidden |
| A road | roads and railroads | hidden |
| A cut stone | resources | hidden |

Of several units on a square one is shown. One at war with you has a white ring. At the row's right end, **minus** and
**plus** (or the wheel over the map) make the world smaller and larger, the **two arrows** open the map large, and the last
sign folds the map away. Drag the line below the map to give it more or less room. In a game on several maps the row also has
the key for the next map. On a narrow window the small map stands at the right end of the top bar, with the two arrows alone.

**The large map**: **Shift+W**, **World > World Map** or the two arrows. It lies over the map, with the same switches and with
the cities' names where they have room, a star before those that the scenario counts. It begins with what you know of the
world, as large as it fits; minus shows the whole world. Rest the pointer on a mark for its name and owner. The wheel enlarges the place under
the pointer, the arrow keys move what is shown. A click shows that place and closes it; **Esc** or **Shift+W** only closes it.

In **Viewing** (**V**) the bar tells of the marked square and the unit on top of it, a foreign one as well: its strengths, but
never its order or home, and not whether it is fortified, which cannot be seen. What a line has no room for is told whole
when the pointer rests on its panel. A click on the name of the unit or of the ground opens its page of the Civilopedia.

Every map command is in the menu bar with its key: **Game** (save, load,
new game, Settings, Keys, Close client), **Kingdom** (rates, revolution,
Cities), **View** (Moving/Viewing, center, zoom, full screen), **Orders**
(found city, wait, skip, activate, end turn), **Advisors** (reports and
science), **World** (world reports, the large map, Messages) and **Civilopedia**. An
entry that cannot run right now is greyed out and says why. **F10** opens
the menu bar from the keyboard; the arrow keys move in it, and the underlined
letter of an entry picks it. The words are Test of Time's own where it has the
entry. The line at the right end says whose game it is, the date, the turn, and
in a scenario with a last turn how many there are.

![ToTEngine today — the map screen after founding a city: menu bar, the top band with the realm on the left, the unit, its ground and the key for the end of the turn in the middle, an earlier round overview on the right, and the map full width below](manual/screenshots/map.png)

**Sound.** Both clients play the sounds of your installation and of the
scenario: steps, fights, cities, wonders and what a scenario's author has
chosen. **Shift+S** switches them on and off; **Game > Game Options** has the
volume as well. A browser lets a page be heard after your first key or click
on it only. Without an installation, or without a sound device, the game is
silent. **Test**, beside the volume, plays two
notes that need no installation, and tries the device again if it failed.

**Music** plays where there are files for it: MP3 files in the folder `Music`
of the scenario, or in one of that name in your Test of Time folder. The
game's own music is on its disc only; as files it needs the names that the
patch ToTPP uses: `Funeral March.mp3`, `Ode to Joy.mp3`, `Crusade.mp3`,
`Alien.mp3`, `Mongol Horde.mp3`, `The Apocalypse.mp3`, `Jurassic Jungle.mp3`,
`New World.mp3`, `Tolkien.mp3`, `Mars Expedition.mp3`, `Jules Verne.mp3`,
`They're Here.mp3`, `The Dome.mp3`. One piece follows the other by chance, and
scenarios choose their own (Warring States brings 46). **Shift+M** switches
the music on and off, and Game Options has a volume of its own for it.
**Game > Pick Music** plays a track of your choice.

The start screen has the original's loop until a game begins; **Shift+S**
switches all sounds off.

**The panel at the right of the map** says what happens, and the map shows it without words: on top what happens now, whose move it is and what came of it; below the keys of a recorder (the move before, play or pause,
the next move) with a slider for how long each move stands; then one list of moves and messages with a scroll bar. A click on a line shows its place. While the others move the space bar pauses and then goes on move by
move, Enter plays on, Backspace looks back, and 1 to 6 set the pace.

**Game Options** (menu Game) has the original's choices; the line below them tells what the framed one does, and both
clients keep them for you. Without **Always wait at end of turn** a turn ends by itself after your last unit has moved.
**Show enemy moves** takes the map to each foreign unit that moves in your sight while the others play, and frames its
square. How long each move stands is set with the slider in the panel at the right; **No pause after enemy moves** takes that time away, and **Fast piece slide** makes your own units and the
battles quicker too. Four are
ours: without **Show battles blow by blow** a battle is only told in the panel, **Show the odds before an attack** has the
panel beside an enemy, **Ask before every attack** asks where the original does not, and **Pictures for great news** has the
boxes of the list of events below. **Tutorial help** gives a beginner a
lesson when it is of use, each once in a game. **Civilopedia for Advances** opens the page of each advance you gain. Not
there yet: the original's Instant advice.

*The desktop version in WSL* is heard through Windows: WSLg (Windows 11, or a
current WSL on Windows 10) sets `PULSE_SERVER`, and SDL finds it if the package
`libpulse0` is there. If it stays silent: `echo $PULSE_SERVER` should name
`/mnt/wslg/PulseServer`; then `sudo apt install libpulse0`, and
`wsl --shutdown` in Windows starts WSL and its sound anew. The browser version
does not need any of this.

**The list of events** at the right tells what your civilization saw and heard
while the others moved: fights, cities taken, wars and treaties, what their
Diplomats did to you, then the news of your own cities and the scenario's
messages, under one heading for each of your turns. Every name is written in
its owner's colour, a fight's winner is named first and in bold, and a last
line counts the cities you lost and the units that fell. What you could not
see is not told. A click on an entry goes to its place, marked in white, and
opens a long message whole, where the entry ends in "more"; the wheel or
Page Up and Page Down go back. When a scenario begins with long messages, they
come once in one box, before your first choice: Enter or the right arrow turns
the page, the left arrow goes back, Esc closes it. **Great news** has a box with a
picture from your installation, once in a turn for each kind: cities lost or
taken, a wonder finished, a civil war, a people destroyed; **Show the place**
leads there. They go by themselves after a moment, unless you choose otherwise in **Configure autoplay**; "Do not show these again" on the box and **Game Options > Pictures for great news** turn them off.
Nothing else opens a box unless it asks you something. **View > Hide the list
of events** gives the room to the map; then the messages open as boxes, as in
the original, and on wide windows the latest ones stand in their own column:

![ToTEngine today — the same map at a wide window size, with the messages column at the right below the band](manual/screenshots/map-wide.png)

**Who is who.** Every civilization has one colour, in your own game and in one
you watch: on the shields, the city names, the overview and the list of events.
A city stands over its garrison, with its size at the left and its name on a
plate; the number after one of your cities' names counts your units inside.
The shield of a unit shows its health and, on your own, the letter of its
orders: **F** fortified, **S** asleep, **G** on its way, **R**, **I**, **M**,
**O**, **P** and **E** at work, **\*** automated, **-** none. A second shield
behind it means more units on the tile. Of a garrison you see only the unit
that waits for its order; the city window has them all.

### Units: selecting and moving

- **V** switches between **Moving** and **Viewing**, exactly as in the
  original. Clicking one of your ready units selects it and enters
  Moving in either mode; the selected unit's sprite blinks.
- Move with the numeric keypad (**7 8 9 / 4 6 / 1 2 3**, Num Lock on or
  off) or the cursor arrows. Clicking adjacent terrain also moves.
  A step onto an enemy attacks at once, and one into an undefended enemy city takes it. A box asks only
  where the original does: before a tired unit fights, and before a treaty is broken.
- The top bar tells the strength, moves, health, order and home of the unit in hand, and
  the ground under it ([The map screen](#the-map-screen)).
- **A** activates the inspected unit or opens a chooser for a stack: all your
  units on the square, each with its picture, name, home city, order and moves.
  The top bar shows them as pictures to click; where there are more than it has room
  for, the last, **+** and a number, leads to the rest.
- The menu **Orders** offers what the unit in hand can do where it stands. The rest
  is grey, and a click on it says why at the bottom of the screen.
- In a list of cities (**Find City**, **Go To**, airlift) **type the first letters**
  of a name to go to it; Backspace takes one back.
  **W** waits (cycles to your other ready units), **Space** skips the
  active unit's remaining moves, **C** centers the map on it.
- **F** fortifies the active unit: it shows **Fortifying** this turn and
  **Fortified** from your next turn, and its moves are spent. Ships at sea
  cannot fortify; air units only in a city or on an airbase. For Settlers
  and Engineers **F** is *Build Fortress*; fortify them from
  **Orders > Fortify**.
- Settlers and Engineers improve terrain: **R** road (railroad on an
  existing road, with Railroad), **I** irrigation (farmland on irrigated
  land, with Refrigeration), **M** mine, **O** transform (Engineers only),
  **E** airbase, **F** fortress, **P** clean up pollution. The work starts at
  once and continues at the start of your next turns; Engineers work twice
  as fast, and Settlers on the same tile and job pool their work. The game
  refuses with the original's reasons (a needed advance, no water nearby,
  nothing to improve).
- **Settlers and Engineers can join a city**: **B** in one, or **Orders > Join City**. The unit is gone and the city has one
  citizen more. As in the original that is done at once, and only while the city is smaller than the size that needs an
  aqueduct (8 in the usual rules), whether it has one or not. In a city that is not yours the game asks first.
- When you found a city, its name is proposed: the next one of your tribe's list in
  the installation's `City.txt`, and after its end one of the common names. Type
  another if you like; the list goes on all the same. The computer players name their cities
  from their lists too, and a scenario goes on where its file stands. As in the
  original a name can come twice. Games started before this, and games from the setup
  screen's **Start game**, which have no tribes, number the cities of the computer
  players ("Huns 23") and propose nothing. A saved game that uses the lists needs the
  same `City.txt` to go on.
- **K** (Orders > Automate Settler) hands the active Settlers or Engineers
  over to the original's own unit AI. They go to work at once and then at the
  start of each of your turns: roads, irrigation, mines and the other jobs,
  where the AI sees the most use. As in the original they improve land and do
  not look for places for new cities; only a unit you got during this very
  turn, for example from a village, may found one. The unit panel says
  **Auto Settlers** and the map shows a `*` on the unit's colour. You are not
  asked for its moves any more.
  To take it back, activate it: click it, or put the cursor on it and press
  **A**. Any order to it ends the automation. It also becomes yours again
  when it finds no way to where it was going (its movement is then spent), and
  when you answer **No** to *Continue moving unit?*, which an automated unit
  on railroads can ask as one on Go To does. Units that were automated in a
  loaded original save go on working from your first order. In the China
  and AE-1200BC scenarios, where another number of road steps makes a move
  than three, this works in new games only; in games begun before, **K** says
  so and does nothing.
- **S** puts the active unit to sleep (**Sentry**) without spending its
  moves. Air units sleep only in a city (or at sea with a carrier), and a
  unit that must stay near the coast needs land nearby.
- **H** makes the city the unit stands in its home city (a Caravan keeps
  the home it already has). Outside a city it sends the unit to the
  nearest city of yours instead (on its landmass, for a land unit), and an
  aircraft also to the nearest airbase or Carrier, but only when its fuel
  lasts that far; otherwise nothing happens, as in the original.
- **G** opens the original's list of cities to go to ("Select Destination
  for ..."): your cities the unit can reach, or the cities you know when it
  has none; **All Players** shows every known city. Choose one and the unit
  goes there over as many turns as it takes. (**Pick on map** in the list lets
  you click a tile instead; **Esc** cancels.) With a unit selected, **drag
  it** to where it shall go, or see the table under "The mouse on the map"; it takes
  its first step at once. Like the original, a map click takes effect when you release
  the button. The unit walks at once and then at the start of your turns, leaves
  the unit rotation, never attacks on the way, and stops when it arrives, meets
  an enemy or finds no route.
  When a unit has walked very far in one turn, or goes to and fro on a
  railroad, the original's box asks *Continue moving unit?* **Yes** (Enter)
  lets it walk on until the box comes again; **No** (or Esc) ends its Go To,
  and it waits for your orders with the movement it has left. You can save
  while the box is open; the loaded game asks again.
  The way is the original's own step finder: a route search over the real
  map (not only the land you have explored) for a destination within 23
  steps, otherwise a greedy walk towards it, which can end in a refusal
  when the unit cannot go on.
  It goes round other civilizations' units that stand in the way at that
  moment, also those you cannot see, as the original does.
- A step costs what the original charges. Open ground costs its terrain's
  movement (one point for plains, two for hills, three for mountains). A
  **road** makes a step a third of a point, and a **railroad** makes it free,
  only when the square you leave and the square you enter both have one; a
  city counts as both, an airbase does not. So the first step from open
  ground onto a road costs the full terrain. A diagonal step along a
  **river** costs a third too, as does every step of a unit that treats all
  squares as road. Ships and aircraft pay one point a step.
- A land unit that has already moved this turn and has less movement left
  than the next square costs may not get in: the original rolls for it, and
  the less is left, the likelier it stays where it is with its turn over. A
  unit's first step of a turn always succeeds. A unit on **Go To** tries
  again next turn.
- **Units that are spent by attacking:** some unit types are destroyed after they attack, whether they win or lose:
  missiles, and in some scenarios units on land such as the Assassin of the Fall of Rome. In games begun before
  this only aircraft were; there a victorious Assassin stays, and those games play on as they were.
- **Late first cities:** a computer civilization that founds its first city after turn 40, as a new tribe in a dead one's place
  does, gets help as in the original: irrigated land around it, and a city of size 2 to 10 with a Temple, a
  Marketplace and a Library, with a unit in it. Land and cities you can see are left as they are. New games only, and
  games against the original's AI.
- **Road steps:** in most games a move takes a unit three tiles along a road. A scenario can say otherwise: AE 1200 BC
  has four, China's scenarios two. New games there count movement in those steps, as the original does ("Moves: 1 1/4");
  games begun before go on counting in thirds.
- **Closed terrain:** some scenarios close a terrain, such as the mountains of Hannibal. Only aircraft, and unit types
  the scenario exempts, may enter it: no step, attack, landing or conquest there. Paratroops may still be dropped on it, as
  in the original. A game started before this rule plays on without it.
- **Zones of control:** a land unit may not step from a square next to a
  rival's unit straight to another square next to one. The game says so in
  the original's words (from your `Game.txt`), and the unit keeps its moves.
  Diplomats, Caravans and other units whose rules let them, ships and
  aircraft are exempt; so is a step into or out of a city, onto a square with
  a friendly unit, and ashore from a ship. Allies' units hold no zone, and a
  ship holds none over land, nor a land unit over sea. A **Go To** that meets
  a zone stops there and tells you.
- **Shift+P** (Orders > Pillage) makes the active land unit destroy
  something on its tile, and spends all its movement. A unit with no attack
  strength, a ship or an aircraft cannot (nothing happens, as in the
  original); a city square, or a square with nothing to destroy, gets the
  original's "That function cannot be performed here." With one thing to
  destroy the unit does it at once, choosing for itself when a tile holds
  more than it lists (a mine before irrigation, a fortress with its airbase,
  the railroad before the road; Partisans take only a road or railroad when
  there is one). With two or more it asks "What should we destroy?" first:
  farmland, irrigation, mine, airbase, transporter, fortress, railroad or
  road; **Esc** destroys nothing and costs nothing. Next to another
  civilization's city, the civ whose city is nearest remembers the damage
  and the two civs are at war. A civ you hold a treaty with first asks
  whether to go on, as for Paradrop (an alliance is refused, a senate may
  overrule it). Not copied: the original asks that question twice, and
  breaking a treaty has none of its further consequences yet.
- A **Caravan** or **Freight** stepping onto one of your own cities opens the
  Caravan Options menu: **Keep moving** (the unit enters the city as any unit
  does) and, when the city is building a wonder, **Help build wonder**. Help
  build wonder puts the unit's shield cost into the wonder's box, says how many
  shields the wonder still needs and uses the unit up. **Establish trade
  route** (offered unless the city is the caravan's home) pays the one-time
  delivery bonus, from the distance, both cities' trade, the commodity carried
  and your advances, into the treasury and the research box (a food caravan
  feeds the city instead), puts the route in both cities (a city with three
  routes drops its weakest for a better one) and uses the unit up. Every city
  supplies three commodities and demands three, chosen as the original does
  from the land around it, its size and position and your advances: a new
  city gets its lists when it is founded, and they are reviewed every sixteen
  turns and whenever a route is added. A caravan carrying a commodity the
  destination demands earns more, and the return route carries the best of the
  destination's supplies. The city window does not list them yet. A
  caravan sent by **Go To** passes through your other cities on the way and
  stops next to its destination city, where the same menu opens. If the walk
  reaches that point on a later turn, the caravan just waits there for you;
  step it into the city to get the menu.
- A caravan stepping onto **another civilization's city** shows no menu: it
  establishes the trade route at once, as in the original, even when the city
  is defended (no attack and no treaty question) and also on a Go To's way.
  Computer players' caravans do the same, in their own cities too.
- A **Diplomat** or **Spy** stepping onto another civilization's city opens the
  **Spy Options** menu instead of attacking, as in the original: Establish
  Embassy (not offered once you have one, or with the United Nations),
  Investigate City, Steal Technology, Industrial Sabotage, Poison Water Supply
  and Plant Nuclear Device (Spies only), and Incite a Revolt (greyed at a
  capital). Seven work: an embassy is recorded and uses the Diplomat
  up (a Spy spends a little movement and carries on); an investigation marks
  the city and uses a Diplomat up (a Spy pays only the first time); **Steal
  Technology** takes a random advance they have and you lack (a Spy at a city not
  robbed before picks one from the list of what they have and you lack; the list
  is shown before the escape roll, which the original rolls first). Enemy Diplomats
  and Spies in the city may foil it (the thief survives with no movement left);
  a Diplomat is used up by a successful theft, a Spy usually escapes to your
  nearest city; a city stolen from before is much harder. Under a treaty it asks
  whether to cause an incident first (the incident's consequences are not
  simulated yet). **Industrial Sabotage** destroys a random improvement of the
  city (a Spy at a city with an improvement picks one from the list of the city's
  improvements or its production), or
  wrecks its production, and ends like a theft: the Diplomat is used up, a Spy
  may escape. **Poison Water Supply** (Spies, at cities above size 1) shrinks the
  city by one, with the same ending. **Incite a Revolt** shows the price (the victim's gold
  over the distance to their capital, times the city's size, cheaper for a Spy and for a city in
  disorder or empty or once yours) and, if you can pay, buys the city with the units on and
  beside it; under a treaty a second line pays double to avoid the incident. A Democracy cannot
  be incited, nor a city next to its capital. The incident's consequences and the capture's
  side effects (civil war, plunder) are not simulated. The investigated city's window is not
  shown yet. **Plant Nuclear Device** (Spies, with Rocketry, Nuclear Fission and a built Manhattan
  Project) asks for confirmation, then the Spy must slip past the city's guards three times (four
  in a capital); if it does, the bomb destroys every unit on and around the city (your own too),
  halves the cities there, strips fortresses, rails and roads and leaves fallout, and may turn
  every other civilization against you. Meeting a
  civilization this way puts you in contact.
- Stepping against a civilization you hold a treaty with asks first, as for
  Paradrop: an **attack** on its units (a peace or alliance; a cease-fire
  asks nothing), or the **capture** of its undefended city (any treaty). A
  peace treaty, a vassal state or a cease-fire asks whether to go on, an
  alliance is refused and a Republic or Democracy's senate may overrule the
  step. After a yes the capture breaks the treaty as before, and so does
  every attack you make: the treaties between the two civs end, and with
  contact they are at war. A computer player's attacks still ignore
  treaties. A land unit that steps onto an **ally's** city does not enter it:
  it rests there, repairing (twice as much with Barracks) and spending its
  turn.
- **P** (Orders > Paradrop) drops a paratrooper that has not moved this turn
  and stands in a city or on an airbase: click an empty land tile (or one
  holding only your units) within the Rules' paradrop range, and it lands
  there and keeps its moves, so it can still attack; **Esc** cancels. Landing on an empty enemy
  city takes it. The game explains a refusal: the unit has moved, it is
  not in a city or on an airbase, the target is ocean or out of range. A
  drop onto a city of a civ you hold a treaty with first asks whether to
  go on (a cease-fire, a peace or a vassal); an alliance is refused, and a
  Republic or Democracy's senate may overrule the drop. Taking the city
  breaks the treaty. A Settlers unit's **P** still cleans up pollution.
- **L** (Orders > Airlift) lists your other cities with an Airport and
  moves the active land unit to the one you pick, spending its turn. Each
  city can send or receive one unit per turn (*the city has already
  conducted an airlift operation this turn*), ships and aircraft cannot be
  lifted, and the unit's own city needs an Airport. If enemy Fighters at
  war with you are within reach of either city, the game warns that they
  could intercept; **Proceed** takes the risk and the unit may be shot
  down.
- Ships carry land units. Step a land unit onto your ship's tile to board:
  it sleeps aboard and its moves are spent, and the ship refuses it when
  full. Moving the ship takes its cargo along; leaving a city, it takes
  only the units sleeping there. Steer the ship onto land to disembark: the
  game asks *Shall we disembark, Sire, and leave the ships behind?* and
  **Make Landfall** sends the first unit able to move ashore. **U**
  (Unload) wakes everyone aboard and makes one of them the active unit, so
  you can walk it onto the shore. Ships entering your city wake the units
  sleeping there. Landfall is only offered on land with no city and no
  enemy units.
- Ships fight: steer one into enemy ships at sea, into enemy units on the
  shore or into an enemy city's defenders, whether
  or not it carries units. A ship cannot take an undefended city. When a
  ship goes down its cargo goes with it. A Trireme that ends its move at
  sea with no land next to it may sink with everything on its tile; the
  game tells you. In port it is safe. The Lighthouse keeps your
  Triremes safe, and Seafaring and Navigation make losses rarer. Only
  Marines can attack from a ship; other units must land first. A ship is
  drawn above the units it carries.
- Aircraft fly over land and sea for one movement point a step and ignore
  enemy units' zones of control. An aircraft that ends its move, or skips
  its turn, in a city, on an airbase or on your Carrier refuels and is done
  for the turn. Elsewhere, each turn it ends with no moves left counts
  against its range: a Fighter or a missile must be back by the end of the
  turn it set out, a Bomber by the end of the next one, or it runs out of
  fuel and crashes (the game tells you). The top bar shows
  how far it can still fly: "fuel for 16 moves". Helicopters need no fuel. A
  Carrier takes every aircraft on its square along, a Submarine its
  missiles. Only Fighters attack Bombers in the open; a missile is used up
  by its attack. A Submarine cannot attack units on land or in a port, only
  at sea (in games begun with this version). Only Helicopters, like land units, can take an
  undefended city; other aircraft and ships cannot. Moving onto
  an enemy unit attacks it.
- Every unit sees the eight squares round it. Units with extended sight, such as
  aircraft and most warships, see two squares far: aircraft everywhere, ships at
  sea, land units on land.
- A Submarine alone on its square is hidden, but for ships beside it that can find
  submarines, a Destroyer for one. A ship of yours that runs into a hidden one
  stops with its movement and has found it; move again to attack. It stays in view
  until it moves.
- Damaged units heal at the start of your turn if they did not move the
  turn before: a little anywhere, more on a fortress or near your cities,
  twice as much in a city, and completely in a city with Barracks (land
  units), an Airport (aircraft) or a Port Facility (ships), or for aircraft
  on an airbase. A sleeping unit wakes up once healed, unless it is aboard
  a ship. A helicopter that moved loses a tenth of its strength each turn
  it spends away from a city, but never its last hit point.
- As in the original, a unit beaten outside a city, fortress or airbase
  takes every unit on its square with it.
- **The odds before an attack** (ours; Civilization II has none): rest the pointer on an enemy beside your selected unit, or
  go to it with the keys while you look around. A panel tells the chance to win, what each side fights with, every modifier
  by name, green where it helps you, and how much the winner is likely to keep; the bars show the health before and after.
  Whether an enemy is fortified cannot be seen, so a second figure says what it would change. Nobody knows who stands in a
  foreign city: there it gives no figure. **Game Options** turns the panel off.
- **Watching a battle**: your own attacks, attacks on you and battles in your sight are shown round by round, as they were
  fought: the bar over the shield of whoever is hit grows shorter. Who won, how many hit points the winner has left, what fell with the loser and whether the winner is a
  veteran now stands in the panel at the right of the map, and its list keeps it. A click, **Esc**, **Enter** or the space bar skips the battle and is no order; any other key ends it
  and does what it always does. If something else has opened meanwhile, every key only skips. The others wait until a battle
  in their turn is over, whether or not **Show enemy moves** is on.
- **What changes a battle**, as in the original:
  - A **paratrooper** that attacks in the turn of its drop attacks with half
    more strength.
  - **Partisans** attack a unit that has no attack of its own (a Settler, a
    Caravan, a Diplomat) with eight times their strength.
  - A ship with the AEGIS ability (the **AEGIS Cruiser**) defends three times
    as well against aircraft, five times against missiles.
  - A **Fighter** halves the defence of a **Helicopter** it attacks, and the
    Helicopter hits back with firepower 1.
  - Buildings help the units inside their city: see
    [Buildings that defend a city](#buildings-that-defend-a-city).
- **Shift+D** disbands the active unit after asking *Really disband …?*. In
  a city, half the unit's cost goes into the city's production box. A ship
  at sea takes every unit on its square down with it, other ships too, and
  the question says how many; in port it goes alone. Games begun with an
  older version keep the others.
- Fortified and sleeping units no longer come up for orders. Choosing one
  (click it, or **A** at its tile) clears its order, as the original's
  *Clear orders*, and makes it ready to move. A sleeping unit also wakes
  by itself when an enemy unit comes next to it.
- When your units have all moved, the prompt offers **End turn**
  (**Ctrl+N**). Ending the turn is always explicit; your opponents then
  play in bounded steps and control returns to you.
- **Z / X** zoom in/out through the original's sixteen steps, **Shift+Z**
  restores the standard zoom, **Ctrl+Z** is the maximum zoom in (twice the
  standard size), **Shift+X** a medium zoom out and **Ctrl+X** the maximum
  zoom out, where a whole world fits on the screen (View menu). Far out the
  map leaves out roads, rivers, names and the soft edges between two kinds of
  ground. **Ctrl+G** shows or hides the map
  grid, the outline of every tile. **t** (View > Show Hidden Terrain) opens a
  small box in the corner and, until you close it, shows the bare land you
  know: no units, cities, roads, rivers, farms, mines or fortresses.
  **Shift+C** (Kingdom > Find
  City) lists the cities you know by name; "Zoom To City" centres the map on
  the one you picked.
- The world wraps east to west, as in the original: units, the viewing
  cursor and the map scroll across the edge. A scenario saved as a flat
  world keeps its edges closed.

### Cities

- **Click** one of your cities to open the city
  window, as in the original: floating stone panels over the map — City
  Resources, Build, the radius map, the title with population and treasury,
  Food Storage and the citizen strip — with **Info / Support / Improvements
  / Happy** in the pane at the right. **Kingdom > Cities** opens each city in
  turn from the keyboard.
- **City Resources** shows your figures as rows of icons, as the original
  does: food, what is eaten and what is left over (or, in dark, the hunger);
  trade and what corruption takes; tax, luxuries and science with their rates;
  shields that go to your units, to waste and to production. **Rest the pointer
  on a row** and a box says what makes the number up: the worked squares, trade
  routes, the way to the capital, each kind of building and wonder, the units.
  The same goes for the mood, the upkeep and the citizens' faces.
- **The faces** along the bottom are your citizens: happy, content, unhappy
  and angry, then the specialists. Food Storage and the box under **Build**
  fill with icons.
- Click a square to send a citizen there or away; click a
  specialist's face to cycle entertainer → tax collector → scientist. Changes
  apply immediately. **PageUp/PageDown** move between your cities,
  **Escape** returns to the map with your edits kept.
- **A city you found opens its window at once**, so that you can choose what it
  builds first; Esc leads back to the map.
- The map stays in view behind the window, darkened. **On a wide screen**
  (1366 x 768, 1920 x 1080 and all others of that shape) the window is wider,
  too: the improvements have a column of their own beside the units, with their
  own **Sort** button, and need no key.
- **Choose production** lists units, improvements and wonders apart, each with its
  picture, its cost in shields and the turns it takes, units with attack, defence and
  moves (*ADM*), hit points and firepower. The list begins at what is built now.
  **H** opens the Civilopedia at the chosen thing. Ships are offered by open water only, not beside a lake of one square,
  aircraft everywhere. **Buy production** quotes
  the gold cost and asks for confirmation; **Improvements** lists your
  buildings and sells one per city per turn with its refund shown first.
- **Info / Support / Improvements / Happy** panels show who is here and who is
  supported, each unit with its picture, its home or place, its order and what
  it costs; what is built, with pictures; and the mood step by step, in faces.
  The mouse wheel leafs through long lists. The **Sort** button reorders these
  lists; it changes only the display. **Info** also lists what the city
  supplies and demands (once you know Trade) and its trade routes: the
  first letters of the other city, the goods and the trade arrows the
  route adds before corruption. A food route costs the city one food.
- A finished **Palace** moves your capital: the old one loses its Palace.

![ToTEngine today — the city window: floating stone panels over the map, with city resources top left, build at the left, the radius map in the middle, the title and information pane at the right, food storage bottom right and the citizen strip along the bottom](manual/screenshots/city-window.png)

#### Buildings that defend a city

Each of these doubles the defence of the city's units, on top of everything
else, for one kind of attacker:

| Building | Doubles the defence against | But not |
| --- | --- | --- |
| **Coastal Fortress** | ships | for a ship that defends the city |
| **SAM Missile Battery** | aircraft and missiles | when a Fighter defends against an aircraft: it takes off instead, which has its own bonus |
| **SDI Defense** | missiles such as the Cruise Missile | against other aircraft |

A conventional missile that meets both SAM Missile Battery and SDI Defense
faces four times the defence. A nuclear missile detonates on the tile when
it attacks enemy units. SDI Defense intercepts it within
three squares of a city with that improvement. The **Improvements** list of the
city window says the same in short: *2x vs ships*, *2x vs aircraft*, *2x vs
missiles*.

One oddity comes from the original and is kept: **the first city on the game's
list**, usually the first one founded, gets nothing from these three buildings
in a battle. There the city window leaves the words out.

### Pollution and global warming

Your cities can pollute the land around them. Rivals played by the computer
never do, as in the original.

- **What pollutes.** Each turn a city with heavy industry or many people may
  pollute one land square around it. More than 20 shields a turn, counted before
  waste, starts the risk. So does size, once you know Industrialization,
  Automobile, Mass Production or Plastics. The more advances you have and
  the higher the difficulty, the greater the chance.
- **How to prevent it.** A Recycling Center counts a third of the shields; a
  Hydro Plant, a Nuclear Plant or Hoover Dam counts half; a Solar Plant
  removes the shields' part altogether. Mass Transit removes the part of
  the people. Sanitation and Environmentalism lower that part.
- **How to clean it.** Move Settlers or Engineers onto the polluted square and
  press **P**. A polluted square yields less until it is clean.
- **Meltdowns.** A Nuclear Plant in a city **in disorder** can melt down until
  you know Fusion Power: one chance in six each turn at the easiest
  level, a certainty at the hardest. The plant is lost, the city and any city
  next to it lose half their people, and the land around is polluted and may lose
  its railroads, mines and irrigation. Restore order, or sell the plant.
- **Global warming.** While much land stays polluted, the world slowly
  warms. After a warning, coasts turn to swamp and jungle and lose their
  irrigation and mines, and some other land dries out. It happens again and
  again until enough is cleaned. Solar Plants, anyone's, slow it down.

Pollution near a city is one line in the list of events and in **World >
Messages**. Without that list a meltdown, the warning and the warming itself
also open a **Newspaper** box, one a turn at most; if more than three plants melt down at once, the box says how many
more there are. The words come from your installation's `Game.txt`.
Some scenarios switch pollution off. A few saved games that resume the original's own
round do not pollute at all.

### Your civilization

- **Research** (Advisors menu) opens the required research choice when a
  project completes — selecting explicitly is required, as in the
  original. **F6 Science** shows the running project with the flasks gathered so far,
  how often a discovery comes at this rate, and lets you set a long-term goal. All
  advances you know stand there with the icon of their kind; PageUp, PageDown or the
  wheel turns the list. The first civilization to
  discover Philosophy gets another advance at once: you choose it, then your next
  project.
- **Shift+T** opens the tax/science rates dialog with the government's
  limits; **Shift+R** starts a revolution. The government chooser and
  the rate review afterwards are required dialogs — they cannot be
  dismissed without an answer.
- **F1 to F9 and F11** open the reports, each on the original's own dark picture if
  you have an installation. The tabs at the top, or the same keys, lead from one to
  another. A click on a column's head sorts by it, a second click turns the order
  round, and **S** takes the next column. The arrow keys, PageUp, PageDown and the
  wheel move through the rows; a click on a city or Enter opens it, and Esc there
  leads back. They only show and change nothing.
- **F2 Defense** has your units with their figures and what they can do. **V**, or the
  button at the bottom, turns to the casualties: your own, and those of the civs that
  an embassy tells of. In **F5 Trade** the same key turns to what your cities supply
  and demand; its first page has, beside the cities, what each kind of building costs.
- **F4 Attitude** shows a face for each citizen: the happy, the content and the unhappy,
  then the specialists. A city in gold could celebrate, one in orange is in disorder.
- **F8** has the five cities that count most: their size, more with happy and less with
  unhappy citizens, and ten for each wonder. **F9** is your score with its parts; in a
  scenario with objectives it says how many you hold, what each victory and defeat
  needs, and which it would be now. **V** compares all civilizations. **F11** has the
  original's thirteen figures of your people, your rank in each, and whose the best is
  if you have an embassy there.
- **F7 Wonders** has all wonders of the world that stand or stood, by their age,
  each in the colour of its owner; lost ones are dim and struck through. As in the original, wonders
  whose effect has ended are not marked.
- **Civilopedia** has a page for every advance, improvement, wonder, unit, government, ground and concept, by the rules in
  force: a scenario's own names, figures and pictures, and its own text where it brings one. A page has the thing's picture,
  its figures, what a unit can do, what an advance needs and leads to, and below that the text of your installation. Names in
  blue lead to their pages: click them, or go to them with **Tab** and press **Enter**. **Esc** comes back, page by page.
  **Left** and **Right** go to the page before and the next. The list is in alphabetical order; **O** puts it in the order of
  the rules. The open demo has no original text and shows the figures alone.

![ToTEngine today — the F6 science advisor: the running project, the goal setter and the available and known advances](manual/screenshots/science.png)

![ToTEngine today — the Shift+T rates dialog with the government's per-share limit, locks, and the treasury and science effect preview](manual/screenshots/rates.png)

![ToTEngine today — the F1 city status report with the report switcher, one row per city and sorting](manual/screenshots/report-cities.png)

### The spaceship

When the Apollo Program has been built, by anybody, and you know the
advances your rules ask for, your cities can build the parts of a
spaceship. A structural joins the ship at once. Of a component or a module
you are asked at your next turn which kind it is: propulsion or fuel;
habitation, life support or solar panels. **World > Spaceship** shows what
the ship has, how long its flight takes and its chance of success. Once
there is a chance, the same box launches it: choose *Launch the spaceship*
and press Enter. No part can be added after that, and from the first launch
of the game on every turn is a year. If your capital falls and no other city
takes its place, the ship is lost.

The first ship to reach Alpha Centauri ends the game; you may play on.
Its colonists count in the score by the ship's chance. In some scenarios,
The Lost Colony among them, something else happens on arrival and the game
goes on.

The original's AI (`original-units-1`) builds a spaceship too. It launches when
a part is finished and its ship is good enough, or would arrive before
yours. While your ship is ahead of its own it learns faster, spends more gold
on parts and is harder to talk to; on the two highest levels a launch of yours
turns the computer players against you. The other opponents build no ships.
Games begun with an older version have none, or only yours. Nor has a game
begun with **Bloodlust**, or a scenario whose author left the race out, as The
Fall of Rome.

### Questions and boxes

A box opens only where you are asked something, or where you have just done
something that needs a word. It is as large as its words and stands at a corner
of the map, clear of the unit or city it is about, with the answers right below.
Lists and forms (research, production, rates, reports) keep their window. When a
question must be answered before you go on, as a ransom or an emissary's demand,
the **Game** menu opens over it (a click, or **F10**) to save or load; a saved
game asks it again.

### The mouse on the map

| What you do | A unit waits for its order | Viewing Pieces, or nobody's turn |
| --- | --- | --- |
| Left click on a square beside the unit | the unit steps there, into your own city too | the square is marked |
| Left click on any other square, or a foreign unit or city | the map centres there; the unit goes on waiting | the square is marked |
| Left click on your own city | opens it | opens it |
| Left click on your own unit | takes it in hand; from several you choose | the same |
| Right click | marks the square, centres it and lists everything seen on it; a click on one of your units takes it in hand, **Open city** opens your city | the same |
| Middle click | centres the square, nothing else | the same |
| Drag with the right or the middle button | moves the map | the same |
| Drag with the left button from the unit | Go To the square where you release it; its way and turns are shown meanwhile | moves the map |
| Drag with the left button from anywhere else | moves the map | the same |
| Left button held still for 0.4 seconds, or a click with Shift, on another square | Go To that square | the square is marked |
| Wheel | zooms, and what is under the pointer stays there | the same |
| Shift and the wheel, or two fingers to the side | moves the map to the side | the same |
| Alt and the wheel | moves the map up and down | the same |
| Click or drag in the scroll bars at the map's edges | shows that part of the world | the same |
| Click or drag on the small map | takes the view there | the same |
| Wheel over the small map | makes the world on it larger or smaller | the same |

A drag is never a click: nothing steps, opens or is chosen by it. A round world goes
round, a flat one stops at its edges. All of it works beside an open box too, but for
the clicks, and in watched games. In those the camera waits while you hold the map and
goes on with the next scene; pause (Space) or follow nobody (F) to stay. With "Move
units w/ mouse" switched off in the Game Options, a click never moves a unit.

**C** centres the unit that waits, or in Viewing Pieces the marked square. The zoom keys
keep the middle of the map. When the next unit's turn comes, the map stays if the unit
stands well inside of it. A larger window shows more land, not larger land; **Z** and
the wheel make it larger.

### The colours

**Game > Game Options > Colours…**, or **Options > Colours…** on the start screen, shows six colour schemes, each with a small
picture of itself. A click changes everything at once, and the choice is kept beside the saves, for both clients:

- **Dark**, as it has always been;
- **Parchment**: warm light paper with dark brown letters and deep red;
- **Light grey**: bright and plain, dark letters and blue;
- **Stone**: the original's grey stone, from your installation, nearly everywhere, with gold headings;
- **Night blue**: dark blue-grey instead of black;
- **High contrast**: black, white and strong yellow, for weak eyes.

What nobody has seen on the map has the scheme's colour too. The map itself, its names and the civilizations' colours stay the
same. The film of a watched game is always dark.

### The size of the bars, and the map alone

Drag the border between the top bar and the map, or between the map and the side bar,
to make a bar larger or smaller; a double click on the border gives it its usual size
back. The line below the small map is one as well. A larger top bar has more lines and room for more units of a square; a
low one keeps the most important of each panel, the unit's figures always. The sizes are kept
beside the saves, for both clients. The city window lies over the usual bar.

**Shift+H**, or **View > The Map Alone**, puts both bars away. A line below the map then
says which unit waits and what has happened, and has the keys to end the turn, to read
all messages and to bring the bars back. The menus stay. In a watched game the same key
is the film (**H**).

### Messages and help

- **Warnings in time** (ours): as your turn begins, the list says what the next one will bring your cities if nothing changes.
  A city that *runs out of food this turn* needs more food now: once its stores are empty it starves next turn, whatever you
  do. It also names cities that will fall into disorder, that could grow but for an aqueduct or a sewer, and that finish a
  building or a wonder with nothing to build after it. A click leads to the city. Enemies may still change it. **Game Options >
  Warn of what the next turn brings the cities** turns this off.
- **?** (or **Game > Keys**) shows the keyboard help with every
  supported original key and the ToTEngine additions.
- **Messages** (World menu) lists every notice of the session, newest
  first. Messages are display-only; they are not part of saved games.
- The **mouse wheel** scrolls any list under the pointer, and the list of an open box.

## Saving and loading

- **Ctrl+S** saves, in the city window too. A name is proposed from your side and the
  date, as `West-Romans-May-430`: Enter takes it, and typing replaces it. Names are 1
  to 64 letters, digits, underscores or hyphens. Below stand the games you have saved;
  none is ever overwritten.
- **Ctrl+L** loads. The list has the newest first, each with its scenario, your side,
  the date in the game and when you saved it. A game that another version of ToTEngine
  saved is shown as such and cannot be chosen: a game goes on only in the version that
  saved it. The installation's resources are checked as well.
- Each turn is also saved by itself (**Autosave each turn** in the Game Options), this
  one in `NAME.auto` and the one before in `NAME.auto2`.
- After the end of a game **Esc** goes back to the start screen, from the last page and
  from the map.
- The games are stored in `%LOCALAPPDATA%\totengine\saves` on Windows
  and `~/.local/share/totengine/saves` on Linux (override with
  `TOTENGINE_SAVES`). Both clients can share one folder. The `.cth` format is
  ToTEngine's own, not an original SAV.

## Optional enhancements

**Game > Settings** (or **Enhancements…** under Options) holds optional
conveniences that differ from the original. All but the last are off by default and
shared by both clients (`enhancements.json` beside the saves; delete the
file to reset). Currently offered: a new-messages overlay on the map,
confirm-every-move, map tooltips, goal estimates in the science advisor,
an order strip under the map, a message log panel over the map, and a
path preview with turn counts while moving (on from the start). None of them change rules,
checkpoints or recordings.

## Experimental scenario play

A card on the start screen opens a scenario's page before anything starts. **Open
scenario (experimental)** under Options lists the single `.scn` and `.sav` files of
your installation instead, and **Game > Open scenario…** during a game the scenarios
by their names.

The page fills the window. Above stands what the scenario is called, when it plays and the first lines of what its author
tells, as in the original from the text file beside the scenario. **Read more** shows the whole text, **Larger picture** the
author's title picture, if there is one. What you must know before you begin stands in orange below.

Then choose how you want to play. Each button begins at once:

- **Play together** (Enter), where an AI partner knows the side you have chosen: it lists its moves each turn, and you confirm, refuse
  or move yourself ([below](#playing-with-a-program-that-knows-the-scenario)). The large number says how many of its own test games it has won, and at which difficulty. If you change a
  setting, it says that it was not measured so.
- **Play alone** (Enter in all other cases): you give every order yourself.
- **Watch**: the partner plays its side and you look on, until a key or a click gives you the word. Without a partner the original's AI
  plays every side; beside a partner **Watch the original's AI play every side** below does that.

**Your side** has all civilizations, and ♦ marks the one that a partner knows; the page opens with it. Elsewhere it
chooses a side that the author means a person to play. The line below says which those are, and you may take any other. Where it was counted it says too how often the standard AI wins with that side as a computer's side. That is not your footing: a computer's side pays no upkeep, and on Emperor and Deity its building is cheaper. **The standard AI's games** at the foot has the whole count. With a side that no partner knows, one
button brings you back to the one it does.

**Settings** begin as the author made them, and a click, or Tab and Enter, takes the next value; what you have changed is gold, and the author's stands in the line above.

- **Difficulty** and **Barbarians** hold for playing and for
  watching. The original asks the difficulty too. It never asks the barbarians' level in a scenario: that choice is an
  addition of ToTEngine's. A saved game goes on at its own levels and has no such choice.
- **You are** names your leader; it opens a page for another name, up to 23 characters, and for a man or a woman. The ruler's
  title goes with it (King or Queen), and your reports carry both.
- **Opponents** and, where a scenario has several files to begin from, **Start**.
- **More options** has the author's levels, the maps, ToTPP's rules and who plays whom, as far as the
  scenario has such choices. Some authors made files of their own for harder or easier games: these are **Its
  author's level**, and it leaves the difficulty as it is.

**Game > About This Scenario** shows the author's words again during the game. It and the last screen say at which levels a game is played, and which were its author's.

At the foot stand **About the partner and its plan**, with all its measurements and their conditions, the author's ReadMe, and **What is different here**, which says what is not as in the original. A program
that has never won is no partner: it has a page there too, and its record is said on the card for watching.

**The author's ReadMe** opens the ReadMe files that lie beside the scenario: whom to play, the house rules and how it
is won often stand only there. **Next file** goes to the next one, and **Game > Read Me** opens them during the game.
Texts, web pages, `.rtf` and old Word's `.doc` are shown; of a PDF or `.docx` you read the name. What a ReadMe asks
you to copy, install or run is not needed in ToTEngine.

**Opponents: the original's AI** plays the others when you begin a scenario. A click on it changes
to ToTEngine's own; the next scenario then begins with your last choice, and **Begin anew** on the start
screen takes the opponents of the game it repeats. Of the installed scenarios the original's AI can play the Fall of Rome, Hannibal, Roman Civil Wars, AE 1200 BC,
Constantine, Warring States and Midgard on all its maps. The computer civilizations then begin with the plans that are stored in the
scenario's file. They keep off terrain its rules close to units, and do not speak to those its events forbid them to.
Where it cannot play, as in Midgard on its first map alone, ToTEngine's own takes its place and the page says why. Nobody has compared its play on several maps with the original. A round of the others takes about 0.3 seconds in the Fall of Rome and three in Warring States, the largest here, on the machine where this was measured; it is no slower than against ToTEngine's own. A save the original made of such a scenario (`.sav`) can go on against it too, from the seat of the player who made it.

![ToTEngine today — the experimental scenario listing over setup: the installation's .scn and .sav files, paged, with the gaps-disclosed-before-starting note](manual/screenshots/scenario-preflight.png)

**Scenarios of the older editions** (Multiplayer Gold and the scenario discs before it) open too, though the original
Test of Time refuses them: copy the scenario's folder, with everything in it, into your Test of Time installation, for
example into `Scenario`. ToTEngine converts the file when you open it and says so first; your copy is not changed. Test of
Time's rules hold, with the scenario's own `Rules.txt`, so the balance can differ from the game it was made for. What the
folder does not bring, such as city pictures, comes from Test of Time and is named. A game that was saved in the middle of
a scenario's events does not open, nor one of several people that the last version of Multiplayer Gold saved.

What works: the scenario's own Rules, Events and art; event text boxes,
flags and a growing set of event actions; dates as the original writes
them, and the date a scenario with a limit of turns ends on. A
single-player save, also one of a scenario you were playing, resumes its
saved turn: your map, what your units have left to move, and the events
that have already happened. Keep the save in the scenario's own folder.
Where a save cannot resume, the box says why. What it will tell you about: opponents are
played by ToTEngine's own AI rather than the original's; some event
actions are missing. Warring States is played on both its maps by its scripts; a game of it without
them says that it cannot be played as it was meant.

**Scripts** (experimental). Scenarios made for the community's patch ToTPP can
bring Lua scripts, an `events.lua` and files beside it. A new game runs them;
one saved before ToTEngine could, goes on without. They run shut in: a script
sees its scenario's own text files and nothing else of your computer, cannot
write a file or start a program, and is stopped if it does not come to an end.
If one fails, a box says which and why, and the game goes on. So far they are
told that the scenario has begun, that a turn begins, of battles, of cities won
and lost and of what they make; they can forbid talks and civil wars, say what a
city may build, take over battles, call off the end of the game, and change the
world and its rules. In these games your cities do their work at the start of
your turn. A script can ask you something in a box: mark an option with the
arrow keys, tick what is to be ticked, and Enter answers. It also hears the keys
you press on the map, by which many scenarios have menus, help and special
orders; the scenario's own notes say which. The digits above the letters are the
script's there, and units move by the keypad.
Starting a scenario replaces a running
game, and its checkpoints re-verify the scenario file on load.

### Several maps

Midgard is four worlds, one above the other: the Surface World, the Undersea World, the Underworld and the Cloud World.
**Maps: all 4** in its start box is chosen already; a click takes **only the first**, where three of the seven peoples
live. The same goes for a save the original made of such a game. Watching works on all maps too.

You see one map at a time. The title line begins with its name, and the small map has a key in its corner, **2/4**:
it, the key **.** or **View > Next Map** shows the next. The figures at the left, the reports and **Find City** are
about all maps, and a unit or city you choose brings its map into sight; **V** or **C** goes back to the unit that waits.

**N**, or **Orders > Move To Another World**, sends the selected unit across, to the same place on the other map. Some
do so by themselves where the ground beyond allows it: the Merfolk between the sea floor and the Surface, the Buteos
between the clouds and the Surface. Others need a passage, a picture on the map that you find by exploring. Where there
is no way, the line at the bottom says why. The computer players find and use these ways as well; the original's AI
(experimental) sends its units across by ones and twos, as chance and its plans for the land they stand on have it.
A city builds nothing that its map does not let in.

**Q**, or **Orders > Build Transporter**, builds a passage: in Midgard the G Miner does so in four turns and the
Dwarf in two, from the Surface World to the Underworld or back.
The same place on the other map must be land too, without a city or somebody else's unit. The original's AI builds
them as well. Who pillages a passage or founds a city on it destroys both ends.

Barbarians who fly or swim between the worlds do so too, rarely in the first turns and often later.

One thing differs from the original on purpose. Midgard's file has all its units and cities stand on ground that belongs
to nobody. Until somebody moves there, the original sees no zone of control around such a unit, and a single defeat
costs such a city its whole garrison. ToTEngine plays as if the ground were marked rightly.

**G**, the Go To, leads to other worlds too, which the original's does not: the list has your cities on every map that the
unit can come to, and after **Pick on map** you may change the map with **.** and click any place there. The unit walks
to the nearest way it can use, crosses and goes on by itself. It knows the passages you have seen.

Out of a city **N** leads to a city of yours on another map if both have the building for it, the Astral Portal in Midgard,
the Transporter elsewhere. Each city sends or takes one unit a turn, ships too, and the unit keeps its movement. Loading a long game takes longer than on one map: about twenty seconds after 140 turns.

Barbarians act in every game: they march, take cities and spoil land.
Before one walks into a city of yours that has no unit in it, their
leader may demand a ransom. Pay, and every barbarian around the city
leaves; refuse, and the city falls.

### Rules a scenario asks ToTPP for

Some scenarios were made for ToTPP, the Test of Time Patch Project, and ask it for
other rules: the Fall of Rome wants a beaten defender to die alone and not with
everybody on the square, a city not to lose a citizen each time its defender is beaten, and a
railroad to carry five squares a move instead of without end. A new game does as the scenario asks. Where that makes a difference, the box
before the start has **ToTPP rules: on**; click it for **off**, and the game plays by
the rules of the unpatched original. With the rules on come a few mends that ToTPP
makes everywhere and that such an author counted on: an advance taken from you no longer makes
research dearer, spearmen that are strong against riders stay so when the riders are hurt, and a
ship disbanded at sea takes only its own cargo along. The box also names what the scenario asks for and
ToTEngine does not do yet. A saved game goes on as it began.

A scenario made for ToTPP may have more than 100 advances, up to 253. New games
have them all: you can learn, trade, steal and set them as a goal, and the
computer players learn them too. This does not depend on the choice above. As
with ToTPP, a spy who takes an advance at random finds only the first 100; one
who chooses from the list can take any.

### Each civilization's own version

The Fall of Rome comes with a file for each civilization in its `SCN` folder,
`ROMFALL_HUN.scn` for the Huns and so on, each with its own goals: the result
at the end is that civilization's. Its author meant them to be copied one
folder up by a batch file. You need not: when a scenario's folder has no
`Rules.txt` and the folder above has one, ToTEngine takes the Rules, the events
and the pictures from there, and the preflight says so. The original does not
do this; opened from `SCN`, such a file would play by the ordinary Rules and
without its events. Hannibal's `Part1` works the same way.

### Scenarios that change their files

Some authors change a scenario's rules or events during the game: a message
asks you to save, run a batch file and load again. You need not: in a new game
the files change by themselves, when you would have done it, and the list of
events says so. A game saved before this was built goes on as it began.

- **Hannibal** has five parts. Part two begins when Placentia has fallen, the
  next ones with Hadria, Croton and Lilybaeum, and Rome ends the war. Take the
  cities in the order the events name: a city taken before its part does not end
  it, and its author says that you cannot win on another path. A line in the
  list tells you when that has happened. What the old events remembered is gone
  with each part, and from part two on Hannibal's death loses the war.
- **Six Days and Six Hours** (1967) has four parts: the Six-Day War, the years of
  attrition, and the war of 1973 in two.
- **Kyokujitsu** has fourteen parts of four months, from July 1937 to the end of
  1941, on four maps. Each of the first five asks for something: in the first,
  Shanghai has to be taken before turn 5, or the game is lost. From the sixth on they
  follow by the calendar. Play the army or the navy of Japan; the computer has the
  other.
- **Dictator VII** has eleven seasons, each with its own events and rules.
- **A House Divided**, **Germanicus**, **Fortress Europe**, the **Korean War**
  (Redux and Alpha) and **Burma** go from summer to winter rules or from the dry season to
  the monsoon and back, the **Battle of France** through four stages, and
  **Vietnam** follows what South Vietnam decides. The ground can cost more in
  winter and units can lose strength. What a unit has already spent of its
  movement stays spent.

The names and pictures change with them: snow on the ground, and units that
look as their author drew them for that year. In Fortress Europe the winter of
November 1943 comes on turn 19, as its file has it.


Some folders have several events files, `Events.txt`, `Events2.txt` and so on,
so that games go differently: the later airborne landings of **Operation Market
Garden** come on other days, and the Japanese of the **Burma Campaign** attack
elsewhere. The original draws one by lot for each new game, and so does
ToTEngine. The start box says it before the game and a line in the messages
names the file drawn. In a watched game the same seed draws the same file.

Some scenarios have several starts too, files that end in `.alt` beside the
scenario's own: **Germanicus**, **Operation Market Garden**, and MicroProse's
**Jules Verne** and **Samurai**. These are drawn in the same way. If you would
rather choose, click *Start: by lot* or *Events: by lot* in the start box until
it shows the number of the file you want.

Others again made files for each side or level, which a batch file puts in place
before the game. You need not run it: ToTEngine takes the events and rules for
the start you open and the civilization you choose, whether you play or watch,
and the box names the file. Ancient Steel has three levels and Hannibal two, Base
and Advanced; the button at the right goes from one to the next.

### The end of a scenario

Five turns before a scenario with a limit of turns ends, a box says so. When
the last turn is reached, **Scenario complete** shows the result: the
objectives, the four thresholds, the verdict, the score and the rating, as
they stood before the events of that turn. The last lines say how the
objectives were counted. With ToTPP's "major objective" option on in your
installation's `TOTPP.ini`, a major objective counts three points; without
it, only the ordinary objectives count, one point each, as in the unpatched
game. Play goes on afterwards.

A scenario whose file sets no last turn, as Cradle of Blood's, never comes to
a result: it goes on until you stop, or until one of its events ends it. The
box before the start says so.

**Which cities count** is marked in a scenario that objectives decide: with a gold
sign beside the city's name on the map (♦, or ♦3 where it counts for three), and as
"Objective" or "Objective x3" in the city's window, in **Find City** (Shift+C), which
also says whose it is, and in **City Status** (F1). Wonders count where the scenario
says so. Only cities you know are marked, as you last saw them.

### Playing with a program that knows the scenario

For a few sides a program has been written that has won the scenario by itself. You can play **with** three of them: the West
Romans of The Fall of Rome, the British of the Falklands War and the Carthaginians of Hannibal. On the scenario's page **Play together** begins with it; beside the button stands how often it has won. **About the partner and its plan** has the
conditions. It needs Python 3.

Each turn begins with **the plan of the day**: a list of all that the program would do, and of the units that stay. Take away the ticks you do not
want, click a row to see it on the map, click it again to give the order yourself; **Enter** does what is ticked. **Shift+L** makes a new list. Its
left edge can be dragged, **»** makes it a narrow strip, and **×** or **Esc** closes it: nothing is done then, and **Plan of the day** brings it back.

**AI plays for me** (**Shift+J**), the switch in the panel at the right of the map, lets the program play by itself: this turn, until something important comes, or until you switch it off.
**Configure autoplay**, behind the gear, chooses how far, what is important, and how long each move stands.

Then, or without the list, the program proposes its orders one by one in the panel at the right of the map, with an arrow on the map and the chance of an attack.
**Enter** does it, **N** says no, **Esc** lets you play, **J** gives the word back, and **Y**
writes a remark. Your ordinary orders work at any time. Enter never ends the turn while a program sits beside you; Ctrl+N does.

Every game of a scenario is recorded, with a program or without. **Game > Save the Record of This Game** shows the file. It has no
picture and no text of your installation, and you can hand it on. All of it: [playing together](play/together.md).

### Watching a scenario play itself

New to this? [The short way](watching.md) is one page: the commands, and the few keys you need.

In the preflight box, **Watch: … plays every civ** starts the scenario with a
computer player in every seat, yours too. Nobody is asked anything, and the
game goes on by itself to the scenario's end and beyond. The button names who
plays: the original's AI where it can play the scenario, else
ToTEngine's own. **Opponents** in the same box chooses, for watching and for
playing alike. **Watch** on the start screen has a button for a new world, played by
the opponents chosen there.

**Who plays whom…** among the box's options gives each civilization a computer player of its own, when you play
and when you watch: ● the original's AI, ○ ToTEngine's own, □ ToTEngine's new one (`builtin-2`) or, where there is
one, ◊ a character of ours. A click on a civilization's player changes it; Enter and Esc go back and keep the choice.
Your own civilization says **you**. A click there gives your place to a computer player as well: then Enter begins to
watch, and further clicks bring you back. The first page of the box says who plays against you, and so does the Foreign
Minister (**F3**). **Opponents** chooses one player for all again. Where the original's AI cannot play against your side there is nothing to choose, and the options say why. The choice is kept for each scenario; a saved game goes on
against the players it began with.

ToTEngine's own AIs know no treaties: they neither send nor receive emissaries, and when one attacks a civilization it is at peace
with, the two are at war. You can offer them peace in a war. While you watch, the list shows each one's sign. A new tribe in a
fallen civilization's place, or one born of a civil war, gets the player chosen for that place; a character is
written for one civilization, and whoever comes after it has the AI the character ran on, without its plan.

In the Fall of Rome the West Romans have a third, ◊ **West Romans, our character**: the original's AI with a plan of
ours before it. Each turn it sells buildings that do not earn their keep and sends Diplomats who buy cities, first those
it lost; then the original's AI has the turn. It sees what its civilization sees and pays what a city asks. In 60 games
that it had not been tuned on it won 54, the original's AI in the same seat 11. It is not
the original's AI. You can play against it as any other side; as the West Romans yourself you have no use for it, and it is not offered. **◊ All characters** chooses it in one click.
On the command line it is `--bots=original-units-1,1=character-1`. Step-by-step instructions to start the Fall of Rome and win it in the browser or desktop client are in [the Fall of Rome guide](play/rome/how-to-start-and-win.md).

The Falklands War has one too, for the British: before the original's AI has the turn, their aircraft strike the towns
where they can beat who holds them, fly home to a carrier or a city of theirs, and a helicopter takes a town that is empty. In 60
games it had not been tuned on it won 56, the original's AI 33. On the command line it is
`--bots=original-units-1,6=character-1`.

In Hannibal the Carthaginians have one that is made differently: **ToTEngine's own army with the author's plan**, and
nothing of the original's AI, where the other two characters run on the original's. The army and the towns are those of `builtin-2`. The plan is the author's: five cities
that must fall in his order, Placentia, Hadria, Croton, Lilybaeum and Rome, each of which begins the next part of his
story. It sells costly buildings first, goes over the sea, touches no city before its time and keeps Hannibal out of every
fight, for his death loses the war. It sees what Carthage sees and pays what everybody pays. In 60 games it had not been
tuned on it won the war as the author tells it 60 times, the original's AI in its place never. On the command line it is
`--bots=original-units-1,6=character-1`.

**Watch** on the start screen has the same page for a new world, **Who plays whom when
watched…**, where the civilizations are still numbers.

#### Playing from the command line

`--play=FILE` begins a scenario that you play yourself. `--as=CIV` says as whom, by name or number; without it, the side
the box would choose. `--bots`, `--seed`, `--difficulty`, `--barbarians` and `--totpp` are those of the table below; `--bots`
says who plays the others, and what it says of your own side does not count. As Rome against Carthage's character:

```bash
cargo run --release -p totui --bin totplay -- --play=Scenario/Hannibal/Hannibal.scn --as=1 --bots=original-units-1,6=character-1
```

A line-up from the command line is for that game only and is not kept for the next.

#### Watching from the command line

Both programs start a watched scenario at once when they are told which:

| Word | |
| --- | --- |
| `--watch=FILE` | the scenario, from the Test of Time folder; `CIVTOT_HOME` names that folder |
| `--seed=N` | the same seed with the same bots plays the same game; without it a random one |
| `--bots=WHO` | `original-units-1` (the original's AI), `builtin-1` or the better `builtin-2` (ToTEngine's own), or one with exceptions by civilization number: `builtin-1,1=original-units-1`. Without it, what the box would choose |
| `--follow=CIV` | whom the camera follows: a name, a number or `everybody`. It does not change the game |
| `--speed=1..4` | slow, normal, fast, fastest |
| `--totpp=off` | without the rules the scenario asks ToTPP for; `--totpp=scenario`, with them, is the default |
| `--film` | only the map, as with the key H; L and M hide the list of civilizations and that of events |
| `--turn=N` | plays on to turn N at once and tells from there, as with the key G |

A name with spaces needs quotes around the whole word: `"--watch=Scenario/Roman Civil Wars/RomCivWars.SCN"`. A word that does not fit is answered with what does.

From source, on Linux (bash):

```bash
export CIVTOT_HOME=/path/to/CIVTOT
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
```

From source, on Windows (PowerShell):

```powershell
$env:CIVTOT_HOME = "D:\games\CIVTOT"
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
```

With the packaged programs, from the folder they were unpacked in. The download v0.16.0 is older than this and does not know the words yet.

```bash
CIVTOT_HOME=/path/to/CIVTOT ./totplay --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
CIVTOT_HOME=/path/to/CIVTOT ./totdesktop --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
```

```powershell
$env:CIVTOT_HOME = "D:\games\CIVTOT"
.\totplay.exe --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
.\totdesktop.exe --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
```

#### Watching a recorded win

A game that was played to a plan can be shown again from its orders. One side
is played by the orders of the file, the computer plays the others, and the
screen is that of any watched game:

```bash
cargo run --release -p totui --bin totplay -- --replay=docs/play/falklands/program-seed1001.orders
cargo run --release -p totui --features desktop --bin totdesktop -- --replay=docs/play/falklands/program-seed1001.orders
```

`--follow`, `--speed`, `--film` and `--turn` go with it; the scenario, the seed and who
plays are in the file, so `--watch`, `--seed` and `--bots` do not. The file may
lie anywhere; its scenario has to be in the Test of Time folder. The side played
to the plan has the mark ▲. At the end the result says how it did, and whether
the board is the recorded one. A recording belongs to the build it was made
with: another may play the game otherwise, and then says so. `docs/play` has the
recorded games, each beside the plan it follows.

A recorded game knows which edition of the scenario it was made with. If you have another one under the same
name, both clients say which part differs, such as its rules or events, and ask whether to show the game all
the same; it may then go another way. Older records do not name their edition.

#### What you see

Each round is played in one go and then told, scene by scene. The camera goes
to a place that matters and stays there while units march, an attack is
announced and decided, or a city changes hands. Garrisons, workers and marches
at home are left out; a small box brings the scenario's own messages.
Every civilization has a colour, the same on its units' shields, its cities'
names and in the list of events, and a list names them with their cities and
objectives. A number on a shield counts the units on that tile, and the number
after a city's name those inside.

**The list of events** stands at the right, in a column of its own or over a
film's right edge. Each entry has a small sign for its kind (a fight, a city
taken or destroyed, an army on the march, a message of the scenario, a war, a
treaty) and a sentence, in which every name is written in its owner's colour.
In a fight the winner is named first and in bold, and the sign has the
winner's colour. Several attacks of one civilization on the same place are one
entry. The newest entry is the lowest, and each turn has a heading. A click on
an entry pauses the game and takes the camera there, marked in white; the wheel
or Page Up and Page Down go back through the game, and a click on **▼ newer** at
the foot returns to the present. The faster the game runs, the fewer entries a
turn has: what weighs most.

| Key | Button | What it does |
| --- | --- | --- |
| Space | Pause / Play | Hold the game, and go on |
| S | Step | One thing to see, then hold |
| 1 to 4 | Slow, Normal, Fast, Fastest | How much is told, and how quickly |
| V | Whole map | The whole map, then the map as each civilization knows it |
| F | Follow | Whose story is told: one civilization's, everybody's, or nobody's, and then the camera stays. In a scenario that is about no one side, also whose result is shown at the end |
| H | Film | Only the map, over the whole window; the date, the civilizations and what is told lie on it on a ground the map shines through. H again brings the controls back |
| L | | The list of the civilizations, there or not |
| M | | The list of events, then one line for each scene, then nothing in words |
| Page Up, Page Down | | Back in the list of events, and forward |
| G | Turn | Asks for a turn and plays on to it at once, without telling. A turn that lies behind is reached by playing the same game again from its start; the box says how long that takes |
| N | in the box of G | On without telling to the next thing that matters: a city of the side you follow changes hands, a civilization is gone, or an event of the scenario speaks |
| End | in the box of G | To the scenario's end and its result |
| + and - | | Closer and farther |

On the way to a turn, a thing that matters or the end the head line says which
turn it is at. Space or Esc stops there, and 1 to 4 go on telling from there.
It is the same game whichever way you go through it: the same seed gives the
same boards. The Fall of Rome takes some 20 seconds to its end.

A window you open yourself, a report for example, holds the game until you
close it. A scenario that is about no one side judges each civilization by its
own objectives, and its result lists them all. The result stays until you
answer it, at every speed and in the film view: **Play on** or **Stop here**.
The game waits behind it.

To film it, press H and use any screen recorder: the client does not record.
How long Fall of Rome takes, following the West Romans, on a four-core
machine:

| Speed | A turn | The whole scenario |
| --- | --- | --- |
| Slow | a minute or more | some hours |
| Normal | about 40 seconds | more than an hour |
| Fast | about 7 seconds | about 13 minutes |
| Fastest | half a second; only the list of events tells | about a minute |

A watched game cannot be saved. The seed on the screen plays the same game
again: type it under **Generated seed** in Options before you open
the scenario, with the same bot and the same version of the client.

This is an experimental route. Faithful scenario import remains future
work; the preflight always names the gaps before you commit.

## What is not implemented yet

The recreation is in progress, and several original systems are still
missing or partial:

- Ferrying and airlift by ToTEngine's own opponents; the original's AI, which you can choose, carries troops over the sea.
- Faithful import of original saves and scenarios (the experimental
  entry above is not that), native SAV export.
- Full diplomacy and negotiations (against the original's AI: what is listed there); the original's messages about a moved
  capital, a civil war or an advance taken with a city.
- Fuller original workflows
  for research and city screens. With the Open demo terrain improvements
  show as simple marks on the map instead of the original's pictures.
- Spaceships of the opponents other than the original's AI.

A required but unsupported phase stops with a clear message and can
still be saved; it is never silently answered.

## Troubleshooting

- **The start screen does not take my installation** — check that the directory contains
  the Original profile and its art; the error names what is missing.
- **The browser tab was closed** — start totplay again; it reconnects to
  the running session. Use **Game > Close client** to actually stop it.
- **A saved game will not load** — it goes on only in the version that saved it; load
  it with the engine version that saved it. Invalid loads leave your
  current game untouched.
- **Fonts look wrong on the desktop** — set `TOTENGINE_FONT` to a font
  file you own.

## Where this guide ends

This guide covers ToTEngine's clients. For the original game's rules,
strategies and background, use your installation's Civilopedia and the
original manual; for what ToTEngine implements and how it was verified,
the developer documentation linked at the top is the source of truth.
