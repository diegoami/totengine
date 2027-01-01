# Bronze Age across all seven civilizations

The eight all-standard-AI games on seeds 1–8 used engine `983c90f7`, the
scenario’s ToTPP rules, native Deity (5) and Raging Hordes (3). I read all
seven seats from the same games. Victory requires 30 points at turn 150.

| Civilization | Opening points | Final range | Final mean | Best board | W–D–L |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sea Peoples (1) | 1 | 0–13 | 6.1 | 17 | 0–0–8 |
| Babylonians (2) | 7 | 0–18 | 6.5 | 19 | 0–0–8 |
| Hittites (3) | 9 | 0–1 | 0.1 | 9 | 0–0–8 |
| Assyrians (4) | 6 | 0–28 | 11.9 | 28 | 0–2–6 |
| Egyptians (5) | 13 | 13–20 | 17.1 | 23 | 0–0–8 |
| Greeks (6) | 4 | 4–9 | 6.5 | 9 | 0–0–8 |
| Minor Powers (7) | 7 | 1–4 | 2.5 | 7 | 0–0–8 |

Assyria came closest with 28 points at the deadline in seed 2 and also drew
with 21 in seed 7. It scored zero in two games. Egypt was the steadier side,
finishing with at least its opening 13 points every time. The Sea Peoples
captured and then lost Gaza, Askelon and Canopus in every game. The Hittites
lost Aleppo on turn 5 in all eight games. The Greeks always regained Pylos
by the deadline. The Minor Powers lost Sidon on turn 3 in every game and
never finished with it.

## Short hand trials

I used seed 1 for every seat, with the same build and native settings and the
standard AI in the other six seats. I used the stock prompt and its read-only
adviser, selected the orders and turn ends and let the prompt answer questions
normally. The scores below are from the start of the stopping turn. These
trials show whether the opening moves could be carried out and what then
happened in the hand seat.

| Seat | Attempt and result | Stop | Record |
| --- | --- | --- | --- |
| Sea Peoples | Defeated the two city guards with the first veteran attackers, occupied Gaza and Askelon with fresh units, then left three fortified defenders in each. Held both at the stop. | T3, 3 points | [Orders](civ1-seed1-turn3.orders) |
| Babylonians | Sent a spare Chariot II from Mari to a nearby defended tile and fortified it there. Mari retained six land defenders. The trial ended before a major attack on Mari. | T2, 7 points | [Orders](civ2-seed1-turn2.orders) |
| Hittites | Two approaches to Aleppo were blocked by zones of control. A Chariot II reached the city from the east and fortified. I bought Spearmen for 37 gold on turn 3. They arrived after the first wave killed all three defenders and died in the next wave. Aleppo fell on turn 5. | T5, 7 points | [Orders](civ3-seed1-turn5.orders) |
| Assyrians | Moved a Chariot II into Wassugani and fortified it while its source kept a Spearman. The city had five land defenders at the stop, before the baseline’s turn-28 capture on this seed. | T2, 6 points | [Orders](civ4-seed1-turn2.orders) |
| Greeks | Redirected two chariots toward Pylos and bought its infantry for 37 gold. Both chariots stopped short and the Sea Peoples took the city before the purchased defender arrived. | T2, 2 points | [Orders](civ6-seed1-turn2.orders) |
| Minor Powers | Reinforced Sidon from Tyre and switched production to Spearmen. The two land defenders were gone by turn 3. Sidon remained ours and had a new Spearman at the stop. | T4, 7 points | [Orders](civ7-seed1-turn4.orders) |

The Sidon result and Egypt’s [Canopus trial](opening-trial.md) show that
holding some early objectives longer is feasible in hand play. Aleppo and
Pylos show that arrival before the attack matters as much as the order to
reinforce or buy. These trials do not establish a deadline gain for any
correction.
