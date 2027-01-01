You work on one scenario of ToTEngine: **The American Revolution, as the British** (civilization 6), on **Prince**.

**Goal.** Lead this side with the standard AI (`original-units-1`, the original game's own) in the person's seat, and correct only what it does wrong, in one short file of tweaks, so that it wins. Do not write a whole new player program.

**What is known** (1 January 2027; the standard AI in the person's seat without tweaks, Prince, all other sides the standard AI, seeds 1 to 8, which count as used):
- **2 draws and 6 defeats of 8**, 10 to 20 points; 24 are a narrow victory. Last turn: 78. Wonders are no points here.
- **Read first `docs/play/missing-points/american-revolution.md`**: every town with points, way, men by turn and walls, from 24 practice games. In short: 15 points are nearly always held (Quebec, Montreal, New York, Boston, Hartford, Newport, Springfield). **The gap is two towns with 3 points each: Charlestown (the AI ever took it in 2 of 24 games; by hand it fell on turn 3, by ship) and Philadelphia (3 of 24; by hand on turn 21, with four guns or more).** Then three single towns, the nearest being Wilmington, Albany and Savannah. Salem and Hillsboro are taken often and lost again, because nobody stays.
- The French land from about turn 19 on: what is to be had cheaply should be had by then.
- `docs/play/independence/` holds an older program of its own (17 of 48 practice games on Deity, no judgement) and the record of a game won by hand, `hand-seed41.orders`. Take its openings as a source; the base stays the standard AI with tweaks.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. `docs/play/protocol.md` must have the chapter "The standard AI in your seat, and a file of tweaks". If it has not, stop and tell me: the base is not merged yet.
2. Read `AGENTS.md`, `docs/play/handover/README.md`, that chapter, `docs/play/why-lost.md`, `docs/play/campaign-tools/city-care.md` and, if it is there, `docs/play/common-fixes.md`. Their rules hold; where this prompt says otherwise, this prompt holds.
3. My game is at `/home/diego/totengine-private/CIVTOT`. Change nothing there. Work in the copy `CIVTOT-lab` beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. The scenario's file is `Scenario/INDEPEND/independ.scn`. If it is not there, make that folder in the copy and copy the contents of `/mnt/c/games/civ2mge/SCENARIO/INDEPEND` into it (change nothing there).
4. `cargo build --release -p totui --example seat --example whole_game`

**Step 1: the facts.**

```bash
python3 tools/player/standard.py "Scenario/INDEPEND/independ.scn" 6 1-8 --difficulty 2 --orders /tmp/american-revolution
```

This must give about the results above. Look into two or three of these games (`--log`, the records) and write one page, `docs/play/american-revolution/where-it-goes-wrong.md`: what costs the victory, and the two or three corrections that should bring it, each with what it should bring and why. `why_lost.py` shows the same side as a COMPUTER's side: useful for the map and the targets, but a computer's side has advantages, so its points are not yours. Show me this page before you go on.

**Step 2: the tweaks**, in `tools/player/tweaks/american_revolution.py`. Use the ready-made ones of the chapter and the common fixes of the library (`led(TWEAKS, use=[...])`) before you write one of your own. Likely here, in this order: a small campaign of your own by sea against Charlestown on the first turns, guard_objectives, take_objectives, Garrison for Salem and Hillsboro, spend_gold, last_days. One change at a time, against the AI without tweaks on the same seeds:

```bash
python3 tools/player/judge.py tweaks.american_revolution 1-8 --difficulty 2 --log
```

A tweak that does not help is taken out again. Eight games show only large effects.

**Step 3: judge.** Write the criterion down and push it first: at least 12 wins of 24 on Prince. Freeze the commit. Seeds 51501 to 51524, which nobody has played, and the AI without tweaks on the same seeds beside it. The best of many tries always looks better than it is, so only this counts. Report a miss as a miss, with what the losses have in common. Never practise on these seeds.

**Step 4: leave something behind.** Add to `docs/play/common-fixes.md` (or, if it is not there yet, to your own page) what helped and what did not, with figures, misses too. A tweak of yours that would help elsewhere goes into the library in the same form. Three records of won games (`.orders`) into `docs/play/american-revolution/`.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides.
- The tweaks use only what the side can see.
- No change in `crates/`. A fault of the engine is an issue on GitHub with the shortest way to see it.
- Nothing of the scenario goes into git or an issue: no file, picture or text. Records (`.orders`) and our own words are allowed.
- Push at least every hour on the branch `play/american-revolution`. Open a pull request when you have a result, good or bad, and do not merge it: the session in Claude checks and merges. If it wins, the side becomes an AI partner in the game.
