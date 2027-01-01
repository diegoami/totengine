# The Fall of Rome program: how it is judged

Written before the games were played, 2026-12-27. The program is `tools/player/rome.py` as in the commit that adds this
file. It sees what the seat sees, plays straight on and never goes back.

- **Games:** seeds 2001 to 2024, none of them ever used before. Opponents `original-units-1` in all other seats.
- **Victory:** what the scenario itself says at its deadline, marginal (37 points) or decisive (42).
- **Criterion:** at least **18 victories in 24**. A crash is a lost game.
- **Control:** the same seeds with a seat that only ends its turns.
- If it fails, the lost games are read, the program is changed, and the next judgement takes new seeds.

Development used seeds 1 to 16 and one test game with seed 77. Seeds 1 to 11 were played many times while the program was
changed, 12 to 16 once. They say nothing about how good it is.

**Which rules.** By the original's rules, without ToTPP's, which this scenario's author asks for, and on the build before main
`1f28d4d`, whose computer player differs. So this run judges the program on that build only. The scenario counts as won when a
program has been judged on the rules it asks for. This paragraph was added after the first four games were known.

## Result, 2026-12-27

**23 victories in 24 games: 16 decisive, 7 marginal, one stalemate** (seed 2001, 34 points). Criterion met. Points from 34 to
48, median 42.5. The same seeds with a seat that only ends its turns: 24 Decisive Defeats, 3 to 18 points, median 8.5.

Lines per game: `judged-2001.jsonl` and `idle-2001.jsonl`. One game to watch: `program-seed2004.orders`, 48 points, at commit `c6f2496` of the branch `claude/play-to-win`. The orders of
seeds 2002 and 2004 were given again to a new game each and ended on the same board. They fit the build they were played
on (this branch before main `1f28d4d` was merged) and no later one, because the computer players move differently there.

Not done: the third arm, the original's AI in our seat, on these seeds.

What this does not show: that the program wins by ToTPP's rules, which the scenario asks for, or against the computer player
on main. For both it will be judged again on new seeds.

## Outside check (old build, without ToTPP's rules)

Played by the orchestrating session, not by me, on commit `33e7b80d`: seeds 9001 to 9012, **11 victories in 12, all decisive** (51,
43, 47, 52, 45, 48, 47, 43, 44, 44, 45 points), and one stalemate with 36 (seed 9012). With the judgement above that is 34 of 36.

# Second judgement: by the rules the scenario asks for

Written before the games were played, 2026-12-28. The engine is `87cea4d` merged into this branch (the same files as main `998ce62`, merged while the games ran): main's computer player, and
ToTPP's rules on, as `Rules.txt` asks: only the beaten unit dies, attacks do not shrink cities, roads and railroads carry three
and five squares a move. The plan is the one judged above; only its reckoning of roads and railroads was mended.

- **Games:** seeds 4001 to 4024, none of them ever used before. Opponents `original-units-1` in all other seats.
- **Criterion:** at least **18 victories in 24**, marginal (37) or decisive (42). A crash is a lost game.
- **Controls on the same seeds:** a seat that only ends its turns; and the original's AI (`original-units-1`) in our seat.
- Development on these rules: seeds 1 to 12, played once each. Seeds 2 and 6 were lost (29 points each).

## Result, 2026-12-28

| In West Rome's seat, seeds 4001 to 4024 | victories | points, lowest to highest | median |
|---|---|---|---|
| **the program** | **21 of 24** (12 decisive, 9 marginal) | 32 to 54 | 41.5 |
| the original's AI | 4 of 24 (2 decisive, 2 marginal) | 6 to 44 | 31.5 |
| only ending turns | 0 of 24 (all decisive defeats) | 3 to 17 | 6.5 |

**Criterion met.** On the same seed the program ends with more points than the original's AI in 22 of 24 games. The three games not won are stalemates: seeds 4005 (36 points), 4021 (32) and 4023 (35).

Lines per game: `judged-4001.jsonl`, `idle-4001.jsonl`, `original-ai-4001.jsonl` (civ 1 is West Rome; `verdict` 0 is a decisive
victory, 4 a decisive defeat). One game to watch:
seed 4017, 54 points, recorded at commit `b095a9d1`. The orders of seeds 4001 and 4017 were given again and ended on the same boards.
The file names build `c6f2496`; the seat had one line more by then (`ways`), which was committed after the build, the engine is the same.

Not shown: how a person fares with the plan. Nobody has won this scenario by hand here.

## The same games once more, 2026-12-28

A rule of ToTEngine's was put right: when a person's city completes a unit, the shields left over are dropped, as in the
original. The program is unchanged. Played by the orchestrating session on build `6cc9c981`, seeds 4001 to 4024 again: **19 victories in
24, 15 of them decisive**, 4 stalemates, one marginal defeat (seed 4017, 28 points); 28 to 51 points, median 43.5. The seeds were known by
then, so this says that the program still meets its criterion, and is no new judgement. Lines per game: `again-4001.jsonl`. Its best game was seed 4019, 51 points.

Outside check before that change, on seeds nobody had used, 9101 to 9112: **9 victories in 12** (5 decisive: 44, 46, 45, 46, 46; 4 marginal: 41,
40, 39, 39), two stalemates (32, 35) and one marginal defeat (31).

Once more on build `b437bc11`, where the original's AI orders the unusual land types too and the barbarians have their limit: **21 victories in 24, 13 of
them decisive**, 2 stalemates, one marginal defeat; 30 to 50 points, median 42.0. Again the same seeds, so no new judgement. Lines per game:
`again-b437bc11.jsonl`. Its best game was seed 4024, 50 points.

And on build `202235a2`, where barbarian cities pay no taxes: **21 victories in 24, 16 of them decisive**, one stalemate, two decisive defeats; 19 to 52
points, median 43.0. The same seeds again. Lines per game: `again-202235a2.jsonl`. Its best game was seed 4009, 52 points.

And on build `4d5b8244`, where the original's AI orders land units that carry others: **19 victories in 24, 14 of them decisive**, 3 stalemates, two decisive
defeats; 17 to 49 points, median 42.5. The same seeds again. Lines per game: `again-4d5b8244.jsonl`. The game to watch is now `program-seed4021.orders`, 49 points.

# On the engine of 2026-12-28

**Fixed before its games were played, and pushed:**

- Seeds **5001 to 5024**. The aim is met with **at least 18 victories in 24**, marginal (37 points) or decisive (42).
- All other seats `original-units-1`. The engine is `2019d893`, merged into this branch: the player moves first, people are counted when a game begins, ships of all roles go by
  the original's AI.
- Three arms on the same seeds: the program, a seat that only ends its turns, the original's AI in our seat.
- A crash or a hang counts as a lost game. The program is not changed between the first and the last seed. Nobody has played or looked at any of these seeds.
- The program is unchanged. It never uses Scouts, who cannot attack on land any more by their Submarine flag (looked at in two games). Seeds 3 and 4 were played once on this engine as a
  trial: a stalemate (34 points) and a marginal victory (39).

**Played on 2026-12-28** from a frozen checkout of commit `81a3d6e`:

| In West Rome's seat, seeds 5001 to 5024 | victories | points, lowest to highest | median |
|---|---|---|---|
| **the program** | **23 of 24** (19 decisive, 4 marginal) | 35 to 55 | 45 |
| the original's AI | 2 of 24 (both marginal: 5015 and 5019) | 12 to 40 | 30.5 |
| only ending turns | 0 of 24 (all decisive defeats) | 3 to 22 | 8 |

**Criterion met.** The one game not won is seed 5008, a stalemate with 35 points (37 are a victory). On the same seed the program ends with more points than the original's AI in 23 of 24 games. No crash.

Lines per game: `judged-5001.jsonl`, `idle-5001.jsonl`, `original-ai-5001.jsonl` (civ 1 is West Rome).

## Partial replication on fbab9f1d

[Pre-registration](https://github.com/diegoami/totengine-lab/commit/122f6f75bc1e560401852918793d2a9c75081b94)
set 18 wins in 24 games on seeds 20001–20024. The owner ended the run early.
**No pass or fail for the full series.** No player changes, retries or new hand games.
Default ToTPP rules, West Romans in seat 1, all other seats `original-units-1`.

| West Rome | Games | Wins | Decisive | Marginal | Mean | Range |
|---|---:|---:|---:|---:|---:|---:|
| rome.py, 20001–20019 | 19 | 16 | 8 | 8 | 40.4 | 30–48 |
| builtin-2, experiment 03, caf8dbe1, 1–12 | 12 | 0 | 0 | 0 | 17.3 | up to 27 |

Stalemates on 20006 and 20015 (36 each), marginal defeat on 20009 (30).
[Diary and review](diary.md#review-of-the-final-turn). Median 40. No crash or hang observed.
20020–20023 were interrupted, 20024 unplayed. Retire 20001–20024.
The historical baseline differs in engine and seeds. The three paired controls were not run.
[Raw games](https://github.com/diegoami/totengine-lab/tree/play/rome-west-20001/results/05-west-rome).

Both recorded boards matched in replay. With the scenario installed under `CIVTOT_HOME`,
keep these orders and use the binaries built from fbab9f1d.

```sh
python3 tools/player/seat.py replay docs/play/rome/program-seed20001.orders
python3 tools/player/seat.py replay docs/play/rome/program-seed20006.orders
target/release/totplay --replay=docs/play/rome/program-seed20001.orders --film
```

## Before playing together, 2026-12-31

A check whether the unchanged program still plays decently, not a judgement: no criterion was written down before, and no control arms were run. Frozen at `7cac5637`,
seeds **26101 to 26112**, which nobody had used, all other seats `original-units-1`, the scenario's own settings as the clients begin it.

**10 victories in 12** (5 decisive, 5 marginal), two stalemates: seeds 26105 (32 points) and 26112 (34). Points 32 to 52, median 41. No crash, no hang.
Lines per game: `judged-26101.jsonl`. Twelve games are few: this fits any true rate from about 52 to 98 %.

**With somebody who interrupts it** (`tools/player/disturbed.py`, the same build, seeds 26301 to 26306). No judgement, a check that nothing breaks:

| | Won | Points by seed |
| --- | --- | --- |
| nobody interrupts | 6 of 6 | 49, 39, 40, 47, 46, 39 |
| its day begins anew once a day, at a chance moment | 5 of 5 | 42, 48, 48, 44, 48 |
| one order in thirty is refused, and nothing is done instead | 1 of 3 | 34, 35, 41 |
| every eighth day it has forgotten all days before | 1 of 1 | 48 |

Beginning anew does it no harm that these few games show. Refusals without a better order of one's own do. Two games are missing: the engine stopped in both by a fault
of its own, a remembered city that is no more (`a_remembered_objective_may_be_gone`), mended since.

# The first city turn: does the program need a change?

Written before the first of these games, 2026-12-31. New games work each civilization's cities as its turn begins (correction
1099511627776, 2^40); all figures above hold for the older order. This is a comparison, not a new judgement of the program.

- **Games:** seeds 27201 to 27224, never used before, each played twice by the same build: with the correction and without.
  `rome.py` in seat 1, `original-units-1` in the others, ToTPP's rules as the scenario asks.
- **Measure:** the objectives of West Rome at the deadline, by the paired sign-flip test on the 24 pairs (`character_judge.chance`,
  two-sided). Under 0.05 the program is said to do worse, or better, in the new order. Wins and decisive wins are given as counts.
- **Not mixed in:** the 12 pairs that raised the question, seeds 27101 to 27112: 9 wins without and 8 with it, 7 and 1 of them
  decisive, 40.5 and 38.6 objectives, chance 0.58.

## Result, 2026-12-31

| 24 pairs, 27201 to 27224 | Objectives | Won | Decisive |
|---|---:|---:|---:|
| Without the correction (the old order) | 42.29 | 22 | 11 |
| With it | 39.29 | 15 | 9 |

**The criterion is not met:** 3.0 objectives fewer, chance alone 0.097. By the rule above the program is not said to do worse.

Not planned, seen afterwards: seven seeds were won only without the correction and none only with it (exact paired test, 0.016).
Together with the 12 earlier pairs, which also ended lower on average, this makes a real loss likely, and it is no proof.

**Where it falls behind** (means of the same games, read afterwards):

| As the turn begins | Points, old / new | Cities | Gold | Envoys |
|---|---|---|---|---|
| 5 | 36.4 / 36.7 | 37.8 / 37.2 | 6,658 / 8,230 | 13.1 / 13.2 |
| 15 | 38.4 / 38.4 | 41.2 / 40.1 | 1,482 / 1,763 | 14.5 / 14.5 |
| 45 | 38.4 / 37.5 | 40.7 / 38.6 | 1,033 / 1,178 | 14.1 / 14.4 |
| 75 | 37.6 / 35.9 | 37.7 / 34.3 | 3,393 / 2,532 | 17.6 / 14.4 |
| 95 | 37.1 / 34.2 | 36.4 / 32.2 | 2,082 / 1,411 | 30.7 / 23.4 |
| 110 | 41.0 / 37.2 | 38.3 / 33.2 | 4,437 / 3,683 | 30.8 / 21.1 |

- **Not the opening:** to turn 15 the points are the same and there is more gold.
- **Not the last days:** from the start of turn 105 to the deadline the program gains as much, 4.8 and 5.2 points. No count of days in
  `rome.py` was found that is off by one.
- **The long middle:** from turn 15 to 105 it loses 27.9 cities to others instead of 22.4, bought ones reckoned in. From about
  turn 50 fewer cities bring less gold and fewer envoys. Why cities fall more often is not known.

Build `f1030756` with the correction switched off in one arm. Lines per game: `first-city-turn-27201.jsonl`.

# The program for the new order of cities

Written before the first of these games, 2027-01-01. Two things in `rome.py` are new: somebody goes into a city that stands empty with
enemies beside it, and the last twenty turns are played anew ([the plan](strategy.md)). They were practised on 36 used seeds, 27101 to
27112 and 27201 to 27224; those games are no proof.

- **Games:** seeds 27301 to 27324, never used before, each played three times by the same build, `original-units-1` in the other seats,
  ToTPP's rules as the scenario asks:
  1. the new program, cities worked as each turn begins (the correction 2^40, on in new games);
  2. the old program (`2203a013`), the same order;
  3. the old program, the old order: the yardstick.
- **The new program is better than the old** if it holds more objectives at the deadline in arm 1 than in arm 2, by the paired sign-flip test
  on the 24 pairs (`character_judge.chance`, two-sided) under 0.05.
- **It is as good as it was before the order changed** if arm 1 wins at least as many games as arm 3 and at least 21 of 24.
- Crashes and hangs count as lost. Nothing is changed in the program between these games, and no game is left out.

## Result, 2027-01-01

| 24 seeds, 27301 to 27324 | Objectives | Won | Decisive |
|---|---:|---:|---:|
| 1. The new program, cities as each turn begins | 41.46 | 18 | 14 |
| 2. The old program, the same order | 36.92 | 12 | 5 |
| 3. The old program, the old order | 38.25 | 12 | 6 |

- **The new program is better than the old:** 4.5 objectives more, chance alone 0.047. Ten seeds only it won, four only the old one.
- **The second criterion is not met:** it wins more games than the yardstick, 18 against 12, but not the 21 that were asked.
  Lost: 27304, 27311, 27312, 27315, 27320 and 27322. No crash, no hang.

Lines per game: `new-program-27301.jsonl`. Build `4d95aed0`, with the correction switched off in arm 3.

## Why the yardstick fell

On 27201 to 27224 the old program in the old order had won 22 of 24 on build `f1030756`, and on today's it won 18 of the same. One thing alone
differs in play between the builds: the original's AI now speaks of troops near its cities, as the original does (correction 2^41). Without
that rule the boards of both builds are the same. Over 48 seeds, 27201 to 27224 and 27301 to 27324, old program, old order:

| | Objectives | Won |
|---|---:|---:|
| without the rule | 43.1 | 45 |
| with it | 38.7 | 30 |

Chance alone 0.0003. In the two lost games that were read, the Francs make peace on the first turn, and an army of ours stays in a field beside their city. They send it
home twice, like us less for it, and strike on turn 6 or 10. That is no fault of the engine: the program was impolite.

# The program that keeps off its neighbours' land

Written before the first of these games, 2027-01-01. Nobody of ours ends his march on the land about a city of those who keep a treaty with us,
and who stands there goes home. Practised on 60 used seeds (27101 to 27112, 27201 to 27224, 27301 to 27324): 53 won, the program judged above 49.

- **Games:** seeds 27401 to 27424, never used before, each played twice by the same build in the order of new games, all else as above: by this program
  and by the old one (`2203a013`).
- **It has reached the aim** if it wins at least 21 of 24.
- **It is better than the old one** if it holds more objectives, by the paired sign-flip test, two-sided, under 0.05.
- Crashes and hangs count as lost. Nothing is changed between the games, and none is left out.

## Result, 2027-01-01

| 24 seeds, 27401 to 27424 | Objectives | Won | Decisive |
|---|---:|---:|---:|
| This program | 45.08 | 21 | 19 |
| The old one | 35.88 | 14 | 7 |

- **The aim is reached:** 21 of 24, exactly what was asked. True rates from 68 to 97 % fit that.
- **Better than the old program:** 9.2 objectives more, chance alone 0.00002. Eight seeds only it won, one only the old one.

Lost: 27410 (31 points), 27418 (22) and 27420 (32). No crash, no hang. Lines per game: `judged-27401.jsonl`. Engine `4d95aed0`, program
`637a7955`.
