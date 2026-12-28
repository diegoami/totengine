# Handover: Caesar's Gallic Wars and the other scenarios with Lua scripts

> **Know this first.** 50 points, a marginal victory, cannot be had without the revolt of Vercingetorix. The best fifteen conquests, with Genava and
> Vesontio, give 47 points; the sixteenth sets the revolt off and only then opens the towns of the Arverni. And 15 of those 47 points lie beyond
> the sea: without ships fifteen conquests give at most 37. No game here has tried the ships, and none has withstood the revolt.

Written on 2026-12-29 for somebody who has seen none of the work. Longer texts: [Caesar's diary](../caesar/diary.md),
[Napoléon's notes](../napoleon/notes.md), [the seat's protocol](../protocol.md), [what the engine does for scripts](../../tracks/fragments/lua-scenarios.md).

**Caesar has not been won here.** Six games by hand count: best 32 points, 50 are a marginal victory. The person who played had read the script.

## Installing the four scenarios

No file of theirs is in the repository. The archives are on the Scenario League (addresses in [scenarios.md](../../scenarios.md)); unpack each into
a new folder first and look at it. They go under `Scenario/` of the Test of Time folder that `CIVTOT_HOME` names.

| Scenario, author | From | Into | Start |
| --- | --- | --- | --- |
| Caesar's Gallic Wars, TheNamelessOne | `Caesar.zip`, its folder `Caesar` with `Sound` | `Scenario/Caesar/` | `Caesar.scn` |
| Napoléon I, tootall | `Napoleon_v1.3.zip`, its folder `Napoléon`; then `events.lua` out of `Events_Nap_v1_5.zip` over the old one; `Units_Nap_v1.3.zip` holds a `Units.bmp` | `Scenario/Napoleon/` (without the accent) | `Napoleon.scn` |
| American War of Independence | `AWI_Scenario_Files.zip`, `AWI_LUA_Files.zip`, `AWI_Improvements.zip`, `AWI_Tiles.zip`, all into one folder | `Scenario/AWI/` | `AWI.scn` |
| Warring States, Dadais | no archive: it comes with the ToTPP installation that the cloud setup restores | `Scenario/china/` | `Warring States.scn` |

A program needs `cargo build --release -p totui --example seat`; `SEAT` can name another build of it. The scripts run in a sandbox without files,
programs or network. A record belongs to the build it was made with.

## Caesar

**Aim.** The Romans have 106 turns, a month each, from May 58 B.C. 76 points can be had: 70 decisive victory, 50 marginal victory, 30 marginal
defeat, 10 decisive defeat. The author asks for the Roman seat and wants the cities in the top right corner left alone.

| Towns | Points |
| --- | --- |
| Genava, Vesontio (no "conquests" for the script) | 3, 1 |
| Aisne, Nervii, Aduatuca, Samarobriva; Bibrax, Nemotecena, Portus Itius, Bratuspantium | 3 each; 1 each |
| Namnetum; by sea Darioritum, Gesoscribate, Stronghold, Fortress, Isle Fort; Juliobona, Augustodorum, Aulerci, Cenomani, Condate | 3 each; 3 each; 1 each |
| Limonum, Sotiates, Tarusates, Lapurdum; Santonum, Burgidala | 3 each; 1 each |
| the Arverni: Alesia, Avaricum, Lutetia, Gergovia, Uxellodunum and smaller ones | 19 together |

**What the script does.** A person can find all this out by playing.

* `k` with a Centurion on Village ground in Gaul: a cheap soldier for 250 denarii, three times a turn. With Caesar in northern Italy in winter:
  money, three times a turn. With archers and engines: a shot, on the right ground only; the Onager needs a Prepared Site.
* Winter is December to March (turns 8 to 11, 20 to 23, ...): everybody walks half as far.
* Taking Aisne and the Nervii brings hordes the same night. Five Belgian towns end the Belgian levies.
* Ten conquests at the start of a winter turn: Ambiorix, with about 90 men each turn until he is dead.
* Sixteen conquests: Vercingetorix. About 70 men at once, some 20 each turn, and the land of the Arverni opens. Each of their towns that falls ends its own
  levies. Killing the Townfolk of Alesia puts him there with 22 men and some 100 around; his death ends the revolt.
* Taking Namnetum gives two quinqueremes and six triremes, and the Veneti twelve ships. Taking Condate opens the forest to Brittany.
* A lost legion or leader brings unrest and disbands men elsewhere.

**Game by game.** 1 (seed 1): 7 points, garrisons stripped. 2 (seed 11): 25, too slow. 3 (seed 21): a drill. 4 (seed 31): 32 on turn 75, then the
revolt with four men in most towns. 5 (seed 41): 25 on turn 66, five stacks lost at night. 6 (seed 51): a drill for a program, slower than the hand. 7 (seed 61):
the best run of all to turn 88, 31 points and 371 units, then the revolt: 27 points and 226 units on turn 91.
Its orders are in [hand-seed61.orders](../caesar/hand-seed61.orders).

**What to do next.**

1. Repeat game 7 to turn 62 (the diary has the table), but take Vesontio early and send 70 men, not 37, to Aduatuca.
2. Legions alone against ordinary towns, all through the game; cheap men follow as garrisons.
3. From turn 62 try the ships. Nobody has. Without them fifteen conquests give at most 37 points, with them 47.
4. Choose the hour of the sixteenth conquest. 50 cannot be had without it. Two legions in each town near the Arverni are the untried answer.
5. Try Prepared Sites with Onagers before Aduatuca. Nobody has.

**Traps.**

* A beaten stack in the open dies whole. No night outside without two healthy legions.
* The slowest legion sets the pace: leave a wounded one behind. One with 1 health of 40 held up forty men for three turns.
* Outposts (defence 30) cost 15 to 30 cheap men each; at Augustodorum three stand around the town.
* One hidden spearman stops a column by his zone of control; peaceful tribes bar the way as well, until war is declared.
* Flying from town to town (Forced March) loses about one unit in three when enemies are near.
* The new legions I, V, VI and XV appear in Italy and Narbonensis and wait there until fetched.
* `tools/player/caesar.py` marches, storms and comes home, but chooses no goals. The rules found in game 7 are not in it, but in the folder named below: legions storm at odds above
  0.9 and cheap men only elsewhere; the men close up on the square that the legions reached. Its `toward` sends each man his own way around
  an enemy, so move armies with `drive`.
* The helpers of game 7 lie, rough as they are, in `tools/player/caesar-hand/`. With `CIVTOT_HOME` and `SEAT` set, `./run4.sh 61 mygame` there
  begins a game and plays to turn 7; then `./ask.sh /tmp/mygame.sock < code.py` runs Python in it, whose first line is
  `exec(open('g7b.py').read())` (`names()` counts the towns' men, `day2([], w, FEED)` ends a turn, `echo quit` stops it). Tried from there up to turn 7 only.

## Napoléon

Not won. As France, Paris fell on turn 20 without orders, on turns 23 to 40 with small programs, and in two games not by turn 46. 11 of 13
objective cities are a decisive victory, 10 a marginal one. For a player the script matters in this: `k` makes a gun's shell, and regiments with some marshals;
winter from November to March; Prussia joins between turns 10 and 15; Austria makes peace for Wien, Prag and Venezia; allied recruits come on the second map
and cross with `n`; enemy ships in the blockade zones cost money. Stacks do not die whole here. Speed on the first three turns counts, for the towns
behind the front hold one or two units. All else is in the notes. Another session played it as well: look for its diary.

## Warring States

Nobody has played it here to win; it was run for up to 61 turns with computer players. No score was found in its script; the manual (`ReadMe.pdf`, eleven pages of pictures)
says only that the victorious state rules China. It begins in 351 B.C.; seven states. From that manual:

* The state's form of government comes by history. Taxes go to gold, luxuries, or *supplies* in place of science.
* Towns, tribes, fortresses and domains are units; they pay tribute and spread culture, and culture makes territory. Civils found a domain and make
  it into a town, in the end a city.
* Field armies may not enter the land of a state one is at peace with. Armies eat supplies each turn, more of them abroad; without them they turn weary, slow and weak.
* A unit of one's own on the far side of the enemy gives a bonus to the attack. The Great Wall helps the defence.
* Infantry needs barracks, cavalry a war warehouse as well, armies war wagons too. Bigger cities raise bigger armies, for food. Units of nine thousand may become generals.

A person's round takes 2.5 to 3.5 seconds. Stacks do not die whole.

## American War of Independence

Runs with its scripts; nobody has played it to win. It begins in July 1776 with the British holding New York. Stacks do not die whole. Its events come from a text file
read by the author's own Lua.

## For the engine

* **Corrections in 64 bits** (`7165092b` on `claude/lab-fall-of-rome`): `terrain_work::ALL_GROUNDS` (2147483648) is still `u32` on this branch and has to be
  `u64` when the two meet. This branch has not merged it.
* **Transformation with "no"** in the Rules: the original takes the order and ends with ground 15, ours leaves the land.
* The computer's own choice of what to work on was not compared for the grounds 11 to 15.
* `civ.getOpenCity` always answers with no city, and `civ.getCurrentTile` is not there while no unit is in hand.
* Warring States, of its own fault: a ruler's name without quotes on turn 40, and a tile beyond the map's edge. The script call stops there, as noted in the fragment.
* Napoléon: a captured Prussian gun left in Berlin stops the script for that turn, by the author's own line.
* **The seat's `load`** plays all orders again, so late saves load slowly; a game of 90 turns has 45,000 orders.
* Nothing half-built is left on this branch.
