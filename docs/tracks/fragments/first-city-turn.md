# When a civ's cities are worked (correction 1099511627776, 2^40, `scripts::CITIES_FIRST`)

Built for all new games, by the owner's standing rule; games and records without the bit keep the old order.

## The original (*static*, `0x47433c`, `0x4725c8`, `0x4709d1`)

A round: its close and the turn number (`0x4702fc`), the look at the deadline (`0x473e70`), its events (`0x4744ed`), then the civs in order, civ 0 first. **Each civ's turn begins** (`0x4725c8`) with its treasury's limits, the upkeep of its units, and the whole turn of its cities (`0x4709d1`, `0x4cb01d` a city): growth, production, disorder, taxes, science. Then come its orders.

* **A scenario that begins:** the round's events, then the player's cities, then the first orders. The civs before the player have neither orders nor a city turn in that round.
* **A new game:** the same, but there are no cities yet.
* **A loaded save:** the start of the running turn is skipped (`0x474b62..0x474b78`); the civs after it begin theirs as always.
* **The last turn:** the deadline is looked at before the next city turns. Nothing follows the last orders.

Ours worked all cities at the round's end. Games with scripts had the original's order already, but for the first round, which they have now too.

## Checked

**There is no native replay of a whole round.** The order is static reading, and the first screen agrees: The Fall of Rome as the West Romans, at the first orders: 9,919 gold, 126 bulbs, Roma's box at 10 shields. These are the numbers that were seen in OpenCiv2; ours had 10,000, 1 and 5.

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

Measured with a trial copy of the same order. The characters are not tuned again.

## Saves

* A save made in the middle of a turn, of the original or resumed: the person's cities are not worked again; later civs' at their own start.
* Our own saves hold the correction in their journal; one made at the first orders comes back with its cities worked once.
* Staged rounds work the cities at each civ's start already; they ask for no corrections.

## On the last turn

What a city finishes or buys in the last turn before a deadline is not built any more. The city window, the list of things to build, the box that asks before buying and the answer to a purchase say so (`HumanSession::cities_work_again`). The warnings in time say nothing then, and the top bar says "last turn" where it said "1 turn left". The time an advance still takes is told as before.

## Tests

`scripts/round/tests.rs`: the events, then the person's cities, then the orders; the civs before the player; the deadline; a save at the first orders; a resumed turn.

## Texts for the shared registries

**CHANGELOG**

> Each civilization's cities are worked as its turn begins, as in the original, and no longer all at the round's end. A scenario therefore begins with your cities already worked once, and what you buy in its last turn is not built any more; the game says so.

**AGENTS.md**, bits of `corrections`: 1099511627776 is `scripts::CITIES_FIRST`; the next free one is 2199023255552 (2^41).

**docs/evidence/mutations/README.md**

> | `first-city-turn.json` | `crates/engine/src/scripts/round.rs` | `scripts::round` | 6 |
> | `first-city-turn-round.json` | `crates/engine/src/player.rs` | `scripts::round` | 3 |
> | `first-city-turn-warnings.json` | `crates/engine/src/human.rs` | `scripts::round` | 1 |
