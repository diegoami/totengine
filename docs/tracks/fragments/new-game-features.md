# Custom features and one's own size (slice 1 of `new-game-choices-plan.md`)

| Choice | Setup line | totctl | MCP |
|---|---|---|---|
| Simplified Combat | `combat=simple` | `--simplified-combat on` | `simplified_combat: true` |
| Flat World | `world=flat` | `--flat-world on` | `flat_world: true` |
| Don't Restart Eliminated Players | `restart=0` | `--restart-eliminated off` | `restart_eliminated: false` |
| Custom size | width and height, as before | `--width`, `--height` | `width`, `height` |

In both clients the features stand under the barbarian activity, beside Bloodlust, and Custom is a button of the size box. X and Y from 20 to 250, 1,000 to 10,000 squares, as the original (`0x4178f8..0x417988`); the setup line counts the width double. 144 starts on six sizes, flat and round, with seven civs each: none refused.

## Simplified Combat: the thirteen places that read bit 0x10

| Place | What it does | Here |
|---|---|---|
| `0x543e0f`, `0x543fef` | **a battle ends after one round, and its winner has won** | was missing: battles went to the death. Native: 550 battles (`simple_combat_check.py`) |
| `0x568d4b` | the damage is forgotten when the hit points are asked for | `combat.rs`; same battles |
| `0x53fb31`, `0x541d90` | the best defender and the odds count no hit points | `combat.rs`, `ai_rest.rs`; `ai_odds_check.py` |
| `0x4c6742` | Barracks train ships and aircraft too | `production.rs`; `veteran_check.py` |
| `0x485af6` | the AI's price of a unit | `original_production`; `original_production_units_check.py` |
| `0x4a8925` | a Spy has no choice of sabotage | `bribe.rs` |
| `0x506a59` | wounded foreign units are not noted | `strategy_tables.rs` |
| `0x568eaa` | damage does not slow | `movement.rs`; `movement_allowance_check.py` |
| `0x51a3ae` | a wounded unit counts for more | the same without damage, static |
| `0x535d92`, `0x536e31` | the bar of hit points is full | the same without damage, static |

All 156 scenario files here that our reader opens have the bit set: nothing changes for a scenario.

## Flat worlds: correction 137438953472 (2^37, `movement::FLAT_EDGES`)

Our map maker leaves the edges apart in a flat world: smoothing, rivers, land masses, fertility and starts. How the original's makes a flat world was not read; the map maker is our own.

**Five places still joined the edges of every flat world**, and 113 of the 156 scenarios are flat: a city's radius, what a civ sees (twice), and a new city's ocean flag and first worked tile. A city or unit at the west edge saw the east edge, and a city could work it. The original takes the city's radius (`0x4c22ea`) and the founding (`0x432f66`, `0x433211`) through `0x566ae2`, which leaves a column of a flat world as it is (static). New games on flat worlds ask for the correction; recorded games replay as they went. As a game begins, everybody looks round before the corrections are asked for; the strip over the edge is forgotten again then, in the map and in the person's own memory (`reveal_first`, `forget_over_the_edge`).

## Texts for the shared registries

**CHANGELOG**

> A new game offers Simplified Combat, Flat World and Don't Restart Eliminated Players, and a world of your own size. In scenarios on a flat world, cities and units at one edge no longer see or work the opposite edge.

**AGENTS.md**, bits of `corrections`: 137438953472 is `movement::FLAT_EDGES`; the next free one is 274877906944 (2^38).

**docs/evidence/README.md**

> [`simple-combat.json`](simple-combat.json) and [`simple-combat-vectors.txt`](simple-combat-vectors.txt) (`tools/simple_combat_check.py`): 550 whole battles with game flag 0x10 clear; replayed by `native_battles_of_simplified_combat`.

**docs/evidence/mutations/README.md**

> | `new-game-features-combat.json` | `crates/engine/src/combat.rs` | `combat` | 4 |
> | `new-game-features-edges.json` | `crates/engine/src/movement.rs` | `the_edges_of_a_flat` | 3 |
> | `new-game-features-first-look.json` | `crates/engine/src/player.rs` | `a_person_sees` | 1 |
> | `new-game-features-memory.json` | `crates/engine/src/human.rs` | `a_person_sees` | 1 |
> | `new-game-features-world.json` | `crates/engine/src/worldgen.rs` | `worldgen` | 3 |
> | `new-game-features-words.json` | `crates/engine/src/tribes.rs` | `custom_features` | 3 |

**Makefile**: `tools/simple_combat_check.py` to the compiled tools.
