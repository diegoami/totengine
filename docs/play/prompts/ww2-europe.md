You work on **World War II, Europe**, on **Prince**, for **every side below that can realistically win**, not for one only.

**Goal.** One file, `tools/player/tweaks/ww2_europe.py`, in which the standard AI (`original-units-1`) leads the side and a short table per side corrects what it does wrong. `tools/player/tweaks/rise_of_rome.py` shows the form: the clients give the side, and for `judge.py` an environment variable names it, what is common stands once, what differs stands in the table. Each side that passes its test becomes an AI partner in the game.

**The sides, in this order**

| No. | Side | Where it stands today | A win needs | Seeds of its judgement, never to be practised on |
| ---: | --- | --- | --- | --- |
| 1 | Russians | not counted in the seat; as a computer's side 4 draws of 4 | the Axis at 16 or fewer on turn 46 | 55101 to 55124 |
| 6 | Allies | the same | the Axis at 16 or fewer | 55601 to 55624 |
| 3 | Axis | 16 to 20 points; about 20 with the library | 32 points | 55301 to 55324 |

**What is known** (1 January 2027, Prince, all other sides the standard AI)
- **Only the points of the Axis decide.** They need 32; with 16 or fewer all others win; between them it is a draw. Led by the standard AI the Axis ends with 21 to 26 as a computer's side. So the Russians or the Allies must take about 6 to 10 points from them: that is nearer than the Axis' own victory.
- **Every wonder is a point for whoever holds its city**: Rome 2, Paris 2, Konigsberg 1 on the Axis' side; Alexandria 3 and London 4 on the Allies'.
- Read `docs/play/missing-points/world-war-ii.md`: every town with points, way and garrison.
- Turks, Spanish, Neutrals and French have no army for it: leave them out.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. Work on the branch `play/ww2-europe`.
2. Read `AGENTS.md`, `docs/play/protocol.md` (chapter "The standard AI in your seat, and a file of tweaks"), `docs/play/common-fixes.md` and `docs/play/why-lost.md`. Their rules hold; where this page says otherwise, this page holds.
3. The owner's game is at `/home/diego/totengine-private/CIVTOT`; change nothing there. Work in the copy beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. If the scenario is not there, put `WWII.SCN` and `WWII.TXT` from `/mnt/c/games/civ2mge` (they lie directly in it) into `Scenario/WWII` of the copy.
4. `cargo build --release -p totui --example seat --example whole_game`

**How to go on, side after side**
1. **The base**: `python3 tools/player/standard.py "Scenario/WWII/WWII.SCN" SIDE 1-8 --difficulty 2`. If it wins 5 of 8 or more by itself, change nothing and go to step 4 with it: that is a partner for nothing.
2. **What is missing**: five lines, not more, in `docs/play/ww2-europe/README.md`: which points, from where, by which turn.
3. **Corrections**, library first (`led(TWEAKS, use=[...])`), one change at a time on seeds 1 to 8. Keep what helps, take out what does not. More fixes are often worse: they take each other's gold and men.
4. **Judge** as soon as 5 of 8 are won: criterion first (**12 or more of 24, and more than the standard AI on the same seeds**; where your program IS the standard AI, 12 are enough), push, freeze the commit, then the side's seeds, once. A miss is written down as a miss.
5. **Give a side up** when two different ideas on eight games each leave it below 3 of 8. Say what was missing and take the next side. Do not stay on one side for more than about two hours.

**Ideas.** *Russians:* hold Leningrad, Minsk, Kiev and Odessa, then one gathered army against the nearest towns with points: Warsaw, Konigsberg, Krakow, Bucharest, a point each. *Allies:* hold London, Alexandria and Suez, take Tripoli with the men in Egypt (two or three defenders), then by sea Oslo, Amsterdam, Marseilles or Rome (2), and Paris (2) if it can be held or retaken. *Axis:* Alexandria and Suez at once from Tobruk, two wonders by turn 9, the five towns that get lost held, then London early or four towns in the east.

**Report** after each side, in one table: side, standard AI, your program, judged or given up. Three records of won games (`.orders`) a side.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides. Your tweaks read only the seat's view; leave `SEES` at `None`, so that the AI that leads sees what it sees in all partners.
- No change in `crates/`. A fault of the engine is an issue with the shortest way to see it.
- Nothing of the scenario goes into git: no file, picture or text; records and our own words are allowed.
- Push every hour. Open a pull request when the first side has passed and go on in the same branch; do not merge, the session in Claude checks and merges.
