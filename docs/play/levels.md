# What a computer's side is given at each level, and a person's is not

Read in the engine's rules, which follow the original's. They matter when a scenario is to be played from a person's seat: the same AI is worth less there than on the computer's side,
and how much less depends on the level. Numbers are for the usual `Rules.txt` (10 rows in a box, contentment 7); a scenario can have others.

| | Chieftain 0 | Warlord 1 | Prince 2 | King 3 | Emperor 4 | Deity 5 | A person |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| shields for each row of what is built, a computer's (`production_rows`) | 15 | 13 | 12 | 10 | 9 | 8 | always 10 |
| food for each row of the box, a computer's (`food_rows`) | 15 | 13 | 12 | 10 | 9 | 8 | always 10 |
| science: the factor of an advance's price, a computer's (`research.rs`) | 14 | 13 | 12 | 11 | 10 | 10 | 6, 8, 10, 12, 14, 14 |
| citizens content by themselves, a computer's city (`happiness.rs`) | 3 | 3 | 3 | 3 | 3 | 3 | 6, 5, 4, 3, 2, 1, and fewer in a large realm |
| barbarians' attack on a computer's unit (`combat.rs`) | ½ | ½ | ½ | ½ | ½ | ½ | ¼, ½, ¾, 1, 1¼, 1½ |
| a computer's attack on a person's unit | ½ | ½ | 1 | 1 | 1 | 1 | |
| a person's attack | | | | | | | doubled on Chieftain |

And at every level:

- **Upkeep**: a computer's side pays nothing for its buildings. A person pays for each, every turn, and loses them when the gold is gone (`treasury.rs`).
- **Buying**: a computer puts a part of its gold into an item each turn, a gold for a shield. A person pays for the whole item at once, and more for each shield.
- **Changing what is built**: from a unit to a building or a wonder, a person loses half the shields in the box (not on Chieftain). A computer loses none.
- **Shields left over** when a building is finished stay in a computer's box; a person's box is empty then.
- **Government**: a computer changes it at once. A person goes through an anarchy.
- **Corruption** under Anarchy and Despotism: a person's cities count as so many squares farther from the capital as the level says.
- From turn 200 on, above Warlord, the computers build for up to two shields a row less while a person leads.
- **The same for both**: what units cost in support, what terrain yields, combat between two civilizations from Prince on.

By the prices King is the even level: below it a person is favoured, above it the computer. It is **not** an even level for a whole game: the upkeep and the dearer purchases
weigh on a person at every level, most of all in a scenario that begins with great cities full of buildings and a full treasury.

## Measured: the standard AI in both seats

The Fall of Rome, the standard AI for all, seeds 1 to 8, the barbarians as the author has them. "In the seat": it leads the side by a person's rules
([how](protocol.md#the-standard-ai-in-your-seat-and-a-file-of-tweaks)), without a tweak. Means at the end.

| Level | West Romans: in the seat | the computer's | Byzantines: in the seat | the computer's |
| --- | ---: | ---: | ---: | ---: |
| Prince | 9.4 | 19.2 | 12.6 | 26.9 |
| King | 8.1 | 20.4 | 6.1 | 28.2 |
| Emperor | 8.9 | 31.0 | 6.4 | 35.2 |
| Deity | 9.4 | 25.5 | 3.0 | 37.8 |

**The gap does not close at King or Prince.** Where it comes from was tried out on The Fall of Rome at King, 8 games each, with builds made for nothing else:

- without upkeep for the person's side: hardly better (7.8 points for the West Romans, 7.8 for the Byzantines);
- with a computer's upkeep, purchase prices, contentment and luck against barbarians for the person's side: **the led side keeps level with the computer's for some twenty turns**, or is ahead (turn 14:
  West Romans 132 units against 112, Byzantines 149 against 153). So the first loss is the rules', all of them together, and not the AI's.
- after that it still falls behind (at the end 12.4 points against 20.4, and 6.4 against 28.3). **Why is not known.** The Huns take its cities more often than the computer's. What was not
  looked into: whether the other sides' AI goes harder at a person, and whether something is lost when a computer's wish is made a person's order.

What follows for a player program: measure a tweak against the base **in the same seat**, never against the arena or against `why_lost.py`'s games, which the computer's side plays.
