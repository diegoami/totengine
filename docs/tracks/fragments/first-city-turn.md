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

## Wounds and moves

The original keeps what a unit has spent and reckons the rest from its wounds as they are; it heals at the start of the civ's turn (`0x472732`), after the year's change has zeroed the spent moves (`0x4702fc`). Ours keeps what is left. So with the correction those who heal get the moves of their new state (`moves_of_the_healed`); in the older order all heal before they get their moves.

## On the last turn

What a city finishes or buys in the last turn before a deadline is not built any more. The city window, the list of things to build, the box that asks before buying and the answer to a purchase say so (`HumanSession::cities_work_again`). The warnings in time say nothing then, and the top bar says "last turn" where it said "1 turn left". The time an advance still takes is told as before.

## Tests

`scripts/round/tests.rs`: the events, then the person's cities, then the orders; the civs before the player; the deadline; a save at the first orders; a resumed turn; The Fall of Rome with one computer player for all and with four different ones.

### Expectations of older tests that changed

| Test | Old | New |
|---|---|---|
| `lua-host`, `a_round_has_the_order_of_the_original` | in the round the scenario begins on, the city's shields do not change ("false") | they do ("true") |
| `lua-host`, `a_new_turn_begins_anew` | the unit is built in turn 2 | in turn 1 |
| `totui`, `a_polluted_turn_opens_one_box_and_logs_every_notice_in_order` | pollution, meltdown, warming; the box: disorder, meltdown, warming | warming, pollution, meltdown; the box: warming, disorder, meltdown |
| `totui`, `the_turns_news_is_listed_and_opens_no_box` | pollution, meltdown, warming | warming, pollution, meltdown |
| `totui`, `the_pollution_notices_read_the_installs_words` | the box: disorder, meltdown, fear of warming | fear of warming, disorder, meltdown |
| `totui`, `a_game_in_which_every_proposal_is_taken_is_the_programs_own` | the last turn begins with no question | an advance is found as the turn begins, so the question of the next one comes first; the test answers it |

The world warms at the change of the year (`0x4702fc`), before the civs' turns, so its news comes first.

`totui`, `everything_has_its_place_in_every_installed_scenario` found an older fault: the science panel took the science of a quote of the rates, the Science Advisor its own sum, and they differ from the second turn on (Roman Civil Wars, old order: 124 and 120). The panel now takes the Advisor's sum.

`engine`, `person_against_ai`: two games of fixed seeds leave the new bit out, as they do two older ones, for their seeds were chosen for the talks that come up. What they check is the same.

## Texts for the shared registries

**CHANGELOG**

> Each civilization's cities are worked as its turn begins, as in the original, and no longer all at the round's end. A scenario therefore begins with your cities already worked once, and what you buy in its last turn is not built any more; the game says so.

> Fixed: the science panel and the Science Advisor name the same science a turn.

**AGENTS.md**, bits of `corrections`: 1099511627776 is `scripts::CITIES_FIRST`; the next free one stands in `ships-on-the-shore.md`.

**docs/evidence/mutations/README.md**

> | `first-city-turn.json` | `crates/engine/src/scripts/round.rs` | `scripts::round` | 7 |
> | `first-city-turn-round.json` | `crates/engine/src/player.rs` | `scripts::round` | 3 |
> | `first-city-turn-warnings.json` | `crates/engine/src/human.rs` | `scripts::round` | 1 |
