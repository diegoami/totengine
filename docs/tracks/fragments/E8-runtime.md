# Track E8 — land envoys in generated games

Part of #117 and [decision 0010](../../decisions/0010-unit-ai-wiring.md). Generated `original-units-1` turns admit land diplomats and caravans to the native unit loop. This is the runtime part of row 1 in [the standing goal](../../codex-goal.md).

**Native probe.** The existing role-boundary kernels replay the 2,000 [diplomat decisions](../../evidence/ai-diplomat-vectors.txt) and 2,000 [caravan decisions](../../evidence/ai-caravan-vectors.txt). The [land diplomat](E8-diplomat.md) and [land caravan](E8.md) probes add 12 and seven composed calls from unit entry to return. The composed probes retain the actual route and mission continuations, with removal recorded by a stub. The runtime replays compare the surviving mover record, return, draws and recorded world effects. Where the original requests removal, the engine test instead verifies removal of the live unit and the returned answer.

**Static reading.** Diplomat exits `0x51b242`, `0x51b247`, `0x51b256` and `0x51b25b` enter the walk at `0x518a71`. `0x51b251` and the land-caravan exits `0x51b229`, `0x51b22e` and `0x51b23d` use the finishing block. A caravan with no decision can enter the generic rest path at `0x510ee4`. Envoy removal exits `0x51b24c` and `0x51b233` return the existing answer of 1.

**Engine policy.** Generated all-computer decisions supply zero for the spaceship-leadership advisor, as in the admitted native cases. The land-caravan scope ends before the ocean disembark ring. The native step passes diplomatic and trade arrivals to the ordinary move order before combat or occupancy. That reuses the already ported computer mission and trade routines. The original's computer caravan arrival at `0x54bf25` delivers a route or passes through. Helping a wonder at `0x54c3f6` is a choice from the human caravan menu in the admitted path. The computer step uses the native route-or-pass outcome. See [the arrival evidence](../../evidence/README.md#caravan-arrival-566).

Earlier experimental campaigns containing affected envoy decisions can replay differently. The existing byte-for-byte controls cover `builtin-1` and `ai-v1`.

## Eight installed campaigns

**Engine run.** Seeds 1–8 used the install's `Original/Rules.txt`, the measurement example's default map and five civilizations, and the 520-round limit. Every run reached round 520. The baseline uses the same gameplay tree as `344eb7dd`. Before and after use the command in the standing goal.

| Sum across eight seeds | Before | Land envoys |
| --- | ---: | ---: |
| Fighters and defenders | 1,172 | 1,255 |
| Ships | 375 | 230 |
| Aircraft | 0 | 0 |
| Settlers | 461 | 406 |
| Diplomats and caravans still alive | 391 | 116 |
| Civilizations alive | 36 | 30 |
| Cities | 547 | 525 |
| Population | 2,263 | 2,171 |
| Buildings | 3,980 | 3,163 |
| Wonders | 168 | 154 |
| Advances | 1,225 | 1,066 |
| Cities changing hands | 140 | 149 |
| Unit visits | 364,591 | 414,958 |
| Visits cut off | 99 | 19 |
| Missing locals | 0 | 0 |

Across the eight runtime games, the native dispatcher ran 11,104 diplomat decisions and 12,151 caravan decisions. Its steps produced 209 diplomatic missions and 185 trade deliveries. The pre-change dispatcher does not count those effects for units managed by the built-in opponent. The remaining envoy stock is a round-520 count, while the missions and deliveries accumulate across all rounds.

A second pass recorded live unit IDs and civilization slots at each round boundary in the same eight seeds. Ship IDs entering the board fell from 858 to 526, while ship IDs leaving fell from 483 to 296. Fewer ships entered play. Combined fighters and ships fell from 1,547 to 1,485 (4%). Civilization slots left the board 8 times before this slice and 15 times after it, with 4 and 5 reentries respectively. No ships change unit driver in this slice.

## Regression proof

The unpatched original regenerated both 2,000-case role corpora. The directed tests compare 19 full driver calls and exercise trade delivery and a mission at a foreign city. Six mutations were caught by the decision replays, and two arrival mutations were caught by the step tests.
