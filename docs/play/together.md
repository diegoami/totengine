# Playing together with a program

You play a scenario, and a program that knows it plays with you: it proposes, you decide. The whole game is written down, and
the next version of the program is made from what you did otherwise. Three programs can do this: the **West Romans** of The Fall of Rome, the
**British** of the Falklands War (the scenario is a download of the Scenario League) and the **Carthaginians** of Hannibal.

## Play

1. The program needs **Python 3**. Under WSL and on Linux it is there: `python3 --version` shows it.
2. On the start screen click **Fall of the Roman Empire** and choose the **West Romans**.
   In the other scenarios a ♦ marks the side that a program knows, on the page and on the start screen's card.
3. Click **Play with: nobody**. It becomes **Play with: the West Roman program**. How often that has won stands below it, with the
   conditions. The choice also sets the original's AI as your opponent, because the program was measured against that; the options have others.
4. **Begin**.

**Who knows this scenario** on the same page shows every program that knows it: how often each has won and under which conditions, its **plan** to read, **Play with it**,
and **Watch it play**: then it plays its side alone and you look on. Any key or click stops it; from then on it asks you.

## Let the AI play

The large key **Let the AI play** (**Shift+J**) stands in the panel at the right of the map whenever a program knows your side: beside the list, without it, while a proposal
waits, and while you play yourself. It opens a small box with three choices; each begins with one click or its digit, and Enter takes the one you used last:

| | What the program does |
| --- | --- |
| **1 This turn** | All of this turn. It stops before the turn ends |
| **2 Until something important** | Turn after turn, until a city of yours is in danger or lost, or until war, peace or talks come up |
| **3 Until I stop it** | Turn after turn, the ends of turns too, to the end of the scenario. It asks nothing |

- While it plays the panel says which turn it is and what it has just done. **Slow**, **Normal**, **Fast** and **Fastest** (1 to 4) are its speeds; Fastest shows no steps and no battles. Boxes that
  only tell something close by themselves, and questions of the game the program answers.
- **Stop, I play** (Esc) gives you the word at once. **Any other key, or a click on the map, stops it** too; then it asks before each order, and all ways are open: play yourself, the plan of the
  day, or let it go on.
- **Looking around does not stop it**: the scroll bars, the small map, dragging the map and the wheel. For eight seconds after that the map does not follow the program.
- **What stops it** chooses what is important. At first these three: a city of yours is in danger (more enemies who can attack stand within two squares than it has guards), a city of yours is lost, and a
  treaty, talks or war. A city is named again only after five turns of calm, and who lets the program go on at a talk leaves this turn's talks to it. In one measured game of The Fall of Rome, which is war
  from the first turn, that made 19 stops in 25 turns.
- Begun from the list, it leaves alone what you have not ticked, and whom you have ordered yourself, for that turn.

## The plan of the day

Each turn begins with a list of all that the program would do. Nothing of it is done yet.

- **Attacks** with their chances, **moves**, what becomes of each **city** ("sells Library, buys Diplomat instead of WRE Roman Inf.") with the gold,
  research and rates. Where the program gives a reason it stands below.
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
- **Leave this city to me** (click the city's row first) holds on all turns until you give it back. **The program never sells a building** is in *What stops it*. Both
  end when the program is sent away or a game is loaded, but the choice about selling is kept.
- **One by one** goes on without the list: the program asks before each order. **Shift+L** makes a new list at any time. Whether each turn begins with it is in *What stops it*.

## One by one

Each order of the program stands in the panel at the right of the map, with an arrow on the map, and an attack with its chance.

| Key | What it does |
| --- | --- |
| Enter | Do it |
| Shift+Y | At a sale, a purchase, or an order for production, research or rates: yes to all of this kind for the rest of the turn |
| N | No. The program leaves this unit or city alone for the rest of the turn |
| Esc | I play. The program waits |
| J | Go on: the program has the word again. It looks at the board and begins its day anew |
| Shift+J | Let the AI play: for this turn, until something important, or until you stop it |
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
- During a game **J** brings the program, and **Play alone** in the panel sends it away. After loading a save it is away; J brings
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

If you load an older save and play another way, a second file begins (`…-2.orders`), and the first stays as it is.
Games on a generated world are not recorded yet.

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
  code as for `examples/seat.rs`: it hears nothing that the person's side does not see.
- `crates/totui/src/client/together.rs` holds the proposals, `crates/totui/src/seat/record.rs` the record.
- `tools/player/disturbed.py` plays a program with somebody who interrupts it all the time, to see whether it still plays sensibly.
