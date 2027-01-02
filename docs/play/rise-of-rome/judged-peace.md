# The Rise of Rome by peace and wonders: Macedonians and Seleucids, judged

**The program, the same for both** (`tools/player/tweaks/rise_of_rome_peace.py`): the standard AI, without changes of government, with the common fixes `[{"keep_peace": {"all": true}}, "guard_objectives", "calm_cities", {"finish_wonders": {"gate": true}}]` ([what they do](../common-fixes.md)). Two things are new beside [the older program](judged-carthage-seleucids.md):

- **Peace with everybody,** from the first turn on.
- **Caravans from all towns arrive.** The older program had a fault: the game refuses a caravan a plain step into a town and asks whether it helps or trades, and nobody answered. So only what the wonder's own town made ever counted. `gate` answers.

**Why peace.** In the recorded practice games with the older program the treaties held until turn 200 and broke from turn 202 on: the Romans were at war with 1.3 of six sides on turn 200 and with 4.0 on turn 215, the Macedonians with 0.8, and 3.0 on turn 230. The engine's port of the original has the rule: after turn 200 all computer sides turn against a person who is the strongest and has more than four towns, and here strength is the
number of towns and wonders that count. The Macedonians who made peace from the start kept it: 0.4 treaties broken a game after turn 200 in place of 3.0. With the Romans and the Independent Greeks they broke all the same (5.0 and 4.2 a game). Why there and not here has not been found out.

**How it was chosen.** In practice, seeds 1 to 24 at Prince, won of 24, and points a game with a wiped-out side as 0. A side with a judged program is judged again only if it wins at least 14 and at least 5 more than that one:

| Side | the older program | peace | caravans arrive | **both** | judged now |
| --- | ---: | ---: | ---: | ---: | --- |
| **Macedonians** | 11 (5.8) | 20 (9.5) | 13 (8.0) | **23 (13.3)** | yes |
| **Seleucids** | 18 (10.5) | 24 (12.9) | 21 (15.2) | **24 (18.7)** | yes, 6 more than the judged one |
| Romans | 15 (7.2) | 15 (7.6) | 16 (8.8) | 19 (9.2) | no, 4 more |
| Carthaginians | 17 (8.5) | 12 (6.8) | 17 (9.2) | 19 (10.0) | no, 2 more |
| Ptolemies (their own program in the first column) | 18 (8.1) | 8 (5.9) | 16 (10.0) | 17 (11.3) | no, fewer |
| Independent Greeks | 9 (6.4) | 6 (5.0) | 11 (7.4) | 8 (6.0) | no |
| Celts | 2 (6.8) | not played | not played | 1 (6.5) | no |

Tried besides and dropped: to hold the wonders back until 15 turns before the end, so as not to lead (`late_wonders`): Romans 3, Macedonians 3, Independent Greeks 4, Celts 4 of 24. The time at the end is too short.

**Several versions were compared on the same practice seeds, so the judgement is to be expected lower than these figures.**

**Criterion, written before any of the games (2 January 2027).** Prince, the file's own barbarians (Restless Tribes), all others `original-units-1`. Macedonians (3) on seeds 53301 to 53324, Seleucids (5) on seeds 53525 to 53548, which nobody has played; on the same seeds in the same seat the standard AI as it is today, with changes of government, and a side that only ends its turns; for the Seleucids also the
program judged before.

1. **A side passes if the program wins at least 12 of 24 and more than the standard AI and than the side without orders.** A crash is a lost game.
2. **For the Seleucids it takes the place of the older program if it passes and wins more of these 24 than that one.** Otherwise the older one stays.

One judgement only.

## Result: both pass, and for the Seleucids it takes the older program's place

| 24 games each | Won | of these decisive | Points, a wiped-out side as 0 | Wiped out |
| --- | ---: | ---: | ---: | ---: |
| **Macedonians, the program** | **19** | 13 | 12.4 | 1 |
| the standard AI alone | 0 | 0 | 1.8 | 1 |
| no order at all | 0 | 0 | 0.2 | 12 |
| **Seleucids, the program** | **24** | **24** | 19.1 | 0 |
| the program judged before | 16 | 4 | 9.0 | 4 |
| the standard AI alone | 0 | 0 | 3.5 | 0 |
| no order at all | 0 | 0 | 0 | 24 |

The Macedonians came out lower than in practice (23 of 24), as was to be expected; the Seleucids did not (24 of 24 there too). The older program of the Seleucids won 16 here and 17 [when it was judged](judged-carthage-seleucids.md).

Lines per game: `judged-peace-macedonians.jsonl`, `judged-peace-seleucids.jsonl`, `older-program-seleucids-53525.jsonl`, `standard-ai-macedonians.jsonl`, `standard-ai-seleucids-53525.jsonl`, `no-orders-macedonians.jsonl`, `no-orders-seleucids-53525.jsonl`. Whole games in `peace-orders/`: Macedonians 53301 (won, 11), 53303 (decisive, 17) and 53307 (not won, 8);
Seleucids 53525 (19), 53531 (14, the closest) and 53535 (22). Program `46dbc082`, engine `ca3b00ab`. [How the program plays](peace-and-wonders.md).
