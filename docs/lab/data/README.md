# Result lines of the scripted West Rome

What the lab player of the Fall of Rome came to, a line a game, from the lines its games printed. Names and numbers only: no checkpoint, no file of a scenario. The report is [fall-of-rome-pilot.md](../fall-of-rome-pilot.md).

`west-rome.tsv`, 842 games of the scripted player as West Rome:

| Set | Games | What |
| --- | ---: | --- |
| `table` | 112 | the closing table: both policies as opponents, five styles, seeds from 101 on |
| `search` | 96 | the search for a win against `original-units-1`, seeds 125 to 220: none |
| `first-table` | 104 | an earlier table, before the last tuning |
| `tuning …` | 530 | the rounds of tuning; the name says which setting was tried |

`points` of `of` are the objectives as ToTPP counts them, a major one for three. `board` is the checksum of the world at the end. Twelve games of the tuning ended without a result line and are not here. The tuning's games were played by many builds of the player, so only games of one set are to be compared.

`west-rome-computer.jsonl`: 24 games with a computer in West Rome's seat too, by `examples/arena`, for comparison.

# Games that judged Hannibal's character

`characters/hannibal-7101-*.jsonl` and `hannibal-7901-*.jsonl`: a line a game of `examples/arena`, the judged seeds 7101 to 7160 and the final ones 7901 to 7924, with the character and with `original-units-1` in Carthage's seat. `owners` are those of Placentia, Hadria, Croton, Lilybaeum and Rome at the end, `event` says whether an event of the scenario ended the game. The report is section 9 of [characters-plan.md](../characters-plan.md).

# Games that judged `builtin-2`

`builtin-2/`: a line a game of `examples/arena`, as it came out, with `game` put in front: the scenario and, after `.s`, the seat that is judged. The report is [builtin-2.md](../builtin-2.md); `python3 tools/bot_judge.py WITHOUT WITH` makes its tables from two of the files.

| Files | Seeds | What |
| --- | --- | --- |
| `p1-without`, `p1-with` | 1001 to 1012 | `builtin-1` in every seat; one seat with the guards |
| `p2-without`, `p2-with` | 1013 to 1024 | one seat with the guards; with guards and armies |
| `p3-without`, `p3-with` | 1025 to 1036 | one seat with guards and armies; with gold too |
| `w-without`, `w-with` | 1037 to 1048 | one seat of `builtin-1`, and of the whole `builtin-2`, among `original-units-1` |
| `w-all` | 1037 to 1048 | `builtin-2` in every seat |
| `s-without`, `s-with` | 1049 to 1060 | one seat of `builtin-2` among `builtin-1`, without and with the correction against stepping to and fro |
| `m-without`, `m-with` | 1061 to 1072 | as `w-without` and `w-with`, on the build merged with `main` |
| `t-without`, `t-with` | 1073 to 1084 | the same in the four scenarios with ToTPP rows, played by those rows |
| `u-without`, `u-with` | 1085 to 1096 | the same in the two with rows about buying as well |
| `siege-parts-all`, `-nostack`, `-notype`, `-nostorm` | 1113 to 1124 | section 6: one seat of `builtin-2` among `original-units-1`, with all three pieces and with one left out |
| `siege-without`, `siege-with` | 1101 to 1112 | the same without and with the pieces |
| `siege-b1-without`, `siege-b1-with` | 1125 to 1136 | the same among `builtin-1` |
| `siege-mended` | 1101 to 1112 | the seats of Hannibal and Alexander again, after the slip at the edge of the map was mended |
| `siege-all-without`, `siege-all-with` | 1101 to 1104 | `builtin-2` in every seat; lines of `examples/bot_audit` |
| `ships-without`, `ships-with` | 1137 to 1148 | section 7: one seat by the sea among `original-units-1`, `builtin-2` without and with ships |
| `keep-without`, `keep-with` | 1165 to 1188 | section 8: Carthage of `builtin-2`, without and with the unit kept back; `game` says among whom |
| `keep-ships-without`, `keep-ships-with` | 1165 to 1188 | the same with ships |
| `ships2-without`, `ships2-with` | 1189 to 1236 | section 9: the seats by the sea once more, 48 seeds, `builtin-2` without and with ships |

`seconds` were taken on a machine that did other work as well. The lines of the parts say `builtin-2` for whatever parts were switched on; the switch is gone.
