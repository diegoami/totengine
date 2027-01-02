# Common fixes: what to try when a custom AI does not win

You have an AI for one side of a scenario and it loses. Most AIs lose for the same few reasons: point towns without guards, conquered towns lost the next
turn, riots, idle soldiers, unspent gold. Each remedy is a small file in [`tools/player/fixes/`](../../tools/player/fixes/). You switch it on by name,
and one command tries all of them on the same games.

## You are stuck: do this

Run everything from the repository's folder, with `CIVTOT_HOME` naming your Test of Time installation and the seat built:
`cargo build --release -p totui --example seat --example whole_game`.

1. **Look at why it loses.** `python3 tools/player/why_lost.py "Scenario/…/NAME.SCN" CIV 1-6 --keep /tmp/games` prints a page of facts about the standard AI on that side. It ends with
   `try: guard_objectives, use_idle`, the fixes for what it measured. ([How to read the page](why-lost.md).)
2. **Look at what a fix does.** `python3 tools/player/fixes/__init__.py guard_objectives` says what it is for, what it costs and when it does harm.
3. **Try them on practice seeds.** `python3 tools/player/try_fixes.py SCENARIO CIV 31001-31012 --player MODULE`. Each fix is played alone, then the best is kept and the rest are
   tried on top. You can stop it at any time; the same command goes on. For a first look take `--fixes` with the names from step 1.
4. **Nothing helps? Then the trouble is not one of these.** Read one lost game turn by turn and write the remedy yourself: copy the fix nearest to it, and try it the same way.
5. **Judge once.** Write the criterion down first, then play 24 seeds that nobody has played, with and without the fixes:
   `python3 tools/player/judge.py MODULE 32001-32024 --use '["guard_objectives"]'`. Write the result below, a miss too.

**A new game on an empty land** is another matter: `grow_cities`, `work_land`, `build_up`, `learn_govern` and `fly_home` belong together and replace the program's own housekeeping ([standard games](standard-games.md)). They go by the numbers of the Original game's Rules and were
tried in no scenario.

**Practice is not proof.** The winner of fifteen tries on twelve seeds looks better than it is: with no real effect at all, about one try in six still beats "one standard error".
Only step 5 says whether it helps.

## How to switch a fix on

In a program, one line:

```python
from fixes import fixed
PLAYER = fixed(MyPlayer, ["rehome", "calm_cities", {"hold_conquered": {"guards": 3}}])
```

In a tweak file for the standard AI the same list stands under `"use"`. The fixes give their orders after the moves of a turn, before its end, and some refuse an order of the
program (a guard that would march off). They know only what the side sees. A number in braces replaces a default.

**Money.** A fix pays at most `spend` gold a turn and never touches `reserve`. Two fixes that buy have a purse each, so together they can spend both.

## Which sort of player needs which

- **The standard AI** (and a program that only has a plan of attack) leaves towns empty, soldiers idle and gold unspent: begin with what `why_lost.py` names.
- **A program with guards, sieges and supply of its own** gains little and can lose: fixes that hold men back or send them elsewhere (`guard_objectives`, `use_idle`, a limit in `mixed_stacks`)
  undo its own plan. Try there only what it does not do at all: money, food, peace, the last days.
- **Any player:** a fix that shows 0 / 12 / 0 never had anything to do. Leave it out.

## Symptom and fix

| You see | Try | Its numbers | It costs | It does harm |
| --- | --- | --- | --- | --- |
| towns with points fall with one land unit or none in them | `guard_objectives` | `guards` 2, `front` 3, `days` 6, `spend` 150, `reserve` 50, `walls` True, `everywhere` False, `others` 0, `give_up` False, `prize` 0, `hoard` 4, `late` 60 | Men who do not attack: `guards` for each point town. Up to `spend` gold a turn, only for towns in danger. | An army that is already too small to take what is missing. |
| a town is taken and lost again within a few turns, with one unit or none in it | `hold_conquered` | `guards` 2, `turns` 6, `well` 0.5, `days` 3, `spend` 150, `reserve` 50, `walls` True | The army is smaller by `guards` for each conquest and waits for the wounded; up to `spend` gold a turn. | A war that is won by speed, or an army of few: then one guard, or none for towns without points. |
| points that lie in reach are never attacked, or attacked by single men; what one has is held and nothing is won | `take_objectives` | `armies` 2, `days` 8, `most` 12, `setout` 0.75, `storm` 0.6, `unknown` 3, `stack` 3, `nights` 2, `guards` 2, `front` 3, `patience` 8, `against` () | Up to `most` men in each of `armies` armies, who do nothing else. No gold: let spend_gold buy attackers. | Where every man is needed at home, and across the sea: it knows no ships. It attacks only whom we are at war with, and whoever is named in `against` (by number), where it breaks a treaty. |
| enemies stand before a town for days and choose their hour, and where attack is stronger than defence the town falls, guards or no | `sortie` | `near` 3, `odds` 0.6, `strikes` 30, `spend` 300, `reserve` 20, `build` True, `keep` 30 | Work and gold of the towns at the front; now and then the striker. | Where defence is stronger than attack, and for a side that has no land front. |
| a hundred units and no conquests: the attackers leave one by one and die one by one | `muster` | `least` 6, `most` 15, `patience` 14, `works` 0.5, `setout` 0.75, `storm` 0.6, `unknown` 3, `guards` 1, `front` 2, `leave` 2, `stack` 4, `odds` 0.7, `reach` 12, `wait` 10, `strikes` 3, `spend` 300, `reserve` 60, `shy` 0, `plain` 0.5, `blind` False, `busy` 3, `swift` 0, `bombs` True, `against` () | The work of `works` of the towns and up to `spend` gold a turn; no attacker does anything else until the army is full. | A side that is overrun while it gathers: give it guard_objectives as well. Across the sea: it knows no ships. Who is at peace with us is left alone unless named in `against` (by number). |
| a few walled towns decide, far away and never seen; armies gather for ever or break on the walls, and siege engines stand idle | `siege` | `least` 4, `most` 40, `patience` 25, `works` 0.5, `setout` 0.75, `storm` 0.6, `unknown` 3, `guards` 1, `front` 2, `leave` 2, `stack` 7, `odds` 0.7, `reach` 25, `wait` 10, `strikes` 3, `spend` 300, `reserve` 60, `shy` 0, `plain` 0.02, `blind` True, `busy` 99, `against` (), `escort` 4, `margin` 1.4 | The work of `works` of the towns, and up to `spend` gold a turn, for a long time before the first town falls. | A side that is attacked at home: give it guard_objectives and sortie. Across the sea it knows no ships. |
| the army has won its war and stands idle, for everybody else who holds points has a treaty with us | `press_on` | `after` 30, `share` 1.0, `lost` 2, `near` 12, `wars` 1, `few` 0 | Treaties, and what others think of us. | A side that can only just hold its own; a democracy, whose senate forbids it. Without `muster` nobody makes use of it. |
| towns with points lie a few squares away and nobody has ever seen them, so no army goes there | `scouts` | `scouts` 3, `patience` 6, `far` 40, `rest` 25 | `scouts` of the fastest men. | Who is met offers peace, and a program that accepts has one opponent less: in Ancient Empires it cost 4 points a game. Across the sea it finds nothing: it knows no ships. |
| the men a side begins with are disbanded, or march out in the first turns and are killed in the open, and their towns fall behind them | `stay_in` | `until` 20, `odds` 0.7, `days` 3, `hoard` 5 | No conquest in the first turns; shields for the upkeep of all the men. | A side whose start is an attack, by the author's plan. |
| each wonder is a point here (why_lost.py says so), and nobody builds any | `finish_wonders` | `projects` 1, `guards` 2, `days` 8, `late` 12, `research` True, `reserve` 150, `spend` 1000 | The work of two towns for each project, the caravans, and up to `spend` gold a turn. | A side that fights for its life; towns too small to finish one in time; advances that the war needs more. |
| soldiers stand for many turns where nobody needs them, while towns are empty or the front waits | `use_idle` | `turns` 5, `guards` 2, `days` 10, `most` 6 | Nothing but the march; `most` soldiers a turn. | A base that gathers an army on purpose: give more `turns`. Towns that seem safe because their guards are seen. |
| an enemy's town stands empty beside our soldiers and nobody goes in | `walk_in` | `points_only` False | No gold. The soldier stands alone in the new town at night: use it with hold_conquered. | A town that burns when it is taken at size 1, and baits. |
| points could have been had at the end, or were lost in the last turns | `last_days` | `turns` 5, `least` 0.2, `keep` 2, `spend` 5000, `reserve` 0 | The army and the gold: nothing of it is worth anything after the last turn. | A scenario that goes on after its deadline, or one that counts units or money; attacks that fail leave a gap next turn. |
| attackers are thrown away one by one at bad odds | `good_odds` | `least` 0.4, `wear` 0.15, `end` 3 | No gold. Attacks wait until there are more or better men. | Cheap men against dear ones, and the last `end` turns, when it lets everything through. What it does not see it lets through too. |
| a whole stack dies at night behind a weak defender, or catapults sleep alone in the open | `mixed_stacks` | `most` 0, `shield` 2.0 | A day for those who go back. | A limit (`most`): with 4 the American Revolution program lost 4 points a game and won none of 12, without it the loss was gone. Who is refused the camp stands outside it, uncovered, and the army is no longer strong enough in one place. Use one only for a side whose big stacks are seen to die. |
| loaded transports are sunk with all aboard | `escorted_ships` | `reach` 6 | A day's voyage now and then; warships that do not hunt. | A landing that must be forced under the guns of a fleet. Submarines and ships beyond sight are not known to it. |
| all that can be reached on foot is ours, the points still missing lie across a little water, and a hundred units stand idle | `landings` | `least` 4, `most` 14, `far` 30, `days` 8, `setout` 0.75, `storm` 0.5, `unknown` 4, `guards` 1, `front` 2, `stack` 99, `patience` 20, `spend` 500, `reserve` 60, `leave` 2, `always` False, `against` () | Practice only: it lands, but has not yet taken a town. Up to `most` attackers and the transports for them, and up to `spend` gold a turn for the ships. | Where an enemy fleet rules the sea: the transports sail without cover. Towns that no land touches, or only land held by the enemy, are left alone. |
| hundreds or thousands of gold lie unused | `spend_gold` | `reserve` 200, `share` 0.5, `spend` 2000, `end` 8, `dear` 4.0 | The gold, and the upkeep in shields of what it buys; nothing above `dear` gold a shield. | A plan that saves for something: buying towns with Diplomats, a government, tribute. |
| a rich and old empire without money, in a scenario with an end | `sell_buildings` | `end` 10, `within` 120, `floor` 1000 | Research, and growth in the end. It stops while there are `floor` gold, except in the last turns. | An invention that the plan waits for; a long game; gold that nobody spends (use it with spend_gold or buy_towns). |
| the army cannot take what is missing, but there is gold; or a point town was lost and nobody can win it back | `buy_towns` | `envoys` 2, `each` 500, `days` 8, `reserve` 50, `spend` 3000 | The price: (gold of its owner + 1000) / (distance to his capital + 3) x size, half if it was ours once; 30 shields an envoy. | No gold, no use. Capitals cannot be bought, nor towns with a Courthouse under Democracy; spend_gold takes the money away from it. |
| units are disbanded because their home town has too few shields, or are lost with the home town | `rehome` | `spare` 1, `at_zero` False, `frail` True | No gold. The new home builds more slowly by a shield for each unit. | A town that builds what the war needs pays for somebody else's soldier; `at_zero` lost the Babylonian program a game. |
| towns in disorder: they build nothing and pay no taxes | `calm_cities` | `entertainers` 3, `many` 4, `again` 3, `size` 4, `spend` 100, `reserve` 100 | Food, shields and taxes of the squares that nobody works; up to `spend` gold a turn for temples; 10% of the taxes for each step of luxuries. | With luxuries a small empire pays for the calm of one town; in the last turns a temple never pays (none within 15 turns of the end). |
| towns grow into disorder: the new citizen is the unhappy one too many | `brake_growth` | `rows` None, `tries` 4 | The yield of a square for each such town, and growth. | Where size wins (taxes, points by population) or temples are cheap. A scenario with small towns hardly needs it. |
| towns starve: they lose citizens and the Settlers or units that eat there | `no_starving` | `turns` 3, `changes` 3 | Shields and trade of the squares it leaves. | Hardly any. A town that builds the decisive unit may rather lose a citizen. |
| war with sides that hold nothing we need, and sneak attacks by neighbours whose land we crossed | `keep_peace` | `again` 8, `tribute` 50, `all` False | Tribute up to `tribute` gold; detours. | Where the sides without points stand in the way of those with points. `all` makes peace with everybody, which also ends one's own war. |

What each does is the text that step 2 prints.

## Where each helped and where not

Every trial adds its lines, misses too. "Gained" is points a game against the program alone on the same seeds, ± one standard error. "To prove" is how many seeds a difference of that
size would need. Read the sign of a line as a hint at most unless it is more than two standard errors from zero.

### The American Revolution, British, `independence.py` (practice, seeds 28201 to 28212, 1 January 2027)

The program alone: 19.33 points, 4 of 12 won; 24 points are a victory. It has guards, sieges and ships of its own.

| Fix | Gained | Better / same / worse | Won | To prove | What was seen |
| --- | ---: | --- | ---: | ---: | --- |
| `sell_buildings` | +2.00 ± 1.40 | 7 / 2 / 3 | 6 | 47 | the best of 16 tries, and no farther ahead than the best of 16 idle tries would be by luck |
| `no_starving` | +1.83 ± 1.82 | 7 / 0 / 5 | 4 | 94 | |
| `hold_conquered` | +0.50 ± 1.62 | 6 / 1 / 5 | 4 | 988 | |
| `spend_gold` | +0.50 ± 1.92 | 6 / 2 / 4 | 3 | 1388 | 1,378 gold a game |
| `keep_peace` | +0.42 ± 1.03 | 5 / 4 / 3 | 4 | 566 | |
| `walk_in` | +0.25 ± 0.78 | 4 / 5 / 3 | 3 | 916 | |
| `last_days` | 0.00 ± 0.37 | 1 / 10 / 1 | 4 | - | four orders a game |
| `calm_cities`, `escorted_ships`, `buy_towns` | 0 | 0 / 12 / 0 | 4 | - | never acted: no riots at the end of a turn, no loaded ship in danger, no Diplomats |
| `good_odds` | -0.08 ± 1.55 | 5 / 0 / 7 | 2 | | refused 885 attacks a game |
| `rehome` | -0.25 ± 0.76 | 5 / 2 / 5 | 3 | | |
| `guard_objectives` | -0.25 ± 1.55 | 4 / 1 / 7 | 2 | | refused 1,832 orders a game; the program has guards of its own |
| `brake_growth` | -0.92 ± 0.67 | 0 / 9 / 3 | 3 | | |
| `use_idle` | -1.08 ± 1.92 | 4 / 1 / 7 | 3 | | 449 orders and 1,879 refusals a game: the program gathers its men itself |
| `mixed_stacks` with `most` 4 | **-4.00 ± 1.42** | 1 / 2 / 9 | 0 | 12 | the one clear result, and a harm: this program camps in large stacks on purpose ([why](independence/practice.md)). Who was refused the camp stood outside it |
| `mixed_stacks` without a limit | -0.08 ± 1.16 | 6 / 2 / 4 | 3 | | tried afterwards: the limit was the harm. It is off by default since |

**Criterion for the judgement of `sell_buildings`, written before any of its games (1 January 2027):** seeds 28501 to 28548, which nobody has played, the program with `["sell_buildings"]` and the program
alone, same engine and same files. It helps if the mean gain is above zero by more than two standard errors. Anything less is a miss and is written here as one.

**Judged: a miss.** +0.25 ± 0.54 points a game over the 48 seeds (18 better, 15 the same, 15 worse), 16 won against 12. In practice it had led with +2.00 ± 1.40. That lead was luck, as the tool had warned. One small thing was not as
written: the run was stopped once before its results were read and begun again on the same seeds.

### The Rise of Rome, Ptolemies, the standard AI in the seat, Prince (practice, seeds 29001 to 29008, 1 January 2027)

The base alone: 3.25 points a game (0 to 5), 9 are a victory. **No game was won with any fix.** Sixteen tries that do nothing would have their best about 1.8 standard errors ahead; `guard_objectives` is 2.4 ahead.

| Fix | Gained | Better / same / worse | Points | To prove | What was seen |
| --- | ---: | --- | ---: | ---: | --- |
| `guard_objectives` | +1.62 ± 0.68 | 5 / 3 / 0 | 4.88 | 11 |  |
| `hold_conquered` | +1.00 ± 0.68 | 3 / 4 / 1 | 4.25 | 30 |  |
| `rehome` | +0.88 ± 0.58 | 2 / 6 / 0 | 4.12 | 28 |  |
| `use_idle` | +0.88 ± 0.52 | 4 / 3 / 1 | 4.12 | 22 |  |
| `spend_gold` | +0.75 ± 0.65 | 3 / 4 / 1 | 4.00 | 47 |  |
| `buy_towns` | +0.62 ± 0.37 | 3 / 5 / 0 | 3.88 | 23 |  |
| `sell_buildings` | +0.38 ± 0.37 | 1 / 7 / 0 | 3.62 | 63 |  |
| `calm_cities` | +0.00 ± 0.00 | 0 / 8 / 0 | 3.25 | - |  |
| `escorted_ships` | +0.00 ± 0.00 | 0 / 8 / 0 | 3.25 | - | never acted in two games, not played on |
| `keep_peace` | +0.00 ± 0.00 | 0 / 8 / 0 | 3.25 | - | never acted in two games, not played on |
| `last_days` | +0.00 ± 0.00 | 0 / 8 / 0 | 3.25 | - | never acted in two games, not played on |
| `mixed_stacks` | +0.00 ± 0.00 | 0 / 8 / 0 | 3.25 | - |  |
| `no_starving` | +0.00 ± 0.00 | 0 / 8 / 0 | 3.25 | - | never acted in two games, not played on |
| `good_odds` | -0.12 ± 0.77 | 1 / 5 / 2 | 3.12 | 2357 |  |
| `brake_growth` | -0.25 ± 0.77 | 1 / 6 / 1 | 3.00 | 601 |  |
| `walk_in` | -0.50 ± 0.76 | 1 / 5 / 2 | 2.75 | 144 |  |

**With targets.** The same base told to take Antioch and Seleucia (`Targets(["Antioch", "Seleucia"], treaties=False, reach=30)`) fell to 2.50 points: three of its eight games ended before the deadline, which counts as no points.
`use_idle` and `spend_gold` together bring +1.75 ± 0.77 on top of it, with `last_days` and `walk_in` +1.88 ± 0.74. That is about what the targets had cost.

**Bundles without targets** on the same seeds: `use_idle` and `spend_gold` +1.12 ± 0.67 (4 / 3 / 1), with `last_days` and `walk_in` the same. Less than `guard_objectives` alone.

### The American Civil War, Confederates, the standard AI in the seat, Prince (practice, seeds 29001 to 29012, 1 January 2027)

The Federals' points decide: with 40 or fewer at the end the Confederates win. The base alone leaves them 41.83 on average and wins 2 of 12. "Gained" is points fewer for the Federals.

| Fix | Gained | Better / same / worse | Won of 12 | To prove | What was seen |
| --- | ---: | --- | ---: | ---: | --- |
| `guard_objectives` + `spend_gold` + `calm_cities` | +10.25 ± 1.09 | 12 / 0 / 0 | 12 of 12 | 2 |  |
| `guard_objectives` | +8.75 ± 1.32 | 12 / 0 / 0 | 12 of 12 | 3 |  |
| `guard_objectives` + `spend_gold` | +8.25 ± 1.31 | 11 / 1 / 0 | 12 of 12 | 3 |  |
| `guard_objectives` + `use_idle` | +4.83 ± 1.22 | 11 / 0 / 1 | 10 of 12 | 7 |  |
| `spend_gold` | +2.58 ± 0.63 | 9 / 2 / 1 | 8 of 12 | 6 |  |
| `brake_growth` | +2.17 ± 0.72 | 8 / 3 / 1 | 7 of 12 | 11 |  |
| `good_odds` | +2.08 ± 0.69 | 8 / 3 / 1 | 7 of 12 | 11 |  |
| `calm_cities` | +1.67 ± 0.73 | 7 / 2 / 3 | 6 of 12 | 19 |  |
| `use_idle` + `hold_conquered {"guards": 2}` | +1.50 ± 1.00 | 5 / 4 / 3 | 4 of 12 | 42 |  |
| `hold_conquered` | +1.42 ± 0.70 | 6 / 3 / 3 | 5 of 12 | 24 |  |
| `sell_buildings` | +1.17 ± 0.49 | 8 / 2 / 2 | 5 of 12 | 17 |  |
| `mixed_stacks` | +1.17 ± 0.63 | 4 / 8 / 0 | 4 of 12 | 28 |  |
| `walk_in` | +1.00 ± 0.49 | 7 / 2 / 3 | 3 of 12 | 23 |  |
| `use_idle` | +0.92 ± 0.57 | 7 / 3 / 2 | 4 of 12 | 37 |  |
| `no_starving` | +0.75 ± 0.55 | 6 / 1 / 5 | 4 of 12 | 51 |  |
| `rehome` | +0.50 ± 0.65 | 7 / 3 / 2 | 5 of 12 | 157 |  |
| `last_days` | +0.17 ± 0.11 | 2 / 10 / 0 | 2 of 12 | 43 |  |
| `buy_towns` | +0.00 ± 0.00 | 0 / 12 / 0 | 2 of 12 | - | never acted in two games, not played on |
| `escorted_ships` | +0.00 ± 0.00 | 0 / 12 / 0 | 2 of 12 | - | never acted in two games, not played on |
| `keep_peace` | +0.00 ± 0.00 | 0 / 12 / 0 | 2 of 12 | - | never acted in two games, not played on |

**What to read from it.** Guards in the point towns win this scenario in practice: 12 of 12, with every game better. That is far beyond luck. With `spend_gold` and `calm_cities` it is as good or better, and towns in disorder fall from
2.4 to 0.1. `use_idle` beside it takes some of the gain away.

**Do not read the small gains as gains.** Nearly every line is above zero, also those of fixes that gave one or two orders a game (`mixed_stacks`, `rehome`). All are measured against the same twelve games of the base, and those seem to have
gone badly by chance: whatever changes them at all looks better by about a point here.

**Criterion for the judgement, written before any of its games (1 January 2027):** seeds 28601 to 28624, which nobody has played, Prince, commit `c0da72f`, the standard AI with
`["guard_objectives", "spend_gold", "calm_cities"]` and the standard AI alone. It is good enough with 12 wins of 24 or more, and it helps if it also wins more of the 24 than the base alone. Anything less is a miss and is written here as one.

**Judged: passed.** 24 wins of 24, 15 of them decisive; the standard AI alone 7 of the same 24. 7.3 ± 0.8 points fewer for the Federals, where practice had shown 10.3. [The page](civil-war-south/judged.md).

**`good_odds` on top of it, judged: a miss.** It forbids the attacks at 3 % that look foolish beside a person, and the hopeless losses fell from 21.6 a game to 0.4. But it won only 20 of 24 fresh games (28701 to 28724) where the package
without it won 24. In practice both had won 12 of 12. [The page](civil-war-south/judged.md).

### Alexander the Great, Macedonians, the standard AI in the seat, Prince (practice, seeds 29001 to 29008, 1 January 2027)

The base alone: 7 points in each of the eight games, 21 are a victory. **Nothing helps.** `guard_objectives`, `good_odds` and `sell_buildings` brought one point in one game of eight, `spend_gold` lost three in one; all others left every
game at 7. Macedon holds what it begins with and never takes anything: that is no trouble of guards, gold or calm, but of an army that does not cross to Asia. A plan is missing there, not a fix.

### The Rise of Rome, Ptolemaic Greeks, Prince practice

The scenario file sets Deity (5) with Restless Tribes (2). The practice games on engine `ea8ce885` used Prince (2) with Restless Tribes. Replaying a standard-AI seed-1 checkpoint at turn 12 and continuing to turn 65 gave 5 points in the control. `guard_objectives`, `use_idle` and `escorted_ships` each also finished with 5. `spend_gold` and `hold_conquered` each finished with 4 after losing Raphia. These are individual branches from one position.

Where each owned wonder adds one point, use [`WonderPoints`](../../tools/player/wonder_points.py) as a standard-AI tweak. It reserves a defended workshop, brings reachable Caravans to it, and funds completion while keeping a cash reserve. On Prince seed 1 the Ptolemaic standard AI finished with 4 points. The wonder plan with `guard_objectives` reached 10. On seed 2 it also finished with the standard AI's 4 after losing its outlying cities. Starting walls and local garrisons kept more of the economy and brought that seed to 10 points. [Paired practice and checkpoint results](rise-of-rome/prince.md)

### World War II, American Revolution and Napoleon: the package, and attacking (the standard AI in the seat, Prince, practice, 1 January 2027)

"Package" is `guard_objectives`, `spend_gold` and `calm_cities`. Gained is against the base alone. **Nothing here came near a victory.**

| Scenario, side, seeds | Needed | Base alone | Package | Package and `take_objectives` |
| --- | ---: | ---: | ---: | ---: |
| World War II, Axis, 1 to 16 | 32 | 17.94 | 19.00 (+1.06 ± 0.54) | **20.19 (+2.25 ± 0.47)** |
| The American Revolution, British, 1 to 24 | 24 | 15.92, 2 won | 16.75 (+0.83 ± 1.20), 1 won | 17.71 (+1.79 ± 1.07), 2 won |
| The Age of Napoleon, French, 1 to 8 | 27 | 10.12 | 11.62 (+1.50 ± 0.33) | not measured: the fix still had a fault then |

`take_objectives` takes towns in every game. Against the base it gains in World War II beyond doubt as practice goes; that it adds to the package is a hint and not shown. Versions of it before commit `614fdf56` could stop a whole game with an
error; their figures are not here.

**Does one lose again what one takes?** ([`holding.py`](../../tools/player/holding.py), four games each with package and `take_objectives`, seeds 1 to 4; lines in `holding/`.) Less than it seemed from reading single games:

| | Towns won a game | with points | of these lost again | Points from them at the end |
| --- | ---: | ---: | ---: | ---: |
| World War II | 8.2 | 4.0 | 0.8 | 3.2 |
| The American Revolution | 16.5 | 10.0 | 1.0 | 12.0 |
| Napoleon | 2.8 | 2.0 | 0.8 | 1.2 |

Of 60 towns with one man in them that evening 8 were lost within five turns; of 39 with two or more, 2. So a second man is worth sending, and a third shows nothing more. But what is missing is not holding: **too few towns are taken at all.**

### `finish_wonders`, where each wonder is a point (the standard AI in the seat, Prince, practice, seeds 1 to 8, 1 January 2027)

"Package" is `guard_objectives`, `spend_gold` and `calm_cities`. Gained is against the base alone.

| With | The Rise of Rome, Ptolemies, 9 needed | won | World War II, Axis, 32 needed | won |
| --- | ---: | ---: | ---: | ---: |
| nothing | 4.38 | 0 of 8 | 17.88 | 0 |
| **`finish_wonders` alone** | **11.88 (+7.50 ± 1.97)** | **7 of 8** | 18.25 (+0.38 ± 0.78) | 0 |
| `guard_objectives`, `calm_cities`, `finish_wonders` | 9.38 (+5.00 ± 2.88) | 4 of 8 | 20.25 (+2.38 ± 0.62) | 0 |
| package, `take_objectives`, `finish_wonders` | 7.38 (+3.00 ± 1.71) | 4 of 8 | 20.50 (+2.62 ± 1.07) | 0 |
| package | 4.50 (+0.12 ± 0.40) | 0 of 8 | 19.00 (+1.12 ± 0.74) | 0 |

- **Where wonders can be built for the whole game they decide it.** The Rise of Rome has 250 turns. World War II has 46, and only two wonders can be begun.
- **More fixes are not better.** In The Rise of Rome each addition took something away. Gold is one reason that suggests itself (`spend_gold` and `guard_objectives` pay for guards what the last shields of a wonder would cost); it has not been measured.
- **`finish_wonders` alone, judged for the Ptolemies: a miss.** 10 of 24 fresh games, where the partner of today won 20 of the same 24. Ten of its games ended in ruin: it builds and does not guard. [The page](rise-of-rome/judged-wonders.md).
  The seven of eight above were luck to a good part. With the wonders told to that partner it won 5 of 8 in practice, against 8 of 8 without: it stays as it is.

### Roman Civil Wars, Senate (Prince, practice, seeds 1 to 8, 1 January 2027)

24 points are needed, nothing was won. The base alone 14.25; the package 14.38 (+0.12 ± 0.48); package and `take_objectives` 15.25 (+1.00 ± 0.53; 6 better, 1 the same, 1 worse), at the price of 34 hopeless attacks a game in place of 9. Wonders
count here too, but no town can begin one on the first turn.

### Ancient Empires 1200 BC, all seven sides, the standard AI in the seat (Prince, practice, seeds 1 to 8, 1 January 2027)

Points a game, a wiped-out side as 0, and in brackets how many of eight were wiped out. 30 are needed; no game reached them.

| Side | nothing | `guard_objectives`, `muster` | the same with `sortie` |
| --- | ---: | ---: | ---: |
| Egyptians | 7.2 (2) | 16.9 (0) | 18.8 (0) |
| Sea Peoples | 5.9 (0) | 15.6 (0) | 15.8 (0) |
| Babylonians | 4.6 (3) | 5.8 (1) | **17.1 (0)** |
| Assyrians | 1.0 (7) | 1.8 (4) | **11.0 (0)** |
| Greeks | 4.6 (0) | 6.2 (0) | 6.5 (0) |
| Minor Powers | 3.1 (0) | 3.4 (0) | 3.2 (0) |
| Hittites | 0 (8) | 1.2 (6) | 0 (8) |

- **Look at the units first.** Here nearly everybody defends with 2 and attacks with 5 to 9, often with double hit points. Then guards and walls do not hold a town, and whoever strikes first wins. `sortie` is made for that, and it gave Assyria and Babylon most of their points.
- **The opposite helps the Assyrians too, but less:** `stay_in` keeps everybody behind the walls for 20 turns: Assyrians 5.6 against 1.8 without it, Hittites 1.5 against 1.2. On top of the judged program it adds nothing: -2.4 ± 1.9 and +0.1 ± 0.9 on 24 practice seeds each. (Corrected on 2 January 2027. Here stood "a miss, 0.5 and 0.1": those games had a `wait` of 20 for `muster`, which by a fault meant that it never gathered. Repaired, and played again on the same seeds.)
- Neither did these help the Assyrians and the Hittites: no hopeless attacks (`good_odds`) 2.4 and 0.8, peace with anybody 3.5 and 0.1.
- **A man sent ahead to look is no attack.** Three faults in `muster` were found only by following each order of one army: it slept near towns of a civilization at peace, which sent everybody home; it went for towns 20 squares away; and it stopped for the day after one man had looked.
- Eight games say little about a small difference: the gain of the Egyptians, 9.6 here, was 3.6 on 24 fresh seeds. [The judgement](ae1200/judged.md).

Tried on top of the three, for Egyptians, Babylonians, Assyrians and Sea Peoples, eight games a side, each step against the one before it (points a game, over the 32 games):

| Change | Gain | Kept |
| --- | ---: | --- |
| without `guard_objectives` | -1.0; the Sea Peoples fell from 15.8 to 8.9 | no |
| `muster` with `shy` 4: no night in the open beside an enemy | +0.8 | yes |
| then `muster` with `plain` 0.1: towns without points count for less | -0.5 ± 0.8 | no |
| instead `press_on`: no peace with who holds points, and the next opponent is chosen | +1.2 ± 0.7 | yes; the Assyrians reached 30 points once, the first winning score here |
| `press_on` and `scouts`: somebody looks for the towns with points that nobody has seen | **-3.9 ± 1.4** | no, a harm |

Why `scouts` harms has not been measured. In the two games looked at, more peoples were met early, and each who is met offers peace to an AI that accepts it.

Afterwards, against the judged program (Babylonians 21.1, Egyptians 18.0 on seeds 1 to 8), why it stops near twenty points. In four games its army lacked a goal on 2 to 10 of 150 days only: mostly it marches on towns without points that it sees, while 2 to 8 towns with points within ten squares have never been seen.

| Change | Babylonians | Egyptians |
| --- | ---: | ---: |
| `muster` with `blind`: it marches to places that only the scenario has named | 21.6 | 13.4 |
| the same with `busy` 99: it gathers also while the side grows quickly without it | **25.8**, one game won | 13.0 |

For the Babylonians that was 4.6 points more, and no seed was worse. **Judged, it was a miss:** -0.3 ± 1.2 points against today's program on 24 fresh seeds ([the page](ae1200/judged-babylon-blind.md)). Both are off by default. Why the Egyptians lose by it has not been looked into. A fault in the change touched these trials as well: towns with points stood twice in the list of goals (repaired). Two wars at once (`press_on` with `wars` 2), Babylonians, 24 practice seeds: -1.1 ± 0.8, nothing.

### Ancient Empires 1200 BC, Prince and Raging Hordes: earlier checkpoint trials

Egypt's seed-1 continuations started from the same turn-14 board and used
the seat-visible standard AI in every arm. The untreated seat held 9 points
and 48 units at turn 30.

| Fix | Points at turn 30 | Units | Gold spent |
| --- | ---: | ---: | ---: |
| `guard_objectives` | 9 | 57 | 19 |
| `use_idle` | 10 | 57 | 0 |
| `hold_conquered` | 10 | 57 | 120 |
| `spend_gold` | 9 | 48 | 0 |

The opening checks on seed 1 found a one-point gain from `guard_objectives`
for the Hittites and no point gain for the Greeks or Minor Powers by turn
25. The Hittites were then eliminated on turn 52 with the fix and turn 90
without it. `use_idle` cost Babylon one point. `hold_conquered` added two Assyrian
points at turn 25 in seed 1, but in the full seed-4 comparison Assyria was
eliminated on turn 71 with the fix and turn 107 without it. These are
practice observations from [the Prince trials](bronze-age/prince.md).

Egypt's deadline candidate combined the chariot plan with `use_idle` for
17 and 12 points on seeds 1 and 2, against 9 and 14 for the untouched seat.
Neither run reached 30. From the candidate's turn-100 checkpoint, adding
`buy_towns` paid 2,807 gold for a two-point lead over the replayed control
at turn 125. The uninterrupted candidate still scored higher at that
turn, so the two-point result stays a checkpoint finding.

### Ancient Empires 3500 BC, all seven sides, the standard AI in the seat (Prince, practice, seeds 1 to 8, 2 January 2027)

350 turns, most sides begin with one town, and five of the seven capitals are needed. 56 games a line; the Test of Time edition, each side with its own events.

| Program | Capitals a game | Most in one game | Towns at the end | Wiped out |
| --- | ---: | ---: | ---: | ---: |
| nothing | 0.75 | 1 | 8.8 | 10 |
| `grow_cities`, `guard_objectives` | 0.73 | 2 | 18.4 | 8 |
| `grow_cities` and the program for 1200 BC | **0.86** | 2 | 18.6 | 7 (2 of them crashes, repaired since) |
| the same with `siege` in place of `muster`, from turn 150 on | 0.75 | 2 | 11.2 | 6 |
| the same, from turn 220 on | 0.73 | 2 | 15.4 | 8 |

`grow_cities` belongs to the work on standard games and is not in the library yet.

- **Nothing comes near five capitals.** The gain of the best line over nothing is 0.11 with a standard error of 0.06.
- **The standard AI does not grow here:** its first Farmers found a town on turn 30 to 40 (by hand on turn 4), and it kept up to 1,056 gold unused. `grow_cities` cures that and doubles the towns.
- **But 30 towns of size 1 to 3 are still a small power,** 70 to 175 shields a turn all together after 350 turns in the three games looked at. `siege` chooses the right weapon, engines that ignore walls, and took Ur twice in single games; their upkeep then ate what the towns make. So larger towns and learning come before armies.
- **Towns before armies, tried afterwards:** with the fixes for standard games and Granaries the side has three times the standard AI's shields on turn 100 and turn 200, and still takes no capital: they lie 15 to 35 marches away. [What it would need](ae3500/what-it-needs.md).

[Peace and caravans tried in other scenarios](peace-and-caravans-elsewhere.md): nothing won in World War II or Roman Civil Wars.
