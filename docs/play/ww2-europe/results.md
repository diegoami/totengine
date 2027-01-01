# World War II, Europe

## Prince

Practice used seeds 1–8, Prince (2), Restless Tribes (2) as set by the author, and `original-units-1` on all other sides. The engine revision was `bb95bc463f8bcf46274a6fdf52c8a118b5de4271`. The `standard.py` control used the AI's default whole-board vision. The corrected runs limited the lead AI to the player's view, so their results include the effect of that visibility change. At the turn-46 deadline, 16 or fewer Axis points win for the Russians and Allies, and 32 or more win for the Axis.

| Side | Standard AI | Program | Status |
| --- | --- | --- | --- |
| Russians | 0/8, Axis 23–30 (mean 26.1) | `guard_objectives` 0/8, Axis 20–30 (24.8). Adding `take_objectives` 0/8, Axis 20–30 (26.9). | Given up. Best game was four points short. |
| Allies | 0/8, Axis 17–20 (mean 18.0) | `spend_gold` 0/8, Axis 18–22 (19.8). Escorted landing 0/8, Axis 17–19 (18.4). | Given up. Best game was one point short. |
| Axis | 0/8, Axis 16–20 (mean 17.9) | `finish_wonders` 0/8, Axis 14–20 (17.3). Tobruk offensive 0/8, Axis 10–18 (15.5). | Given up. Best game was 12 points short. |

The Russian garrison trial kept more points away from the Axis. Adding one army with `take_objectives` (one army, 12 days of reach, four nights, up to 14 men, with the Axis as a target during cease-fire) gave up that gain. In the watched control games, Minsk and Odessa each fell to the Axis in three of four. Warsaw, Konigsberg, Krakow and Bucharest remained Axis-held at the deadline in all four. The Russian table keeps the garrison correction. There were no Russian win records, and judgement seeds 55101–55124 were left untouched.

Allied transports reached Amsterdam and Oslo in practice. Three defenders held Oslo against one expedition. The Axis retook Amsterdam after the Allies captured it on turn 13 of seed 2. Paris remained out of reach. The landing trial is in commit `3b26d5ac`. The Allied table uses the standard AI alone because both corrections increased the average Axis score. There were no Allied win records, and judgement seeds 55601–55624 were left untouched.

In the Axis opening check, `finish_wonders` completed one wonder in Munich by turn 9. The Tobruk offensive reached Alexandria by turn 3, but in seed 3 the armor faced three or four defenders at poor odds. The offensive trial is in commit `b8bf3793`. The Axis table uses the standard AI alone because both corrections reduced its average score. There were no Axis win records, and judgement seeds 55301–55324 were left untouched.

## Warlord practice

The Warlord (1) runs reuse seeds 1–8, the same engine revision, Restless Tribes (2) and `original-units-1` opponents. All scores are Axis points at the turn-46 deadline. The standard controls use default whole-board vision. The retested corrections use seat-only vision, as their Prince trials did.

| Side | Standard AI on Prince | Standard AI on Warlord | Correction retested on Warlord |
| --- | --- | --- | --- |
| Russians | 0/8, Axis 23–30 | 0/8, Axis 19–23 (mean 20.8) | Garrisons 0/8, Axis 19–23 (20.5) |
| Allies | 0/8, Axis 17–20 | 1/8, Axis 16–19 (17.3) | Escorted landing 2/8, Axis 14–19 (17.0) |
| Axis | 0/8, Axis 16–20 | 0/8, Axis 22–30 (25.5) | `finish_wonders` 0/8, Axis 21–27 (22.6) |

The standard AI won as the Allies on seed 3 with the Axis on 16. The escorted landing from commit `3b26d5ac` won on seeds 6 and 7 with the Axis on 14 and 16. All three replays matched their recorded end boards. [Standard seed 3](warlord-orders/allies-standard-seed3.orders) · [Escorted seed 6](warlord-orders/allies-escorted-seed6.orders) · [Escorted seed 7](warlord-orders/allies-escorted-seed7.orders)

Every configuration fell short of five wins in eight. The reserved judgement seeds remain unused.
