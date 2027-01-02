You work on **the next sides that are near to a win and have no partner**, on **Prince**, one after the other, in the way that found the Vandals: follow one game order by order, mend the first cause, play eight games, then the next cause.

**Goal.** For each side a short file of tweaks by which the standard AI (`original-units-1`) wins at least 12 of 24 fresh games. Then the side becomes an AI partner in the game.

| | Side | Scenario | Stands at (4 games) | A win needs | Judgement seeds, never practised on |
| ---: | --- | --- | --- | --- | --- |
| 1 | **Byzantines** (6) | `Scenario/JIHAD/jihad.SCN` | 1 won, 17 to 21 points | 21 points on turn 125 | 59601 to 59624 |
| 2 | **Revolutionaries** (6) | `Scenario/HIDDEN/HIDDEN.SCN` | 2 won, wiped out in 2 | the Hidden Foundation (1) at 20 or fewer | 59701 to 59724 |
| 3 | **West Romans** (1) | `FallRome/SCN/ROMFALL_VAN.scn` | 2 won | the Vandals (4) at 11 or fewer on turn 111 | 59101 to 59124 |
| 4 | **Japanese** (2) | `Scenario/EASTWIND/EASTWIND.SCN` | your four trials 0 of 8; see below | 28 points on turn 46 | 58201 to 58224 |
| 5 | **British** (6) | `Scenario/INDEPEND/independ.scn` | 1 of 8 | 24 points on turn 78 | 54601 to 54624 |

Sides 2 and 3 win nothing when they only end their turns (0 of 8 each), so a victory there is the AI's own.

**Try first, before you follow any order.** It costs minutes, and it may be all that is needed: the Americans of 1776 went from 14 to **23 of 24** by one common fix. On seeds 1 to 8, each against the plain AI:

1. `guard_objectives` alone
2. `sortie` alone
3. `guard_objectives`, `muster`, `sortie` together

If one of them wins 5 of 8, judge it at once and take the next side.

**What is known**
- *Byzantines:* as a computer's side they win 4 of 4 with 21 to 33 points; in the person's seat they end at 17 to 21, just below. They hold most of what they need: likely it is towns lost by small garrisons, so guards first.
- *Revolutionaries:* twice won, twice wiped out. So it is a question of living: what kills them, and when?
- *West Romans:* they need not grow, only keep the Vandals at 11 or fewer. Your own notes on the Vandals say which towns decide: Carthago (3 points), Hippo Regius, Caesarea, Leptis Magna, and Spain. Hold exactly these.
- *Japanese:* `guard_objectives`, `muster` and `sortie` together gave 29, 26, 30, 20, 18, 25, 26, 16 on seeds 1 to 8 (two won), the plain AI 10 to 20. Begin from there; your landing with loaded transports (26 on seed 2) may be what is missing.
- *British:* the same three together won 1 of 8, 24 points. Two towns make the gap, Charlestown by sea on the first turns and Philadelphia with four guns: `docs/play/missing-points/american-revolution.md`.

**How to go on**
1. `git checkout main && git pull` after pull request 1056 is in (it is), branch `play/nearest-sides-2`, and build again: `cargo build --release -p totui --example seat --example whole_game`. **The standard AI changes its government now** (`governs`, on by default in `standard.py`); so play the plain AI's eight games anew for every side, old figures are of an older player. Leave `SEES` at `None`.
2. `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. A scenario that is not there: copy its folder from `/mnt/c/games/civ2mge/SCENARIO/` (`JIHAD`, `INDEPEND`; `BESTNET2/HIDDEN`; `BESTONET/EASTWIND`) into `Scenario/` of the copy. Change nothing in the sources nor in `CIVTOT`.
3. Then as in `docs/play/prompts/nearest-sides.md`: one game followed, five lines, the first cause mended, eight games.
4. **Judge** at 5 of 8: criterion first (12 or more of 24, more than the plain AI, and a seat that only ends its turns wins fewer than three quarters as often, all on the same seeds), push, freeze, play once.
5. **Give up** a side after the three fixes and three causes mended without 3 of 8, or after three hours.

**Rules.** Prince (2), the author's barbarians, the standard AI on all other sides. No change in `crates/`. Nothing of a scenario in git but records and our own words. Push every hour; a pull request with the first side that passes, and one at the end; do not merge, the session in Claude checks and merges.
