# Four Prince sides without partners

The standard AI (`original-units-1`) played the other sides, with each scenario's
native barbarians. The plain AI and the tweaked AI in the seat both use
`SEES = None`. The measurements here use the release examples built from
`ded1c5c7`. The [judgment plan](judgement-plan.md) reserves separate seeds.

| Side | Plain AI, seeds 1–8 | Best practice | Judgment |
| --- | --- | --- | --- |
| Federals | 0/8, 22–31 of 46 points | 0/8, up to 38 | Stopped after four trials |
| Japanese | In progress | Pending | Pending |
| Allies | Pending | Pending | Pending |
| Vandals | Pending | Pending | Pending |

## Federals

The [eight baseline games](federals-baseline.jsonl) all reached turn 84 and
ended in decisive defeat. The Federal point totals by seed were 28, 30, 22,
26, 31, 30, 27 and 31.

Seed 1, followed order by order. The trace ended on the same board as the baseline.

- Turn 10 opened at 34 points with 28 land fighters, 17 of them Field Artillery. Baltimore, Cincinnati, Philadelphia and Saint Louis each had two fighters. The Federal seat held Richmond and Louisville.
- At turn 20 Baltimore had four fighters and Philadelphia three. Across the map, 39 of 42 land fighters ended the turn on their starting squares. Richmond had fallen on turn 17, and the sole subsequent Federal land attack on it failed on turn 18.
- At turn 40 all 52 land fighters ended where they started. The largest stacks were four each at New York, Albany and Philadelphia. Field Artillery accounted for 49 units, with attack 2 and defense 4.
- The treasury opened turns 10, 20 and 40 with 354, 352 and 449 gold. It spent 195 on 12 rush purchases over the game. This seat started Kentucky at ceasefire and was at war by turn 10.
- Norfolk was worth a point and showed one defender on turn 10. Warships attacked repeatedly but could not occupy it. The first experiment redirects Field Artillery orders to Union Infantry (attack 5, defense 3), including queues already building the guns.

| Practice change | Wins | Final points by seed | What happened |
| --- | ---: | --- | --- |
| [Union Infantry in place of Field Artillery](federals-infantry.jsonl) | 0/8 | 34, 30, 19, 20, 25, 28, 28, 26 | The AI sent more units into combat. Losses in attacks with estimated odds below 10% rose from 20.63 to 51.38 per game. |
| [Gather attackers with `muster`](federals-muster.jsonl) | 0/8 | 32, 30, 27, 32, 29, 28, 33, 38 | Mean points rose from 28.13 to 31.13. The best seed still finished eight short. |
| [Guard objective towns](federals-guards.jsonl) | 0/8 | 35, 30, 31, 31, 24, 30, 31, 31 | Mean 30.38. The best seed still finished 11 short. |
| [Direct separate armies through Virginia and Kentucky, with guards](federals-fronts.jsonl) | 0/8 | 31, 31, 31, 31, 24, 30, 34, 32 | Mean 30.50. In seed 1 the western army occupied Louisville on turn 9. On turn 39 the eastern army declined to attack five defenders in Richmond with a Field Artillery at effectively zero odds. |

The seed-1 seat never offered a Diplomat or Spy in any city's production list
through turn 83. The tactical reruns therefore used the units the seat could
build. The fourth experiment used two `Targets` tweaks with `leave=2` and `force=2`.
The eastern route (`reach=14`) was Richmond, Petersburg, Gordonsville, Norfolk,
Raleigh, Wilmington, Columbia, Charleston and Savannah. The western route
(`reach=18`) was Louisville, Lexington, Paducah, Bowling Green, Nashville,
Memphis, Chattanooga, Corinth, Atlanta and Little Rock. It kept the third
experiment's objective guards.

Muster had the best mean and is retained in
[`civil_war_federals.py`](../../../tools/player/tweaks/civil_war_federals.py).
All four variants fell below 3 of 8. The 24 Federal judgment seeds are unused.
