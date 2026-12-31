# Playing together with a program

You play a scenario, and a program that knows it plays with you: it proposes, you decide. The whole game is written down, and
the next version of the program is made from what you did otherwise. For now one program can do this: the West Romans of The Fall of Rome.

## Play

1. The program needs **Python 3**. Under WSL and on Linux it is there: `python3 --version` shows it.
2. On the start screen click **Fall of the Roman Empire** and choose the **West Romans**.
3. Click **Play with: nobody**. It becomes **Play with: the West Roman program**. How often that has won stands below it, with the
   conditions. The choice also sets the original's AI as your opponent, because the program was measured against that; the options have others.
4. **Begin**.

Each order of the program stands in the panel at the right of the map, with an arrow on the map, and an attack with its chance.

| Key | What it does |
| --- | --- |
| Enter | Do it |
| Shift+Y | At a sale, a purchase, or an order for production, research or rates: yes to all of this kind for the rest of the turn |
| N | No. The program leaves this unit or city alone for the rest of the turn |
| Esc | I play. The program waits |
| J | Go on: the program has the word again. It looks at the board and begins its day anew |
| Shift+J | Play on until something matters. Any key or click stops it |
| Y | A remark, for example "never leave Mediolanum empty". Turn, unit and place are kept with it |
| Ctrl+N | End the turn. **Enter never does that** while a program sits beside you |

- Your ordinary orders work at any time. Whoever gives one plays, until J.
- **What stops it** in the panel chooses what "matters": an attack, a purchase, a sale, a loss, an enemy who comes into sight and
  so on. At first everything stops it, the end of the turn too: no turn ends without you. The choice is kept for the next game.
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

What is in it: the scenario's name, side, seed, levels, every order and who gave it, the proposals you refused, your remarks, and gold,
points and army for each turn. Units and cities are numbers and places. Nothing of the installation is in it, no picture and no text.

**To watch it again:** `totplay --replay=FILE` or `totdesktop --replay=FILE`, with `--film` for the map alone. A record belongs to the build it was
made with; the file names that.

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
