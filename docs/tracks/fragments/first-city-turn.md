# When a civ's cities are worked (proposal, correction 1099511627776, 2^40; nothing is built)

## The original (*static*, `0x47433c`, `0x4725c8`, `0x4709d1`)

A round: its close and the turn number (`0x4702fc`), the look at the deadline (`0x473e70`), its events (`0x4744ed`), then the civs in order, civ 0 first. **Each civ's turn begins** (`0x4725c8`) with its treasury's limits, the upkeep of its units, and the whole turn of its cities (`0x4709d1`, `0x4cb01d` a city): growth, production, disorder, taxes, science. Then come its orders.

* **A scenario that begins:** the round's events, then the player's cities, then the first orders. The civs before the player have neither orders nor a city turn in that round.
* **A new game:** the same, but there are no cities yet.
* **A loaded save:** the start of the running turn is skipped (`0x474b62..0x474b78`); the civs after it begin theirs as always.
* **The last turn:** the deadline is looked at before the next city turns. Nothing follows the last orders.

Ours works all cities at the round's end. Games with scripts have the original's order already, but for the first round.

## Checked

A trial in a scratch copy, The Fall of Rome as the West Romans, at the first orders: 9,919 gold, 126 bulbs, Roma's box at 10 shields. These are the numbers that were seen in OpenCiv2; ours has 10,000, 1 and 5. Each civ's cities are worked once a round, counted over three rounds.

## What changes for a player

* The first turn shows the cities one turn on; Hannibal starts with 296 gold instead of 306.
* The person has as many city turns as before; the first comes sooner and none follows the last orders: what is bought or set in the last turn is not built any more.
* The civs before the player have one city turn fewer.
* A city taken from a civ later in the round is worked by its new owner only, not by both or by neither.
* Notices of the cities come at the start of the person's turn, as now.

## At the deadline: 20 seeds each, 53001 to 53020, on 471ff5f8

| Scenario, seat | Wins now | Wins in the original's order | Objectives of the seat | Chance alone |
|---|---|---|---|---|
| Rome, West Romans, `original-units-1` | 4 | 3 | 28.65 → 28.05 | 0.87 |
| Rome, West Romans, `character-1` | 20 | 17 | 48.85 → 43.50 | 0.02 |
| Hannibal, Carthaginians, `character-1` | 20 | 18 | 43.65 → 40.00 | 0.19 |

With the original's AI in every seat of Rome no civ's objectives move beyond chance (0.19 to 1.00). The characters were tuned on our order and win less often; `chance alone` tests objectives, not wins.

## Saves

* A save of the original that is resumed: the person's cities are not worked again, the later civs' at their own start, as in the original.
* Our own saves hold the correction in their journal and are played again from it.
* Staged rounds work the cities at each civ's start already; they do not ask for corrections.

The last three are read, not tried.
