# Characters: a plan for bots by civ and scenario

Written as a plan (row 32, part 4). The owner has said yes to steps A and B, for watching only; what is built and what it brought is in [the fragment](../tracks/fragments/row32.md). **Step B's answer: holding objective cities shows no gain**, for West Rome or for Byzantium, and it is taken out again. Step C was tried for the Huns, shows no gain either and is out again. Step D is not decided. Labels: *static* = read in the disassembly of the unpatched `civ2.bak`; *native* = held by an existing replay against it; *file* = read in the installed files; *proposal* = ours. No original game was run.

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
