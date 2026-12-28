# Hannibal: how Carthage wins

This plan was made and tried against the **first of the scenario's five parts** only ([what that means](judged.md)).

Won by hand on the first try, 46 of 46 points, without going back ([diary](diary.md)). In the bench Carthage lost all 24 games, and the scenario
guide has no victory in 72. `tools/player/hannibal.py` is this plan as a program, with archers from the first day ([how it is judged](judged.md)).

1. **Turn 1:** take Cirta, Saguntum and Ruscino with the soldiers who stand there. That makes 15.
2. **Sell** sewers, presses, libraries, forums, basilicas and what else costs keep, one a town and day: about 5,000 gold in three days, and the
   upkeep falls by more than half. Later the walls of towns behind the front.
3. **Every town with barracks makes archers**, bought in steps. They ignore walls.
4. **Sicily first**, from Clupea, one day's sail: Lilybaeum, Heraclea, Camarina, Syracuse, Catana, Messana. 21 points by turn 17.
5. **Three ships stay at Messana** and carry everybody over the strait, 24 men a day.
6. **Guards:** eight garrison soldiers with an army, three in every town taken. At night the army sleeps in a town.
7. **Wait until there are more attackers than defenders, then storm in one day.** A few a day only feed the enemy.
8. Up the coast: the toe, the heel, Campania, Etruria, the Po valley. **Go round Rome.** 40 points by turn 112, 42 by turn 123.
9. The Roman towns without points in the north feed the archers that come at night. Take them, then it is quiet.
10. **Rome last**, with everybody on one day: 93 riders, 60 lost. Then Teanum on its hill. Then only hold what is taken.

## What carries it

The program, whole and with one part left out, on seeds 3201 to 3212, twelve games each (commit `bfaf0e1`). The whole plan reaches the ceiling, so the
table shows how fast (lines per game: `parts-3201.jsonl`). Marginal victory needs 40 points. A game was stopped on turn 100 if it had 40, else as soon as it had them, so these are no
final results, except in the row without ships, where all twelve were played to the end.

| Left out | Points, turn 40 | turn 70 | turn 100 | First day with 40 points: median (range) |
| --- | ---: | ---: | ---: | --- |
| nothing | 40.0 | 46.0 | 46.0 | 41 (36 to 42) |
| the ships | 17.5 | 18.4 | 19.7 | never: 10 marginal and 2 decisive defeats |
| the sales | 24.0 | 26.4 | 32.5 | 128.5 (80 to 199) |
| archers (cavalry is bought instead) | 41.2 | 45.7 | 45.8 | 38 (35 to 47) |
| waves (from Ruscino everybody sets out alone) | 40.8 | 45.9 | 45.9 | 38.5 (35 to 43) |
| garrison soldiers bought for Italy | 39.3 | 45.9 | 45.9 | 41.5 (33 to 47) |

- **The ships carry the plan.** Without the way over the sea to Sicily and Italy it is lost.
- **The money of the first days makes it quick.** Without the sales every game still got to 40 points, but about 90 turns later at the median.
- **Archers, waves and bought guards make no difference that twelve games can show.** Rules 3 and 6 above are how it was won, not why. Cavalry does
  as well as archers. Guards were left out only as purchases: soldiers who are there still stand guard.
