# Roman Civil Wars judgement

Each side scores its own cities and wonders at the end of turn 164. A score of 24 or more is a win. All games use Prince (2), the author's Villages Only barbarians (0), and `original-units-1` for the other six sides. The scenario's native difficulty is Deity (5).

A candidate must first win at least five of the eight practice games on seeds 1–8. Publish the exact candidate and engine revisions before using any judgement seed. The candidate must win at least 12 of its 24 games and more than the standard AI in the same human seat on the same seeds. If the standard AI itself qualifies in practice, it passes with 12 wins. A crash or timeout counts as a non-win. Each side gets one judgement.

| Side | Reserved seeds |
| --- | --- |
| Roman Senate | 56101–56124 |
| Parthians | 56501–56524 |
| Egyptians | 56401–56424 |

## Practice

The engine is `bb95bc463f8bcf46274a6fdf52c8a118b5de4271`. The control is `standard.py` in the same human seat. The candidates limit the standard AI to the seat's view.

| Side | Standard AI | Candidate | Status |
| --- | --- | --- | --- |
| Roman Senate | 0/8, 13–15 points | Named land targets 0/8, 14–16 points | Spy trial underway |

The Senate's `Targets` trial could not assemble its army at Cyrene. It called troops from as far away as Tarsus and finished at 15, 15, 15, 15, 16, 14, 15 and 14 points in seed order. The Catapult pilot on seed 1 reached 16 points. `take_objectives` took Melitene with the extra siege weapons, but still left all four Nile objectives in Egyptian hands on turn 164.
