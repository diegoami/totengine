# The original's production choice: a map for porting it in parts

Track X, slice 1 (#119, under #117). Edition: Test of Time 1.1, `civ2.bak`, unpatched. This map preceded the Rust port.
Labels: **native** = that program run under Unicorn by [`tools/original_production_check.py`](../../tools/original_production_check.py);
**static** = read in its disassembly; **judgement** = this map's opinion. No original game was run.

`0x47e26b(city, best_unit, best_improvement)` answers what a city should build: a unit type, or minus an improvement's number (39 Capitalization, wonders
from 40), or 99 for no opinion. It is one routine of 8,020 instructions and 724 conditional branches (static). `0x434d81(city, item)` calls it and applies the answer.

* [`original-production.json`](original-production.json): the parts with every local, global and callee, branch coverage, digests.
* [`original-production-scores.txt`](original-production-scores.txt): every candidate's score in 4,318 contexts.

## Where this stands (2026-12-25)

* **Established:** the cut, the interface between the parts, the scores, the wrapper's effects (native); the rules as summarised here (static).
* **Not established:** what is under "Not reached"; the rules in the detail a port needs, which each slice reads again in its own range.
* **Update:** the cut was confirmed after #825. Slices 2–11 implement and test the independent chooser, wrapper and state adapter. The owner approved the experimental call in slice 12. The [runtime boundary](../tracks/fragments/X.md#slice-12--experimental-production-calls) and [track status](../tracks/STATUS.md) record its scope and checks.
* **To go on from the branch alone:** `bash tools/cloud_setup.sh tot`, `source $HOME/.config/totengine-cloud.env`, then the commands under "Running it", with
  `$HOME/totengine-probes/bin/python`. `--map` prints the parts and their locals. New contexts for a slice should have computed city totals, as `fresh_contexts` in the probe makes them.

## Result

**It can be cut** (native). Fifteen parts follow each other, no loop spans two of them, no register crosses, and no address of a local is ever taken. Each part was run as an
emulation of its own, on a new stack of random bytes holding only the locals this map declares, with random registers; inside the four candidate loops 14 more
seams get the same treatment. In all **5,808 contexts** (80,669 separate runs) the scores of all candidates, the answer, both recommendations, every byte of the data section and
map and the draws equal those of the whole routine. **None differs.**

| Contexts | Number | What they are |
| --- | --- | --- |
| saved | 870 of 918 | the cases of `ai_production_compare.py`; answer and both generators equal the recorded ones. **48 not run**: `turn01.sav` and `turn10.sav` of std1 are not among the fixtures. The 60 of `std1-final` are the same file as `standard` |
| track P's | 2,860 | 1,430 worlds of `edition_ai_build_check.py`, as built and with the stray byte supplied; answer and recommendations of all 1,430 equal the rows that probe makes |
| fresh | 2,078 | this probe's authored worlds, with city totals the original computed |

**Branches** (native): 1,360 of 1,448 ways taken, 660 of 724 branches both ways, all 61 targets of its two switches. What is left is under "Not reached".

**The wrapper** (native): a model of 30 lines gives every byte `0x434d81` changes in 1,374 runs, none differs.

## Five things a port must know first

1. **The chooser does not look at its own city's economy.** It starts with `0x4c5268(city, 0)`, which compares the last computed city `0x5d75b8` *with itself* (`0x4c5289`) and
   returns (static; native: no context changes any of these totals). So food, shields, support, waste, trade, mood, settlers and the shield row are those of **the city computed
   last**. Asked from the city's own phase that is the city itself. Asked for all cities at once (`0x4357ec`, a new policy or advance), all of them are judged by one other city's
   totals. The engine must keep these 13 numbers between calls. It also means that the saved cases and track P's worlds, which never ran a computation, were all
   judged with zero food, shields and mood. The header of `edition_ai_build_check.py` counts the city recalculation among what runs; it does not.
2. **The lowest score wins.** 999 means "not wanted". Improvements, wonders and envoys share one scale, other units another; they meet in one running best (`-0x2c`), and on a tie the
   earlier candidate stays. A unit also takes over from a *better* improvement, wonder or envoy, unless the city is in disorder, when no defender is there, or when more than one is
   missing on a landmass marked `0x10` (`0x485f0e..0x485f7c`).
3. **Improvement rules read the size of a city that does not exist.** The rules for Palace, Granary (people only) and Offshore Platform take the size of record
   `-0x270`, the counter of an earlier loop: normally one past the last city slot, size 0 in a fresh table; after an airlift, the city the unit came from.
   What stands there after cities were lost, or with all 256 slots in use, was not followed.
4. **The envoy rule reads a ninth treaty.** After its loop over civs 1 to 7 it reads `treaty[me][8]` (`0x4843ec`), which is the attitude byte `0x5f68e8`, 100 from a civ's creation. So
   the test is always true in a game: a civ with an envoy on the landmass wants no second one, unless in the race to space.
5. **The stray byte.** See below.

## The parts

Sizes and branches are static; "taken" is native. Difficulty is a judgement: S, M, L.

| # | Part | Range | Instr. | Ways taken | Scores | Main inputs | Difficulty |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | situation | `0x47e26b..0x47e704` | 271 | 43 of 44 | - | the totals (thing 1), `0x5f7270`, city record, leader, `0x55376f`, `0x5537c9` | S |
| 2 | ring | `0x47e704..0x47eb86` | 289 | 42 of 44 | - | tiles (terrain, bits, owner, who saw), stacks, `0x5d11f6`; **changes a tile** | M |
| 3 | census | `0x47eb86..0x47f34b` | 450 | 70 of 70 | - | every city and unit record, wonder costs, `0x43002e` | S |
| 4 | room | `0x47f34b..0x47f64f` | 183 | 39 of 40 | - | city flag `0x80000`, plan notes `0x5f7532` | S |
| 5 | early | `0x47f64f..0x47f8d7` | 138 | 42 of 42 | - | `0x49ed55`, `0x6076d2`, type table | S |
| 6 | defence | `0x47f8d7..0x47fc61` | 212 | 36 of 38 | - | the city's stack, foreign neighbours, marks `0x5f7170`, `0x5f6e70` | S |
| 7 | sales | `0x47fc61..0x47fe19` | 127 | 18 of 18 | - | four wonders and four buildings; **changes gold and buildings** | S |
| 8 | airlift | `0x47fe19..0x480561` | 446 | 66 of 68 | - | cities, stacks, policies, people's fighters; **moves or kills a unit, draws** | M |
| 9 | transporter | `0x480561..0x480c63` | 429 | 15 of 64 | - | needs a second map; fail by name | - |
| 10 | improvements | `0x480c63..0x48286c` | 1,771 | 295 of 310 | 1 to 39 | `Situation`, `0x49f381`, the totals, `0x5f6980` of the leading person, treaties, `0x5f73a6` | L |
| 11 | preferences | `0x48286c..0x482928` | 44 | 10 of 10 | - | people only; fail by name | - |
| 12 | wonders | `0x482928..0x483ef0` | 1,450 | 206 of 208 | 40 to 67 | `Situation`, `0x49f381`, `0x5f68bf`, `0x6287e8`, `0x5f7370`, ranks, treaties, gold, the stray byte | L |
| 13 | envoys | `0x483ef0..0x484a01` | 696 | 131 of 138 | roles 6, 7 | `Situation`, `0x49ed55`, treaties, military by landmass, trade routes | M |
| 14 | units | `0x484a01..0x485fba` | 1,312 | 297 of 302 | roles 0 to 5 | `Situation`, `0x49ed55`, type table, `0x5f6980`, `0x5f6a20`, sea size and shores, settlers' totals | L |
| 15 | choice | `0x485fba..0x4862fd` | 202 | 50 of 52 | - | the bests, city flags, `0x607736` | S |

Seams inside the loops, for ports that take a loop in two (static addresses, native check as above):

| Loop | Seam | From | Instr. to the next | |
| --- | --- | --- | --- | --- |
| improvements | item | `0x480ce4` | 1,676 | the body, once the item is allowed |
| improvements | weigh | `0x48276f` | 69 | points become a score; the running best |
| wonders | item | `0x482abe` | 225 | the body, once the item is allowed |
| wonders | table | `0x482e45` | 763 | the switch of 28 cases |
| wonders | weigh | `0x4839ae` | 358 | points become a score; the running best |
| envoys | item | `0x483f9c` | 605 | the body, once the item is allowed |
| envoys | weigh | `0x48492f` | 56 | points become a score; the running best |
| units | item | `0x484ab7` | 280 | the body, once the item is allowed |
| units | count | `0x484f3b` | 279 | base count by landmass |
| units | adjust | `0x4853f1` | 138 | defenders, missiles, ships |
| units | settlers | `0x48566c` | 265 | settlers |
| units | price | `0x485aa5` | 74 | cost against strength |
| units | finish | `0x485be9` | 199 | policy, support, war |
| units | keep | `0x485f02` | 41 | the comparison |

### What the parts hand on

Offsets are below `ebp`. This is the whole interface: a port can make it one struct, `Situation`, that the scoring loops only read.

| Local | Made by | Meaning | Read by |
| --- | --- | --- | --- |
| `-0x3fc` | situation | the city's owner | all |
| `-0x100` | situation | its landmass | ring to units |
| `-0xfc` | situation | the civ's policy there (`0x5f7270`): 0 attack, 1 defend, 4 expand, 5 grow | all but sales |
| `-0xb0` | situation | *at war here*: 1 if the policy is 0 or 1; or it is 4 and game flag 1 is set; or more cities the civ founded here belong to people than the leader's aggression + 1 | all loops |
| `-0x54` | situation | space race: `0x5537c9(civ)` + `0x55376f()`, 0 to 2 | improvements |
| `-0x26c` | situation, ring | food surplus: food - size x cosmic 2 - settlers x their food (plus 1 after a gift) | room, improvements, units |
| `-0x60` | situation, ring | 0; then ocean tiles of the city, a worked one counts 4 | improvements |
| `-0x48`, `-0x98` | situation | 2 x shields - support; trade - trade lost | improvements, wonders |
| `-0x78` | situation | 1 if a wonder is in production with 40 shields or more | wonders |
| `-0x8c`, `-0x14` | situation | working wonders in this city; of the civ | wonders |
| `-0xd8` | situation | mood: 2 disorder (city flag 1, or both `0xc000`), 1 happy = unhappy, else 0 | improvements, units, choice |
| `-0xac` | ring | distance to the civ's nearest city with a Port Facility (`0x5e6f70`, 9999 without) | improvements (Port Facility) |
| `-0xd4` | ring | foreign units standing on the city's tiles, whole stacks | room, wonders |
| `-0x20` | ring | farmland tiles | improvements (Supermarket) |
| `-0x268[80]` | census | the civ's **other** cities building each unit type, on the same landmass | envoys, units |
| `-0x3f8[80]` | census | the civ's units of each type on the landmass, settlers without a home left out | envoys, units |
| `-0xcc[28]` | census | per wonder: bits of the civs building it; own bit if another own city with more shields does; bit 0 if one of ours has the shields | wonders |
| `-0x2b4` | census | Barracks at other own cities on the landmass, built or in production; plus 4 with Sun Tzu | improvements, wonders |
| `-0x6c`, `-0x40`, `-0xe0` | census | Airports, Transporters, Port Facilities on the landmass | improvements |
| `-0x280`, `-0x108` | census | cities with a Palace or building one; the size of the largest | improvements (Palace) |
| `-0x3c`, `-0x64` | census | cities building parts of a ship: own others; people's | improvements (parts) |
| `-0xf0`, `-0x2ac`, `-0xa4` | census | other own cities building what this one builds; those with higher stored shield output; foreign civs' | wonders, choice |
| `-0x284` | census | other own cities here building wonders | wonders |
| `-0x128`, `-0x124`, `-0x4c` | census | the civ's units; settlers with mask `0x0200` of word `+6`; settlers without a home | early, units |
| `-0x270` | census | loop counter left over (thing 3) | improvements |
| `-0x104` | room | room for a new city: 1 if the nearest own city is more than 8 away, one more for a city above 6 with a food surplus under a government of 5 or more; only if the city asked for a founder (flag `0x80000`), and no foreign unit stands about | units (settlers) |
| `-0x38` | room | plan notes of kind 1 on the landmass, half as many again at war | units (defenders) |
| `-0x30` | defence | with policy 4: a civ at war with us has no city here | units |
| `-0x80`, `-0x2b0` | defence | defenders short: 0, 1 (some, but too few), or 2 (none at all); the same, but 0 when just one is missing | nearly all |
| `-0x278` | defence | units of role 2 plus half of role 4 in the city | improvements (Port Facility) |
| `-0x58`, `-0x2c` | loops | the choice and its score | loops, choice |
| `-0x2a0`, `-0x1c` | loops | the best improvement, wonder or envoy, and its score | choice |
| `-0x28c`, `-0x2b8` | units | the best unit and its score | choice |

### What each part does

Static reading, exercised by the native runs. The numbers in the scores file are the native values.

**situation.** Above. Also writes 999 to each requested recommendation.

**ring.** Counts over the 20 outer tiles. Then **a gift**: a computer's city with surplus 0, no settlers and no founder at hand (flag `0x40`) gets one tile
irrigated and, off a river, a road as well (`0x570f40(x, y, 0x14 or 4, 1, 1, map)`), without a settler. The last tile fit for irrigation wins, a plains tile with a resource ends the search,
and nothing happens if a person has ever seen the tile. It changes the map and adds 1 to the surplus.

**census, room.** Counting only. Census makes no change and needs no unported callee.

**early.** Two ways out. A computer civ with no unit at all, a government below 2 and no recommendations asked builds the last buildable defender without type flag `0x100`. Civ 0 keeps its unit, or takes
one of the same role that needs the advance which made it obsolete, if two civs know that advance and a person is among them or the difficulty is 4 or more (never at 0); with no unit in production it
takes type 19 if anybody knows advance 28 (`0x6076ee`), else 5.

**defence.** Defenders wanted: size / (4, or 3 beside a foreign unit; one less with a Palace, one more under policy 5), plus 1 at war or on a marked landmass. A capital wants at least 1 to 4 by its size and
the number of cities.

**sales** (computers only). An improvement that a wonder of the civ replaces is sold for its cost in shields as gold: Granary under Pyramids, Research Lab under SETI, Police Station under
Women's Suffrage, Cathedral under Michelangelo. All four can go in one call; the once-a-turn flag is not asked.

**airlift** (computers only, in the civ's own turn). With an Airport here not used this turn and policy 0 to 3: another city with an unused Airport, no foreign unit beside it, on a landmass of another
policy (or on this one if this city has no defender), with at least 3 units (2 if its policy is 4; two defenders if ours is 1). Its first unit whose role equals this landmass's policy is brought here, and both cities get flag
`0x10000`. Every hostile **person's** fighter in range of either city then draws `rand_int(0, 5)`, a veteran `(0, 2)`; 0 shoots the unit down. The only draws of the routine.

**transporter.** The same with the Transporter (35), flag `0x20000000` and cities on *other* maps. With one map every candidate is refused at `0x480628`: it reads and does nothing.

**improvements.** For 1 to 39 that `0x49f381` allows: own points, then the weight

    own >= 400:  16383
    else         own * (10 if marked as the situation is, else 20) * 3 / (3 + leader's civilization byte)
    + score / (3 + barracks here / 2)   if the city has Barracks
    + score / 3                         if Shakespeare's Theatre stands in it

*Marked* is the local `-0x90`: a rule sets it to 1, or to the *at war* value; it is compared with *at war*. Points come from a switch of 36 cases; Mass Transit, Solar Plant and Capitalization have none, so they
score 16383. Production-like items ask shields, trade-like ones trade, the mood ones the mood; SDI Defense and SAM Battery count the aircraft and missiles of the leading person
(`0x607770`), Coastal Fortress the ships; Aqueduct and Sewer ask how close size and surplus are to the limit. The parts of a ship run `0x55281f`, which also
rewrites the ship's estimates in the civ record (`+0xafe`, `+0xb00`).

**preferences** (people only). The list read from `Citypref.txt` by `0x47e120` (count `0x5d5664`, items `0x6289e0`): the first that the city lacks and can build is the choice, and wonders and envoys are skipped.

**wonders.** Skipped on a landmass marked `0x10`, below size 3, in trouble, or while the civ is small for its leader, unless a wonder is well under way. Points start at 8 + wonders in
the city + of the civ - gold / 200, not below 1; a switch of 28 cases adds the wonder's own reasons; then obsolescence, rivals, what is under way, the best production of the civ's cities (`0x5f7370`) and
the same weights as above. Once a wonder is the choice, later ones are compared by points before weights (`-0x8` against `-0x4`), not by score.

**envoys.** Roles 6 (Diplomat, Spy) and 7 (Caravan, Freight), same weights, a quarter more with Barracks. Role 6 looks for a landmass neighbour worth visiting, or for a civ that knows
the parts of a ship; role 7 counts the city's trade routes and the landmass's caravans.

**units.** Roles 0 to 5, never type 42. Gates by role; a base count from types there and in production; land and sea or air rules apart; the need for defenders; ships only on a sea that touches
two landmasses or, but for transports, has 48 tiles; settlers by room, size and government; then x (cost + 2) / ((attack + defence) x k x (moves + 1) / 2), k being 2, or hits / 10 + fire within 2 and 4 with option `0x10`, support, and last the comparison. With 512
military units or more neither this loop nor the envoys run, and an empty choice becomes Capitalization.

**choice.** People: 99 for each recommendation above 500, and by city flags `0x1000000` or `0x2000000` only the unit or only the improvement. Computers: a city building Palace goes on; a wonder needs a Temple first (else -4 is
answered); a wonder under way is kept, against a choice that is no wonder, if nobody has it, it is not obsolete, no other own city builds it, the city has two defenders, is not in need and does not celebrate.

## The stray byte

`0x483acf` reads `[ebp - 0xf4 - production]` as the rivalry of the wonder in production, whatever is in production (static; found by track P). For anything but a wonder that is a byte of
another local. `original-production.json` lists all 119 values. By static analysis 75 of them always hold a value by then: for example unit type 4 reads the
counter of an earlier loop over types, 8 the policy, 12 the landmass, 20 the size of the largest Palace city, the Airport the foreign units about, and the types beside them the upper bytes of the same. **These can be reproduced.** The other 44 are written on some paths only and otherwise hold what an
earlier routine left on the stack. Native: every context was run on two stacks (one of zeros, one of random bytes) when the read happened: 806 contexts read it, the byte differed in 87, and
scores or the answer in 50, all of them for productions among the 44. For those a port cannot be right; it should name a rule (judgement: 0, as an untouched stack) and count the case. The bit asked is the owner's, so the effect is points x 2 + 1 for every
wonder in that call.

## What the parts read, and where the engine has it

`A` = in `WorldState` or the rules, `N` = in the block `NativeAi` (only in games of `original-units-1`), `-` = **missing**.

| Original | Meaning | Engine |
| --- | --- | --- |
| `0x653848`, `88`, `58`, `0x65384c`, `0x6537e8`, `ec`, `0x653800`, `50`, `0x6537d0`, `0x653828`, `64`, `8c`, `0x6537fc` | the last computed city's food, settlers' food, settlers, shields, support, waste, trade lost, trade, happy, unhappy, aggressive units, supported units, shield row | **-** as state: `refresh_city_totals` returns most as `CityTotals` and nobody keeps them; aggressive and supported units and the row are not in it |
| `0x5f7370` | the best 2 x shields - support of the civ's cities; 0 at the round's start (`0x4709f1`), raised in each city phase (`0x4cb738`) | **-** |
| city flags `+6`: 1, `0x20`, `0x40`, `0x80`, `0x100`, `0x1000`, `0x2000`, `0x4000`, `0x8000`, `0x10000`, `0x20000000` | disorder, defender lost, founder at hand, by the sea, wonder just built, home of a caravan, celebrating, two marks of the mood and worker steps, Airport used, Transporter used | A |
| city flag `0x200000` | beside a body of water of more than 1 tile; ships, Coastal Fortress and Port Facility need it (`0x4332c8`, at founding) | A in saves; **-** for cities the engine founds |
| city flag `0x800` | beside a river or mountains; Hydro Plant (`0x43333a`, at founding) | A in saves; **-** for founded ones |
| city flag `0x80000` | the city wants a founder (`0x4cad56`, each city phase) | A in saves; **-**: the routine is not ported |
| city flags `0x10`, `0x1000000`, `0x2000000` | a person's automatic production | **-** (people only) |
| `0x5f7270`, `0x5f7170`, `0x5f6a70`, `0x5f6c70`, `0x5f7070`, `0x5f6f70`, `0x5f6e70` | policy, marks, military, strength, caravans, sizes, cities by landmass | N, the last in A |
| `0x5f6980`, `0x5f6a20`, `0x5f690e`, `0x5f6916`, `0x5f68bf` | units by type, cities building each type, military units, attack + defence, wonders by seven | N. **`0x5f6a20` must also move with every answer** (the wrapper), not only in the pass |
| `0x5f7532` | plan notes | N |
| `0x5f737c` | how the civ likes its sixth government (index 5), written while its cities are computed | **-** (the pass is given zeros) |
| `0x5f68b8`, `c4`, `c6`, `c8`, `e8`, `0x5f6900`, `aa`, `bb`, `bd`, `ae`, `0x5f6910` | advances known, word `+0x24`, reputation, treaties, attitudes, advances, gold, science rate, government, leader, cities | A |
| `0x606f48`, `49`, `4a` | the leader's three bytes | rules; the three columns are read in two places already |
| `0x607736`, `0x5f5c18`, `0x6076d2` | wonder places, what ends them, who knows an advance | A |
| `0x607770`, `71`, `72`, `81`, `82` | the leading person's civ, the first person's, ranks, the strongest civ, game family | A (`ai_state`, `research_settings`, `power_order[7]`, `game_mode`) |
| `0x6287e8` | the fewest wonders by seven any person has | N: `human_wonder_range` |
| `0x61bca8`, `+4`, `+7` | landmass record: land tiles; the size of a sea; the seas a landmass touches | A, A, **-** |
| `0x5d11f6`, `0x5d11fc` | whether a terrain can be irrigated, and under which government | rules |
| `0x5f73a6`, `0x5f73a0`, `0x5f739e` | parts, arrival and state of a ship | **-**, while #97 is open; zeros are the truth for a game without ships |
| `0x5d5664`, `0x5d5668`, `0x6289e0` | `Citypref.txt` | **-** (people only) |
| record past the last city slot | see thing 3 | **-**: size 0 is the rule to name |

## Callees

Sizes in instructions (static). "Ported" means the engine answers the same question; those answers were not compared again here.

| Callee | Size | What | Engine |
| --- | --- | --- | --- |
| `0x49ed55` | 314 | can the civ (this city) build a unit type | Slice 3 kernel. The gameplay call `can_build_unit` still asks the advance and civ mask only. |
| `0x49f381` | 361 | can it build an improvement | Slice 3 kernel up to the spaceship items. The gameplay call `can_set_production` still asks advance, presence and wonder only. |
| `0x49f2ab` | 53 | can it build a wonder | Slice 3 kernel, including the scenario restrictions. |
| `0x4449b0` | 36 | is a wonder obsolete | inside `active_wonder_city` |
| `0x55281f` with `0x5519b3`, `0x5518cd`, `0x55172e`, `0x553a60`, `0x553a10`, `0x5515d0` | 295 (1,405 with all below) | which part of a ship to build | not ported: spaceships (#97) |
| `0x5537c9`, `0x55376f` | 164, 28 | is the civ pressed in the race; is the race on | inputs of `ai_purchase`, `ai_diplomat`, `steal`; no function |
| `0x487ccf`, `0x487cfd` | 21, 21 | ship launched; ship begun | constants without ships |
| `0x570f40` | 118 | set a tile's improvement bits | a write to `map.improvements`; its network calls are not needed |
| `0x56cf7a` | 114 | is a tile fit for irrigation | input of `ai_ferry::settler`; no function |
| `0x570ebc` | 29 | how many landmasses touch a sea | not ported (needs the record's bits `+7`) |
| `0x4c135f` | 24 | is a tile worked | a bit of `City::worked` |
| `0x566a96` | 24 | number of set bits | trivial |
| `0x569afe`, `0x56a8c2`, `0x56cddc` | 107, 297, 19 | move a unit, delete it, wake it | done by the engine's own moves (`airdrop`, `removal`) |
| `0x4300af` | 65 | give or take a building | `City::buildings` |
| `0x5701d1`, `0x5700ff`, `0x570f15`, `0x57054f`, `0x5707a6`, `0x56fff0`, `0x5691ed`, `0x568fdf`, `0x56b64b`, `0x56b92f`, `0x56b0d3`, `0x56b1d3`, `0x566c40`, `0x568da2`, `0x42ffcc`, `0x4358f8`, `0x4359f9`, `0x43002e`, `0x444a28`, `0x444a61`, `0x49c820`, `0x554aa0` | 20 to 170 | map, stack, city, wonder and advance questions; the draw | ported |
| `0x566a30`, `0x566ae2`, `0x4030f0` | 24, 28, 24 | clamp, wrap, on the map | trivial |
| `0x4c5268` | 41 | returns at once when not forced | nothing to port here |
| `0x40cef0`, `0x41b190` | 21, 16 | the airlift's notice | UI only |

## The wrapper `0x434d81(city, item)`

671 instructions (static); `item` 99 or more asks the chooser, a smaller one is taken as it is. **All 19 callers pass 99**, so the other mode is never used. Native model, `wrapper_model` in the probe:

1. The count of cities building the old type (`0x5f6a20`) goes down, **before** the chooser is asked, and up again for the new one.
2. An answer of 99 or more changes nothing. A person's city pays the switch penalty of `0x4c0f37`; a computer's does not.
3. A computer that turns **from anything else to a wonder** loses half its shields. If another own city already builds that wonder nothing more happens to others; if not, and others build the wonder this
   city gave up, **they all follow to the new wonder**, unless the old one is still to be had, when only a notice is due.
4. A wonder begun with 0 shields, when the civ has none of its seven and every person has one, starts with difficulty x cost shields.
5. The start and abandonment notices latch bits 1 and 2 of `0x5e6e90`, even when autoplay suppresses the window. The switch notice has no one-shot bit. These are presentation effects.

### Who asks

| Caller | When (static) | Whose totals the chooser sees (judgement from the call order) | Engine |
| --- | --- | --- | --- |
| `0x4c5f20` in `0x4c596b` (growth) | a computer's city reaches size 2 | its own | city phase |
| `0x4c7001`, `0x4c74b9` in `0x4c6208` (production) | a computer's unit was built; a unit was built in a person's automatic city | its own | city phase |
| `0x4c7967`, `0x4c79da`, `0x4c7a12` | the wonder went to another; the ship is launched; no part is needed | its own | the last two wait for #97 |
| `0x4c7fe8`, `0x4c8019` | a wonder or part, an improvement is done | its own | city phase |
| `0x4c8117` | a wonder is done: **every computer city that was building it** | the builder's | city phase |
| `0x4c81e1` | a person's automatic city | its own | not in the engine |
| `0x4c829b` | before the purchase: the city is empty or lost a defender (`0x20`) | its own | Called by E7 in generated `original-units-1` city turns before `ai_purchase` |
| `0x4c9a7d`, `0x4c9ae7`, `0x4c9d12` in `0x4c998e` (mood) | disorder begins, goes on, ends | its own | city phase |
| `0x4358e1` in `0x4357ec(civ, landmass or -1)` | all cities of a civ (on a landmass): a new policy (`0x5083a7`), an advance (`0x4a15e4`, `0x53b67d`), a battle there (`0x544934`) | **one city's for all** | `StrategyReport::asks`; the others are not asked |
| `0x53d2b0`, `0x53ed57` in `0x53c765` (capture) | a new capital was bought; the captured city | the last one's | `capture` |
| `0x5521ca` in `0x551eb9` (a launch) | all cities of the civ | the last one's | waits for #97 |
| `0x4ec8cf` in `0x4ebbb2` | the city window's automatic production | the window's city | UI |

`0x47e26b` itself has one more caller, `0x4ebec9`: the advisors' two recommendations in the same window. Only there are the second and third argument used.

**Hurry and sell.** Buying is not here: `0x4c821f..0x4c8b58`, already `engine::ai_purchase`. Selling is the part *sales* above and nothing else in this routine.
**Ships.** Item cases 36 to 38, `-0x54`, `-0x3c`, `-0x64`, the envoys' race branch, three callers. **Wonders.** The part, `-0x78`, the wrapper's points 3 and 4.

**Unreachable in the engine today:** the transporter part and every "other map" test (one map); the wrapper's network messages (`0x607652` at least 3); the ship's rules while #97 is
open; preferences, both recommendations and automatic production (no caller for a person's city). These should fail by name when asked.

## Not reached

88 of 1,448 ways (native count; the reasons are static):

* **53 need a second map**: 49 in the transporter part, `47e430`, `47f424`, `47fee0`, `4802d6`.
* **19 are dead code**: an earlier test, or the eligibility just asked, has decided them (list in the JSON, `branches.not_taken`).
* **4 need a state no game has**: `47e93f`, `47e95c` (a tile's unit owner without such a unit), `484287` (an alliance beside a peace), `484924` (a role above 7).
* **12 are possible and were not produced**: `481163` (a stale record past the last city, thing 3), `481e5e` (Offshore Platform after an airlift from a large city), `482372` and `4823b2` (a ship with every
  part), `483bf4` (a wonder half done, other cities on wonders, and a mark that does not fit), `4845f4`, `4846e5`, `484790`, `4847d1` (combinations in the envoys' race branch), `484a2e` (512 military units and no
  candidate), `4855d1` (a sea numbered 63), `48604d` (a person's best unit above 500).

Not covered by any label: 48 of the 918 cases; a second map; a network game; the message window; the record past the last city slot when it is not empty.

## Proposed order (judgement)

| # | Slice | What | Instr. | Difficulty | After | Beside |
| --- | --- | --- | --- | --- | --- | --- |
| 2 | The situation | `Situation` and its directory; parts situation, census, room, early, defence | 1,254 | M | - | 3 |
| 3 | Eligibility | `0x49ed55`, `0x49f381`, `0x49f2ab` | 728 | M | - | 2 |
| 4 | What it changes | ring, sales, airlift; the transporter refuses by name | 862 | M | 2 | 5 to 9 |
| 5 | Improvements, home | the loop and the weights; items 1 to 26, 29 and 33 | 776 | L | 2 | 4, 6 to 9 |
| 6 | Improvements, war and coast | items 27, 28, 30 to 32, 34 to 39; preferences refuse by name | 1,039 | L | 2 | 4, 5, 7 to 9 |
| 7 | Wonders | with the stray byte's rule | 1,450 | L | 2 | 4 to 6, 8, 9 |
| 8 | Envoys | roles 6 and 7 | 696 | M | 2 | 4 to 7, 9 |
| 9 | Units | roles 0 to 5 | 1,312 | L | 2 | 4 to 8 |
| 10 | The whole | choice, the sequence, the wrapper; all contexts of this map and new ones | 873 | M | 3 to 9 | 11 |
| 11 | The state | the last city's totals, best production, city flags at founding, `0x4cad56`, `0x5f6a20` between passes | engine | M | - | 2 to 10 |
| 12 | The call | in `original-units-1` games only, after the owner has seen the numbers | engine | M | 10, 11 | - |

Eleven more slices, nine of them kernels.

After the first slice, slices 2 to 7 touch only their own files and can run at the same time: each reads `Situation` and answers `(points, marked)` or a score.
What makes the plan doubtful: thing 1 makes the call (the last slice) an engine change in the city phase, not only a new kernel; the two eligibility routines are prerequisites that the brief lists as inputs and the
engine only has in part; and with most callers in the city phase, calling the chooser from the pass alone would leave most of the original's choices unasked.

## Running it

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_check.py --check docs/evidence   # about two minutes on four processors
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_check.py --suite fresh           # one set of contexts, nothing compared
```


## Slice 2, the situation kernel

[Implementation](../../crates/engine/src/original_production/situation.rs) covers the initial situation, census, room, early decision and defence parts of the prefix
ending at `0x47fc61`. The ring at `0x47e704..0x47eb86` runs in the native probe, while Rust takes the resulting food surplus and foreign-unit count as inputs.
Unit eligibility answers from `0x49ed55` are supplied in call order. Map landmass, active wonders, local stack role counts and the neighbour result are
callee inputs. The tested Rust calculations are the counters, masks, comparisons, thresholds and an early returned unit type when present. Candidate scoring,
final production selection and all engine wiring remain separate.

Static details checked in the Rust replay: wonder progress uses the signed shield box, while city comparisons use the unsigned shield-output byte at city
offset `+0x53`. Room also requires zero cached settlers, size at least 3, and a policy other than 1. Its second point additionally requires a policy other than
0. A missing defender sets both shortage values to 2. A positive defender count sets the serious shortage only if at least two more are wanted. Civ 0 treats
production value 0 like an improvement in the fallback and takes type 19 or 5 when the earlier emergency-defender branch did not answer.
The defence neighbour helper can write its native scratch global `0x6673f4`. Rust takes its answer without writing global state.

[Numeric report](original-production-situation.json) names the original executable hash, branch coverage, contexts and retained vector hash.
The probe reached 230 of 234 branch ways across the five parts in 1,536 compared contexts, including 99 early returns. The four remaining ways are the
two cross-map exclusions and two defence checks of the local set unconditionally to zero at `0x47f968`. The probe also counted 277 excluded space-race
contexts. The separately named network, several-map and space-race refusals are engine policy. The probe executes the original on synthetic maps with the original's
computed city totals, with some scalar boundary controls. No part of this is exposed in an ordinary turn or client.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_check.py --situation --check docs/evidence
cargo test -p engine --lib native_situation
python3 tools/mutation_check.py crates/engine/src/original_production/situation.rs native_situation \
  docs/evidence/mutations/original-production-situation.json
```

## Slice 3, production eligibility

The [independent kernel](../../crates/engine/src/original_production/eligibility.rs)
answers unit, improvement and wonder eligibility with typed rule rows, the queried
civilization's advances and government, the local player and scenario flags, and an
optional city's building and founding flags. For improvements that a wonder replaces,
active-wonder answers enter at the boundary. The native probe executes all original
callees and measures those answers through `0x444a61`. No RNG or image data writes
occur in these routines.

**Static reading and directed native cases.** The computer's stronger land peer must move
farther than the road multiplier and match the requested role and domain. Its movement
need not exceed the requested type's. Attack and defence must both reach the requested
stats, with one strictly greater. Peer eligibility checks its civilization bit and advance,
while the ordinary unit query also checks obsolescence and map prohibitions. The unit
check distinguishes a destroyed Manhattan Project from an unbuilt one. A wonder itself
is buildable only from its unbuilt sentinel, and its scenario restriction uses the local
player rather than the civilization being queried.

**Native probe.** A city-free improvement query checks only the advance after wonder
dispatch. A city query checks duplicate buildings for items 1 through 35; item 39
(Capitalization) is outside the city building bitset check. Improvement chains that
require an earlier building also check that building's rule-table advance. Hydro, Nuclear,
Solar and ordinary power plants have different replacement rules, and the founding flags
apply separately to naval-unit ports and the relevant buildings.

The [numeric report](original-production-eligibility.json) records 1,510 replay queries
and 199 of 210 branch ways: 80/80 unit, 105/116 improvement and 14/14 wonder. The 11
ways outside the replay are all in the spaceship-item checks and are recorded through 18
separate original-only controls. **Engine policy.** Map 0 is the single supported map.
The kernel names network, several-map and space-race refusals, including direct spaceship
item requests. The synthetic scenario flags test the predicates without admitting a
scenario into gameplay. No production caller is wired.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_eligibility_check.py --check docs/evidence
cargo test -p engine --lib native_eligibility
python3 tools/mutation_check.py crates/engine/src/original_production/eligibility.rs native_eligibility \
  docs/evidence/mutations/original-production-eligibility.json
```
