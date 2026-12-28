# Napoléon I by hand: the diary

`Scenario/Napoleon/Napoleon.scn`, version 1.3 of the author's files, France. The facts about the scenario are in [notes.md](notes.md).
**No game has been finished yet.** What follows is a learning game, in which going back is allowed (it has not been needed), up to turn 7.

## What wins a battle here

Chance to beat one Austrian line regiment (defence 5, 10 points, dug in), reckoned from the rules' tables by `skills.py`. On the board it held so far: on turn 2 all 13 shells at stacks in the open won. After that it was 3 of 7, and 0 of 3 against Archduke Charles. A star is a veteran.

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

## The learning game, seed 1, turns 1 to 7

| Turn | What happened |
| ---: | --- |
| 1, August 1805 | Sold a building in each town: 4,060 francs in one day, and the upkeep fell from 471 to 387. Taxes 7, luxuries 3. **Stuttgart, Frankfurt, Verona and Nürnberg taken on the first day**: one or two units in each, mostly militia. |
| 2 | Austria attacks with all it has, 17 times, and takes nothing; seven regiments of mine die in Verona and Stuttgart. Its men stand in the open afterwards: **15 of them shot and ridden down in one day.** |
| 3, October | **Ulm, Venezia, München.** Firenze lost, for I had left it empty. |
| 4, winter | Archduke Charles killed in the open. Firenze again, Trieste, Ratisbon. |
| 5 | Innsbruck. The march on Wien and Prag begins, too late. |
| 6, 7 | Winter: a march of four squares takes two months, and men outside a town lose a tenth to a third of their strength each month. The first Russians. Four regiments are gone on the march to Wien, probably into Russians they did not see. |

After seven months: 58 towns, 125 units, 18 lost by the scenario's own count, 3,179 francs after buying nine guns. Prag and Wien are not taken, so Austria makes no peace.

### What I learned

1. **Sell at once.** Schools, universities, banks, churches, theatres, and the fortifications of towns in the interior brought 4,060, 3,960 and 2,640 francs in the first three months; taxes less upkeep bring a few hundred a month. With taxes at 7
   and luxuries at 3 there was no lasting disorder at home.
2. **The money can only become guns in Paris, Toulouse and Lyon** (Cannon Foundry), and regiments in nine towns with a Recruitment Center. Order today, pay next month: an empty box costs 3,200 for a gun, Paris with
   its month's work 900.
3. **Strike on the first day.** From (77,63) the guns can still shoot at Stuttgart, from (79,57) at Frankfurt, from (82,80) at Verona. Whoever takes a town sleeps in it.
4. **Never leave a gun its last half march outside a town**, and no town empty, not even far behind.
5. **One battle costs one unit, in the open too, for both sides**: the scenario's Rules say `NoStackKills, 1` (looked up by the session that keeps the notes, after I had seen it on the board).
6. **Prag and Wien must fall before turn 4.** From Nürnberg to Prag it is five and a half marches in summer, from München to Wien six. By the notes Wien had two units and Prag three on turn 1; I did not see either
   town before turn 6, when Prag had two. So a part of the army should have marched there on turns 2 and 3. That is a plan, not yet tried.
7. A gap in the scenario's script: the finance minister builds sold Recruitment Centers, dockyards and constabularies again for half of what their sale brings. Selling them every month would make money from nothing.
   I do not use it. By the author's script it would be so in the original too (read, not tried there).
