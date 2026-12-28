# What the files store of their cities, and three faults it showed (corrections 1073741824, 33554432)

**The tool.** `tools/stored_values.py` (example `stored_values`, `engine::stored_values`) reads every scenario of an installation as the clients do and holds seven values of each city against the engine's: food, shields, trade, science, taxes, happy and unhappy people. A file proves nothing by itself: the original writes these when it goes through a city, and an author who has changed something since leaves old ones. In Germanicus the shields of 24 of 33 cities are half of what they are today. So with `--native` the unpatched program works the same cities out, by its own routines and with the citizens where they are.

**The result**, from a private collection and so not a check of the repository: 100,829 of 100,842 values are the original's, after what is mended below. Of the 13 others

* ten are in three cities of Dictator V and one or two of Dictator VI. There unit type 2 is no land unit, and with that type the original looks for the roads between two cities (`0x5f4700 + 80`), on which trade and waste depend. Ours asks for a land unit always. Not mended: it takes a correction of its own, for two scenarios;
* three are one unhappy or happy person each, in Louisville (American Civil War), Philadelphia (American War of Independence) and Cairo (El Aurens). Not traced.

Left out are files the probe cannot load: Kyokujitsu, Fortress Europe but for its first cities, Napoleon, Necrociv, Vietnam, and three of Test of Time 1.0.

**The probe, mended on the way.** It went by the comments of `@CIVILIZE` for the end of a wonder, where authors write other things; now by the original's fixed identifiers. That was the 200 taxes of Total War and 5 of the River War, in which ours was right. A partner's trade is the file's for every city, as on a game's first turn. With more than eleven grounds the program runs with ToTPP's own patch "Terrain types" out of the installed `TOTPP.dll` (`tools/totpp_library.py`, `more_grounds`): all 714 values of Hannibal's 102 cities are equal.

**Twelve to fifteen grounds.** ToTPP takes any number from 11 to 16 for each map, by `NumberOfTerrainTypes` in `@COSMIC2`; the resources stand as many rows after their grounds. The engine knew 11 and 16. The Spanish Civil War has 15, the Korean War Redux 14, Vietnam 14 on its third map. There the resources were read from wrong rows, the clients drew no picture for grounds after the eleventh and cut roads and railroads from the wrong rows of the sheet. Now `Rules::grounds_in` (tot-kit) is the one place that says how many there are, for the engine, the names and the pictures. The Spanish Civil War agrees with the original and ToTPP's patch in 1,288 of 1,288 values, the Korean War Redux in 665 of 665. It is part of the correction 33554432, for these counts only together with 1073741824, so that Vietnam's saved games on all maps go on as they began.

**The two faults** (`happiness::MOOD_AS_ORIGINAL`, every new game; older ones go on as they did):

* Specialists beyond the sixteenth bring in nothing. The record has sixteen places for them, and the counter `0x4c1048` stops there; the screen shows the others as entertainers (`0x4c1002`), and as such they counted here. They do take room from the happy and the unhappy (`0x6537cc`). This is for cities of 17 people and more without work, so for very large ones: Berlin in Battle World War II, 59 people, had 15 happy ones and has 7.
* The barbarians know no advance (`0x49c820`), so none makes their temples, cathedrals and colosseums work: a temple calms nobody there. The money rules had that, the mood did not.

**Evidence, native.** `tools/crowded_city_check.py`, `crowded-city-vectors.txt`: money and mood of 800 authored cities by the original's own routines, 372 with more than sixteen specialists, 161 of the barbarians. All are equal in the engine; without the correction 394 are not, all of them of these two kinds. Mutations: `crowded-city.json` 2, `crowded-city-mood.json` 2, `grounds.json` 3, `grounds-rows.json` 2.

## Texts for the shared registries

**docs/evidence/README.md**

> [`crowded-city.json`](crowded-city.json) (`tools/crowded_city_check.py`): money and mood of 800 crowded and barbarian cities. [Fragment](../tracks/fragments/stored-values.md).

**docs/evidence/mutations/README.md**

> `crowded-city.json` (`crates/engine/src/citizens.rs`, test filter `native_crowded_city`): 2; `crowded-city-mood.json` (`crates/engine/src/happiness.rs`, the same): 2; `grounds.json` (`crates/tot-kit/src/rules.rs`, `-p tot-kit --lib`, filter `grounds`): 3; `grounds-rows.json` (`crates/engine/src/several_maps.rs`, filter `fifteen_grounds`): 2. All noticed.

**CHANGELOG.md**, Fixed

> In new games specialists beyond a city's sixteenth bring in nothing, and temples, cathedrals and colosseums do not calm the cities of the barbarians by advances, as in the original.

> The Spanish Civil War and the Korean War Redux have all their kinds of ground: towns, river beds and trenches are drawn, roads are roads, and in new games special resources bring in what the scenario says.

**CHANGELOG.md**, Added

> `tools/stored_values.py` holds what scenario files store of their cities against the engine and against the original.

**AGENTS.md**, bits of `corrections`: 1073741824 is `happiness::MOOD_AS_ORIGINAL`.
