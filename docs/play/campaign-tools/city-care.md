# City care for custom players

`tools/player/city_care.py` adds optional orders to a custom player using the normal seat. The existing programs can call it after their moves and captures, before ending the turn. Keep a single `CityCare` object for the game so it can remember newly acquired towns.

```python
from city_care import CityCare

care = CityCare(fixes=("support", "citizens"), food_rows=20)

# Inside the existing strategy loop, after the player makes its other orders:
care.apply(player)
player.end_turn()
```

| Change | Behavior | What to check in a trial |
| --- | --- | --- |
| `support` | Rehome military units at towns they already occupy when their old home shows a shield deficit. Allow for one paid shield at the new home and leave a buffer there. Use `support_at_zero=True` only for a separate preventive trial. | Count unit losses, net shields, and affected home towns after the next turn. For a revolution, measure again under the new government. |
| `citizens` | Try a local entertainer for an active riot, accepting the edit when it clears disorder and preserves food and shields. `slow_growth=True` also reviews cities within two collections of a full box and with no happiness margin. Set the actual `food_rows` and optionally restrict prevention with `growth_cities={(55, 83)}`. | Count city-turns in disorder and compare food, growth, shields, and units. A city with a full box may still grow. Check the marginal citizen and undo a temporary assignment once it is safe. |
| `garrisons` | Prioritize named towns, recent captures, and visible land approaches. Move same-turn reinforcements from towns with spare infantry. Fortify, then start or fund infantry or walls within the gold reserve. | Check the garrison and surrounding towns before the rival response, then compare retention, gold, and how much the offensive slowed. |

For `garrisons`, pass places as `defend={(9, 29)}`. The requested `guards` count applies to those places. A player that knows a city was captured can also pass `care.apply(player, captured={(22, 48)})`, including during its first turn with the helper. Capture protection lasts five turns. The helper sees the stocks and worker assignments on the current board. Worker reassignment during processing, route refusals, hidden patrols, and unusually strong attackers can still change the result. If a rejected worker experiment cannot be restored exactly, the pass stops for inspection. The pass refreshes the board but leaves end-turn and all research, government and diplomatic decisions to the calling player.

## Compare a change from the same position

Use the same `CIVTOT_HOME`, `SEAT` and scenario build as the checkpoint. `city_trials.py` accepts a stock `.orders` file or a walkthrough `practice.py` JSON node. Both arms replay and verify the same start. The control ends its turns using stock answers. The treatment adds the named fixes before ending its turns. Neither arm continues the original campaign's human decisions.

```sh
python3 tools/player/city_trials.py /path/to/argos-before-attack.json \
  --until 401 --try garrisons --defend 9,29 --money 20 \
  --orders-dir /tmp/argos-trial-orders > /tmp/argos-trial.json
```

Repeat with one change at a time, then combine the changes that earned their cost. The output includes daily positions for `--watch X,Y` and `--defend X,Y`, total units gone and towns lost between turns, and the number of orders issued. Keep the optional `.orders` files to resume the same arms. A short checkpoint test measures a decision. A campaign comparison uses the full player, paired starting seeds, the same engine, scenario events, difficulty and opponents, and the author's deadline verdict. Use `trial.py` for setting comparisons during development and `judge.py` on fresh seeds for judgement.

`ae_babylon_care.py` shows the integration on the existing original-calendar Babylon player. `CITY_FIXES=()` is the default and gives the frozen player. These two arms can be passed to `trial.py` with the same development seeds, as below. Keep the separate staged Babylon copy and its event file for both arms. The adapter is unjudged.

```sh
python3 tools/player/trial.py ae_babylon_care '[{"CITY_FIXES": ()}, {"CITY_FIXES": ("support",)}]' 782403 1
```

On that reused seed, the frozen original-calendar player and the deficit-only pass reached the same 4/7 stalemate at T352, with identical orders. A broader prototype that also rehomed units from towns with zero net shields lost at T261 after three transfers. Its first change moved a Skirmisher from Ur while Ur showed exactly zero net shields. That setting regressed on this seed. The test does not isolate which transfer caused the loss. [Full-game diagnostics](https://github.com/diegoami/totengine-lab/tree/play/campaign-city-care/results/city-care-checkpoints)

## Choose the next scenarios

Start with seats that commonly reach a stalemate or finish within one scoring decision of a marginal victory. Confirm the gap with the scenario's own threshold and inspect a few matching losses. Look for an objective that repeatedly falls after capture, a garrison emptied by the main army, a predictable support loss during a government change, or a turn lost to disorder. Try the smallest repair that changes that decision and compare the trade in tempo and cash. If the army cannot get to the objective at all, compare transport, approach, and target selection before adding city spending.

The original-calendar Babylon development program ended at 4/7 on a reused Prince seed, one capital short. That is a candidate for a focused last-objective trial under its pinned settings. For a different scenario, the *Ancient Empires 1200 BC* Egyptian baseline had one marginal win and seven stalemates in 12 runs. Recheck the score gaps and losing turns on the chosen build before specializing. The five-year *Seeds of Greatness* attempts peaked at 2/7 and need a larger change in conquest than these city fixes have yet demonstrated. [Original Babylon development trial](https://github.com/diegoami/totengine-lab/blob/main/results/campaign-tools-dev/README.md) · [Bronze Age baseline](https://github.com/diegoami/totengine-lab/blob/main/results/03-one-seat-wins/README.md) · [Five-year walkthrough](../ae3500-five-year/README.md)
