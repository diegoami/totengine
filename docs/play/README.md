# Scenarios played to win

One seat of a scenario is played as a person would play it: first by hand, turn by turn, with a diary; then a program
is written that follows the plan by itself, and it is judged on games nobody has looked at. The other seats are played by
the original's AI (`original-units-1`).

| Scenario | Seat | By hand | The program | Read |
| --- | --- | --- | --- | --- |
| The Falklands War | British | decisive victory (seed 1) | 24 of 24 on seeds 1001 to 1024, 23 of 24 on 7001 to 7024 (7003 lost). Since then the original's AI plays more like the original: 24 of 24 on 1001 to 1024 again (one of them marginal), 23 of 24 on fresh seeds 8001 to 8024 (8014 lost) | [plan](falklands/strategy.md), [diary](falklands/diary.md), [how it was judged](falklands/judged.md) |
| The Fall of Rome, by the ToTPP rules it asks for | West Romans | not won by hand | 21 of 24 on seeds 4001 to 4024 (12 decisive), and 21 of the same 24 (13 decisive) on the rules of 2026-12-28; the original's AI in the same seat wins 4 of the same 24. Before, without those rules, 23 of 24 | [plan](rome/strategy.md), [diary](rome/diary.md), [how it was judged](rome/judged.md) |
| Alexander the Great | Macedonians | not won | not won: 7 points on each of four development seeds, 21 needed; Macedonia makes too few shields to take and hold what counts | [plan](alexander/strategy.md), [diary](alexander/diary.md) |
| Hannibal, by the ToTPP rules it asks for | Carthaginians | decisive victory, 46 of 46 points (seed 31), **first of five parts only**; the record is to be watched at commit `00fc4a2` | 24 of 24 on seeds 3101 to 3124 (23 decisive), **against the first of the scenario's five parts only**: 74 of its 349 events are played ([why](hannibal/judged.md)), to be judged again when all are; the original's AI in the same seat wins none of them | [plan](hannibal/strategy.md), [diary](hannibal/diary.md), [how it was judged](hannibal/judged.md) |
| The American Revolution | British | marginal victory, 28 points (seed 41); the record is to be watched at commit `31b4e9b` | being written | [plan](independence/strategy.md), [diary](independence/diary.md) |

A seat that only ends its turns loses all 24 decisively, in either scenario.

**To watch a game again on the map**, with the scenario in the folder its file names ([where it comes from](../scenarios.md)):

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/falklands/program-seed1001.orders --film
```

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/rome/program-seed4024.orders --film
```

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/hannibal/program-seed3118.orders --film
```

`--features desktop --bin totdesktop` opens a window of its own. Without `--film` the watching screen has its frame. For the result alone:

```sh
cargo build --release -p totui --example seat
python3 tools/player/seat.py replay docs/play/falklands/program-seed1001.orders
```

It gives the recorded orders to a new game and prints the result. A record belongs to its build: when computer play changes, the same orders
meet another game and are refused. The program's game is recorded anew then; the Falklands by hand (`hand-seed1.orders`) can be seen again at commit `4e8d53db`, Hannibal by hand (`hannibal/hand-seed31.orders`) at `00fc4a2`, the American Revolution (`independence/hand-seed41.orders`) at `31b4e9b`: keep the file, `git checkout` that commit and give `--replay` the file's path. [How a program or a person at a prompt takes a seat](protocol.md).
 