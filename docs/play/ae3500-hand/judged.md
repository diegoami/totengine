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
