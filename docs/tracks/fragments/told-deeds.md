# What a person is told of the computer's deeds

Branch `claude/lab-fall-of-rome`. Asked for after a game in which Tyre changed hands, its garrison alive, and nothing said that an envoy had bought it (`docs/play/alexander/diary.md`, branch `claude/play-to-win`).

`engine::human::Dispatch` has 16 new kinds (`human/dispatch.rs`, `human/dispatch/tidings.rs`): they follow from the world before a computer civ's order, or its turn's start, and after it, so no rule and no save changes. The words are in one place now, `crates/totui/src/tidings.rs`, for both clients and for the seat (`examples/seat.rs`), whose `section` is the original's key. With an installation the clients show its own text; the seat, and a client without one, show ours.

**Evidence.** *Static:* `tools/told_check.py`, `told.json`: where the original opens each box; the conditions below were read there. *Native*, from the probes of the missions made before (no network, a computer's envoy, a person's city): see the last column.

| Deed | The original tells | Before | Now | Native |
| --- | --- | --- | --- | --- |
| **City incited to revolt** | `CIVILWAR`, always where the buyer or the victim is a person; then the loss | the loss alone | `CIVILWAR`, then the loss | 46 of 46 |
| Embassy opened | `ENEMYEMBASSY` | nothing | told | 41 of 41 |
| City investigated | `ENEMYINVESTIGATE` | nothing | told | 5 of 5 |
| Advance stolen | **nothing** at one machine: `STEAL` opens for the thief, and over a network | told, ours | the same | 0 of 88 |
| Sabotage in a city | **nothing**, likewise (`SABOTAGEONE`, `SABOTAGETWO`) | told, ours | the same | 0 of 10 |
| Water poisoned | **nothing**, likewise (`WATERSUPPLY`) | told, ours | the same | 0 of 25 |
| Envoy caught | nothing; `FOILEDAGAIN` stands in the network's receiver alone | told, ours | the same | - |
| Device planted | `PLANTEDNUKE` | told, ours | the same | not run by a computer |
| Unit bribed | `DESERTED` | `DESERTED` | the same | - |
| Unit sabotaged in the open | `BLEWITUP` | - | - : a computer's envoy only buys | - |
| War without declaration, cease-fire broken | `SNEAK`, `BREAKCEASE` | told | the same | - |
| Attack | `MULTIPLELOSE` with a number, only when more than one unit fell; else the picture | attacker, place, units lost | the same | - |
| Missile | `MISSILEATTACK` near a city | told as an attack | the same | - |
| Nuclear missile stopped | `SDI` | "attacked and lost" | `SDI` | - |
| Ships caught in port, coastal guns, fighters rising | `PEARLHARBOR`, `BATTERY`, `SCRAMBLE` | nothing | nothing: they explain a battle's odds, see below | - |
| City taken | `CITYCAPTURE` | told | the same | - |
| Wonder lost with it | `LOSTWONDER` | nothing | told | - |
| Advance taken with it | `TOOKCIV` | nothing | told | - |
| Own Partisans rise | `PARTISANS` | nothing | told | - |
| Own envoy sent home | `UPYOURS` | nothing | told | - |
| Works pillaged | **nothing**, no box | nothing | told, ours | - |
| Trade route ended | **nothing**, no box | nothing | told, ours, with the city it went to | - |
| Tribute | a talk's own boxes; no box for a promise broken, for none is kept | the talk | the same | - |
| Wonder of another civ begun, changed, given up, built | `STARTWONDER`, `SWITCHWONDER`, `ABANDONWONDER`, `BUILT2`: to everybody; begun and given up once each | nothing | told | - |
| Wonder nearly done | `ALMOSTWONDER` | nothing | nothing: it hangs on the next turn's shields, which the news does not see | - |
| Capital moved, civ destroyed, civil war | `MOVECAPITAL`, `DESTROYED`, `SCHISM`: to everybody | nothing | told | - |
| Treaties of two others | `SIGNPEACE`, `SIGNALLIED`, `DECLAREWAR`, `CANCELPEACE`, `CANCELALLIED`, `WARENDS`: with an embassy to one of them, Marco Polo's or the United Nations | nothing | told, by the same rule | - |
| Their conquests | `CITYCAPTURE2` by the same rule; `CITYWINALLY`, `CITYLOSEALLY` for an ally's | nothing | told | - |

**Not done:** the three boxes about a battle's odds; `ALMOSTWONDER`; `MANHATTAN`; barbarians sighted (`BARBARIANS`, `BARBARIANSLAND`); a spaceship launched (no launch here). An alliance's box also names whom it is against; ours does not, and is always in our words. News is told in sessions against `original-units-1` only, as before; the built-in opponents' sessions tell nothing of this kind.

**Seen in a game:** Alexander, seeds 1 to 9 with an idle player: in seed 9 an envoy buys Halicarnassus, and both the revolt and the loss are told; wonders lost, pillage, treaties and allies' conquests appear in others. An idle game of 150 turns takes as long as before within the clock's noise (5.4 and 5.7 s, were 5.3 and 5.1).

## Texts for the shared registries

**docs/evidence/README.md**

> [`told.json`](told.json) (`tools/told_check.py`): which boxes the original opens for what others do to a person, where, and how often a computer's envoy opened each in the probes of the missions. [Fragment](../tracks/fragments/told-deeds.md).

**docs/evidence/mutations/README.md**

> `tidings.json` (`crates/engine/src/human/dispatch/tidings.rs`, test filter `human::dispatch`): 18, all noticed.

**CHANGELOG.md**, Added

> Against the original's AI you are told when a city was bought to revolt and not stormed, which wonder and advance went with a lost city, of Partisans, embassies, envoys sent home, pillage and trade that ended, and of the other civilizations' wonders, treaties, wars and conquests as far as the original tells of them.

**Makefile**, `py_compile`: `tools/told_check.py`.
