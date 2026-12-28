# Hannibal: how the program is judged

> **What these wins do not show.** The author's scenario has five parts. When certain cities fall, the player is to run a batch file that puts other
> events and rules in place, and so the war changes. ToTEngine plays the first part to the end: 74 of the 349 events (74, 77, 66, 59 and 73 in the
> basic version). Everything below, the 24 of 24, the game by hand and the two comparison seats, is won or lost **against the first part only**, not
> against the scenario as its author meant it. Found by the scenario audit on 2026-12-28, after the judgement. When the parts are built, the
> program is judged again, on new seeds.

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

## The program on the five parts, 2026-12-28

Since build `7e96ee7f` a new game of Hannibal goes on to the author's next parts. The orchestrating session gave the program, unchanged, seeds 9401 to
9404: **4 decisive victories in 4, each with all 46 points**. Part 2 began on turns 19, 32, 19 and 19, part 3 on turns 29, 35, 30 and 36. No later part was
seen. The author begins part 4 when *Croton* falls during part 3, and part 5 when *Lilybaeum* falls during part 4 (*read in the events files*); the program
takes Sicily first, and Lilybaeum with it. The original would stay in part 3 in the same way. This is a look and no judgement: four games, on seeds that had been
played before the parts.  The game of seed 3118 plays at commit `bfaf0e1`.

The same four seeds once more on build `4580952c`, where the special resources of the scenario's sixteen grounds give what the rules say (50 of its 102 cities
had wrong yields before): **4 of 4 again, 46 points each**. To watch: `program-seed9402.orders`.

## Second judgement: the parts by the author's events

**Fixed on 2026-12-28, and pushed before any of its seeds was played:**

- What it asks: does the program win the scenario by its points at the deadline, now that the author's next parts follow by his events, the war ends as
  lost when the unit Hannibal dies (from part 2 on), and the sixteen grounds give the right yields? It is **not** the author's road through all five parts; that
  is a separate task with a criterion of its own.
- The program is the one of the first judgement, unchanged. It takes Sicily early, so it is expected to stay in part 3 (that is known from ten earlier looks, and no secret).
- Seat: the Carthaginians. All other seats `original-units-1`. The author's Base version. Engine: commit `a3dc3a50`, merged into this branch.
- Seeds **3401 to 3424**. Nobody has played or looked at any of them.
- The aim is met with **at least 20 victories in 24, 12 of them decisive**. A crash counts as a lost game.
- Three arms on the same seeds: the program, a seat that only ends its turns, the original's AI in our seat.
- Reported with it: on which turn each part began, and which part was the last.
