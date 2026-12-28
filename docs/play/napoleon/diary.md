# Napoléon I by hand: the diary

`Scenario/Napoleon/Napoleon.scn`, version 1.3 of the author's files, France. Learning, so far: **no game has been played yet**, only the first morning looked at. The facts about the scenario are
in [notes.md](notes.md).

## What wins a battle here

Chance to beat one Austrian line regiment (defence 5, 10 points, dug in), reckoned from the rules' tables by `skills.py`, not yet tried on the board. A star is a veteran.

| Attacker | in a town, regiment green | in a town, regiment veteran | in the open |
| --- | ---: | ---: | ---: |
| Régiment de Ligne * | 0 | 0 | 0.06 |
| Infanterie Légère * | 0.01 | 0 | 0.17 |
| Cuirassiers * | 0.02 | 0 | 0.98 |
| Lanciers * | 0.13 | 0.03 | 0.97 |
| Garde Impériale * | 0.77 | 0.22 | 1.00 |
| 6-pounder shell * | 0.51 | 0.19 | 0.87 |
| 8-pounder shell * (green 0.40) | 0.79 | 0.41 | 0.98 |
| 12-pounder shell * | 0.98 | 0.80 | 1.00 |

So before the first game I expect: **the infantry only holds and walks in; guns take the towns; cavalry kills what stands in the open; the Guard is for the last man in a town.** Walls do not count for
French infantry, the Guard and the shells (flag 64), but it helps the infantry nothing. "In the open" is grass, dug in.
