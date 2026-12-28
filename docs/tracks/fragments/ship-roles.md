# Ships as the original has them (correction 16777216)

**What was wrong.** `original-units-1` ran the original's unit AI for ships of the roles 2 (warship) and 4 (transport), which are the only ones in the Rules of the game. Scenarios have others: 41 folders of a collection have ships of the roles 0, 1, 3, 5, 6 or 7, Hannibal's War Galley and Quinquireme (0) and Constantine's Quinquireme (1) among them. `builtin-1` ordered these.

**What the original does.** The same unit AI orders them, by their role's own blocks. A rule of the move routine comes up that the usual ships never reach: a ship of role 6, an envoy's, does not fight; it is turned back from units of another civ (`0x54d5ed`). On land the offer of a bribe comes before that.

**Submarines, everybody's.** Whoever has the type flag 8 is turned back from units of another civ that are not at sea (`0x54d4b5`). The tile decides, so that units in a port are safe, ships there too; at sea it always fights. The type may be anything: a scenario's land units and aircraft with this flag cannot attack on land either. A person is told nothing; our words, "submarines cannot attack units on land", are our own. Until now everybody's submarine could.

**A ship that falls in port** leaves the others there in their order. The original puts ships first where it looks for the cargo of a ship lost at sea (`0x56b9a4`); ours did it in port too.

**Rules.** `native_ai::SHIPS_AS_ORIGINAL`, in new games whose Rules have a ship of such a role or a type with the submarine's flag and an attack, which the ordinary game has. Older games go on as they did. What has no movement, like mines and bunkers, is not visited and stays where it is.

**Not done:** ships of a role above 7: no file has one.

**Evidence, native.**

* `tools/ai_visit_staged_check.py`, `ai-visit-ship-roles-vectors.txt`: 2,800 staged visits on eight worlds in which all ships have one of these roles; in two of them the warship is a submarine. All are equal in the engine. Before the two rules above 53 of 2,100 were not, all of role 6.
* Forty turns of six scenarios with such ships, visit by visit against the original, from a private collection and so not a check of the repository: Hannibal 82 of 84 equal, Constantine 348 of 351, River War 42 of 42, Xarthage 332 of 332, Battle World War II 547 of 550, Spanish Civil War 555 of 557. In seven of the ten others the original read a stack word it had never written; two are warships of the usual role 2 and one an aircraft.
* `tools/submarine_step_check.py`, `submarine-step-vectors.txt`: 1,200 steps onto units of another civ, of land units, ships, aircraft and missiles with the flag and without, a person's, a computer's and the barbarians', against units in the open, in a fortress, in port and at sea: 625 battles and 575 refusals, all equal in the engine.
* Mutations: `ship-roles.json` 2, `ship-roles-step.json` 2, `submarine-step.json` 3, `submarine-port.json` 1.

**What it changes.** The original's AI in every seat, 24 seeds, mean at the end before and after (chance), with nothing else changed:

| Scenario | Civ | Objectives | Cities |
| --- | --- | --- | --- |
| Hannibal | Romans | 28.6, 27.5 (0.04) | 39.3, 39.4 (0.92) |
| | Tribes | 0, 0 | 3.5, 3.5 (1) |
| | Macedonians | 0, 0.2 (0.25) | 12.7, 13.8 (0.10) |
| | Carthaginians | 17.4, 18.3 (0.06) | 80.5, 82.8 (0.43) |
| Constantine | Romans | 0.4, 0.2 (0.38) | 5.1, 5.9 (0.14) |
| | Persians | 1.3, 1.3 (1) | 12.0, 12.2 (0.77) |
| | Germans | 9.6, 8.8 (0.29) | 31.3, 29.2 (0.22) |
| | Eastern Dyarchy | 23.8, 23.7 (0.85) | 28.4, 29.3 (0.03) |
| | Western Dyarchy | 16.3, 17.6 (0.03) | 21.3, 23.2 (0.06) |
| | Armenians | 0.7, 0.9 (0.17) | 2.6, 2.8 (0.43) |
| | Huns | 0.3, 0.1 (0.19) | 8.5, 8.6 (0.78) |

No clear shift: of 22 values compared three stand near 0.03 or 0.04, and with so many one or two would by chance.

## Texts for the shared registries

**docs/evidence/README.md**

> [`ai-visit-ship-roles.json`](ai-visit-ship-roles.json) (`tools/ai_visit_staged_check.py`): 2,800 staged visits of ships of the roles 0, 1, 3, 5, 6 and 7. [Fragment](../tracks/fragments/ship-roles.md).

> [`submarine-step.json`](submarine-step.json) (`tools/submarine_step_check.py`): 1,200 attacks with and without the submarine's flag. [Fragment](../tracks/fragments/ship-roles.md).

**docs/evidence/mutations/README.md**

> `ship-roles.json` (`crates/engine/src/native_ai.rs`, test filter `a_ship_of_any_role`): 2; `ship-roles-step.json` (`crates/engine/src/native_ai/step.rs`, filter `ship_role`): 2; `submarine-step.json` (`crates/engine/src/air.rs`, filter `native_submarine_step`): 3; `submarine-port.json` (`crates/engine/src/combat.rs`, the same): 1. All noticed.

**CHANGELOG.md**, Fixed

> In new games of scenarios with ships of unusual roles, Hannibal and Constantine among them, the computer orders these as the original does.

> In new games a submarine is turned back from units on land, ports included, as in the original.

**AGENTS.md**, bits of `corrections`: 16777216 is `native_ai::SHIPS_AS_ORIGINAL`.
