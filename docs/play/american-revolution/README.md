# The American Revolution on Prince

- **British.** The opening needs Charlestown's 3 points by turn 3 from the southern transport, then Philadelphia's 3 by turn 21 from New York. In the all-computer practice games the British never attacked Charlestown or Savannah, and held Wilmington in only one of eight at turn 78.
- **Americans.** In the all-computer games New York fell on the opening round every time, Boston fell six times between turns 26 and 58, and Philadelphia fell four times after turn 48. Each costs 3 points. The standard AI in the American seat held the British to 15 or fewer in six games.
- **French.** Land against British-held New York for 3 points around turn 19, or sail north for Quebec and Montreal at 3 each. All-computer French forces took Newport three times and lost it on turns 58–60 with no garrison.
- **Iroquois and Allies.** Survive to turn 78 and keep British points down. Albany and Wyoming Valley are the nearest one-point targets from Iroquois towns once Britain takes them. The all-computer side attacked each only once or twice and never took either.

Practice used seeds 1–8 on engine `3947b48f`, at Prince (2) with the author's Roving Bands (1). The standard arm used `standard.py` with its native view. The British corrections also limited the standard leader to the seat's view.

| Side | Standard AI | Your program | Judged or given up |
| --- | ---: | --- | --- |
| British | 1/8 | `take_objectives` 1/8. Charlestown landing and garrison 0/8. | Given up. Both ideas finished below 3/8. |
| Americans | 6/8 | Unchanged standard AI, 6/8 practice and 9/24 judged | Judged, missed. |
| French | 5/8 | Unchanged standard AI, 5/8 practice and 14/24 judged | Passed and registered as a partner; who only ends the turns wins 8 of the same 24. |
| Iroquois and Allies | 8/8 | Unchanged standard AI, 8/8 practice and 21/24 judged | Passed, but no partner: who only ends the turns wins 23 of the same 24. |

The British scored 7–24 with the standard AI, 7–32 with `take_objectives`, and 6–17 with the landing. The landing took Charlestown on turn 2 in seed 1 and held it through turn 60. Philadelphia was still American then. The two Prince wins were the [standard AI on seed 3](orders/british-standard-3.orders) and [coordinated land assaults on seed 5](orders/british-take-objectives-5.orders). The [British replay analysis](where-it-goes-wrong.md) traces the opening and subsequent losses. The earlier [hand win](../independence/hand-seed41.orders) was played under different settings.

The frozen American standard player (`878f3058`) won 9 of 24, drew 12 and lost 3. Every game reached turn 78. The British finished with 10–29 points. [Per-seed results](judged-americans.jsonl) · [Win 54501](orders/americans-54501.orders) · [Win 54506](orders/americans-54506.orders) · [Win 54512](orders/americans-54512.orders)

The frozen French standard player (`bdaa31f9`) won 14 of 24, including four decisive victories. It drew 7 and lost 3. Every game reached turn 78 and the British finished with 7–28 points. [Per-seed results](judged-french.jsonl) · [Win 54303](orders/french-54303.orders) · [Win 54305](orders/french-54305.orders) · [Win 54307](orders/french-54307.orders)

The frozen Iroquois standard player (`e8922ac0`) won 21 of 24, including eight decisive victories, with 2 draws and 1 defeat. Every game reached turn 78 and the British finished with 3–25 points. [Per-seed results](judged-iroquois.jsonl) · [Win 54701](orders/iroquois-54701.orders) · [Win 54702](orders/iroquois-54702.orders) · [Win 54703](orders/iroquois-54703.orders)

[Judgement criteria and reserved seeds](judgement-plan.md)

The [town guide](../missing-points/american-revolution.md) gives the routes and garrisons for the British objectives. The clients use their built-in standard player for both qualified partners. [Partner plans](../independence/strategy.md#the-french-on-prince)

To run the shared player on practice seeds, set `AMERICAN_REVOLUTION_CIV` to the seat number. Clients supply the seat directly.

```sh
AMERICAN_REVOLUTION_CIV=3 python3 tools/player/judge.py tweaks.american_revolution 1-8 --difficulty 2
```

**Without an order**, added when this was merged: a side that only ends its turns, on the same seeds: French 8 of 24 ([games](idle-civ3.jsonl)), Iroquois 23 of 24 ([games](idle-civ7.jsonl)). The British fall short by themselves. An AI is a partner only where its orders win something.

## The Americans with guards: 23 of 24

Judged on 2 January 2027 on seeds 54525 to 54548, by the criterion written before ([plan](judgement-plan.md)): the standard AI with `guard_objectives` **23 of 24**, 13 of them decisive and one draw ([games](judged-americans-guards.jsonl));
the standard AI alone 14 of the same 24, a seat that only ends its turns 5 ([games](idle-civ5.jsonl)). **Passed.** The British ended with 6 to 17 points, in the middle with 8; against the standard AI alone with 6 to 28. [How it plays](americans.md).
Records: [54525](orders/americans-guards-54525.orders), [54530](orders/americans-guards-54530.orders), [54540](orders/americans-guards-54540.orders). In both judgements together the standard AI alone won 23 of 48.
