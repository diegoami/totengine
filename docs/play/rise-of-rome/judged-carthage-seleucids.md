# The Rise of Rome: Carthaginians and Seleucids, judged

**The program, the same for both:** the standard AI with the common fixes `["guard_objectives", "calm_cities", "finish_wonders"]` ([what they do](../common-fixes.md)). No plan for the side.

**How it was chosen.** In practice, seeds 1 to 8 at Prince, won of 8:

| Side | `finish_wonders` alone | with guards and calm | the program of the Ptolemies' partner, with its plan for the side |
| --- | ---: | ---: | ---: |
| Romans | 1 | 4 | 3 |
| **Carthaginians** | 7 | **8** | 6 |
| Macedonians | 4 | 4 | 1 |
| **Seleucids** | 7 | **7** | 7 |
| Independent Greeks | 1 | 4 | 2 |
| Celts | 0 | 0 | 0 |

**Criterion, written before any of the games (1 January 2027).** Carthaginians (2) on seeds 53201 to 53224 and Seleucids (5) on seeds 53501 to 53524, which nobody has played; Prince, the file's own barbarians (Restless Tribes), all others `original-units-1`; beside it the
standard AI alone in the same seat on the same seeds. **A side passes if the program wins at least 12 of 24 and more than the standard AI alone.** Each side for itself. A crash is a lost game.

## Result: both pass

| | Won of 24 | Points, a wiped-out side as 0 | Wiped out before the deadline |
| --- | ---: | ---: | ---: |
| **Carthaginians**, the program | **12**, none decisively | 7.5 | 0 |
| the standard AI alone | 0 | 2.0 | 0 |
| **Seleucids**, the program | **17**, one of them decisively | 9.3 | 3 |
| the standard AI alone | 0 | 4.0 | 0 |

**Without a single order.** Added after the result, by a rule that now holds for every judgement: the same seat on the same seeds, which only ends its turns. The Carthaginians won 0 of 24 and were wiped out in 12, the Seleucids won 0 of 24 and were wiped out in 23. So the orders do win these games.

**The Carthaginians pass with exactly the 12 that were asked for:** one game less would have been a miss, so their share may well be somewhat under a half. Another six of their games ended with 8 points, one short. The practice had said 8 of 8 and 7 of 8; once more eight games had promised too much.

**The price for the Seleucids:** the program lost three games outright, on turns 111, 117 and 134. The standard AI alone never was wiped out.

**A restart.** The machine was restarted after the first 12 games of the Carthaginians, before anybody had read a result; all games were played again from the beginning, on the same seeds and the same build (`b0b6270d`).

Lines per game: `judged-carthage.jsonl`, `standard-ai-carthage.jsonl`, `judged-seleucids.jsonl`, `standard-ai-seleucids.jsonl`, `no-orders-carthage.jsonl`, `no-orders-seleucids.jsonl`. Whole games to play again, in `wonder-orders/`: Carthaginians 53204 (won, 10), 53212 (won, 12) and 53201 (Carthage falls on turn 246); Seleucids 53502 (won, 12),
53503 (decisive, 14) and 53512 (lost, no point left). [How the program plays](carthage-seleucids.md).

## Afterwards: a stronger guard at the end, no gain

Most lost games were lost after turn 200, with the wonders' town. In four of them that were played again, Carthage or Antioch stood with two to four Archers and Pikemen before three or four Cannons and cavalry. So `guard_objectives` learned `prize`: a town with three points or more keeps four of the best defenders, and walls, in the last
60 turns. In practice with the Carthaginians, seeds 9 to 24, it won **10 of 16, the program without it 9**: no clear gain, and therefore no new judgement. In the two lost games looked at, the four men were as old-fashioned as before. It is off by default, and the program stays as it was judged. With the Seleucids it was not tried to the end.
