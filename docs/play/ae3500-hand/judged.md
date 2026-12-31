# Ancient Empires 3500 BC — Babylon by hand

**Marginal Victory on turn 352.** The Babylonians (seat 2), seed 20030, held five of seven objectives at the deadline. Five earns a marginal victory, seven a decisive victory. Engine `97b819a0e8510929343d3c32f5562838247a26ff`, final board `0c8fcf53b8b6a350`. All six other seats used `original-units-1`.

| Objective | First held | At the deadline |
| --- | ---: | --- |
| Ur | 2 | Held |
| Nineveh | 213 | Held |
| Memphis | 217 | Held |
| Hattusas | 237 | Held |
| Ecbatana | 241 | Held |

The [diary](diary.md) records 30 attempts including interruptions. The [ten points](strategy.md) come from the winning game alone. The stock hand prompt was accessed through the private walkthrough recorder. I issued each order, including each end turn. No turns were taken back. No observer, player automation, prompt macros or altered seat was used for this game.

## Reproduce the result

Use a separate local copy of the complete staged Babylonians folder, including its matching events, named `Scenario/AE3500 Babylon Prince Roving`. Only the scenario header differs. Set offsets 684 and 685 (zero-based bytes) to 2 for Prince and 1 for Roving Bands. The supplied original has 5 Deity and 3 Raging Hordes. This win applies to the separate copy.

With the original engine commit built and CIVTOT_HOME pointing to that installation, give the stock seat the absolute path of the [recorder export](20030-raw.orders).

```sh
python3 tools/player/seat.py replay /path/to/20030-raw.orders
```

I replayed both that record and the [prompt export](hand-seed20030.orders) independently. Both ended on the board above with won true, deciding 5, own 5, total 7 and reason deadline. The recorder includes the board for automatic comparison. The prompt export lacks that metadata. Their 1,744 order and answer entries are identical, with 350 end turns from turn 2. A replay verifies the outcome. The no-takeback statement describes how I played.

The [annotated replay](babylon-prince-20030.orders) adds the two verified level fields to the original recorder output. The original exports above are unchanged.

## Frozen Babylon program

I wrote [ae_babylon.py](../../../tools/player/ae_babylon.py) after the hand win and ten-point plan. The [advance declaration](https://github.com/diegoami/totengine-lab/blob/f4e99efa6ca926cc48bfd89390ea115cae548e89/experiments/ae-babylon.md) required at least one deadline victory in 24 fresh games. Missing games, premature endings and absent verdicts count as losses. All three arms used Babylon seat 2, the separate Prince / Roving Bands copy, six original-units-1 rivals and seeds 782401–782424. The player was frozen at 828d221bc5c83950f501a00389de8241b99c13e6. The engine was built at its parent de153e9b. Only the player file changed between them.

**The program failed the criterion.** It took a foreign capital in 14 games. It finished with one stalemate, nine marginal defeats and eleven decisive defeats. GameOver ended 782401 on turn 342, 782402 on 317 and 782409 on 289 without deadline verdicts. The [diary](diary.md#frozen-program-on-fresh-seeds) lists every attempt.

Replay of [782403](program-782403.orders) confirmed a stalemate on turn 352, 4/7, board `3f2c0f3f37ae01ac`. It held Ur, Ecbatana, Memphis and Nineveh. The program never took Hattusas in the series.

| Babylon player | Wins | Final capitals and early endings |
| --- | --- | --- |
| ae_babylon | 0/24 | Four once, two nine times, one ten times, zero once, three early |
| Idle | 0/24 | One sixteen times, eight early |
| original-units-1 | 0/24 | One fifteen times, zero nine times |
| Frozen builtin-2, [experiment 04](https://github.com/diegoami/totengine-lab/tree/main/results/04-one-seat-wins) | 0/12 | Mean 0.2, all decisive defeats |

The [lab records](https://github.com/diegoami/totengine-lab/tree/main/results/ae-babylon) cover all 72 registered games. The historical comparison remains separate. It used seeds 1–12 at Deity / Raging Hordes on caf8dbe1.

## Follow-up analysis

The [replay postmortem](../campaign-tools/babylon-postmortem.md) follows all 54 assignments. A separate [development attempt](../campaign-tools/validation.md) reused 782403. It changes no judged result here.
