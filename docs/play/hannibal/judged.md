# Hannibal: how the program is judged

> (This note is about the first judgement and the games before it. The second judgement, further down, was played with the parts.)
>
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

**Played on 2026-12-28**, from a frozen checkout of commit `f572cf8`:

| In the Carthaginian seat | Won | Decisive | Points | Median |
| --- | ---: | ---: | --- | ---: |
| **the program** | **23 of 24** | 22 | 46 in 17 games, 45 in 5, 40 in one (seed 3410) | 46 |
| the original's AI | 0 of 24 | 0 | 15 to 23 | 18 |
| nobody (only ends its turns) | 0 of 24, all decisive defeats | 0 | 11 or 12 | 12 |

**The criterion is met.** The lost game is seed 3418: Gallic warriors killed Hannibal on his way over the Alps on turn 29, five turns after part 2 had begun, and the author's event ended
the war. The program treats him like any other soldier, so this can happen again. No game crashed or hung.

The original's AI: 20 marginal defeats, one decisive defeat (seed 3406), and three games that an event ended before the deadline (seeds 3416, 3417 and 3420, after 91, 170 and 161
rounds). The bench does not say which event; most likely Hannibal's death. The points of these three are those of their last day.

**The parts:** part 2 began in 24 games of 24, on turns 18 to 42 (median 21.5); part 3 in 20, on turns 32 to 118 (median 36.5). No game went further. Seeds without part 3: 3402, 3405, 3418, 3419.
So this is a victory by points at the deadline, not by the author's road; for that see [road.md](road.md).

Lines per game: `judged-3401.jsonl`, `original-ai-3401.jsonl`, `idle-3401.jsonl`.

**A known fault, left as judged:** a man aboard a ship beside a town can be counted as an attacker; the engine refuses the order and the program gives it again without end. It hung two
practice games of the road program, which is mended (`sure` in `hannibal_road.py`). It did not happen in these 24.
