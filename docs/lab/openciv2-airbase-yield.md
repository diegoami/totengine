# An airbase's square in OpenCiv2's lab

For whoever keeps the lab `openciv2_lab` (read at `4fa35f7`). Found while comparing the Roman Civil Wars, 2026-12-28.

**In short.** The lab is faithful to Multiplayer Gold Edition. Test of Time does it otherwise, so only its scenarios need the other way.

An airbase is stored as `0x42`: the city's bit `0x02` and the fortress's `0x40`. What a square yields asks for the city's bit, because a city's square counts as irrigated and as having a road.

| | The question | A square with an airbase yields |
| --- | --- | --- |
| MGE, `0x4e868f` | `test 6`, `test 0x12`: the city's bit alone is enough | what a **city's** square yields: irrigation and a road's trade for nothing |
| Test of Time, `0x4c22a7` | `and 0xc2`, `cmp 2`: a city and no airbase | what the square yields **without** the airbase |

**Evidence, native.** `tools/airbase_yield_check.py` runs both programs' own routines on the same 30 squares ([airbase-yield.json](../evidence/airbase-yield.json)). They agree on all 18 without an airbase and differ on all 12 with one. An irrigated square has no more food to gain, so there it is the road's trade alone. By the same bit MGE gives an airbase's square the shields of a city's when its owner knows the Railroad (read, not run).

**What it did.** In the Roman Civil Wars nearly every land square holds an airbase. On the scenario's file the original's own routines (`0x4c521c` and its parts) give the 13 Parthian cities exactly the taxes that ToTEngine gives, 107 on the first turn; the lab gave 152.

| Scenario | File | Land squares with an airbase | Land squares |
| --- | --- | ---: | ---: |
| American_Civil_War | American Civil War.scn | 20481 | 20719 |
| Roman_Civil_Wars | RomCivWars.SCN | 6079 | 6238 |
| Frederick_the_Great | Frederick.scn | 1580 | 1659 |
| ToT_Constantine | Const.scn | 29 | 4308 |

27 more scenario files of our collection have some, 201 at most. The recorded lab games of the Roman Civil Wars (`totengine-lab`, `results/09-two-applications`) carry the difference; those of Constantine could in small part.

**The patch**, one line, under the lab's own switch for Test of Time. MGE's games stay as they are.

```diff
--- src/auto/city.cpp
+++ src/auto/city.cpp
@@ -2617,6 +2617,7 @@
       yield_value = yield_value << 1;
     }
     tile_improv = tile_improvements(x,y);
+    if (tot.active && (tile_improv & 0xc2) != TILE_CITY) tile_improv &= ~TILE_CITY;  /* ToT: an airbase is no city */
     improv_bits = (byte)tile_improv;
     if (terrain == TERRAIN_OCEAN) {
       if ((yield_type == 0) && (result = city_has_improvement(city,IMP_HARBOR), result != 0)) {
```

Built and played on a copy here; nothing was sent to the lab. Mean of 24 games, seeds 1 to 24, objectives and cities at the end:

| | Lab as recorded | Lab with the patch | ToTEngine without [the barbarians' taxes](../tracks/fragments/barbarian-taxes.md) |
| --- | ---: | ---: | ---: |
| Parthians | 11.3, 32.5 | 10.9, 30.8 | 10.6, 28.5 |
| Gauls | 6.3, 33.8 | 5.3, 28.6 | 6.2, 31.9 |
| Egyptians | 10.5, 17.0 | 10.9, 18.1 | 10.1, 16.5 |
| Senate | 14.6, 51.2 | 14.7, 50.2 | 14.7, 55.8 |
| Spanish Legions | 2.8, 10.5 | 3.5, 13.9 | 3.0, 11.4 |
| Syrian Legions | 1.0, 1.9 | 1.0, 1.8 | 1.7, 2.7 |
| Barbarians | 6.4, 14.2 | 6.5, 16.3 | 6.6, 11.3 |

**Worth a look there too:** other places that take the bit `0x02` for a city. Test of Time's own ones are listed in our evidence by the test `& 0xC2 == 0x02`.
