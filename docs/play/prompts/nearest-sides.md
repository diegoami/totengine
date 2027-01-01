You work on **the four sides that are nearest to a win and have no partner**, on **Prince**, one after the other. This is research: for each side find out WHY the points are missing, by following single orders, and mend that one thing.

**Goal.** For each side a short file of tweaks in `tools/player/tweaks/` by which the standard AI (`original-units-1`) wins at least 12 of 24 fresh games. Then the side becomes an AI partner in the game.

| | Side | Scenario | Stands at | A win needs | Judgement seeds, never practised on |
| ---: | --- | --- | --- | --- | --- |
| 1 | **Federals** (5) | `Scenario/CIVILWAR/civilwar.SCN` | 24 to 31 points | 46 | 58501 to 58524 |
| 2 | **Japanese** (2) | `Scenario/EASTWIND/EASTWIND.SCN` | 10 to 20 points | 28 | 58201 to 58224 |
| 3 | **Allies** (6) | `Scenario/WWII/WWII.SCN` | the Axis at 17 to 20 | the Axis at 16 or fewer | 55601 to 55624 |
| 4 | **Vandals** (4) | `FallRome/SCN/ROMFALL_VAN.scn` | 6 to 16 points, 1 of 4 won | 14 | 57401 to 57424 |

**A correction first.** Earlier prompts said "only what the side can see", and the corrected runs therefore set `SEES = "seat"` while the plain standard AI beside them saw the whole board. That was a handicap and my mistake. **Leave `SEES` at `None`**, as all partners in the game do. Your own tweaks still read only the seat's view. Results with `SEES = "seat"` are not to be compared with the plain AI's.

**What is known, and where I would look first**

*Federals.* They need 16 more points than they get. In the all-computer game looked at they reached 36 points on turn 43 and stood there for the last 41 turns, **with 130 to 208 soldiers, 109 to 150 of them idle, and 3,500 to 5,400 gold unspent.** Kentucky's Louisville, Lexington, Paducah and Bowling Green (a point each) have one to three men and were never attacked, for there is peace. Richmond (3) fell. Most Confederate towns with points were never attacked at all; they hold two or three men. So: one gathered army down the rivers, another from Richmond; Diplomats with the gold (`buy_towns`); think about the peace with Kentucky early.

*Japanese.* 46 turns only. In the game looked at **8,000 to 10,000 gold lay unspent from turn 25 on and up to 49 soldiers stood idle.** Nobody attacked Nanking, Nanning, Kunming, Dutch Harbor, Irkutsk, Mandalay or Rangoon. Peking is worth 3 (six men). Wonders are points here too: see which towns hold one. So: gold into Diplomats and transports in the first ten turns; China from Shanghai inland with one army; the islands one by one with two men each.

*Allies.* Your own games missed by one point, the Axis at 17. Without the handicap and with what you learnt at Amsterdam and Oslo, try the cheapest single points: Tripoli from Egypt with everything that stands there, on the first turns; Oslo with four men more than its garrison; then hold what is taken with two men.

*Vandals.* Three to five points short, once over the line. Keep the army together, take the two or three nearest towns with points, leave two men in each.

**What others have found out, and worth knowing**
- `tools/player/fixes/` has new pieces: `muster` (gathers attackers before they march), `sortie` (strikes every enemy in the open near a town, and goes back behind the walls), `stay_in`. In Ancient Empires `sortie` brought Babylon from 6 to 17 points and Assyria from 2 to 11, because units there attack with 5 to 9 and defend with 2. **Look at the units' attack and defence first: where attack is stronger, who strikes first wins; where defence is, garrisons and walls do.**
- More fixes are often worse: they take each other's gold and men. One at a time.
- Towns taken are mostly held when two men stand in them the same evening; bought men come a turn later, so infantry marches along.
- The standard AI disbands soldiers it cannot support, also at war (`rehome`).

**How to go on**
1. In the clone of totengine: `git checkout main && git pull`, branch `play/nearest-sides`. Read `AGENTS.md`, the chapter on tweaks in `docs/play/protocol.md`, and `docs/play/common-fixes.md`.
2. `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. A scenario that is not there: copy its folder from `/mnt/c/games/civ2mge/SCENARIO/` (`CIVILWAR`; `BESTONET/EASTWIND`) into `Scenario/` of the copy; `WWII.SCN` and `WWII.TXT` lie directly in `/mnt/c/games/civ2mge`. Change nothing in the sources nor in `CIVTOT`.
3. `cargo build --release -p totui --example seat --example whole_game`
4. For each side: the plain AI on seeds 1 to 8. Then take ONE game and follow it: where does the army stand on turns 10, 20, 40, what does the gold do, which town with points could have fallen and why did it not. Write these five lines down. Mend the first cause. Then eight games. Then the next cause.
5. **Judge** at 5 of 8: criterion first (12 or more of 24, more than the plain AI, and more than a seat that only ends its turns, `judge.py --idle`, all on the same seeds), push, freeze, play once.
6. **Give up** a side after four causes mended without a side reaching 3 of 8, or after three hours. Say what you learnt: that is worth a page.

**Rules.** Prince (2), the author's barbarians, the standard AI on all other sides. No change in `crates/`. Nothing of a scenario in git but records and our own words. Push every hour; a pull request with the first result, good or bad; do not merge, the session in Claude checks and merges.
