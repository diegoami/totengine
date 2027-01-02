# Vandal Prince judgment

The frozen build was `91e813ad34c0a6fd15c5bcdebe711f5415456424`. The same
24 seeds, 57401–57424, were used for the African column with muster, the
plain standard AI and the idle seat. The scenario ran on Prince (2) with
its native Raging Hordes (3). Every opponent used `original-units-1`. The
[candidate and criterion](judgement-plan.md#frozen-vandal-candidate) were
committed and pushed before those seeds were played.

The candidate won **8 of 24**, below the required 12. All 72 games reached
turn 111.

| Arm | Wins | Mean points | Range |
| --- | ---: | ---: | ---: |
| [African column with muster](vandals-judged.jsonl) | 8/24 | 12.29 | 8–16 |
| [Plain standard AI](vandals-judged-plain.jsonl) | 1/24 | 8.33 | 6–14 |
| [Idle seat](vandals-judged-idle.jsonl) | 0/24 | 4.88 | 2–6 |

The candidate scored higher than the plain AI on 21 seeds, tied on one,
and scored lower on two. The mean paired gain was 3.96 points. It scored
higher than the idle seat on all 24 seeds. Ten candidate games finished
one or two points short of victory.

The Cloud reconnect interrupted the original plain-control batch before it
wrote its results file. The first five results were recovered from the
console. The remaining 19 seeds were run again as needed to fill the missing
results, using the same frozen build. The candidate results came from a
single run, and the idle control completed on its first run.

## Three replays

- Seed 57403 took Carthago by turn 38 and the scoring Leptis Magna by turn 88. It lost Leptis Magna late, but retook Arelate by turn 108 to finish at 16. [Order record](orders/vandals-57403.orders)
- Seed 57413 recovered Tarraco, took Carthago by turn 70, and still held every starting objective at the deadline. It finished at 13 without the scoring Leptis Magna. [Order record](orders/vandals-57413.orders)
- Seed 57421 took the scoring Leptis Magna by turn 25 and lost it by turn 86. It never held Carthago and finished at 8. [Order record](orders/vandals-57421.orders)

All three replays matched their recorded final boards. Late changes of ownership moved individual games across the 14-point threshold.
