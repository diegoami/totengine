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

### `CHANGELOG.md` (Unreleased)

- Scenarios of Test of Time's first version (0x31) and of ToTPP's older releases (0x33) open, and so do files with a city that has no name.
