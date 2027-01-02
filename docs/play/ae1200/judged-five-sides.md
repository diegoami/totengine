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
