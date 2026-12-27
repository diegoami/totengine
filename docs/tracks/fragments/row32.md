# Row 32: bots by civ and scenario

Row 32 of `docs/codex-goal.md`, branch `claude/row32-bots-by-civ`. Labels: *static* = read in the disassembly of the unpatched `civ2.bak`; *file* = read in the installed files; *engine run* = our Rust; *engine policy* = our choice. No original game was run here.

## Part 1: each civ's own version

**What the files are** (*file*). `FallRome/SCN` (and its twin in `Scenario/FallRome`) holds seven files, one for each civ. They are the same world: 146 cities, 710 or 711 units (one more Byzantine unit in five of them). They differ in who the person is, the protagonist, the four thresholds, and the ids of the units.

| File | Protagonist | Decisive victory | Marginal victory | Marginal defeat | Decisive defeat |
| --- | --- | ---: | ---: | ---: | ---: |
| WRE (the same bytes as `ROMFALL.scn`) | West Romans | 42 | 37 | 31 | 26 |
| SAX | Anglo-Saxons | 19 | 12 | 9 | 6 |
| FRA | Francs | 21 | 16 | 11 | 9 |
| VAN | Vandals | 21 | 14 | 11 | 8 |
| VIS | Visigoths | 18 | 13 | 9 | 7 |
| ERE | Byzantines | 55 | 46 | 35 | 26 |
| HUN | Huns | 66 | 49 | 36 | 23 |

- Their author's `FallRome.bat` copies the chosen file up over `ROMFALL.scn`, and `Rules\Rules_<civ>.txt` over `Rules.txt`. The seven Rules differ from each other in one line, `PlayableTribes`, which only ToTPP reads (and one comment). So the `Rules.txt` that lies there plays the same game for each.
- `Hannibal/Part1/Hannibal.scn` has the same bytes as `Hannibal.scn`. The five parts are event files that a person puts in place on the way; "base" and "advanced" differ in Rules and events. `Hannibal.txt`, `Rules.txt` and `events.txt` that lie there now are those of part 1, base. The other choices still need the author's batch files.

**What the original does** (*static*). It keeps two folders: the family's, `0x606a30` (`Original` for these files), and the scenario's, `0x5f5cf8`. The loader takes the second from the path of the opened file, cut at its last backslash (`0x4611de..0x46120a`). Then:

| What | Where | If it is not beside the file |
| --- | --- | --- |
| `RULES.TXT` | `0x418b3c..0x418ba6` | that of `Original` |
| `EVENTS.TXT` | `0x46390b..0x463966` | no events |
| `GAME.TXT` | `0x46120f..0x461296` | the ordinary one |
| pictures (terrain read, others by the same two folders) | `0x43ac74..0x43acf7` | those of `Original` |

Nothing goes one folder up. Opened from `SCN`, such a file plays by the ordinary Rules, without events.

**What the clients did before.** They were not refused, as the row's text says: they opened, with the installation root's `Rules.txt`, the ordinary pictures and no events, and said nothing. Only `examples/watch_scenario` refused.

**What they do now** (*engine policy*). A file whose folder has no `Rules.txt`, below a folder that has one, takes from there what is missing beside it: Rules, events, pictures, texts and city names. The preflight's first line says so and names the folder. The installation's root never lends this way.
Watching begins with the civ the file is for, and the verdict is that civ's.

**Older checkpoints.** One saved from such a file when it still played by the ordinary Rules is bound to those inputs. Loading tries the new inputs, then the old ones, so it goes on as it was (tested).

| Seed 7, `original-units-1` in every seat (*engine run*) | At turn 111, ToTPP's count | Verdict |
| --- | ---: | --- |
| West Romans | 16 of 94 | decisive defeat |
| Anglo-Saxons | 3 of 88 | decisive defeat |
| Francs | 3 of 93 | decisive defeat |
| Vandals | 9 of 91 | marginal defeat |
| Visigoths | 4 of 91 | decisive defeat |
| Byzantines | 25 of 95 | decisive defeat |
| Huns | 23 of 91 | decisive defeat |

The Hun, Vandal and Visigoth files play the same game step for step with the same seed.

**Changed expectation.** `installed_art_shows_no_background_colour` knows the purple paint of `FallRome`'s own sheets, 1,053 pixels. The files in `SCN` are now shown with those sheets, so the same number holds for them.

**To try by hand.** **Open scenario**, `FallRome/SCN/ROMFALL_HUN.scn`: the first line names `FallRome`, the Huns are chosen. **Watch**, then 4 for the fastest speed, to turn 111: the result is the Huns'.

