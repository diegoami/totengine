# Pictures of the scenarios people watch (#885, #886), late first cities (#884), maps that are not played

Branch `claude/row9-original-ai-clients`. No format or version change. Labels as in the [row 9 fragment](row9.md). No original game was run.

## Sheets of sixteen terrains (#886): Hannibal and Warring States

The layout is **ToTPP's own**, not the original's, whose sheets have eleven terrains. *Static:* read in the installation's `TOTPP.dll` (`0x10016037` reads the section, `0x10016278` cuts, `0x1001637d` and `0x100163b5` place the rest), and it fits every grid line of both sheets.

* `Terrain1`: sixteen rows of ground; roads and railroads follow them (y = 529 and 562 instead of 364 and 397). The right-hand column is as ever.
* `Terrain2`: the Rules' `@OVERLAYS` name the terrains with a picture over the ground: how many (1, 3 or 16), how high (32, 48 or 64), at which y. A terrain is named by its number, its abbreviation or its name. The Appenines have sixteen, 48 high. River mouths follow the picture furthest down the sheet, the coastline 98 pixels after them.
* A tall picture stands on the tile's lower edge.
* Units past number 79 are on further rows of the units sheet (Warring States has 189).
* A picture that a sheet does not have no longer stops the browser: the host answers 204, the page leaves the place empty and paints the rest.

**In every game, the original's sheets too:** woods, hills and mountains now show the picture that joins them to their diagonal neighbours of the same terrain, sixteen of them (*static:* `0x46549f..0x4655c8`, weights `0x5d15e8`). Before, one of the first eight stood there by the tile's place. The three pictures of the ground follow the original's table `0x5d4898`. **Engine policy:** a neighbour the player does not know does not join; the original looks at the true map. Not drawn: the original's soft edges between grounds (`0x4656bd..0x46579b`).

## Wonders (#885)

*Static* (`0x43c750..0x43c7ee`): the 28 wonders stand seven to a row from y = 106, the improvements eight to a row. Wonders 47 to 67 showed a neighbour or nothing.

`client-atlas-v7.json` replaces v6 in `installed_atlas_matches_retained_numeric_manifest`. Compared with v6: 21 wonders differ, the 24 pictures of woods, hills and mountains are the same under new names (`overlay-3-0` for `forest-0`), 24 are new, nothing else changed.

## A late first city (#884)

**Native** (`tools/late_first_city_check.py`, 800 foundings through the block `0x432ed5..0x43318d`): the issue names the irrigation; the block does four things for a computer civ with its first city.

| | When | Not where |
| --- | --- | --- |
| It sees the 20 tiles around | always | |
| The eight neighbours that can be irrigated are | from turn 40 on | a person sees the tile |
| Size 2 to 10, (turn - 20) / 20; Temple, Marketplace, Library | after turn 40 | a person sees the city's tile |
| A unit of the kind the city was to build | after turn 40 | that is what the tribe begins with (`@INITIAL_SETTINGS`) |

Correction bit 4 (`founding::LATE_FIRST_CITY`): games against `original-units-1` at once, others in new games that ask. It matters under all Rules, so **every new game the clients start now has a line `corrections 4`** (5 with the Assassin, 6 with other road steps, 8 more where the unit table has a remark, see [row9-watched.md](row9-watched.md)). Replay `native_late_first_city_vectors`, 800 of 800. Mutations: `mutations/late-first-city.json`, 13 of 13 killed.

## Maps that are not played

The preflight says what is missing: Midgard "Without any city here: the Goblins, the Stygians, the Merfolk and the Buteos"; Warring States "No city of any civilization stands on the map that is played". There the cities are drawn as **terrain** on the first map ("City", "Big Town", "Town"); the 120 real ones stand on the second.

## Texts for the registries

* `CHANGELOG.md`: "Hannibal and Warring States are drawn from their own sheets (ToTPP's layout of sixteen terrains), mountains and coasts included. Woods, hills and mountains join up as in the original, in every game. Wonders have their own pictures. A computer civ's late first city gets the original's help, in new games."
* `docs/evidence/README.md`: "Late first cities (`late-first-city.json`, `tools/late_first_city_check.py`): 800 foundings, replayed by `native_late_first_city_vectors`; 13 mutations." The atlas manifest is `client-atlas-v7.json`.
* `docs/evidence/mutations/README.md`: `late-first-city.json`, `crates/engine/src/founding.rs`, test `late_first_city`.
* #884, #885 and #886 can be closed with the merge.
