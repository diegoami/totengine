# Four Prince sides without partners

The standard AI (`original-units-1`) played the other sides, with each scenario's
native barbarians. The plain AI and the tweaked AI in the seat both use
`SEES = None`. The measurements here use the release examples built from
`ded1c5c7`. The [judgment plan](judgement-plan.md) reserves separate seeds.

| Side | Plain AI, seeds 1–8 | Best practice | Judgment |
| --- | --- | --- | --- |
| Federals | 0/8, 22–31 of 46 points | 0/8, up to 38 | Stopped after four trials |
| Japanese | 0/8, 10–20 of 28 points | 0/8, up to 26 | Stopped after four trials |
| Allies | 0/8, Axis at 17–20 | 2/8, lowest Axis score 14 | Stopped after four trials |
| Vandals | 0/8, 5–13 of 14 points | 5/8, up to 16 | Miss, 8/24 |

## Federals

The [eight baseline games](federals-baseline.jsonl) all reached turn 84 and
ended in decisive defeat. The Federal point totals by seed were 28, 30, 22,
26, 31, 30, 27 and 31.

Seed 1, followed order by order. The trace ended on the same board as the baseline.

- Turn 10 opened at 34 points with 28 land fighters, 17 of them Field Artillery. Baltimore, Cincinnati, Philadelphia and Saint Louis each had two fighters. The Federal seat held Richmond and Louisville.
- At turn 20 Baltimore had four fighters and Philadelphia three. Across the map, 39 of 42 land fighters ended the turn on their starting squares. Richmond had fallen on turn 17, and the sole subsequent Federal land attack on it failed on turn 18.
- At turn 40 all 52 land fighters ended where they started. The largest stacks were four each at New York, Albany and Philadelphia. Field Artillery accounted for 49 units, with attack 2 and defense 4.
- The treasury opened turns 10, 20 and 40 with 354, 352 and 449 gold. It spent 195 on 12 rush purchases over the game. This seat started Kentucky at ceasefire and was at war by turn 10.
- Norfolk was worth a point and showed one defender on turn 10. Warships attacked repeatedly but could not occupy it. The first experiment redirects Field Artillery orders to Union Infantry (attack 5, defense 3), including queues already building the guns.

| Practice change | Wins | Final points by seed | What happened |
| --- | ---: | --- | --- |
| [Union Infantry in place of Field Artillery](federals-infantry.jsonl) | 0/8 | 34, 30, 19, 20, 25, 28, 28, 26 | The AI sent more units into combat. Losses in attacks with estimated odds below 10% rose from 20.63 to 51.38 per game. |
| [Gather attackers with `muster`](federals-muster.jsonl) | 0/8 | 32, 30, 27, 32, 29, 28, 33, 38 | Mean points rose from 28.13 to 31.13. The best seed still finished eight short. |
| [Guard objective towns](federals-guards.jsonl) | 0/8 | 35, 30, 31, 31, 24, 30, 31, 31 | Mean 30.38. The best seed still finished 11 short. |
| [Direct separate armies through Virginia and Kentucky, with guards](federals-fronts.jsonl) | 0/8 | 31, 31, 31, 31, 24, 30, 34, 32 | Mean 30.50. In seed 1 the western army occupied Louisville on turn 9. On turn 39 the eastern army declined to attack five defenders in Richmond with a Field Artillery at effectively zero odds. |

The seed-1 seat never offered a Diplomat or Spy in any city's production list
through turn 83. The tactical reruns therefore used the units the seat could
build. The fourth experiment used two `Targets` tweaks with `leave=2` and `force=2`.
The eastern route (`reach=14`) was Richmond, Petersburg, Gordonsville, Norfolk,
Raleigh, Wilmington, Columbia, Charleston and Savannah. The western route
(`reach=18`) was Louisville, Lexington, Paducah, Bowling Green, Nashville,
Memphis, Chattanooga, Corinth, Atlanta and Little Rock. It kept the third
experiment's objective guards.

Muster had the best mean and is retained in
[`civil_war_federals.py`](../../../tools/player/tweaks/civil_war_federals.py).
All four variants fell below 3 of 8. The 24 Federal judgment seeds are unused.

## Japanese

The [eight baseline games](japanese-baseline.jsonl) reached turn 46 and all
ended in marginal defeat. The Japanese point totals by seed were 17, 19, 20,
10, 12, 17, 17 and 19.

Seed 1, followed order by order to the same final board as the baseline.

- Turn 10 opened at 16 points with 69 land fighters. Osaka had five and Fushun, Seoul and Davao had four each. Four of the 11 surviving transports were in Davao.
- Turn 20 opened at 18 points. Harbin, Seoul, Taipei, Sapporo and Niigata each had four fighters. Nine of the ten transports were back in home ports, and 50 of 77 fighters ended the turn where they started.
- Turn 40 opened at 17 points. Harbin, Fushun, Tokyo and Sapporo each had five fighters. All ten transports were back in the home islands, while 52 of 83 fighters ended the turn where they started.
- Opening gold on turns 10, 20 and 40 was 2,451, 2,287 and 2,837. The AI spent 5,304 over 128 rush-buy orders and issued no incitement. All 11 starting cities could build Diplomats and the seat began with five.
- Peking's two wonders made it worth three points. The AI won one attack there and lost 20. Shanghai finally fell on turn 25 after repeated naval attacks. The first experiment sends diplomats from the mainland along the rail network and uses their purchase quotes before standard production spending.

| Practice change | Wins | Final points by seed | What happened |
| --- | ---: | --- | --- |
| [Buy mainland objectives with Diplomats](japanese-envoys.jsonl) | 0/8 | 15, 14, 13, 16, 15, 18, 13, 14 | No successful incitements in eight order records. Seed 1's first Peking quote returned `TooClose` and Shanghai cost 2,628 against 1,227 on hand. Mean points fell from 16.38 to 14.75. |
| [Keep two defenders in conquests](japanese-hold.jsonl) | 0/8 | 20, 19, 20, 18, 16, 19, 18, 14 | Mean 18.00. Five seeds improved, two matched the baseline and one fell. |
| [Concentrate land and air attacks on China](japanese-china.jsonl) | 0/8 | 18, 19, 18, 20, 16, 17, 15, 16 | Mean 17.38 with conquest guards. The opening trace put five fighters on the Peking march and lost both attacks on it in the first three turns. |
| [Direct loaded transports to island objectives](japanese-islands.jsonl) | 0/8 | 20, 26, 17, 15, 19, 16, 16, 15 | Mean 18.00 with conquest guards. Menado fell on turn 2 in seed 1, five turns earlier than in the baseline. Seed 2 finished two points short. |

The defense experiment sets `hold_conquered.turns` to 45. In the baseline
Kendari and Makassar both started turn 35 without a land fighter. Tsingtao
opened turn 39 with one and was lost before the next turn. The third experiment
keeps those guards and directs a land army and nearby aircraft at one Chinese
objective at a time.

The last experiment uses loaded transports already at sea. It directs Marines
toward one enemy island in reach and tries to disembark two defenders on the
turn of capture.

All four variants fell below 3 of 8. The 24 Japanese judgment seeds are unused.
The garrison-only file has the same mean as the island-landing variant and
is retained as the smaller change.

## Allies

The [eight baseline games](allies-baseline.jsonl) reached turn 46 and all ended
in stalemate. The Axis point totals by seed were 18, 17, 17, 18, 18, 19, 17 and
20. At most 16 Axis points gives the Allies a win.

Seed 1, followed order by order to the same final board as the baseline.

- Turn 10 found two soldiers in Alexandria, three in Suez and one in newly captured Tobruk. The Armor that took Tobruk on turn 4 had opened the road west.
- Turn 20 found one soldier in Alexandria, three in Suez and one in Tobruk. London had six and Washington five. Of 80 land fighters, 51 ended where they started.
- Turn 40 still found one soldier each in Alexandria and Tobruk, three in Suez, and five each in Manchester and Edinburgh. The fleet had kept a transport at Scapa Flow throughout.
- Opening gold on turns 10, 20 and 40 was 1,234, 1,158 and 395. The AI spent 1,431 gold on 19 rush buys and raised 180 from three sales.
- Tripoli had two visible defenders on turn 20 and no walls. A Cruiser lost on turn 3, then the turn-19 Armor attack failed while a Bomber won. Of five attacks on Tripoli, two succeeded, and the Allies never occupied it. No Allied unit attacked Oslo in this seed.

| Practice change | Wins | Final Axis points by seed | What happened |
| --- | ---: | --- | --- |
| [Concentrate the Egyptian force on Tobruk and Tripoli](allies-egypt.jsonl) | 0/8 | 19, 18, 17, 18, 17, 23, 18, 17 | Mean Axis score rose from 18.00 to 18.38. The sixth seed ended with 11 Allied points and 23 Axis points. |
| [Land Marines at Oslo with a battleship escort](allies-oslo.jsonl) | 2/8 | 18, 16, 18, 18, 14, 18, 18, 17 | Mean Axis score 17.13. In seed 1 the escort beat two defenders on turn 8. Marines occupied Oslo and two were there on turn 9. |
| [Continue the Oslo convoy to Amsterdam](allies-two-landings.jsonl) | 0/8 | 19, 17, 19, 18, 17, 18, 18, 19 | Mean Axis score rose to 18.13. None of the eight finished with the Axis on 16 or fewer. |
| [Advance from Tobruk toward Tripoli with air support](allies-tripoli.jsonl) | 2/8 | 18, 16, 18, 18, 15, 17, 18, 17 | Mean Axis score 17.13, tied with the Oslo-only trial. |

In the first Oslo opening trace, the transport outpaced the battleships and
disappeared between turns 6 and 7. The measured version keeps it alongside
its strongest escort. The third experiment continues to Amsterdam once Oslo
is held, using the same landing force and a two-defender floor at each city.

The Egyptian opening's seed 6 lost Alexandria between turns 8 and 9 and Suez
between turns 24 and 25. The final experiment leaves the standard AI in charge
until it takes Tobruk. The Tripoli column then marches with air support when
the army reaches the city's outskirts. It keeps the original Oslo landing.

In seed 1 the Oslo convoy held the city through the deadline, but the Axis
finished at 18. The Oslo-only version is retained as the simpler change.
All four variants fell below 3 of 8. The 24 Allied judgment seeds are unused.

## Vandals

The [eight baseline games](vandals-baseline.jsonl) reached turn 111. The
Vandal point totals by seed were 5, 6, 13, 7, 8, 7, 9 and 8. None won.

Seed 1, followed order by order to the same final board as the baseline.

- Turn 10 opened at six points. It had taken Sala, Berbers and Rusaddir without adding a point. Of 40 land fighters, 24 ended the turn on the same square.
- Turn 20 opened at seven points after Caesarea fell. Neither starting Warlord remained. Caesarea, Lambaesis and Caesaraugusta each held one land fighter.
- Turn 40 opened at eight points. Carteia held four fighters and Caesaraugusta three. Hippo Regius, conquered twice, held one. Six Carthago defenders were visible.
- Opening gold on turns 10, 20 and 40 was 923, 635 and 90. The AI spent 977 gold over 36 rush buys. The Visigoth ceasefire had become war by turn 20.
- Carthago was worth three points. Genseric won nine attacks there, but separate attacks never secured the city. Tingis, Caesaraugusta and Valentia fell later. The first experiment gathers attackers early with `muster` and leaves two in captured towns.

| Practice change | Wins | Final points by seed | What happened |
| --- | ---: | --- | --- |
| [Muster earlier and keep two in conquests](vandals-muster.jsonl) | 1/8 | 10, 9, 14, 12, 11, 7, 9, 9 | Mean rose from 7.88 to 10.13. Six seeds improved and two matched. The seed-1 camp concentrated mainly in Hispania and never occupied Carthago. |
| [Add dedicated objective guards to muster](vandals-guards.jsonl) | 0/8 | 12, 8, 7, 6, 8, 7, 7, 9 | Mean fell to 8.00. Attacks per game fell from 129.00 with muster to 80.25. |
| [Concentrate the African attackers on the coastal objectives](vandals-africa.jsonl) | 5/8 | 14, 16, 15, 13, 15, 8, 12, 15 | Mean 13.50. In seed 1 Carthago was ours by turn 62 and the scoring Leptis Magna by turn 80. The game finished at 14. |

In seed 1 the muster kept more of Hispania and took Tarraco twice. Valentia
was still lost between turns 8 and 9. The guard trial kept more troops at home and reduced offensive activity.
The next trial uses muster beside a separately directed African column.
It keeps the stronger attackers on the route through Caesarea, Hippo Regius,
Carthago and the objective at Leptis Magna.

The African column with muster is the candidate for seeds 57401–57424.
The practice score met the gate of 5 wins in 8 games. The candidate then won
8 of 24 in the [frozen judgment](vandals-judged.md). The plain AI won 1 of 24
and the idle seat won 0. Twelve wins were required for qualification.
