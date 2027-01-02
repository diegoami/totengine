# Prince judgement for five sides without partners

The engine is the PR #1056 merge, `23ffe10f`. Every game uses Prince (2),
the scenario’s own barbarians and `original-units-1` in every opponent seat.
The standard AI’s government changes are enabled and `SEES` is `None`.
Custom orders use the information the seat receives.

Practice uses seeds 1–8. Start with the plain AI, `guard_objectives` alone,
`sortie` alone, and `guard_objectives`, `muster` and `sortie` together, in that
order. Judge the first candidate that wins at least five practice games.
Otherwise follow one loss order by order, make one change for the first cause,
and play the eight seeds again. Stop after the three opening trials and three
investigated fixes if no candidate reaches three wins, or after three hours.

| Side | Seat | Scenario | Judgement seeds | Winning score |
| --- | ---: | --- | --- | --- |
| Byzantines | 6 | `Scenario/JIHAD/jihad.SCN` | 59601–59624 | At least 21 Byzantine points on turn 125 |
| Revolutionaries | 6 | `Scenario/HIDDEN/HIDDEN.SCN` | 59701–59724 | Survive to the deadline with the Hidden Foundation (1) at 20 points or fewer |
| West Romans | 1 | `FallRome/SCN/ROMFALL_VAN.scn` | 59101–59124 | Vandals (4) at 11 points or fewer on turn 111 |
| Japanese | 2 | `Scenario/EASTWIND/EASTWIND.SCN` | 58201–58224 | At least 28 Japanese points on turn 46 |
| British | 6 | `Scenario/INDEPEND/independ.scn` | 54601–54624 | At least 24 British points on turn 78 |

Commit and push the exact candidate before opening a judgement seed. Play
one game per seed in each of three arms from that frozen revision. The arms
are the candidate, the plain AI, and a seat that only ends its turns. An
early ending, elimination, crash or hang counts as a loss. A candidate
passes with at least 12 wins, strictly more wins than the plain AI, and
strictly fewer than three idle wins per four candidate wins.

## Frozen Byzantine candidate

The candidate is `tweaks.jihad_byzantines`, with `guard_objectives` alone at
its defaults. The game file sets Deity (5) and Raging Hordes (3). All three
arms use Prince (2) and Raging Hordes. The candidate must reach 21 points
on turn 125 in at least 12 of seeds 59601–59624, win more games than the
plain AI and win more than four thirds as often as the idle seat.

## Frozen Revolutionary candidate

The candidate is `tweaks.hidden_revolutionaries`, with `guard_objectives`
alone at its defaults. The game file sets King (3) and Restless Tribes (2).
Play all three arms on Prince (2) with Restless Tribes. A win requires
reaching turn 400 with the Hidden Foundation at no more than 20 points.
The candidate must win at least 12 of seeds 59701–59724 and satisfy both
control comparisons above.

## Frozen West Roman candidate

The candidate is `tweaks.fall_rome_west_romans`. It seeks peace with the
Francs, Visigoths and Huns, saves gold and sells surplus buildings to buy
Vandal-held objectives, guards new conquests, refuses poor attacks and
keeps four defenders in Carthago from turn 50.

The game file sets Deity (5) and Raging Hordes (3). Play all three arms on
Prince (2) with Raging Hordes. A win requires turn 111 with the Vandals at
11 points or fewer. The candidate must win at least 12 of seeds 59101–59124
and satisfy both control comparisons above.

## Frozen Japanese candidate

The candidate is `tweaks.east_wind_prince`, with guards, muster and sortie.
It uses loaded Marine transports for island objectives. From turn 3, if
Japan still lacks Robotics, a remaining Diplomat can attempt another
technology mission in an American town. The engine is `23ffe10f`, as used
for practice, and the Python program is frozen with these criteria.

Play all three arms on Prince (2) with Villages Only (0), the original
barbarian setting. A win requires at least 28 Japanese points on turn 46.
The candidate must win at least 12 of seeds 58201–58224 and satisfy both
control comparisons above.
