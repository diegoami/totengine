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
