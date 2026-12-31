# The ten report windows

F1 to F9 and F11 in both clients, after the original's. They only show: no rule, order, recording or checksum depends on them.

## Where things are

- `crates/totui/src/client/ledger.rs`: the window all ten share, its tabs, and letters that are cut to their room.
- `client/reports.rs` the tables, `client/science.rs`, `client/minister.rs`.
- `crates/totui/src/resources/backdrops.rs`: the dark pictures from `Tiles.dll`. A scenario folder with a `Tiles.dll` of its own
  (`china`) has its own. Pictures brighter than light letters allow are darkened; that is ours.
- `client/tests/ten_windows.rs` opens all ten in every installed scenario, all pages, at two widths: no text leaves the window,
  lies on another, on a button or on a picture.

## What is known of the original, and how

| What | Where | How |
|---|---|---|
| The picture of each window: its number and 49 | `0x420eec`, openers in the tool | *native*, `tools/report_windows_check.py windows` |
| F7: seven wonders to an age, the headings of `Game.txt` `@WONDERS`; frame and letters in the owner's colours; a lost one is "Lost" in the barbarians' red | `0x427fb1`, `0x4281c2`, `0x4282b7..0x4282ce`, `0x4283b1`, `0x428496` | *static* |
| F7 says nothing of wonders out of date: the whole routine asks no civ for an advance | `0x427ecb..0x4285b4` | *static* |
| F6: an icon for each kind and age of an advance | `0x43c7f1..0x43c897` | *static*, and the sheet itself |
| F6: "Discoveries Every N Turns" is the cost by the science of all cities, rounded up | `0x42186c..0x4218b9` | *static* |

Nobody has seen the original's windows for this: no original game ran.
