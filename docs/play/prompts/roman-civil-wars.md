You work on one scenario of ToTEngine: **Roman Civil Wars, as the Roman Senate** (civilization 1), on **Prince**.

**Goal.** Lead this side with the standard AI (`original-units-1`, the original game's own) in the person's seat, and correct only what it does wrong, in one short file of tweaks, so that it wins. Do not write a whole new player program.

**What is known** (1 January 2027; the standard AI in the person's seat without tweaks, Prince, all other sides the standard AI, seeds 1 to 8, which count as used):
- **8 draws of 8**, 13 to 15 points; 24 are a narrow victory, 36 a decisive one, of 53. Last turn: 164.
- Each civilization is judged by its own objectives. The author calls the Senate the easiest side.
- **Every wonder is a point for whoever holds its city, and the seat does not list those cities as objectives.** At the start the Senate has 6 points from towns and 7 from wonders. **Rhodus is worth 2, lies 3 squares from ours and belongs to barbarians, so no peace is broken**: begin there. Further away: Alexandria 3 (10 squares), Memphis 2 (13), Artaxata 2 (13, barbarians), Ctesiphon 1 (14), Petra 1 (16), Babylon 2 (18), Hispalis 1 (18), Ecbatana 2 (22). The standard AI attacked none of them in the game looked at. Name them in `Targets` yourself. The Senate's towns can build no wonder on the first turn. `tools/player/wonder_points.py` (from The Rise of Rome, won 14 of 24 by wonders; on `main`) builds wonders with caravans, as far as the towns can build any.
- A game takes several minutes, so choose what you try with care.

**Before you begin**
1. In the clone of totengine: `git checkout main && git pull`. `docs/play/protocol.md` must have the chapter "The standard AI in your seat, and a file of tweaks". If it has not, stop and tell me: the base is not merged yet.
2. Read `AGENTS.md`, `docs/play/handover/README.md`, that chapter, `docs/play/why-lost.md`, `docs/play/campaign-tools/city-care.md` and, if it is there, `docs/play/common-fixes.md`. Their rules hold; where this prompt says otherwise, this prompt holds.
3. My game is at `/home/diego/totengine-private/CIVTOT`. Change nothing there. Work in the copy `CIVTOT-lab` beside it: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. The scenario's file is `Scenario/Roman Civil Wars/RomCivWars.SCN`. It is a Test of Time scenario and should be there; if not, ask me.
4. `cargo build --release -p totui --example seat --example whole_game`

**Step 1: the facts.**

```bash
python3 tools/player/standard.py "Scenario/Roman Civil Wars/RomCivWars.SCN" 1 1-8 --difficulty 2 --orders /tmp/roman-civil-wars
```

This must give about the results above. Look into two or three of these games (`--log`, the records) and write one page, `docs/play/roman-civil-wars/where-it-goes-wrong.md`: what costs the victory, and the two or three corrections that should bring it, each with what it should bring and why. `why_lost.py` shows the same side as a COMPUTER's side: useful for the map and the targets, but a computer's side has advantages, so its points are not yours. Show me this page before you go on.

**Step 2: the tweaks**, in `tools/player/tweaks/roman_civil_wars.py`. Use the ready-made ones of the chapter and the common fixes of the library (`led(TWEAKS, use=[...])`) before you write one of your own. Likely here, in this order: Targets, use_idle, hold_conquered, spend_gold. One change at a time, against the AI without tweaks on the same seeds:

```bash
python3 tools/player/judge.py tweaks.roman_civil_wars 1-8 --difficulty 2 --log
```

A tweak that does not help is taken out again. Eight games show only large effects.

**Step 3: judge.** Write the criterion down and push it first: at least 12 wins of 24 on Prince. Freeze the commit. Seeds 51401 to 51424, which nobody has played, and the AI without tweaks on the same seeds beside it. The best of many tries always looks better than it is, so only this counts. Report a miss as a miss, with what the losses have in common. Never practise on these seeds.

**Step 4: leave something behind.** Add to `docs/play/common-fixes.md` (or, if it is not there yet, to your own page) what helped and what did not, with figures, misses too. A tweak of yours that would help elsewhere goes into the library in the same form. Three records of won games (`.orders`) into `docs/play/roman-civil-wars/`.

**Rules**
- Prince (2), the author's barbarians, the standard AI on all other sides.
- The tweaks use only what the side can see.
- No change in `crates/`. A fault of the engine is an issue on GitHub with the shortest way to see it.
- Nothing of the scenario goes into git or an issue: no file, picture or text. Records (`.orders`) and our own words are allowed.
- Push at least every hour on the branch `play/roman-civil-wars`. Open a pull request when you have a result, good or bad, and do not merge it: the session in Claude checks and merges. If it wins, the side becomes an AI partner in the game.
