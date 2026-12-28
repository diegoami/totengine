# Alexander the Great as the Macedonians: diary

Seat 1 against `original-units-1` in all other seats. **Not won yet, neither by hand nor by a program.** 150 turns; our
points decide: 21 of 30 a marginal victory, 28 a decisive one, 16 or fewer a marginal defeat, 10 or fewer a decisive
one. We begin with 7 (Pella 3, Athens 3, Thebes 1).

## Game 1, by hand, seed 1 (learning: taken back several times)

- **First start, turns 1 to 4, given up.** Three units landed near Ephesus and slept in the open beside a phalanx: all
  dead in one attack. Three Diplomats went ahead of the army: dead. Started again.
- **Turn 8.** A Diplomat beside Sardis was asked 444 gold. We had 496. The city came over with two catapults, two
  infantry and a Settlers that stood in it and beside it. The best deal of the game.
- **Turn 10** Sparta, **13** Ephesus, **15** Miletus, **17** Halicarnassus: 13 points.
- **Turns 24 to 31**, three attempts on Ancyra, all failed. A stack of thirteen died to one catapult; I went back. Three on a square
  lost less and still did not take it: my odds knew nothing of the walls, which a person sees on the map.
- **Turn 28.** The Persians had signed a cease-fire and four of their catapults stood in the open. Killed all four without a loss.
- **Turn 31.** Idle phalanxes ate half of our shields. Disbanded them at a workshop, sold granaries and a courthouse.
- **Turn 48** Ancyra, without a loss: they signed another cease-fire while we marched, the army slept beside the
  walls in peace and stormed them at full strength. 14 points.
- **Turns 49 to 60.** The march to Phoenicia broke down on faults of my own marching code; Ancyra and Halicarnassus were lost again. Stopped.

## Games 2 and 3, seeds 2 and 3, the program with me watching

Selling all markets, granaries and the courthouse at once gives about 500 gold. The Greeks pay 400 to 450 for peace
on turn 3, the Phoenicians 700 around turn 13. Ephesus was bought on turn 3, Miletus on turn 14; 14 points on turn 31.
Then the same wall: from Ancyra or Miletus to Aradus it is five to seven nights in the open, and each night a catapult nobody saw
kills a group.

## The program alone, seeds 11 to 14 (development)

All lost, 4 to 7 points at the end. Best curve: 14 points from turn 31 to 74, then slow collapse, because 25 shields a turn feed
an army that does not get through.

## Game 3 continued by hand, seed 3 (the best so far, not won)

The program played most of turns 1 to 36 while I watched, then I played. Taken back three times: at turns 68, 87 and 94.

- **Turn 31**: 14 points, the whole west. **Turn 60** Tyre: two Triremes land three catapults and a rider beside it under a
  cease-fire, and storm next day; two men held it. **71** Gaza by the coast road, **78** Pelusium, **81** Memphis: **21 points,
  the threshold of a marginal victory, 69 turns too early.**
- **Turns 82 to 98**: the realm is long and thin. Ancyra and Tyre fall, are taken again, fall again. 18 points at turn 98.
  Three turns played without looking lost Tyre. Stopped.

From the position of turn 81 the program then played on alone, to learn how a realm is held. Every one of these is a trial
from a saved position, no win and no judgement:

| What it did | points |
|---|---|
| garrisons by danger | 16 at the end |
| minimum garrisons for the far cities | 20 until turn 115, 16 at the end |
| lost cities bought back by Diplomats | 10 to 20 at the end in eight trials |
| envoys by ship, spare shields made into gold | the best of four: 21 until turn 122, 20 until 141, 17 at the end; the others 16 to 18 |
| the same with Courthouses | 12 at the end in one trial; 17 on turn 149 in another, which my time limit cut off |

I also took over by hand at turn 118 of the fourth line, with 21 points and 634 gold, and played to turn 133. On turn 131 Tyre
changed hands with 0 gold taken and most of its garrison alive after two beaten attacks. A Persian envoy
almost surely bought it: replayed from the save, all seven units stood unhurt after two beaten attacks and the city was Persian. The
old build told a bought city like a captured one. I had spent the gold that would have bought it back.

## Growing first (seeds 11 to 14 and saved positions, development)

Empty land in the west was never settled in the games above. With Settlers from turn 40 the shields went from 20 to 55 a
turn. From turn 1 it is slow: about 25 shields on turn 40, and the first cities are poor. The full program (west bought,
growth, late landing) **won none of four games**: 7, 8 and 10 points at the end, and one crash of the program at turn 137 with 3
points. A later version that settles from turn 1 was only played to turn 60: 7 to 10 points there, no better.

## A fresh start by hand on main `1f28d4d`, seed 21 (left at turn 118, 11 points; not won)

No take-backs. The computer players differ from the games above, so old saves do not fit any more.

- **Turn 3** Ephesus for 444. The Greeks pay 400 for peace. **Turn 6** Sardis for 438, **turn 11** Miletus for 303: 10 points on
  turn 11 without a battle.
- **Diplomats made in Ephesus cost about 85 gold each**, one a turn. That is much better than sending them over the sea: two of
  the first four went down with their ship.
- **Peace has a price of its own:** Greeks at peace send our Diplomats home. My way to Halicarnassus (three points) was closed
  by it for three turns. So buy the next city first and take the war.
- **Turn 13** Sardis was lost with one Archer about to be finished in it: I had spent the gold on settlers instead of a garrison.
- The program alone on main, seeds 11 to 14: 7, 7, 7 and 9 points. Lost.

From turn 20 on the written skills did the daily work and I chose targets, money and time. Still no take-backs.

- **Turn 21** Sardis back for **69 gold**. **Turns 28 to 48** seven new cities in the empty land: 14 cities, 37 shields a turn on turn
  48, about twice as many as in my older games.
- **Turns 41 to 47** eleven idle attackers go for Sparta. Two Greek catapults kill six of them in two stacks. Called off.
- **Turn 49** Halicarnassus asks 772, the Greeks had grown rich. **Turn 61** three catapults storm it from Miletus: **13 points.**
- **Turns 80 to 89** Persian Knights break in while I run nine turns without looking. Sardis, Halicarnassus and Ephesus fall, 8 points.
- **Turn 91** Halicarnassus is down to one citizen and costs 120. Bought, filled with soldiers, held since: 11 points.

What I take from it: Miletus and Halicarnassus stand on two or three soldiers bought in time; Sardis and Ephesus lie open to the
Persians. Nine turns without looking cost five points, as three turns did in game 3. And 21 points still need Tyre, Gaza and Memphis.

**The landing (turns 104 to 113), taken back twice to turn 104 to learn it.**

- First try: four ships with eight men slept on one square. One Greek ship sank three ships and all eight men.
- Second try, a ship to a square: two of four came past Rhodes. Third try, arriving together: again two of four.
- **Turn 112** three catapults and one infantry take **Tyre: one soldier was in it.** 14 points and 400 gold plunder.
- The next night the game says: *the people of Tyre rise, Egyptian gold is behind it.* Bought, garrison and all, by a people I
  had a cease-fire with. So a rich captured city does not stay ours, whatever stands in it.

**The plan for whoever takes this up again** (save at turn 118: 365 gold, 9 attackers in Athens, 3 ships): keep 11 points, build eight
ships, save 1,000 gold, and take the other ten points in the **last three turns**: Tyre and Memphis from the sea, Sardis, Ephesus,
Ancyra and Gaza with Diplomats. That is 21 exactly.

## A trial: the banker (seeds 11 to 14, development)

The idea came from West Rome: stay home, settle, sell what the shields make, and buy everything on the last days. The west would cost about 2,600
gold at the prices I was asked early on, Gaza about 500, and Tyre and Memphis would have to be stormed as well: 21 points exactly. A program that only did the
first half had **1,662, 389, 2,161 and 1,495 gold on turn 135**, and in two of the four games it had lost three points at home by then. So home alone does
not pay for it. Hannibal's lesson does not carry over either: no unit that can be built here ignores walls, stacks die as one, and Macedonia
makes 16 shields a turn where Carthage made 140.

## What is known now

1. A stack in the open dies as one. Three to a square, on hills or in forest, or in a city.
2. Catapults decide everything: 6 attack, 2 firepower, 1 defence. Whoever strikes first wins. Kill each one in reach.
3. A catapult beside our walls costs them 40 shields and us 20: sitting still we win the exchange, not the scenario.
4. Accept every cease-fire, never for nothing if they offer gold after a no. March under it, storm from beside the walls.
5. Gold buys cities: (their gold + 1000) / (distance from their capital + 3) x size, half for a city that was ours.
6. A lost city costs 60 to 160 gold to buy back, its new garrison included, if a Diplomat is near. Keep the gold and the Diplomat ready.
7. Strangers seem to buy our cities as well.
8. A building sells for as much gold as it cost in shields. A workshop with nothing to do makes buildings and sells them.
9. Capitals cannot be bought. Tyre belongs to one people and Memphis to another as their capital: they must be stormed.
10. The west and its 14 points hold by themselves from turn 46 to 125 and longer. The six points of the south are what is lost.
11. All of the west and south together are exactly 21. One lost city is one too many, so the plan has no slack.
12. Under Monarchy a city feeds three units; each more costs a shield. Few and good units, no idle ones.
