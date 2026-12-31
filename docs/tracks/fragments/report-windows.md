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
| F2: the abilities in their order and the bit of each; the casualties of others where an embassy, Marco Polo or the United Nations tells of them | `0x425349..0x42556b`, `0x425654..0x4256e2` | *static* |
| F3: title, name and people of every civ in contact, the treaty's word, gold with an embassy | `0x427493..0x4276c8` | *static* |
| A leader's title: the own one for the government in the row of `@LEADERS` (or in the file, @74 of the civ's names), else that of `@GOVERNMENTS`. It is given of every civ in contact, embassy or not. When exactly the original prefers the file's to the row's was not traced; ours takes the file's where it is not empty | `0x479f98`, `0x4148aa..0x4149d0` | *static* |
| F4: men and women by turns through the happy, content and unhappy, then the specialists; the age of the faces (Automobile with Electronics, Industrialization, Invention with Philosophy); gold for a city that could celebrate, red in disorder | `0x423f69`, `0x43ab23`, `0x424638..0x4246d7` | *static* |
| F8: the five with the most points, size and happy less unhappy citizens and ten for each wonder; of equals the earlier slot; below nothing is no place | `0x42954b..0x4296db` | *native*, 600 worlds, `tools/report_windows_check.py top-five` |
| F11: all thirteen lines, their ranks, whose the best is and when it is told | `0x429d77`, `0x429b15`, `0x42fc04` | *native*, 400 whole windows, `tools/report_windows_check.py demographics` |
| F9: which lines there are, by objectives and without | `0x42b78e` | *static*; the score itself `0x486a80` is native already (`engine::victory`) |

The Rust kernels of F8 and F11 (`crates/engine/src/demographics.rs`) were spoilt in 32 ways, one at a time; the replays caught each. The list
is `docs/evidence/mutations/demographics.json`, with two more for what follows.
In the probe a city's totals come from the case. That the engine works a city out as the original does is checked elsewhere
(`docs/evidence/README.md`, happiness, finance, pollution), not by these vectors. The original's F8 reads the moods stored with
each city; ours works them out anew.

The question of The Fall of Rome, turn 0: Mediolanum (size 10, a wonder) is fifth and not Ravenna (12, none), by the ten points of
the wonder. `the_first_five_and_the_objectives_of_rome` holds it.

**F11 against OpenCiv2, the same game, West Romans** (2026-12-31). Two figures were ours to mend, and both are now the same as there:

- *Productivity 52 (second), not 49.* The original adds the city's trade `0x653850` (`0x42a012`). That total still has what corruption
  takes: its writers only set it and add the routes, and every other reader subtracts `0x653800` itself (*static*). The replayed
  windows could not show it, for the probe gives that total as a number. Ours took the trade after corruption.
- *Land 1,004,000 to the Byzantines' 1,120,000, not 933,000 to 1,176,000.* The file's owner nibbles count 933 and 1,176. But a civ's
  turn starts with its cities (`0x4725c8` calls `0x4709d1`), and each tile given to a citizen becomes the city's unless a city or a
  unit stands on it (`0x4c23a5`; *static*). So the player never sees the file's count. In our first round the cities are worked at its
  end, which is a matter of rules and stays; F11 counts the land as it is after the person's pass.
  `demographics_of_the_fall_of_rome` holds both.

What the clients do differently: a lost wonder is dim and struck through, for red may be somebody's own colour; bright places of
the pictures are drawn together so that letters read easily. F9's page of all civs is ours, and tells the figures of others only through an embassy.
A civ that is dead or was never met has no column among the casualties; the original asks for the
embassy alone. The original names the size of others' armies at the two lowest levels (`0x4276d2`); ours does not.

Nobody has seen the original's windows for this: no original game ran.
