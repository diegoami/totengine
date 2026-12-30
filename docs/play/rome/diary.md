# The Fall of Rome as the West Romans: diary

Seat 1 against `original-units-1` in all other seats, 111 turns. 37 points are a marginal victory, 42 a decisive one.

I did **not** win this scenario by hand. I played one game by hand to turn 59 to learn it, stopped it at 22 points, and wrote
the program from what I had seen. The program's games are its own, without going back.

## By hand, seed 1 (stopped)

- **Turn 0.** 43 cities, 10,000 gold, and buildings that cost more than they earn. Sold 32 of them: 3,120 gold in one turn.
- **Turn 1.** The Diplomat from Narbo buys Arelate for 1,928. **37 points, the threshold, on turn 1.**
- **Turns 1 to 8.** Barbarians and Saxons take Britain, two cities a turn. Each soldier I buy there dies the next night. An
  Assassin kills a stack of two Warlords, and Londinium falls the same night because one soldier was left in it.
- **Turn 8.** Londinium bought back for **103 gold**. This was the moment the plan changed: soldiers cost 130 each and hold
  nothing, a lost city costs less than one of them.
- My own routine then sent the only unit in Londinium out to attack. Lost again.
- **Turns 10 to 40.** Saving gold for the end. 32 points on turn 37, then the Huns come through Italy: 21 on turn 51.
- **Turns 52 to 59.** Every city makes Diplomats. Ravenna back for 145 gold, Lutetia for 91. 22 points, 1,000 gold left. Stopped.

One test game showed that an ally's city can be bought as well, and that this is war with him.

## The program, by what was wrong with it (test games)

| What happened | What changed |
|---|---|
| 10 to 22 points: Diplomats walked six days to places they never reached | only near targets |
| the Huns overran everything | seven Diplomats to the Huns on turn 0: **42 points on turn 21** in one game |
| then our ally Byzantium took it all | my fault: the Diplomats bought cities the Byzantines had just taken from the Huns |
| 31 to 34 points and 7,000 gold unspent | everybody waits near a target and buys on the last day |
| on the last day nobody could move any more | buying comes first |
| the first Byzantine city was bought, the other eight were not | war sends our people home; so the war begins a day before, with one ship |
| 20,000 gold for 35 Diplomats in twenty turns | the first seven at once, the others paid in steps |
| lost cities near by were not bought back | the town nearest to it makes the Diplomat |

## Tried and dropped

- **Caravans**: 4 to 15 gold for 50 shields. Worthless here.
- **No attack on the Huns**: 16 to 26 points.
- **Saving the first gold for the end**: 30 to 36 points, and the enemy plunders a share of the treasury with every city.

## Why the older scripted player did not win

It ended with about 25 points against the same opponents. Its report says so itself: buying cities was not tried, because
the gold was gone for garrisons by turn 15.

## By ToTPP's rules (2026-12-28)

With the beaten unit dying alone, cities that keep their citizens in attacks, and slower railroads, the same plan won 10 of 12
test games and then 21 of 24 fresh ones. The old rules had given 23 of 24. Two of the lost test games ended with 29 points: in
the one I read, seed 2, only one of the Huns' own cities was bought, on turn 27, and the Huns took Italy. I have not yet read the three stalemates.

## Checking the program on fbab9f1d

I kept the existing program and its ten steps. The bundle matched the restored installation,
including the West Roman scenario and rules. I used the earlier diary, plan, program and the
seat protocol. I read no private event file or hidden position. This is a program run, with
no new hand-play claim. The lab declaration is `122f6f75`. Seed 1 is the smoke test and
the first practice game for the delayed opening. I will count a pair with identical play as a tie.

The smoke games on seed 1 ended at 19 with builtin-2 and 46 with the program.
Some games kept moving after 28 minutes while the build checks ran. I extended the local
watchdog from 30 to 60 minutes before it interrupted any game. No orders were changed.
The score starts at 35 of 100, but the total reported at the deadline varies.

- **20001** started turns 90, 109 and 110 at 28, 31 and 37 points. The last round
  put it exactly on 42. A replay matched board `ba49a48433a5ab76`.
- **20006** started turn 110 at 35. The opening purchase cost 2,118 gold for one point.
  Caesaraugusta cost another 680. Tolosa at 3,504 was beyond the remaining gold,
  and the net gain by the count was just one point. The log does not prove a cheaper
  order would have won. Replay matched `6712b1f6951d487f` at 36.
- **20009** slid from 32 points on turn 60 to 24 by turn 109. On the final turn
  the two purchases, Genua and Arelate, cost just 100 gold together and added four
  points. Starting that turn at 26 left far too much to recover.
- **20015** began the last turn at 32. Purchases of Memphis, Ravenna and Neapolis
  represented seven points, but the net gain at the deadline was four. It finished at 36.

The owner asked to finalize after reviewing the existing player. I stopped four active games
(20020–20023) and left 20024 unstarted. The shell's generic error handler labeled the four
interruptions as hangs. I stopped them deliberately and observed no game fault. Retire the
entire range. I did not run the delayed opening or the paired controls.

### Review of the final turn

The plan's “cheapest points first” applies only to offers collected by `purchases`.
In [rome.py](../../../tools/player/rome.py#L252), `finale` first calls `open_with` for
treaty partners. That method prefers buyers at sea, then high-value cities, and accepts
up to 2,600 gold per point. This explains how one purchase can consume most of the
cash before the cheaper offers are compared. Breaking a treaty can send buyers home,
so pooling all offers without respecting that sequence would be unsafe.

A second risk is the price cache. `quote` turns a refusal without digits into 1,000,000.
The target filters then skip it. On 20006 this happened with TooClose. If eligibility
changes, a retry would require distinguishing a refusal from an expensive city. Neither
observation establishes that a different policy wins. I left the player unchanged.
