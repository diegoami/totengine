# Standard games: a new world, and who wins it

A standard game is no scenario: the original's "Original Game" on a world made for it. Here it is always the normal map (50x80), five sides, Prince, Restless Tribes, half the
world land, and the original's AI in the four other seats. The word for it is `new:original:normal:5`, in the place of a scenario's path.

## The third judgement: towns closer together

*The criterion, written down on 2 January 2027 before any of these games was played:*

- **Who:** the third version, `tweaks.standard_games` and the seat as they stand in the commit that adds this text. Its towns stand two squares apart in place of three, there may be forty, fewer Settlers work the land, and the Republic waits until turn 180.
- **Which games:** seeds 66001 to 66048, which nobody has played or looked at; the side is 1 + seed mod 5. All 48 count, a crash as a lost game.
- **Four arms on the same worlds and sides:** the third version; the second as it was judged (commit `3ff3063c`); the standard AI with `governs` and the seat's own sight; the seat that only ends its turns.
- **Won** is a game that ends by our conquest or by our spaceship arriving first.
- **Passed** with 24 or more of 48, and with more than each of the others. Then it replaces the second version; if it does not win more than the second, the second stays.
- Nothing is changed and played again. Whatever comes out is written below.

Practice before it, the same seeds for all: on 501 to 524, on which the third version was tuned, the second won 13 and the third 17; on 601 to 624, which no version was tuned on, the second won 10 and the third 20.

### The result, 2 January 2027: passed, and it replaces the second version

| | Won of 48 | Side 1 | Side 2 | Side 3 | Side 4 | Side 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **the third version** | **35** | 7 of 9 | 7 of 10 | 7 of 10 | 9 of 10 | 5 of 9 |
| the second version | 27 | 6 of 9 | 5 of 10 | 8 of 10 | 6 of 10 | 2 of 9 |
| the standard AI in the same seat | 0 | 0 | 0 | 0 | 0 | 0 |
| the seat that only ends its turns | 0 | 0 | 0 | 0 | 0 | 0 |

All by spaceship. World by world: 24 were won by both versions, 11 by the third alone, 3 by the second alone, 10 by neither. With 35 of 48 the true share lies somewhere between about six and eight and a half in ten. The third version's ship lands on turn 411 in the mean,
the second's on 448. Of its thirteen other games eight ended with a rival's ship, four with the last year and one by conquest. Side 5 won least with both versions; nine games are too few to say that it is the harder side.

Every game of all four arms is in [`judged-third.jsonl`](standard-games/judged-third.jsonl). One won game of each side can be seen again, sides 1 to 5: seeds 66010, 66026, 66022, 66048 and 66034
(`python3 tools/player/seat.py replay docs/play/standard-games/program-seed66010.orders`).

**What was judged is this and nothing else:** the Original game, the normal map (50x80), 47 in a hundred of it land, the land's form, climate, warmth and age in the middle, five sides, Prince, Restless Tribes, every people by lot, the original's AI in the other seats.

## How a won game goes

From the thirty-five won games above (earliest, middle, latest turn; means for towns and advances):

| | |
| --- | --- |
| first revolution, Monarchy | between turns 20 and 88 in all 48 games |
| towns at turn 50, 100, 200, 300 | 4, 17, 34, 36 |
| advances at turn 100, 200, 300 | 13, 32, 58 |
| the Republic | from turn 180 |
| the first part of the ship | 330, **378**, 453 |
| the ship leaves | 333, **392**, 480 |
| it lands | 346, **404**, 490 |

**What loses games: a late start.** The thirteen lost ones had 12 towns at turn 100 in place of 17, and 47 advances at turn 300 in place of 58. In five of them our own ship had left, too late.

**What a person can do better:** go to other lands by ship, for the partner settles only what Settlers can walk to; take a weak neighbour's towns, for it conquers nothing by plan; and lead the last soldiers to the capital while the ship flies.

## The second judgement: any of the five sides

*The criterion, written down on 2 January 2027 before any of these games was played:*

- **Who:** `tweaks.standard_games` and the seat as they stand in the commit that adds this text. Since the first judgement the partner asks for the rates in place of trying them out, and refuses a launch by the standard AI.
- **Which games:** seeds 65001 to 65024, which nobody has played or looked at. The side goes with the seed, 1 + seed mod 5. All 24 count, a crash as a lost game.
- **Three arms on the same worlds and sides:** the partner; the standard AI with `governs` and the seat's own sight; the seat that only ends its turns.
- **Won** is a game that ends by our conquest or by our spaceship arriving first.
- **Passed** with 12 of 24 or more, and with more than either of the others. The wins are told side by side, but each side has only four or five games: no side is judged by itself.
- Nothing is changed and played again. Whatever comes out is written below.

Practice before it: 18 of 24 on seeds 201 to 224 (by side 4 of 4, 4 of 5, 4 of 5, 4 of 5, 2 of 5), and 8 of 12 with side 5 alone on seeds 301 to 312. The program was not tuned on either.

### The result, 2 January 2027: passed

| | Won of 24 | Side 1 | Side 2 | Side 3 | Side 4 | Side 5 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **the partner** | **17** | 1 of 4 | 5 of 5 | 5 of 5 | 3 of 5 | 3 of 5 |
| the standard AI in the same seat | 0 | 0 | 0 | 0 | 0 | 0 |
| the seat that only ends its turns | 0 | 0 | 0 | 0 | 0 | 0 |

All seventeen by spaceship. Of the other seven, three ended with a rival's ship and four with the last year; no game was lost by conquest (the standard AI's last city fell in 6 games, the idle seat's in all 24). With 17 of 24
the true share lies somewhere between about five and nine in ten. **The sides:** four or five games say little of one side. Side 1 won 1 of 4 here, and 4 of 4 in the practice before it; no side is known to be better or worse.

**In practice afterwards it won less: 13 of 24 on seeds 501 to 524 and 10 of 24 on 601 to 624.** With the 17 above that is 40 of 72, a little more than half, and that is the better guess at what this version is worth.

Every game is in [`judged-sides.jsonl`](standard-games/judged-sides.jsonl). The records of this version are in commit `3ff3063c`.


## Other settings: practice, not a judgement

Twelve games each, seeds 401 to 412, the sides mixed, **with the second version**, 2 January 2027. One setting differs from the judged ones in each row. **Twelve games show a direction only**, and with any of these settings the partner is worth less than where it was judged, except
perhaps on the large map.

| Setting | Won of 12 | The others |
| --- | ---: | --- |
| Large map (75x120) | 6 | five times a rival's ship, one conquest |
| Seven sides | 4 | three rivals' ships, three conquests, two last years |
| Small map (40x50) | 3 | seven last years, one rival's ship, one conquest |
| King | 2 | four conquests, three rivals' ships, three last years |
| Extended Original | 0 | our ship left in nine games, but see below |

- **On the small map and on King the last year comes on turn 471**, fifty turns earlier than in the judged games, and the partner learns no faster there. Its plan for the ship also reckoned with turn 521, which is wrong there; the third version goes by the date.
- **The Extended game is not won by landing.** The first ship opens the way to Alpha Centauri, and the game goes on there by the events of its file, in practice up to turn 789. The partner has no plan for that half.

## The first judgement: side 1

*Of an earlier version, which tried the rates out by ordering them. Its program is that of commit `ea20835f`, and its records are there too, in `8c02c9f3` and `7dbf4ffb`.*


*The criterion, written down on 2 January 2027 before any of these games was played:*

- **Who:** `tweaks.standard_games` as it stands in the commit that adds this text.
- **Which games:** side 1 on the seeds 41001 to 41024, which nobody has played or looked at. All 24 count, a crash as a lost game.
- **Won** is a game that ends by our conquest or by our spaceship arriving first. Being first by score in the last year is not won, and neither is an end by the game's own event.
- **Passed** with 12 of 24 or more.
- Nothing is changed and played again. Whatever comes out is written below.

Beside it, on the same seeds and for comparison only: the standard AI in the same seat, and the seat that only ends its turns.

### The result, 2 January 2027: passed, exactly at the threshold

**12 of 24 won, all twelve by spaceship**, landing between turns 389 and 473. The standard AI in the same seat (with `governs`): 0 of 24, and its last city fell in 9 of them. The idle seat: 0 of 24, wiped out in 23.

| The other twelve | Games |
| --- | ---: |
| a rival's ship landed first | 8, in five of them with ours under way |
| our last city fell | 3 |
| the last year came | 1 |

One game less and it would have failed. With 12 of 24 the true share can well lie anywhere between about three and seven in ten. Practice had looked better: 14 of 20, on seeds that the program was tuned on.

Means, and in brackets for each figure by itself the best of the other four:

| Turn | Place | Towns | Citizens | Advances | Score |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50 | 1.2 | 3.7 (2.7) | 6.6 (5.2) | 5.5 (5.9) | 6.6 (5.2) |
| 100 | 1.1 | 14.4 (5.5) | 31.1 (13.5) | 11.7 (10.7) | 31.1 (15.2) |
| 200 | 1.0 | 25.3 (10.8) | 100 (46) | 30.7 (22.7) | 165 (92) |
| 300 | 1.6 | 25.7 (15.3) | 142 (102) | 50.7 (40.2) | 310 (264) |

Every game with its end is in [`judged.jsonl`](standard-games/judged.jsonl).

**What would help most:** ten to fifteen turns. Five games were lost with our own ship in flight.

## Where we began

Measured on 1 and 2 January 2027, seeds 1 to 12, the standard AI in our seat with the seat's own sight (`world_games.py standard 1-12`): **0 of 12 won**, nine times our last city fell, three times
it lived to the last year. Until turn 100 it stands among the first, then the others pull away. Two things explain most of that:

- It **never left Despotism**. That was a fault of our adviser and is mended for who asks for it (`governs`, [protocol](protocol.md)). With it 8 of the 12 lived to the end, and still none won.
- It **grows and learns too slowly**: 4.8 towns at turn 100, and no Library ordered before turn 250 in all games but one.

## The partner

`tools/player/tweaks/standard_games.py`. The standard AI leads the soldiers; five fixes of the library ([common fixes](common-fixes.md)) have the rest, and they belong together:

| Fix | What it does |
| --- | --- |
| `grow_cities` | Settlers go to the best place near by and found a town there, three squares from the next, up to thirty |
| `work_land` | other Settlers build roads, water the land and dig where the towns work: without a road a land square brings no trade, and so no science |
| `build_up` | what the towns build and what gold buys: a guard, Settlers, Temple, Library, and so on; walls and a third man where an enemy comes near; the few wonders that help every town; caravans for those and for trade with far towns |
| `learn_govern` | Monarchy, the Republic from turn 150, the goals of research, and the rates with most science that the upkeep and the calm of the towns allow |
| `fly_home` | the spaceship |

`python3 tools/player/fixes/__init__.py grow_cities` prints the numbers, the price and the harm of each.

## What practice taught

All of this is from practice games, seeds 1 to 8 and 101 to 112, which the program was tuned on. Several changes came at once in places, and games differ much from seed to seed, so take it as direction and not as measure.

- **The ship needs 69 of the 88 advances.** With a straight way through research and the other changes below it lands between turns 380 and 490.
- **The Apollo Program opens the race for everybody.** Done before one's own parts can be built it is a gift to the others.
- **Wonders and ship parts are one class of work**, so changing from the one to the other loses nothing (`0x4c0f37`). In the last thirty turns of research every town works at some wonder, and on the day of the last
  advance those shields are modules and engines.
- **Then research is worth nothing**: all taxes, and gold for the part that the ship would wait for longest.
- **Two guards in each town from turn 120 on** did better than one, though under the Republic each costs a shield a turn.
- **Democracy** fell by two turns of disorder, again and again, in the game that was followed. The partner never takes it.
- **Caravans** to far towns bring gold and as much research. Ours go by the menu into a town of ours, by a plain step into another's.
- **Land decides.** With the second version 12 of the 13 practice games with more than 20 or so towns at turn 200 were won, and 1 of the 11 with fewer (seeds 501 to 524). So towns stand closer together now.
- **Advances exchanged with the neighbours did harm**: one more game lost and five conquered in place of one, in 24. `trade_knowledge` is in the library, not in the partner.
- **More Settlers on the land did harm** too: each eats, and under the Republic costs a shield.
- **The game can end by itself**: the Original game's own `Events.txt` ends it some turns after anybody has learnt five future advances. That ended one practice game a turn before our ship would have landed.

Tests: `tools/player/test_growth.py`. Of 22 single changes to the fixes (`docs/evidence/mutations/player-growth.json`) it notices every one.

## Play it, see it again

```sh
cargo build --release -p totui --example seat
python3 tools/player/world_games.py tweaks.standard_games 1-4 --out /tmp/games      # a minute or two for each game
python3 tools/player/seat.py replay /tmp/games/tweaks.standard_games-1.orders        # must end on the same board
```

The word of the game has its kind, the size of the map and how many play: `new:original:small:3`, `new:extended:50x80:7` (`crates/totui/src/seat/world.rs`). Without `--civ` the side goes with the seed.
