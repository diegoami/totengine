You work on **sides that have never won a game, and came near**, one after the other. Follow one game order by order, mend the first cause, play eight games, then the next cause. **Where Prince does not fall, you try the same side on an easier level**: that is allowed and wanted, and it has its own rules below.

**Goal.** For each side a short file of tweaks by which the standard AI (`original-units-1`) wins at least 12 of 24 fresh games, on the hardest level on which that can be done. Then the side becomes an AI partner in the game, offered for that level.

| | Side | File | Plain AI on Prince | On Warlord | On Chieftain | A win needs | Judgement seeds: Prince / Warlord / Chieftain |
| ---: | --- | --- | --- | --- | --- | --- | --- |
| 1 | **Boers** (5) | `BoerWar/BoerWar.scn` | 0 of 4: 15, 15, 12, 16 | 3 of 4: 21, 22, 20, 17 | 4 of 4: 26 to 27 | 18 points on turn 187 | 71101 / 71131 / 71161 |
| 2 | **United Arab Republic** (4) | `YomKipur/October War.scn` | 0 of 4: 7, 3, 10, 8 | 3 of 4: 20, 13, 25, 15 | 4 of 4: 21 to 30 | 14 points on turn 37 | 71201 / 71231 / 71261 |
| 3 | **Spanish** (6) | `Armada/armada.scn` | 0 of 4: 7, 4, 7, 9 | 3 of 4: 12, 10, 16, 15 | 2 of 4: 9, 8, 17, 14 | 12 points on turn 61 | 71301 / 71331 / 71361 |
| 4 | **British** (6) | `Scenario/INDEPEND/independ.scn` | your trials: 1 of 8 at best | 4 of 4: 25, 26, 29, 25 | 4 of 4: 28 to 30 | 24 points on turn 78 | 54601 / 54731 / 54761 |
| 5 | **Serbs** (1) | `Yugoslavia/yugoslav v2/yugoslav.scn` | 0 of 4: 42, 49, 46, 48 | 0 of 4: 48 to 49 | 0 of 4: 51 to 53 | 75 points on turn 126 | 71501 / 71531 / 71561 |

Each row of seeds is the first of 24. Seeds 1 to 4 on 2 January 2027, the plain AI with `governs`. **A seat that only ends its turns won 0 of 4** for the first four sides on Warlord and on Chieftain too, so a victory there is the AI's own.

**News of 2 January, from fresh games of the plain AI, 24 each:** Boers on Warlord 17, passed; Spanish on Chieftain 18, passed (Warlord 3 of 8 in practice); British on Chieftain 24, passed, **on Warlord only 4**; the United Arab Republic's on Warlord is running. So Prince is open for all, Warlord for the Spanish and the British. Four games mislead: before a judgement let a side win 14 of 24 in practice.

**What the numbers say.** One level makes the difference for sides 1 to 4: the plain AI wins on Warlord already, and a session in Claude judges that as it is. **So your work on them is Prince**: 2 or 3 points for the Boers, 4 to 6 for the others, and for the British 6 to 10. As a *computer's* side the same AI wins on Prince 4 of 4 with the Boers (20 to 24 points) and with the Spanish (14 to 18): it can be done, and the question is what the person's seat loses. The **Serbs** are the one side here that no level brings near: what is missing there is conquest, and every level is open.

**The order on each side**

1. **Prince.** The plain AI on seeds 1 to 8. Then `guard_objectives` alone; `sortie` alone; `guard_objectives`, `muster`, `sortie` together; each on the same eight.
2. If none wins 5 of 8: follow the nearest loss order by order. Where does the army stand on turns 10, 20, 40; what does the gold do; which town with points could have fallen, or need not have been lost? Mend the first cause, eight games, next cause. Three causes, or two hours.
3. **5 of 8 on Prince: judge there**, and the side is done.
4. **Else the next level down.** Take your best version *and* the plain AI to Warlord (`--difficulty 1`), seeds 1 to 8 each. 5 of 8 for one of them: judge on Warlord. If both do, take the one with more wins. If neither does but one is within two points in most games, one more cause may be mended there.
5. **Else Chieftain** (`--difficulty 0`), the same.
6. Nothing on Chieftain either: give the side up, and write what was missing, with the points on all three levels.

A side judged on Warlord or Chieftain may be tried again on Prince later, when you have a new idea. Say so in its page.

**Judging.** `python3 tools/player/judge.py tweaks.NAME SEEDS OUT.jsonl --difficulty N`
- Write and push first: the frozen program, the **level**, the 24 seeds of that level, and the criterion: 12 or more of 24, more than the plain AI, and a seat that only ends its turns (`--idle`) wins fewer than three quarters as often. All three arms on the same seeds **and on the same level**.
- Play once. A miss is written down as a miss. After a miss on Prince you may go on to Warlord with its own seeds; on one level a side is judged once.
- Every table, file and sentence names the level. "Won on Warlord" is never "solved", and figures of two levels are never added.

**How to begin**
1. `git checkout main && git pull`, branch `play/near-misses`; `cargo build --release -p totui --example seat --example whole_game`.
2. `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`. INDEPEND is there from your last round. The others come from the Scenario League; put each into a folder of its own below `Scenario/League/` of that copy, real files and no links:

```bash
cd "$CIVTOT_HOME" && mkdir -p Scenario/League && cd Scenario/League
get() { curl -fL -o "/tmp/$1.zip" "$2" && mkdir -p "$1" && python3 -I -m zipfile -e "/tmp/$1.zip" "$1"; }
get BoerWar https://sleague.civfanatics.com/images/b/b0/Boerwar14.zip
get YomKipur https://sleague.civfanatics.com/images/b/b3/Yom_Kipur_-Day_of_Treason_1973_v2.0.zip
get Armada https://sleague.civfanatics.com/images/2/22/Armada14.zip
get Yugoslavia https://sleague.civfanatics.com/images/1/10/Yugov2.zip
```

   The files in the table are below `Scenario/League/`. Never run a program that comes with an archive. If a download fails, go on with the next side and say so; do not look for another source.
3. Read the chapter on tweaks in `docs/play/protocol.md`, `docs/play/common-fixes.md`, and what you learnt in `docs/play/nearest-sides-2/`.

**Worth knowing**
- Leave `SEES` at `None` and `governs` on, as the plain AI has them. Your own tweaks read only the seat's view.
- What a level changes: `docs/play/levels.md`. On Warlord and Chieftain a computer's attack on your men counts half; so **guards may be needless there and attackers worth more**: do not take a tweak for Prince along unseen, which is why both versions are played.
- `peace with everybody` and caravans that reach the wonder's town brought the Seleucids of The Rise of Rome from 16 to 24 of 24. Peace helps where a side leads and is then attacked by all.
- One tweak at a time: together they take each other's gold and men.

**Not for you:** the Federals, the Swedish and Spanish of the Thirty Years' War, the Congolese, the Francs, the Axis and the Roman Senate are in work in Claude. The Confederates of A House Divided need nobody: the author's own event ends the war with their victory.

**Rules.** The author's barbarians, the standard AI on all other sides. No change in `crates/`. Nothing of a scenario in git but records and our own words. Push every hour; a pull request with the first side that passes on any level, and one at the end; do not merge, the session in Claude checks and merges.
