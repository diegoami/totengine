# Hannibal on the author's road, by hand

`Scenario/Hannibal/Hannibal.scn`, Base, the build of commit `f572cf8`, all other seats the original's computer player. Played through the player's seat with helpers of my own
("march there", "storm if the odds are good"); the goals and the timing were mine. **Won on turn 74 with the author's own ending, 41 of 46 points.**

## The plan, for a person

1. **Turn 1.** Attack Cirta with the Carthaginians, Saguntum with the onager and archers first, Ruscino with the elephants. All three fall. Put a garrison into Saguntum the same day.
2. **Turns 1 to 4: money.** Sell sewers, presses, libraries, forums and the like, one building a town each day. Order a warship in every African yard that already has shields
   in its box. An empty box costs 2,210 gold, a nearly full one 250.
3. **Hannibal** goes to Castrum Album in southern Spain and stays there. From part 2 on his death ends the war. **Never let Saguntum fall:** each time you take it again
   the author's event brings *another* Hannibal, and you have one more to guard.
4. **Archers everywhere there are barracks**, two garrison soldiers in every town, no more: idle guards cost shields. They ignore city walls.
5. **Turn 5: Sicily.** Seven men land beside Heraclea and take it the same day. Then Camarina, Syracuse, Catana, Messana, Tyndaris, Panormus. **Leave Lilybaeum alone.**
6. **Turn 16: over the strait** to Rhegium with eight archers and guards. One ship stays there, the others keep fetching men from Clupea to Heraclea and are back the same day.
7. **Over the Alps thirty at a time.** The Gauls gather in Ruscino. Smaller parties die on the way. Clastidium first, then **Placentia: part 2.**
8. **Genoa, Luna, Pisae, Cortona** in the north; Caulonia, Vibo, Hercalea, Metapontum, Tarentum, Brundisium, Cannae, Neapolis, Cumae, Capua in the south. **Leave Croton and Teanum.**
9. **Hadria: part 3.** Twenty men stood in it. Then **Croton: part 4**, and five archers from the towns around take **Lilybaeum: part 5.**
10. **Rome.** Gather everybody in Perusia. Send twelve foot soldiers to the square north of Rome. The next day all archers go there, and *do not attack yet*: after the walk they
    have a third of their strength. The day after, all storm.

Four rules for every day: a town just taken needs a guard that night; an army goes when it is stronger than the garrison and not before; one order for each soldier;
look every ten days for men who stand idle.

## The game

| Turn | Points | |
| ---: | ---: | --- |
| 1 | 15 | Cirta, Saguntum, Ruscino. New Carthage and Malta are lost in the night. New Carthage stays with the tribes to the end. |
| 5 to 14 | 19 | Seven of the eight towns of Sicily. Saguntum is lost on turn 11 and taken again on turn 12, and there are two Hannibals. |
| 16 to 19 | 22 | Rhegium, Caulonia, Vibo Valentia. |
| 24, 25 | 23 | Clastidium taken, lost in the night because two orders of mine moved the same men, and taken again. |
| 31 | 26 | **Placentia. Part 2.** Lost the same night, taken again the next day. |
| 32 to 41 | 30 | Tarentum, Brundisium, Cannae, Genoa. Hercalea and Metapontum are lost and retaken. |
| 42 to 52 | 34 | Luna, Pisae, Nuceria, Cortona. The author tells of Lake Trasimene. |
| 54 to 57 | 37 | Neapolis, Cumae, Capua on three days running, with 25 to 30 men. |
| 60 | 38 | **Hadria, 20 defenders. Part 3.** |
| 63 | 39 | **Croton. Part 4.** |
| 64, 65 | 41 | Perusia. **Lilybaeum. Part 5.** |
| 68 to 73 | 41 | 93 archers gather in Perusia. A night before Rome under twelve guards; two attacks beaten off. |
| **74** | **41** | **Rome: 19 attacks, 7 won and 12 lost.** "You have won!!!" |

## What went wrong before, honestly

This was the **second** try on seed 51. The first I gave up on turn 50 with 23 points: 30 archers stood idle in Africa because my ships were busy elsewhere, and 22 men without guards
died in the Alps. Seed 52 I stopped on turn 4 and seed 53 on turn 7, because a helper of mine crashed every morning and nothing was sold. So the first days of seed 51 were not new to me when I won.
Within the won game no turn was taken back. The program had already won the road seven times before, and I knew its plan.

**To watch:** `road-hand-seed51.orders`, 29,426 orders. Given to a new game it ends on the same turn in the same way. A game that ends by an event has no board number, so
I cannot show that it is the same board to the last unit.

## Two finds

* The author's event at Saguntum fires at every capture, not only at the first, and makes a new unit "Hannibal" each time. In the first try there were three. The event has no
  JUSTONCE, while the others at Saguntum have one, so it is so by the file itself, and in the original too; from part 2 on the death of any one of them ends the game. (Read in the
  events files by the orchestrating session, not seen in the original.)
* An order to attack from aboard a ship is refused ("ground units must land before attacking"). A program must not take that for a lost battle or try again without end.
