# A new game without the space race

The original's "Bloodlust (No spaceships allowed)", the fifth line of its box "Select Custom Features" (`@ADVANCED`), is bit 0x80 of the game's options (`0x607638`). Every direct access to that word was read in `civ2.bak` (static, not run); beside the box itself six read the bit:

| where | what it does | here |
| --- | --- | --- |
| `0x49f865` | nobody can build a part | `WorldState::may_build_ship` |
| `0x553779` | no race: no computer fears or hurries for one | `WorldState::space_race` |
| `0x471839` | a computer that spends nothing on science no longer likes Democracy, nor Republic unless it is peaceable | `native_ai/civ_pass.rs` |
| `0x447c96`, `0x44814f` | in talks such a computer leans to war, and its doubts are one less | `native_ai/parley.rs` |
| `0x4102cf` | the menu's Spaceships line does nothing | it says that this game has no space race |

* **The choice**: in the box of the barbarians' activity of New game… and Customize World…, in both clients, off for every new game and not remembered; `totctl campaign --bloodlust on`; `bloodlust` among the choices of a manifest and of MCP.
* **In a save** (the owner's word): `race=0` in the setup line of a generated game, only when it is chosen. Every other line is byte for byte what it was. An older ToTEngine refuses a save with the word.
* **Scenarios**: many files have the bit, The Fall of Rome's among them. Their new games asked for no correction of the spaceship before, so rows 36 to 38 were ordinary improvements there. Now they ask for 4294967296, without 8589934592, and nobody can build the rows, as in the original. Games already begun go on as they were.
* A city that a file has at work on a part finishes none in such a game: a person's keeps its shields, a computer's part is lost.

## Texts for the shared registries

CHANGELOG: **A new game without spaceships.** Under the barbarians' activity in New game… you can turn on the original's "Bloodlust (No spaceships allowed)". In scenarios whose authors left the space race out, as The Fall of Rome, the parts of a spaceship are no longer on offer in new games.
Changed pinned files: `crates/engine/src/player.rs`, `crates/engine/src/human.rs`, `crates/totui/src/client/mod.rs`.
