# The American Revolution: what the British program was tried with

Practice, no judgement: the program was changed after looking at these seeds. It has **never met a criterion and never been judged.** A win is 24 points.
All of it was played on the engine before 2019d893 (2026-12-28); **nothing has been measured on the engine since**.

**The best version** is `tools/player/independence.py` as it stands: **17 of 48 won** on seeds 41 to 88, mean 20.27, median 20, from 6 to 31 points. (Since then only a name that
crashed the program was put right, `c39f4f24`.) At turn 20 it holds 14 points on average, at 40 it has 18, at 60 it has 18.8: **the opening works, the middle stands still.**

| Round, seeds | Setting against the first line | Won | Mean | Points gained, with its standard error |
| --- | --- | ---: | ---: | --- |
| 1, 41 to 64 | the program of 09:42 | 3 of 24 | 18.58 | |
| | `ROSTER` (3, 1) or (2, 1): fewer men in towns | 2, 4 | 16.0 | about -2.6 |
| | `WATCH` (3, 2): fewer guards | 8 | 17.4 | -1.2 |
| | `BAND` 5: marching groups of five instead of three | 6 | 16.8 | -1.8 |
| | `CONVOYS` to Boston of 5 or 2 guns instead of 3 | 3, 2 | 16.6, 16.3 | -2.0, -2.3 |
| | `EARLY` 0.8: storm New York on the first days only when sure | 6 | 19.5 | +1.0; in round 2: -0.2 |
| | `STACK` 5: five on a square at night | 3 | 17.6 | -1.0 |
| 2, 65 to 88 | the program of 10:33 | 7 of 24 | 19.25 | |
| | `EARLY` 0.8 | 7 | 19.1 | -0.17 ± 0.89 |
| | the same with `WATCH` (3, 2) | 2 | 16.3 | -2.96 ± 1.40 |
| | the same with `BAND` 5 | 6 | 18.0 | -1.21 ± 1.55 |
| 3, 41 to 88 | the program of 11:45 | 10 of 48 | 18.23 | |
| | `SOUTH`: the southern fleet lands at Savannah first | 12 | 18.7 | +0.50 ± 1.11 |
| | **`SOUTH` and `STACK` 5** (kept) | **17** | **20.3** | **+2.04 ± 1.15** |
| | `SOUTH` and `HOME` 2: idle men go home only from very near | 12 | 17.6 | -0.67 ± 1.02 |
| 4, 41 to 64 | the version with both kept | 8 of 24 | 21.0 | |
| | `MARCH`: war parties march with the armies | 4 | 17.1 | -3.88 ± 1.02 |
| | `TRIBES`: war parties instead of Regulars | 5 | 17.5 | -3.50 ± 1.16 |
| | both, with 24 good defenders kept | 6 | 16.3 | -4.67 ± 1.10 |
| | `WATCH` (5, 3): more guards | 7 | 19.8 | -1.21 ± 1.10 |
| | `MASONS` 99: never build walls | 2 | 17.2 | -3.83 ± 1.07 |
| 5, 41 to 88 | the same version | 17 of 48 | 20.27 | |
| | `GUNS` 10 or 16: towns make guns when that many defenders stand | 12, 12 | 18.3, 18.4 | -2.00 ± 1.01, -1.85 ± 0.98 |

A gain of two standard errors is a hint, not a proof: with so many settings tried on the same seeds one or two look good by luck. The lines per game are in `practice.jsonl` (`round`, `settings`, `points` seed by seed
from `first_seed`). The first line of round 1 was printed by another run and is not in that file.

**Not in the table on purpose:** everything measured before 09:33 on that day. The script let the settings of one line stay for the next, so only first lines were right. `tools/player/trial.py` replaces it: a class of its own for every game.

**What helped, before these rounds:** the odds learned that a river adds half to a defence (16.0 to 18.6 points together with giving up the endless convoys to Brooklyn); one camp under Cornwallis until New York can be stormed in a day.
