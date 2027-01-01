# Egypt’s Chariot IV muster on Prince

**Stop after four games.** Egypt won none, and its highest score at any point was 14 of 52. The two survivors scored 10 and 4 at the turn-150 deadline. Victory required 30. The stop threshold was 26, so the judgment seeds 51601–51624 remain untouched.

Ancient Empires 1200 BC, Egyptians (seat 5), Prince (2), and the scenario’s Raging Hordes (3). The scenario file defaults to Deity (5) and Raging Hordes (3). All four games used engine `aaccc767`, with Egyptian seat visibility for both the policy and the standard AI’s advice. The policy kept the Canopus guard, Chariot Tactics priority, tax rates, and seven depots. It assembled two columns, paid for infantry in captured towns first, and sent the second column toward Aleppo and Anatolia. [Policy](../../../tools/player/tweaks/bronze_age.py)

The hand game on seed 20101 scored 28 on Prince with Villages Only (0). Its early columns took towns they could not hold. After fifteen healthy Chariot IVs gathered in Gaza, the army took nineteen towns in thirteen turns. A second group went to Anatolia from Aleppo. [Hand-game diary](https://github.com/diegoami/totengine/blob/play/bronze-hand/docs/play/bronze-prince/egypt-20101.md)

| Seed | 12 healthy IVs at Pelusium | Coast held on turn 60¹ | Points on turn 80² | Best points | Outcome |
| --- | ---: | ---: | ---: | ---: | --- |
| [1](muster-seed1.orders) | Turn 36 | 0 of 8 | 3 → 3 | 13 | Eliminated on turn 107 |
| [2](muster-seed2.orders) | Turn 31 | 0 of 8 | 9 → 10 | 13 | 10 on turn 150 |
| [3](muster-seed3.orders) | Turn 36 | 0 of 8 | 11 → 14 | 14 | 4 on turn 150 |
| [4](muster-seed4.orders) | Turn 33 | 0 of 8 | 2 → 2 | 13 | Eliminated on turn 112 |

¹ The turn-60 target was the full coastal corridor through Byblos. Both attempts missed it in every game. ² Before and after the turn-75 rewind. The target was 20 points. The best-point column includes Egypt’s starting 13 points.

The opening policy `c62a2c1d` mustered every first column before turn 45. All four first columns were wiped out by turn 60 after stalling on exposed land near enemy stacks. The cover change in `f81d898c` made columns break off stalled attacks and fortify when they stopped. Seed 3 resumed at turn 55 with a second column still in the field. Seeds 1, 2 and 4 resumed at turn 40, before their prospects for another attack were gone.

The reserve change in `415aab65` let healthy IVs at the rally re-form depleted columns. Seed 2 had 21 healthy IVs at Pelusium before that change. After the turn-75 rewind, a rebuilt column reached Tyre on turn 87 and a surviving column remained there through the last Egyptian turn. Seed 3 held Byblos from turn 79 through turn 94, then lost it. Neither surviving game established the Aleppo muster or opened the Anatolian route. Only 9 of 52 town captures tracked for five turns ended the capture turn with at least two infantry present. Purchases could queue a defender for the following production phase. The army could assemble and take towns but could neither reliably move past defended roadblocks nor leave enough infantry to keep a continuous corridor.

These are checkpoint continuations. Each load matched its saved board mark, and the linked records include the accepted orders from the start through the final result. Replays reproduced both deadline board marks and both elimination turns on the pinned engine.
