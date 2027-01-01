# Watch a scenario: the short way

The computer plays every civilization, and you look on. You need your own Test of Time.

## 1. Once

Install [Rust](https://rustup.rs) and get the source:

```bash
git clone https://github.com/diegoami/totengine
```

On Debian, Ubuntu or WSL also this. `libsdl2-dev` is only for the version in a window of its own; the browser version does without it:

```bash
sudo apt install build-essential libsdl2-dev
```

## 2. Each time, in a new terminal

Go to the source, get the newest version, and say where your Test of Time is. Put your own paths in:

```bash
cd ~/totengine
git checkout main && git pull
export CIVTOT_HOME=/mnt/d/games/CIVTOT
```

After a `git pull` the first start takes a few minutes, for the program is built then.

## 3. Watch

In the browser:

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
```

In a window of its own:

```bash
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
```

What you can change in the line:

| Word | What it does |
| --- | --- |
| `--watch=FILE` | which scenario; the file as seen from your Test of Time folder. With a space in the name, quotes go around the whole word: `"--watch=Scenario/Roman Civil Wars/RomCivWars.SCN"` |
| `--seed=16` | which game: the same number plays the same game, another number another one. Leave it out for a surprise |
| `--bots=original-units-1` | who plays: the original game's AI, or our own: `builtin-2`, the better one, or `builtin-1`. One side can differ: `original-units-1,7=builtin-2` |
| `--follow=Huns` | whom the camera follows |
| `--turn=60` | begins to show at turn 60 |

**West Rome with a plan of ours.** The West Romans of the Fall of Rome can be played by a character (◊): the original's AI, and before it a plan of ours that sells idle buildings and buys cities with Diplomats. In this game it holds 45 objectives at the end, a decisive victory; with the original's AI in its seat the same game ends with 14, a decisive defeat.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=6149 --follow=1 --bots=original-units-1,1=character-1
```

For the other one, end the line after `original-units-1`. On the scenario's page the character is under **More options**, **Who plays whom…**; click your own civilization there, which says **you**, until it has the character.

The British of the Falklands War have one too, whose aircraft strike and fly home (section 5 says where the scenario comes from). In this game they hold all three towns at the end; with the original's AI in their seat Argentina does.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Falklands/falkland.scn --seed=8904 --follow=6 --speed=1 --bots=original-units-1,6=character-1
```

Carthage in Hannibal has one as well: ToTEngine's own army with the plan of the scenario's author, not the original's AI. Five cities fall in his order, Hannibal stays out of every fight, and on turn 73 Rome is taken and the author says that the war is won. With the original's AI in its seat Carthage never got there in 60 games.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Hannibal/Hannibal.scn --seed=7158 --follow=6 --bots=original-units-1,6=character-1
```

## 4. Move through the game

| Key | What it does |
| --- | --- |
| **Space** | hold, and go on |
| **1** to **4** | slow to fastest |
| **G** | go to a turn: type its number. A smaller number goes back |
| **N** | go on to the next thing that matters: your side wins or loses a city, a civilization is gone, or the scenario has something to say |
| **End** | go to the end and see who won |
| **F** | follow another civilization |
| **H** | only the map, over the whole window, and back |

On the way to a turn or to the end, **Space** stops. The Fall of Rome takes some 20 seconds to its end. To go back, the same game is played again from its start, which takes as long; the box tells you before.

The list at the right says what happened. A click on a line takes you to the place.

## 5. See a scenario won

The Falklands War as the British, played by a program that follows a [written plan](play/falklands/strategy.md). Its files are not part of Test of Time: unpack them from [their page](https://sleague.civfanatics.com/index.php/The_Falklands_War_v2.1) into a new folder `Scenario/Falklands` of your Test of Time.

```bash
cargo run --release -p totui --bin totplay -- --replay=docs/play/falklands/program-seed1001.orders --speed=1
```

The keys are the same. At speed 1 you see the most.

## 6. Play one yourself

Start the program without the words behind the `--`:

```bash
cargo run --release -p totui --bin totplay
```

Choose **Open scenario (experimental)**, a file, your civilization at **Your side**, and **Play alone**. The same page has **Watch**; beside an AI partner it is **Watch the original's AI play every side** at the foot. Under **More options**, **Who plays whom…** each of the others can have a computer player of its own, a character of ours too, unless you play that side yourself.

From the command line it is `--play` in place of `--watch`, and `--as` for your side. Rome against Carthage's character:

```bash
cargo run --release -p totui --bin totplay -- --play=Scenario/Hannibal/Hannibal.scn --as=1 --bots=original-units-1,6=character-1
```

## Which scenarios there are

All in your own installation, written as `--watch` wants them:

```bash
(cd "$CIVTOT_HOME" && find . -iname '*.scn' | sed 's|^\./||' | sort)
```

[Which side comes out ahead in which scenario](scenario-guide.md), with a command for each, and [where to get more scenarios](scenarios.md). Each goes into a folder of its own in `Scenario`.

## When it does not work

- **"There is no scenario in ...":** `CIVTOT_HOME` has to be set in this terminal, with forward slashes: `/home/you/CIVTOT`, or `/mnt/d/games/CIVTOT` for a folder of Windows in WSL. `ls "$CIVTOT_HOME"` must show the folders of Test of Time.
- **The desktop version does not build:** `libsdl2-dev` is missing. The browser version does without it.
- **The same seed plays another game than before:** the computer players have changed with a newer version. The guide names the version its games belong to.

Everything else, and Windows without WSL: [the user guide](manual.md#watching-from-the-command-line).
