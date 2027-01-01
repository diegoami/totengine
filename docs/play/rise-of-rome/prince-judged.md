# The Rise of Rome on Prince — Ptolemaic judgement

The Ptolemaic Greeks won **14 of 24** games with the frozen plan, against **0 of 24** for the standard AI in the same seat. All 14 were marginal victories. The plan passed the [published target](prince-judgement-plan.md) of 12 wins. The Multiplayer Gold scenario sets Deity (5) and Restless Tribes (2). Both arms used Prince (2) and Restless Tribes (2).

The arms shared seeds 52101–52124, the release engine at `ea8ce88512e651d7ce65fb585709caea57d0a194`, and six opponents using `original-units-1`. The Ptolemaic corrections were frozen at `109f6af1607a761606cf015aa19a8c93d0073ffd` before any of these seeds were played. Victory required 9 points at turn 250 and decisive victory required 14. Games that ended before the deadline counted as non-wins. There were no crashes or timeouts. The candidate had four stalemates, three marginal defeats and three early endings. The standard AI had 23 stalemates and one early ending. In the 20 pairs where both arms reached turn 250, the candidate scored higher in 18 and lower in two.

## What the non-wins had in common

The candidate held Raphia at the deadline in eight wins and in none of the seven non-wins that reached turn 250. Six wins came without Raphia. In those games Alexandria was the only marked city held and nine wonders made up the other points. The seven non-wins that reached the deadline also held Alexandria as their only marked city, but finished with one to six wonders. The other three games ended on turns 90, 169 and 217. The best result was 11 points on seed 52108 from Alexandria, Raphia and nine wonders.

[Verified winning replay on seed 52104](prince-orders/ptolemy-judged-52104.orders) · [Practice across all seven civilizations](prince.md)

## Paired results

| Seed | Standard AI | Frozen candidate |
| ---: | --- | --- |
| 52101 | 4 · stalemate | 5 · stalemate |
| 52102 | 4 · stalemate | Ended on turn 169 |
| 52103 | 4 · stalemate | 2 · marginal defeat |
| 52104 | 4 · stalemate | 10 · marginal victory |
| 52105 | 4 · stalemate | 10 · marginal victory |
| 52106 | 4 · stalemate | 6 · stalemate |
| 52107 | 4 · stalemate | 10 · marginal victory |
| 52108 | 4 · stalemate | 11 · marginal victory |
| 52109 | 4 · stalemate | 10 · marginal victory |
| 52110 | 4 · stalemate | 10 · marginal victory |
| 52111 | 4 · stalemate | 7 · stalemate |
| 52112 | 4 · stalemate | 10 · marginal victory |
| 52113 | Ended on turn 243 | 2 · marginal defeat |
| 52114 | 4 · stalemate | Ended on turn 90 |
| 52115 | 4 · stalemate | 2 · marginal defeat |
| 52116 | 4 · stalemate | 10 · marginal victory |
| 52117 | 4 · stalemate | 10 · marginal victory |
| 52118 | 4 · stalemate | 10 · marginal victory |
| 52119 | 4 · stalemate | 6 · stalemate |
| 52120 | 4 · stalemate | 10 · marginal victory |
| 52121 | 4 · stalemate | 10 · marginal victory |
| 52122 | 4 · stalemate | 10 · marginal victory |
| 52123 | 4 · stalemate | Ended on turn 217 |
| 52124 | 4 · stalemate | 10 · marginal victory |

## Reproduce the comparison

Use the scenario installation described in [the practice report](prince.md), an available release `seat` binary at the pinned engine revision, and the player code from the frozen candidate checkout. Set `SEAT` to that binary's path and `CIVTOT_HOME` to the scenario installation.

```sh
JOBS=4 RISE_OF_ROME_CIV=4 python3 tools/player/judge.py tweaks.rise_of_rome 52101-52124 --difficulty 2 --barbarians 2
JOBS=4 python3 tools/player/standard.py 'Scenario/ROME/ROME.SCN' 4 52101-52124 --difficulty 2 --barbarians 2
```
