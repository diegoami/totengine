# The Rise of Rome by one fix: `finish_wonders` judged

**What is tried.** The standard AI with the common fix [`finish_wonders`](../common-fixes.md) and nothing else, against the partner of the Ptolemies as it is ([14 of 24](prince-judged.md)). In practice on seeds 1 to 8 the fix won 7 of 8 and the partner 8 of 8.

**Criterion, written before any of the games (1 January 2027).** Ptolemaic Greeks (4), Prince, the file's own barbarians (Restless Tribes), all others `original-units-1`, seeds 52201 to 52224, which nobody has played, both programs on the same seeds and
the same build. **`finish_wonders` takes the partner's place if it wins at least 3 games more of the 24.** Otherwise the partner stays, and this page says what came out. A crash is a lost game.

## Result: a miss. The partner stays

| | Won of 24 | Wiped out before the deadline | Points, a wiped-out side as 0 |
| --- | ---: | ---: | ---: |
| `finish_wonders` alone | 10, two of them decisively | **10** | 5.7 |
| **today's partner** | **20** | 2 | 8.7 |

Three more wins than the partner were asked for; it has ten fewer. Every game that the fix won the partner won too, and ten that the partner won the fix lost.

**What it teaches.** Alone the fix builds more: up to 15 points where the partner stops at 10. But nobody guards the towns meanwhile. The partner's program begins with walls and garrisons for the towns that are attacked early, and stops its
wonders when it has enough. On eight practice seeds the fix had won 7 of 8, which looked like a solution: **eight games are too few to see that ten of twenty-four end in ruin.**

For the partner this is a second judgement: 20 of 24 here and [14 of 24](prince-judged.md) before, 34 of 48 on fresh seeds. So far apart two judgements of one program can lie by chance alone; the build was another one, but the judged game that was compared (seed 52104) is the same on both, order for order. Lines per game: `finish-wonders-52201.jsonl`, `judged-52201.jsonl`.
