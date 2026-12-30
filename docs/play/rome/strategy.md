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
4. **Peace** with the Francs and Visigoths whenever they offer it, small tributes included. Never touch a Byzantine city before
   the end: they are allies, and as enemies they take everything.
5. **What is lost is bought back** next day or soon, for 50 to 200 gold. The town nearest to it makes the Diplomat. Three
   points are always worth it; one point is not between turn 45 and 80, it would only be lost again.
6. **A dear unit is paid in steps**, a day each: up to the price of a cheaper unit, then change back. 300 instead of 640 gold.
7. **From turn 60 the idle warships lie in the southern ports**, from turn 70 two Diplomats wait for each.
8. **The last six turns sell everything**, the walls on the last day.
9. **Turn 109: one ship buys Athens.** That is war with Byzantium, and war sends all our people near his cities home, so the
   other ships must still be at sea.
10. **Turn 110: buy all that can be reached**, the cheapest points first. Nobody has the time to take it back.

`tools/player/rome.py` is this plan for the skills in `purse.py` and `landwar.py`.

## What carries the wins

Another session played the program with one part left out, on the same twelve seeds each time (5001 to 5012, build `8dc327c7`;
[the table](https://github.com/diegoami/totengine/blob/868483ad/https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md)). No criterion was fixed before, and twelve games show only large differences.

| Left out | Won of 12 | Mean points |
| --- | ---: | ---: |
| nothing | 9 | |
| selling buildings (1, 8) | 0 | -24 |
| buying back (5) | 1 | -17 |
| paying in steps (6) | 4 | -13 |
| the last days (7 to 10) | 7 | -6 |
| peace (4) | 5 | -6 |
| the Huns' cities early (3) | 8 | -3, no difference shown |

**Money, and buying back with it, carry the plan.** My sentence about the Huns came from a few games by hand and was wrong.

## Two rules this plan uses

Both are the original's own rules, read in its code (not tried in the running program) by another session on 2026-12-27.

- `steps` (point 6): what is built may be changed after it was paid for, also to something dearer, and the paid shields stay.
  Only a scenario that asks for ToTPP's `NoIncrementalRushBuy` forbids it. This one does not.
- `early_war` (point 9): an ally's city bought at the single price ends the alliance. Units of both sides that stand nearer to
  the other's cities go home at once, and war follows.

Both are switches at the top of `rome.py`, for scenarios where it is otherwise.

**Not used yet:** at the *double* price there is no incident: no war, and nobody goes home. For a cheap ally's city, or while
many Diplomats stand in his land, that may be worth more than a war a day early.

## Current-engine check and a timing experiment

On `fbab9f1d`, use the ten steps above unchanged for the
[registered judgement](https://github.com/diegoami/totengine-lab/commit/122f6f75bc1e560401852918793d2a9c75081b94).
Keep the same three controls on seeds 20001–20024, including the general player from experiment 03.

For practice on seeds 1–4, compare step 9 with waiting until turn 110.
Set only `player.rule["early_war"] = False` immediately after constructing the Rome player.
This skips the turn 109 Byzantine opening when other ships are coming. The last turn still opens
with an attempt to buy from Byzantium. Waiting might save a town overnight, but could also send
the other buyers home with no time to return. Compare final points in pairs and check whether
the opening actually changed. These four pairs cannot establish a better win rate.
