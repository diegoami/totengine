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

Lines per game: `judged-2001.jsonl` and `idle-2001.jsonl`. One game to watch: `program-seed2004.orders`, 48 points. The orders of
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
