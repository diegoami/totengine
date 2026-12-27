# The leaders' groups of advances are the file's

Branch `claude/lab-fall-of-rome`. A scenario's file from version 0x32 on holds what each of the 21 leaders may do with the eight groups of advances, 168 bytes behind the civs (@29728, a leader's eight together). The original's loader reads them straight into the table that `@LEADERS2` has filled (`0x45f285`), and keeps them over the second reading of the rules (`0x46148e..0x461514`); ToTEngine went by the rules alone. The OpenCiv2 lab pointed to it; read and run here (`tools/filed_groups_check.py`, `filed-groups.json`, 50 contexts). It is the original's own behaviour and does not hang on the ToTPP choice.

A new game takes them over by the correction 65536, asked for where file and rules differ in a group that has an advance; an older save goes on by its rules. A file converted from an older edition has none.

| Scenario | Places that differ |
| --- | ---: |
| American Civil War | 20 |
| Warring States | 15 |
| Warlords of China | 14 |
| Red October | 9 |
| Kyokujitsu, both files | 6 each |
| Necrociv | 5 |

## Texts for the shared registries

**docs/evidence/README.md**

> [`filed-groups.json`](filed-groups.json) (`tools/filed_groups_check.py`): the original's loader puts the groups of advances of a scenario's file over those of `@LEADERS2`. [Fragment](../tracks/fragments/filed-groups.md).

**docs/evidence/mutations/README.md**

> `filed-groups.json` (`crates/engine/src/research.rs`, test filter `files_own_groups`): 3, all noticed.

**CHANGELOG.md**, Fixed

> New games of six scenarios, the American Civil War among them, forbid and allow advances to each side as the scenario's file says, and not only as its Rules file does.

**Makefile**, `py_compile`: `tools/filed_groups_check.py`. **AGENTS.md**, bits of `corrections`: 65536 is `research::FILED_GROUPS`.
