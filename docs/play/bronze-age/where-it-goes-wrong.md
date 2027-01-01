# Where Egyptian play goes wrong in Bronze Age

**Setup.** Ancient Empires 1200 BC, Egyptians (civilization 5), engine
`983c90f7`, seeds 1–8, `original-units-1` in every seat. Native Deity (5) and
Raging Hordes (3), with the scenario’s ToTPP rules. Egypt starts with 13 of 52
points. The turn-150 thresholds are 30 for a marginal victory and 45 for a
decisive victory.

Egypt finished all eight games with a marginal defeat. Scores by seed were
**20, 13, 16, 18, 14, 19, 18 and 19** (mean **17.1**, or **12.9 short**).
Even the best board in any game reached only 23, on turn 59 of seed 2,
which then fell back to 13. Egypt averaged 16.6 by turn 61 and gained
only another half point by the deadline.

## Where the points went

| Objectives | What happened | Turn-150 cost |
| --- | --- | --- |
| Gaza, Askelon and Canopus | The Sea Peoples took Gaza and Askelon on turn 2 in all eight games, each with one land unit on the previous board. Canopus fell on turn 13 every time, with one land unit in five games and two in three. | **0 direct points.** Egypt regained all three in all eight games. Their loss cost time and an early foothold. |
| Byblos, Kadesh, Sidon and Tyre | Egypt held each at some point in every game except Sidon, which it held in seven. They suffered 43 losses in total, each with zero to two land units on the previous board. | Egypt finished with them in 5, 7, 5 and 6 games respectively. Keeping all four would add **0–4 points per seed**, **1.1 on average**, before any downstream effects. |
| Hamath, Aleppo and the next northern objectives | Hamath and Aleppo ended Egyptian in only two games and one game respectively. Egypt sometimes reached Carchemish and Melitene and never kept either. It never attacked or held Wassugani, Ashur, Hattusas, Nineveh, Calah or Babylon. | The six untouched objectives are worth **six points total**. They are 14–22 tiles away by straight-line distance from the nearest opening Egyptian city, which does not establish a land route or a legal attack. |

On turn 150, **124 of 146** Egyptian soldiers on average had stood on the
same tile for at least ten turns. Some were necessary defenders. The average
treasury was **1,892 gold** in the second half and **2,063** at the deadline.
The score stalled despite both reserves.

## Three corrections to test

1. **`guard_objectives`**. Fortify and reinforce Gaza and Askelon from the
   opening and Canopus before turn 13. Use visible attack strength and leave
   the reinforcement source adequately held. The first target is **up to
   three opening points retained**, with **zero direct final points** in this
   baseline. A gain at the deadline would have to come from time or troops
   freed for the next front.
2. **`use_idle`**. Move surplus units toward a reachable objective held by an
   enemy at war, keeping the local garrison. Test the nearer Hamath–Aleppo
   corridor before the more distant sites. Capturing and holding three to
   five additional one-point objectives would yield **+3 to +5 points**.
   That is a trial target, based on the objectives the AI rarely reached or
   retained. The traces establish no legal route or reliable capture rate.
3. **`hold_conquered`**. Leave defenders in recent captures, starting with
   the four contested frontier objectives. The recoverable frontier points
   are **+0 to +4**, averaging **+1.1** on these boards. Test reinforcement
   first. Test reserve-limited purchases separately where defenders cannot
   arrive in time, so spending and garrison orders have distinct comparisons.

These effects can overlap. Preventing the opening losses and keeping the
four frontier objectives cannot close the observed **10–17 point** deficit
on their own. The main test is whether Egypt can turn its reserves into
additional objectives and hold them to the deadline.
