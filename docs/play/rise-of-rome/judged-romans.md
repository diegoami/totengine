# The Rise of Rome: the Romans, judged; Macedonians, Independent Greeks and Celts not

**The program** is that of [Carthaginians and Seleucids](judged-carthage-seleucids.md): the standard AI with the common fixes `["guard_objectives", "calm_cities", "finish_wonders"]` ([what they do](../common-fixes.md)), and **without changes of government** (`governs=False`). No plan for the side.

**How it was chosen.** In practice, seeds 1 to 24 at Prince, won of 24, and points a game with a wiped-out side as 0:

| Side | the program | with changes of government | gold buys caravans, two towns make them | four of the best guards for towns with two points or more, from the start |
| --- | ---: | ---: | ---: | ---: |
| **Romans** | **15** (7.2) | 13 (7.2) | 6 (3.5) | 13 (7.5) |
| Macedonians | 11 (5.8) | 4 (2.8) | 6 (3.8) | 8 (5.3) |
| Independent Greeks | 9 (6.4) | 4 (3.7) | 6 (5.1) | 6 (5.6) |
| Celts | 2 (6.8) | 2 of 8 (7.2) | 1 (5.8) | not played |

A side is judged if it wins 14 of 24 in practice. That is the Romans alone.

- **Changes of government do harm here.** In a game of Romans, Macedonians and Independent Greeks each, looked at turn by turn, the AI went to the Republic by turn 25; the shields of the Macedonians fell from 24 to 8, those of the Independent Greeks from 24 to 12. Shields are all that counts: in these three games nobody else built a new wonder.
- **Gold for caravans: no fair trial** (corrected on 2 January 2027). By a fault of `finish_wonders` the caravans of other towns never handed over what they brought, so the gold paid for nothing. [Repaired since](judged-peace.md); buying caravans has not been tried again.
- **How the Macedonians lose:** Abdera gathers the wonders and falls with up to eight points in it, held by one Archer or nobody, in about half of the cases without walls. Guards from the start did not help all the same: 8 wins instead of 11.

**Criterion, written before any of the games (2 January 2027).** Romans (1) on seeds 53101 to 53124, which nobody has played; Prince, the file's own barbarians (Restless Tribes), all others `original-units-1`; on the same seeds in the same seat the standard AI as it is today, with changes of government, and a side that only ends its turns.
**The program passes if it wins at least 12 of 24 and more than each of the two.** A crash is a lost game. One judgement only.

## Result: passed

| 24 games | Won | Points, a wiped-out side as 0 | Wiped out before the deadline |
| --- | ---: | ---: | ---: |
| **the program** | **15**, none decisively | 6.8 | 5 |
| the standard AI alone | 0 | 3.0 | 0 |
| no order at all | 0 | 0 | 24 |

As in practice: 15 of 24 there too. **The price is five games lost outright**, on turns 230 to 248; the standard AI alone ended with its three points every time.

**Eight of the nine lost games had had their nine points,** since turn 168 to 227, and lost them at the end: Rome fell in five of these eight between turn 225 and turn 245, with all its wonders or most of them. (It fell in the ninth lost game too, on turn 231.)

Lines per game: `judged-romans.jsonl`, `standard-ai-romans.jsonl`, `no-orders-romans.jsonl`. Whole games in `wonder-orders/`: 53101 (won, 10), 53111 (won, 12) and 53112 (Rome falls on turn 241). Engine `ca3b00ab`. [How the program plays](carthage-seleucids.md).
