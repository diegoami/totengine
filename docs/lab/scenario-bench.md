# The scenario bench

How the computer players do in five scenarios when nobody plays: the Fall of Rome in all seven versions, AE 1200 BC (the Bronze Age), Hannibal, Roman Civil Wars and Constantine. Everything here is an *engine run*; the original game was not run.

> **No figures yet.** Until the repair of row 9 is on `main`, every computer player can choose a remark line of `Rules.txt` as a unit to build and never finish it. Games from before it show that fault, not the bots. The bench is played once, after it.
> Figures of row 32's earlier messages come from such games and do not count.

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
- **Two line-ups** are compared seed by seed. *Chance alone* is how often a mean difference at least as large comes about when in each pair the two could as well be swapped (all 4,096 ways at 12 seeds). *95 in 100* is a bootstrap interval of the mean. **Sure** is below 0.01, **likely** below 0.05. The bench asks 28 such questions, so one "likely" among them may be chance.
- The same seed does not play a similar game under another line-up. The pairs only make the comparison fair.
- The versions of the Fall of Rome are one world with other goals, so their all-original games are not seven independent samples. The Hun, Vandal and Visigoth files play the same game.
- **Worth watching**: the closest finish between the two leaders, the seed in which the seat was furthest from its median, and the one in which it went up and down most. To watch one, type the seed on the setup screen, open the scenario and choose the same bots.

## The tables

To come, from `report`.
