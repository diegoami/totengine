# OpenCiv2's conquering bot in our seat

The question, 2 January 2027: [OpenCiv2](../openciv2-reuse.md) has a program that plays to win by conquest, `tools/bots/conqueror.py`. Does it win, and what does it do better than ours?

**In short:** it wins 1 of 48 games here, and none of 12 at its own easiest setting. On land it takes seven times as many towns as the standard AI, and it loses more than twice as many as it takes. Its ships do not work. Two ideas are worth a fix
of their own, and a third as a skeleton only.

## How it was played

`tools/player/conquer.py` puts our protocol into the bot's words and back. The bot itself (`tools/player/openciv2/`) is unchanged. It sees what the seat sees. All worlds are new ones of the Original game, against the original's AI, and the side goes with the
seed. These are practice seeds and no judgement: nothing here goes into `players.json` or a client.

```sh
python3 tools/player/world_games.py conquer 1-12 --game new:original:small:3 --difficulty 0 --barbarians 0 --out DIR
python3 tools/player/world_games.py conquer 901-924 --out DIR
```

`conquer_mended.py` is the same with two faults of its ships mended ([below](#why-it-stays-at-home)).

## What it won

| World | Seeds | The bot | The bot, ships mended | The standard AI | Our partner |
| --- | --- | ---: | ---: | ---: | ---: |
| its own setting: small, three sides, Chieftain, villages only | 1 to 12 | 0 of 12 | 0 of 12 | not played | not played |
| normal map, five sides, Prince, Restless Tribes | 901 to 924 | 0 of 24 | 0 of 24 | 0 of 24 | **15 of 24** |
| small map, five sides, Prince, Restless Tribes | 901 to 912 | 1 of 12 | 0 of 12 | 0 of 12 | **7 of 12** |

Its one win is a conquest on turn 371 (small map, seed 905, where two of the four rivals were gone by turn 150). Our partner's wins are all by spaceship. On Prince the bot is destroyed in the end in 24 of 24 games on the normal map; the standard AI in 9.

Means on the normal map, of the sides that were still there:

| Turn | The bot: towns, soldiers, advances | The standard AI | Our partner |
| --- | --- | --- | --- |
| 100 | 7.5, 16, 9 | 4.2, 10, 9 | 15.8, 18, 12 |
| 200 | 12.7, 44, 20 | 7.3, 19, 18 | 30.5, 60, 31 |
| 300 | 12.8, 55, 27 | 8.7, 29, 29 | 33.0, 69, 54 |

## Is that fair to the bot?

- Its own faults are played as they are, and it gets nothing that it would not have at home. Where the two protocols differ stands at the head of `conquer.py`.
- **It was played at home too:** the unchanged bot in OpenCiv2's own binary at its pin, in a copy of Multiplayer Gold Edition, small world, three sides, Chieftain. Three games were followed to the turns 202, 212 and 342 (up to A.D. 1705). They had 12 to 17 towns
  and 114 to 142 units then, as in our games, knew at most one enemy town, and had sent out no ship. **None of them was finished**: the library that skipped the game's waits brought its clock to a limit. So they show the same growth and the same stall, and no win rate.
- OpenCiv2's page tells of one game won by turn 240. Nothing here contradicts that: with rivals on its own land it can win.

## Why it stays at home

1. Soldiers wait on sentry in the port. The bot counts all who stand in the port as its ship's cargo, and sentries board a ship as it leaves. A ship with cargo and without a target does not explore, so no target is ever found.
2. The port is the biggest town on the coast, chosen anew each turn. Two towns of one size take turns, and each change of production costs the ship.

With both mended it sails: in 12 games at its own setting 43 voyages, 57 soldiers landed, 38 ships lost, no win. One ship lands at most four men beside a town, mostly one or two, and Triremes sink on the open sea.

## What it does better, and worse

Eight games on the normal map, seeds 901 to 908, up to turn 400:

| | The bot | The standard AI | Our partner |
| --- | ---: | ---: | ---: |
| towns taken | 37 | 5 | 0 |
| its own towns lost | 91 | 28 | 24 |
| attacks won and lost | 620 and 449 | 181 and 118 | 4 and 0 |

It attacks whatever stands next to it, without a look at the odds, and leaves nobody in the towns it takes. What makes the difference on land is simple: from about turn 100 on every town without another need builds the best attacker, and **every attacker goes
to the nearest enemy town that it knows**, all the time.

## Ideas worth a fix of their own

1. **Every free attacker to one town, and always on** (for the scenario programs). The standard AI's soldiers wander; the bot's all go the same way. Worth it only together with what it lacks: the odds (`good_odds`), a strong enough group (`muster`, `siege`) and a guard for what is
   taken (`hold_conquered`). To be tried first on a scenario whose enemy stands on the same land.
2. **Look for the enemy on purpose**: soldiers without a target go to the edge of the seen land, and two empty ships along the seen sea, each to another part. Needed wherever a program has the seat's sight only. In the scenarios the towns are known already, so it is for standard games.
3. **The ship's plan as a skeleton**: gather at one port, sail, land, and after three turns without a step take another town; a landing square in hills or forest beside the town. The order of the steps is good. As the bot fills it in it took no game: a fix needs one fixed port,
   several ships that land together, a defender among the men, and no Triremes on the open sea. *This is a guess from its failures; no such fix has been tried.*

## Attribution

| Field | |
| --- | --- |
| Origin | `https://github.com/diegoami/openciv2`, `8b446f50abdfa7b9e2ec13af3c3176021e896b97`, `tools/bots/conqueror.py` and `tools/bots/civ2bot.py` |
| Licence and notice | MIT, Copyright (c) 2026 Richard Penman; the notice stands in [`tools/player/openciv2/LICENSE`](../../tools/player/openciv2/LICENSE) |
| Modifications | three lines at the head of each file that name the origin; the adapter is our own |
| Validation source | the measurements on this page; no rule of the game is taken from it |
| Class | project-authored tools |
