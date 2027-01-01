# The Rise of Rome on Prince

Engine `ea8ce885`, Multiplayer Gold scenario in the Test of Time lab copy. The file sets Deity (5) and Restless Tribes (2). These experiments override the difficulty to Prince (2) and retain Restless Tribes. The scenario needs 9 points for marginal victory and 14 for decisive victory at turn 250. Completed wonders each count for one point.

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

I saved the standard AI's turn-12 position on seed 1, replayed it and restored that same checkpoint for every branch. The standard AI led the Ptolemaic seat through turn 65 with the listed changes applied one branch at a time. Points at this check are the scenario's marked cities plus owned wonders. Every branch used the same six opponents.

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

## Run the player

Use the release `seat` example and a lab installation with the same scenario under `Scenario/ROME/ROME.SCN`. Set `RISE_OF_ROME_CIV` to a seat number from 1 to 7. The default is the Ptolemaic Greeks (4). The tweaks read the visible seat, and the underlying standard AI keeps its native view in both arms of the comparisons.

```sh
cargo build --release -p totui --example seat
RISE_OF_ROME_CIV=2 python3 tools/player/judge.py tweaks.rise_of_rome 1-3 --difficulty 2 --barbarians 2
```

`WonderPoints` gives the standard AI a construction target, sends reachable Caravans and holds a reserve. On the land campaigns, `Targets` brings spare attackers together and regroups if an approach stalls. The city-care and common-fix libraries handle guards, newly acquired towns, support and disorder. Late wonder availability and the safety of the cities doing the building determine how many points those orders can earn.
