You work on **The American Revolution**, on **Prince**, for **every side below that can realistically win**, not for one only.

**Goal.** One file, `tools/player/tweaks/american_revolution.py`, in which the standard AI (`original-units-1`) leads the side and a short table per side corrects what it does wrong. `tools/player/tweaks/rise_of_rome.py` shows the form: the clients give the side, and for `judge.py` an environment variable names it, what is common stands once, what differs stands in the table. Each side that passes its test becomes an AI partner in the game.

**The sides, in this order**

| No. | Side | Where it stands today | A win needs | Seeds of its judgement, never to be practised on |
| ---: | --- | --- | --- | --- |
| 6 | British | 10 to 20 points; 2 of 24 won with the library | 24 points | 54601 to 54624 |
| 5 | Americans | not counted in the seat; as a computer's side 1 won, 1 drawn of 4 | the British at 15 or fewer on turn 78 | 54501 to 54524 |
| 3 | French | the same | the British at 15 or fewer | 54301 to 54324 |
| 7 | Iroquois and Allies | the same, wiped out in 2 of 4 | the British at 15 or fewer | 54701 to 54724 |

**What is known** (1 January 2027, Prince, all other sides the standard AI)
- **Only the points of the British decide.** They need 24; with 15 or fewer all others win, between them it is a draw. So for the Americans, French and Iroquois every town kept from the British counts, whoever holds it.
- Read `docs/play/missing-points/american-revolution.md`: every town with points, way and garrison.
- **British:** 15 points are nearly always held (Quebec, Montreal, New York, Boston, Hartford, Newport, Springfield). The gap is Charlestown (3, by ship on the first turns; by hand on turn 3) and Philadelphia (3, four guns or more; by hand on turn 21), then Wilmington, Albany and Savannah. The French land from about turn 19 on.
- `docs/play/independence/` has an older program (17 of 48 practice games on Deity) and a game won by hand.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. Work on the branch `play/american-revolution`.
2. Read `AGENTS.md`, `docs/play/protocol.md` (chapter "The standard AI in your seat, and a file of tweaks"), `docs/play/common-fixes.md` and `docs/play/why-lost.md`. Their rules hold; where this page says otherwise, this page holds.
3. The owner's game is at `/home/diego/totengine-private/CIVTOT`; change nothing there. Work in the copy beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. If the scenario is not there, copy the contents of `/mnt/c/games/civ2mge/SCENARIO/INDEPEND` into `Scenario/INDEPEND` of the copy (change nothing in the source).
4. `cargo build --release -p totui --example seat --example whole_game`

**How to go on, side after side**
1. **The base**: `python3 tools/player/standard.py "Scenario/INDEPEND/independ.scn" SIDE 1-8 --difficulty 2`. If it wins 5 of 8 or more by itself, change nothing and go to step 4 with it: that is a partner for nothing.
2. **What is missing**: five lines, not more, in `docs/play/american-revolution/README.md`: which points, from where, by which turn.
3. **Corrections**, library first (`led(TWEAKS, use=[...])`), one change at a time on seeds 1 to 8. Keep what helps, take out what does not. More fixes are often worse: they take each other's gold and men.
4. **Judge** as soon as 5 of 8 are won: criterion first (**12 or more of 24, and more than the standard AI on the same seeds**; where your program IS the standard AI, 12 are enough), push, freeze the commit, then the side's seeds, once. A miss is written down as a miss.
5. **Give a side up** when two different ideas on eight games each leave it below 3 of 8. Say what was missing and take the next side. Do not stay on one side for more than about two hours.

**Ideas.** *British:* a small campaign by sea against Charlestown at once, then four guns against Philadelphia; two men in each town won. *Americans:* the same list turned round: New York falls on turn 1 and Boston about turn 12 to 18, 3 points each; strong garrisons and walls in Boston, Philadelphia and Charlestown, and New York taken back, leave the British at 12 to 15. *French:* land early where the British are weakest: Quebec and Montreal (3 each) or New York. *Iroquois:* only after the others.

**Report** after each side, in one table: side, standard AI, your program, judged or given up. Three records of won games (`.orders`) a side.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides. Your tweaks read only the seat's view; leave `SEES` at `None`, so that the AI that leads sees what it sees in all partners.
- No change in `crates/`. A fault of the engine is an issue with the shortest way to see it.
- Nothing of the scenario goes into git: no file, picture or text; records and our own words are allowed.
- Push every hour. Open a pull request when the first side has passed and go on in the same branch; do not merge, the session in Claude checks and merges.
