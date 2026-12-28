# Land units of every role, and the barbarians' limit (correction 262144)

**What was wrong.** `original-units-1` ran the original's unit AI for land types of the roles 0, 1, 5, 6 and 7 that carry nothing. The Rules of the game have no others, but scenarios do: they give a general the role 3 of an aeroplane or a rider the role 2 of a warship, which changes what a computer builds. Those units were ordered by `builtin-1`, which knows no treaties. In the Roman Civil Wars twenty types are of that sort, and Egypt's generals walked into empty cities of the Senate, their ally, on turns 3 to 6; the capture made war of the alliance in 9 of 9 games traced.

**Rules.** `native_ai::EVERY_LAND_ROLE`: in a new game the original's unit AI orders land types of the roles 2, 3 and 4 too, if they carry nothing. Older games and checkpoints go on with `builtin-1` for them. The policy's player learns of it by `Player::corrected`.

**Evidence, native.**

* `tools/ai_visit_staged_check.py`, `ai-visit-land-roles-vectors.txt`: 2,100 more staged visits on three worlds in which every plain land type has the role 2, 3 or 4. 2,095 are equal in the engine; in 5 the original read a stack word it had never written, and they are left out as elsewhere.
* `tools/ai_visit_scenario_check.py`: forty turns of the installed scenarios, now with this correction. Roman Civil Wars: 187 of 195 visits equal (154 of 157 before, without such units). Of the eight others four differ only in whether two civs met, one in a goal that is no longer used, one in how a caravan's visit went on after that, and two are one place's visits that the original cuts off too, where ours steps north-east and the original's south-west; one of those two is a plain attacker.
* `docs/evidence/mutations/land-roles.json`: 6 mutations of `native_ai.rs`, all killed by `a_land_type_of_any_role`.

**The barbarians' limit**, a commit of its own under the same correction (`barbarian_limit.rs`): with more than 16 units of role 4 or less on a landmass, the barbarians' cities there that have a unit in them lose their shields (`0x4c62e8..0x4c63b0`). The count is the strategy pass's, made after their cities' turn, so production goes by the turn before. `tools/totpp_limits_check.py` runs the block (180 cases, also without the library). ToTPP's row `BarbOffensiveUnitLimit` is followed with the other limits (32768).

**Still `builtin-1`'s:** land types that carry others (the Edikon of the Fall of Rome, cavalry of the Boer War and the Reconquista), roles above 7, and ships of the roles 0, 1, 3 and 5 to 7.

## Texts for the shared registries

**docs/evidence/README.md**

> [`ai-visit-land-roles.json`](ai-visit-land-roles.json) (`tools/ai_visit_staged_check.py`): 2,100 staged visits of land units with the roles 2, 3 and 4. [`totpp-limits.json`](totpp-limits.json) has the barbarians' limit of 16 units a landmass too. [Fragment](../tracks/fragments/land-roles.md).

**docs/evidence/mutations/README.md**

> `land-roles.json` (`crates/engine/src/native_ai.rs`, test filter `land_type_of_any_role`): 6, all noticed. `barbarian-limit.json` (`crates/engine/src/barbarian_limit.rs`, filter `barbarian_limit::`): all noticed.

**CHANGELOG.md**, Fixed

> In new games the computer's generals and other land units with a ship's or an aeroplane's role keep its treaties like all its units; in the Roman Civil Wars Egypt broke its alliance with the Senate in the first turns.

> In new games the barbarians' cities stop building where more than 16 of their units stand on a landmass, as the original's do.

**AGENTS.md**, bits of `corrections`: 262144 is `native_ai::EVERY_LAND_ROLE`.
