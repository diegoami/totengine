# The spaceship and the original's AI (#97): slice 4 of `spaceship-plan.md`

`original-units-1` builds, buys and launches spaceships and fears those of the people, in new games that ask for correction **8589934592** (2^33, `spaceship::COMPUTERS_SHIPS`; it says nothing without 2^32). Older games go as they went. The other bots build none.

## What it does

* **Which part.** `0x55281f(civ, group)` with all its callees, *native*, 4,500 contexts (`tools/ai_space_check.py`): `original_production::space::Plan::next`.
* **The city's choice.** The chooser's points for a structural (`0x482338..0x4826b5`), *native*: 346 whole choosers (`tools/original_production_composed_check.py --ships`). Only structurals ever get points; components and modules fall out of its switch.
* **The finished part** (`0x4c7974..0x4c7a85`, *static*): only now is it settled which part it is, `0x55281f` is asked again with the group the city worked on. Its price is asked again; if no part is of use the city chooses anew.
* **The launch** (`0x5530eb`, *native*, lab session): decided when a part is added, at no other moment. Every city of the civ then chooses anew (*static*).
* **The first part** (`0x553026`, *static*): the turns of the last talks (`0x5f7382`) of the people without a ship become 0, so they are talked to again.
* **Purchases** (kernel *native*, inputs *static*): with a person's ship begun a part may cost about gold / 128, twice that in fear.
* **Science** (`0x4ca0d1`, *static*): from the third level on, twice as much in fear while the advance of any part is missing.
* **Talks and the round's close** (`0x44729b`, `0x46e3f4..0x46e6c3`, `0x450421`), *native*: 1,200 contexts (`tools/person_talks_check.py --ships`). On the two highest levels a person's ship under way sets the computers against them.
* **Government** (`0x4717a9`), **allies** (`0x5281d7`), **the fall of a capital** (`0x53c890`, `0x53d0fb`): *static*.

*Engine run*: in campaigns whose civs know everything a computer's ship is built, launched and arrives (seeds 1 and 2 of 4 within 150 rounds). MGE Zeus, watched, seed 7: civ 5 launches in turn 304 and arrives in 319.

**Engine policy.** The cities of the launching civ choose anew after its city has finished, not in the middle of it.

## Not there

* `0x54e143` (*static*; an earlier state of this text had it the wrong way round): it belongs to a **person** who sends a **computer's** envoy home. A person's unit steps at a lone Diplomat or Spy of a civ with a cease-fire or peace, near a city of the person's (`0x54d7cd..0x54d872`); a box asks whether to expel it (0), attack (1) or do nothing (2). If expelled, the envoy goes to its civ's best city (`0x54daa9`, as `expel_envoy`), and the civ takes offence: its attitude changes by 0 to 3 (`0x447160`), but if it fears a person's ship its treaty is marked as ending (`0x20`), or, if it was already, cease-fire and peace end (`0x26` cleared, `0x40` set). An allied computer and a computer that expels a person's envoy do none of this. **The engine has no such action for a person**, so there is nothing yet for the rule to act on.
* `0x4725c8` opens the ship's window for a person whose count of parts has changed; nothing of the AI's.

## Texts for the shared registries

**CHANGELOG** (in place of "The computer players do not build ships yet")

> The original's AI builds and launches spaceships as well, and fears yours.

**docs/evidence/README.md**

> [`ai-space.json`](ai-space.json) and [`ai-space-vectors.txt`](ai-space-vectors.txt) (`tools/ai_space_check.py`): which part of the spaceship a civ builds next; replayed by `native_ai_space_vectors`.
> [`original-production-ships-composed-vectors.txt`](original-production-ships-composed-vectors.txt) (`tools/original_production_composed_check.py --ships`): the whole production chooser with ships; replayed by `native_ai_space_chooser`.
> [`ship-talks-vectors.txt`](ship-talks-vectors.txt) (`tools/person_talks_check.py --ships`): talks and the round's close with ships; replayed by `native_ship_talks_vectors`.

**docs/evidence/mutations/README.md** (all under `crates/engine/src/`)

> `ai-space.json` (`original_production/space.rs`, filter `native_ai_space`): 26. Filter `computers_ships`: `computers-ships.json` (`native_ai/space.rs`): 12; `computers-ships-part.json` (`production.rs`): 4; `computers-ships-phase.json` (`city_phase.rs`): 1; `computers-ships-purchase.json` (`native_ai/production/purchases.rs`): 3; `computers-ships-freedom.json` (`native_ai/civ_pass.rs`): 3; `computers-ships-allies.json` (`native_ai/relations.rs`): 2; `computers-ships-capital.json` (`capital.rs`): 2. `ship-talks.json` (`native_ai/parley.rs`, filter `native_ship_talks`): 9.

**Changed expectations**: the number of the corrections a new game asks for grows by 8589934592 (five tests in `human/tests.rs`, one in `native_ai/tests/scenarios.rs`; the number that must be refused there is now 2^34 + 1). A city at work on a part of a ship is no longer refused by the wonders' scoring and by `Production::from_code` (two tests): the chooser itself refuses it in games without the correction.

**Changed pinned files** besides those of `spaceship.md`: `crates/engine/src/player.rs` again.
