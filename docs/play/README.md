# Scenarios played to win

One seat of a scenario is played as a person would play it: first by hand, turn by turn, with a diary; then a program
is written that follows the plan by itself, and it is judged on games nobody has looked at. The other seats are played by
the original's AI (`original-units-1`).

| Scenario | Seat | By hand | The program | Read |
| --- | --- | --- | --- | --- |
| The Falklands War | British | decisive victory (seed 1) | 24 of 24 decisive on seeds 1001 to 1024; 23 of 24 on a second set, 7001 to 7024 (7003 lost) | [plan](falklands/strategy.md), [diary](falklands/diary.md), [how it was judged](falklands/judged.md) |

A seat that only ends its turns loses all 24 decisively.

**To see a game again**, with the scenario in the folder its file names ([where it comes from](../scenarios.md)):

```sh
cargo build --release -p totui --example seat
python3 tools/player/seat.py replay docs/play/falklands/hand-seed1.orders
```

It gives the recorded orders to a new game and prints the result. [How a program or a person at a prompt takes a seat](protocol.md).
