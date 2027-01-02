# Ancient Empires 3500 BC: what a program for all sides would need

**Where we stand (2 January 2027).** 352 turns, seven capitals, five of them needed for a victory. The standard AI holds 0.7 of them on average at the end and has never held two. Everything tried brought it to 0.95 at the most, and never more than two in one game. Nobody else does better: where the original's AI
plays all seven sides, the best had two ([four games](../standard.json)). The one victory known is [by hand, as Babylon](../ae3500-hand/strategy.md). All figures here are practice on Prince, seeds 1 to 3 for each of the seven sides, 21 games a line; nothing was judged.

## Growth: solved as far as the plan asked

Twice the standard AI's citizens and shields was the aim, before any army. Means over the 21 games, a side that is gone as 0:

| | Turn 50 | Turn 100 | Turn 200 | Turn 300 |
| --- | ---: | ---: | ---: | ---: |
| **Shields a turn**, standard AI | 6.9 | 13.1 | 25.1 | 35.0 |
| `grow_cities` and the program for 1200 BC | 15.2 | 27.1 | 56.4 | **76.4** |
| growth, land, learning, Granaries, and our defence | **15.5** | **39.7** | **73.1** | 75.9 |
| **Citizens**, standard AI | 3.9 | 8.0 | 16.8 | 22.8 |
| `grow_cities` and the program for 1200 BC | **8.2** | 17.0 | 37.0 | 53.5 |
| growth, land, learning, Granaries, and our defence | 6.4 | **17.4** | **45.6** | **56.1** |

The third line is `grow_cities`, `raise_towns` (see below), `work_land`, `learn_govern`, `press_on`, `sortie`, `guard_objectives` and `muster` from turn 100. The first, third and fourth of these are the work on standard games and not in the library yet.

- **The first Farmers found a town at once** instead of after 30 to 40 turns, and the gold buys more of them. That is the greatest part of it.
- **Learning goes straight to The Plow and to Monarchy** (eleven advances). Despotism gives irrigated grass no third food, Monarchy does.
- **"Fewer and larger towns" is not to be had here.** The food box has 20 rows, a citizen eats two, and the land gives a town one or two food to spare: at +2, size 8 takes 350 turns. Many small towns bring more. A Granary, which keeps half of the box, is the one thing that helps: it comes before Temple and School.
- **But the best rivals are larger still.** Where the computer plays all sides, Hittites and Egyptians end with 33 towns on average; ours have 15 to 18.

## Conquest: not solved, and why

An army after that growth (`siege`, from turn 120 or 180) took no more capitals: 0.67 and 0.71 a game. Three games were followed army by army:

1. **The way is too long.** The next capital lies 15 to 35 days' march away, through land nobody has seen. Armies of 17 to 30 men wandered for 30 to 100 turns and melted away; most never stood before a wall.
2. **The side bleeds meanwhile.** From turn 200 on towns fall by the dozen, in one game 27 in 50 turns. Spearmen hold them against Desert Raiders and later Chariots.
3. **Foot soldiers of the first age** are still sent in the year of Iron. Nobody replaces them.

## What it would need, in this order

1. **A road to one neighbour.** Towns as stepping stones toward the nearest capital, a day apart, with a road between them. Only then an army. All the better if `grow_cities` founds in that direction first.
2. **One victim at a time, and early.** The nearest neighbour, before turn 150, while he has few towns; then from his land the next.
3. **Guards that keep up with the age**, and striking from the walls (`sortie`) in every town at the border.
4. **Ships** for Greeks and Minoans; the library knows none.

The hand game took its capitals between turns 213 and 241. That is a plan for each pair of neighbours more than a common fix, and several days of work, not an evening's.

## `raise_towns`

A few lines on top of `build_up` of the standard games: wherever that wants to build a Temple, a School or anything else that calms, teaches or trades, and the town has no Granary and at least two citizens, it builds the Granary first. It is for worlds where food is scarce. `build_up` also reckons with a food box of ten rows
for each citizen (`20 - food_box` at size 1); here it is twenty. The seat does not tell the number of rows; a fix that reads the rules would need it.
