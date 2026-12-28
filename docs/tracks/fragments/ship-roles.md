# Ships of every role (correction 16777216)

**What was wrong.** `original-units-1` ran the original's unit AI for ships of the roles 2 (warship) and 4 (transport), which are the only ones in the Rules of the game. Scenarios have others: 41 folders of a collection have ships of the roles 0, 1, 3, 5, 6 or 7, Hannibal's War Galley and Quinquireme (0) and Constantine's Quinquireme (1) among them. `builtin-1` ordered these.

**What the original does.** The same unit AI orders them, by their role's own blocks. Two rules of the move routine come up that the usual ships never reach:

* A ship of role 6, an envoy's, does not fight: it is turned back from units of another civ (`0x54d5ed`). On land the offer of a bribe comes before that.
* A submarine (type flag 8) is turned back from units on land, whatever its role (`0x54d4b5`).

**Rules.** `native_ai::EVERY_SHIP_ROLE`, in new games whose Rules have such a ship. Older games go on as they did. What has no movement, like mines and bunkers, is not visited and stays where it is.

**Not done:** the submarine's rule for persons and for `builtin-1`: nothing in the engine keeps theirs from units on land. Ships of a role above 7: no file has one.

**Evidence, native.**

* `tools/ai_visit_staged_check.py`, `ai-visit-ship-roles-vectors.txt`: 2,800 staged visits on eight worlds in which all ships have one of these roles; in two of them the warship is a submarine. All are equal in the engine. Before the two rules above 53 of 2,100 were not, all of role 6.
* Forty turns of six scenarios with such ships, visit by visit against the original, from a private collection and so not a check of the repository: Hannibal 82 of 84 equal, Constantine 348 of 351, River War 42 of 42, Xarthage 332 of 332, Battle World War II 547 of 550, Spanish Civil War 555 of 557. In seven of the ten others the original read a stack word it had never written; two are warships of the usual role 2 and one an aircraft.
* Mutations: `ship-roles.json` 2, `ship-roles-step.json` 3.

TABLES

## Texts for the shared registries

**docs/evidence/README.md**

> [`ai-visit-ship-roles.json`](ai-visit-ship-roles.json) (`tools/ai_visit_staged_check.py`): 2,800 staged visits of ships of the roles 0, 1, 3, 5, 6 and 7. [Fragment](../tracks/fragments/ship-roles.md).

**docs/evidence/mutations/README.md**

> `ship-roles.json` (`crates/engine/src/native_ai.rs`, test filter `a_ship_of_any_role`): 2; `ship-roles-step.json` (`crates/engine/src/native_ai/step.rs`, filter `ship_role`): 3. All noticed.

**CHANGELOG.md**, Fixed

> In new games of scenarios with ships of unusual roles, Hannibal and Constantine among them, the computer orders these as the original does.

**AGENTS.md**, bits of `corrections`: 16777216 is `native_ai::EVERY_SHIP_ROLE`.
