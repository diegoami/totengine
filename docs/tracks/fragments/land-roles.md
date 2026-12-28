# Land units of every role, and the barbarians' limit (correction 262144)

**What was wrong.** `original-units-1` ran the original's unit AI for land types of the roles 0, 1, 5, 6 and 7 that carry nothing. The Rules of the game have no others, but scenarios do: they give a general the role 3 of an aeroplane or a rider the role 2 of a warship, which changes what a computer builds. Those units were ordered by `builtin-1`, which knows no treaties. In the Roman Civil Wars twenty types are of that sort, and Egypt's generals walked into empty cities of the Senate, their ally, on turns 3 to 6; the capture made war of the alliance in 9 of 9 games traced.

**Rules.** `native_ai::EVERY_LAND_ROLE`: in a new game the original's unit AI orders land types of the roles 2, 3 and 4 too, if they carry nothing. Older games and checkpoints go on with `builtin-1` for them. The policy's player learns of it by `Player::corrected`.

**Evidence, native.**

* `tools/ai_visit_staged_check.py`, `ai-visit-land-roles-vectors.txt`: 2,100 more staged visits on three worlds in which every plain land type has the role 2, 3 or 4. 2,095 are equal in the engine; in 5 the original read a stack word it had never written, and they are left out as elsewhere.
* `tools/ai_visit_scenario_check.py`: forty turns of the installed scenarios, now with this correction. Roman Civil Wars: 187 of 195 visits equal (154 of 157 before, without such units). Of the eight others four differ only in whether two civs met, one in a goal that is no longer used, one in how a caravan's visit went on after that, and two are one place's visits that the original cuts off too, where ours steps north-east and the original's south-west; one of those two is a plain attacker.
* `docs/evidence/mutations/land-roles.json`: 6 mutations of `native_ai.rs`, all killed by `a_land_type_of_any_role`.

**The barbarians' limit**, a commit of its own under the same correction (`barbarian_limit.rs`): with more than 16 units of role 4 or less on a landmass, the barbarians' cities there that have a unit in them lose their shields (`0x4c62e8..0x4c63b0`). The count is the strategy pass's, made after their cities' turn, so production goes by the turn before. `tools/totpp_limits_check.py` runs the block (180 cases, also without the library). ToTPP's row `BarbOffensiveUnitLimit` is followed with the other limits (32768).

**Still `builtin-1`'s:** roles above 7 (land types that carry others are the original's too since [land-carriers.md](land-carriers.md)), and, of ships, none (roles 0, 1, 3 and 5 to 7 since [ship-roles.md](ship-roles.md)).

**What it changes.** Roman Civil Wars, the original's AI in every seat, 24 seeds, mean at the end; the last column is OpenCiv2's lab.

| | Before | Roles | Roles and limit | Lab |
| --- | ---: | ---: | ---: | ---: |
| Senate, objectives | 12.8 | 14.6 | 14.8 | 14.6 |
| Cisalpine Legions, objectives | 2.0 | 0.4 | 0.3 | 0.1 |
| Spanish Legions, objectives | 1.7 | 2.8 | 2.6 | 2.8 |
| Gauls, objectives | 5.2 | 5.8 | 6.2 | 6.3 |
| Egyptians, objectives | 11.1 | 9.9 | 10.1 | 10.5 |
| Parthians, objectives | 9.5 | 9.9 | 9.2 | 11.3 |
| Barbarians, cities | 18.0 | 15.6 | 13.8 | 14.2 |

Still apart from the lab, cause unknown: the Parthians (26 cities against 32.5), the barbarians' objectives (7.9 against 6.4), the Syrian Legions (1.9 against 1.0), the Senate's cities (56 against 51).

The limit reaches further: in the Fall of Rome, Ancient Empires, Constantine, the Roman Civil Wars, the Mongols, the Cradle of Blood and some others the barbarians have more than 16 units on a landmass from the start, so their new games go otherwise from the third round. 24 seeds, median objectives before and after both commits (chance): West Romans 33, 31 (0.55); Byzantines 39.5, 39 (0.69); Huns 2.5, 2.5 (0.44); Francs 0.5, 3 (0.03); Egyptians 18.5, 17.5 (0.41); Assyrians 13.5, 11.5 (0.87); Western Dyarchy 16, 16 (0.66); Eastern Dyarchy 24, 24 (1.0); Hannibal's games end alike. Normal games: 24 of generated worlds with a person, up to 350 turns, equal in every turn.

## Texts for the shared registries

**docs/evidence/README.md**

> [`ai-visit-land-roles.json`](ai-visit-land-roles.json) (`tools/ai_visit_staged_check.py`): 2,100 staged visits of land units with the roles 2, 3 and 4. [`totpp-limits.json`](totpp-limits.json) has the barbarians' limit of 16 units a landmass too. [Fragment](../tracks/fragments/land-roles.md).

**docs/evidence/mutations/README.md**

> `land-roles.json` (`crates/engine/src/native_ai.rs`, test filter `land_type_of_any_role`): 6, all noticed. `barbarian-limit.json` (`crates/engine/src/barbarian_limit.rs`, filter `barbarian_limit::`): all noticed.

**CHANGELOG.md**, Fixed

> In new games the computer's generals and other land units with a ship's or an aeroplane's role keep its treaties like all its units; in the Roman Civil Wars Egypt broke its alliance with the Senate in the first turns.

> In new games the barbarians' cities stop building where more than 16 of their units stand on a landmass, as the original's do.

**AGENTS.md**, bits of `corrections`: 262144 is `native_ai::EVERY_LAND_ROLE`.
