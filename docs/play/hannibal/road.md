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

**While it was running (2026-12-28).** The raw lines say "crash" for games that had reached the author's end: after the end my `seat.py` closed the engine without reading its last
message, both waited for each other, and after 20 seconds the judge wrote "crash" over the result. The judgement was left as it was. The orchestrating session then decided, when
the first four games were known to have reached the author's end:

- A game counts as won if and only if its recorded orders, given to a new game on the same build, bring the author's "You have won" before any other end.
- A game whose orders do not reach it is lost, whatever the reason, and so is one that hung or crashed before its end.
- Both numbers stand here side by side: the raw count by the letter of the criterion above, and the count by replay.

**A second run ends the discussion**, fixed before any of its seeds was played:

- Seeds **3601 to 3624**, which nobody has played or looked at. The same program and the same engine; the seat is mended (commit `1f54a9a`), nothing else.
- The criterion is the one above to the letter: at least **20 victories in 24**, only the author's victory counts, a crash or a hang is a loss.
- The two other arms are not played again.

### The first run, seeds 3501 to 3524

Played from a frozen checkout of commit `82ca964` on the engine of `f572cf8` (`a3dc3a50` merged).

| In the Carthaginian seat | Author's victory |
| --- | ---: |
| **the program, counted by replay** (the rule settled during the run) | **24 of 24** |
| the program, raw count to the letter of the criterion | 0 of 24: every line says "crash", after the end of the game |
| the original's AI | 0 of 24 |
| nobody (only ends its turns) | 0 of 24 |

By the letter the first run fails, for a fault of the judge and not of the play. By replay it meets its aim. That is why there is a second run.

All games of the program ended on turns 63 to 74 (median 64) with 41 to 46 points. The parts began:

| Part | Turns | Median |
| --- | --- | ---: |
| 2 | 18 to 48 | 23 |
| 3 | 24 to 57 | 38.5 |
| 4 | 31 to 59 | 41.5 |
| 5 | 31 to 62 | 44 |

The original's AI: 16 marginal defeats, 16 to 20 points; 8 games ended by an event before the deadline (seeds 3505, 3509, 3517, 3518, 3519, 3522, 3523, 3524, after 88 to 193 rounds). The
bench does not say which event; that it was a victory is not to be believed, for Carthage had not more than 18 points in any of these eight. Nobody in the seat: 24 decisive defeats, 10 to 12 points.

Raw lines, untouched: `road-judged-3501.jsonl`; the replays: `road-replayed-3501.txt`; the other arms: `road-original-ai-3501.jsonl`, `road-idle-3501.jsonl`. Three of the games to check or watch:
`road-seed3504.orders` (fewest points, 41), `road-seed3505.orders` and `road-seed3507.orders` (the longest, 74 turns).

**Outside check:** the orchestrating session gave the orders of seeds 3504, 3505 and 3507 to new games with a replay of its own, and read "You have won" on turns 64, 65 and 74.

### The second run, seeds 3601 to 3624

Played from a frozen checkout of commit `85ec5dd`, with the mended seat, on the same engine. **22 of 24, the author's victory, by the letter of the criterion: met.** No crash, no hang.
The victories came on turns 63 to 97 (median 64), with 44 to 46 points and all five parts in each.

**Lost: seeds 3620 (turn 27) and 3621 (turn 28), by Hannibal's death.** In part 2 the author lands a Roman army in Spain. The program had Hannibal in Ibera behind two men, and when the Romans came
near it sent him *out of* the town to look for a safer one; he stood alone on the road at night, and Roman horsemen killed him. In seed 3620 a second Hannibal besides stood in the open from the
start, for the program guards only one. Both are faults of the program and not bad luck.

Lines per game: `road-judged-3601.jsonl`.

## On the new engine: the third judgement of the road

**Fixed on 2026-12-28, and pushed before any of its seeds was played:**

- Seeds **3701 to 3724**. The aim is met with **at least 20 victories in 24**; only the author's "You have won" counts, in the judge's own lines.
- All other seats `original-units-1`. The engine is `2019d893`, merged into this branch: the player moves first, people are counted when a game begins, ships of all roles go by
  the original's AI.
- Three arms on the same seeds: the program, a seat that only ends its turns, the original's AI in our seat.
- A crash or a hang counts as a lost game. The program is not changed between the first and the last seed. Nobody has played or looked at any of these seeds.
- The program was mended since the second run: all Hannibals live in one town (Castrum Album) with four guards, and nobody leaves a town for the road when an enemy is near; and the
  Roman forts beside the hill before Rome are beaten first, for their zones of control bar the way (practice seed 41 stood there for 40 days).
- Practice on this engine: seeds 41 to 53, 3620 and 3621, played after looking at them; with the program as it is now, eight games and eight victories.

**Played on 2026-12-28** from a frozen checkout of commit `81a3d6e`: **24 victories in 24, all with the author's own ending. Criterion met**, in the judge's own lines.

| In the Carthaginian seat, seeds 3701 to 3724 | Author's victory | |
| --- | ---: | --- |
| **the program** | **24 of 24** | turns 62 to 203, median 64; 43 to 46 points |
| the original's AI | 0 of 24 | 18 marginal defeats; 6 games ended by an event before the deadline, after 86 to 189 rounds, with 16 to 21 points |
| nobody (only ends its turns) | 0 of 24 | all decisive defeats, 10 to 12 points |

| Part | began on turns | median |
| --- | --- | ---: |
| 2 | 18 to 46 | 22 |
| 3 | 25 to 112 | 36 |
| 4 | 30 to 117 | 44 |
| 5 | 32 to 200 | 45 |

Two victories came late. In seed 3714 (turn 124) Hadria fell only on turn 112. In seed 3721 Lilybaeum, which begins part 5, stood from turn 46 to turn 200 although 230 archers were in Italy: all men had left
Sicily and none came back, so the game was won on turn 203 of 204. That is a weakness of the program. A repair was tried after the judgement (eight men stay in Sicily) and
**taken back**, for it did harm: on the same twelve practice seeds, 54 to 65, the judged program won 12 and the changed one 11. On seed 65 the eight men were missing in Italy. With an earlier look the change
won 16 of 18. Taken back, the program plays seeds 48, 63, 65 and 3721 to the end on the same turns as the judged one (66, 184, 72, 203). Only a fetch by ship from Italy was kept, for when Lilybaeum is still Roman eight turns after its time.

Lines per game: `road-judged-3701.jsonl`, `road-original-ai-3701.jsonl`, `road-idle-3701.jsonl`.

## The program in the tree, on the engine of 31 December 2026

Until now the tree's text had no judgement of its own: it is the judged one with the fetch by ship. Fresh seeds **38101 to 38112**, all other seats
`original-units-1`, Emperor and Villages Only (the file's levels): **11 author's victories in 12 games**, on turns 61 to 65 (`road-judged-38101.jsonl`). Seed
38105 is lost at the deadline with 22 points: part 2 began on turn 23 and Hadria never fell, so part 3 never began. The fetch acts only from part 4 on, so
the judged text would have lost that game as well, and nothing speaks for taking it back.
