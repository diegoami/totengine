# Caesar's Gallic Wars, played as Caesar by hand

**Not won** (2026-12-28). Six games that count, none won, and one more used as a drill. The best stood at 32 points in July 52 B.C.; 50 are a marginal
victory, 70 a decisive one, 76 can be had. The scenario is by TheNamelessOne.

The original's AI (`original-units-1`) plays the other peoples. House rules of the author kept: only the Romans, and the
cities in the top right corner of the map stay alone.

What a reader should know about how these games were played:

- The goals and the timing were chosen by hand, stretch by stretch. The marching, the choice of who attacks and the way home are
  done by helpers (`tools/player/caesar.py`).
- **The scenario's Lua script had been read** before, because this branch runs it. So the player knew what a person learns only by losing:
  how many conquests set off which revolt, and where the rebels rise. The plan below uses that.
- Two turns were taken back (named below), and game 3 served as a drill: its spring of 57 was played several times from one save.

| Game | Seed | Build | End | Points |
| --- | --- | --- | --- | --- |
| 1 | 1 | before `35041cf3` | given up on turn 25 | 7 |
| 2 | 11 | before `35041cf3` | stopped on turn 84 | 25 |
| 3 | 21 | `35041cf3` | drill, stopped on turn 17 | 3 |
| 4 | 31 | `35041cf3` | stopped on turn 78 | 28 (32 on turn 75) |
| 5 | 41 | `35041cf3` | put aside on turn 70 of 106 | 22 (25 on turn 66) |
| 7 | 61 | `35041cf3` | stopped on turn 91 | 27 (31 on turns 88 and 89) |

Game 7 was played by hand from end to end, without taking anything back, with what the others had taught.

Game 6 (seed 51) does not count. From turn 12 it was played over and over from one save, to try a general that marches and storms by itself in an
order given to it. Its best run had 11 points on turn 34, where game 5 by hand had 14; its last had 10 on turn 36, against 17. It
seldom loses a stack at night but lets men wait too long. So the opening stays with the hand.

Taken back: game 4 from turn 46 to turn 43 (the revolt of Ambiorix met only eight men in Nemotecena and twelve in Samarobriva); game 5 from
turn 50 to turn 49 (48 men slept in the open without a legion and died).

## What the games taught

- **The summer of 57 decides Belgica.** From Bibracte, 50 to 55 men took Aisne and Nemotecena on one day and Samarobriva the next (April in game 4,
  July in game 5).
- **Money comes in winter**, when Caesar presses `k` in Italy; it is only worth what the Centurions can recruit with it, three men each and
  turn, on Village ground. Game 5 had 20,000 denarii in April 57 and one Centurion at Bibracte.
- **A beaten stack dies whole.** Nights in the open near the enemy cost some 25 to 48 men at a time, five times. With healthy legions in the stack
  the same nights cost nobody: 29 men stood before Aulerci the whole winter of 54/53 in game 5.
- **Towns with a stronghold (`Oppidum`) fall to cheap men** one after another, 10 to 15 of them. Aduatuca took 62 attacks of that kind in game 4 and 47 in game 5.
- **Ambiorix** rises in the first winter with ten conquests. Nemotecena needs 22 men that night. He was killed the next morning in both games, once by
  a Scorpio and an Onager, once by three auxiliaries.
- **Vercingetorix** rises with the sixteenth conquest, about 70 men at once and some 20 each turn. In game 4 that came in July 52 with four men in
  most towns, and seven points were gone within three turns.
- Every lost legion brings unrest and disbands men elsewhere. More luxury ends the unrest the same day.
- Brittany is closed by deep forest on the land side; its way in is by sea from Namnetum, and the Veneti crews are veterans.

- A single hidden spearman beside the road stops a whole column by his zone of control. He has to be worn down first, even if the odds
  of each man are poor.

## Game 7 in short

| Turn | Date | Points | Units | |
| --- | --- | --- | --- | --- |
| 13 | May 57 | 6 | | Aisne; Nemotecena on 16, Bibrax on 17 |
| 24 | April 56 | 14 | 151 | Samarobriva by 14 men and two legions in winter; the Nervii |
| 29 | September 56 | 15 | 165 | Aduatuca attacked with 37 men: too few, three wounded spearmen held it |
| 37 | May 55 | 19 | 212 | Aduatuca with 72 men and Juliobona on the same day |
| 47 | March 54 | 20 | 176 | Augustodorum, by four legions with hardly any cheap men left |
| 56 | December 54 | 21 | 220 | Ambiorix dies in his first night, breaking on Legio XI |
| 62 | June 53 | 25 | 307 | Cenomani by two legions; Namnetum |
| 74 | June 52 | 29 | 335 | Limonum, Santonum |
| 84 | April 51 | 30 | 413 | Portus Itius |
| 88 | August 51 | 31 | 371 | Burgidala, by Legio XIV alone: the sixteenth conquest |
| 89 | September 51 | 27 | 343 | the great revolt takes Bratuspantium and Samarobriva; both are taken back the same day |
| 91 | November 51 | 27 | 226 | Limonum lost; Labienus, Marc Antony and two legions fall in one night near Lutetia |

New in it: **healthy legions storm ordinary towns** at odds near one, where cheap men die by the dozen; against a stronghold or on Aduatuca's
walls they cannot, and there the cheap men go first. With legions in every town and every column hardly anybody died at night until the revolt.

The orders are in [hand-seed61.orders](hand-seed61.orders): build `35041cf3`, corrections 4064213142, up to the beginning of turn 91 (November 51). The game was not
played to its end, so there is no board in the file. Played again from the orders alone it came to the same turn, money, towns and units as the
save of that turn.

## What stands between 32 and 50 points

1. **The sum itself.** The Arverni's towns are worth 19 points and are closed until the sixteenth conquest. Of the other 57 points,
   the best fifteen conquests give 43; with Genava and Vesontio, which do not count as conquests, 47. **So 50 cannot be had without the revolt**: it has to
   come, and the towns have to stand it, or it has to come so late that it no longer matters.
2. **The sea.** Those 47 points include 15 that need ships: three island forts, Darioritum and Gesoscribate. No game got
   there. Namnetum gives two quinqueremes and six triremes; one look in game 4 showed veteran Veneti ships and odds of about 1 in 17.
   Without the sea the best fifteen conquests give 33, with those two 37.
3. **Time.** Game 7 took the sixteenth conquest on turn 88 of 106. Turns 24 to 37 went into waiting for men for Aduatuca, 37 to 47 into the
   outposts before Augustodorum, 74 to 88 into the road to Burgidala. Half the army, 60 to 90 men, stood idle in Juliobona or
   Bratuspantium for much of that time.
4. **The revolt.** It cost about 30 to 50 men a night. Thirteen men did not hold Bratuspantium, nor nineteen the night after; and four leaders with
   21 men did not live through a night in the field near Lutetia. What a town needs then is not known; legions inside were not tried in it.
5. **Small things.** Vesontio, one point that sets off nothing, was forgotten in games 5 and 7.

What to try next, not tried: the fleet from turn 62 on, first in harbour and then in one body; the towns without a stronghold by legions alone, while
the cheap men only follow as garrisons; the revolt set off in autumn of 51 with two legions in each town beside the Arverni.

**Prepared Sites and Onagers**: the mended engineers can make the sites now, but no Prepared Site was made in games 4 to 7, so these games cannot
say whether they change the war. The engines served only inside Nemotecena, where they shot Ambiorix in game 4. Aduatuca, which
took 47 to 70 attacks each time it fell, is the place to try them.

## The plan as it stands

1. Genava on turn 2, all legions and the baggage to Bibracte before the winter.
2. Every captured load of plunder becomes a Centurion; the Centurions fly to Bibracte one a turn.
3. Caesar flies to Mediolanum in November and presses `k` three times each winter turn.
4. April 57: Aisne and Nemotecena, then Samarobriva; the legions stay with the men.
5. Bibrax and the Nervii on one day, then Aduatuca with sixty men. Five Belgian towns end their levies.
6. Never a night in the open without two healthy legions; no town with fewer than eight men in winter.
7. West: Juliobona, Augustodorum (two outposts bar the road, 15 men each), Aulerci, Cenomani, Namnetum, Limonum.
8. 25 men and the engines in Nemotecena before the winter of the tenth conquest.
9. South: Burgidala, Sotiates, Tarusates, Lapurdum. Stop at fifteen conquests.
10. The sixteenth only with everything ready beside the towns of the Arverni.

Points 1 to 8 were done in game 7, the engines of point 8 excepted. Of 9, Burgidala fell in games 4 and 7, Sotiates in game 4; 10 was tried in game 7 and failed.
