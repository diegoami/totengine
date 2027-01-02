# Playing together with a program

You play a scenario, and a program that knows it plays with you: it proposes, you decide. The whole game is written down, and
the next version of the program is made from what you did otherwise. Four programs can do this: the **West Romans** of The Fall of Rome, the
**British** of the Falklands War (the scenario is a download of the Scenario League) the **Carthaginians** of Hannibal
and the **Confederates** of the American Civil War (from Multiplayer Gold, [how to install it](../scenarios.md)).

## Play

1. The program needs **Python 3**. Under WSL and on Linux it is there: `python3 --version` shows it.
2. On the start screen the scenarios with an AI partner stand first, each with a gold line: "♦ Partner won 21 of 24 on Deity". Click **Fall of the Roman Empire**.
3. The page opens with the side that the partner knows, marked with ♦. **Play together** (Enter) begins at once. The large figure beside it says how many test games the
   program has won by itself and at which difficulty. If your settings are others than in those games, or other opponents are chosen, it says so.
   Where the partner was measured on another difficulty than the author's, the page opens on the partner's, for all ways to play, and names the author's above the settings. One click on **Difficulty** takes the
   author's. What you have chosen stays.

**Watch** on the same page has the program play its side while you look on. Any key or click stops it; from then on it asks you. **Play alone** leaves it out, and with another side chosen
it is what Enter does.

**About the partner and its plan** shows every program that knows the scenario: how often each has won, with seeds, build, day and conditions, and its **plan** to read. Where it was tested more than once under the same conditions, card and page show the sum, and this page each test.
Only a program that can sit beside you and has won is offered as a partner. One that has reached more points than the standard AI without winning has a quieter card, **A partner knows this side**, with both figures; Enter still plays alone. The others (two for Ancient Empires, Alexander, Independence, and the second one for Hannibal) have their page there.

## The standard AI beside you, in every game

Where no partner knows your side, the game's own AI can sit beside you: as it is, without a correction, and nothing is promised for it.

- **In a scenario**: the quiet card **Play with the standard AI beside you**, for every side without a partner. It says what that AI has reached with this side: in your seat where that was counted, else as a computer's
  side, which has advantages that yours has not. Enter still plays alone. The AI sees the whole board there, as the computer's sides do, so a proposal can hint at what you do not see.
- **In a new game**: **Begin with the standard AI beside you** on the New Game page. Or begin alone, and the switch **AI plays for me** (Shift+J), **Plan of the day** (Shift+L) or **J** calls it at any time. On a black map it
  sees only what you see. That costs it a little: in eight new worlds it had 6.5 cities after 150 turns, and 7.1 with the whole board; 13 advances, and 14. Only in a game with scripts it cannot be kept from the whole board, and
  says so at the switch.
- It proposes, plans and plays on as a partner does. A game that is no scenario has no record.

## The panel at the right

The panel below the small map is the one place that says what happens. The map shows the same without a word. From above:

1. **AI plays for me**: a switch (**Shift+J**). On, the program plays your side; off, you play and it waits. Below it stands how far it goes. The gear opens **Configure autoplay**.
2. **The recorder**: the move before, play or pause, the next move, and a slider for how long each move stands: very slow (3 seconds), slow (1.8), normal (1), fast (0.4), very fast and at once. It is **one pace for
   our moves and for those of the others that you see**. What does not concern you (others far from your cities) goes by eight times as fast. It stands still while the words below it change.
3. **What happens now**: whose move it is, which unit, from where to where, and the program's reason. An attack of ours has its chance and both strengths **before** the fight, and what came of it after. Of an
   attack on us there is no chance to read: the game tells of it when it has been fought. When the program asks, its question stands here, and your answers right below its first lines, always at the same place. A click in the first third of a second of a new question does not count.
4. **One list** of moves and messages in their order, ours and theirs, with a scroll bar. A click on a line shows its place. Orders of one kind in a row are one line ("Sells in 43 cities, +4,240 gold"), and a click
   opens each of them; the steps of one unit are one line too.
5. **Plan of the day**, **Remark** and **More** (all messages, leave this city to me, play without the program).

| While something plays | |
| --- | --- |
| Space | Pause; standing still, the next move |
| Enter | Play on |
| Backspace | The move before. That only looks back, nothing is undone |
| 1 to 6 | The pace |
| Esc or Shift+J | I play |
| any other key, or a click on the map | The program stops and asks before each order |

**Looking around does not stop it**: the scroll bars, the small map and its switches, dragging the map and the wheel. For eight seconds after that the map does not follow the moves.

## Configure autoplay

- **How far it plays.** *This turn*: all of it but its end. *Until something important*: turn after turn, until one of the ticked things comes. *Until I stop it*: turn after turn to the end of the scenario, and nothing is asked.
  What you chose last is kept.
- **Stop and ask me when …** says what is important. At first three things: a city of yours is in danger (more enemies who can attack stand within two squares than it has guards), a city of yours is lost, and a treaty,
  talks or war. A city is named again only after five turns of calm, and who lets the program go on at a talk leaves this turn's talks to it. In one measured game of The Fall of Rome, which is war from the first
  turn, that made 19 stops in 25 turns.
- **How it plays**: whether each turn begins with the plan of the day, whether the program may sell buildings, and whether a yes to a unit's step is one to its whole way.
- **Pictures for great news** (a city lost or taken, a wonder, a civil war, a people destroyed): show and wait, show for a moment, or do not show. At first for a moment. The box itself has "Do not show these again". The
  list tells the news in any case. While the program plays such a box never waits.

Begun from the plan of the day, autoplay leaves alone what you have not ticked, and whom you have ordered yourself, for that turn.

**How long a turn lasts** on the screen, in the first five turns of one game of The Fall of Rome: at very slow 4½ to 7 minutes, at slow 3 to 4½ minutes, at normal 2 to 3, at fast about 1, at once no time but the machine's own.

## The plan of the day

Each turn begins with a list of all that the program would do. Nothing of it is done yet.

- **Attacks** with their chances, **moves**, what becomes of each **city** ("sells Library, buys Diplomat instead of WRE Roman Inf.") with the gold,
  research and rates. Where the program gives a reason it stands below. Some partners are the game's own AI with a few habits added, such as the Confederates' in The American Civil War and the Ptolemies' in The Rise of Rome. Most of their orders have no
  reason but that AI's: the list says so once, in its head ("Without a reason: the standard AI orders it"), and while it plays one move of each turn says it.
- **Could move, but stay**, **No use for them today** and **At their posts**: every other unit of yours, one closed heading each with the number of units ("11 warships"). A click on a heading or a place opens it.
- **The list can be made smaller or put away.** Drag its left edge; the width is kept, and a double click gives the usual one. **»** in its title makes it a narrow strip, **×** or **Esc** closes it. That
  means "I look at the map first": nothing of the plan is done and the program waits. **Plan of the day** in the panel (Shift+L) brings it back as it was.
- A **tick** at the left says yes. Take it away and that unit or city is left alone today. The tick of a heading is for all below it.
- A **click** on a row shows it on the map; all ticked moves have an arrow there. **A second click** takes the unit in hand, or opens the city. What you order
  then goes before the plan, and the row says "You".
- **Enter** does what is ticked, step by step; **Enter** once more does the rest at once. What comes otherwise than in the plan is asked, and so is the
  end of the turn.
- **Shift+F** looks for a name in the list: type a few letters, Enter keeps what is found, Esc brings the whole list back.
- "Then as it finds it" stands where nobody can know more: the unit comes to land that is not in sight now, or dice are thrown. The program makes its plan on a copy of the
  game without anything that you do not see, so the list never gives a secret away.
- **Leave this city to me** (click the city's row first) holds on all turns until you give it back. **The program never sells a building** is in *Configure autoplay*. Both
  end when the program is sent away or a game is loaded, but the choice about selling is kept.
- **One by one** goes on without the list: the program asks before each order. **Shift+L** makes a new list at any time. Whether each turn begins with it is in *Configure autoplay*.

## One by one

Each order of the program stands in the panel at the right of the map, with an arrow on the map, and an attack with its chance.

| Key | What it does |
| --- | --- |
| Enter | Do it |
| Shift+Y | At a sale, a purchase, or an order for production, research or rates: yes to all of this kind for the rest of the turn |
| N | No. The program leaves this unit or city alone for the rest of the turn |
| Esc | I play. The program waits |
| J | Go on: the program has the word again. It looks at the board and begins its day anew |
| Shift+J | The program plays by itself, or stops |
| Shift+L | The plan of the day |
| Y | A remark, for example "never leave Mediolanum empty". Turn, unit and place are kept with it, in the list those of the row you clicked |
| Ctrl+N | End the turn. **Enter never does that** while a program sits beside you |

- Your ordinary orders work at any time. Whoever gives one plays, until J.
- **A No alone makes the program weaker.** The unit then stands idle for the turn. If you know something better, give the unit that
  order yourself, then J. In three test games in which one order in thirty was refused and nothing was given instead, the
  program won one; without refusals it won all six.
- **Yes to all sales today** (Shift+Y, also for purchases, production, research and rates) holds until the turn ends, you say No or you play
  yourself. It is never offered for an attack, a war, disbanding, a unit that is used up or a city left without a guard.
- A program walks step by step. So a yes to a unit's first step is also one to the rest of its way that turn, as long as nothing on
  it matters. That can be switched off in the same box.
- During a game **J** brings the program, and **More > Play without the program** in the panel sends it away. After loading a save it is away; J brings
  it back. It then remembers nothing of the turns before.
- If the program crashes, or says nothing for a minute, it is ended with a sentence, and you play on alone.
- In a scenario on several maps N already means "to another map". There No is the button or Shift+N.

## The record

**Every game of a scenario is recorded, also one without a program.** The file is written after each of your orders,
answers and remarks, so it is complete however the game is closed. While the program plays on by itself it is written once a second. The
moves of the others at a turn's end come with the next turn. **Game > Save the Record of This Game** writes it at once and shows where it is, in full. It lies beside the folder of
your saves: `~/.local/share/totengine/records/` on Linux and WSL, `%LOCALAPPDATA%\totengine\records\` on Windows. A name looks like
`ROMFALL-civ1-seed12345.orders`.

**To hand it over:** attach the file in a chat with Claude and say what you want, for example: "This is my game as West Rome. Make the
program better with it." In WSL `cd ~/.local/share/totengine/records && explorer.exe .` opens the folder in Windows.

What is in it: the scenario's name, side, seed, levels, every order and who gave it, the proposals you refused, what you left out of each plan, from where to where the program played by itself, your remarks, and gold,
points and army for each turn. Units and cities are numbers and places. Nothing of the installation is in it, no picture and no text.

**To watch it again:** `totplay --replay=FILE` or `totdesktop --replay=FILE`, with `--film` for the map alone. A record belongs to the build it was
made with; the file names that.

The file also names the **edition** of the scenario by a few marks, no words of its files. Where somebody has another edition under the same path,
`--replay` says so first, for example that its events differ, and asks whether to show the game all the same.
Where the scenario's folder has another name here, it is found by its file's mark.

If you load an older save and play another way, a second file begins (`…-2.orders`), and the first stays as it is.
**New games** on a generated world are recorded like scenarios, from a new game on or from a save: `new-original-normal-5-civ1-seed77.orders` is an
original game on a normal map with five sides. The record holds all settings of the New Game page, also names that you typed for yourself or
your people. `--replay` begins the same world and shows it; with a modpack it needs that modpack here.

## For the session that improves the program

```sh
cargo build --release -p totui --example seat
python3 tools/player/together.py GAME.orders
```

It prints the remarks, the disagreements by kind and place, each one with what the person did instead and how the unit or city
fared in the next five turns, and points, gold and army by turn. It gives the game to the engine again for that; `--quick` does
without and has numbers only. If this build plays the game otherwise, it says so: then use the commit that the file names.

1. **Read the remarks first.** They are the person's words for a rule; the refusals show how far it reaches.
2. Look for what comes back: the same kind of refusal, the same place, the same stage of the game. A single refusal may be taste.
3. **What came of it is no proof.** The person's way was played once, the program's not at all.
4. Change the program (`tools/player/rome.py` and what it is built on). Shared files change only so that the other programs' games stay
   order for order the same; `seat.py replay` of their records shows it.
5. Practise on seeds that count as used, never on the seeds of the judgement.

**How a new version is judged.** One game proves nothing, neither the person's nor the program's. The old and the new version play the same
**fresh** seeds, at least 24, against `original-units-1`, from a frozen commit, and the criterion is written down before the first game. The
method is in [the handover](handover/player.md#3-how-a-judgement-is-made). The new version becomes the one in the clients if it is
not worse. Its row in [`players.json`](players.json) then gets the new figure with its conditions; the old one stays below it.

## How it is made

- `docs/play/players.json` is the table of the programs, read by both clients. Only programs that are built into ToTEngine are ever started,
  as `python3 -I` without a shell; their text goes over the pipe and nothing is read from the disk. A scenario can bring nothing.
- `tools/player/beside.py` runs an unchanged program beside a person. `crates/totui/src/seat/voice.rs` tells it the game, the same
  code as for `examples/seat.rs`: it hears nothing that the person's side does not see. The exceptions are the partners of the Confederates and of the Ptolemaic Greeks: each is the game's own AI
  with corrections ([one plan](civil-war-south/strategy.md), [the other](rise-of-rome/strategy.md)), and that AI chooses its marches with the whole board before it, as the computer's sides do. So a proposal of theirs can hint at what you do not see.
- `crates/totui/src/client/together.rs` holds the proposals, `crates/totui/src/seat/record.rs` the record.
- `tools/player/disturbed.py` plays a program with somebody who interrupts it all the time, to see whether it still plays sensibly.
