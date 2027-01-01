# Ancient Empires 1200 BC: one program for every side, judged

**The program, the same for each side:** the standard AI with the common fixes `["guard_objectives", "muster"]`, both with the numbers they have by themselves ([what they do](../common-fixes.md)). No plan for a side.

**How it was chosen.** In practice, seeds 1 to 8 at Prince, points a game, a wiped-out side as 0:

| Side | standard AI | the program |
| --- | ---: | ---: |
| **Egyptians (5)** | 7.2 | **16.9** |
| **Sea Peoples (1)** | 5.9 | **15.6** |

Nobody came near the 30 points of a victory. So what is asked is not whether the program wins, but whether the side is clearly better off with it.

**Criterion, written before any of the games (1 January 2027).** Egyptians on seeds 52301 to 52324, Sea Peoples on seeds 52325 to 52348, which nobody has played; `Scenario/ToT_AE-1200BC/ae-1200b.scn`, Prince, the author's barbarians, all others `original-units-1`; on the same seeds in the same seat the
standard AI alone, and a side that only ends its turns. **A side passes if the mean of the 24 differences in points, program less standard AI, is more than two standard errors above zero, and the program is not wiped out more often than the standard AI.** A wiped-out side and a crash count 0 points. Each side for itself. The side without orders decides nothing
here; it is shown beside them.

## Result for the Egyptians: passed, narrowly

| 24 games | Points | Wiped out | Won |
| --- | ---: | ---: | ---: |
| **the program** | **15.8** | 0 | 0 |
| the standard AI alone | 12.2 | 2 | 0 |
| no order at all | 1.0 | 6 | 0 |

The mean difference is 3.6 points with a standard error of 1.6, that is 2.25 standard errors; more than two were asked for. The program is not wiped out more often. **In practice the gain had looked nearly three times as large** (16.9 against 7.2): the program held its figure, the standard AI did much better on the fresh seeds.
No game reached the 30 points of a victory.

Lines per game: `egyptians-52301-program.jsonl`, `egyptians-52301-standard-ai.jsonl`, `egyptians-52301-no-orders.jsonl`. Program `af7107be`, engine `b0b6270d`.

## Result for the Sea Peoples: passed

| 24 games | Points | Wiped out | Won |
| --- | ---: | ---: | ---: |
| **the program** | **12.8** | 0 | 0 |
| the standard AI alone | 8.7 | 0 | 0 |
| no order at all | 0.7 | 8 | 0 |

The mean difference is 4.2 points with a standard error of 1.5, that is 2.8 standard errors. In practice it had been 15.6 against 5.9. Lines per game: `sea-peoples-52325-program.jsonl`, `sea-peoples-52325-standard-ai.jsonl`, `sea-peoples-52325-no-orders.jsonl`.
