# `builtin-2`: our own AI, bettered

Everything here is an *engine run*; the original game was not run. `builtin-1` stays as it is. `builtin-2` is a policy of its own, chosen by name, for watched scenarios and the arena.

## 1. Where `builtin-1` loses

**Question.** Where does `builtin-1` lose what it should keep, and where does it stand still?

Measured with `crates/totui/examples/bot_audit.rs` and `tools/bot_audit.py`: eight scenarios, seeds 1 to 4, one bot for all seats, engine `9f3e13ec` with the counting hook. Means are for one civ in one game.

- **at cap**: turns that ended because the 200 orders a player may give were used up.
- **empty, one guard**: cities lost that had no defender, or one, when the taker's turn began. **held by <=1**: turns of cities with at most one defender.
- **bad odds**: attacks in which the engine's own odds (`attack_odds`) gave the defender more strength.
- **steps back**: steps onto one of the last twelve places the unit stood on. **idle 10+**: turns of soldiers that had not moved for ten turns, the first two of each city left out.
- **ships laden**: turns of ships at sea with a land unit on their tile.
- **in reach, never attacked**: foreign objectives at the end within six tiles of a city of the civ, and how many of them it had not attacked once.

### `builtin-1` in every seat

| Games | at cap | cities lost | empty | one guard | held by <=1 | attacks | won | bad odds | steps back | idle 10+ | built | never moved | ships laden | in reach | never attacked | gold |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| alexander | 1 % | 16.4 | 42 % | 54 % | 90 % | 29.5 | 87 % | 8 % | 29 % | 10 % | 79.0 | 20 % | 0 % | 0.9 | 79 % | 4425.0 |
| bronze | 0 % | 39.1 | 32 % | 63 % | 85 % | 106.4 | 78 % | 16 % | 2 % | 1 % | 213.8 | 13 % | 0 % | 3.3 | 67 % | 11133.3 |
| civilwar | 8 % | 5.0 | 71 % | 29 % | 80 % | 14.6 | 82 % | 8 % | 24 % | 1 % | 116.4 | 6 % | 0 % | 3.6 | 92 % | 8977.2 |
| constantine | 21 % | 18.0 | 25 % | 69 % | 76 % | 91.7 | 68 % | 27 % | 48 % | 21 % | 226.6 | 33 % | 0 % | 3.5 | 69 % | 9197.3 |
| fall | 3 % | 25.6 | 56 % | 42 % | 94 % | 79.2 | 70 % | 24 % | 29 % | 1 % | 130.3 | 13 % | 0 % | 4.8 | 73 % | 12769.7 |
| hannibal | 19 % | 9.6 | 35 % | 55 % | 36 % | 52.0 | 72 % | 16 % | 43 % | 25 % | 131.3 | 41 % | 0 % | 1.0 | 83 % | 14472.0 |
| napoleon | 10 % | 36.7 | 33 % | 63 % | 85 % | 122.5 | 73 % | 18 % | 32 % | 1 % | 176.0 | 12 % | 0 % | 5.1 | 66 % | 14612.6 |
| wwii | 35 % | 9.9 | 57 % | 41 % | 74 % | 26.5 | 75 % | 15 % | 31 % | 9 % | 95.5 | 43 % | 0 % | 6.4 | 81 % | 11571.0 |

### The original's AI in every seat

Its battles are not in the order log, so attacks and their odds are missing.

| Games | cities lost | empty | one guard | held by <=1 | idle 10+ | built | never moved | ships laden | in reach | never attacked | gold |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| alexander | 4.8 | 46 % | 36 % | 26 % | 12 % | 99.4 | 24 % | 17 % | 2.4 | 94 % | 679.9 |
| bronze | 18.5 | 32 % | 45 % | 28 % | 10 % | 330.0 | 43 % | 14 % | 2.8 | 71 % | 1303.9 |
| civilwar | 1.0 | 61 % | 25 % | 34 % | 19 % | 93.6 | 49 % | 0 % | 4.4 | 98 % | 2179.8 |
| constantine | 3.1 | 34 % | 53 % | 55 % | 14 % | 231.9 | 12 % | 12 % | 4.3 | 97 % | 2070.1 |
| fall | 14.4 | 45 % | 37 % | 24 % | 10 % | 200.1 | 23 % | 7 % | 4.8 | 93 % | 741.7 |
| hannibal | 7.9 | 23 % | 47 % | 24 % | 7 % | 291.4 | 10 % | 4 % | 1.4 | 97 % | 7083.1 |
| napoleon | 4.8 | 54 % | 35 % | 16 % | 22 % | 232.6 | 27 % | 2 % | 6.8 | 93 % | 1895.8 |
| wwii | 2.2 | 11 % | 49 % | 21 % | 18 % | 94.1 | 41 % | 3 % | 4.6 | 95 % | 1712.9 |

### What looks foolish to a person watching

Fall of Rome, seed 1, `builtin-1` for all, looked at in the browser client at turns 3, 12 and 25:

- Nearly every city shows a "1": one defender, on the border as in the interior.
- A stack of 24, later 34, Huns stands beside one city.
- Roman warships sail up and down the Adriatic without anybody on board; six soldiers stand in Sicily with nowhere to go.
- The West Romans hold 8,383 gold at turn 12 and 12,558 at turn 25 while they lose city after city.

## 2. Three causes, and a change for each

| | Cause | In numbers | Change |
| --- | --- | --- | --- |
| **1. Guards** | One defender a city wherever the city lies, chosen for its defence alone and never fortified | 74 to 94 % of city turns with at most one defender in seven of eight scenarios (the original's AI: 16 to 55 %); 90 % and more of the lost cities had none or one | Two to four guards where the enemy is near, one elsewhere; they fortify; soldiers are called over; a city that lacks guards builds them first |
| **2. Armies** | Soldiers walk by what is unseen, and attack by a rule that knows no hit points, fire power or walls; the 200 orders run out | 24 to 48 % of all steps lead back in seven of eight; 8 to 27 % of attacks at bad odds, 35 % for Byzantium; two thirds to nine tenths of the objectives in reach never attacked; at the cap in 19 % of turns (Hannibal), 21 % (Constantine), 35 % (WWII; the Axis and the Allies in every one) | One map of distances to the enemy a turn, and armies follow it; they gather before a city; an attack is weighed by the real chance of the battle and what falls or is lost; 1,000 orders |
| **3. Gold** | Never spent | 4,400 to 14,600 gold a civ at the end, 30,000 for the empires (the original's AI: 700 to 7,100) | Each turn guards are bought where they lack, then soldiers where the front is nearest |

Not among the three: ships carry nobody (0 % laden in all eight).

## 3. How it is judged

Written on 2026-12-27, before the first judged game.

- **Tuning**: seeds 1 to 12 only. The parts are switched on one after another.
- **Judged, each part once, on seeds nobody has looked at**: part 1 on 1001 to 1012, part 2 on 1013 to 1024, part 3 on 1025 to 1036. Each time `builtin-2` with the new part against `builtin-2` without it (part 1: against `builtin-1`), alone among `builtin-1`, in 15 seats: Fall of Rome 1, 6, 7; Bronze Age 4, 5; Hannibal 1, 6; WWII 1, 3; American Civil War 5, 6; Napoleon 3, 6; Alexander 1; Constantine 5.
- **Then the whole**, on 1037 to 1048: the same seats against `builtin-1` alone among the original's AI, and `builtin-2` in all seats.
- **Measured**: objectives at the deadline, a major one three.
- **A part holds up** if the mean over all seats is higher with *chance alone* below 0.01 (pairs by seed, signs swapped, as in the bench), and no scenario is clearly worse: none with a loss at *chance alone* below 0.01, its seats taken together.
- The unit is the seed: the difference is averaged over the seats first, so that seats that share a game count once.
- What does not hold up is taken out.

Tried in tuning (seeds 1 to 4, 8 seats, among `builtin-1` and among the original's AI) and left out: city walls on the border, and three guards for a small threat. Sums over the seats: 161 and 328 objectives without, 148 and 325 with walls, 162 and 327 with more guards. That is no difference four seeds can show, so nothing more was tuned by such knobs.

## 4. Results

The games, a line each: [data/builtin-2](data/README.md).

### The parts, one seat among `builtin-1`

Objectives of the seat at the deadline without and with the part, in brackets how often chance alone does as much.

| | Guards | Armies | Gold |
| --- | ---: | ---: | ---: |
| **alexander** | 1.5 → 17.5 (under 0.001) | 20.8 → 22.4 (0.054) | 21.7 → 27.8 (under 0.001) |
| **bronze** | 9.7 → 12.8 (0.003) | 13.4 → 13.0 (0.732) | 13.0 → 21.0 (under 0.001) |
| **civilwar** | 29.3 → 30.6 (0.018) | 32.0 → 33.3 (0.077) | 33.1 → 53.2 (under 0.001) |
| **constantine** | 19.4 → 19.8 (0.516) | 19.5 → 21.0 (0.020) | 21.1 → 23.2 (0.002) |
| **fall** | 21.0 → 25.1 (under 0.001) | 25.3 → 27.1 (0.061) | 28.2 → 30.8 (0.016) |
| **hannibal** | 20.3 → 20.3 (1.000) | 21.0 → 22.5 (0.025) | 22.5 → 29.3 (under 0.001) |
| **napoleon** | 11.5 → 15.6 (0.001) | 15.8 → 21.3 (under 0.001) | 23.8 → 40.2 (under 0.001) |
| **wwii** | 23.4 → 24.4 (0.015) | 24.5 → 26.8 (0.002) | 27.4 → 47.1 (under 0.001) |
| **all** | 18.2 → 21.3 (under 0.001) | 22.0 → 23.9 (under 0.001) | 24.4 → 35.0 (under 0.001) |

**All three hold up**: each is better over all seats in 12 of 12 seeds, and no scenario is worse at the limit set. Nothing was taken out.

- **Gold** does by far the most.
- **Armies** do least. The gain is small in every scenario but Napoleon; in the Bronze Age there is none.
- Guards bring nothing in Hannibal, and in Constantine too little to tell from chance.
- Among single seats, the Bronze Age's 5 lost by the armies (13.8 → 10.8, chance 0.021) and the Fall of Rome's 6 by the gold (36.8 → 33.8, chance 0.088). With 45 seats looked at, two such are to be expected.

### A correction after part 3: no stepping to and fro

The audit of the three parts showed Hannibal worse than before: 46 % of all steps led back. A trace of the orders said why: before a way that was closed a soldier might step sideways, to a tile as near to the enemy as its own, and it swung between two tiles for forty turns. Now it does not step sideways onto one of the last twelve places it left. On seeds 1 and 2 of Hannibal the steps back fell from 48 % to 9 %.

Written on 2026-12-27, before its games: judged on **seeds 1049 to 1060**, one seat among `builtin-1`, with and without. It stays if the objectives over all seats are not lower with *chance alone* below 0.05, and no scenario is worse below 0.01; it is there for the eye, so a gain is not asked for.

The games of the whole policy (1037 to 1048) had begun without it. They were stopped after the 180 of `builtin-1` among the original's AI, which it does not touch, and 12 of `builtin-2`, which nobody looked at and which are thrown away. The whole is played with the correction, or without it if it falls.

**It stays.** Objectives over all seats 35.2 without and 35.5 with it (chance alone 0.514): no difference. The scenarios lie between 34.4 → 33.1 (Fall of Rome, chance 0.307) and 37.8 → 40.2 (Napoleon, chance 0.077), and none is worse at the limit set.

### The whole, against the AI that ships

Written on 2026-12-27, before its games. While `builtin-2` was judged, `original-units-1` changed on `main` (pull request 912: its units remember who has noticed them). So the comparison among the original's AI is played twice: on the build of the judged parts with seeds 1037 to 1048, and on the build merged with `main` with **seeds 1061 to 1072**, both sides anew. The rule is that of the parts: `builtin-2` holds up if its mean over all seats is higher than `builtin-1`'s with *chance alone* below 0.01, and no scenario is worse below 0.01. A scenario that is worse is named, whatever its chance.

**First comparison, seeds 1037 to 1048**, one seat among the original's AI as it was before pull request 912. Objectives of the seat at the deadline:

| | `builtin-1` | `builtin-2` |
| --- | ---: | ---: |
| alexander | 0.0 | 12.2 |
| bronze | 0.0 | 13.0 |
| civilwar | 12.8 | 30.8 |
| constantine | 8.7 | 21.1 |
| fall | 3.2 | 18.6 |
| hannibal | 9.2 | 25.0 |
| napoleon | 3.5 | 12.0 |
| wwii | 7.1 | 18.6 |
| **all** | **5.6** | **19.2** |

Better in 12 of 12 seeds in every scenario (chance alone under 0.001), and no single seat is worse. **It holds up.**

**`builtin-2` in every seat**, the same seeds: a warning for whoever wants to watch. In Napoleon and Constantine the fronts hardly move: after a whole game every power holds within 0.4 objectives of what it began with in Napoleon, and within 1.2 in Constantine. The bot keeps its own cities better than it takes well-kept ones. The other six move: in the Fall of Rome the West Romans fall from 35 to 18, in the Bronze Age the third power loses half of its objectives, and in the American Civil War the fourth power loses all it had. A game with one or two seats of `builtin-2` among another bot has more to see.

**Second comparison, seeds 1061 to 1072**, merged with `main` dd0b8075, `original-units-1` as it is now:

| | `builtin-1` | `builtin-2` |
| --- | ---: | ---: |
| alexander | 0.0 | 11.6 |
| bronze | 0.0 | 11.7 |
| civilwar | 14.2 | 30.9 |
| constantine | 9.8 | 21.8 |
| fall | 2.8 | 16.7 |
| hannibal | 9.4 | 25.2 |
| napoleon | 3.8 | 12.4 |
| wwii | 8.4 | 18.3 |
| **all** | **6.0** | **18.7** |

Better in 12 of 12 seeds in every scenario (chance alone under 0.001), no single seat worse. **It holds up against the AI that ships.**

### Once more, by the rules the scenarios ask ToTPP for

Written on 2026-12-28, before its games. Since pull request 920 a new game follows what its scenario asks ToTPP for. Four of the eight ask: the Fall of Rome, the Bronze Age, Hannibal and Constantine. Outside a city only the beaten defender dies there, a city keeps its citizens, and roads, rivers and rails carry otherwise. All games above were played without. So these four, 8 seats, are played once more among the original's AI, on **seeds 1073 to 1084**, `builtin-1` and `builtin-2` anew. The rule is the same: higher over all seats with *chance alone* below 0.01, no scenario worse below 0.01. `builtin-2` is not fitted to these rules: it still counts a whole stack in the open as falling.

| | `builtin-1` | `builtin-2` |
| --- | ---: | ---: |
| bronze | 0.0 | 17.3 |
| constantine | 11.7 | 23.5 |
| fall | 2.6 | 19.6 |
| hannibal | 11.8 | 25.8 |
| **all four** | **5.4** | **21.1** |

Better in 12 of 12 seeds in each (chance alone under 0.001), no single seat worse. **It holds up by these rules too.** The other four scenarios ask for nothing: 14 of their games of the second comparison were played again and ended alike.

**And with the rows about buying.** Written on 2026-12-28, before its games. Pull request 924 added more rows; of the eight scenarios the Bronze Age and Constantine have them: there a city that has bought may not change what it builds, and a computer's civ may have more units. Buying is what helped most, so these two are played once more on **seeds 1085 to 1096**, 3 seats, by the same rule.

Bronze Age 0.1 → 18.0, Constantine 11.8 → 23.2, both together 4.0 → 19.8, better in 12 of 12 seeds (chance alone under 0.001), no single seat worse. **It holds up.**

### What the eye sees: the audit again

One bot in all seats, seeds 1 to 4, `builtin-1` → `builtin-2` with the correction, on the merged build, before the ToTPP rules.

| | Cities held by one or none | Steps back | Back into a city | Attacks at bad odds | Attacks won | Gold at the end |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| alexander | 90 → 39 % | 29 → 13 % | 51 → 12 % | 8 → 5 % | 87 → 88 % | 4,425 → 106 |
| bronze | 85 → 56 % | 2 → 4 % | 1 → 4 % | 16 → 11 % | 78 → 87 % | 11,133 → 277 |
| civilwar | 80 → 65 % | 24 → 18 % | 18 → 13 % | 8 → 25 % | 82 → 79 % | 8,977 → 251 |
| constantine | 76 → 40 % | 48 → 21 % | 48 → 25 % | 27 → 9 % | 68 → 88 % | 9,197 → 158 |
| fall | 94 → 48 % | 29 → 21 % | 37 → 18 % | 24 → 14 % | 70 → 82 % | 12,770 → 235 |
| hannibal | 36 → 32 % | 43 → 8 % | 56 → 8 % | 16 → 31 % | 72 → 72 % | 14,472 → 256 |
| napoleon | 85 → 27 % | 32 → 22 % | 32 → 20 % | 18 → 6 % | 73 → 91 % | 14,613 → 295 |
| wwii | 74 → 38 % | 31 → 22 % | 40 → 14 % | 15 → 6 % | 75 → 92 % | 11,571 → 380 |

What did not get better:

- **Attacks at bad odds** rose in the American Civil War (8 → 25 %) and in Hannibal (16 → 31 %).
- **Among its own kind it takes few cities.** Cities that changed hands in one game (seed 1, same bot in all seats, `original-units-1` / `builtin-1` / `builtin-2`): Napoleon 49 / 270 / 6, Constantine 40 / 388 / 22, Alexander 27 / 116 / 12, Fall of Rome 114 / 228 / 62, Bronze Age 143 / 443 / 170. Much of `builtin-1`'s was empty cities passing to and fro.
- **A strong city stops it.** In the first game below 65 Huns stand before Rome at the end, and its six defenders hold.
- **The Huns are a gamble.** In the last twelve games of that seat they ended with 0, 1, 4, 11, 20, 23, 27, 34, 34, 35, 36 and 38 objectives.
- **Stacks in the open** are overrated in the four scenarios where only the beaten defender dies.
- **Ships** still carry nobody.

### Seconds a game

Seed 1, one bot in all seats, to the deadline, one game at a time on an idle machine, the four with ToTPP rows by those; in brackets the slowest turn.

| | Turns | `original-units-1` | `builtin-1` | `builtin-2` |
| --- | ---: | ---: | ---: | ---: |
| alexander | 149 | 5 (0.08) | 6 (0.08) | 3 (0.04) |
| bronze | 149 | 27 (0.28) | 23 (0.23) | 23 (0.22) |
| civilwar | 83 | 7 (0.25) | 5 (0.10) | 5 (0.09) |
| constantine | 185 | 41 (0.32) | 54 (0.46) | 24 (0.26) |
| fall | 111 | 24 (0.35) | 13 (0.17) | 18 (0.31) |
| hannibal | 203 | 59 (0.53) | 73 (0.57) | 64 (0.51) |
| napoleon | 119 | 11 (0.16) | 21 (0.25) | 12 (0.16) |
| wwii | 45 | 10 (0.32) | 11 (0.37) | 10 (0.24) |

## 5. Games worth watching

Chosen from the judged games because the seat gained much, so they are the best of twelve and not the usual course. Each was played again on the final build and looked at in the browser. The other seats are the original's AI.

**The Huns before Rome** (Fall of Rome, seed 1081): from 10 cities and 8 objectives to 47 and 38, more than any other power. They take the Balkans, Constantinople and most of Italy, and at the end 65 of them stand before Rome, which holds. With `original-units-1` in their seat the same seed gives them 17 objectives, with `builtin-1` none. The mean of `builtin-2` there: 21.9.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=1081 --bots=original-units-1,7=builtin-2 --follow=Huns
```

**Alexander goes east** (Alexander, seed 1071): Macedonia from 3 cities and 7 objectives to 16 and 17, most of it in the last forty turns, against a Persia that itself grows from 8 cities to 24. With the original's AI Macedonia ends at 8 objectives. The mean: 11.6.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ALEXANDR/Alexandr.scn --seed=1071 --bots=original-units-1,1=builtin-2 --follow=1
```

**The Confederates cross the Ohio** (American Civil War, seed 1062): from 26 objectives to 37, with Louisville, Cincinnati and Indianapolis, while the Federals fall from 30 to 23. With the original's AI the Confederates end at 25. The mean: 29.9.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/CIVILWAR/civilwar.SCN --seed=1062 --bots=original-units-1,6=builtin-2 --follow=6
```

## 6. Strong cities: which soldiers, what a stack is worth, storms

**Question.** Armies of `builtin-2` stand before walled cities with chances of 0 to 0.3 and gold keeps buying the soldier they already have. Does it play better if it asks who holds the cities near, and what a lost attack leaves for the next?

- **stack**: where a scenario asks ToTPP for `NoStackKills`, a stack in the open is worth the one defender that dies, not all of it.
- **type**: the soldier that is bought is the one that beats the three nearest foreign garrisons, as last seen, for its price: walls, ground, a veteran and types that ignore walls all count.
- **storm**: a lost attack on a city counts for what it wears off, if three others stand ready to follow.

The weights were chosen on seeds 1 to 12; those games judge nothing.

**Criterion, written before the judged games.** All without: `builtin-2` as it is on `main`, on the same engine.

1. *Parts*, seeds 1113 to 1124, one seat among `original-units-1`: the whole against the whole less one part. A part stays only if the mean over all seats is higher with it. `stack` can only show in the four scenarios with ToTPP rows.
2. *Whole* (what is left after 1), seeds 1101 to 1112, one seat among `original-units-1`: it holds if it is higher over all seats, by chance alone in less than 1 of 100, and no scenario is worse by the same measure. Seat 4 of the Bronze Age was worse in the tuning (17.7 to 13.6) and is reported by itself.
3. The same seats among `builtin-1`, seeds 1125 to 1136: it must not be worse over all.
4. `builtin-2` in every seat, seeds 1101 to 1104: cities changing hands, bad odds, steps back and seconds a game are reported, not judged.

**Result, parts** (180 games a row, seeds 1113 to 1124; the whole: 23.2 of 100):

| Left out | Without it | Difference | Seeds better, worse | Chance alone | Kept |
| --- | ---: | ---: | :---: | ---: | :---: |
| stack | 23.0 | +0.1 | 5, 7 | 0.774 | yes |
| type | 22.0 | +1.2 | 10, 1 | 0.003 | yes |
| storm | 22.1 | +1.1 | 10, 2 | 0.006 | yes |

`stack` stays because the criterion asks for no more than a higher mean, and because it is what the rule of the scenario says; the games do not show that it helps. `type` is worth most to Carthage (21.7 to 36.9) and to both seats of World War II (+4), and nothing or less to the Fall of Rome (21.2 to 19.6, 2 seeds better and 10 worse, 0.440). `storm` helps in World War II (+3.3), Napoleon (+1.9) and Hannibal (+1.2).

**Result, the whole** (seeds 1101 to 1112, one seat among `original-units-1`):

| Seats | Without | With | Difference | Seeds better, worse | Chance alone |
| --- | ---: | ---: | ---: | :---: | ---: |
| alexander, 1 | 8.9 | 10.1 | +1.2 | 4, 2 | 0.188 |
| bronze, 4 | 16.9 | 19.8 | +2.9 | 7, 5 | 0.354 |
| bronze, 5 | 20.3 | 27.2 | +6.8 | 11, 0 | under 0.001 |
| civilwar, 5 | 32.2 | 33.0 | +0.8 | 7, 4 | 0.311 |
| civilwar, 6 | 28.8 | 30.8 | +2.0 | 8, 3 | 0.118 |
| constantine, 5 | 23.3 | 25.2 | +1.9 | 9, 3 | 0.014 |
| fall, 1 | 17.1 | 18.8 | +1.8 | 8, 4 | 0.375 |
| fall, 6 | 14.4 | 19.4 | +5.0 | 8, 4 | 0.168 |
| fall, 7 | 23.6 | 22.1 | -1.5 | 5, 7 | 0.820 |
| hannibal, 1 | 31.0 | 32.4 | +1.4 | 4, 0 | 0.125 |
| hannibal, 6 | 21.2 | 37.1 | +15.9 | 12, 0 | under 0.001 |
| napoleon, 3 | 14.8 | 16.0 | +1.2 | 7, 3 | 0.346 |
| napoleon, 6 | 8.8 | 9.8 | +1.1 | 6, 0 | 0.031 |
| wwii, 1 | 18.0 | 19.8 | +1.8 | 7, 4 | 0.190 |
| wwii, 3 | 21.3 | 27.7 | +6.3 | 12, 0 | under 0.001 |
| **alexander** | 8.9 | 10.1 | +1.2 | 4, 2 | 0.188 |
| **bronze** | 18.6 | 23.5 | +4.9 | 10, 2 | 0.011 |
| **civilwar** | 30.5 | 31.9 | +1.4 | 7, 1 | 0.078 |
| **constantine** | 23.3 | 25.2 | +1.9 | 9, 3 | 0.014 |
| **fall** | 18.4 | 20.1 | +1.8 | 6, 6 | 0.471 |
| **hannibal** | 26.1 | 34.8 | +8.7 | 12, 0 | under 0.001 |
| **napoleon** | 11.8 | 12.9 | +1.1 | 8, 3 | 0.115 |
| **wwii** | 19.7 | 23.8 | +4.1 | 11, 1 | 0.001 |
| **all** | 20.0 | 23.3 | +3.2 | 11, 0 | under 0.001 |

It holds: 20.0 to 23.3 over all seats, better in 11 seeds and worse in none, by chance alone in less than 1 of 1,000, and no scenario is worse. Seat 4 of the Bronze Age, worse in the tuning, is better here (16.9 to 19.8). Most goes to Carthage (Hannibal 6), to seat 5 of the Bronze Age and to seat 3 of World War II.

**Result, the same seats among `builtin-1`** (seeds 1125 to 1136):

| Seats | Without | With | Difference | Seeds better, worse | Chance alone |
| --- | ---: | ---: | ---: | :---: | ---: |
| alexander, 1 | 28.1 | 27.9 | -0.2 | 3, 4 | 0.766 |
| bronze, 4 | 32.3 | 37.3 | +5.0 | 10, 2 | 0.043 |
| bronze, 5 | 24.8 | 32.3 | +7.6 | 11, 1 | 0.003 |
| civilwar, 5 | 46.9 | 56.1 | +9.2 | 12, 0 | under 0.001 |
| civilwar, 6 | 58.3 | 59.7 | +1.3 | 10, 0 | 0.002 |
| constantine, 5 | 26.4 | 40.2 | +13.8 | 12, 0 | under 0.001 |
| fall, 1 | 45.9 | 52.2 | +6.2 | 10, 2 | 0.042 |
| fall, 6 | 41.8 | 47.0 | +5.2 | 8, 4 | 0.115 |
| fall, 7 | 16.6 | 45.9 | +29.3 | 12, 0 | under 0.001 |
| hannibal, 1 | 31.0 | 31.1 | +0.1 | 1, 0 | 1.000 |
| hannibal, 6 | 26.5 | 37.0 | +10.5 | 12, 0 | under 0.001 |
| napoleon, 3 | 42.9 | 44.8 | +1.9 | 11, 0 | under 0.001 |
| napoleon, 6 | 32.1 | 42.1 | +10.0 | 10, 2 | 0.011 |
| wwii, 1 | 44.3 | 53.3 | +9.0 | 11, 0 | under 0.001 |
| wwii, 3 | 52.2 | 57.1 | +4.8 | 12, 0 | under 0.001 |
| **alexander** | 28.1 | 27.9 | -0.2 | 3, 4 | 0.766 |
| **bronze** | 28.5 | 34.8 | +6.3 | 12, 0 | under 0.001 |
| **civilwar** | 52.6 | 57.9 | +5.2 | 12, 0 | under 0.001 |
| **constantine** | 26.4 | 40.2 | +13.8 | 12, 0 | under 0.001 |
| **fall** | 34.8 | 48.4 | +13.6 | 12, 0 | under 0.001 |
| **hannibal** | 28.8 | 34.0 | +5.3 | 12, 0 | under 0.001 |
| **napoleon** | 37.5 | 43.5 | +6.0 | 10, 2 | 0.004 |
| **wwii** | 48.3 | 55.2 | +6.9 | 12, 0 | under 0.001 |
| **all** | 36.7 | 44.3 | +7.6 | 12, 0 | under 0.001 |

Better in all twelve seeds, and in every scenario but Alexander, which is even.

These games were played before a slip was mended: `builtin-2` counted distances across the edge of a map the wrong way round, as if round worlds were flat and flat ones round. In a look at 50 turns of each scenario the mending changed the games of Hannibal and Alexander only.

So the three seats of those two scenarios were played again on the mended code, on the seeds of the whole: Alexander 1 12.8 instead of 10.1 (0.168), Hannibal 1 32.2 instead of 32.4, Hannibal 6 36.9 instead of 37.1. The result stands.

**`builtin-2` in every seat** (seeds 1101 to 1104, `bot_audit`, reported and not judged; each pair is without and with the siege):

| Scenario | Cities lost a civ | Attacks a civ | At bad odds | Steps back |
| --- | ---: | ---: | ---: | ---: |
| Fall of Rome | 9.0, 9.1 | 191, 217 | 14 %, 15 % | 21 %, 19 % |
| Bronze Age | 23.0, 19.4 | 246, 293 | 10 %, 9 % | 6 %, 6 % |
| Hannibal | 9.0, 10.5 | 369, 443 | 31 %, 26 % | 11 %, 5 % |
| World War II | 2.4, 3.9 | 111, 106 | 6 %, 13 % | 23 %, 23 % |
| Civil War | 1.6, 1.9 | 75, 73 | 25 %, 28 % | 16 %, 17 % |
| Napoleon | 0.7, 1.0 | 284, 287 | 7 %, 6 % | 21 %, 21 % |
| Alexander | 1.6, 2.4 | 101, 96 | 5 %, 6 % | 14 %, 16 % |
| Constantine | 2.8, 3.2 | 278, 269 | 9 %, 17 % | 23 %, 24 % |

A little more changes hands in seven of eight, but the fronts of Napoleon, the Civil War and Alexander stay stiff. More attacks at bad odds are the price of storms.

A whole game with it in every seat, seed 1101, one run each on a busy machine: Fall of Rome 17.5 s without and 19.2 s with (`builtin-1`: 14.0), Bronze Age 24.9 and 35.6 (25.6), Hannibal 80.9 and 119.1 (57.5), World War II 10.9 and 11.3 (11.4).

**Games worth watching**, the best of twelve on a build merged with `main` of 28 December (`281588d5`), so not the usual course. Section 5's games play differently now. The end was counted by the arena; they were not looked at in the browser again. The other seats are the original's AI.

- **The Huns** (Fall of Rome, seed 1102): from 10 cities and 8 objectives to 52 and 40, against 24 for West Rome, a decisive victory by the count of the scenario. In the twelve seeds they end between 3 and 40.
- **Seat 4 of the Bronze Age** (seed 1111): from 16 cities and 6 objectives to 76 and 32, a marginal victory by the scenario's own count.
- **Carthage** (Hannibal, seed 1111): from 18 cities and 12 objectives to 90 and 37, against 9 for Rome.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=1102 --bots=original-units-1,7=builtin-2 --follow=7
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1111 --bots=original-units-1,4=builtin-2 --follow=4
cargo run --release -p totui --bin totplay -- --watch=Scenario/Hannibal/Hannibal.scn --seed=1111 --bots=original-units-1,6=builtin-2 --follow=6
```

**What it does not know: that a unit may be the game.** On that build a new game of Hannibal goes on to the author's second part when four cities have fallen, and from then on it ends when the unit Hannibal is killed. In 3 of the 12 seeds (1102, 1105 and 1112) the game of Carthage stopped at turn 71 or 78 without a verdict; played again to look, all three end with the author's message "HANNIBAL IS DEAD! You have lost! The war has failed!".

## 7. Over the water

**Question.** Soldiers of `builtin-2` who can reach no enemy by land stand at home or wander. Does it play better if they cross the sea? Taken from the games of a person: soldiers gather in the port nearest to a good beach; a wave sails when it has two men more than the city behind the beach was last seen to have, or after a wait with three; the ships keep to that beach and come back for the next wave; gold buys a ship first only when a whole wave sleeps in the port.

Tuned on seeds 1 to 4 in the thirteen seats that had voyages in a first look at seven seats of eight scenarios: Hannibal 1 and 6, Napoleon 6, Alexander 2, Bronze Age 1, 6 and 7, World War II 6, Constantine 1, Crusades 1 and 6, Fall of Rome 2 and 4. Those games judge nothing. Larger waves (twice the defenders and two, at least five) were no better there and are not used.

**Criterion, written before the judged games.** Without: `builtin-2` with section 6.

1. The thirteen seats, seeds 1137 to 1148, one seat among `original-units-1`: ships hold if the mean over all seats is higher, by chance alone in less than 1 of 100, and no scenario is worse by the same measure.
2. The same seats among `builtin-1`, seeds 1149 to 1160: not worse over all.
3. The fifteen seats of section 6, seeds 1161 to 1164, among `original-units-1`: reported, to see what ships change where the war is on land.

**The build** (added after one file of the side without ships had been played on an older one, and before any game with ships; that file is thrown away). Both sides stand on `main` of 28 December (`73910e0b`). There a game of Hannibal goes on to the author's second part when Placentia, Hadria, Croton and Lilybaeum have fallen, and ends when the unit Hannibal is killed. Ships make Lilybaeum fall sooner, so such games may stop sooner, at fewer points. They count as they come out. To tell the two apart, seats 1 and 6 of Hannibal are played on the older build with one part too, the same seeds; that is reported and not judged.

**Result** (seeds 1137 to 1148, one seat among `original-units-1`):

| Seats | Without | With | Difference | Seeds better, worse | Chance alone |
| --- | ---: | ---: | ---: | :---: | ---: |
| alexander, 2 | 5.0 | 6.6 | +1.6 | 5, 3 | 0.430 |
| bronze, 1 | 3.8 | 2.3 | -1.5 | 4, 4 | 0.336 |
| bronze, 6 | 4.8 | 5.9 | +1.2 | 5, 2 | 0.156 |
| bronze, 7 | 2.5 | 4.2 | +1.8 | 6, 1 | 0.062 |
| constantine, 1 | 2.7 | 1.7 | -1.0 | 3, 5 | 0.500 |
| crusades, 1 | 0.0 | 0.3 | +0.3 | 2, 0 | 0.500 |
| crusades, 6 | 29.3 | 26.7 | -2.7 | 4, 7 | 0.687 |
| fall, 2 | 4.9 | 4.2 | -0.8 | 3, 6 | 0.559 |
| fall, 4 | 9.7 | 10.8 | +1.1 | 8, 4 | 0.489 |
| hannibal, 1 | 31.2 | 34.3 | +3.1 | 7, 2 | 0.047 |
| hannibal, 6 | 37.0 | 41.4 | +4.4 | 11, 1 | 0.033 |
| napoleon, 6 | 10.1 | 10.0 | -0.1 | 4, 5 | 1.000 |
| wwii, 6 | 18.2 | 19.8 | +1.6 | 8, 4 | 0.141 |
| **alexander** | 5.0 | 6.6 | +1.6 | 5, 3 | 0.430 |
| **bronze** | 3.7 | 4.2 | +0.5 | 6, 3 | 0.488 |
| **constantine** | 2.7 | 1.7 | -1.0 | 3, 5 | 0.500 |
| **crusades** | 14.7 | 13.5 | -1.2 | 4, 7 | 0.728 |
| **fall** | 7.3 | 7.5 | +0.2 | 7, 4 | 0.896 |
| **hannibal** | 34.1 | 37.9 | +3.8 | 11, 1 | 0.012 |
| **napoleon** | 10.1 | 10.0 | -0.1 | 4, 5 | 1.000 |
| **wwii** | 18.2 | 19.8 | +1.6 | 8, 4 | 0.141 |
| **all** | 12.2 | 12.9 | +0.7 | 7, 5 | 0.190 |

**Ships do not hold** in this test; section 9 asks again with four times the seeds, and there they do. The mean is higher by 0.7, by chance alone in 19 of 100 such cases; less than 1 of 100 was asked. So `builtin-2` did not go over the water then, and points 2 and 3 of the criterion were not played.

What the ships are good for is Hannibal. Without them Carthage ended at 37 objectives and a stalemate in all twelve games; with them at 43 and a marginal victory in eleven. The twelfth stopped at turn 65 with 24 objectives. The seat was one of thirteen and is not a test of its own: 0.033 for it, 0.012 for the two seats together. Hannibal on the older build with one part was not played after all, as nothing depends on it any more.

The code stays as a skill for the characters, `skills/landing.rs`, which know whether their war is won over the sea. There it orders its soldiers and ships by itself, and a caller may name the cities it goes for. Before it was made to stand alone its games were the same, order for order, as those of the draft in eight scenarios. Standing alone under `builtin-2`, on tuning seeds 1 to 4, it took Carthage to 43, 43, 37 and 43 objectives; that shows that it works, not how well.

## 8. A unit the game hangs on

**Question.** Where the scenario ends the game as lost when a named unit of one's own dies, does `builtin-2` play better if it keeps that unit out of every fight? It knows such units from the scenario's events, as a person knows them from the messages: UNITKILLED of a type by its name, with its own civ as the defender, and ENDGAME for it. The unit goes to the safest city it can reach by land, first of all far from the enemy (in a city that is attacked the best defender fights, and that may be this unit), and is neither guard nor army. Of the installed scenarios only Hannibal has such an event, from its second part on.

It is a skill for any policy, `skills/keep.rs`.

**Criterion, written before the judged games.** Seat 6 of Hannibal among `original-units-1` and among `builtin-1`, seeds 1165 to 1188, both sides with the ships of section 7. The skill stays if with it no more games end by the death of Hannibal than without, and the mean of the objectives is not lower by chance alone in less than 1 of 100. Whether it was needed is a second question: if hardly a game ends that way without it, these games cannot show its use, and that is said. Seeds 1102, 1105 and 1112 were looked at before and judge nothing.

Added when section 7 was judged and before any of these games was looked at: since `builtin-2` keeps to the land, the same is played without ships as well, same seeds and line-ups. Those games decide for `builtin-2`; the ones with ships are for the characters.

**Result** (48 games a row: seeds 1165 to 1188 among each of the two; build `73910e0b`):

| Carthage | Ended by Hannibal's death | Objectives, mean | Chance alone | Marginal victories |
| --- | ---: | ---: | ---: | ---: |
| ashore, without the skill | 2 | 36.0 | | 1 |
| ashore, with it | 0 | 37.1 | 0.027 | 3 |
| with ships, without the skill | 5 | 41.5 | | 43 |
| with ships and the skill | 0 | 43.0 | 0.125 | 48 |

"Ended by his death" are the games that stopped before the last turn without a verdict; the author's message was looked up in the two without ships, not in the five with them.

**The skill holds and stays in `builtin-2`.** No game ends that way with it, and the mean is not lower. Few games end that way without it, so by the count of the games alone the use is likely and not sure (7 of 96 against none). With ships Carthage then wins all 48, 47 of them at 43 objectives and one at 42.

## 9. Ships once more, in a test that is large enough

**Why Carthage?** A guess was that ships help where no target by land is left. A count of two games a seat says no: Carthage has a front by land and a voyage at once in 99 to 100 of 100 turns. Another guess was gold: Carthage spends about 180,000 a game and 1 to 2 % of it on ships, most others 1,700 to 23,000 and some a tenth to a quarter of it on the sea. So the sea was given only the gold the land left over. On the tuning seeds 1 to 12 that is no better:

| Thirteen seats, seeds 1 to 12 | Mean | Difference | Seeds better, worse | Chance alone |
| --- | ---: | ---: | :---: | ---: |
| ashore | 11.1 | | | |
| ships as in section 7 | 12.7 | +1.6 | 9, 3 | 0.046 |
| ships with the gold left over | 12.4 | +1.3 | 8, 4 | 0.078 |

The rule about gold is dropped. The ships as they were do better here, in twelve of thirteen seats, than in the judged games of section 7 (+0.7). The mean difference spreads by about 2 from seed to seed, so twelve seeds cannot tell a gain of 1 from chance. The question may have been put to too few games.

**Question.** Do the ships of section 7, unchanged, make `builtin-2` better at large, by a gain worth having?

**Criterion, written before the judged games.** Both sides on `main` of 28 December (`73910e0b`), with the unit kept back (section 8). The thirteen seats of section 7, one among `original-units-1`, 48 fresh seeds, 1189 to 1236. The games of section 7 and the tuning are not added in.

1. Ships hold if the mean over all seats is higher, by chance alone in less than 1 of 100, and no scenario is worse by the same measure.
2. And not for Carthage's sake only: the mean over the eleven seats outside Hannibal must be higher too, by chance alone in less than 5 of 100.
3. If 1 or 2 fails, ships stay out of `builtin-2` and are not tried again without a new idea.

With a true gain of 1 such a test finds it in about 8 of 10 cases, with a gain of 0.7 in about 4 of 10. All 48 seeds are played before anything is read. Above 24 seeds `tools/bot_judge.py` draws 100,000 of the ways to swap instead of going through all.

**The build** (changed before any game was read): the first side had just begun on `73910e0b` when a step for `main` was announced that moves nearly every scenario game. Those games were stopped and deleted unread. Both sides stand on `2019d893` instead. Criterion and seeds are as above. The ships are those of section 7; only for a character with a road of its own (`second/road.rs`, new on that build) they keep still, which `builtin-2` never has.

**Result** (seeds 1189 to 1236, one seat among `original-units-1`):

| Seats | Without | With | Difference | Seeds better, worse | Chance alone |
| --- | ---: | ---: | ---: | :---: | ---: |
| alexander, 2 | 6.9 | 8.2 | +1.3 | 21, 17 | 0.112 |
| bronze, 1 | 2.4 | 3.3 | +0.9 | 26, 16 | 0.165 |
| bronze, 6 | 4.2 | 5.2 | +1.0 | 31, 13 | 0.006 |
| bronze, 7 | 3.1 | 4.2 | +1.1 | 28, 14 | 0.017 |
| constantine, 1 | 1.1 | 1.3 | +0.2 | 15, 13 | 0.252 |
| crusades, 1 | 0.0 | 0.0 | +0.0 | 1, 0 | 1.000 |
| crusades, 6 | 8.8 | 9.9 | +1.2 | 22, 20 | 0.636 |
| fall, 2 | 3.7 | 3.5 | -0.2 | 13, 16 | 0.652 |
| fall, 4 | 10.1 | 10.8 | +0.7 | 21, 24 | 0.414 |
| hannibal, 1 | 31.8 | 40.3 | +8.5 | 43, 4 | under 0.001 |
| hannibal, 6 | 36.9 | 42.3 | +5.4 | 45, 1 | under 0.001 |
| napoleon, 6 | 9.7 | 10.5 | +0.8 | 25, 14 | 0.047 |
| wwii, 6 | 17.1 | 17.9 | +0.8 | 26, 16 | 0.070 |
| **alexander** | 6.9 | 8.2 | +1.3 | 21, 17 | 0.112 |
| **bronze** | 3.2 | 4.2 | +1.0 | 28, 13 | 0.002 |
| **constantine** | 1.1 | 1.3 | +0.2 | 15, 13 | 0.252 |
| **crusades** | 4.4 | 5.0 | +0.6 | 22, 20 | 0.629 |
| **fall** | 6.9 | 7.1 | +0.2 | 22, 24 | 0.551 |
| **hannibal** | 34.3 | 41.3 | +7.0 | 46, 1 | under 0.001 |
| **napoleon** | 9.7 | 10.5 | +0.8 | 25, 14 | 0.047 |
| **wwii** | 17.1 | 17.9 | +0.8 | 26, 16 | 0.070 |
| **all** | 10.4 | 12.1 | +1.7 | 43, 4 | under 0.001 |

The same over the eleven seats outside Hannibal:

| Seats | Without | With | Difference | Seeds better, worse | Chance alone |
| --- | ---: | ---: | ---: | :---: | ---: |
| **eleven seats** | 6.1 | 6.8 | +0.7 | 29, 17 | 0.020 |

**Ships hold.**

1. The mean over all seats is higher by 1.7, by chance alone in less than 1 of 1,000. No scenario has a lower mean. The one seat with a lower mean is seat 2 of Fall of Rome, -0.2, which is chance (0.652).
2. Outside Hannibal the mean is higher by 0.7, by chance alone in 2 of 100; less than 5 was asked.

So `builtin-2` goes over the water now. How much it brings differs widely. The two sides of Hannibal carry most of the mean: Rome (seat 1) gains 8.5 objectives, Carthage (seat 6) 5.4. For Carthage it is the difference between a stalemate and a victory: without ships 47 of 48 games ended in a stalemate and one in a marginal victory, with ships 44 in a marginal victory. The gain elsewhere is small, about one point in ten, and clear by itself only in the Bronze Age (+1.0, 0.002). In the Crusades, Constantine and Fall of Rome nothing can be told from chance.

This is the second test of the same ships. The first, in section 7, had twelve seeds and missed its mark; its difference over all, +0.7, points the same way. The tests are not added up. Not played: ships among `builtin-1`, and `builtin-2` with ships in every seat.

**Games worth watching with ships**, the best of 48 and so not the usual course. Each was played again on this build, with the same end; they were not looked at in the browser. The other seats are the original's AI. The games named in sections 5 and 6 go differently on this `main`: the Huns of seed 1102, for one, now end with 1 objective. These replace them.

- **Carthage wins its war** (Hannibal, seed 1191): from 18 cities and 12 objectives to 102 and 43, a marginal victory. Rome is left with one city. This one is the usual course: 44 of 48 games end so.
- **Byzantium takes everything** (Crusades, seed 1231): from 12 cities and 9 objectives to 66 and 49, while Seljuks, French and Fatimids perish. Without ships the same seed gives 5. The mean is 9.9.
- **The free Greeks instead of Alexander** (Alexander, seed 1210): from 6 cities and 5 objectives to 32 and 27. They outlive everybody, Macedonia and Persia included, and the game ends early, in turn 114, for want of an enemy. Without ships the same seed gives 6. The mean is 8.2.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Hannibal/Hannibal.scn --seed=1191 --bots=original-units-1,6=builtin-2 --follow=6
cargo run --release -p totui --bin totplay -- --watch=Scenario/CRUSADES/crusades.scn --seed=1231 --bots=original-units-1,6=builtin-2 --follow=6
cargo run --release -p totui --bin totplay -- --watch=Scenario/ALEXANDR/Alexandr.scn --seed=1210 --bots=original-units-1,2=builtin-2 --follow=2
```
