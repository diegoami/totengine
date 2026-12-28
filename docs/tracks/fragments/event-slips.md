# Event files are read as the original reads them (correction 134217728)

**What was wrong.** Authors make slips in their `Events.txt`, and the original goes on where our reader did not. New games ask for `events::EVENTS_AS_ORIGINAL`; it takes the place of `EVENTS_APART` (32). Older games keep the reading they began with.

**What the original does** (*native*, `tools/event_slips_check.py`, evidence `event-slips.json`: 1,500 files written by the tool, of which it refuses 161; the other 1,339 are read alike by `tot_kit::parse_events_as_original`, test `native_slips_of_event_files`). It goes line by line and knows only whether it stands behind `@IF`, `@THEN` or `@ENDIF`.

* `@IF` begins an event wherever it stands: twice in a row, without the `@ENDIF` or the `@THEN` before it. We let such an event swallow those behind it, and said of a doubled `@IF` that it "never happens, in the original neither". That was wrong.
* An event without `@THEN` does nothing; an `@THEN` behind an `@ENDIF` goes on with the event before.
* `locations` takes ten lines at most, whatever they hold. We went on to the next `endlocations`, over whole events. Each place keeps the number of its line, and as many count as there were: a blank line or a remark among them shifts them.
* **A place with a remark behind it** (`132,160 ;Malta area`) is a place. We dropped it. `33.123` is 33 and 0.
* CREATEUNIT takes its parameters until it has all; what stands behind is passed over. Of two in one event the last holds.
* The halves of an `@AND` are joined at the line behind `@ENDIF`. Where none follows, the event never happens.

**On the real files** (private, so not a check of the repository): 150 event files that stand beside a scenario of the installations and the Scenario League were read by the original's own parser, with the scenario's names of units and civs. Triggers, their order and all places are the same as ours in 112; 34 more are the same with known names put in for those that only ToTPP knows, such as a unit past the 80th. Four are left, two of Kyokujitsu's in each of its two folders, which are refused for the names put in.

| Scenario | Events before | now |
| --- | ---: | ---: |
| Warlords of China | 189 | 264 |
| Red October | 239 | 276 |
| Korean War Redux | 604 | 629 |
| Germanicus | 146 | 161 |
| Time Threat 2 | 139 | 149 |
| Dictator V | 220 | 226 |
| Necrociv | 174 | 178 |
| SubWar | 257 | 259 |

One more each in the American Civil War, Burma, Dictator VI, El Aurens, Spain, the Microprose Crusades and three sides of the Eurasian Wars; three more in two parts of Dictator VII. In others the count is the same and places or actions change: most of all Spain (458 events) and Fortress Europe (164), for the remarks behind their places; also Ancient Empires 1200 BC (5) and Constantine (2). Hannibal and the Fall of Rome are the same.

**Not done:** the original refuses a whole file for some slips, such as an `@`-word among an action's parameters; we read on. An `@THEN` behind the `@ENDIF` of an `@AND`.

**Dictator VII** is delivered with the ordinary game's Rules in place; a game has `rules1.txt` now, as its author's menu has it (`sets.rs`).

## Texts for the shared registries

**docs/evidence/README.md**

> [`event-slips.json`](event-slips.json) (`tools/event_slips_check.py`): how the original's parser reads event files with their authors' slips. [Fragment](../tracks/fragments/event-slips.md).

**docs/evidence/mutations/README.md**

> `event-slips.json` (`crates/tot-kit/src/events.rs`, test filter `native_slips`, `-p tot-kit --lib`): 11. All noticed.

**CHANGELOG.md**, Fixed

> New games read a scenario's events as the original does, whatever slips its author has made: Warlords of China has 75 events more, Red October 37, the Korean War 25, and in Fortress Europe and the Spanish Civil War the units arrive where a remark stands behind the place.

**AGENTS.md**, bits of `corrections`: 134217728 is `events::EVENTS_AS_ORIGINAL`.
