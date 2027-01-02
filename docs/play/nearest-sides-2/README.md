# Five Prince sides without partners

These trials use `original-units-1`, with government changes enabled and
its usual sight. Practice games use seeds 1–8. The [judgement plan](judgement-plan.md)
sets aside fresh seeds and gives the victory criteria.

| Side | Best tweak practice | Fresh candidate | Fresh plain | Fresh idle | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| Byzantines | 5/8 | 8/24 | 6/24 | 0/24 | Below 12 wins |
| Revolutionaries | 7/8 | 16/24 | 15/24 | 18/24 | Failed the idle comparison |
| West Romans | 5/8 | 10/24 | 4/24 | 0/24 | Below 12 wins |
| Japanese | 8/8 | 9/24 | 0/24 | 0/24 | Below 12 wins |
| British | 1/8 | — | — | — | Stopped in practice |

## Byzantines

The scenario file sets Deity (5) and Raging Hordes (3). The trials used
Prince (2) and Raging Hordes. All sixteen games reached turn 125.

| Practice arm | Wins | Byzantine points by seed |
| --- | ---: | --- |
| [Plain standard AI](byzantines-plain.jsonl) | 1/8 | 19, 19, 19, 20, 20, 20, 19, 22 |
| [`guard_objectives`](byzantines-guards.jsonl) | 5/8 | 22, 18, 21, 19, 22, 18, 21, 22 |

Guards reached the practice gate by themselves. This is the candidate for
seeds 59601–59624.

The candidate was frozen at `2fa588f9`. Its packaged practice games matched
all eight trial boards and orders. All 72 fresh games reached turn 125.

| Judgement arm | Wins | Mean Byzantine points | Range |
| --- | ---: | ---: | ---: |
| [Objective guards](byzantines-judged.jsonl) | 8/24 | 20.38 | 19–24 |
| [Plain standard AI](byzantines-judged-plain.jsonl) | 6/24 | 19.50 | 17–22 |
| [Idle seat](byzantines-judged-idle.jsonl) | 0/24 | 18.00 | 18 |

Guards gained 0.88 points per game on the same seeds. They improved 14 games,
tied five and scored lower in five. Ten games ended one point short. All
eight wins were marginal. The candidate fell short of the 12-win gate.
The [order record for seed 59614](orders/byzantines-59614.orders) finishes at 24 points.

## Revolutionaries

The scenario file sets King (3) and Restless Tribes (2). The trials used
Prince (2) and Restless Tribes. A dash indicates a game that ended before
turn 400 and had no deadline score.

| Practice arm | Wins | Hidden Foundation points by seed |
| --- | ---: | --- |
| [Plain standard AI](revolutionaries-plain.jsonl) | 3/8 | —, 13, 4, —, —, —, —, 15 |
| [`guard_objectives`](revolutionaries-guards.jsonl) | 7/8 | —, 15, 6, 13, 18, 3, 5, 9 |

Five plain games ended early, at turns 399, 392, 392, 396 and 321. With
guards, only seed 1 ended early, on turn 374. Guards reached the practice
gate by themselves and are the candidate for seeds 59701–59724.

The candidate was frozen at `9ca8230e`. Packaged practice on seeds 1, 4 and
7 matched the trial orders, including the early ending on seed 1 and both
deadline boards.

| Judgement arm | Wins | Games at turn 400 | Foundation points at turn 400 |
| --- | ---: | ---: | ---: |
| [Objective guards](revolutionaries-judged.jsonl) | 16/24 | 16 | 4–18 |
| [Plain standard AI](revolutionaries-judged-plain.jsonl) | 15/24 | 16 | 4–21 |
| [Idle seat](revolutionaries-judged-idle.jsonl) | 18/24 | 18 | 3–19 |

The idle seat won 18 times on these fresh seeds. Its records contain only
end turns and required replies. The guards won five seeds that the plain
AI lost, and lost four that the plain AI won. Both active arms ended early
in eight games. The idle comparison disqualifies this candidate.

[Guarded seed 59705](orders/revolutionaries-59705.orders) reached turn 400
with the Foundation at 7 points. [Idle seed 59707](orders/revolutionaries-idle-59707.orders)
reached the deadline with the Foundation at 12.

## West Romans

The Vandal version of The Fall of Rome sets Deity (5) and Raging Hordes (3).
The trials used Prince (2) and Raging Hordes. All 32 opening games reached
turn 111.

| Practice arm | Wins | Vandal points by seed |
| --- | ---: | --- |
| [Plain standard AI](west-romans-plain.jsonl) | 2/8 | 15, 15, 16, 15, 16, 21, 9, 10 |
| [Objective guards](west-romans-guards.jsonl) | 1/8 | 12, 16, 10, 15, 18, 12, 18, 15 |
| [Sortie](west-romans-sortie.jsonl) | 2/8 | 15, 15, 15, 6, 7, 15, 13, 16 |
| [Guards, muster and sortie](west-romans-combined.jsonl) | 2/8 | 10, 18, 16, 13, 12, 12, 10, 18 |

[Plain seed 1](orders/west-romans-plain-1.orders), followed order by order to
the same final board, ended with 15 Vandal points.

- Turn 10 opened with 95 Roman fighters, down from 152. Carthago still had four, Hippo Regius three, Caesarea two, and Tarraco and the scoring Leptis Magna one each.
- On turn 18 a Vandal Assassin killed Tarraco’s sole defender and the city fell. Caesarea’s last infantry fell to a Warlord on turn 19. The undefended city was taken on turn 20.
- Turn 40 opened with 38 fighters. Carthago had four, Leptis Magna three and newly captured Arelate one. Vandal Warlords had killed Hippo Regius’s last land defenders before it fell on turn 28.
- The treasury opened turns 10, 20 and 40 at 1,490, 80 and 64 gold. Fifty-four rush purchases cost 7,064 gold. No Roman attack was made on Caesarea or Hippo Regius.
- Three Vandal attackers beat three infantry in Leptis Magna on turn 110. Its three points made the difference between a Vandal win and stalemate. The first experiment concentrates four defenders in the named African and Spanish objectives.

[Four defenders in the named objectives](west-romans-frontier-garrisons.jsonl)
won 0/8. Vandal scores were 18, 12, 15, 18, 15, 12, 16 and 16.
The second experiment leaves deployments to the plain AI and uses
`good_odds` to conserve its soldiers. In the traced game 48 of the
54 Roman attack losses had estimated odds below 10%.

[Refusing poor attacks](west-romans-conserve.jsonl) won 3/8. Vandal scores
were 15, 9, 12, 12, 12, 10, 19 and 10. The traced seed’s hopeless losses
fell from 48 to zero, but it still ended at 15 Vandal points. Three other
seeds finished one point short.

With the static garrisons, seed 1 held Tarraco and Caesarea through turn
24 and Hippo Regius through turn 34. It still lost Carthago on turn 49 and
gave up 18 Vandal points. Roman Infantry and Legions both defend at 2.
Vandal Warlords attack at 8, and enemy Assassins at 15. The third experiment
keeps the attack filter and gives the frontier towns first call on Assassins
for counterattacks. At the start Carthago and Leptis Magna are building
warships, and Tarraco a Catapult.

[Frontier Assassin production](west-romans-frontier-assassins.jsonl) won 2/8.
Vandal scores were 15, 13, 18, 12, 12, 9, 18 and 9. On seed 3 with
`good_odds` alone, the Vandals took Hippo Regius on turn 20 and Carthago
on turn 39. The Romans never attacked either city. The next trial adds
`sortie` to strike at approaching stacks before they reach the walls.

[Poor-attack filter and sorties](west-romans-conserve-sortie.jsonl) won 3/8.
Vandal scores were 16, 11, 12, 12, 12, 9, 8 and 15. Defensive sorties
changed which seeds won, and three games again fell one point short.
In the seed-3 replay with the attack filter, Rome spent 7,997 gold on rush
purchases and entered turn 20 with 40 gold. The next trial keeps money for
Diplomats to recover Vandal-held objectives. Buying back was effective in
the published West Roman plan for the main Fall of Rome scenario.
[West Roman plan](../rome/strategy.md)

[Saving gold for buybacks](west-romans-buy-back.jsonl) won 2/8, at Vandal
scores of 12, 13, 14, 13, 10, 12, 15 and 9. On seed 1 a Diplomat reached
Olisipo and asked for a price on turn 8. The game quoted 665 gold and said
the seat could not afford it. The next trial sells surplus buildings
before the Diplomats act, so they can afford their first quotes.

[Funding the buybacks with sales](west-romans-funded-buy-back.jsonl)
won 2/8, at Vandal scores of 11, 12, 14, 19, 14, 19, 15 and 11. Seed 1
made the Olisipo purchase on turn 8 and won by one point. The package
failed to do better across the eight games.

In plain seed 1, 50 Roman Infantry and six Legions disappeared during
rounds in which their home cities fell. Ten of those units disappeared in
the first round. The next trial puts `rehome` beside `good_odds` to preserve
units already stationed in safer cities.

[Rehoming soldiers](west-romans-rehome.jsonl) added one to seven orders per
game and won 2/8, at Vandal scores of 12, 13, 16, 12, 15, 10, 18 and 9.
The next trial concentrates on the two three-point cities, Carthago and
the scoring Leptis Magna. It keeps six defenders there and leaves at least
two behind in any town that sends reinforcements.

[Blocking departures from the two three-point cities](west-romans-major-garrisons.jsonl)
won 0/8, at Vandal scores of 18, 13, 15, 19, 15, 12, 15 and 16. The
next trial adds `last_days` to the attack filter. The Vandals gained
three points when Leptis Magna fell on turn 110 in plain seed 1. Three
games with the filter alone were one point short at the deadline.

[Last-days orders](west-romans-last-days.jsonl) left seven Vandal scores
unchanged and moved seed 6 from 10 to 13. The result was 2/8. The plain
replay also shows that the Huns captured Roman cities 18 times, the
Francs six times and the Visigoths five times. The next trial asks those
three for peace to ease pressure away from the Vandal front.

[Asking for peace away from the Vandal front](west-romans-other-fronts.jsonl)
won 2/8, at Vandal scores of 13, 13, 12, 12, 12, 8, 19 and 9. Six seeds
held more Roman cities at the deadline than with the attack filter alone.
On seed 3 the Romans had 88 fighters on turn 110. They had lost Carthago
on turn 68, Hippo Regius on turn 33 and Caesarea on turn 24, and had
attacked none of them. The next trial directs the spare army toward those
objectives when the Vandals hold them.

[Direct retakes after the peace orders](west-romans-direct-retakes.jsonl)
won 2/8, at Vandal scores of 11, 12, 12, 16, 15, 15, 6 and 12. The
peace-only seed 3 still had 659 gold on turn 100, up from 356 with the
attack filter alone. The next trial uses the funded buyback plan with
the improved economy from peace on the other fronts.

[Peace with funded buybacks](west-romans-peace-buybacks.jsonl) won 3/8.
On seed 6 Diplomats bought Arelate three times, on turns 82, 86 and 103.
On seed 7 they bought it twice. The next trial applies `hold_conquered`
after the Diplomats act, to preserve the points they buy.

[Holding the bought towns](west-romans-hold-buybacks.jsonl) won 4/8, at
Vandal scores of 10, 12, 18, 16, 12, 8, 7 and 11. Seeds 2 and 5 were
one point short.

Both one-point losses included the loss of Carthago. It fell on turn 79
in seed 2 and on turns 61 and 81 in seed 5. Both games held Leptis Magna
through the deadline. The next trial keeps four defenders in Carthago
from turn 50, while keeping the buyback and conquest-guard orders.

[Holding Carthago from turn 50](west-romans-hold-carthago.jsonl) won 5/8,
at Vandal scores of 8, 11, 18, 16, 12, 8, 6 and 11. All four previous
wins held, and seed 2 crossed the threshold. This is the candidate for
seeds 59101–59124.

The candidate was frozen at `1f48b0e4`. Its release build reproduced
practice seed 2 order for order and matched its board. All 72 fresh games
reached turn 111.

| Judgement arm | Wins | Mean Vandal points | Range |
| --- | ---: | ---: | ---: |
| [Buybacks and the Carthago guard](west-romans-judged.jsonl) | 10/24 | 11.46 | 5–17 |
| [Plain standard AI](west-romans-judged-plain.jsonl) | 4/24 | 13.33 | 7–19 |
| [Idle seat](west-romans-judged-idle.jsonl) | 0/24 | 15.42 | 12–24 |

The candidate lowered the Vandal tally by 1.88 points per game. It
improved 13 games, tied four and scored worse in seven. Four games ended
with the Vandals at 12, one point short of a Roman victory. The candidate
fell two wins short of qualification. [Seed 59114](orders/west-romans-59114.orders)
ended at 5 Vandal points and [seed 59123](orders/west-romans-59123.orders)
at 12.

## Japanese

East Wind, Rain sets Prince (2) and Villages Only (0), the settings used
here. Every opening game reached turn 46.

| Practice arm | Wins | Japanese points by seed |
| --- | ---: | --- |
| [Plain standard AI](japanese-plain.jsonl) | 0/8 | 17, 19, 20, 10, 12, 17, 17, 19 |
| [Objective guards](japanese-guards.jsonl) | 0/8 | 16, 21, 20, 23, 23, 18, 20, 22 |
| [Sortie](japanese-sortie.jsonl) | 1/8 | 18, 15, 33, 17, 19, 16, 27, 18 |
| [Guards, muster and sortie](japanese-combined.jsonl) | 2/8 | 29, 26, 30, 20, 18, 25, 26, 16 |

[Combined seed 2](orders/japanese-combined-2.orders) was followed order by
order to the same final board. It scored 26 of the 28 needed.

- On turn 10 Japan held 18 points. Five fighters were in each of Tokyo, Seoul and Niigata. Nine of eleven transports were in port. Four transports had started the game at sea with at least two Marines on each tile.
- Turn 20 opened at 23 points, after taking Balikpapan, Kendari, Makassar and Kuching. Seven transports were at sea, and four of those shared a tile with one Marine each.
- Turn 40 opened at 24 points. Five transports remained and all were in port. Sixty of 85 land fighters opened the turn on the same square as the previous turn.
- The treasury opened turns 10, 20 and 40 at 420, 176 and 209 gold. One hundred rush purchases cost 8,837 gold. Japan held no wonders.
- The AI won eight attacks at Koepang, two at Surabaya, and two at Singapore without occupying any of them. The first experiment gives the transports already at sea a landing order while they still have two Marines.

[Loaded transport landings](japanese-loaded-landings.jsonl) won 4/8, at
24, 18, 19, 29, 30, 23, 31 and 30 points. All four wins came on seeds the
combined opening had lost, and both of its original wins became losses.

Muster issued no orders in four of the combined games. At the start of
seed 2 it chose the connected cities in the Japanese home islands, where
it had no land objective within reach. The next trial keeps the naval
landings and lets the army gather on the mainland when the usual camp
has no reachable target.

[The mainland camp](japanese-mainland-camp.jsonl) won 3/8, at 22, 20, 23,
32, 22, 25, 34 and 30 points. It improved four scores and lost the win
on seed 5. The loaded-landings package remains the better starting point.
The shared muster update was present in the mainland run. Its added
options kept the earlier behavior by default (`blind=False`, `busy=3`).

[Loaded-landings seed 1](orders/japanese-loaded-landings-1.orders) was
replayed to its 24-point board. Japan captured thirteen point towns by the end of turn
25 and lost Tsingtao and Chankiang on consecutive turns. It took both back
before the deadline. On turn 12 a transport and two Marines stood in
Manila with an Alpine Troop. On turn 30 a transport in Makassar had two
Marines, Armor and Alpine Troops on its tile. At dawn on turns 35 and 40
there was no transport at sea. The next trial puts the Marines back on a
transport when two defenders can stay in port and a target is in reach.

[Reloading at defended ports](japanese-reloaded-landings.jsonl) won 3/8,
at 22, 18, 19, 27, 30, 23, 31 and 30 points. All eight scored the same or
lower than the loaded-landings package. Seed 4 finished one point short.
The first attempt at the practice batch was restarted after a missing
import. The linked scores are from eight fresh starts with the import fixed.

The next trial returns to the loaded-landings package and keeps guards in
the towns won, using `hold_conquered` for the whole game. Before Tsingtao
fell in the seed 1 replay, it opened five of its last six turns with one
land fighter and no walls. Chankiang opened at zero on the last day before
it fell. The other objectives Kuching and Kendari also had single defenders
at the same time.

[Holding new conquests](japanese-hold-landings.jsonl) won 2/8, at 22, 19,
26, 19, 27, 20, 31 and 29 points. Seeds 4 and 5 changed from wins to losses.
Seed 3 gained seven points and still fell two short.

The original landings plan could send only one transport per day. Four
transport tiles had at least two Marines at the start of loaded-landings
seed 1, three still did on turn 2, and none did on turns 3–4. The next trial
lets the other ready transports use that early opening on separate objectives.

[Simultaneous landings](japanese-simultaneous-landings.jsonl) won 3/8,
at 21, 17, 31, 21, 28, 28, 20 and 19 points. Seeds 3 and 6 became wins,
and 4, 7 and 8 became losses.

[Combined seed 1](orders/japanese-combined-1.orders) was replayed beside
the 24-point loaded-landings game on the same seed. The combined package
had Robotics at dawn on turn 3, Fushun and Tsingtao were building Howitzers,
and Howitzers won eight fights at Peking. Peking fell on turn 15 and the
army reached Rangoon on turn 43. The landing variant never got Robotics,
used Artillery in those towns, and lost 18 attacks at Peking without taking it.

The turn 2 Diplomat at Portland stole Robotics in the 29-point replay and
Communism in the 24-point replay. Across the combined, loaded and
simultaneous landing arms, Japan built Howitzers in 11 games and won nine
of them. It won none of the 13 games without Howitzer production. The
next experiment sends a remaining North American Diplomat to another
American town from turn 3 if the earlier missions have left Japan without
Robotics.

[The second technology mission](japanese-another-technology-raid.jsonl)
won 8/8 at 32, 37, 39, 29, 30, 35, 31 and 30 points. All four earlier wins
kept their exact boards. Each of the four losses became a win. In
[seed 2](orders/japanese-technology-raid-2.orders), the surviving Diplomat
reached Seattle on turn 4 and Howitzer production began that turn. This
is the candidate for seeds 58201–58224.

The candidate was frozen at `c1a8d7ff`, with the same `23ffe10f` release
engine used for practice. Its separate worktree matched practice seed 2
order for order and produced the same 37-point final board.
All 72 fresh games reached turn 46.

| Judgement arm | Wins | Mean Japanese points | Range |
| --- | ---: | ---: | --- |
| [Loaded landings and the second technology mission](japanese-judged.jsonl) | 9/24 | 25.79 | 17–34 |
| [Plain standard AI](japanese-judged-plain.jsonl) | 0/24 | 17.17 | 10–25 |
| [Idle seat](japanese-judged-idle.jsonl) | 0/24 | 7.04 | 3–10 |

The candidate scored higher in 21 paired games and lower in three, with a
mean gain of 8.63 points. It ordered Howitzers in 16 of 24 games and won
nine of those. Seven games with Howitzers still fell short, and none of
the eight without a Howitzer order won. The fresh result fell three wins
short of the gate. [Seed 58217](orders/japanese-58217.orders) ended at 34
points and [seed 58209](orders/japanese-58209.orders) at 27.

## British

The American Revolution sets Deity (5) and Roving Bands (1). The trials
used Prince (2) and Roving Bands. All 32 opening games reached turn 78.

| Practice arm | Wins | British points by seed |
| --- | ---: | --- |
| [Plain standard AI](british-plain.jsonl) | 1/8 | 14, 19, 24, 7, 17, 22, 14, 10 |
| [Objective guards](british-guards.jsonl) | 0/8 | 16, 14, 17, 9, 20, 15, 12, 12 |
| [Sortie](british-sortie.jsonl) | 0/8 | 16, 6, 18, 10, 22, 18, 10, 6 |
| [Guards, muster and sortie](british-combined.jsonl) | 1/8 | 10, 6, 16, 17, 24, 16, 11, 12 |

[Plain seed 6](orders/british-plain-6.orders) scored 22, two points short.
The plain AI had the highest mean of the four arms and is the starting
point for the next trial.

The order-by-order replay reached the same board.

- On turn 10 the British had 11 points, 28 land fighters and two in New York. Wilmington counted for a point and had walls with no land fighter inside.
- Turn 20 opened at 15 points and 37 fighters. Savannah had fallen on turn 16, and Wilmington still had no land fighter at dawn.
- Turn 40 opened at 21 points and 42 fighters. Boston had fallen on turn 33 and opened turn 40 undefended behind its walls.
- The treasury opened turns 10, 20 and 40 at 237, 198 and 184 gold. It spent 1,559 on 34 rush purchases and took 1,183 in city captures.
- The fleet lost a Warship and a Frigate attacking Charlestown on turn 1. Its transport left with three land fighters still on board. The British never occupied the town. At Philadelphia, 15 attacks went in one at a time and all lost. The first tweak keeps the escorts from charging the town while the transport lands the three fighters nearby.

[The Charlestown landing](british-charlestown-landing.jsonl) won 0/8, at
13, 6, 16, 6, 16, 16, 10 and 15 points. The existing win and the 22-point
near miss both became losses. The next trial returns to the plain AI and
gathers at least four Artillery for Philadelphia to replace the observed
piecemeal attacks on that city.

[The Philadelphia muster](british-philadelphia-guns.jsonl) won 1/8, at
15, 13, 18, 14, 19, 24, 13 and 10 points. It turned the followed loss
on seed 6 into a win. The attacks on Philadelphia in that game were
still single orders from the base AI on different turns.

The third trial returns to the plain AI with two defenders held in new
conquests for 45 turns. In the plain replay Wilmington was empty when it
fell on turn 32. Hillsboro fell twice with at most one fighter,
and Baltimore fell on turns 42 and 72 with one fighter and then none.

[Holding new conquests](british-hold-conquests.jsonl) won 0/8, at 17, 18,
19, 13, 22, 19, 15 and 11 points. It improved five scores compared with
the plain seat and lost the existing win. The British trials stopped
after the three library openings and three investigated causes. No tweak
won more than one of eight. Seeds 54601–54624 were unused. The file keeps
the Philadelphia muster, the investigated change with a practice win.
