# The scenario bench

How the computer players do in five scenarios when nobody plays: the Fall of Rome in all seven versions, AE 1200 BC (the Bronze Age), Hannibal, Roman Civil Wars and Constantine. Everything here is an *engine run*; the original game was not run.

Played on 2026-12-27 with the engine of `main` at `6089c79f`: 600 games, 12 seeds for each line-up, no read of anything unwritten.
Figures of row 32's earlier messages come from older engines and do not count.

## What came out

"Original" is `original-units-1`, "own" is `builtin-1`.

1. **Alone among the other kind, the original's bot does better in every seat**: all 14 comparisons (seven seats of the Fall of Rome, seven of AE 1200 BC) are sure. The Huns end with 78 instead of 9, the West Romans with 51 instead of 21.
2. **The own bot alone among the original's never does surely better.** It does surely worse in 8 of 14 seats and likely worse in one; both empires of the Fall of Rome collapse (31.5 to 6, 34.5 to 2). For the Anglo-Saxons, Francs, Visigoths, Hittites and Minor Powers no difference is shown; these end low with either bot.
3. **With one bot for all**, the seat a version of the Fall of Rome is about almost never wins: 0 of 84 games with the original's bot, 2 with the own one (both Vandals). The West Romans reach a stalemate in 6 of 12 with the original's bot, the Byzantines in 4.
4. **AE 1200 BC**: nobody reaches a stalemate in any of the 24 games. With the original's bot the Hittites are left without a city in 11 of 12, with the own bot never, though they end with 3 objectives at most.
5. **Constantine** goes to its protagonist, the Western Dyarchy: 11 of 12 with the original's bot (one stalemate), 12 of 12 with the own. **Hannibal**: Carthage loses all 24, though only by the smaller margin in 11 of 12 with the original's bot. **Roman Civil Wars**: nobody wins; the Senate reaches a stalemate in 8 and 6 of 12.

What this does not say: how the original game would end these scenarios, or how either bot plays against a person.

## Play it

```sh
cargo build --release -p engine --example arena
CIVTOT_HOME=... python3 tools/arena.py bench out/bench          # 50 line-ups, 12 seeds each; goes on where it was stopped
CIVTOT_HOME=... python3 tools/arena.py bench out/bench --seeds 1-24   # more seeds later, in the same files
python3 tools/arena.py report out/bench                         # the tables below
```

**In what order.** First the line-ups people ask for, with half of the seeds: the Fall of Rome in all versions and line-ups, and AE 1200 BC with one bot for all. That is 180 of the 600 games, about half an hour on four cores, and `report` can be read from then on, also while the rest is played.
Then the other half of the seeds, then the odd seats of AE 1200 BC and the three other scenarios. In the end the same 600 games are played as in any order. With six seeds a comparison can at best be "likely", never "sure": there are only 64 ways to swap six pairs.

`bench` notes the engine commit once and refuses to go on with another engine, so every table has one. `--only fall-7`, `--only bronze` and so on play a part. Any other scenario and line-up: `tools/arena.py run`, `table`, `compare`, `watch`.

## What is played

| | Line-ups | Games at 12 seeds |
| --- | --- | ---: |
| Fall of Rome, each civ's own version | all the original's AI; all ToTEngine's own; that civ alone with the other bot, both ways | 336 |
| AE 1200 BC | the same, with the odd bot in each of the seven seats | 192 |
| Hannibal, Roman Civil Wars, Constantine | all the original's AI; all ToTEngine's own | 72 |

## How to read it

- **Objectives** are counted at the scenario's deadline, before that turn's events, as ToTPP counts them: a major objective is three. The start is the count before the first move.
- **Half** is where the middle half of the games ended, **all** the lowest and the highest. **Gone** counts games in which the civ had no city left.
- **Won, stalemate, lost** goes by the scenario's own thresholds. With a protagonist only that civ has a verdict, everybody else the opposite. AE 1200 BC and Roman Civil Wars have none: each civ is judged by its own objectives.
- **Two line-ups** are compared seed by seed. *Chance alone* is how often a mean difference at least as large comes about when in each pair the two could as well be swapped (all 4,096 ways at 12 seeds). *95 in 100* is a bootstrap interval of the mean. **Sure** is below 0.01, **likely** below 0.05. The bench asks 28 such questions, so one "likely" among them may be chance. They are not independent: the seats of one scenario share its games with one bot for all.
- The same seed does not play a similar game under another line-up. The pairs only make the comparison fair.
- The versions of the Fall of Rome are one world with other goals, so their all-original games are not seven independent samples. With the original's bot for all, the Vandal and Visigoth files play the same games, seed for seed; with the own bot the West Roman and Byzantine files do, and the Anglo-Saxon, Vandal and Visigoth ones. Pooling the versions would count those games twice.
- **Worth watching**: the closest finish between the two leaders (which says nothing about how near a verdict was), the seed in which the seat was furthest from its median, and the one in which it went up and down most. To watch one, type the seed on the setup screen, open the scenario and choose the same bots.

## The tables

From `report`, unchanged.

Engine commit `6089c79fe75d`; 600 games, at least 12 for each line-up.
No reads of anything unwritten.

### The Fall of Rome, each civ in its own version

| Civ | Start | Original: median | half | all | gone | won, stalemate, lost | Own: median | half | all | gone | won, stalemate, lost |
| --- | ---: | ---: | :---: | :---: | ---: | :---: | ---: | :---: | :---: | ---: | :---: |
| West Romans | 35 | 31.5 | 29.5 to 33.25 | 15 to 36 | 0 | 0, 6, 6 | 21 | 20 to 23.25 | 16 to 29 | 0 | 0, 0, 12 |
| Anglo-Saxons | 0 | 3 | 0 to 3 | 0 to 4 | 1 | 0, 0, 12 | 4 | 3.75 to 7 | 3 to 7 | 0 | 0, 0, 12 |
| Francs | 5 | 3 | 0 to 4 | 0 to 6 | 3 | 0, 0, 12 | 3.5 | 1.75 to 4.25 | 0 to 6 | 0 | 0, 0, 12 |
| Vandals | 6 | 7 | 7 to 8 | 6 to 10 | 0 | 0, 0, 12 | 11 | 9.75 to 13 | 7 to 14 | 0 | 2, 3, 7 |
| Visigoths | 5 | 4 | 4 to 4 | 2 to 5 | 0 | 0, 0, 12 | 5.5 | 5 to 6.25 | 2 to 10 | 0 | 0, 1, 11 |
| Byzantines | 31 | 34.5 | 29.75 to 36 | 23 to 42 | 0 | 0, 4, 8 | 31 | 29.75 to 33 | 29 to 37 | 0 | 0, 2, 10 |
| Huns | 8 | 5.5 | 3.75 to 10.25 | 0 to 35 | 1 | 0, 0, 12 | 9 | 6 to 9 | 6 to 12 | 0 | 0, 0, 12 |

### The Bronze Age (AE 1200 BC)

| Civ | Start | Original: median | half | all | gone | won, stalemate, lost | Own: median | half | all | gone | won, stalemate, lost |
| --- | ---: | ---: | :---: | :---: | ---: | :---: | ---: | :---: | :---: | ---: | :---: |
| Sea Peoples | 1 | 2.5 | 1 to 5.5 | 0 to 14 | 0 | 0, 0, 12 | 7 | 4.75 to 10 | 2 to 11 | 0 | 0, 0, 12 |
| Babylonians | 7 | 3.5 | 0 to 7.25 | 0 to 17 | 3 | 0, 0, 12 | 3.5 | 2 to 5.25 | 0 to 10 | 0 | 0, 0, 12 |
| Hittites | 9 | 0 | 0 to 0 | 0 to 1 | 11 | 0, 0, 12 | 1 | 0 to 1.25 | 0 to 3 | 0 | 0, 0, 12 |
| Assyrians | 6 | 13.5 | 8.75 to 15.25 | 0 to 19 | 1 | 0, 0, 12 | 9 | 6 to 10.25 | 2 to 13 | 0 | 0, 0, 12 |
| Egyptians | 13 | 17 | 15.75 to 19 | 10 to 19 | 0 | 0, 0, 12 | 12 | 10.75 to 13 | 10 to 16 | 0 | 0, 0, 12 |
| Greeks | 4 | 5 | 4.75 to 6 | 3 to 6 | 0 | 0, 0, 12 | 4 | 3 to 4 | 2 to 4 | 0 | 0, 0, 12 |
| Minor Powers | 7 | 2.5 | 2 to 3 | 1 to 4 | 0 | 0, 0, 12 | 5 | 4 to 6.25 | 3 to 9 | 0 | 0, 0, 12 |

### Hannibal

| Civ | Start | Original: median | half | all | gone | won, stalemate, lost | Own: median | half | all | gone | won, stalemate, lost |
| --- | ---: | ---: | :---: | :---: | ---: | :---: | ---: | :---: | :---: | ---: | :---: |
| Romans | 31 | 26 | 24 to 27.25 | 19 to 31 | 0 |  | 25.5 | 23 to 28 | 21 to 29 | 0 |  |
| The Tribes | 3 | 0 | 0 to 0 | 0 to 0 | 0 |  | 0 | 0 to 1 | 0 to 1 | 0 |  |
| Macedonians | 0 | 0 | 0 to 2.5 | 0 to 6 | 0 |  | 3.5 | 2 to 6.25 | 0 to 9 | 0 |  |
| Carthaginians | 12 | 18 | 17 to 20.25 | 15 to 23 | 0 | 0, 0, 12 | 15 | 14.75 to 15 | 14 to 17 | 0 | 0, 0, 12 |

### Roman Civil Wars

| Civ | Start | Original: median | half | all | gone | won, stalemate, lost | Own: median | half | all | gone | won, stalemate, lost |
| --- | ---: | ---: | :---: | :---: | ---: | :---: | ---: | :---: | :---: | ---: | :---: |
| Roman Senate | 13 | 13.5 | 12 to 14 | 12 to 14 | 0 | 0, 8, 4 | 12.5 | 12 to 13 | 11 to 14 | 0 | 0, 6, 6 |
| Syrian Legions | 2 | 2 | 2 to 2.25 | 1 to 6 | 0 | 0, 0, 12 | 3 | 3 to 4.25 | 2 to 6 | 0 | 0, 0, 12 |
| Gauls | 3 | 6 | 4 to 7 | 2 to 8 | 0 | 0, 0, 12 | 3 | 3 to 3 | 2 to 3 | 0 | 0, 0, 12 |
| Egyptians | 9 | 10 | 10 to 11 | 10 to 13 | 0 | 0, 1, 11 | 10 | 9.75 to 10 | 9 to 11 | 0 | 0, 0, 12 |
| Parthians | 7 | 10 | 9 to 10.25 | 8 to 11 | 0 | 0, 0, 12 | 8 | 8 to 8 | 7 to 8 | 0 | 0, 0, 12 |
| Spanish Legions | 4 | 0 | 0 to 3 | 0 to 4 | 1 | 0, 0, 12 | 4 | 4 to 4 | 4 to 4 | 0 | 0, 0, 12 |
| Cisalpine Legions | 2 | 2 | 2 to 3 | 1 to 3 | 0 | 0, 0, 12 | 2 | 2 to 2 | 2 to 3 | 0 | 0, 0, 12 |

### Constantine

| Civ | Start | Original: median | half | all | gone | won, stalemate, lost | Own: median | half | all | gone | won, stalemate, lost |
| --- | ---: | ---: | :---: | :---: | ---: | :---: | ---: | :---: | :---: | ---: | :---: |
| Romans | 0 | 0 | 0 to 1 | 0 to 1 | 0 |  | 0 | 0 to 0 | 0 to 1 | 0 |  |
| Persians | 2 | 1.5 | 1 to 2 | 1 to 2 | 0 |  | 1 | 1 to 1 | 1 to 1 | 0 |  |
| Germans | 5 | 9 | 7.75 to 12 | 7 to 16 | 0 |  | 6 | 5 to 7 | 3 to 7 | 0 |  |
| Eastern Dyarchy | 23 | 23 | 23 to 23 | 21 to 24 | 0 |  | 21.5 | 21 to 23 | 19 to 23 | 0 |  |
| Western Dyarchy | 21 | 15.5 | 13 to 17 | 10 to 18 | 0 | 11, 1, 0 | 19 | 19 to 20 | 18 to 20 | 0 | 12, 0, 0 |
| Armenians | 1 | 1 | 0.75 to 1 | 0 to 3 | 0 |  | 0 | 0 to 0 | 0 to 0 | 6 |  |
| Huns | 0 | 0 | 0 to 0 | 0 to 0 | 1 |  | 0 | 0 to 0.25 | 0 to 1 | 0 |  |

### ToTEngine's own AI alone among the original's: Fall of Rome

| Seat | Median among its like | Median as the odd one | Mean difference | 95 in 100 | Better, worse | Chance alone | Difference |
| --- | ---: | ---: | ---: | :---: | :---: | ---: | --- |
| West Romans | 31.5 | 6 | -23.9 | -27.6 to -19.8 | 0, 12 | under 0.001 | sure |
| Anglo-Saxons | 3 | 0 | -0.9 | -2.2 to +0.6 | 3, 6 | 0.285 | not shown |
| Francs | 3 | 2 | -0.2 | -1.4 to +0.8 | 3, 3 | 0.781 | not shown |
| Vandals | 7 | 4.5 | -3.0 | -4.0 to -2.0 | 0, 11 | under 0.001 | sure |
| Visigoths | 4 | 3 | -0.8 | -1.6 to +0.0 | 1, 7 | 0.102 | not shown |
| Byzantines | 34.5 | 2 | -31.3 | -34.4 to -28.0 | 0, 12 | under 0.001 | sure |
| Huns | 5.5 | 0 | -8.2 | -13.8 to -3.9 | 1, 11 | under 0.001 | sure |

### ToTEngine's own AI alone among the original's: Bronze Age

| Seat | Median among its like | Median as the odd one | Mean difference | 95 in 100 | Better, worse | Chance alone | Difference |
| --- | ---: | ---: | ---: | :---: | :---: | ---: | --- |
| Sea Peoples | 2.5 | 1 | -2.7 | -5.1 to -0.6 | 4, 7 | 0.043 | likely |
| Babylonians | 3.5 | 0 | -4.7 | -7.9 to -2.0 | 0, 8 | 0.008 | sure |
| Hittites | 0 | 0 | -0.1 | -0.2 to +0.0 | 0, 1 | 1.000 | not shown |
| Assyrians | 13.5 | 0 | -12.0 | -14.9 to -8.8 | 0, 11 | under 0.001 | sure |
| Egyptians | 17 | 0 | -16.6 | -17.9 to -15.0 | 0, 12 | under 0.001 | sure |
| Greeks | 5 | 1.5 | -3.2 | -4.4 to -2.1 | 0, 11 | under 0.001 | sure |
| Minor Powers | 2.5 | 2 | -0.8 | -1.3 to -0.2 | 2, 8 | 0.062 | not shown |

### The original's AI alone among ToTEngine's own: Fall of Rome

| Seat | Median among its like | Median as the odd one | Mean difference | 95 in 100 | Better, worse | Chance alone | Difference |
| --- | ---: | ---: | ---: | :---: | :---: | ---: | --- |
| West Romans | 21 | 51 | +29.5 | +26.2 to +32.8 | 12, 0 | under 0.001 | sure |
| Anglo-Saxons | 4 | 9.5 | +5.8 | +3.6 to +8.8 | 12, 0 | under 0.001 | sure |
| Francs | 3.5 | 16 | +13.2 | +9.8 to +16.9 | 12, 0 | under 0.001 | sure |
| Vandals | 11 | 24.5 | +13.9 | +11.8 to +16.0 | 12, 0 | under 0.001 | sure |
| Visigoths | 5.5 | 12 | +6.8 | +4.2 to +9.3 | 11, 1 | 0.002 | sure |
| Byzantines | 31 | 56.5 | +24.0 | +21.7 to +26.5 | 12, 0 | under 0.001 | sure |
| Huns | 9 | 78 | +69.8 | +67.4 to +72.0 | 12, 0 | under 0.001 | sure |

### The original's AI alone among ToTEngine's own: Bronze Age

| Seat | Median among its like | Median as the odd one | Mean difference | 95 in 100 | Better, worse | Chance alone | Difference |
| --- | ---: | ---: | ---: | :---: | :---: | ---: | --- |
| Sea Peoples | 7 | 44.5 | +37.9 | +36.2 to +39.4 | 12, 0 | under 0.001 | sure |
| Babylonians | 3.5 | 26.5 | +23.5 | +21.8 to +24.9 | 12, 0 | under 0.001 | sure |
| Hittites | 1 | 38 | +36.7 | +35.7 to +37.7 | 12, 0 | under 0.001 | sure |
| Assyrians | 9 | 32.5 | +24.0 | +22.3 to +25.7 | 12, 0 | under 0.001 | sure |
| Egyptians | 12 | 31 | +18.6 | +17.5 to +19.6 | 12, 0 | under 0.001 | sure |
| Greeks | 4 | 6.5 | +3.7 | +1.8 to +5.8 | 10, 1 | 0.003 | sure |
| Minor Powers | 5 | 31.5 | +26.9 | +23.8 to +29.8 | 12, 0 | under 0.001 | sure |

### Worth watching (the original's AI in every seat)

| Scenario | Closest seeds | Furthest from the median | Most up and down |
| --- | --- | --- | --- |
| `FallRome/SCN/ROMFALL_WRE.scn`, West Romans | 1 (by 1), 3 (by 3), 7 (by 3) | 6 (-16.5), 10 (-15.5), 3 (+4.5) | 11 |
| `FallRome/SCN/ROMFALL_SAX.scn`, Anglo-Saxons | 1 (by 0), 7 (by 0), 10 (by 1) | 2 (-3), 6 (-3), 9 (-3) | 11 |
| `FallRome/SCN/ROMFALL_FRA.scn`, Francs | 2 (by 1), 6 (by 1), 8 (by 1) | 3 (+3), 5 (-3), 6 (-3) | 6 |
| `FallRome/SCN/ROMFALL_VAN.scn`, Vandals | 6 (by 0), 1 (by 1), 12 (by 2) | 2 (+3), 4 (-1), 8 (+1) | 2 |
| `FallRome/SCN/ROMFALL_VIS.scn`, Visigoths | 6 (by 0), 1 (by 1), 12 (by 2) | 6 (-2), 3 (-1), 11 (+1) | 12 |
| `FallRome/SCN/ROMFALL_ERE.scn`, Byzantines | 2 (by 1), 5 (by 1), 6 (by 1) | 3 (-11.5), 11 (-9.5), 9 (+7.5) | 4 |
| `FallRome/SCN/ROMFALL_HUN.scn`, Huns | 3 (by 2), 7 (by 2), 10 (by 2) | 4 (+29.5), 2 (+10.5), 6 (-5.5) | 4 |
| `Scenario/ToT_AE-1200BC/ae-1200b.scn`, Egyptians | 2 (by 0), 11 (by 0), 1 (by 1) | 2 (-7), 10 (-3), 3 (+2) | 9 |
| `Scenario/Hannibal/Hannibal.scn`, Romans | 7 (by 3), 10 (by 4), 11 (by 4) | 11 (-7), 12 (+5), 3 (+4) | 4 |
| `Scenario/Roman Civil Wars/RomCivWars.SCN`, Roman Senate | 7 (by 1), 8 (by 1), 10 (by 1) | 7 (-1.5), 8 (-1.5), 11 (-1.5) | 8 |
| `Scenario/ToT_Constantine/Const.scn`, Eastern Dyarchy | 5 (by 4), 8 (by 5), 12 (by 6) | 5 (-2), 2 (+1), 1 (+0) | 2 |

### Seeds in which the verdict was not the usual one

The original's AI in every seat, by the scenario's own thresholds. Seats that always ended alike are left out, and so are AE 1200 BC and the Gauls, where marginal and decisive defeats alternate.

| Scenario | Usual | Otherwise |
| --- | --- | --- |
| West Romans' version | six stalemates (1, 3, 4, 7, 11, 12), four marginal defeats | decisive defeat in 6 and 10 |
| Vandals' version | decisive defeat | marginal defeat in 2 |
| Byzantines' version | marginal defeat | stalemate in 1, 7, 9, 12; decisive defeat in 3 and 11 |
| Huns' version | decisive defeat | marginal defeat in 4 (35 objectives) |
| Constantine | marginal victory of the Western Dyarchy | stalemate in 11 |
| Hannibal | marginal defeat of Carthage | decisive defeat in 12 |
| Roman Civil Wars, Senate | stalemate | marginal defeat in 7, 8, 11 and 12 |
| Roman Civil Wars, Egyptians | marginal defeat | stalemate in 11 |

To begin with: the Huns' version with seed 4, the West Romans' with seed 6, AE 1200 BC with seed 2 (the Sea Peoples and the Assyrians level at 14, the Egyptians only at 10).
