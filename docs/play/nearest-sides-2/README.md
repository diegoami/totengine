# Five Prince sides without partners

These trials use `original-units-1`, with government changes enabled and
its usual sight. Practice games use seeds 1–8. The [judgement plan](judgement-plan.md)
sets aside fresh seeds and gives the victory criteria.

## Byzantines

The scenario file sets Deity (5) and Raging Hordes (3). The trials used
Prince (2) and Raging Hordes. All sixteen games reached turn 125.

| Practice arm | Wins | Byzantine points by seed |
| --- | ---: | --- |
| [Plain standard AI](byzantines-plain.jsonl) | 1/8 | 19, 19, 19, 20, 20, 20, 19, 22 |
| [`guard_objectives`](byzantines-guards.jsonl) | 5/8 | 22, 18, 21, 19, 22, 18, 21, 22 |

Guards reached the practice gate by themselves. This is the candidate for
seeds 59601–59624.

The candidate was frozen at `2fa588f9`. Its packaged practice games matched
all eight trial boards and orders. All 72 fresh games reached turn 125.

| Judgement arm | Wins | Mean Byzantine points | Range |
| --- | ---: | ---: | ---: |
| [Objective guards](byzantines-judged.jsonl) | 8/24 | 20.38 | 19–24 |
| [Plain standard AI](byzantines-judged-plain.jsonl) | 6/24 | 19.50 | 17–22 |
| [Idle seat](byzantines-judged-idle.jsonl) | 0/24 | 18.00 | 18 |

Guards gained 0.88 points per game on the same seeds. They improved 14 games,
tied five and scored lower in five. Ten games ended one point short. All
eight wins were marginal. The candidate fell short of the 12-win gate.
The [order record for seed 59614](orders/byzantines-59614.orders) finishes at 24 points.

## Revolutionaries

The scenario file sets King (3) and Restless Tribes (2). The trials used
Prince (2) and Restless Tribes. A dash indicates a game that ended before
turn 400 and had no deadline score.

| Practice arm | Wins | Hidden Foundation points by seed |
| --- | ---: | --- |
| [Plain standard AI](revolutionaries-plain.jsonl) | 3/8 | —, 13, 4, —, —, —, —, 15 |
| [`guard_objectives`](revolutionaries-guards.jsonl) | 7/8 | —, 15, 6, 13, 18, 3, 5, 9 |

Five plain games ended early, at turns 399, 392, 392, 396 and 321. With
guards, only seed 1 ended early, on turn 374. Guards reached the practice
gate by themselves and are the candidate for seeds 59701–59724.

The candidate was frozen at `9ca8230e`. Packaged practice on seeds 1, 4 and
7 matched the trial orders, including the early ending on seed 1 and both
deadline boards.

| Judgement arm | Wins | Games at turn 400 | Foundation points at turn 400 |
| --- | ---: | ---: | ---: |
| [Objective guards](revolutionaries-judged.jsonl) | 16/24 | 16 | 4–18 |
| [Plain standard AI](revolutionaries-judged-plain.jsonl) | 15/24 | 16 | 4–21 |
| [Idle seat](revolutionaries-judged-idle.jsonl) | 18/24 | 18 | 3–19 |

The idle seat won 18 times on these fresh seeds. Its records contain only
end turns and required replies. The guards won five seeds that the plain
AI lost, and lost four that the plain AI won. Both active arms ended early
in eight games. The idle comparison disqualifies this candidate.

[Guarded seed 59705](orders/revolutionaries-59705.orders) reached turn 400
with the Foundation at 7 points. [Idle seed 59707](orders/revolutionaries-idle-59707.orders)
reached the deadline with the Foundation at 12.
