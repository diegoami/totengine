# What the files store of their cities, and two faults of the mood (correction 1073741824)

**The tool.** `tools/stored_values.py` (example `stored_values`, `engine::stored_values`) reads every scenario of an installation as the clients do and holds seven values of each city against the engine's: food, shields, trade, science, taxes, happy and unhappy people. A file proves nothing by itself: the original writes these when it goes through a city, and an author who has changed something since leaves old ones. In Germanicus the shields of 24 of 33 cities are half of what they are today. So with `--native` the unpatched program works the same cities out, by its own routines and with the citizens where they are.

**The result**, from a private collection and so not a check of the repository: 82,548 of 82,845 values are the original's. Left out are 29 files: six with sixteen grounds, which the unpatched program lacks, and those the probe's loader cannot read. Of the 297 values apart

* 32 agree with the file and most others are of the same two kinds. These are the faults below, mended since;
* about 200 are taxes in the five versions of Total War and 5 in the River War, where the file agrees with the engine: a gap of the probe, it seems, not traced;
* some are trade in cities with routes, in several of which the file agrees with the engine too. Routes go by what the partner city had, so the order of the cities may matter; not traced.

**The two faults** (`happiness::MOOD_AS_ORIGINAL`, every new game; older ones go on as they did):

* Specialists beyond the sixteenth bring in nothing. The record has sixteen places for them, and the counter `0x4c1048` stops there; the screen shows the others as entertainers (`0x4c1002`), and as such they counted here. They do take room from the happy and the unhappy (`0x6537cc`). This is for cities of 17 people and more without work, so for very large ones: Berlin in Battle World War II, 59 people, had 15 happy ones and has 7.
* The barbarians know no advance (`0x49c820`), so none makes their temples, cathedrals and colosseums work: a temple calms nobody there. The money rules had that, the mood did not.

**Evidence, native.** `tools/crowded_city_check.py`, `crowded-city-vectors.txt`: money and mood of 800 authored cities by the original's own routines, 372 with more than sixteen specialists, 161 of the barbarians. All are equal in the engine; without the correction 394 are not, all of them of these two kinds. Mutations: `crowded-city.json` 2, `crowded-city-mood.json` 2.

## Texts for the shared registries

**docs/evidence/README.md**

> [`crowded-city.json`](crowded-city.json) (`tools/crowded_city_check.py`): money and mood of 800 crowded and barbarian cities. [Fragment](../tracks/fragments/stored-values.md).

**docs/evidence/mutations/README.md**

> `crowded-city.json` (`crates/engine/src/citizens.rs`, test filter `native_crowded_city`): 2; `crowded-city-mood.json` (`crates/engine/src/happiness.rs`, the same): 2. All noticed.

**CHANGELOG.md**, Fixed

> In new games specialists beyond a city's sixteenth bring in nothing, and temples, cathedrals and colosseums do not calm the cities of the barbarians by advances, as in the original.

**CHANGELOG.md**, Added

> `tools/stored_values.py` holds what scenario files store of their cities against the engine and against the original.

**AGENTS.md**, bits of `corrections`: 1073741824 is `happiness::MOOD_AS_ORIGINAL`.
