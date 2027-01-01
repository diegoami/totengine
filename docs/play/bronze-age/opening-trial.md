# Egyptian opening trial

Seed **1**, engine `983c90f7`, native **Deity (5)** and **Raging Hordes (3)**,
with the scenario’s ToTPP rules and `original-units-1` in the six other seats.
I used the stock human seat with its read-only adviser. I chose each move and
turn end. The prompt handled questions normally. The trial stopped at the
start of turn 14. The [orders](egypt-seed1-turn14.orders) replay to position
`e69cdf96df096df5`.

| Objective | Hand result | All-standard-AI seed 1 |
| --- | --- | --- |
| Gaza | A Chariot II arrived and fortified on turn 1. The Sea Peoples defeated both defenders and captured the city on turn 2. | Fell on turn 2. |
| Askelon | An Early Chariot ran out of movement one tile short on turn 1 and died on the approach. The city still had one defender and fell on turn 2. | Fell on turn 2. |
| Byblos | I retained the start garrison and fortified a newly produced Spearman. Attacks emptied the city by turn 7. Two relief chariots stopped on the approach and the Sea Peoples captured the city on turn 8. | Fell on turn 9. |
| Canopus | I kept the opening force in the city and ordered the five unfortified land defenders to fortify. After the later wave, eight of the original nine land defenders were still there on turn 14. | Fell on turn 13. |

Byblos had a 37-gold Spearmen quote on turn 6. My buy attempt used the
city name where the prompt takes a city index, so it issued no order. By
turn 7 a buy by index was refused during disorder. An entertainer cleared
the disorder shown by the city view, but the buy was still refused that turn.
I restored the food-producing worker assignment. This leaves an early buy
untested and shows why waiting for an empty garrison can be too late.

Egypt had **9 points** on turn 14 versus **12** in the all-standard-AI game
on seed 1, which had already retaken Gaza and Askelon. Keeping the Canopus
garrison is feasible through this opening. Two defenders were insufficient at
Gaza, and the attempted same-turn relief did not reach Askelon. The hand
seat made the rest of Egypt’s decisions too, so this is a position-level
check. Measuring the effect of an individual correction on the standard AI
requires the correction interface.
