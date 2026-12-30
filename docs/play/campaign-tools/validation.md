# What the advisor would have seen

The three [Alexander hand records](../alexander-hand/README.md) were replayed on stock engine 7c03ec61, seat 1, all other seats original-units-1. The native settings were Deity (5) and Restless Tribes (2). Only 20003 overrode difficulty to Chieftain (0). The first two were originally recorded on 51f43cd9. Historical classifications stand.

| Seed | Playable turns sampled | Peak points | Turns with exposed transports / multi-unit groups | Outcome |
| --- | ---: | ---: | ---: | --- |
| 20001 | 149 | 17 | 59 / 51 | T150 decisive defeat, board `28a48af500a75810` matched |
| 20002 | 138 | 14 | 39 / 42 | T138 defeat reproduced, no board in record |
| 20003 | 149 | 21 | 23 / 125 | T150 stalemate, 18/29, board `40dd1bdae7249eec` matched |

Count a turn once per category if the sampled `exposed` list contains a transport or a group of more than one. This proximity screen includes peaceful units. It is intentionally broad. In 20001 Tyre first appears held on T44 and lost on T63. In 20002 it never appears held. None of the three runs detected repeated stationary diplomat orders at the sampled times. Rejected orders, intervening moves and time spent waiting on purpose are missing from that measure. A low-value acquisition cannot be judged from final treasury alone. Check `missions CITY` after a manual quote before spending.

## The Chieftain game

* T26 recorded a raze at Ancyra. The observed supply of points fell from 30 to 29. The goal stayed 21. T65 reached 21 with no margin. Holding the objectives through T150 would suffice under the displayed thresholds.
* T66 showed four Catapults around Ecbatana and three defenders against an estimated need of four. T67 had one defender left. T69 was the first observation without the city, leaving 20 points.
* T110 showed Tyre with two guards against a quota of five and six nearby threats, including four Catapults. On T111–113 the nearby threat list was empty. T113 still flagged six last sightings from T110. T114 was the first observation of the loss, after the diary's T113 fighting. The tally fell to 17.
* T149 recovered Ecbatana, bringing the total to 18. The loss of three-point Tyre was still unresolved after 35 turns. The report can show the gap and the elapsed time. It cannot prove the affordability of a successful earlier recovery.

## Verification

Run the following on a compatible build. Set `SEAT` to the recorded executable if needed. Keep raw observations local. The replay driver sends only the recorded actions and answers. It samples the opening and refreshes the turn entry after movement, purchases, sales, production changes and incitement. The final playable view may precede the verdict.

```sh
python3 -m unittest discover -s tools -p test_player.py
python3 tools/player/advisor_replay.py docs/play/alexander-hand/hand-20003.orders > /tmp/assessment.json
python3 tools/player/campaign_trace.py docs/play/rome/program-seed20001.orders --replay
```

All 37 player tests passed. The synthetic checks include fog, score, loss reports, restored memory, repeated queries, random state, quote handling, observed identity changes and combat arithmetic. The historical Rome specialist replay (West Romans, Deity / Raging Hordes, seed 20001) matched board `ba49a48433a5ab76` on 7c03ec61. All 49 commands returned JSON on both native openings with state, squares, orders and rules unchanged. On this cloud machine 100 reports averaged 0.14 ms for Alexander (27 own units, 4,000 squares) and 2.41 ms for Rome (162, 3,516). Local save, turn end and load restored each opening. No general accuracy bound is established for special combat rules, routes or inferred enemy intent.

## Next games

**Alexander, ready-to-use prompt**

> Start a fresh advisor-assisted hand game of Alexander the Great as Macedonian Greeks, seat 1, with original-units-1 rivals. Use a previously unused seed recorded before play. First repeat Chieftain / Restless Tribes for comparison with 20003, recording the native Deity / Restless Tribes settings too. Follow the walkthrough workflow. Choose and issue every order individually. No macros, automated turns, reloads or scripted player. Start each turn with report and changes. Before a landing check exposed, fleet and landing. Before inciting, compare the manual price with the reserve for defence. Check objective value before razing. Once at 21, plan to hold through T150. Review threats, recent sightings, defence and reinforcements for Tyre and Ecbatana before ending each turn. If an objective falls, review recovery routes immediately. Keep the diary and orders, replay to verify, and label assistance explicitly. Then attempt native Deity separately. Wait for a proven hand win before scripting.

**Babylon, development first**

The [audit](babylon-postmortem.md) compares the frozen player and hand game. The idle 782403 replay also matched its board on 7c03ec61, Prince / Roving Bands, with 12 attack reports and four reported losses. The [development run](https://github.com/diegoami/totengine-lab/tree/23f6bd5/results/campaign-tools-dev) on reused 782403 took Nineveh on T271 but still ended at 4/7. Only three members were released at Nineveh and none was sampled at the next checkpoint. The variant samples once per turn, unlike the per-action audit.

Next instrument the approach to Nineveh, especially repeated losses around 119,41. Compare guarded staging, pauses on fresh loss reports and a detour on development seeds. Track departures, six-unit concentration, attrition and time remaining. Keep the variant unjudged until it can deliver a coordinated force. Then register the exact commits, staged Babylonian events, Prince / Roving Bands, original-units-1 rivals and at least 24 unused matched seeds in the lab **before** play. Compare the candidate, frozen specialist, idle and original AI. Keep historic builtin-2 separate at its original settings. Count only a deadline victory with at least five capitals at T352. Missing, broken, eliminated or incomplete games count as losses. Preserve every arm and require new seeds for any later series.
