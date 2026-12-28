# Hannibal: how the program is judged

**Fixed before the judgement** (2026-12-28), and pushed before any of its seeds was played:

- Seat: the Carthaginians. All other seats: `original-units-1`. ToTPP's rules, as the scenario asks.
- Seeds **3101 to 3124**. Nobody has played or looked at any of them.
- The program meets its aim with **at least 20 victories in 24, 12 of them decisive** (40 of 46 points are a marginal victory, 45 a decisive one).
- Three arms on the same seeds: the program, a seat that only ends its turns, and the original's AI in our seat.
- A crash counts as a lost game. The program is not changed between the first and the last seed.
- It is played on main, once the change of the original's unit AI for land types of roles 2 to 4 is there.

Development used seeds 31 to 37 only. Those games say nothing about how often it wins: the program was changed after looking at them.

## The judgement, 2026-12-28

Played on the engine of commit `b437bc11` (my checkout was `bfaf0e1`, which adds only my own files). The program is the one the criterion was written for; the
switches to leave a part out were added in between, and they were off.

| In the Carthaginian seat | Won | Decisive | Points | Median |
| --- | ---: | ---: | --- | ---: |
| **the program** | **24 of 24** | 23 | 46 of 46 in 23 games, 44 in one (seed 3123) | 46 |
| the original's AI | 0 of 24, all marginal defeats | 0 | 16 to 22 | 18 |
| nobody (only ends its turns) | 0 of 24, all decisive defeats | 0 | 10 to 12 | 12 |

**The criterion is met.** No game crashed. A game takes about twelve minutes here, four at a time.

Lines per game: `judged-3101.jsonl`, `original-ai-3101.jsonl`, `idle-3101.jsonl`. To watch: `program-seed3118.orders`, 46 points, 35,893 orders (the game
by hand has 98,285), at commit `bfaf0e1` of the branch `claude/play-to-win`.

After the judgement a rule was put right (`202235a2`: barbarian cities pay no taxes). The orders of seed 3118 given to that build end on the same board, 46 points.
That is one game of the 24; the others were not tried.

## Outside check, 2026-12-28

Played by the orchestrating session on build `202235a2`, seeds 9401 to 9404, which nobody had used: **4 victories in 4**, 46, 44, 46 and 46 points. The recorded
game of seed 3118 was given again there too and ended on its board.
