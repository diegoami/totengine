# Row 9: the whole talks, allies' first

Branch `claude/row9-original-ai-clients`. New correction bit **128** (`parley::whole::TALKS`), asked for by new games with a person against `original-units-1`. No save, checkpoint, recording or version change. No original game was run.

## What a player sees (both clients)

* A civ offers an **exchange of advances**; what the person learns is chosen from a list. The person may offer the other advance the civ is interested in.
* A civ demands that the person **break with its enemy**, or wants **an advance** where it would have gone to war.
* **An alliance** is offered; a war against the civ's enemy may be its price. Allies ask for gold or an advance to go on with it, end it when they are tired of the person, and say how their own war goes. When it ends the units of both go home.
* **An ally calls for help** when it goes to war or is attacked, offers gold when refused, and remembers a no or leaves.
* Once in 32 turns a civ that has fought a stronger one asks for **an alliance against it**, for gold and perhaps an advance, or invites to a crusade.
* A frightened civ adds an advance for a cease-fire, and one with its last city all it has.
* The words are the installation's; the open demo has ours. `EXCHANGEOTHER`, `LEARN`, `LEARNED`, `ACTIVATEALLY` and `WELCOMEALLY` are always ours.

## What is native

| Routine | Contexts | Replay |
| --- | --- | --- |
| Window `0x450421` whole: advances `0x449748`, choice `0x53b26b`, third civ `0x450b2c`, ally's demands `0x450de4..0x4518e3`, end of the alliance `0x4518fd`, `0x454cc7`, `0x454917`, offer `0x451f74`, `0x44a7d8`, last city `0x4528f6`, news of the war `0x453c17` | 5,000 | `native_whole_talks_vectors` |
| Demand `0x52b2a4` | 1,500 | `native_demands_and_calls_for_help_vectors` |
| Call for help `0x44b355` | 750 | the same |

`tools/whole_talks_check.py` runs the unpatched `civ2.bak` with nothing on the way replaced but boxes, names and redraws, and compares its whole image after each context. The replays compare treaties, attitudes, gold, advances, reputation, patience, counters, stamps, governments, unit positions, every random number and every box with the civ and the advance it names: **7,250 of 7,250 equal**.
The older evidence (`person-talks`, `staged-talks`) replays unchanged.

**Static:** when a call for help is made. A meeting that ends in a war the ally did not want (`0x528445`, `0x528504`; the condition is native in `civ-talks`), and an attack that breaks a peace between two computer civs (`0x542233..0x542324`, `0x544df2`).

**Found by it**

* A civ that has nuclear missiles for the first time comes in without asking (`EMISSARYFORCE`), in demands and calls only: a meeting's talk has looked at the missiles before.
* An ally's **gift** of an advance (`EXCHANGEGIFT`) is in `0x449748` but cannot occur in a talk the civ opens. It belongs to the person's own menu.
* The original asks for an alliance now on the one civ's side, now on the other's; the port asks one side. The game always writes both, and the probe draws both alike. (With an alliance on one side only, which no game has, 19 of 5,000 talks differed.)
* The Great Library's owner gets an advance twice in the count when a civ learns it only to teach it (`0x49dedf` grants what is known already). Ported.
* In a scenario without a Senate the Eiffel Tower protects nobody's name when a treaty is broken (`0x444a7e`). `treaty_break` obeys it in games with bit 128 only.

**Policy**

* A box with more than two answers is several questions to the engine: `EXCHANGE0`, then `EXCHANGEOTHER`; a `LEARN` for each advance, the last not asked. Clients show the list. So `Command::AnswerEmissary` stays yes or no and no format changes.
* Calls and demands wait for the end of the order in which they came up, as the talks do. A demand comes up at the start of the civ's turn, so it is heard after its first unit has moved.
* `CANCELTREATY` says "request" where the original says "demand" when it means war.

**Not here:** the person's own menu (gifts, exchange, alliance, cancelling one: `0x450115`, `0x44b755`, `0x44dfb9`, `0x44f361`), troops near a civ's cities (`0x524d40`), foreign news. A person can therefore end an alliance only by refusing what the ally asks.

## Games from before

A game without bit 128 holds the talks it held: allies are silent, nothing new is said, no draw is added. `an_open_question_is_saved_and_answered_later` and `so_it_is_in_another_game` play such games; `whole_talks_are_saved_and_replayed` one with it, saved and restored at the first question of each kind and answered both ways, and replayed from its order log. The log has `demand` and `plea` beside `parley`.

**An old gap in the order log's replay, closed.** A meeting that comes up when the round reaches the person (at its close, for the first civ) is held after the person's turn has begun; the replay of the log alone held it before, and two draws came in another order. `replay_records` follows the session now. Checkpoints replay commands and never had it.

## For the lab

`Decision::Emissary` and `Dispatch::Spoke` carry `about` (third civ, advance, what is offered for it, the rows left). `mcp_agent.rs` got only the `..` it needs to compile: an agent sees the box and the gold, not yet the civ or the advance.

## builtin-1's look after every order (a commit of its own)

`BuiltInAi` reads what its cities bring in only while it sets production, once a turn. `Player::reads_economy` says so, and `WorldState::observe_for` leaves it out of the other orders' views. `visible_indices` marks a map instead of sorting a list, and `BuiltInAi::path` asks a map of the foreign units and cities made once a search. `examples/order_log.rs` prints the turns, the seconds and a hash of the whole order log.

It stands on top of the lab's faster observation (pull request 903), which makes the same calculation cheaper; the two add up. Seed 1, `builtin-1` in every seat, to the deadline, release build, a 4-core cloud machine with nothing else running (**engine run**; main is `04e07bf2`):

| Scenario | Lines of the log | Main | With this | Hash |
| --- | --- | --- | --- | --- |
| Fall of Rome | 72,968 | 33.2 s | 15.1 s | same |
| Ancient Empires 1200 BC | 106,504 | 32.4 s | 21.8 s | same |
| Ancient Empires 3500 BC | 153,863 | 61.5 s | 30.6 s | same |
| Roman Civil Wars | 182,537 | 90.7 s | 43.5 s | same |
| Constantine | 147,159 | 140.9 s | 55.9 s | same |
| Hannibal | 107,865 | 266.9 s | 58.8 s | same |

**Whole games against the base `0181814b`**, watched, to the deadline: Fall of Rome with `original-units-1` seed 16, with `builtin-1,1=original-units-1` and with `builtin-1` seed 1; AE 1200 BC with both line-ups of the original's AI: all five the same to the last line. **Roman Civil Wars with `original-units-1` differs** (141,320 lines before, 151,049 after): three of its terrains are barred, and the units no longer look at them. With that one repair switched off it is the base's game again.

## Texts for the shared registries

**docs/evidence/README.md**

> [`whole-talks.json`](whole-talks.json) and [`whole-talks-vectors.txt`](whole-talks-vectors.txt) (`tools/whole_talks_check.py`): 5,000 talks `0x450421`, 1,500 demands `0x52b2a4` and 750 calls for help `0x44b355` of the unpatched program with a person, advances, third civs and alliances included. The format is that of `person-talks-vectors.txt` with the civ and the advance each box names.

**docs/evidence/mutations/README.md**

> `whole-talks.json`: `crates/engine/src/native_ai/parley/whole.rs`, filter `native_ai::parley`; `whole-talks-joints.json`: `parley.rs`, the same filter.

**CHANGELOG.md**

> Against the original's AI (experimental) civilizations now exchange advances with you, demand them, offer alliances, call on you for help as allies and end alliances. Games begun before go on without.
