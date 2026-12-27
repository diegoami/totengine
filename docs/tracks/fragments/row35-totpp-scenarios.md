# Row 35, second half: scenarios made for Test of Time

The files are the Scenario League wiki's; none is in the repository. Names and numbers only.

## Two framings the reader did not know

`tot_kit::sav`, branch `claude/lab-fall-of-rome`.

* **Version 0x31** is 0x32 without the 168 bytes before the transporters' count. The original opens it (row 9's session, `0x45f0f8`); we refused it.
* **Version 0x33 of ToTPP's older releases** has the extra byte a tile on all maps but the last, so a file with one map has none. The reader took it for granted on every map. Both forms are tried, and the units and cities say which one holds.
* **A living city may have no name** (the first byte cleared; Lost Legions, two of Korea). It is accepted where it stands on a tile marked as a city's.

*Native*, by row 9's harness for the original's loader `0x461033`, on 45 downloaded files of versions 0x31 and 0x32: every one is read to its last byte, and every unit's place, kind and owner, every city's first 54 bytes and every tile of the first map stand in the original's memory as this reader has them. The files are not installed, so this is no check others can repeat; version 0x33 is ToTPP's, which the original refuses, and rests on the framing: all 6 such files have every living city on a city's tile.

Mutations: `save-frames.json`, `crates/tot-kit/src/sav.rs`, test filter `sav::`, 16 of 16.

## Registry texts

### `docs/evidence/mutations/README.md`

| `save-frames.json` | `crates/tot-kit/src/sav.rs` | `sav::` (`-p tot-kit --lib`) | 16 |
| `staged-talks.json` | `crates/engine/src/native_ai/parley.rs` | `native_staged_talks` | 18 |
| `staged-loop.json` | `crates/engine/src/native_ai.rs` | `the_loop_visits` | 5 |

### `CHANGELOG.md` (Unreleased)

- Scenarios of Test of Time's first version (0x31) and of ToTPP's older releases (0x33) open, and so do files with a city that has no name.
- The original's AI plays scenarios with the option for civilizations whose friends and foes are given (0x8000): Cradle of Blood, Ancient Steel and others. It treats an ally in talks as the original does.

## Option 0x8000: Cradle of Blood and five others for the original's AI

The option is made for one design: the civs 1, 3, 6 and 7 have their friends and foes given. The policies that run the ported AI refuse it no longer. What it does, each part in shared code and only in a scenario that has the bit:

| Part | Where | Evidence |
| --- | --- | --- |
| Civ 6 means war with 3, with its ally 7, and with nobody else; civ 3 with 1 and 6 | `0x448977` | here |
| No tribute between 3 and 6, nor by 6 of an allied 7; a talk asked for between 1 and 3 or 3 and 6 is not remembered | `0x450972`, `0x450fa3` | here; the allied case is in no vector |
| 1 and 3 have no dealings up to turn 4; 6 and 7 look for no third from turn 2 | `0x527664`, `0x527ecb` | before, `civ-talks` |
| Civ 3's units in the strategy pass; civ 1's rest before turn 6 | `0x50853b`, `0x50fc6d` | before, `strategy-missions`, `unit-ai-prologue-f` |
| Turn 1 of the civ the scenario is about: aircraft first | `0x51b42e` | the kernel `units_loop` before, wired here |
| and they fly to (45, 53) if a unit stands there | `0x50e9f1` | the kernel before; **the civ was handed to it as -1**, now the scenario's. No vector shows it |
| Wonder 23 stays allowed where wonders are not | `0x49f2e9` | before |

*Native*, `tools/staged_talks_check.py`, evidence `staged-talks.json`, `staged-talks-vectors.txt`: 1,000 whole talks `0x450421`, of which 222 end otherwise without the option, and 304 times the weighing `0x44729b` for itself, half of them of allies. All replayed.

**Found by it:** the weighing left out five places for allies, in every game: an ally's missiles are not feared, its civ is 25 points calmer and never above 74, asks firmly only when it means war, and does not break its treaties. They are ported now. So games of `original-units-1` with an ally of the person can go differently.

Played with seed 1 for 110 seconds, four at a time: Ancient Steel to turn 125, Cradle of Blood to 99 and 86, Dictator II to 63, Dictator V to 31, Fortress Europe to 29, SubWar to 279, nothing unported met.

**`builtin-1` in Cradle of Blood is slow, not endless.** The file has no limit of turns. Alone on a core a round takes 1.8 seconds, 1,400 orders of 1.3 ms. Of 40 samples 22 were in `WorldState::observe`, which computes every city's output again before each order. Left as it is.

Mutations: `staged-talks.json`, `crates/engine/src/native_ai/parley.rs`, `native_staged_talks`, 18 of 18; `staged-loop.json`, `crates/engine/src/native_ai.rs`, `the_loop_visits`, 5 of 5.
