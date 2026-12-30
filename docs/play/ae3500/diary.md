# Ancient Empires 3500 BC practice

I misread the premise about expansion. In [experiment 04](https://github.com/diegoami/totengine-lab/tree/main/results/04-one-seat-wins) I took each line's override number and looked up that column of end_cities. The seven maxima in seat order were 9, 9, 3, 23, 21, 13 and 6. The 130-city example was a Hittite opponent in the Persian series. Only Egypt and Persia even reached two objectives in the sampled waypoints. This makes getting productive towns early part of the military problem.

Another bad idea was saving up to incite all four additional capitals. The diplomat menu disables revolt at a Palace. An occupation by a rival could change that, but relying on four such accidents gives no reliable timetable. I used the public rules for the technology tree and the seat's objective list. I did not consult event scripts.

## Practice on fbab9f1d

The current Persian arena repeated seed 1 (zero, eliminated) and 9 (two, marginal defeat) with zero gaps. I followed both openings through totplay. On turns 37 and 41 respectively Persia already had seven towns and one objective. The arena samples for 9 only reached two at the last sample. Expansion alone did not get past the guard and walls visible in my own opening.

I played the opening moves through Seat on seed 1. In Persia I sent the two farmers west and south and tried 60 percent research. In Assyria I moved the farmer northeast and scout southeast. At maximum science Nineveh gave two science and three shields. I chose the central seat for the first tests. I switched to programs after these opening moves, without a complete hand win.

* Seed 1, early skirmisher rush followed by ladders. Seven towns on turn 60, ten ladders, but they travelled piecemeal. Back to one town by 210, eliminated on 262.
* Seed 1, expand first, keeping light units back after the opening and waiting for several attackers near the capital. Four towns by 60, two by 90. The army could not protect those river towns. Eliminated on 282.
* I tried to put monarchy first and accept exchanges. I stopped one practice run because waiting in front of a capital could repeat forever. Changed the movement loop to stop on a revisit. On seed 1 the new opening still fell to one city by turn 120. On seed 2 it reached eleven by turn 80.

## What I tried next

I used seed 1 throughout unless stated otherwise, with each seat's own staged scenario. Counts below are elimination turns except where stated.

| Practice approach | Hittites | Babylonians | Assyrians | Egyptians | Persians |
|---|---|---|---|---|---|
| Monarchy and exchange | – | – | 270 and 294 (seed 2) | – | – |
| Raid nearby towns with light troops | – | 271 | 270 | – | 181 |
| Fortify first, march late | 314 | – | – | 265 | 1 objective at deadline |
| More farmers before guards | – | – | 263 | 238 | 227 |
| Walls before siege | 273 | – | 1 objective at deadline | – | 291 |
| Earlier ladder columns | 302 | 271 | 293 | 270 | – |
| Sell the starting walls and invest in research | 282 | – | – | 243 | 298 |
| Wait for eight attackers, four near the prize | – | – | 249, 267, 288 (seeds 1–3) | – | – |

Persia reached thirteen towns on turn 100 in the raid, then lost them all. The Egyptian economy reached 22 towns by turn 160 in the research trial. Enemy chariots came before comparable units of our own. The Hittite leader reached the approaches to Nineveh, then the loss of a home town pulled the army back. In a separate arena test I tried a Hittite character with temper 1 1 1, purse 800, six envoys and a price ceiling of 1200. It held 11, 42 and 64 towns on seeds 1–3 and exactly one objective each time.

For the test I chose the central land route and added ram research after monarchy. Ladders alone were too easily lost. I have no practice win. The purpose of a fixed test is to count the failures as well as any victory.

The three wave trials ran on seeds 1–3. The ram priority was the last change before freezing the program. I did not repeat the practice trials on the frozen file. My count is 26 finished program practices, three character games, two arena baseline checks and one interrupted practice, plus the hand openings. The judgement uses the [prior registration](https://github.com/diegoami/totengine-lab/commit/5345e9cd20d7e3b9ea67b42feba8b90763ab4314). I used a separate checkout and release build with the same staged Assyrian scenario for all three arms.
