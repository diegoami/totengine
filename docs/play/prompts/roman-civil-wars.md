You work on **Roman Civil Wars**, on **Prince**, for **every side below that can realistically win**, not for one only.

**Goal.** One file, `tools/player/tweaks/roman_civil_wars.py`, in which the standard AI (`original-units-1`) leads the side and a short table per side corrects what it does wrong. `tools/player/tweaks/rise_of_rome.py` shows the form: the clients give the side, and for `judge.py` an environment variable names it, what is common stands once, what differs stands in the table. Each side that passes its test becomes an AI partner in the game.

**The sides, in this order**

| No. | Side | Where it stands today | A win needs | Seeds of its judgement, never to be practised on |
| ---: | --- | --- | --- | --- |
| 1 | Roman Senate | 13 to 15 points | 24 points | 56101 to 56124 |
| 5 | Parthians | 9 to 10 as a computer's side | 24 points | 56501 to 56524 |
| 4 | Egyptians | 9 to 10 as a computer's side | 24 points | 56401 to 56424 |

**What is known** (1 January 2027, Prince, all other sides the standard AI)
- **Each side is judged by its own points**, towns and wonders together; 12 or fewer are a defeat. The other four sides end with 1 to 4 points: leave them out.
- **Every wonder is a point for whoever holds its city.** Alexandria 3, Memphis 2 (Egyptians), Babylon 2, Ecbatana 2, Ctesiphon 1 (Parthians), Rhodus 2 and Artaxata 2 (barbarians), Petra 1, Hispalis 1.
- From the Senate's nearest town: Rhodus 3 squares, Alexandria 10, Memphis 13, Artaxata 13, Ctesiphon 14, Petra 16, Babylon 18, Ecbatana 22. The standard AI attacked none of them in the game looked at.
- A game takes about five minutes, so choose what you try with care.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. Work on the branch `play/roman-civil-wars`.
2. Read `AGENTS.md`, `docs/play/protocol.md` (chapter "The standard AI in your seat, and a file of tweaks"), `docs/play/common-fixes.md` and `docs/play/why-lost.md`. Their rules hold; where this page says otherwise, this page holds.
3. The owner's game is at `/home/diego/totengine-private/CIVTOT`; change nothing there. Work in the copy beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. The scenario is `Scenario/Roman Civil Wars/RomCivWars.SCN`.
4. `cargo build --release -p totui --example seat --example whole_game`

**How to go on, side after side**
1. **The base**: `python3 tools/player/standard.py "Scenario/Roman Civil Wars/RomCivWars.SCN" SIDE 1-8 --difficulty 2`. If it wins 5 of 8 or more by itself, change nothing and go to step 4 with it: that is a partner for nothing.
2. **What is missing**: five lines, not more, in `docs/play/roman-civil-wars/README.md`: which points, from where, by which turn.
3. **Corrections**, library first (`led(TWEAKS, use=[...])`), one change at a time on seeds 1 to 8. Keep what helps, take out what does not. More fixes are often worse: they take each other's gold and men.
4. **Judge** as soon as 5 of 8 are won: criterion first (**12 or more of 24, and more than the standard AI on the same seeds**; where your program IS the standard AI, 12 are enough), push, freeze the commit, then the side's seeds, once. A miss is written down as a miss.
5. **Give a side up** when two different ideas on eight games each leave it below 3 of 8. Say what was missing and take the next side. Do not stay on one side for more than about two hours.

**Ideas.** *Senate:* Rhodus at once (barbarians, no peace is broken), then one gathered army for Alexandria, Memphis and Petra: 8 points, and 2 or 3 single towns. *Parthians:* Artaxata first (barbarians), then the towns with points in Syria. *Egyptians:* keep the 5 points of Alexandria and Memphis safe, then Petra, Rhodus and Syria; new wonders with caravans (`finish_wonders`) where the towns can build any.

**Report** after each side, in one table: side, standard AI, your program, judged or given up. Three records of won games (`.orders`) a side.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides. Your tweaks read only the seat's view; leave `SEES` at `None`, so that the AI that leads sees what it sees in all partners.
- No change in `crates/`. A fault of the engine is an issue with the shortest way to see it.
- Nothing of the scenario goes into git: no file, picture or text; records and our own words are allowed.
- Push every hour. Open a pull request when the first side has passed and go on in the same branch; do not merge, the session in Claude checks and merges.
