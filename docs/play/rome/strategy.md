# The Fall of Rome as the West Romans: the plan

We begin with 35 of 100 points, 43 cities and 10,000 gold on turn 0. The count is taken when turn 111 begins: 37 points are a marginal
victory, 42 a decisive one. Who only ends his turns has 6 to 12 points left at the end against `original-units-1`.

By the original's rules, without ToTPP's, which this scenario's author asks for: with those, stacks do not die as one and
attacks do not shrink cities, and this plan has to be tried again.

**What decides.** Our soldiers beat nobody. But a Diplomat beside a city can buy it, with its garrison, for (its owner's
gold + 1000) / (distance to his capital + 3) x its size, and for half of that if the city was ours once. So gold and
Diplomats are the army.

1. **Sell the empire's buildings**, one a city and turn, those whose upkeep they do not earn. About 15,000 gold in ten turns.
2. **Turn 0: seven Diplomats at once**, one from Durocortorum to Arelate (three points, held by barbarians), the others from
   the cities east of Italy to the Huns.
3. **Buy the Huns' cities** in the first twenty turns, 300 to 1,000 gold each. When this fails, they overrun Italy by turn 60 and
   the game is lost. This is the most important thing after the money.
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

## Two rules this plan uses

Both are the original's own rules, read in its code (not tried in the running program) by another session on 2026-12-27.

- `steps` (point 6): what is built may be changed after it was paid for, also to something dearer, and the paid shields stay.
  Only a scenario that asks for ToTPP's `NoIncrementalRushBuy` forbids it. This one does not.
- `early_war` (point 9): an ally's city bought at the single price ends the alliance. Units of both sides that stand nearer to
  the other's cities go home at once, and war follows.

Both are switches at the top of `rome.py`, for scenarios where it is otherwise.

**Not used yet:** at the *double* price there is no incident: no war, and nobody goes home. For a cheap ally's city, or while
many Diplomats stand in his land, that may be worth more than a war a day early.
