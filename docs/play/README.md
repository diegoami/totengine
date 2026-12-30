# Scenarios played to win

One seat of a scenario is played as a person would play it: first by hand, turn by turn, with a diary; then a program
is written that follows the plan by itself, and it is judged on games nobody has looked at. The other seats are played by
the original's AI (`original-units-1`).

**To go on with this work: [the handover](handover/player.md)**: how to play, how long it takes, how a program is judged, which seeds are used up, the next step for each scenario.

| Scenario | Seat | By hand | The program | Read |
| --- | --- | --- | --- | --- |
| Ancient Empires 3500 BC | Assyrians | Opening only | 0/24 on seeds 23501–23524. No second capital. | [plan](ae3500/strategy.md), [diary](ae3500/diary.md), [judgement](ae3500/judged.md) |
| Ancient Empires 3500 BC | Multiple seats | Greeks captured Knossos on turn 229 (20009), lost it on 329. Assyrians took Ur on turn 282 (20010). Babylonians took Ecbatana on turn 193 (20011). Prince and Roving Bands, Babylon 20022 took Nineveh T242, Memphis T260 and Hattusas T270. Interrupted T297 at 4/7. Babylon 20026 held 4/7 T265–306 and ended at 1/7. Need 5. | Pending hand win | [hand diary and orders](ae3500-hand/diary.md) |
| The Falklands War | British | decisive victory (seed 1) | **24 of 24**, all decisive, on fresh seeds 10001 to 10024 and the engine of 2026-12-28; the original's AI in the same seat 12. Before: 24 of 24 on seeds 1001 to 1024, 23 of 24 on 7001 to 7024 (7003 lost). Since then the original's AI plays more like the original: 24 of 24 on 1001 to 1024 again (one of them marginal), 23 of 24 on fresh seeds 8001 to 8024 (8014 lost) | [plan](falklands/strategy.md), [diary](falklands/diary.md), [how it was judged](falklands/judged.md) |
| The Fall of Rome, by the ToTPP rules it asks for | West Romans | not won by hand | **23 of 24** (19 decisive) on fresh seeds 5001 to 5024 and the engine of 2026-12-28; the original's AI in the same seat 2. Before: 21 of 24 on seeds 4001 to 4024 (12 decisive), and 19 of the same 24 (14 decisive) on the rules of 2026-12-28; the original's AI in the same seat wins 4 of the same 24. Before, without those rules, 23 of 24 | [plan](rome/strategy.md), [diary](rome/diary.md), [how it was judged](rome/judged.md) |
| Alexander the Great | Macedonians | not won | not won: 7 points on each of four development seeds, 21 needed; Macedonia makes too few shields to take and hold what counts | [plan](alexander/strategy.md), [diary](alexander/diary.md) |
| Hannibal, by the ToTPP rules it asks for | Carthaginians | decisive victory, 46 of 46 points (seed 31), **first of five parts only**; the record is to be watched at commit `00fc4a2` | with the author's parts as they follow by his events: **23 of 24** on seeds 3401 to 3424 (22 decisive), by points at the deadline, in part 2 or 3 of five; before the parts were built 24 of 24 on 3101 to 3124; the original's AI in the same seat wins none of either | [plan](hannibal/strategy.md), [diary](hannibal/diary.md), [how it was judged](hannibal/judged.md) |
| Hannibal, the author's road through all five parts | Carthaginians | **the author's victory** on turn 74, second try on seed 51 | **24 of 24** on fresh seeds 3701 to 3724 and the engine of 2026-12-28; the original's AI and the idle seat none. Before: 22 of 24 on seeds 3601 to 3624 (two lost by Hannibal's death), and 24 of 24 on 3501 to 3524, counted by replaying each game, for the judge's own lines said "crash" after the end ([why](hannibal/road.md)); the original's AI and the idle seat none | [plan in words and diary](hannibal/road-diary.md), [the program and its judgement](hannibal/road.md) |
| Napoléon I, 1805 to 1815 | French | **not won**: stopped at turn 51 of 120 (seed 2, nothing taken back) with 5 of the 10 cities needed; Prussia and Russia had made peace on turn 35 | none | [notes](napoleon/notes.md), [diary with the mistakes](napoleon/diary.md) |
| Caesar's Gallic Wars, by TheNamelessOne, with its Lua script | Romans | **not won**: six games, 32 points at best, 50 needed; what is missing is written down | none | [diary and plan](caesar/diary.md), [handover](handover/caesar.md) |
| The American Revolution | British | marginal victory, 28 points (seed 41); the record is to be watched at commit `31b4e9b` | **not judged**; best practice 17 of 48 on seeds 41 to 88 | [plan](independence/strategy.md), [diary](independence/diary.md), [all that was tried](independence/practice.md) |

A seat that only ends its turns loses all 24 decisively, in either scenario.

**To watch a game again on the map**, with the scenario in the folder its file names ([where it comes from](../scenarios.md)):

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/falklands/program-seed1001.orders --film
```

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/rome/program-seed4021.orders --film
```

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/hannibal/program-seed9402.orders --film
```

`--features desktop --bin totdesktop` opens a window of its own. Without `--film` the watching screen has its frame. For the result alone:

```sh
cargo build --release -p totui --example seat
python3 tools/player/seat.py replay docs/play/falklands/program-seed1001.orders
```

It gives the recorded orders to a new game and prints the result. A record belongs to its build: when computer play changes, the same orders
meet another game and are refused. The program's game is recorded anew then; the Falklands by hand (`hand-seed1.orders`) can be seen again at commit `4e8d53db`, Hannibal by hand (`hannibal/hand-seed31.orders`) at `00fc4a2`, the American Revolution (`independence/hand-seed41.orders`) at `31b4e9b`: keep the file, `git checkout` that commit and give `--replay` the file's path. [How a program or a person at a prompt takes a seat](protocol.md).
 
