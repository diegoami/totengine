# The Rise of Rome as the Ptolemaic Greeks

Eight whole games on `983c90f7`, seeds 1–8, with `original-units-1` on every side. The Multiplayer Gold scenario ran at its native Deity difficulty (5) with Restless Tribes (2). All eight reached turn 250 and ended in stalemate with 4, 5, 5, 5, 4, 5, 5 and 6 points. Marginal victory takes 9 points and decisive victory takes 14. Ptolemy begins with 4 of the 19 points on the opening board.

## Where the points go

- **There is almost no offensive play.** The Seleucids start at war with Ptolemy in every game. The first peace comes on turns 20–60, and seven games pass without a Ptolemaic attack on an objective that began abroad. Only seed 8 attacks any, starting at Carthage on turn 196, at Seleucia on 198 and at Antioch on 199. Antioch falls on turn 249 for the only foreign objective point captured in the series.
- **Available troops and cash accumulate.** The mean army grows from 17 land soldiers to 79, with 36 stationary for ten turns or more at the deadline. The treasury grows from 300 to 4,967 on average, and averages 3,448 over the second half. Alexandria, Heliopolis and Memphis have the largest concentrations of stationary troops. The idle count includes garrisons, so the first reserves to move should be taken from cities with defenders to spare.
- **Raphia is the only starting objective lost.** It has zero land defenders at the end of the round before the Seleucids take it on turn 10 in seed 5. In seed 1 they take it on turns 22 and 33 with one defender on each preceding round. Ptolemy regains it on turn 24 and loses it again. It ends in Ptolemaic hands in six games. Alexandria and Memphis stay Ptolemaic throughout.

## Corrections to test

| Correction | Points at stake | Why try it |
| --- | ---: | --- |
| Spend gold on attackers or a quoted, affordable incitement. Send spare land troops east during the opening war. | **+3** | Antioch is worth 1 and Seleucia 2 at the start. They are 11 and 13 squares from the nearest starting city and average 4.0 and 3.6 land defenders. The baseline's first attacks there come after turn 190. Check the actual route, garrison and any incitement price from the seat. |
| Give spare troops escorted passage to Rhodes and Syracuse once there is a force that can land and hold. | **+2** | They are 12 and 10 squares away by map distance, average 2.7 and 3.5 land defenders, and receive no attacks in the series. Their owner starts allied to Ptolemy, so the landing requires a deliberate diplomatic decision. Map distance measures neither a legal route nor crossing time. |
| Keep a reserve at Raphia and leave a garrison in each capture. | **+1 retained at Raphia** | The early losses cost a point in two seeds. Keeping the city makes the eastern and amphibious objectives worth enough to reach 9 from the opening 4, if all are held at the deadline. |

Try `spend_gold`, `use_idle`, `escorted_ships`, `hold_conquered` and `guard_objectives` individually on the same practice seeds once the correction runner is available. The point estimates assume the opening objective values and successful holds.
