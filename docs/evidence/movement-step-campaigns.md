# Generated campaigns before and after the original's step rules (#803)

Engine runs, not native evidence. The same 16 generated worlds played to the end by computer players, on `origin/main` at `7678cd32` and on track R at
`f104b12`. The runner was a scratch program over `Campaign::with_policy`; world and gameplay seed are the number shown, all else the default setup.
**Original** is the installation's `Original/Rules.txt`; **test fixture** is `crates/engine/tests/fixtures/campaign-rules.txt` with `builtin-settings.txt`.

Every game, before and after, ends at the date limit of 2020 after 520 rounds. No order was refused twice for one unit and tile in one turn. A *capped turn* is one in which
a player used all 200 orders it has. *Refused* counts every refused order and every failed partial move.

| Rules | Player | Seed | Civs alive | Cities | Units | Cities taken | Capped turns | Refused | Refused by a zone (share of moves) | Failed partial moves |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Original | ai-v1 | 1 | 5 → 5 | 44 → 30 | 377 → 303 | 0 → 0 | 0 → 0 | 4 → 1290 | 1087 (1.4%) | 199 |
| Original | ai-v1 | 2 | 5 → 5 | 51 → 26 | 402 → 251 | 0 → 0 | 0 → 0 | 10 → 790 | 674 (0.9%) | 116 |
| Original | ai-v1 | 3 | 5 → 5 | 26 → 44 | 232 → 390 | 0 → 0 | 0 → 0 | 0 → 1998 | 1663 (2.2%) | 334 |
| Original | ai-v1 | 4 | 5 → 5 | 39 → 21 | 265 → 168 | 0 → 0 | 0 → 0 | 18 → 1017 | 896 (1.8%) | 115 |
| Original | builtin-1 | 1 | 5 → 3 | 71 → 50 | 577 → 471 | 44 → 12 | 0 → 44 | 0 → 453 | 132 (0.1%) | 321 |
| Original | builtin-1 | 2 | 6 → 4 | 71 → 68 | 572 → 581 | 55 → 74 | 69 → 57 | 0 → 1658 | 452 (0.3%) | 1206 |
| Original | builtin-1 | 3 | 4 → 4 | 29 → 38 | 191 → 275 | 52 → 18 | 0 → 0 | 0 → 739 | 157 (0.3%) | 582 |
| Original | builtin-1 | 4 | 3 → 3 | 58 → 53 | 475 → 412 | 52 → 111 | 199 → 114 | 0 → 687 | 94 (0.1%) | 593 |
| Original | builtin-1 | 5 | 4 → 4 | 47 → 49 | 405 → 393 | 29 → 76 | 144 → 196 | 0 → 2060 | 710 (0.8%) | 1350 |
| Original | builtin-1 | 6 | 4 → 3 | 63 → 56 | 505 → 448 | 94 → 111 | 82 → 95 | 0 → 1942 | 904 (1.0%) | 1038 |
| Original | builtin-1 | 7 | 5 → 3 | 44 → 41 | 145 → 315 | 303 → 44 | 0 → 124 | 0 → 1343 | 337 (0.5%) | 1006 |
| Original | builtin-1 | 8 | 2 → 2 | 45 → 44 | 327 → 222 | 119 → 132 | 58 → 0 | 0 → 1317 | 1102 (2.6%) | 215 |
| test fixture | builtin-1 | 1 | 5 → 5 | 87 → 81 | 685 → 592 | 12 → 5 | 64 → 0 | 0 → 2730 | 2636 (2.3%) | 94 |
| test fixture | builtin-1 | 2 | 5 → 5 | 71 → 61 | 447 → 454 | 12 → 4 | 0 → 0 | 0 → 11811 | 11645 (10.0%) | 166 |
| test fixture | builtin-1 | 3 | 5 → 5 | 80 → 69 | 589 → 522 | 8 → 4 | 163 → 0 | 0 → 4373 | 4053 (3.7%) | 320 |
| test fixture | builtin-1 | 4 | 5 → 5 | 67 → 66 | 388 → 439 | 13 → 4 | 0 → 9 | 0 → 10084 | 9725 (9.0%) | 359 |

Over the 16 games: capped turns 779 before and 639 after, cities at the end 893 and 797, units 6,582 and 6,236. The player `ai-v1` ends with fewer cities in
three of its four games; why was not examined.

**An intermediate version** without `AiV1::mark_zones` also finished every game, but in the fixture's seed 2 zones refused 75,421 of 172,882 moves and 332 turns were capped. Now a player looks for zones once
one has refused it.
