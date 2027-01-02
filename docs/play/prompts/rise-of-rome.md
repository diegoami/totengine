You work on **The Rise of Rome**, on **Prince**, for **every side below that can realistically win**, not for one only.

**Goal.** One file, `tools/player/tweaks/rise_of_rome.py`, in which the standard AI (`original-units-1`) leads the side and a short table per side corrects what it does wrong. `tools/player/tweaks/rise_of_rome.py` shows the form: the clients give the side, and for `judge.py` an environment variable names it, what is common stands once, what differs stands in the table. Each side that passes its test becomes an AI partner in the game.

**The sides, in this order**

| No. | Side | Where it stands today | A win needs | Seeds of its judgement, never to be practised on |
| ---: | --- | --- | --- | --- |
| 5 | Seleucid Greeks | 4 points; your plan: 10 on seed 1 | 9 points | 53501 to 53524 |
| 2 | Carthaginians | 2; your plan: 9 on seed 1 | 9 points | 53201 to 53224 |
| 1 | Romans | 3; your plan: 9 on seed 1 | 9 points | 53101 to 53124 |
| 6 | Independent Greeks and Allies | 3; your plan: 9 on seed 2 | 9 points | 53601 to 53624 |
| 3 | Macedonian Greeks | 1 to 2; your plan: 8 on seed 1 | 9 points | 53301 to 53324 |
| 7 | Celts | 1 to 2; your plan: 6 on seed 1 | 9 points | 53701 to 53724 |

**What is known** (1 January 2027, Prince, all other sides the standard AI)
- The Ptolemies are solved (34 of 48 fresh games) and are an AI partner already. Do not touch their part of the file: `tools/player/check_partners.py` must still say that they play their judged game.
- Your own plans for the other six sides were tried on one or two games only. They are the starting point: play each on seeds 1 to 8 as it is.
- Every completed wonder is a point, wherever it stands. `finish_wonders` alone won 7 of 8 practice games for the Ptolemies and then only 10 of 24 fresh ones: it builds and guards nothing. Wonders need guards, and eight games flatter.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. Work on the branch `play/rise-of-rome-all`.
2. Read `AGENTS.md`, `docs/play/protocol.md` (chapter "The standard AI in your seat, and a file of tweaks"), `docs/play/common-fixes.md` and `docs/play/why-lost.md`. Their rules hold; where this page says otherwise, this page holds.
3. The owner's game is at `/home/diego/totengine-private/CIVTOT`; change nothing there. Work in the copy beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. The scenario is `Scenario/ROME/ROME.SCN`, as in pull request 1047.
4. `cargo build --release -p totui --example seat --example whole_game`

**How to go on, side after side**
1. **The base**: `python3 tools/player/standard.py "Scenario/ROME/ROME.SCN" SIDE 1-8 --difficulty 2`. If it wins 5 of 8 or more by itself, change nothing and go to step 4 with it: that is a partner for nothing.
2. **What is missing**: five lines, not more, in `docs/play/rise-of-rome-all/README.md`: which points, from where, by which turn.
3. **Corrections**, library first (`led(TWEAKS, use=[...])`), one change at a time on seeds 1 to 8. Keep what helps, take out what does not. More fixes are often worse: they take each other's gold and men.
4. **Judge** as soon as 5 of 8 are won: criterion first (**12 or more of 24, and more than the standard AI on the same seeds**; where your program IS the standard AI, 12 are enough), push, freeze the commit, then the side's seeds, once. A miss is written down as a miss.
5. **Give a side up** when two different ideas on eight games each leave it below 3 of 8. Say what was missing and take the next side. Do not stay on one side for more than about two hours.

**Ideas.** The Ptolemies' recipe: walls in the towns in danger on the first turns, two men in each, wonders in the safest town with caravans, 150 gold kept. Look for each side's safest town first.

**Report** after each side, in one table: side, standard AI, your program, judged or given up. Three records of won games (`.orders`) a side.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides. Your tweaks read only the seat's view; leave `SEES` at `None`, so that the AI that leads sees what it sees in all partners.
- No change in `crates/`. A fault of the engine is an issue with the shortest way to see it.
- Nothing of the scenario goes into git: no file, picture or text; records and our own words are allowed.
- Push every hour. Open a pull request when the first side has passed and go on in the same branch; do not merge, the session in Claude checks and merges.
