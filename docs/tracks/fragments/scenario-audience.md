# Emissaries in scenarios

A person can send an emissary (F3) in a scenario against the original's AI as in an ordinary game: all of `DIPLOMACYMENU`, `FAVORMENU` and `GIFTMENU` that we have. No rule changes and no correction: computers play as before unless somebody is sent.

**Why it was left out**: the first order kept to ordinary games. Moods, patience and the turn of the last talk were read from the scenario's file already.

**What the original asks of a scenario** (*static*: every read of the scenario's words in F3 `0x4271e1`, the talk `0x450421`, the answers `0x44b755`, the proposals `0x44dfb9` and the presents `0x44f361`):

| What | Where | Here |
|---|---|---|
| NEGOTIATION events and ToTPP's script hook forbid the person to address a civ | F3 `0x4274a8` and `0x4279e4`; the window `0x450483` | new for an audience: `HumanSession::audience` says `TALKS_FORBIDDEN`, and F3 gives the reason |
| No Senate | `0x448ad9`, `0x450090`, `0x5250fe` | as before |
| The option `0x8000`: whom the third and the sixth civ hate, and that they ask nothing of each other | `0x44897b`, `0x450976`, `0x450fa7` | as before, now also proved in audiences |

The answers, the proposals and the presents read no word of a scenario's. "Treaties fixed by the author" is nothing the original knows of.

**Evidence** (*native*): `tools/audience_check.py`, 4,000 whole audiences, now 1,155 of them in a scenario with the option `0x8000` and 85 forbidden by NEGOTIATION; all equal. In play: `emissaries_go_out_in_the_installed_scenarios` sends them in five installed scenarios, with saves and replays. In The Fall of Rome two of six civs can be addressed, in Constantine none (its author forbids everybody), in Hannibal none of those that Carthage's side has met.

**Engine policy**: "withdraw your troops" takes the troops of all maps; the original looks at the map that the player has before them (`0x6762f8`), which the engine does not know.

## Texts for the shared registries

**CHANGELOG**

> **Emissaries in scenarios.** Against the original's AI you can send an emissary (F3) in a scenario too, unless its author forbids you to talk to that civilization; F3 then says so.

**docs/evidence/mutations/README.md** (under `crates/engine/src/`)

> `audience-scenario.json` (`native_ai/parley.rs`, filter `native_audience`): 13; `audience-forbidden.json` (`human/dispatch.rs`, `a_scenario_may_forbid_an`): 1.
