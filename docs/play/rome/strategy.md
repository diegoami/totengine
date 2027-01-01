# The Fall of Rome as the West Romans: the plan

How to start the scenario and win it in the browser or desktop client: [how-to-start-and-win.md](how-to-start-and-win.md).

We begin with 35 of 100 points, 43 cities and 10,000 gold on turn 0. The count is taken when turn 111 begins: 37 points are a marginal
victory, 42 a decisive one. Who only ends his turns has 6 to 12 points left at the end against `original-units-1`.

By ToTPP's rules, which this scenario's author asks for: stacks do not die as one and attacks do not shrink cities. The plan was
made on an older build without them and needed no change.

**What decides.** Our soldiers beat nobody. But a Diplomat beside a city can buy it, with its garrison, for (its owner's
gold + 1000) / (distance to his capital + 3) x its size, and for half of that if the city was ours once. So gold and
Diplomats are the army.

1. **Sell the empire's buildings**, one a city and turn, those whose upkeep they do not earn. About 15,000 gold in ten turns.
2. **Turn 0: seven Diplomats at once**, one from Durocortorum to Arelate (three points, held by barbarians), the others from
   the cities east of Italy to the Huns.
3. **Buy the Huns' cities** in the first twenty turns, 300 to 1,000 gold each. I had called this the most important thing after the
   money. Measured, it shows no difference: see below.
4. **Peace** with the Francs and Visigoths whenever they offer it, small tributes included. **And off their land:** soldiers within two
   squares of their cities are sent home, and they like us less each time, until they strike. Nobody ends his march there, and who stands
   there when peace is made goes home the same day. The rule cost the old program 15 wins in 48 games. Never touch a Byzantine city before
   the end: they are allies, and as enemies they take everything.
5. **What is lost is bought back** next day or soon, for 50 to 200 gold. The town nearest to it makes the Diplomat.
6. **An empty city with enemies beside it falls by a walk.** What is bought today stands there only tomorrow. So somebody goes in at
   once: a guard who can be spared and arrives today, else a Diplomat.
7. **A dear unit is paid in steps**, a day each: up to the price of a cheaper unit, then change back. 300 instead of 640 gold.
8. **From turn 60 the idle warships lie in the southern ports**, from turn 70 two Diplomats wait for each. From turn 88 all others
   go by land, and some wait already near the cities of friends.
9. **From turn 92 only cities with points are bought. From turn 98 every Diplomat on land marches** to the nearest point that he can still
   reach. An enemy's city he buys at once, for at most 700 gold a point; near a friend's he waits. The last six turns
   sell everything, the walls on the last day.
10. **Turn 110: everybody asks his price first, then the best that the gold buys is bought.** A friend takes the double price without a
    word. At the single price it is war, and war sends our people near his cities home: so only the last city of each friend is
    bought at the single price. Constantinople and Nicomedia cannot be had at any price.

`tools/player/rome.py` is this plan for the skills in `purse.py` and `landwar.py`.

## What carries the wins

Another session played the program with one part left out, on the same twelve seeds each time (5001 to 5012, build `8dc327c7`;
[the table](https://github.com/diegoami/totengine/blob/868483ad/https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md)). No criterion was fixed before, and twelve games show only large differences. The program was the one of then.

| Left out | Won of 12 | Mean points |
| --- | ---: | ---: |
| nothing | 9 | |
| selling buildings | 0 | -24 |
| buying back | 1 | -17 |
| paying in steps | 4 | -13 |
| the last days | 7 | -6 |
| peace | 5 | -6 |
| the Huns' cities early | 8 | -3, no difference shown |

**Money, and buying back with it, carry the plan.** My sentence about the Huns came from a few games by hand and was wrong.

## Two rules this plan uses

- **Steps** (point 7): what is built may be changed after it was paid for, also to something dearer, and the paid shields stay. That is
  the original's own rule, read in its code (not tried in the running program) by another session on 2026-12-27. Only a scenario that
  asks for ToTPP's `NoIncrementalRushBuy` forbids it. This one does not. It is a switch at the top of `rome.py`, `steps`.
- **The double price** (point 10): a friend's city bought at the single price ends the friendship. Units of both sides that stand nearer
  to the other's cities go home at once, and war follows. At the double price nothing happens.

## What changed on 2027-01-01, and what was tried

Since cities are worked as each civilization's turn begins, as in the original, the program lost more cities between turns 15 and 105.
36 practice games for each variant, on used seeds (27101 to 27112, 27201 to 27224):

| Variant | Objectives | Won | Decisive |
| --- | ---: | ---: | ---: |
| the program as it was | 38.7 | 23 | 14 |
| somebody goes into empty cities (6) | 39.6 | 26 | 16 |
| and the new end (8 to 10) | 44.2 | 29 | 26 |
| and one-point cities are bought back between turns 45 and 80 too (5) | 44.1 | 31 | 25 |

Then the rule about troops near a neighbour's cities was found to cost the most ([how](judged.md#why-the-yardstick-fell)). With the
soldiers kept off their land (4) the program won 53 of 60 practice games, without it 49.

The end is what helps: more than chance. Points 5 and 6 may be chance; they are kept because they cost nothing.
Dropped, as they showed no gain: more guards where enemies stand, a Diplomat kept in thin cities, and no dear Hun cities without points.
Before this, the program broke with Byzantium on turn 109 to buy Athens; that is gone.

**What still loses games:** the years from turn 10 to 70. The lost games hold 33 cities on turn 30 instead of 41, and have
4 Diplomats instead of 12. By how fast the gold is spent they cannot be told from the others.

## An older timing experiment

On `fbab9f1d` the ten steps of then were used unchanged for the
[registered judgement](https://github.com/diegoami/totengine-lab/commit/122f6f75bc1e560401852918793d2a9c75081b94). An experiment on seeds
1 to 4 was planned with it: the break with Byzantium on turn 109 against waiting until turn 110. The break is gone since, and with it
the switch `early_war`.
