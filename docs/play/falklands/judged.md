# The program for the Falklands: how it is judged

`tools/player/falklands.py` (the plan) on `tools/player/skills.py` (what it can do in any scenario).

**Criterion, written before the games were played.** Seeds 1001 to 1024, never run before, against
`original-units-1`; each game played straight through once, nothing taken back, the program as committed with this text. Good
is a victory (decisive or marginal, by the scenario's thresholds) in at least 20 of 24. A crash is a loss. If it fails, the
lost games are read, the program is changed, and the next judgement takes new seeds.

Development used seeds 2 to 21, played many times. They say nothing about how good it is.

## Result, 2026-12-27

**24 victories in 24 games, all decisive.** Criterion met. The same seeds with a seat that only ends its turns: 24
Decisive Defeats. Lines per game: `judged-1001.jsonl`; one game to watch: `program-seed1001.orders`.

In 10 games all three cities stood at the end, in 10 two, in 4 only one: the program does not protect small cities,
and by these thresholds it need not.

What made the difference during development was not a number but three things the first version could not do: march
artillery with an escort by land when the first blow had not been enough; bring carriers nearer; keep a Helicopter in
reach of a city that the Fighters empty each turn.

The skills under the program changed after this judgement (moves in fragments, war on land). Development seeds 2 to 5 were
played again with them: four decisive victories. That is a check, not a new judgement.

## Again, after the original's AI changed (2026-12-27)

The AI of the other seat now remembers who has noticed a unit, as the original does, and plays other games. The program as it
was: seeds 1001 to 1024 24 of 24 (23 decisive, one marginal), fresh seeds 8001 to 8024 23 of 24 (21 decisive, two marginal;
8014 a decisive defeat). `program-seed1001.orders` is the game on the new build; `judged-1001.jsonl` holds the first judgement.

## The two seeds that were lost outside, played again (2026-12-27)

The orchestrator's checks lost seed 7003 on the first build and seed 8014 after the AI changed. With today's skills on main
`1f28d4d`, seeds 7001 to 7008 and 8009 to 8016 were played once: 16 victories in 16, 14 decisive, 7003 a marginal and 8014 a
decisive one. Skills and AI both changed since, so the lost games themselves cannot be seen again on this build, and I do
not know what lost them. These seeds had been looked at, so this is a check and not a judgement.

## On the engine of 2026-12-28

**Fixed before its games were played, and pushed:**

- Seeds **10001 to 10024**. The aim is met with **at least 20 victories in 24**, marginal or decisive.
- All other seats `original-units-1`. The engine is `2019d893`, merged into this branch: the player moves first, people are counted when a game begins, ships of all roles go by
  the original's AI.
- Three arms on the same seeds: the program, a seat that only ends its turns, the original's AI in our seat.
- A crash or a hang counts as a lost game. The program is not changed between the first and the last seed. Nobody has played or looked at any of these seeds.
- The program is unchanged. Seeds 1 to 4 were played once on this engine as a trial: four decisive victories.

**Played on 2026-12-28** from a frozen checkout of commit `81a3d6e`: **24 victories in 24, all decisive. Criterion met.** All nine points in 19 games, six in 5.

| In the British seat, seeds 10001 to 10024 | Victories | |
| --- | ---: | --- |
| **the program** | **24 of 24** | all decisive |
| the original's AI | 12 of 24 | 7 decisive and 2 marginal by the scenario's count, 3 by conquest; 4 marginal and 8 decisive defeats |
| nobody (only ends its turns) | 0 of 24 | all decisive defeats |

Three of the AI's games (10018, 10020, 10024) ended after 8 rounds with nobody but the British alive; the bench gives no verdict there, and I count them as victories. And the scenario counts only
what *Argentina* holds: in six of the AI's decisive victories (10001, 10002, 10009, 10013, 10014, 10017) the British hold none of the points either, but a third nation (civ 7) that was not there
at the start. That is the scenario's own verdict, though a person would hardly call it a victory. So the program is clearly better than the original's AI here, but this scenario is one that
the AI can win too.

Lines per game: `judged-10001.jsonl`, `original-ai-10001.jsonl`, `idle-10001.jsonl`.

## On the engine of 31 December 2026, for playing together

Fresh seeds **10101 to 10112**, the program as it is in the tree, all other seats `original-units-1`, Deity (the file's level), Villages Only: **12
decisive victories in 12 games** (`judged-10101.jsonl`). The scenario was downloaded from the Scenario League ("The Falklands War v2.1").
With its day begun anew at a chance moment of each turn (seeds 10201 to 10203): 3 decisive victories in 3 games.
Played through the client with a yes to every proposal, seed 10101 is the program's own game: 766 of 766 orders, the same board at the end.
