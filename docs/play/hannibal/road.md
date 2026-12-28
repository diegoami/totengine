# Hannibal on the author's road

The author made five parts. Each begins when a certain city falls while the part before it is played, and the last ends with the fall of Rome: his text then says that
the war is won. `tools/player/hannibal_road.py` goes this way. (The other program, [strategy.md](strategy.md), wins by points at the deadline and stays in part 3,
for it takes Croton and Lilybaeum too early.)

1. **The plan is the old one:** turn 1 the three towns, sell what costs keep, archers, ships over to Sicily and the toe of Italy, Spain's soldiers over the Alps.
2. **A key city is not touched before its time:** Placentia (part 1), Hadria (2), Croton (3), Lilybaeum (4), Rome (5). Everything else may fall in any order.
3. **Sicily by Heraclea** instead of Lilybaeum: the first landing is on the other side of the island. Lilybaeum stays Roman, with our towns around it, until part 4.
4. **Hannibal himself** appears on turn 2. From part 2 on his death ends the game as lost. He never fights and lives in a quiet town in Spain with a garrison.
5. **Rome with everybody on one day**, as before. The author gives ballistas in Lilybaeum for it; the program has not been taught to use them on purpose.

What the author's parts bring, as seen in play: part 2 a Roman army by sea to Spain; part 3 begins with the plunder of Hadria, 500 gold; part 5 announces a Roman
landing in Carthage. In the practice games Rome fell before that landing mattered.

**By hand** the road was won afterwards, on turn 74: [the plan in words and the diary](road-diary.md).

**How it was learned.** The scenario had been won by hand before the parts were built ([diary.md](diary.md)). The road itself was **not** played by hand first: the author's
ReadMe and his messages name the cities, and the program was taught not to take them early. Practice seeds 41 to 47: the author's victory in all seven, on turns 63 to 69.
Two of them (43 and 44) hung at first in an endless loop, a man aboard a ship who was ordered to storm a town; that was mended and they were played anew.

**To watch:** `road-seed41.orders`, a practice game, 29,609 orders, played on the build of commit `f572cf8`. The author's victory on turn 64, with 46 points; 22 of the 38 attacks on
Rome won. Given again to a new game it ends in the same way on the same turn, and the viewer shows Rome fall and the author's last words. A game that ends by an
event has no board number in its record, so "the same board to the last unit" is not proved here.

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/hannibal/road-seed41.orders --film
```

## The judgement

**Fixed on 2026-12-28, and pushed before any of its seeds was played:**

- A game is won when the author's own event says so ("You have won"), which needs all five parts in his order, Hannibal alive and Rome taken. Points at the deadline do not count here.
- Seat: the Carthaginians. All other seats `original-units-1`. The author's Base version. The engine of commit `a3dc3a50`, merged into this branch.
- Seeds **3501 to 3524**. Nobody has played or looked at any of them.
- The aim is met with **at least 20 victories in 24**. A crash, a game that hangs, and a game that only wins by points count as lost.
- Three arms on the same seeds: the program, a seat that only ends its turns, the original's AI in our seat.
- The program is not changed between the first and the last seed.
