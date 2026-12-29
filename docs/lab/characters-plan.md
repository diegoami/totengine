# Characters: a plan for bots by civ and scenario

Written as a plan (row 32, part 4). The owner has said yes to steps A and B, for watching only; what is built and what it brought is in [section 6](#6-what-was-tried) and [the fragment](../tracks/fragments/row32.md). **Step B's answer: holding objective cities shows no gain**, for West Rome or for Byzantium, and it is taken out again. Step C was tried for the Huns, shows no gain either and is out again. Step D is not decided. Labels: *static* = read in the disassembly of the unpatched `civ2.bak`; *native* = held by an existing replay against it; *file* = read in the installed files; *proposal* = ours. No original game was run.

**In short.** The original's AI is one player for all civs, and it hardly knows what a scenario is about: no army, garrison or building goes by which cities are objectives. What differs between civs is three small numbers of their leader, and most scenarios set them by accident. A "character" would be our own policy on top of the ported AI: the same decisions, with a few settings a civ. The first two worth building are **holding objective cities** and **going for named cities**.

## 1. What the original varies by civ

| What | Where | What the engine does with it |
| --- | --- | --- |
| **Attack** (-1 peaceful, 0, 1 warlike), `@LEADERS` column 8, `0x606f48` | wish for war `0x525db4`; liking `0x529fbd`; the talk `0x44729b`; governments and rates `0x4709d1`, `0x4cb01d`; production `0x47e26b` (16 places) (*static*) | obeyed, *native*: relations, talks, city pass, production |
| **Expand** (-1 to 1), column 9, `0x606f49` | Settlers wanted a landmass in the strategy pass `0x505df1`; Settlers' work in the unit AI `0x50ee31`; liking; production (8 places) | obeyed, *native* |
| **Civilize** (-1 to 1), column 10, `0x606f4a` | worth of an advance `0x49c95d`; science rate; governments; liking; production (18 places) | obeyed, *native* |
| Two boxes of the talk with a person that read them (`0x44b755`, `0x44dfb9`) and the exchange of advances with a person `0x449748` | *static* | not ported (row 9 lists them) |
| **Difficulty** | one for the whole game: gifts, prices, alliances, purchases | obeyed |
| **Attitudes and treaties** | in the scenario's file, civ by civ | taken over (row 9) |
| **Plans** (policy of each landmass, notes) | in the file | taken over (row 9) |
| **Events** | units created, wars declared (MAKEAGGRESSION), units sent (MOVEUNIT), money, advances, forbidden talks | obeyed (rows 19, 23) |
| Unit loop: a scenario option makes one civ wait (`0x51b45e`) | *static*; no installed file has it | such a scenario is refused |

**What it does not vary.** The unit AI `0x50ee31` itself reads a leader's trait in one place, for Settlers. How an army attacks, whom it picks and how a city is garrisoned is the same for the Huns and for Rome.

**It hardly knows the objectives** (*static*). The flags "objective" and "major objective" of a city (byte `0x5fd159`, `4` and `0x10`) are asked for in one function, `0x42fe1c`, and in the city editor. That function is called by the score, by three city lists and windows, by the scenario editor, and by **the ranking of powers** at the round's end (`0x46de84`).
So in a scenario decided by objectives the civ with the most of them ranks as the strongest, and the ranks bear on wars and alliances. The engine does the same (`engine::power`, *native*). That is all: where an army goes, what is garrisoned and what is built, no objective decides. The unit AI, the strategy pass and production test other bits of the same byte and never these two, nor the protagonist or the thresholds.

**What the scenarios set** (*file*; attack, expand, civilize of the leader each civ has):

| Fall of Rome | Hannibal | Roman Civil Wars | Constantine |
| --- | --- | --- | --- |
| West Romans -1, 0, 1 | civ 1: 1, -1, 1 | civ 1, the Senate: 0, -1, 1 | civ 1: 0, 0, 0 |
| Anglo-Saxons 0, 1, 0 | civ 2: 1, 0, 0 | civ 2: 1, -1, 1 | civ 2: 0, 0, 0 |
| Francs 1, 1, 0 | civ 3: 1, -1, 1 | civ 3, Gauls: 1, 1, -1 | civ 3: 1, 0, -1 |
| Vandals 1, 1, -1 | civ 4: 0, 0, 1 | civ 4: -1, -1, 0 | civ 4: 0, 1, 0 |
| Visigoths 0, 0, 0 | civ 5: 0, -1, 0 | civ 5, Parthians: 0, 0, 0 | civ 5: -1, 0, 0 |
| Byzantines -1, 0, 1 | civ 6, Carthage: 0, 0, -1 | civ 6: 1, -1, 1 | civ 6: 0, 1, 0 |
| Huns 1, 1, -1 | civ 7: 1, 1, -1 | civ 7: 1, -1, 1 | civ 7: 1, 1, -1 |

In the Fall of Rome the rows still bear the names of the ordinary game's civs, and the numbers go with those: its Romans are the ordinary peaceful Romans, its Huns the Mongols, its Visigoths the Persians, neither warlike nor peaceful. The authors of the Roman Civil Wars and Constantine wrote rows of their own.

## 2. What a character is

*Proposal.* One line of settings for a civ, under a name of its own policy, **`character-1`**. It runs the same ported AI. Where a setting is absent it decides what `original-units-1` decides. It is **never** called the original's AI, in no menu, legend or bench.

`original-units-1` stays the faithful one, and that has to be shown, not said:

- The settings live in one optional field of the AI's state, per civ. `original-units-1` never fills it, and every place that asks begins with "no character: as before".
- The replays against `civ2.bak` go on running on the same functions. The bench's games of `original-units-1` must stay equal to the last figure.
- A game may mix characters, the original's AI and `builtin-1`: the seats of part 2 are there. A civ with a character counts as one of the AI's own civs, not as "another's".

**Where a character comes from.** A small text file of ours a scenario, with civ numbers, places and settings; no name or text of an installation. A person could write one. Without a file no civ has one.

## 3. The settings, and where they would attach

| # | Setting | Example | Where it attaches | Changes the ported code? | Lines, tests included | What the arena should show |
| --- | --- | --- | --- | --- | ---: | --- |
| 1 | **Temper**: the three traits, in place of the leader's | Visigoths 1, 1, 0 | `leader_temper`, `expansion` and production's `leader_at`: three places that read the row | no: other numbers into the same rules | 150 | small effects. A cheap first step that proves the way through |
| 2 | **Hold**: objective cities keep at least *n* defenders, *m* for a major one | Rome 3 and 5 | after the strategy pass: the best defenders inside are left out of the unit loop; production is asked for a defender where one is missing | no: a filter before the loop, a request the wrapper already takes | 350 | West Rome's and Byzantium's objectives at the deadline, against the all-original game |
| 3 | **Targets**: cities, or a civ's objective cities, that armies go for | the Huns: Rome, Constantinople; Carthage: the cities its events name | after the strategy pass: notes of the kind the pass itself writes for a foreign city, at the targets; the unit AI already marches to its notes | no: more entries in the 48 notes. How strongly a note draws is the AI's own arithmetic | 400 | when and how often a target falls; the civ's objectives |
| 4 | **When to attack**: not before turn *t*, or only with *k* times the strength at hand | the Byzantines hold until turn 40 | the policy of a landmass (0 attack, 1 defend) after the strategy pass sets it | no: another value the pass itself uses | 200 | losses of units, objectives held by turn 50 |
| 5 | **Friends and foes**: never at war with, always at war with, rather with | West Rome and Byzantium never | before `wants_war`; and no step under such a treaty into the other's city | one question before a ported function | 200 | who takes whose cities. Events that declare war still do |
| 6 | **Purse**: how much gold is kept, and what it may be spent on | Rome buys walls and defenders in threatened objectives | the purchase phase, after its own choice | one filter | 250 | cities lost that had gold behind them |

Not proposed: scripts for single units (events do that), another unit AI, anything learned by itself.

**The largest risk** is number 3. The notes are 48 a civ, and the pass fills them itself; ours could push out what a civ needs to defend itself. It also cannot be said beforehand how far an army follows a note: that has to be tried. Number 2 can do harm as well: a garrison that never leaves is an army less.

## 4. In what order

| Step | What | Lines | Shown by |
| --- | --- | ---: | --- |
| A | the policy `character-1`, its file, the seat in the start box and its own sign (◐) in the legend; setting 1 | 500 | an empty character plays the original's game, order for order, in all four scenarios |
| B | setting 2 for the Fall of Rome | 350 | arena: West Rome and Byzantium, 12 seeds or more, against all original |
| C | setting 3 for the Huns and Carthage | 400 | arena: objectives and targets taken |
| D | 4 to 6, each only if B and C moved something | 200 to 250 each | arena |

Lines are *estimates*. A and B together are the smallest thing that answers whether characters are worth it. Each step ends with a bench; a setting that shows no difference over 24 seeds is taken out again.

**How it would be judged.** Three questions, in this order: does the civ do better by its own objectives; are the games closer or more varied (the spread, the lead, how often it changes); and does it look right when one watches. The arena answers the first two. The third is the owner's.

**The numbers a character has to beat** are in [the bench](scenario-bench.md).

## 5. For the owner to decide

1. Whether to build steps A and B.
2. Which civs matter most. *Recommendation:* West Rome and the Huns, since the scenario's story is theirs.
3. Whether a character may be offered in the start box of a scenario beside the original's AI, or only for watching. *Recommendation:* watching first; for a game a person plays, saves name one policy (see [the fragment](../tracks/fragments/row32.md), part 2).

## 6. What was tried

No setting so far makes a civ play better, so no sheet of ours is left and the clients offer no character. The policy and the format of a sheet stay (step A). All figures are *engine runs*.

### Setting 1: temper (step A)

Visigoths 1, 1, 0 instead of 0, 0, 0, their own version, seeds 1 to 12: 0.2 objectives more on average (-0.8 to +1.0), no difference shown. Not judged on other seeds. Commit `98ca3582` has its sheet.

### Setting 2: holding objective cities (step B)

**It does not help, and is taken out again.** The setting is built, tested (32 of 32 mutations) and measured in commit `b8875826`; the code after it does not have it. This is its record.

`CIV hold M N MEANS`: an objective city that counts one is to have M defenders, one that counts three N. Means, one or more: `stay` (the best defenders inside are left out of the unit loop), `build` (a city short of them builds one), `send` (soldiers within six steps come); with `near` only while an enemy's soldier is within three steps. All of it happens between the ported strategy pass and the unit loop (`native_ai/hold.rs`); no ported function changed.

**Tuning**, seeds 1 to 12, objectives of the civ against `original-units-1` on the same seeds (*engine runs*). The 30 trials are all listed. The last two lines pinned units of the defending role only; that was a trial state and is not in the code.

| Means | West Rome, mean difference (M N) | Byzantium |
| --- | --- | --- |
| `stay build` | -5.4 (1 2), -7.9 (2 3), -3.4 (3 6) | -0.5 (2 3) |
| `stay` | -4.2 (1 2), -2.5 (3 6) | |
| `build` | -1.1 (1 2), -2.2 (3 6) | -5.2 (2 3) |
| `near stay build` | -5.7 (2 3), -5.1 (3 6) | |
| `near stay` | -4.5 (2 3), -2.7 (3 6) | |
| `near build` | -1.5 (2 3), -4.6 (3 6) | **+1.4** (2 3) |
| `near stay build send` | -6.8 (2 3) | -1.4 (2 3) |
| `near stay send` | -7.7 (2 3) | -2.4 (2 3) |
| `near build send` | **+0.5** (2 3), -2.7 (3 6) | -0.3 (2 3), -4.4 (3 6) |
| `near send` | -0.8 (2 3) | -2.4 (2 3) |
| `stay build`, defending role only | -3.2 (1 2), -6.6 (3 6) | |
| `stay`, defending role only | -4.4 (1 2), -5.2 (3 6) | |

**Judged** on seeds 101 to 124, which the tuning had not touched, on engine code `0c75a806`: the best form of the tuning, and the plan's own form (`stay build`), each civ in its own version.

| Civ and form | Median | Mean difference | 95 in 100 | Better, worse | Chance alone | Won, stalemate, lost |
| --- | --- | ---: | :---: | :---: | ---: | --- |
| West Rome, `2 3 near build send` | 23.5 to 31 | +5.4 | +1.3 to +9.7 | 14, 7 | 0.021 | 3, 7, 14 (before: 1, 3, 20) |
| West Rome, `3 6 stay build` | 23.5 to 26 | +2.0 | -1.5 to +5.7 | 12, 10 | 0.309 | 0, 2, 22 |
| Byzantium, `2 3 near build` | 30 to 30 | -0.1 | -2.9 to +2.9 | 11, 12 | 0.960 | 0, 6, 18 (before: 0, 7, 17) |
| Byzantium, `2 3 stay build` | 30 to 32.5 | +0.7 | -2.4 to +3.8 | 13, 9 | 0.704 | 0, 5, 19 |

The first line is one "likely" among four questions, and `original-units-1` did badly on just these seeds: a mean of 23.0 against 29.5 on seeds 1 to 12. So one more comparison was fixed before it was played, that form alone on 60 fresh seeds:

| | Median | Mean difference | 95 in 100 | Better, worse | Chance alone | Won, stalemate, lost |
| --- | --- | ---: | :---: | :---: | ---: | --- |
| West Rome, `2 3 near build send`, seeds 201 to 260 | 28 to 28.5 | +0.6 | -2.4 to +3.6 | 28, 30 | 0.730 | 5, 16, 39 (before: 6, 14, 40) |

The gain did not come again. Over all 84 unseen pairs it is +2.0 with a standard error of 1.3.

**Why.** Looked at afterwards, turn by turn, in seeds 1 to 12 and in the 84 unseen games (*engine runs*):

- **West Rome's game is decided by the Huns.** Its objectives go with theirs at a correlation of -0.82. Where the Huns end with 20 or more (35 of 84 games) West Rome has 16.9 on average, in the other 49 games 31.1. With the best form of holding the Huns get there in 32 of 84 and the two averages are 19.4 and 31.9: nearly the same two kinds of game, nearly as often.
- **They come by one door.** In the two bad games of seeds 1 to 12 (6 and 10) the Huns take Narona by turn 13, later Ravenna, Mediolanum and Genua, and West Rome's soldiers fall from about 100 to 21 and 41. In the others they stay out of Italy, though Narona falls in four of them too, and the army grows to between 101 and 142.
- **Garrisons are thin everywhere**: of 120 objectives lost in those twelve games 105 had one soldier or none at the round's start. But most of those are the same outlying places in every game, and two or three guards more in each of two dozen cities do not close the one door. Where the Huns did attack in strength, cities with four defenders fell as well (seed 12 with holding, Ravenna and Genua).

A single game spreads by about seven objectives, so an effect of less than about three would not have been seen here.

### Setting 3: targets for the Huns (step C), within two rounds of tuning

As the Huns decide the Fall of Rome, the next trial was theirs. **It does not help either, and is taken out again**; it is commit `e8bea618`, with its tests.

`7 target K V`: after the civ's strategy pass a note to attack, worth V, for the K objective cities of its enemies nearest to its own. The original's pass writes such notes for foreign cities with a worth of 2 to 4 and sends idle attackers by them; so nothing ported changes.

Tuning on seeds 1 to 12, the Huns' version, mean difference to `original-units-1`: +5.9 (3 4), +1.8 (3 12), +5.3 (8 12), +7.6 (1 30); then +2.9 (2 30), +3.8 (1 99), **+11.2** (3 30), +7.0 (1 12). All eight were better, most likely because of the seeds: the Huns of `original-units-1` have 8.6 on average there, and 13.6 to 14.2 on those below.

Judged with `3 30`, both rows fixed before they were played:

| Seeds | Median | Mean | Mean difference | 95 in 100 | Better, worse | Chance alone | Won, stalemate, lost |
| --- | --- | --- | ---: | :---: | :---: | ---: | --- |
| 101 to 124 | 17 to 11.5 | 14.2 to 14.2 | +0.0 | -5.5 to +5.2 | 10, 12 | 1.000 | 0, 2, 22 (before: 0, 0, 24) |
| 201 to 260 | 10.5 to 4.5 | 13.6 to 13.4 | -0.2 | -4.4 to +4.2 | 29, 30 | 0.938 | 1, 3, 56 (before: 0, 1, 59) |

### What was learned

- **Twelve seeds are too few to tune on here.** Twice the best form of the tuning, and once even 24 unseen seeds, promised a gain that 60 more did not have. A next trial should tune on 60 or more seeds, about four minutes for each form on four cores.
- Not tried: retaking a lost objective soon, and guarding the one door into Italy instead of every objective.

## 7. Characters made of plans that win

*Proposal, 2026-12-28.* The owner has said yes to characters. The settings of section 3 brought nothing; what wins is a plan found by playing (`docs/play`). So a character is the original's AI for what it does well, and a civ's own plan, as data in its sheet, for the rest. The first is West Rome's.

### What carries West Rome's wins

`tools/player/rome.py` (`8dc327c7`), West Rome against `original-units-1`, ToTPP's rules on, with one part of the plan left out at a time. Seeds 5001 to 5012, never used before; the same seeds in each line, differences against the whole plan (*engine runs*; a look, no judgement: no measure was fixed before).

| Left out | Won of 12 | Median points | Mean difference | Better, worse | Chance alone |
| --- | ---: | ---: | ---: | :---: | ---: |
| nothing | 9 | 43 | | | |
| selling buildings | 0 | 19.5 | -24.3 | 0, 12 | 0.0005 |
| buying back what is lost | 1 | 25.5 | -16.9 | 1, 11 | 0.0010 |
| paying in steps | 4 | 33.5 | -12.9 | 0, 12 | 0.0005 |
| the last days (fleet, waiting envoys, closing sale) | 7 | 37.5 | -6.1 | 0, 11 | 0.0010 |
| peace whenever it is offered | 5 | 36 | -5.6 | 3, 9 | 0.019 |
| buying the Huns' own cities in the first turns | 8 | 41 | -2.8 | 4, 7 | 0.25 |
| *the original's AI in the seat* | *1* | *31.5* | | | |

**Money, and buying back with it, carry the plan.** Buying the Huns' cities early, which the plan calls the most important thing after the money, shows no difference here; it can still be worth something smaller than twelve games show. What a part is worth to the program is not what it is worth to the original's AI, which has an army the program lacks: so each slice below is measured again in the character itself.

### How it is built

- **A layer.** `character-1` with such a sheet gives its own orders at the start of the civ's turn and then hands the turn to the ported AI. All of them are ordinary orders (`SellImprovement`, `SetProduction`, `BuyProduction`, `Move`, `InciteRevolt`) at ordinary prices.
- **Two questions in the ported code**, asked only for a seat with such a sheet: the unit loop leaves out the units the layer keeps for itself (its Diplomats), and the purchases leave a reserve of gold alone.
- **What it sees** is its civ's `Observation` with `builtin-2`'s `Closer` (objectives, purchase prices), and two fields more there: what a building of its own sells for, and what a city asks a Diplomat of ours that stands beside it. Before that it knows no price and estimates one by the size and by what it was asked before.
- **Skills are general**, in modules any policy can call; no name, place or turn of a scenario in them.

| Skill | What it does | What stands in the sheet for West Rome |
| --- | --- | --- |
| `purse` | sells a building whose upkeep its city does not earn back in the turns that are left, one a city and turn; keeps a reserve; pays for a dear unit in steps where the rules allow it | from turn 0; which kinds stay in objective cities; the reserve; steps yes |
| `envoys` | keeps so many Diplomats, builds one in the town nearest to a target, walks them by quiet ground, asks the price, buys | 14, from turn 70 on 24; targets: what was ours, the cheapest point first; the most a city may cost |
| `closing` | in the last turns sells all and buys every point in reach | from five turns before the end |

**Not in the character:** peace, for the computer's civs talk by the original's own rules; and fleets with envoys, until the land part has shown what it brings.

### In slices, each measured

| Slice | What | Lines, tests included (*estimate*) |
| --- | --- | ---: |
| 1 | the layer, the two questions, an empty plan plays `original-units-1` order for order | 350 |
| 2 | `purse` and `envoys` together: money without anything to buy, or Diplomats without money, can show nothing | 900 |
| 3 | payment in steps | 100 |
| 4 | `closing` | 200 |
| 5 | targets of a named civ early, only if slice 2 shows gold left over | 100 |

### How it is judged

Fixed here before anything is built. Always the character in West Rome's seat against `original-units-1` in that seat, `original-units-1` in all others, the same seeds on both sides, ToTPP's rules on, paired by seed. In 36 games the original's AI in the seat had 27.4 points on average with a spread of 10.3, and won 5; pairs spread by about 12, so 60 pairs show a gain of about four points and hardly less.

- **Tuning** on seeds 6001 to 6060 only.
- **A slice stays** if on 60 fresh seeds (slice 2: 6101 to 6160, 3: 6201 to 6260, 4: 6301 to 6360, 5: 6401 to 6460) it is better than the character without it by at least 3 points on average with *chance alone* under 0.01. Else it is taken out.
- **The character counts** if on seeds 6901 to 6924, played once at the very end, it wins at least **12 of 24** and its points beat those of the original's AI on the same seeds with *chance alone* under 0.01. The program won 21 of 24, the original's AI 4 of 24, on other seeds.
- Games of `original-units-1` and `builtin-1` stay equal, order log by order log, in the four scenarios of the bench.
- If slice 2 falls, the plan does not carry over to this AI, and that is the answer.

Watched seats only. **Decided by the owner, 2026-12-28:** our own AIs do not become opponents in a person's game; the purpose is scenarios that play as meant and are won. So a person against a character is off the list, and with it the save format it would have needed.

### Slice 2: tuning, and what is judged

*Engine runs*, seeds 6001 to 6060, West Rome's seat; the code is `purse` and `envoys` (`crates/engine/src/skills/`). `original-units-1` in the seat on the same seeds: 7 of 60 won, 28.9 points on average.

| Reserve | Diplomats | Gold for a point | Won of 60 | Mean points | Mean difference |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 300 | 14 | 600 | 52 | 44.6 | +15.7 |
| 0 | 14 | 600 | 49 | 43.0 | +14.1 |
| 1000 | 14 | 600 | 49 | 41.7 | +12.8 |
| 2500 | 14 | 600 | 45 | 40.6 | +11.7 |
| 300 | 14 | 300 | 33 | 35.4 | +6.5 |
| 300 | 14 | 1200 | 51 | 44.0 | +15.1 |
| 300 | 7 | 600 | 40 | 37.0 | +8.1 |
| **300** | **24** | **600** | **57** | **47.8** | **+18.9** |
| 300 | 40 | 600 | 57 | 46.1 | +17.2 |
| 300 | 24 | 900 | 57 | 48.2 | +19.3 |

- **A trick that was taken out.** The first version sold whatever stood in a city, and won 54 of 60 with 14 Diplomats. In the game that was looked at (seed 6001) 28,910 of its 54,280 gold from sales came from buildings sold in the same city for a second time or oftener. The original's AI finishes a building for one gold a shield and less, a person for two and more, and a sale brings one: so gold was made out of a computer's discount. Now only what a city had when it became ours is sold. All lines above are without the trick.
- **What is left of the computer's advantages** is what `original-units-1` has in the same seat too: its own purchases at its own price, and its rows of shields.
- **A rule that is harder on the character than on a person**, and is left as it is: a computer's civ incites a city only with twice the price in its treasury and without a treaty with the owner, and pays once.

**Judged is**, fixed before its games, this sheet:

```text
character-1
scenario a2b27539c016dd77
1 purse 300
1 envoys 24
1 pays 600
1 sells 2 3 4 5 6 9 11 14 15 23 24 25 28 34
```

on seeds 6101 to 6160 against `original-units-1` in the seat, both played on the build that has the coming change of the original's unit AI. The criterion is the one above: at least 3 points more on average with *chance alone* under 0.01.

### Slice 2: judged, and it stays

Seeds 6101 to 6160, never used before, both sides on `a950cc04` (*engine runs*):

| West Rome played by | Decisive | Marginal | Stalemate | Lost | Won of 60 | Mean points | Median | Lowest to highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `original-units-1` | 2 | 7 | 24 | 27 | 9 | 29.7 | 32 | 11 to 45 |
| the character | 49 | 5 | 2 | 4 | **54** | **46.4** | 49 | 26 to 53 |

**+16.6 points on average**, better in 55 of 60 and worse in 5, *chance alone* under 0.00001. The criterion was +3 with chance under 0.01. So the plan does carry over to this AI, and it wins more often than the program it comes from (21 of 24, on other seeds and by a person's rules).

### Slice 3: payment in steps shows nothing, and is taken out

The last shields of a price cost most, so a dear Diplomat was paid by way of a cheaper unit, one step a turn; where a scenario has `NoIncrementalRushBuy`, at once. Built and tested in commit `6501acb8`; the code after it does not have it. Tuning, seeds 6001 to 6060, against slice 2 on the same seeds (*engine runs*):

| The most for one step | Won of 60 | Mean points | Mean difference | Better, worse | Chance alone |
| ---: | ---: | ---: | ---: | :---: | ---: |
| no steps | 57 | 47.1 | | | |
| 100 | 56 | 47.0 | -0.2 | 29, 27 | 0.87 |
| 170 | 58 | 46.4 | -0.7 | 24, 34 | 0.43 |
| 300 | 57 | 45.8 | -1.4 | 22, 33 | 0.20 |

None is better, so none was judged: seeds 6201 to 6260 are unused. To the program steps were worth 13 points. *Hypothesis:* in the character's seat the ported AI's own purchases finish units for a gold a shield, so there is little left to save.

### Slice 4: the last turns bring too little, and are taken out

In the last N turns before the deadline everything a city came with was sold (the walls on the very last turn), any price the treasury bore was paid, and nobody set out for a city he would reach too late. Commit `ece495f7`; the code after it does not have it. Tuning, seeds 6001 to 6060, against slice 2 on the same seeds (*engine runs*):

| N | Won of 60 | Mean points | Mean difference | Better, worse | Chance alone |
| ---: | ---: | ---: | ---: | :---: | ---: |
| none | 57 | 47.1 | | | |
| 1 | 57 | 47.3 | +0.1 | 11, 4 | 0.14 |
| 3 | 57 | 47.6 | +0.5 | 22, 2 | 0.0001 |
| 5 | 57 | 47.7 | +0.6 | 26, 3 | 0.0005 |
| 10 | 58 | 48.0 | +0.9 | 34, 8 | 0.0002 |

The gain is most likely real, but a slice stays only with 3 points, and no form comes near. So none was judged: seeds 6301 to 6360 are unused. The program gained 6 points here, with ships, with cities of friends and by paying the last coin; a computer's civ may do neither of the last two.

### Slice 5 is not built

The cities of a named civ early: it was to come only if slice 2 left gold over, and the program without them lost nothing that could be shown.

So **West Rome's character is slice 2.**

### The final test: passed

Seeds 6901 to 6924, played once, on `202235a2`, with the sheet as it is shipped (*engine runs*):

| West Rome played by | Decisive | Marginal | Stalemate | Lost | Won of 24 | Mean points | Lowest to highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `original-units-1` | 1 | 1 | 7 | 15 | 2 | 27.7 | 6 to 44 |
| the character | 20 | 3 | 0 | 1 | **23** | **45.4** | 20 to 53 |

**+17.7 points on average**, better in 23 of 24, *chance alone* under 0.00001. Asked for were 12 of 24 and chance under 0.01.

The judged seeds 6101 to 6160 once more on the last rules (`4d5b8244`), a check and no new judgement: 53 of 60 won against 7, 45.8 points against 27.8.

## 8. The next one: the British of the Falklands

*A look before a design, 2026-12-28; nothing is built.* `tools/player/falklands.py` on `c6528871` with one part of its plan left out at a time, seeds 5001 to 5012, never used before (*engine runs*). Argentina's points decide: the fewer, the better.

| Left out | Won of 12 | Decisive | Argentina's points, mean |
| --- | ---: | ---: | ---: |
| nothing | 12 | 9 | 0.8 |
| the aircraft: they stay where they are | 5 | 2 | 4.8 |
| the transports: nobody is landed | 7 | 4 | 4.2 |
| hunting what stands beside a taken city | 11 | 8 | 1.2 |
| sailing on turn 0 | 12 | 10 | 0.5 |
| guards sent from city to city | 12 | 10 | 0.5 |
| buying, and the fleet in port | 12 | 10 | 0.5 |
| luxuries against riots | 12 | 9 | 0.8 |
| *the original's AI in the seat* | *4* | *3* | *5.2* |

One game of the original's AI (seed 5008) ended before the deadline with only the British left, and counts as their conquest.

**The blow carries it, from the air and by landing.** Of the rest nothing shows in twelve games. So this character needs what West Rome's did not: aircraft that strike a city's defenders and come home, and troops who land beside it and walk in, on the same turn. `purse` and `envoys` do nothing for it.

### Slice 1: the strike from the air

`strike` (`crates/engine/src/skills/strike.rs`): aircraft attack what they can beat, only as far as they can come home from, a city's garrison before others; a fighter flies home the same day, a helicopter takes a city that is empty. The sheet has one number, `strikes C`: the least chance of an attack, in hundredths. The odds of a battle in the air were added to `builtin-2`'s [`odds`](../../crates/engine/src/skills/odds.rs) and count for attackers from the air only. Ships and landings stay the ported AI's.

**Tuning**, seeds 8101 to 8160, the British seat, all others `original-units-1` (*engine runs*). Argentina's points decide: the fewer the better.

| Least chance | Won of 60 | Decisive | Argentina's points, mean | Fewer by |
| ---: | ---: | ---: | ---: | ---: |
| *`original-units-1` in the seat* | *34* | *29* | *3.75* | |
| 10 | 57 | 40 | 1.20 | 2.55 |
| 20 | 56 | 43 | 1.05 | 2.70 |
| **30** | **59** | **47** | **0.70** | **3.05** |
| 40 | 55 | 43 | 1.10 | 2.65 |
| 50 | 56 | 40 | 1.20 | 2.55 |
| 60 | 54 | 40 | 1.30 | 2.45 |
| 70 | 49 | 35 | 1.85 | 1.90 |

From 10 to 50 nothing differs that sixty games could tell apart; 30 is the middle.

**A judgement that does not count.** On seeds 8201 to 8260 the character won 58 of 60 and `original-units-1` 39 (commit `e49247e5`). But the same seed did not play the same game twice: the skill walked an unordered set, and of targets worth the same it took another one each time. The order is that of the map now, and a test holds it. As that changes the games, they are judged anew on seeds nobody has played.

**Judged is**, fixed before its games: `6 strikes 30` alone, seeds 8301 to 8360, against `original-units-1` in the seat, both on one build. It stays if Argentina holds at least **1 point less** on average, *chance alone* under 0.01; the scenario has nine points in all. **The character counts** if on seeds 8901 to 8924, played once at the very end, it wins at least **18 of 24** and Argentina's points are fewer than against `original-units-1` with *chance alone* under 0.05: that AI wins about half of its games here, so 24 games cannot show more.

**Judged, and it stays.** Seeds 8301 to 8360, both sides on `2a924647`, and the character's games played twice with the same result (*engine runs*):

| The British played by | Decisive | Marginal | Lost | Won of 60 | Argentina's points, mean |
| --- | ---: | ---: | ---: | ---: | ---: |
| `original-units-1` | 30 | 3 | 27 | 33 | 3.70 |
| the character | 47 | 9 | 4 | **56** | **0.85** |

**2.85 points fewer for Argentina**, better in 30 of 60 and worse in 5, *chance alone* under 0.0001. In the other games neither gave Argentina more. Eleven games of the one and 24 of the other ended before the deadline with only the British left; they count as their conquest.

### The final test: passed

Seeds 8901 to 8924, played once, on `e9d89296`, the build with the land types that carry others (*engine runs*):

| The British played by | Decisive | Marginal | Lost | Won of 24 | Argentina's points, mean |
| --- | ---: | ---: | ---: | ---: | ---: |
| `original-units-1` | 7 | 1 | 16 | 8 | 5.50 |
| the character | 18 | 5 | 1 | **23** | **0.88** |

**4.62 points fewer**, *chance alone* 0.0002. Asked for were 18 of 24 and chance under 0.05. The judged seeds came out on this build exactly as before: 56 and 33 of 60.

So the character of the British is this one skill. Landings may be added when they are there; they would have to bring more.

*After the change of the rules of 28 December* (`2019d893`), a check on the judged seeds and no new judgement, on `17ff6344`: West Rome 54 of 60 against 11, the British 56 against 33. Both hold.

## 9. Hannibal: a design, and what it waits for

*Proposal, 2026-12-28; nothing is built.* The plan is [`docs/play/hannibal/strategy.md`](../play/hannibal/strategy.md): its program won 24 of 24 as Carthage, `original-units-1` in that seat none.

### What Carthage's AI lacks

*Engine runs* on `202235a2`, seeds 5001 to 5012, never used before; a look, no judgement.

- **It has the realm and not the points.** `original-units-1` begins with 18 cities and 12 points and ends with 85 cities and 18.3 points on average; 40 of 46 win. Rome still holds 28 of its 31. The points lie over the sea, in Sicily and Italy.
- **West Rome's skills do nothing here.** Selling buildings alone (`purse`): 18.0 points, 0.3 less, *chance alone* 0.73. And the scenario has no Diplomat, so `envoys` has nobody to send.
- *Found on the way:* `envoys` stopped the game on this map, which has a twelfth kind of ground. Mended, with a test; closed ground is no way for it either. No shipped sheet was touched.

So money is not what is short, but a way over the water, and a blow when there.

### What it would be made of

| Part of the plan | Skill | Whose, and is it there |
| --- | --- | --- |
| by ship to Sicily, over the strait to Italy | `landing`: targets in an order, `keeps`, `ready_for` | `builtin-2`'s session, a draft inside its bot |
| more attackers than defenders, then all on one day | `Odds::storms` and its value of an attack with followers | that session, being judged |
| the soldier that beats a garrison behind walls, archers here | `Odds::best_against` | that session, being judged |
| the towns behind the ports make him, bought with the money from sales | `muster`, new: towns near a port make the soldier asked for, up to a number, and send them there; `purse` pays | **mine**, some 250 lines |
| three guards in every town taken, an army that sleeps in towns | `garrison`, new: so many soldiers stay in each town overseas | **mine**, some 150 lines, after `builtin-2`'s count of guards |
| round Rome, and Rome last with everybody | the order of the targets, in the sheet, and for each how many must stand ready | sheet |

The rest stays with the ported AI: Spain, Africa and the mainland, where it does well. The units the skills keep are left out of its loop, as with West Rome's Diplomats.

### What the measurement since then changes

The session that plays Carthage left out one part of its program at a time, 12 games a line, seeds 3201 to 3212 ([strategy](../play/hannibal/strategy.md), last section, from commit `30a5521`):

- **Ships carry it.** Without them 0 of 12 won and about 20 points, as many as `original-units-1` has.
- **Sales make it quick**: 40 points on day 41 at the median instead of day 128.
- Archers instead of cavalry, waves over the Alps, and guards bought for Italy make no difference that twelve games can show.

So **`muster` need not choose a soldier, and `garrison` falls away**: 150 lines less, and one slice. What stays is `landing` with the storm, and `purse` to pay for ships and men. Selling alone brought the ported AI nothing (above), for it has no use for the gold.

**A limit of all this:** the scenario has five parts, one following the other, and ToTEngine plays the first only, 74 of 349 events. A character judged now is judged on that first part, and has to be judged again when the others are played.

### Can it be begun before those are ready?

**No.** Soldiers who gather at a port and find no ship lose points instead of winning any, so `muster` and `garrison` can show nothing alone. What can be done before: the unit loop leaves out what a skill `keeps`, and the sheet gets lists of places. Both are small.

**In slices**, once `landing` and the storm are judged: 1, landing and storm with a sheet for Sicily, the first six towns; 2, `muster` with `purse`; 3, the strait to Italy; 4, Rome last. (`garrison` is out, see above.) The criterion is that of section 7: 60 fresh seeds a slice, 3 points and *chance alone* under 0.01, and at the end 12 of 24 won. Seeds: tuning 7001 to 7060, judged 7101 and on by hundreds, final 7901 to 7924.

A game of this scenario takes about two and a half times as long as one of the Fall of Rome: 60 seeds on both sides about 13 minutes a side here.

### The author's road, and what will count (2026-12-28, written before any judged game)

The scenario's five parts are played now, and [the road](../play/hannibal/road.md) is known: Placentia, Hadria, Croton, Lilybaeum and Rome fall in this order, each in its own part, and from part 2 on Hannibal's death loses the war. **This replaces the design above**: the sheet follows the road and not the points.

- **A game is won** when the author's own event ends it with Rome in Carthage's hands. The arena's line does not say so, so the owner of Rome is read from the board when the game ends. Hannibal's death, a game that goes to its last date, and a crash are not won, whatever the points.
- **Seat:** Carthage is the character, all others `original-units-1`. Against it: `original-units-1` in that seat too, on the same seeds.
- **Tuning** on seeds 7001 to 7060, as often as wanted. **Judged** once on 7101 to 7160: the character stays if it wins at least 30 of 60 and *chance alone* against the other side is under 0.01. **Final** on 7901 to 7924, once, with nothing changed after the judged games: at least 12 of 24.
- If the judged games fail, the next try gets the next hundred, and this page keeps the failure.
- `builtin-1` and `original-units-1` must play as before, order for order.

### How it is built, and what the tuning showed (nothing judged yet)

*Engine runs*, tuning seeds 7001 to 7036, on `main` of 28 December (`21ee8bf8`) with `builtin-2`'s session at `0d285f7f`. They are what it was made with and say nothing about how well it does.

**The seat is not the original's AI.** With `road C...` in its sheet a civ is played by the army and the towns of `builtin-2`, our own AI; it is still a character of ours and is never called the original's. The road is all that was added: a city of the list is no goal before those ahead of it have fallen, and ships go for the cities of whoever holds the rest of the list ([`road.rs`](../../crates/engine/src/ai/second/road.rs)). Hannibal is kept out of every fight by `keep`. The selling of idle buildings comes first each turn, as with West Rome. The [sheet](../../crates/engine/src/character/hannibal.txt) is two lines, and no client offered it before it was judged.

**Tried first and dropped:** an army of my own before the original's AI, which keeps the towns and all else.

| In Carthage's seat, seeds 7001 to 7012 | Points, mean | All five parts won |
| --- | ---: | ---: |
| `original-units-1` | 17.8 | 0 of 12 |
| the same, with ships | 23.0 | 0 |
| the same, with an army that keeps to the road, the best of seven settings | 32.2 | 1 |
| `builtin-2`'s army on the road, without sales | 7.2 | 0 |
| **`builtin-2`'s army on the road, with sales** | **44.9** | **12** |

The first two rows are of an older build than the others. Without the sales the upkeep ruins Carthage: that part of the player's plan carries this one too.

**As it stands** it wins 34 of the 36 seeds, on turns 59 to 108; of these, 7013 to 7036 had not been played before, and there it is 22 of 24. In the two others, 7029 and 7035, Carthage has the first four cities and does not take Rome before the last date. Nothing was done about that.

Every character that comes now can have a road: it needs cities by slot, no code.

### The last change before the judgement

On the rules of `2019d893` (ships of unusual roles, the people counted at the start, the first round) the same seeds went worse: 19 of 24 (7001 to 7024) instead of 23, *engine runs*. In four of the five others only Rome was left: 24 men of Rome, most of them veterans, behind the three of its walls, and 250 archers around, none of whom would win a single battle. `builtin-2` weighs every attack alone and gave none. But each wears a defender down, and nobody heals before the day is over; so it is done by hand and by the player's program.

**So on a road the army storms the city whose turn it is** once the men beside it are as many as it takes to bring down one defender after the other, by what each does on the average; a storm that has begun goes on down to half of that. With it 23 of 24, on turns 78 to 139. The other, 7020, was ended by an event on turn 66, long before Rome fell.

**From here on the play is frozen.** The judged games are played on the commit that brings this text.

### Result: the criterion is met

*Engine runs* on `bb6ae5a7`, each seed once. *Won* is the author's own ending: all five parts in his order and Rome in Carthage's hands.

| Seeds | Character | `original-units-1` in the seat | Better, worse | Chance alone | Points, mean |
| --- | ---: | ---: | :---: | ---: | --- |
| judged, 7101 to 7160 | **60 of 60**, turns 72 to 155 | 0 of 60 | 60, 0 | under 0.001 | 44.0 to 18.3 |
| final, 7901 to 7924 | **23 of 24**, turns 88 to 146 | 0 of 24 | 23, 0 | under 0.001 | 42.6 to 19.0 |

Asked were 30 of 60 and 12 of 24. In the game not won, 7924, Carthage holds none of the five cities at the end and has 21 points. Of the games of `original-units-1` 8 and 4 were ended by an event, with Rome not taken in any. Hannibal's death ended no game of the character. The games lie in [`data/characters`](data/README.md).

**A slip, and what it came to:** while the final games ran, the arena's program was built anew at the place they ran from, with the sheet in the list of shipped ones and no other change in the code. Six of the final games, four of them of `original-units-1`, were played again with a separate build of `bb6ae5a7` and are the same.

The clients offer it now for watched games. To watch: seed 7158, Rome falls on turn 73.

