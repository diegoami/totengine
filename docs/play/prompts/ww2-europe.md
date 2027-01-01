You work on one scenario of ToTEngine: **World War II, Europe, as the Axis** (civilization 3), on **Prince**.

**Goal.** Lead this side with the standard AI (`original-units-1`, the original game's own) in the person's seat, and correct only what it does wrong, in one short file of tweaks, so that it wins. Do not write a whole new player program.

**What is known** (1 January 2027; the standard AI in the person's seat without tweaks, Prince, all other sides the standard AI, seeds 1 to 8, which count as used):
- **7 draws and 1 narrow defeat of 8**, 15 to 20 points; 32 are a narrow victory, 54 a decisive one, of 70.
- Only 46 turns, so a wasted early turn counts.
- The objectives of the Axis alone decide.
- **Every wonder is a point for whoever holds its city, and two of the best targets stand in no list of objectives: Alexandria is worth 3, London 4.** Name them in `Targets` yourself.
- **Read first `docs/play/missing-points/world-war-ii.md`**: every town with points, way, men by turn and walls, from 16 practice games. In short: 17 points are safe; 5 more are ours and get lost (Konigsberg, Tripoli, Oslo, Amsterdam, Marseilles); 2 wonders can be finished by turn 9; **Alexandria 3 and Suez 1 lie 3.3 and 4.3 moves from Tobruk and no game ever tried them: one man stands in Alexandria on turn 1, three about turn 6, so go at once.** That makes 28. The last 4 are London by sea and early (4 men on turn 1, 8 on turn 10), or four single towns in the east and north.
- `tools/player/wonder_points.py` and the common fixes `guard_objectives`, `spend_gold`, `calm_cities` and `take_objectives` bring about 20 points together. What is missing is a plan for Africa, and for London or the east.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. `docs/play/protocol.md` must have the chapter "The standard AI in your seat, and a file of tweaks". If it has not, stop and tell me: the base is not merged yet.
2. Read `AGENTS.md`, `docs/play/handover/README.md`, that chapter, `docs/play/why-lost.md`, `docs/play/campaign-tools/city-care.md` and, if it is there, `docs/play/common-fixes.md`. Their rules hold; where this prompt says otherwise, this prompt holds.
3. My game is at `/home/diego/totengine-private/CIVTOT`. Change nothing there. Work in the copy `CIVTOT-lab` beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. The scenario's file is `Scenario/WWII/WWII.SCN`. If it is not there, make that folder in the copy and put `WWII.SCN` and `WWII.TXT` from my Multiplayer Gold installation into it (they lie directly in `/mnt/c/games/civ2mge`; change nothing there).
4. `cargo build --release -p totui --example seat --example whole_game`

**Step 1: the facts.**

```bash
python3 tools/player/standard.py "Scenario/WWII/WWII.SCN" 3 1-8 --difficulty 2 --orders /tmp/ww2-europe
```

This must give about the results above. Look into two or three of these games (`--log`, the records) and write one page, `docs/play/ww2-europe/where-it-goes-wrong.md`: what costs the victory, and the two or three corrections that should bring it, each with what it should bring and why. `why_lost.py` shows the same side as a COMPUTER's side: useful for the map and the targets, but a computer's side has advantages, so its points are not yours. Show me this page before you go on.

**Step 2: the tweaks**, in `tools/player/tweaks/ww2_europe.py`. Use the ready-made ones of the chapter and the common fixes of the library (`led(TWEAKS, use=[...])`) before you write one of your own. Likely here, in this order: Targets, use_idle, guard_objectives, spend_gold, last_days. One change at a time, against the AI without tweaks on the same seeds:

```bash
python3 tools/player/judge.py tweaks.ww2_europe 1-8 --difficulty 2 --log
```

A tweak that does not help is taken out again. Eight games show only large effects.

**Step 3: judge.** Write the criterion down and push it first: at least 12 wins of 24 on Prince. Freeze the commit. Seeds 51301 to 51324, which nobody has played, and the AI without tweaks on the same seeds beside it. The best of many tries always looks better than it is, so only this counts. Report a miss as a miss, with what the losses have in common. Never practise on these seeds.

**Step 4: leave something behind.** Add to `docs/play/common-fixes.md` (or, if it is not there yet, to your own page) what helped and what did not, with figures, misses too. A tweak of yours that would help elsewhere goes into the library in the same form. Three records of won games (`.orders`) into `docs/play/ww2-europe/`.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides.
- The tweaks use only what the side can see.
- No change in `crates/`. A fault of the engine is an issue on GitHub with the shortest way to see it.
- Nothing of the scenario goes into git or an issue: no file, picture or text. Records (`.orders`) and our own words are allowed.
- Push at least every hour on the branch `play/ww2-europe`. Open a pull request when you have a result, good or bad, and do not merge it: the session in Claude checks and merges. If it wins, the side becomes an AI partner in the game.
