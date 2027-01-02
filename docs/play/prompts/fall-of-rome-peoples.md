You work on **The Fall of Rome, the smaller peoples**, on **Prince**, for **every side below that can realistically win**, not for one only.

**Goal.** One file, `tools/player/tweaks/fall_of_rome_peoples.py`, in which the standard AI (`original-units-1`) leads the side and a short table per side corrects what it does wrong. `tools/player/tweaks/rise_of_rome.py` shows the form: the clients give the side, and for `judge.py` an environment variable names it, what is common stands once, what differs stands in the table. Each side that passes its test becomes an AI partner in the game.

**The sides, in this order**

| No. | Side | Where it stands today | A win needs | Seeds of its judgement, never to be practised on |
| ---: | --- | --- | --- | --- |
| 4 | Vandals | 9 points in the seat, 8 to 12 as a computer's side | 14 points | 57401 to 57424 |
| 3 | Francs | 11 points in the seat | 16 points | 57301 to 57324 |
| 5 | Visigoths | 5 points in the seat, 4 to 11 as a computer's side | 13 points | 57501 to 57524 |
| 2 | Anglo-Saxons | 4 points in the seat | 12 points | 57201 to 57224 |

**What is known** (1 January 2027, Prince, all other sides the standard AI)
- The figures of the seat are of one game each: begin with the base on seeds 1 to 8.
- The West Romans are solved by a program of their own (`docs/play/rome/`, 21 of 24 on Deity): its notes know the map, the walls and the garrisons. The Byzantines (23 of 46) and the Huns (9 to 36 of 49) are too far from a win: leave them out.
- Each people has another file, so `SCENARIO` must follow the side as `CIV` does.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. Work on the branch `play/fall-of-rome-peoples`.
2. Read `AGENTS.md`, `docs/play/protocol.md` (chapter "The standard AI in your seat, and a file of tweaks"), `docs/play/common-fixes.md` and `docs/play/why-lost.md`. Their rules hold; where this page says otherwise, this page holds.
3. The owner's game is at `/home/diego/totengine-private/CIVTOT`; change nothing there. Work in the copy beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. The scenario is in the installation, with a file of its own for each people: `FallRome/SCN/ROMFALL_VAN.scn` (Vandals), `ROMFALL_FRA.scn` (Francs), `ROMFALL_VIS.scn` (Visigoths), `ROMFALL_SAX.scn` (Anglo-Saxons). In each only the points of that people decide.
4. `cargo build --release -p totui --example seat --example whole_game`

**How to go on, side after side**
1. **The base**: `python3 tools/player/standard.py "FallRome/SCN/ROMFALL_VAN.scn" 4 1-8 --difficulty 2`. If it wins 5 of 8 or more by itself, change nothing and go to step 4 with it: that is a partner for nothing.
2. **What is missing**: five lines, not more, in `docs/play/fall-of-rome-peoples/README.md`: which points, from where, by which turn.
3. **Corrections**, library first (`led(TWEAKS, use=[...])`), one change at a time on seeds 1 to 8. Keep what helps, take out what does not. More fixes are often worse: they take each other's gold and men.
4. **Judge** as soon as 5 of 8 are won: criterion first (**12 or more of 24, and more than the standard AI on the same seeds**; where your program IS the standard AI, 12 are enough), push, freeze the commit, then the side's seeds, once. A miss is written down as a miss.
5. **Give a side up** when two different ideas on eight games each leave it below 3 of 8. Say what was missing and take the next side. Do not stay on one side for more than about two hours.

**Ideas.** All four begin with much army and few towns, and lose by splitting it. Gather it, take the nearest towns with points while they are weakly held, two men in each, no war with the next neighbour before the last is done. *Vandals* and *Francs* lack 3 to 5 points only: two or three more towns held to the end.

**Report** after each side, in one table: side, standard AI, your program, judged or given up. Three records of won games (`.orders`) a side.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides. Your tweaks read only the seat's view; leave `SEES` at `None`, so that the AI that leads sees what it sees in all partners.
- No change in `crates/`. A fault of the engine is an issue with the shortest way to see it.
- Nothing of the scenario goes into git: no file, picture or text; records and our own words are allowed.
- Push every hour. Open a pull request when the first side has passed and go on in the same branch; do not merge, the session in Claude checks and merges.
