# Ancient Empires 1200 BC: one program for five sides, judged

**The program, the same for each side** (`tools/player/tweaks/ae1200.py`): the standard AI, which may change its government, with the common fixes `["press_on", "sortie", "guard_objectives", {"muster": {"shy": 4}}]` ([what they do](../common-fixes.md)). No plan for a side. It differs from the program of [the first judgement](judged.md) by
`sortie`, `press_on`, `shy` and the changes of government.

**How it was chosen.** In practice, seeds 1 to 8 at Prince, points a game, a wiped-out side as 0, both with changes of government:

| Side | standard AI | the program | difference |
| --- | ---: | ---: | ---: |
| Egyptians (5) | 11.0 | 18.0 | +7.0 ± 3.0 |
| Sea Peoples (1) | 8.5 | 19.0 | +10.5 ± 3.7 |
| Babylonians (2) | 4.6 | 21.1 | +16.5 ± 1.7 |
| Assyrians (4) | 1.0 | 17.1 | +16.1 ± 3.2 |
| Greeks (6) | 4.6 | 6.9 | +2.2 ± 0.8 |

**Not judged:** the Hittites, who were wiped out in at least half of the games with every variant tried, and the Minor Powers, to whom nothing tried brought more than the standard AI has (3.2 points against 3.1). Both stay with the standard AI.

**Criterion, written before any of the games (2 January 2027).** `Scenario/ToT_AE-1200BC/ae-1200b.scn`, Prince, the author's barbarians, all others `original-units-1`, on seeds that nobody has played: Egyptians 52401 to 52424, Sea Peoples 52425 to 52448, Babylonians 52449 to 52472, Assyrians 52473 to 52496, Greeks 52497 to 52520. Three arms on the
same seeds in the same seat: the program, the standard AI alone (with changes of government), and a side that only ends its turns.

1. **A side passes if the mean of the 24 differences in points, program less standard AI, is more than two standard errors above zero, and the program is not wiped out more often than the standard AI.** A wiped-out side and a crash count 0 points.
2. Where the program wins at least 12 of 24 games (30 points), more than the standard AI and more than without an order, it passes as a winner too.

Each side for itself, one judgement only. The arm without an order is shown in any case.

## Result: all five pass, none as a winner

Points a game in the mean of 24 fresh games, a wiped-out side as 0:

| Side | **the program** | standard AI | no order | gain | in standard errors | wiped out (program / AI / no order) | won |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **Egyptians** | **20.2** | 9.4 | 0.8 | +10.8 ± 1.6 | 6.7 | 0 / 3 / 9 | 0 |
| **Sea Peoples** | **17.6** | 8.0 | 0.8 | +9.6 ± 1.9 | 5.1 | 0 / 0 / 4 | 0 |
| **Babylonians** | **21.9** | 6.2 | 1.3 | +15.8 ± 1.7 | 9.5 | 0 / 7 / 7 | 1 |
| **Assyrians** | **11.9** | 0.6 | 0.0 | +11.3 ± 1.9 | 6.1 | 4 / 19 / 19 | 0 |
| **Greeks** | **6.2** | 4.4 | 0.7 | +1.8 ± 0.5 | 3.4 | 0 / 0 / 0 | 0 |

No game crashed. **Nobody passes as a winner:** 30 points are needed, and only one game of 120 had them (Babylonians, seed 52469). The standard AI and the side without an order won none.

This time the practice kept its word: 18.0, 19.0, 21.1, 17.1 and 6.9 had been found there. Only the Assyrians fell clearly short of it, and they are still wiped out in one game of six. The gain of the Greeks is certain, but small.

Lines per game: `SIDE-SEED-program.jsonl`, `-standard-ai.jsonl` and `-no-orders.jsonl`. Engine: `ca3b00ab`.
Whole games to play again, in `orders/`: an ordinary one of each side (Egyptians 52404, Sea Peoples 52427, Babylonians 52449, Assyrians 52479, Greeks 52497) and the game that was won (Babylonians 52469). [How the program plays](strategy.md).
