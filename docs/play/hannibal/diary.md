# Hannibal, the Carthaginians: how I learned it

Played by hand through the player's seat (`tools/player/hand.py`): `Scenario/Hannibal/Hannibal.scn`, ToTPP's rules, seed 31, all other
seats the original's computer player. I saw what the seat sees and nothing else. **No turn was taken back.** (Twice I repeated a day's
orders from its morning, before the day had ended, because my own helper had crashed.)

What is asked: 40 of 46 points for a marginal victory, 45 for a decisive one, 204 turns. Carthage starts with 12.

## The game

| Turn | Points | What happened, and what I learned |
| ---: | ---: | --- |
| 1 | 15 | Cirta, Saguntum and Ruscino fall on the first day with the soldiers who stand there at the start. |
| 2 | 15 | I sell buildings: about 1,700 gold a day for three days, and the upkeep falls from 239 to 90. Rome takes Malta (no point). |
| 3 | 15 | Every strong town makes **cavalry**, bought in steps. One man a day crosses from New Carthage to Carthage by the scenario's transport. |
| 7 | 15 | Three ships carry nine men from Clupea to Sicily, one day's sail. |
| 8 to 17 | 21 | All of Sicily, a town every two or three days, about one cavalry each. |
| 5 to 38 | | Hannibal's army goes over the Alps and dies there slowly. It took nothing. It held Roman archers away from the south. |
| 20 | 22 | 24 cavalry cross the strait and take Rhegium the same day. |
| 21 to 37 | 23 | **Three times I took Caulonia and lost the men in the night.** Cavalry defend with 2. With garrison soldiers (4) in the same camp seventeen attacks in one night were beaten off. |
| 34 | 23 | 42 men stood forgotten in Messana because my ships were sent to and fro. Three ships now belong to the strait for good. |
| 39 to 57 | 32 | With 70 and more men: Vibo, Hercalea, Metapontum, Tarentum, Croton, Nuceria, Neapolis, Cumae, Capua. |
| 58 to 64 | 31 | I stood before Rome (15 defenders) and Caere (no point) and wasted seven turns. |
| 65 to 73 | 36 | Two armies, each with one goal: Perusia, Cortona, Brundisium, Hadria. |
| 74 to 87 | 37 | A standstill: my armies were 45 garrison soldiers and seven cavalry. The surplus was disbanded in towns with barracks (half the shields stay). Then Cannae. |
| 90 | 37 | Teanum stands on hills behind walls: 1 in 100 for a veteran. Left alone. |
| 102 to 112 | 40 | Luna, Pisae, Clastidium, and Cirta twice more. |
| 121 to 123 | 42 | 38 veterans were found forgotten at Clastidium (an old order of mine): Placentia and Genoa in three days. |
| 127 to 135 | 41 to 42 | The towns without points in the north, because the archers come from there: Savona, Firmum, Cremona, Mutina, Ravenna. |
| 136 to 145 | 42 | 94 men waited in the north without a goal worth taking. I gathered 90 cavalry in Perusia. |
| 146 | **45** | **Rome in one day.** 14 garrison soldiers went ahead, 93 riders came the next day and attacked one after another. 84 attacks, 24 won and 60 lost; most of the lost ones wore down the three "Walls of Rome". Before the storm I had looked at the kinds of unit and found that I had built the wrong one all game (see below). |
| 156 to 161 | **46** | Sena Gallica and Teanum on its hill, with archers. All 46 points. |
| 204 | **46** | **Decisive Victory**, 57 cities. The game's own verdict; the record, given to a new game, comes to the same board (`55e1912fb3624983`). |

## What I would do otherwise

1. **Archers, not cavalry.** Archers and Carthaginians ignore city walls (flag 64). A veteran against a walled garrison on flat ground:
   archers 99.9 of 100 for 40 shields, Carthaginians 98.7 for 50, cavalry 78 for 60. On hills: archers 8, and two of them finish a
   defender together.
2. **Ships from the first day.** Nine men in Sicily on turn 7 were enough; they could have been there on turn 4.
3. **Only one commander for each soldier.** Three times 40 men stood idle for ten turns and more because two orders of mine
   contradicted each other. The program has to count its idle men every day.
4. **Guards with every army and three in every town**, eight to an army and no more: 45 guards do not storm a wall.
5. **Walls of towns far behind the front sell for 260 gold each.**
6. Go round Rome and Teanum first; all others are on flat ground and make 42.

## To watch it

`hand-seed31.orders` holds all 98,285 orders. Checked on a clean checkout of commit `00fc4a2`: `seat.py replay` gives the recorded board, and
the viewer (`totplay --replay=...`) plays to the end and says "The board is the recorded one, to the last unit". Later builds play another game.

## How sure this is

One game, one seed. It shows that the scenario can be won, not how often. That is for the program and seeds nobody has looked at.
