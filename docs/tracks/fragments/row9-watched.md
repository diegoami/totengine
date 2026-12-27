# Row 9: the watched Fall of Rome, looked over for foolish play

Branch `claude/row9-original-ai-clients`. Labels as in the [row 9 fragment](row9.md). No original game was run.

## What was looked at

**Engine run:** three watched games (seeds 1, 7, 23) to their deadline, 113 rounds, `original-units-1` in every seat, the world written out after every round and searched by script (not kept in the repository). **Native:** the odd unit-turns were played again by the original's unit loop `0x51b414` from the same positions, in the harness of `tools/ai_visit_live_check.py`: 644 visits.

| What a viewer might call foolish | How often | The original, from the same position |
| --- | --- | --- |
| Gold unspent | No. West Rome's 10,000 are down to 600 to 1,500 by turn 28, and stay there. The barbarians keep about 2,000 to 4,000 | not compared; purchases are native in rows of their own |
| Empty cities | West Rome 0 to 2 at a time; most empty ones are the barbarians' | not compared |
| A land unit beside an enemy that does nothing for three rounds or more | about 50 of 45,000 to 55,000 unit-turns a game, mostly badly damaged units | 104 of 114 visits equal. **Two faults, below** |
| Walking to and fro, four rounds or more | 4 to 26 units a game | 295 of 296 equal |
| Standing in the open for eight rounds or more | mostly infantry holding a post | 229 of 235 equal (a sample) |
| Ships that never leave | in port, 10 to 14 a game for West Rome and as many for the East | not compared |

## Fault 1, repaired: an attacker that is spent by its attack

The Assassin of the Fall of Rome has the type flag `0x1000`, "destroyed after attacking". Here only aircraft were removed after a victory; a victorious Assassin stayed and struck again the next turn.

**Native** (`tools/spent_attacker_check.py`, 900 battles through the whole move routine): after a victory the attacker with the flag is gone in **all 483**, land unit, ship and aircraft alike, of a person, a computer civ or the barbarians, whether the target stood in the open, in a city, in a fortress or at sea. No land unit and no ship without the flag is. *Static:* the code is `0x5450ee` and `0x5451f3`; bribed units are like any others, since nothing there reads how a unit was come by.

* `WorldState::after_attack`. Games against `original-units-1` have it at once; a saved one in which such a unit won before is refused with the plain sentence for that policy.
* **Everybody else asks for it:** `Command::Corrections { which }`, `corrections 1` in the checkpoint, `Q <turn> <civ> corrections 1` in the order log. `which` is a set of bits, so later corrections of this kind need no new word. Asked at the start only, and only where the rules have such a type on land or at sea: other games keep the checkpoint they had. Both clients and the watching mode ask.
* Replay `native_spent_attacker_vectors`, 900 of 900; without the correction 416 winners stay. Mutations: `mutations/spent-attacker.json`.

## Fault 2, left: who has noticed a unit

The East Roman Emperor and a few others now and then step back and stop where the original goes on: 8 of the 644 visits. The unit AI asks byte `+0x0b` of the unit, the civs that have noticed it. The original stores it and changes it in some twenty places; the engine derives it from who sees the tile now (decision 0010, point 7). With the engine's byte given to the original, those visits are equal. Storing it needs all those places, a job of its own. The other differences are a talk that breaks a visit off, one order left after an attack, and one unit elsewhere.

## The army in Africa that turns round every turn

Five or six West Roman units (seed 7, turns 32 to 40) go a step north and a step south for years. Their goals come from the strategy pass at the start of the civ's turn (`0x505df1`), which sends each unit to the best "note" of its kind on its own landmass. Africa and Europe are one landmass there, by way of Egypt, and the notes change from turn to turn: now a place in the west of Africa, now one in Europe. **Each link is native on its own**: the pass and the ageing of the notes (`strategy-missions.md`), and the visits that write notes and walk (above). A whole round, pass and visits together, was not compared.

## Texts for the registries

* `CHANGELOG.md`: "A unit whose type is destroyed after attacking (the Assassin of the Fall of Rome) is gone after a victory too, in new games and against the original's AI."
* `docs/evidence/README.md`: "Spent attackers (`spent-attacker.json`, `tools/spent_attacker_check.py`): who is left after an attack, 900 battles, replayed by `native_spent_attacker_vectors`; 11 mutations." `ai-visit-scenario.json` is regenerated: 1,066 visits, 1,038 equal, 21 equal but for the noticed byte.
* `docs/evidence/mutations/README.md`: `spent-attacker.json`, `crates/engine/src/air.rs`, test `spent_attacker`.

## AE 1200 BC and Hannibal, the same way (2026-12-27)

**Engine run:** seeds 1, 7 and 23, AE 1200 BC to turn 150 and Hannibal to turn 206, `original-units-1` in every seat. **Native:** the odd unit-turns again by the original's unit loop.

| | AE 1200 BC | Hannibal |
| --- | --- | --- |
| Visits given to the original | 1,791 | 973 |
| Equal | **1,790** | 972 |
| Walking to and fro | 47, 50 and 55 units, nearly all **Greek**: up to 53 turns each | 17 to 31 units a game, Roman Archers and Carthaginian horse |
| Idle beside an enemy | 3 to 8 units; an Egyptian Legion stands 28 rounds | one unit in three games |
| Gold | the large civs level off near 2,000, the winner of seed 7 at 3,800 | Rome 31,000 |

**The Greeks on the beach.** They are at war with Egypt and the Hittites and have one merchant ship to carry anybody. Their rams and chariots choose targets across the sea, walk out of the city towards them and back in. The original does exactly the same from the same positions.

**Peace on paper in Hannibal.** In all three games every war ends at turn 32. *Native rule* (`relations.rs`, `0x5294bb`): every sixteenth turn a civ forgets those it has not met since, and with them the war. The scenario's NEGOTIATION clauses forbid Rome, Carthage, Macedon and the Tribes to talk, and who may not talk does not meet. They fight on all the same: cities change hands between Rome and Carthage throughout all three games. Only what shows "at war" is wrong, for example in the watching mode. Each half is native; that the two together do this in the original is concluded, not shown.

**Rome hoards and stands still.** *(The original does the same, see the last section.)* By turn 100, 24 to 41 of its 47 cities make money (Capitalization), and some 380 of its 550 units are Roman Garrisons. The Rules give Rome's best infantry no movement (Hastatii, Roman Garrison: 0), and its legions come from events. It was written for a person who plays Carthage. The choice of what to build was compared on these positions later, see the last section.

## Fault 3, found late and repaired: cities that build a remark

The first version of this page said that nothing was to be repaired in Hannibal. That was wrong. The list of what Rome's cities build had "62" in it, and 62 is no unit: it is a remark of the file.

*Static* (`0x413559..0x413592`): the original reads `@UNITS` up to the first empty line, or the first that begins with `;`, and 80 types at most. The shipped files go on with remarks about sound files, and one of those lines begins with `:` instead of `;`. The engine's reader took it for a unit without a prerequisite, open to everybody. A city that chose it never finished.

**Engine run**, city-turns spent on it by `original-units-1`, seeds 1, 7, 23: Fall of Rome 442, 574, 447; AE 1200 BC 255, 253, 173; **Hannibal 7,260, 7,204, 7,138**, about a third of all.

* `Rules::unit_types` and `Rules::end_unit_table`. `original-units-1` plays with the table as the original reads it, at once. Everybody else in new games that ask: correction bit 8. The players are made anew after it, since they keep tables of their own.
* No choice list shows the remark, in older games either. An older game still takes the order, so that it replays.
* Of the installed Rules only Constantine's has no such line.
* The figures above in this page are from games with the fault; the visits of single units do not depend on it.

**The same nine games after the repair** (engine run), cities at the end, civs 1 to 7 in the order of the file:

| Game | With the fault | Repaired |
| --- | --- | --- |
| Hannibal 1 / 7 / 23, Rome - the Tribes - Macedon - Carthage | 40-5-8-90 / 47-5-8-79 / 51-4-8-66 | 37-6-9-84 / 35-4-19-86 / 40-4-9-89 |
| Hannibal, Macedon's units | 21 / 16 / 18 | **114 / 155 / 109** |
| AE 1 (Sea Peoples - Babylonians - Hittites - Assyrians - Egyptians - Greeks - Minor Powers) | 45-28-0-14-31-24-9 | 7-15-0-33-43-35-6 |
| AE 7 | 4-0-0-71-37-26-15 | 0-0-1-49-55-27-7 |
| AE 23 | 18-0-0-57-39-28-8 | 18-21-0-28-45-25-8 |
| Fall of Rome 1 (West Rome - Anglo-Saxons - Francs - Vandals - Visigoths - Byzantines - Huns) | 32-13-1-20-7-59-0 | 29-7-3-19-6-55-5 |
| Fall of Rome 7 | 13-0-0-15-6-22-69 | 21-17-0-18-7-48-12 |
| Fall of Rome 23 | 12-11-0-18-4-37-47 | 16-9-1-22-7-34-44 |

Macedon wakes up, and Carthage has a quarter more units. **Rome still hoards 30,000 and makes money in most cities**: that part is the scenario's. The outcomes of a seed are other ones now; the table of AE games in [row9-road-steps.md](row9-road-steps.md) is from before.

## What a city builds, asked on whole positions (2026-12-27)

**Native probe:** `tools/production_live_check.py`, evidence [`production-live.json`](../../evidence/production-live.json). The engine plays Hannibal, the Fall of Rome and AE 1200 BC with `original-units-1` in every seat and keeps the world before every so-manyth question. The unpatched wrapper `0x434d81(city, 99)`, with its chooser `0x47e26b`, answers on the same position. What the last city recalculation published (`0x6537d0..0x65389c`) is the engine's own; that and the unit loop are the limits of this claim.

| Scenario, seed 7 | Asked | Equal: the item and the random state left |
| --- | --- | --- |
| Hannibal, 200 turns | 141 | **141** |
| of them Rome with 10,000 gold or more | 46 | **46** |
| of them Rome with 28,000 gold or more | 18 | **18** |
| The Fall of Rome, to its end | 66 | **66** |
| AE 1200 BC, to its end | 190 | **190** |

**Rome's gold.** Rome builds what the original would build on the same positions, in the years in which its gold stands at the cap too. The purchase (`0x4c821f`, native in 2,000 contexts) never buys an item outright; it adds a fraction of the gold to what is being built. So the hoard is the original's behaviour under this scenario's Rules, not a fault of ours.

**Found by it and repaired:** a computer's city with no food to spare may be given an irrigated tile (`0x47ea70`). The question whether a tile can be irrigated (`0x56cf7a`) reads the government from which a computer does it; the engine handed it the turns the work takes, so that hardly any city got its tile. `original-units-1` alone, at once. **Native probe:** `tools/hungry_city_tile_check.py`, 1,500 cities, 504 of them with a tile, all replayed equal from the Rules' text to the tile ([`hungry-city-tile.json`](../../evidence/hungry-city-tile.json)); 17 of 17 mutations killed.

**What moves the games** (engine runs, Fall of Rome, `original-units-1` in every seat, cities at turn 112, civs 0 to 7):

| Seed | `76d8ac55` | caravans at sea | and the irrigated tiles (gifts) |
| --- | --- | --- | --- |
| 7 | 11-21-17-0-18-7-48-12 | 12-35-3-2-16-8-61-4 | 12-26-11-1-16-9-43-18 (197) |
| 16 | 12-40-4-2-17-6-37-21 | 15-32-3-2-22-6-34-29 | 10-47-4-0-14-2-65-3 (160) |
| 23 | 8-16-9-1-22-7-34-44 | 6-23-10-1-17-6-37-41 | 11-17-8-4-16-8-38-40 (149) |

Pillaging moves no watched game: the AI and the barbarians pillage only where the nearest city is a person's. With a person as West Rome who only ends turns, seed 16, 110 turns: 72 pillages, 48 of them on tiles with several improvements. Of a road and a mine the mine goes first (`0x4a3762`); Partisans take the road. A caravan on a ship that finds no way ashore goes on to choose a city (`0x5109a1`), which is what moves the watched games; there are 58 to 69 such decisions in one. **Native:** every visit of a caravan at sea in two whole watched games (seeds 16 and 7, to turn 112) given to the original's unit loop, 152 of 152 equal (a one-off run of the visit probe, not in the evidence file, which samples only two of them).

## Five visits that differed for reasons not known, traced

| Visit | Cause | Whose |
| --- | --- | --- |
| Hannibal, a unit too many | the scenario's event UNITKILLED "Gallic Warriors" creates new ones at (36,36); the probe runs no events | nobody's |
| AE 1200 BC, a meeting too few | the caravan meets the person's unit, the game stops for the talk, the visit goes on as a second one | nobody's |
| AE 1200 BC, a caravan's mission byte and one draw | the way ashore from a ship (`0x510793..0x510983`) was not ported | older gap, **repaired**; native, 1,200 contexts, 11 of 11 mutations killed |
| 429dec.sav, a note missing | a computer's unit pillaged by the person's command, whose menu refuses it where a tile holds several improvements | older gap, **repaired**: the worker `0x4a35da` alone; barbarians of all policies too |
| 429dec.sav, the random state | a surprise attack on a person counts double (`0x541f00`), and a Republic or Democracy may fall over it (`0x541fcb`, `0x528781`) | older gap, **repaired**; held to the 160 surprises among the 3,680 native battles |

None came with the repair of the unit table. The original's own slip in the caravan's choice is kept: it counts its own civ's cities for the other civs too (`0x51091c`).

`Command::Corrections` bit 16 (`PILLAGERS`) is for the barbarians of the other policies' new games. The rest concerns `original-units-1` alone and holds at once. A checkpoint of that policy in which one of these cases came up is refused.

The export of a world to the probes wrote four bytes too many of the table of advances, over the places of the Pyramids and the Colosseum. It is repaired; the visit evidence is written anew with it.
