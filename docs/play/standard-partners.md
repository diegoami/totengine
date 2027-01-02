# Which sides the standard AI wins with in a person's seat: the judgement

## The criterion, written before any of its games

- **Who is judged**: a side of an installed scenario that the standard AI won with in at least 3 of 4 practice games in a person's seat (seeds 1 to 4, `docs/play/standard.json`), and that wins fewer than 5 of 8 games
  (seeds 1 to 8) when nobody gives an order there. A side that wins 5 of 8 or more by doing nothing is not judged and is no partner: it is listed as "wins by itself".
- **The games**: 24, seeds 62001 to 62024, which nobody has played or looked at; Prince, the author's barbarians; every other side played by the standard AI. The build is one commit, named with the result.
- **What is a win**: the verdict of the scenario's own points at its end, decisive or marginal. A people that is wiped out has lost, whatever the points of the others say; so has a game that breaks off.
- **Passed**: 12 of 24 or more. A miss stays in the table as a miss, and no side is played again on other seeds.
- **No tweaks**: the AI plays as it is, and it knows more than the seat sees, as the original's does.

## An addition, written after the first count and before the second

The 15 sides of the first count were played by the Rust tool (`examples/results`). Beside a person sits `tools/player/standard.py`. Both ask the same AI for every order; but where an envoy asks something that the AI has no answer for, the
tool gives the game's default and the program its own (`skills.Player.on_question`). On seed 62001, looked at for each side before this was written, 13 of 15 games ended alike and two did not. So **the program itself plays the same 24 seeds**,
and its count is the one that a partner is shown with. The criterion is the same, 12 of 24; a side has to pass in both counts. Beside it stands what a seat that only ends its turns wins on the same 24 seeds.

## The second count was stopped; the third, written before its first game

After 88 of its 360 games the second count was stopped: in a person's seat the AI never changed its government. The original weighs that every eighth turn, and the adviser waited until it had been wanted three turns in a row
(`crates/engine/src/human/standard.rs`). With the mended adviser (the word `governs` of the seat's `standard`) it is another player, so:

1. **Who is another player?** The program plays one game of each of the 15 sides with `governs` and without, on seed 62001. A side whose two games are the same order for order, to the end, never changes its government there. It keeps the second
   count, which is then played to its end on seeds 62001 to 62024. Should a later game of those seeds differ all the same, that is not looked for, but the program is entered without `governs`.
2. **The others** are judged anew: the program with `governs`, 24 fresh seeds, 63001 to 63024, which nobody has played. The criterion is as before: 12 of 24, a victory by the scenario's verdict, a game that breaks off is lost. The first
   count, without `governs`, stays below as what it is and carries no partner.
3. **Beside it**, on the same 24 seeds, the seat that only ends its turns. A side that wins 15 of 24 or more that way (the same share as 5 of 8) wins by itself and is no partner, also where it was let in by its eight games.

4. **Added when the seat without orders had played seeds 62001 to 62024, still before any game of the third count**: five of the 15 sides win 15 or more of those 24 without an order: the British of The Great War, the United Nations of Hidden, and
   in The Fall of Rome the West Romans (Francs' version), the Anglo-Saxons and the Byzantines (Vandals' version). They win by themselves, are no partners and are not judged again. Eight games had let them in by chance. Ten sides are left.

5. **Who is another player, played** (build 78f5a6ab): of the ten sides only the West Europeans of WW79 make a revolution on seed 62001. The nine others play the same with `governs` and without, order for order, up to 18,576 orders in a
   game. So those nine end the second count on seeds 62001 to 62024, and WW79 plays 63001 to 63024 with `governs`.
6. **How the second count is ended, written before it goes on**: all 24 games of each of the nine with this one build, the 88 that were played before among them. They are played with `governs`, as the program is now; a game without a revolution
   is the same game without it. Where a game has one, it is played without `governs` too, and that one counts, as point 1 says. If no game of a side has one, the program as it is now has been judged, and is entered so.

## The first count: the Rust tool, without a change of government

Seeds 62001 to 62024, Prince, the author's barbarians, build 06f60f79. Beside it a seat that only ends its turns, on seeds 1 to 8 and, played afterwards, on the same 24.

| Scenario | Side | Won | Without an order, seeds 1 to 8 | Without an order, the same 24 seeds |
| --- | --- | ---: | ---: | ---: |
| The Great War | Russians | 24 of 24 | 1 of 8 | 0 of 24 |
| The Great War | French | 21 of 24 | 3 of 8 | 12 of 24 |
| The Great War | British | 20 of 24 | 4 of 8 | 16 of 24 (wins by itself) |
| Hidden | G-Philes | 24 of 24 | 2 of 8 | 1 of 24 |
| Hidden | United Nations | 22 of 24 | 4 of 8 | 16 of 24 (wins by itself) |
| Hidden | Paranoids | 19 of 24 | 0 of 8 | 0 of 24 |
| Zeus | The Believers | 22 of 24 | 0 of 8 | 0 of 24 |
| Zeus | Cowards | 21 of 24 | 2 of 8 | 6 of 24 |
| WW79 | West European | 20 of 24 | 1 of 8 | 14 of 24 |
| The Fall of Rome, the Byzantines' version | Huns | 23 of 24 | 2 of 8 | 9 of 24 |
| The Fall of Rome, the Francs' version | West Romans | 22 of 24 | 4 of 8 | 23 of 24 (wins by itself) |
| The Fall of Rome, the Vandals' version | Anglo-Saxons | 19 of 24 | 4 of 8 | 19 of 24 (wins by itself) |
| The Fall of Rome, the Vandals' version | Byzantines | 19 of 24 | 4 of 8 | 21 of 24 (wins by itself) |
| The Mongol Horde | Turks | 15 of 24 | 3 of 8 | 6 of 24 |
| East Wind | Americans | 15 of 24 | 0 of 8 | 4 of 24 |

## The result

Played on 2 January 2027 by the program itself (`tools/player/standard.py`, build 78f5a6ab), Prince, the author's barbarians. **All ten sides pass.** No game broke off. None of the nine sides of the second count made a revolution in any of its
games, so the program as it is now has been judged; of the games that had been played before the count was stopped, every one came out the same. WW79 made a revolution in 17 of its 24.

| Scenario | Side | Won | Decisive | Without an order, same seeds | Seeds |
| --- | --- | ---: | ---: | ---: | --- |
| The Great War | Russians | **24 of 24** | 2 | 0 of 24 | 62001 to 62024 |
| The Fall of Rome, the Byzantines' version | Huns | **24 of 24** | 10 | 9 of 24 | 62001 to 62024 |
| Zeus | The Believers | **24 of 24** | 24 | 0 of 24 | 62001 to 62024 |
| Zeus | Cowards | **20 of 24** | 20 | 6 of 24 | 62001 to 62024 |
| Hidden | G-Philes | **20 of 24** | 17 | 1 of 24 | 62001 to 62024 |
| Hidden | Paranoids | **19 of 24** | 18 | 0 of 24 | 62001 to 62024 |
| The Great War | French | **18 of 24** | 2 | 12 of 24 | 62001 to 62024 |
| WW79 | West European | **18 of 24** | 0 | 11 of 24 | 63001 to 63024 |
| The Mongol Horde | Turks | **16 of 24** | 3 | 6 of 24 | 62001 to 62024 |
| East Wind | Americans | **15 of 24** | 0 | 4 of 24 | 62001 to 62024 |

**How to read it.** The AI's own merit is large with the Russians, the sides of Zeus and Hidden, the Huns, the Turks and the Americans. With the French of The Great War and the West Europeans of WW79 a seat without orders wins about half of its games, so a
good part of their victories is the other side's failure. In all ten scenarios the points of one other side decide: to win is to let that side fall short, and is not the same as to hold many points.

The games of the first count (the Rust tool) came to somewhat different figures, 15 to 24; they stand above as what they are.

A second count of the French of The Great War on seeds 64001 to 64024: 20 of 24, and 12 without an order ([with sorties they are no better](great-war/judged-french.md)).

## Later: the Indians of WW79, written before their games

With the AI that may change its government the practice games were played again (2 January 2027). One more side comes under the rule at the head of this page: the Indians of WW79 (side 7), 3 of 4, and 4 of 8 without an order. They are judged as the others
were: the program itself, `governs`, build 78f5a6ab, Prince, the author's barbarians, 24 seeds that nobody has played, 65001 to 65024; 12 of 24 to pass; the seat without orders on the same seeds, and who wins 15 of them that way is no partner.

**No partner.** The program won 14 of 24 (4 decisive), and the seat without orders 17 of the same 24 (6 decisive). The Soviet Bloc falls short by itself; the AI's moves with the Indians add nothing to that.

## The Scenario League, written before its games

Two more steps were put before the judgement, for 152 sides of the Scenario League's scenarios had won at least 2 of 4 games as computers: first the seat without orders, seeds 1 to 8, until 5 were won or 4 were not; then, for those who do
not win by themselves, the AI in the person's seat, seeds 1 to 4. Fifteen sides come under the rule at the head of this page, 3 of 4 and fewer than 5 of 8 without an order:

| Scenario | Sides |
| --- | --- |
| The Korean War (`Korea.scn`) | United Nations |
| Falklands War | British |
| Yugoslavia | N.A.T.O. |
| Fortress Europe | Axis |
| Congo! | South Africans, Ugandans |
| Total War 1941-1945 (`TotalWar.scn`, `TotalWar_BR.scn`) | Japanese, in both |
| Red October | Poles |
| Dictator II, the final battle | British Allies |
| Yom Kipur 1973 (`2Players.scn`, `October War.scn`, `Yom Kipur War.scn`) | Israelis, in all three |
| Spanish Civil War (ToTPP) | Nationalist Spanish |
| Vietnam 1965-1975 | North Vietnam, in the next block: it has to be begun on all its three maps |

The fourteen others are judged as the sides above were: the program itself (`tools/player/standard.py`, `governs`), build 7b0ea84f, Prince, the author's barbarians, 24 seeds that nobody has played, 66001 to 66024. **Passed: 12 of 24**; a game that breaks
off is lost; no side is played again on other seeds. Beside it the seat without orders on the same seeds, and who wins 15 of them that way wins by itself and is no partner.

Seen before this was written: one practice game of the program, seed 1, of seven of them, and three more of the Korean War. Six won; the United Nations won one of four, where the Rust tool had won four of four. The cause is no fault of the
program's moves: the tool asks the AI also the first question of the game, before the first turn, which takes dice. Without that question the tool plays the program's game and loses it too.

Two rules were added when 26 of the 336 games had been played and 13 of them looked at:

- **A game that its author's event ends** gives the program no verdict (Fortress Europe ends so on every practice seed). There the author's own ending counts: the fall of Suez to the Axis is their victory, the fall of Berlin to the Soviets the
  Allies'. An ending that names no winner is no victory. The one game of Fortress Europe that was played without that being written down is played again on its seed.
- **The seat without orders may win no more than three quarters as often** as the program on the same seeds; the older rule, 15 of 24 by itself, stays.

## Near misses on easier levels, written before their judgement

The League's judgement above waits. First come sides with which the standard AI won nothing on Prince and reached about half of the points or more. It played each on Prince, Warlord and Chieftain, seeds 1 to 8, and the seat without orders
four games a level. Who won 5 of 8 on some level, and not without orders, is judged on the **hardest** such level:

| Scenario | Side | Won on Prince, Warlord, Chieftain | Judged on | Seeds |
| --- | --- | --- | --- | --- |
| The American Revolution | British | 1, 6, 8 of 8 | Warlord | 70001 to 70024 |
| the same, after the miss on Warlord | British | 8 of 8 on Chieftain | Chieftain | 70601 to 70624 |
| The American Civil War | Federals | 0, 0, 6 of 8 | Chieftain | 70101 to 70124 |
| World War II, Europe | Axis | 0, 0, 7 of 8 | Chieftain | 70201 to 70224 |
| The Spanish Armada | Spanish | 0, 3, 7 of 8 | Chieftain | 70301 to 70324 |
| Congo! (`congo[C].scn`) | Congolese | 0, 1, 6 of 8 | Chieftain | 70401 to 70424 |
| Yom Kipur 1973 (`October War.scn`) | United Arab Republic | 0, 6, 8 of 8 | Warlord | 70501 to 70524 |
| The Boer War | Boers | 0, 6 of 8, Chieftain not played yet | Warlord | 72101 to 72124 |
| Falklands War | Argentinians | 0 of 4, 7 of 8, not played | Warlord | 70701 to 70724 |
| The Fall of Rome, the Francs' version | Francs | 0, 3, 6 of 8 | Chieftain | 70801 to 70824 |
| Great War of Africa (`congo[R].SCN`) | Rwandans | 0, 0 of 4, 8 of 8 | Chieftain | 70901 to 70924 |
| The Fall of Rome, the Visigoths' version | Visigoths | 0, 0 of 4, 5 of 8 | Chieftain | 71001 to 71024 |
| 30 Years' War | Spanish | 0, 3, 7 of 8 | Chieftain | 71101 to 71124 |
| 30 Years' War | Swedish | 0, 1, 8 of 8 | Chieftain | 71201 to 71224 |
| Yom Kipur 1973 (`October War.scn`), after the miss on Warlord | United Arab Republic | 8 of 8 on Chieftain | Chieftain | 71301 to 71324 |

**Two sides missed on Warlord, the British with 4 of 24 and the United Arab Republic with 10 of 24** (none without an order); that stays. Their second rows, on Chieftain and on fresh seeds, were written after it and before their own games: another level is another
question, and the miss stands beside the answer. Without orders none of them won a game on any level. The other version of Yom Kipur 1973, `2Players.scn` (0, 4, 8 of 8), is the same scenario and is not judged.

**A House Divided, the Confederates, is not judged.** By points they win 5 of 8 on Chieftain; but its author ends the game with "the South has won its independence" when Lincoln falls, or on turn 44 when the Union has not done enough, and that came in every
game, also in all twelve without an order. By the rule above they win by themselves.

**The games**: the program itself (`tools/player/standard.py`, `governs`, no tweak), build 7b0ea84f, the author's barbarians. **Passed: 12 of 24**, victory by the scenario's verdict, and the seat without orders, on the same seeds and level, wins no
more than three quarters as often. A game that breaks off is lost; no side is played again on other seeds. A partner's row names its level. Further sides of the sweep are added here in the same way, each before its own games.

<!-- levels: results -->
### The results so far

| Scenario | Side | Level | Won | Decisive | Without an order, same seeds | Seeds | |
| --- | --- | --- | ---: | ---: | ---: | --- | --- |
| The American Revolution | British | Warlord | **4 of 24** | 0 | 0 of 24 | 70001 to 70024 | missed |
| The American Civil War | Federals | Chieftain | **11 of 24** | 0 | 0 of 24 | 70101 to 70124 | missed |
| World War II, Europe | Axis | Chieftain | **21 of 24** | 0 | 0 of 24 | 70201 to 70224 | passed |
| The Spanish Armada | Spanish | Chieftain | **18 of 24** | 0 | 0 of 24 | 70301 to 70324 | passed |
| Congo! (`congo[C].scn`) | Congolese | Chieftain | **15 of 24** | 2 | 0 of 24 | 70401 to 70424 | passed |
| Yom Kipur 1973 (`October War.scn`) | United Arab Republic | Warlord | **10 of 24** | 2 | 0 of 24 | 70501 to 70524 | missed |
| The Boer War | Boers | Warlord | **17 of 24** | 1 | 0 of 24 | 72101 to 72124 | passed |
| The American Revolution | British | Chieftain | **24 of 24** | 0 | 0 of 24 | 70601 to 70624 | passed |
| Falklands War | Argentinians | Warlord | **19 of 24** | 5 | 0 of 24 | 70701 to 70724 | passed |
| The Fall of Rome, the Francs' version | Francs | Chieftain | **19 of 24** | 19 | 0 of 24 | 70801 to 70824 | passed |
| Great War of Africa (`congo[R].SCN`) | Rwandans | Chieftain | **21 of 24** | 1 | 0 of 24 | 70901 to 70924 | passed |
| The Fall of Rome, the Visigoths' version | Visigoths | Chieftain | **12 of 24** | 4 | 0 of 24 | 71001 to 71024 | passed |
<!-- levels: end -->
