# A new game begins as the original's (correction 68719476736, 2^36, `newgame::AS_ORIGINAL`)

Slice 0 of `new-game-choices-plan.md`. Every new generated game asks for it, in both clients and over MCP. Scenarios do not, so the recorded games play as before.

| | The original | Our new games until now | How it is known |
|---|---|---|---|
| Size of the world | fewer than 3,000 squares set bit 8 of `0x607640`, 6,000 or more bit 4 | neither, whatever the size | native: `0x417988..0x4179ec`, 20 sizes |
| Later barbarian landings | bit 1 of the options is set by the standard and the customized rules: Pikemen, Musketeers and the like | not set: older units | the two stores' bytes; the landings with and without the bit were native already (`barbarians_check.py`) |
| Communism's palace distance | the Rules say 0, read as 1 | 0 | native: `odd-rules-vectors.txt` |

What the size changes was in the engine already, for saved games of the original: the years of the turns, the price of advances, a caravan's bonus (4/5 or 5/4 of the distance), the unhappiness of large empires, the score and some choices of the original's AI. Small and Quick Start have 2,000 squares, Normal 4,000, Large 9,000: **Normal changes by the other two rows alone.**

`Campaign` (`totctl campaign`), which asks for no corrections, plays as before.

## Texts for the shared registries

**CHANGELOG**

> New games on a small or a large world have the original's pace: years, price of advances, caravans and score go by the size of the world. Barbarians who land later bring Pikemen, Musketeers and their successors. Communism's palace distance is the original's.

**AGENTS.md**, bits of `corrections`: 68719476736 is `newgame::AS_ORIGINAL`; the next free one is 137438953472 (2^37).

**docs/evidence/README.md**

> [`new-game-size.json`](new-game-size.json) and [`new-game-size-vectors.txt`](new-game-size-vectors.txt) (`tools/new_game_size_check.py`): what the size of a new world sets, and the options of the standard and the customized rules; replayed by `native_size_flags`.

**docs/evidence/mutations/README.md**

> | `new-game-as-original.json` | `crates/engine/src/newgame.rs` | `original` | 5 |
> | `new-game-as-original-asked.json` | `crates/engine/src/player.rs` | `a_generated_game_begins` | 2 |

**Makefile**: `tools/new_game_size_check.py` to the compiled tools.
