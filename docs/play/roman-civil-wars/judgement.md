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
| Roman Senate | 0/8, 13–15 points | Ranked purchases 0/8, 15–18 points | Given up after two eight-game trials |
| Parthians | 0/8, 7–10 points | Corridor purchases 0/8, 2–13 points | Given up after two eight-game trials |
| Egyptians | 0/8, 9–10 points | Land and sea purchases 0/8, 2–14 points | Given up after two eight-game trials |

The Senate's `Targets` trial at `d7ac87f1` called troops from as far away as Tarsus and could not assemble its army at Cyrene. It won 0/8, with 15, 15, 15, 15, 16, 14, 15 and 14 points in seed order. A Catapult pilot with `take_objectives` reached 16 on seed 1 and finished with all four Nile objectives still in Egyptian hands.

A pilot with `buy_towns` played in the morning and finished at 16, 18 and 15 points on seeds 1–3. The eight-game version ranked all eligible towns together from turn 95 and finished at 17, 18, 15, 17, 16, 18, 17 and 16. The gain averaged 2.5 points over the standard AI. The purchases brought in single-point towns, while the Nile objectives stayed Egyptian in all eight games. The Senate stopped six points short at best. The judgement seeds remain unused.

The Parthian `Targets` trial put Artaxata first, with a reach of 12 and one defender left in each town. It finished at 9, 4, 8, 6, 7, 6, 4 and 7 points. Artaxata stayed outside Parthian hands throughout. Edessa fell at least once in every game, first falling between turns 5 and 78. Babylon fell in three games. The mean score fell by two points from the standard AI.

Buying along the corridor into Syria scored 7, 2, 13, 13, 10, 9, 9 and 8. The gain averaged half a point. Both Syrian objectives fell in the two 13-point games, but the campaign still lacked Artaxata and all nine Nile points. The judgement seeds remain unused.

The Egyptian muster trial used the fix library from `ded1c5c7` on the same release engine. It finished at 4, 13, 5, 9, 6, 6, 12 and 12 points. It took Petra in all eight games by turn 55 and reached Jerusalem in seven. Alexandria fell in four games and Memphis in three. The purchase plan's opening check on seed 1 acquired Rhodus by turn 12 using a spy aboard a transport from Alexandria.

Egypt's purchase plan finished at 14, 2, 12, 11, 7, 7, 14 and 10 points. It acquired Rhodus in six games, on turns 12–21 in five of them. Alexandria fell in four games and Memphis in three. The mean was 9.63 against the standard AI's 9.50. The best finish was ten points short of victory, and the judgement seeds remain unused.

## Warlord check

On Senate practice seed 1, Warlord (1) gave the standard AI 15 points and the spy plan 16, against 14 and 17 on Prince with the same engine. All four games were stalemates. The Prince practice and judgement rules still apply.
