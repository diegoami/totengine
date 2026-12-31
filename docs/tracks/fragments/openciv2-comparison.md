# OpenCiv2 beside ToTEngine: what a player misses here

Seen on 2026-12-31 with both programs side by side: The Fall of Rome as West Romans, an ordinary new game from its first box, and Midgard
in ToTEngine alone (OpenCiv2 refuses its four maps, says its document). ToTEngine 0.31.0 at `7df496c`, in the browser at 1280 x 800 and 1920 x 1080; of the
desktop version only the first screen. OpenCiv2 is the owner's fork, `claude/tot-support` at `c89b794`, with Multiplayer Gold's pictures.

**OpenCiv2 is not the original**, and it follows Multiplayer Gold, not Test of Time. "OpenCiv2 shows" says nothing about Test of Time.
No original game ran, and nothing was read in `civ2.bak` for this. Sound could not be heard here; it was not compared.

**How sure:** *seen* means tried in both programs. *Read* means that I took it from the code or a document and did not see it.
**Size** is a rough guess: small, medium, large.

## The twenty that a player of scenarios would feel most

| | Finding | OpenCiv2 | ToTEngine | Kind | How sure | Size |
|---|---|---|---|---|---|---|
| 1 | **Your own battle is not shown** | the units fight before your eyes and their bars shrink | nothing moves; "You won the battle" below, and the map is already at the next unit | missing | seen | medium |
| 2 | **The opponents you get first do not talk** | the Francs' emissary came in the first turns | the same start plays against ToTEngine's own players, who send nobody. "The original's AI" is behind Options and called experimental; with it the Francs came at once, too | incomplete | seen | small: a choice of the owner's |
| 3 | **You cannot send an emissary in a scenario** | F3 has "Send Emissary" to every civilization | F3 has "Offer Peace", for one of four enemies, and says that nobody receives emissaries. An ordinary game against the original's AI has the talks | missing | seen; the ordinary game read | large |
| 4 | **Objectives are not marked** | "OBJECTIVEx3" in the city's title and beside its name in Find City | F9 counts them, but the city window and Find City do not say which they are | missing | seen | small |
| 5 | **The right mouse button does nothing** | marks the square, centres on it and tells all units on it, also in the middle of moving | no answer, in both versions of the program | missing | seen; desktop read | small |
| 6 | **A larger window shows no more land** | at 1920 x 1080 about three times the land | the same land, larger, with a black saw edge on all four sides | poor | seen | medium |
| 7 | **Choosing what to build** | pictures, cost in shields, turns, help; begins at the present item | names and turns; begins at the first line, does not mark the present item, no cost, no help | incomplete | seen | medium |
| 8 | **The city's figures** | a face for each citizen, rows of food, shields and trade, corruption, support | one face for all 15 citizens, and net figures | incomplete | seen | medium |
| 9 | **Units as numbers** | picture, home, order, veteran | "WRE Legion #62 · moves 15" in the choice from a stack; no picture, home or order; only three fit the panel | poor | seen | small |
| 10 | **The unit's home city** | in the panel of the active unit | not there: the line tells the order | missing | seen | small |
| 11 | **A new city does not ask what to build** | opens the new city's window | "City founded", and the city built a Phalanx that I had not chosen | missing | seen | small |
| 12 | **Centre View goes elsewhere** | the marked square is in the middle | C goes to the active unit, and that stands well left of the middle | fault | seen | small |
| 13 | **Great news looks like small news** | a city lost has a box with a picture | one line in the list, among twenty | poor | seen | medium |
| 14 | **Saving** | proposes a name from the date, shows the other files | an empty line, "Save engine checkpoint (new name)"; Enter alone is refused | poor | seen | small |
| 15 | **The first screen** | a picture and nine plain choices | a form: directory, seed, "Human: 1", "Difficulty: 2" | poor | seen | medium |
| 16 | **Finding a scenario** | a file box, no better | 45 file names on five pages, saved games among them, without titles | poor | seen | small |
| 17 | **Civilopedia** | pictures, what a unit can do, links from page to page, in alphabetical order | words and figures; no picture, no abilities of units, no links, in the order of the Rules | incomplete | seen | medium |
| 18 | **The Orders menu** | only what this unit can do; the rest is grey or absent | everything for every unit; a Legion may choose "Build Road" and is then told no | poor | seen | small |
| 19 | **The end** | power graph, score, rating, Hall of Fame, then the main menu | score and rating on one page of words; then the finished game stays, and the way on is in the menu | incomplete | seen after retiring | medium |
| 20 | **Programmer's words** | none seen | "goto-set", "move refused", "not adjacent", "Select a research topic explicitly", "unloaded -", "Confirm supported ground attack?" without the enemy's name | poor | seen | small |

## Faults met on the way

Each was seen; the place in the code is where I would look first.

1. **C does not centre on the marked square.** Press V, click a square far from the active unit, press C: the map goes to the active unit (`client/mod.rs`, `center`).
2. **Centring is off the middle** while the list of events is shown. Press C with one unit at 1280 x 800: it stands at 365 of a map that goes from 22 to 984. With
   the list hidden it is nearer to the middle, not in it (`client/chrome.rs`, `anchor`).
3. **"moves 15"** for a unit with one move. The Fall of Rome, V, click Londinium, A: the list counts in parts of a move, the panel says "Moves: 1" (`client/mod.rs`, about line 5014; `tips.rs`, line 98).
4. **"The opponents of this game receive no emissaries"** stands in F3 also when the original's AI plays, whose emissaries come to you (`client/minister.rs`, line 207).
5. **"Game over: scenario event"** after retiring by one's own will: Ctrl+R, Yes, Enter (`client/chrome.rs`, line 1499).
6. **Two texts on each other** in the panel while a new city waits for its name: "Settlers (Plains)" and "Resolve the required choice". New game, choose research, B.
7. **"civ 2" for a name** in the map's tooltips (an option under Settings) when the pointer rests on a foreign unit; the code does the same for cities (`client/tips.rs`, lines 86 and 104).

## The whole list, by area

### 1. Start

| Matter | OpenCiv2 | ToTEngine | Kind |
|---|---|---|---|
| First screen | a picture and nine choices, from New Game to Hall of Fame | a dark form with a directory, a seed, "Human: 1", "Difficulty: 2" and 16 fields; no picture, although the installation is there | poor |
| List of scenarios | a file box | 45 file names on five pages, saved games of the installation among them; no titles | poor |
| Scenario's own page | five boxes one after the other | one page: text, picture, side, difficulty, barbarians, leader, the author's Read Me | better here |
| New game | a picture with each box, the city styles as pictures | the same questions, words alone | incomplete |
| After the last box | "In the Beginning": who you are and what your people know | nothing; at once the choice of the first advance | missing |
| Opponents of a new game | the original's computer players | "built-in" unless the player changes it | poor |
| Save | proposes a name from the date, shows what is there | an empty line, "Save engine checkpoint (new name)"; Enter without a name is refused | poor |

### 2. The map

| Matter | OpenCiv2 | ToTEngine | Kind |
|---|---|---|---|
| Edge of the picture | full to the frame | only whole squares are drawn: a black saw edge on all four sides, widest when zoomed in | poor |
| A larger window | more land | the same land, larger | poor |
| Right mouse button | shows the square with all its units | does nothing | missing |
| Units of a square | pictures, home, order, veteran, for each | three names with numbers of the program ("WRE Legion #62"), without picture, home or order; and beside them the unit that was active before | poor |
| Your own battle | the attacker moves up, smoke goes to and fro, the bars shrink; it took some seconds | nothing moves; "You won the battle" in a small line, and the map jumps to the next unit | missing |
| Moves of the others | shown by default; a round took minutes | with "Show enemy moves" (off at first) units slide too; without it a round took 2 seconds | there |
| Centre View (C) | the marked square stays in the middle | goes to the active unit, not to the marked square, and puts it left of the middle | fault |
| Wheel over the map | with Ctrl zooms | nothing | missing |
| City names | words under the city, in the owner's colour | plates in the owner's colour with the number of units; they hide land and units | a matter of taste |
| News of a turn | a box for each, one after the other | a list at the side with places to click | better here |

### 2b. The map's controls, one by one

Tried in both at 1280 x 800 in The Fall of Rome, except where it says *read*. Dragging the map and zooming at the pointer with the wheel are being built (session `claude/map-mouse`),
battles too (`claude/battles`).

| Control | OpenCiv2 | ToTEngine | Better | What to change |
|---|---|---|---|---|
| Left click on ground, a unit waiting | centres there; the unit stays active | next to the unit: it moves there. Farther: "not adjacent", nothing else | OpenCiv2 | centre on a far square instead of refusing |
| Left click on ground, viewing | centres there (that click came while a unit was active again) | marks the square, the map stays | taste | none |
| Left click on an own unit | activates it and centres on it | the same | equal | none |
| Left click on an own city | opens the city | opens a list of its units; the city needs a double click | OpenCiv2 | one click opens the city |
| Double click | not needed | opens the own city. If a single click came just before, the list of units came instead | OpenCiv2 | goes with the line above |
| Left click on a foreign unit or city, not adjacent | centres there | "not adjacent" | OpenCiv2 | as on ground |
| Right click | marks the square, centres, tells its units, goes to viewing | nothing | OpenCiv2 | the same as OpenCiv2 |
| Middle click | centres there | nothing | OpenCiv2 | small gain |
| Drag, left, quick | Go To with the active unit | a click at the place of release: "not adjacent". Next to the unit it would move it there (*read*) | OpenCiv2 | being built; a drag must never count as a click |
| Drag, left, held 0.4 s | Go To; no line seen while dragging | Go To; no line of its own | equal | draw the way while dragging |
| Drag, right | no dragging: a right click where it ends | nothing | - | being built |
| Drag, middle | moves the map | nothing | OpenCiv2 | being built |
| Wheel | alone nothing; with Ctrl zooms | nothing | OpenCiv2 | being built |
| Pointer at the edge of the map | nothing in one second | nothing in one second | equal | none |
| Arrows and number keys, a unit waiting | move it | move it | equal | none |
| Arrow keys, viewing | move the mark, the map stays while the mark is in sight | scroll the map one square; the mark stays behind | taste | say it in "Keys"; hold a key to go on scrolling (ours ignores a held key, *read*) |
| Number keys, viewing | move the mark | move the mark | equal | none |
| C | the marked square, or the active unit | always the active unit, and it stands well left of the middle | OpenCiv2 | two faults, 1 and 2 above |
| Zoom keys Z, X and the four with Shift and Ctrl | the same steps, about the middle of the map | the same, about a point left of the middle | OpenCiv2 | goes with the fault of the middle |
| Zoom buttons | two at the top of the map | none; in the menu View | OpenCiv2 | the wheel will do |
| World map, click | goes there; a frame shows the part in view | the same | equal; OpenCiv2's is larger and shows land and sea, ours shows whose the land is | a larger one on wide screens |
| World map, drag | goes there | goes to the place of release | equal | let the map follow while dragging |
| World map, right click | opens a second small map window | nothing | taste | none |
| The arrows < and > | none | go through things of the top bar | - | they go, as decided |
| V | changes; back to moving it centres on the unit | changes; the map stays | equal | none |
| **The next unit** | the map **stays** when the unit is in sight, and centres only when it is not | the map **jumps to every next unit**, in one step, also when it stood in full view | OpenCiv2, clearly | stay while the unit is well inside the picture |
| Go To by key | G: list of cities, All Players | the same, and "Pick on map" | ToTEngine | none |
| The line of a Go To | Shift with the pointer resting: a white line | with "Path preview" on in Settings: the way with numbers of turns, but it needs a rest of half a second | ToTEngine's is the better one, but nobody finds it | on from the start |
| Shapes of the pointer | one arrow, also while a button was held | one arrow | equal | another shape while Go To waits for a square |
| The others' turn | the map follows their moves; a click on the world map and Z had no effect that I could see | click on the world map and arrow keys work; with "Show enemy moves" the map then goes on to the next move | ToTEngine | none |
| Hidden terrain, grid | T and Ctrl+G | the same | equal | none |
| Speed | units slide; the picture follows at once | each click or key took about 0.1 second to its new picture, on this machine; own units jump | equal | slide one's own units too |

**What a player would feel most, in this order:** the map that jumps at each next unit; a far click that is refused instead of centring; the right button; C and the middle; one click for a city.

### 3. The city window

| Matter | OpenCiv2 | ToTEngine | Kind |
|---|---|---|---|
| Citizens | a face for each, by mood | one face and "Workers 15 · specialists 0" | incomplete |
| Food, shields, trade | rows of pictures; corruption, support, the rates | net figures alone | incomplete |
| Objective | "OBJECTIVEx3" in the title | not said | missing |
| Choosing production | pictures, cost, turns; stands on the present item; Help, Auto, two advisers | names and turns; starts at the first item, does not mark the present one, no cost in shields, no help | incomplete |
| Improvements | nine to a view with a scroll bar | five to a page, four pages for Roma | poor |
| Happiness | faces with the buildings and units that cause it | figures by stage | poor |
| Map of supported units | there | none | missing |
| Picture of the city (View) | there | none; an MGE window, whether Test of Time has it was not looked up | not known |
| A unit of the city | six choices: clear orders, sleep, disband, activate ... | activate or disband | incomplete |
| Selling | asks; also offers to sell that building in all cities (an addition of OpenCiv2) | asks | there |
| Buying | asks, with a picture | asks, and says what is left in the treasury | there |

### 4. Work with units

| Matter | OpenCiv2 | ToTEngine | Kind |
|---|---|---|---|
| Before an attack | a ship with moves left attacked at once | always asks; a tired unit is told its strength, as "10/15" | a matter of taste; the words are poor |
| After a victory | a box when a unit becomes a veteran | a line in the list | a matter of taste |
| Orders that do not fit | grey in the menu | refused in a small line at the bottom, or in a box: two ways for the same thing | poor |
| Go To | G opens the list of cities | a list of cities, the whole world's on demand, "Pick on map" | there |
| Home city (H) outside a city | the menu says "Go Home To Nearest City" | the unit goes; the line says "goto-set", the menu still "Set Home City" | poor |
| Unload with a unit on land | grey | "unloaded -" | poor |

Tried with an infantry unit in ToTEngine: every order of the menu. **Not tried in either program:** airlift, paradrop, caravans, Diplomats and Spies, and automatic Settlers
at work. The guide describes them for ToTEngine. It also says that an investigated city's window is not shown yet; that would be worth a look.

### 5. Menus

Seen in both, with a land unit active. "=" means there under the same name.

| Menu | OpenCiv2's entries | In ToTEngine |
|---|---|---|
| Game | Game Options, City Report Options, Pick Music, Save, Load, Retire, Quit | =; the city options are inside Game Options |
| | Graphic Options | none as such; Civilopedia for Advances is among the Game Options |
| | Multiplayer Options, Game Profile, Join Game, Set Password, Change Timer | none (network and several persons) |
| Kingdom | Tax Rate, Find City, REVOLUTION | = |
| | View Throne Room | none; never in Test of Time (`docs/screens.md`, *static*) |
| View | Move and View Pieces, all six zooms, Map Grid, Hidden Terrain, Center View | = |
| | Arrange Windows, S and L | none; our windows cannot be moved |
| Orders | Build Road, Irrigation, Mines, Clean Up Pollution, Pillage, Unload, Go To, Fortify, Sleep, Disband, Activate, Wait, Skip Turn, End Player Turn | = |
| | Go Home To Nearest City (outside a city) | under Set Home City |
| Advisors | City Status, Defense, Foreign, Attitude, Trade, Science | = |
| | Casualty Timeline | none |
| | Chat with Kings | none (network) |
| | Consult High Council | none; never in Test of Time (`docs/screens.md`, *static*) |
| World | Wonders, Top 5 Cities, Civilization Score, Demographics, Spaceships | = |
| Cheat | 17 entries | none, by the owner's word |
| Editor | nine entries | none, by the owner's word |
| Civilopedia | seven kinds and About, each an entry | one entry that opens a window with the seven kinds |

**Only in ToTEngine:** New Game, Open Scenario, Inspect a file, Settings, Keys, About This Scenario, Read Me (Game); Cities (Kingdom); the list of events and Full Screen (View);
Next Map (View), Move To Another World and Build Transporter (Orders) where there are several maps; Research (Advisors); Messages (World). Build New City, Transform, Airbase, Fortress, Automate,
Paradrop and Airlift stand in ours for every unit; OpenCiv2 did not show them for infantry.

### 6. Boxes of a turn

| Matter | OpenCiv2 | ToTEngine | Kind |
|---|---|---|---|
| Food low | a box, "Zoom to City" or go on | a line to click | there |
| City lost | a box with a picture and the plunder | a line; with the original's AI the plunder too | poor |
| End of the others' turn | "It is our turn to move", losses, the way to the Casualty Timeline | a line that counts cities and units lost | there |
| Barbarians want gold | not met | a box, with the city's name in its colour | there |
| Emissary | a window with the herald and the words | a small box with the words, with the original's AI alone | incomplete |
| War and peace between others | a box each | a line each | there |
| Text of an event | a box each | a line, long ones in a box with pages | better here |
| New advance | a picture for each, an adviser's word, Help and Goal; the first is chosen beforehand | names, Civilopedia; Enter without a choice is refused | incomplete |
| Something built | the city's window opened when Rome had built Warriors | a line | a matter of taste |
| First steps of a beginner | lessons came by themselves at the easiest level | the same kind of lessons, off until one finds them in the Game Options | poor |

**Not met in either program**, so nothing is said here: disorder, famine with a loss, a Senate, a civil war, a wonder, a spaceship, the real end of a scenario by victory or defeat.

### 7. Civilopedia

See 17. Ours has the scenario's own names and figures. A list of 55 units has five pages of twelve; OpenCiv2 shows eighteen at once, with pictures.
Seen there: a battleship's page with "Can see units two spaces away" and a link to the advance it needs. Ours lists the abilities in F2 alone.

### 8. Keys, mouse, window

| Matter | OpenCiv2 | ToTEngine | Kind |
|---|---|---|---|
| Keys | those of the menus | nearly the same ones, and "?" shows them all | better here |
| Typing in a list | not compared | "Roma" typed in Find City finds nothing; 146 cities, twelve to a page | poor |
| Wheel | with Ctrl zooms the map | turns lists; nothing over the map | missing |
| Dragging | see the map's controls | see the map's controls | |
| Boxes | as large as their words | often a large empty box for one line, over the map: name of a city, saving, two cities to go to | poor |
| Letters | dark grey on light grey, small at 1920 x 1080 without scaling | light on dark, they grow with the window | better here |
| Speed | a turn is long when all moves are shown | 1 second to begin The Fall of Rome, 2 seconds for a round | better here |

### 9. What OpenCiv2 adds to the original

From its documents, `EXTRAS.md`, `HD-GRAPHICS.md`, `BOTS.md` and others (*read*, unless marked).

| Addition | Worth having for a player of scenarios? |
|---|---|
| The whole stack to activate in a list that scrolls | yes; ours lists all, without pictures (seen) |
| Production changed by a click in City Status | yes, with 40 cities it saves much time |
| Shift and right button: all units of one kind on the square go together | yes, the best of all for large armies |
| Cost and upkeep in the list of production (seen) | yes, see 7 |
| Ctrl over a square tells of the city and units (nothing came when I tried it once); Shift shows the way (seen) | ours has both, but hidden under Settings and off; better on, or on a key |
| The next unit is the nearest one; units of one square one after the other | yes |
| A unit on Go To does not stop beside a foreign one | perhaps, as a choice |
| Selected simple messages pass by themselves | not needed: ours has the list |
| Progress of Settlers' work on the map | perhaps |
| Sleeping units in grey | perhaps |
| Sorting of supported units | ours sorts already |
| Painted pictures in high resolution | no for scenarios: they bring their own pictures |
| Sharp letters on large screens | ours has them |
| Fingers on a phone or tablet; an Android version | not now |
| Other languages | later perhaps |
| Bots, watching a scenario | ours has both |
| Higher limits of gold, population, map | no |
| Premade worlds | known already |

## What ToTEngine does better or has alone

- **Test of Time itself:** several maps. Midgard began and its four worlds could be looked at; OpenCiv2 refuses it (*read*). Scenarios with Lua as well (*read*).
- **One page to begin a scenario**, with picture, length, all sides, difficulty, barbarians, the author's Read Me, and an honest list of what is different.
- **The list of events:** in colours, a click goes to the place, nothing to click away. In OpenCiv2 I pressed Enter dozens of times for one turn.
- **Speed**, and letters that grow with the window.
- **The reports F1 to F11** in one window with tabs, sortable.
- **It asks before an attack** and tells a tired unit's strength.
- **It shows its keys** with "?".

## Differences that I did not judge

- The Fall of Rome at the start: OpenCiv2 had 9,919 gold and ten shields in Roma's box, ours 10,000 and five, which are the file's own numbers. OpenCiv2 seems to have worked the cities once before the first move. Which of
  the two Test of Time does was not looked up.
- Roma supplies Gold, Wine and **Wool** in ours, Gold, Wine and **Dye** in OpenCiv2.
- In OpenCiv2 a new game began with 50 gold, in ours with none; but the first was at the easiest level and the second at Prince.
