# The Rise of Rome on Prince

Engine `ea8ce885`, Multiplayer Gold scenario in the Test of Time lab copy. The file sets Deity (5) and Restless Tribes (2). These experiments override the difficulty to Prince (2) and retain Restless Tribes. The scenario needs 9 points for marginal victory and 14 for decisive victory at turn 250. Completed wonders each count for one point. The Ptolemaic plan later won [14 of 24 fresh games](prince-judged.md).

## Standard AI in all seven computer seats

Eight whole games on practice seeds 1–8, with `original-units-1` throughout. Every game reached the deadline. The results for each side come from the same eight games.

| Civilization | Opening points | Final range | Final mean | Wins | Stalemates |
| --- | ---: | ---: | ---: | ---: | ---: |
| Romans | 3 | 3–4 | 3.13 | 0 | 1 |
| Carthaginians | 2 | 2 | 2.00 | 0 | 0 |
| Macedonian Greeks | 2 | 1–2 | 1.63 | 0 | 0 |
| Ptolemaic Greeks | 4 | 4–5 | 4.75 | 0 | 8 |
| Seleucid Greeks | 3 | 3–4 | 3.88 | 0 | 7 |
| Independent Greeks and Allies | 3 | 3 | 3.00 | 0 | 0 |
| Celts | 2 | 1–2 | 1.88 | 0 | 0 |

The Ptolemaic Greeks never took a foreign objective. They attacked Carthage once and ended with a mean of 4,939 gold and 20 idle land soldiers. Raphia fell four times after ending the previous round empty, and was regained in two of those games. Macedonia lost Pella four times. The all-computer games show where opportunities arose. The comparisons below give the standard AI and the candidate the same human-seat rules.

## Backtracking from the Ptolemaic opening

I saved the [standard AI's turn-12 orders](prince-orders/ptolemy-seed1-turn12.orders) on seed 1, replayed them and restored that same checkpoint for every branch. The standard AI led the Ptolemaic seat through turn 65 with the listed changes applied one branch at a time. Points at this check are the scenario's marked cities plus owned wonders. Every branch used the same six opponents.

| Change after the checkpoint | Points at turn 65 | Cities | Gold | What happened |
| --- | ---: | ---: | ---: | --- |
| Standard AI | 5 | 7 | 343 | Held Raphia and finished the Lighthouse. |
| `guard_objectives` | 5 | 7 | 442 | Held the same points with six fewer units. |
| `spend_gold` | 4 | 6 | 301 | Finished the Lighthouse and lost Raphia. |
| `use_idle` | 5 | 7 | 345 | Held the same objectives. |
| `escorted_ships` | 5 | 7 | 343 | The stopping position matched the control's city count, unit count and treasury. |
| `hold_conquered` | 4 | 6 | 276 | Lost Raphia in this continuation. |
| Wonder production | 5 | 6 | 244 | Finished Marco Polo's Embassy and lost Raphia. |
| Land targets and attacker production | 4 | 6 | 356 | Lost Raphia and ended with 16 units. |
| Wonder production and objective guards | 4 | 4 | 196 | Lost Raphia and finished the Lighthouse. |
| Combined plan | 5 | 7 | 291 | Held Raphia and finished the Lighthouse. |

The checkpoint covered the opening, so I continued the promising plans from turn 0 to see which gains survived to the deadline. The combined plan committed troops east and reached 7 points on seed 1. The simpler wonder-and-guard plan reached 10. It still lost Raphia, but finished with nine wonders and a marked city.

## Full Ptolemaic practice

| Plan | Seed 1 | Seed 2 |
| --- | ---: | ---: |
| Standard AI in the human seat | 4 | 4 |
| Wonders and objective guards | 10 | 4 |
| Wonders, land targets, and common fixes | 7 | 10 |
| Wonders and guards with an early wall rush at Raphia | 9 | — |
| Combined plan with the early wall rush | 6 | — |
| Save gold and buy towns with Diplomats | 5 | — |
| Wonders while seeking peace with everyone | Eliminated | — |
| Combined plan while seeking peace with Carthage | Eliminated | — |
| Starting walls at Raphia and Cyrene, local garrisons, and wonders | 10 | 10 |
| Same walls and garrisons, with proactive peace with Carthage | 10 | 10 |

The wonder-and-guard plan lost its remaining outlying cities by turn 80 on seed 2 and finished with Alexandria alone. The starting-walls and garrison plan held Raphia and finished with eight wonders on that seed. Seeking peace with Carthage on top of that plan produced the same deadline board on seed 2 and the same points with two fewer cities on seed 1. I kept the simpler plan for the [fresh-seed judgement](prince-judgement-plan.md). The [seed 1](prince-orders/ptolemy-seed1.orders) and [seed 2](prince-orders/ptolemy-seed2.orders) wins have replay records.

## All seven human seats

Each plan played seed 1 with the same six `original-units-1` opponents. The wonder-and-guard plan reserves production and protects objectives. The combined plan also directs land campaigns and calls the capture, disorder and support fixes. Bold scores are marginal victories.

| Civilization | Standard AI | Wonders and guards | Combined plan | Best practice score on seed 1 |
| --- | ---: | ---: | ---: | ---: |
| Romans | 3 | 8 | **9** | **9** · [replay](prince-orders/romans-seed1.orders) |
| Carthaginians | 2 | **9** | **9** | **9** · [replay](prince-orders/carthaginians-seed1.orders) |
| Macedonian Greeks | 2 | 4 | 7 | 8 |
| Ptolemaic Greeks | 4 | **10** | 7 | **10** · [replay](prince-orders/ptolemy-seed1.orders) |
| Seleucid Greeks | 4 | **10** | **10** | **10** · [replay](prince-orders/seleucids-seed1.orders) |
| Independent Greeks and Allies | 3 | 6 | 6 | 7 |
| Celts | 2 | 4 | 5 | 6 |

Rome added Milan to its starting objectives. Carthage reached 9 with two marked cities and seven wonders. The Seleucids reached 10 with Antioch, Seleucia and eight wonders in the combined game. A Trade research priority brought Macedonia to 8 and the Celts to 6 on this seed.

The standard AI in the human seat finished seeds 1–3 without a win for any civilization. Carthage's wonder-and-guard plan scored 9, 8 and 9, compared with 9, 2 and 7 for the combined plan. The Seleucids scored 10 on both seeds 1 and 2 with either plan. Both civilizations use the simpler plan.

| Civilization | Standard AI on seeds 1–3 | Selected player, seed 1 | Selected player, seed 2 |
| --- | --- | ---: | ---: |
| Romans | 3, 3, 3 | **9** | 7 |
| Carthaginians | 2, 2, 2 | **9** | 8 |
| Macedonian Greeks | 2, 2, 2 | 7 | 3 |
| Ptolemaic Greeks | 4, 4, 4 | **10** | **10** |
| Seleucid Greeks | 4, 4, 3 | **10** | **10** |
| Independent Greeks and Allies | 3, 3, 3 | 7 | **9** |
| Celts | 2, 1, 2 | 6 | 6 |

The Independent Greek combined plan reached 8 on seed 2, where relying on wonders and guards alone finished with 1. Prioritizing Trade research and wonder prerequisites brought it to 7 on seed 1 and 9 on seed 2. That win came from Syracuse and eight wonders. [Independent Greek replay](prince-orders/independent-greeks-seed2.orders)

The same research priority brought the Celts to 6 on both seeds, against 5 and 6 for the combined plan alone. For Macedonia, it scored 8 and 2, against 7 and 3. Macedonia keeps the original combined plan. Adding early starting walls to the Macedonian and Independent Greek wonder plans finished with 3 and 6 respectively on seed 1.

## Run the player

Use the release `seat` example and a lab installation with the same scenario under `Scenario/ROME/ROME.SCN`. Set `RISE_OF_ROME_CIV` to a seat number from 1 to 7. The default is the Ptolemaic Greeks (4). The tweaks read the visible seat, and the underlying standard AI keeps its native view in both arms of the comparisons.

```sh
cargo build --release -p totui --example seat
RISE_OF_ROME_CIV=2 python3 tools/player/judge.py tweaks.rise_of_rome 1-3 --difficulty 2 --barbarians 2
```

For reproducible results and replays, set `SEAT` to the release `seat` binary built at the engine revision above.

`WonderPoints` gives the standard AI a construction target, sends reachable Caravans and holds a reserve. On the land campaigns, `Targets` brings spare attackers together and regroups if an approach stalls. The city-care and common-fix libraries handle guards, newly acquired towns, support and disorder. Late wonder availability and the safety of the cities doing the building determine how many points those orders can earn.
