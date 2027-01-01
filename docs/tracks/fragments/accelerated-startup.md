# Accelerated Startup (slice 4 of `new-game-choices-plan.md`)

The sixth and last of the original's custom features: a new game begins on turn 21 or 41. `crates/engine/src/accelerated.rs` is the
original's `0x48a428(s)`, `s` = 0 and 1, for the rules of the Original game.

**Native:** all 675 starts of `tools/accelerated_start_check.py` agree, each on a world of its own: cities, buildings, units with their
orders and homes, advances, gold, governments, works, who knows which square, the turn and the state of the lot. Left out are those
where two cities share a square (below). Not compared: what the new cities build, which the probe's table of units does not settle.

## What it does

1. **Where:** the square of each civ's last unit. A civ without one is left out.
2. **Advances:** Horseback Riding, Ceremonial Burial, Alphabet and Bronze Working, whatever they build on, unless the civ's group may not have
   them (`0x4a2111`). Four are counted. With `s` three more of its own choice, each counted.
3. **The city** on that square, of size 3, or 5 with `s`. Gold is *set* to 25 to 74, twice that with `s`. The settlers stay. Of two on the
   square the first is at home there. A computer's city sees its surroundings at once (#884).
4. **Units**, at home there: the leader's second starting kind (`@INITIAL_SETTINGS`, else Phalanx) and Archers (Pikemen, if that is what the city
   would build), fortified; Chariots with The Wheel, else Horsemen. With `s` Elephants with Polytheism, else Chariots.
5. **Buildings:** a Temple. With `s` a Granary with Pottery, and a Marketplace with Currency, else Barracks.
6. **Worked ground** (`0x489d71`): the two best bare squares, four with `s`, get a road and irrigation, a mine on hills. Grassland with a shield
   counts 5, plains 4, other grassland 3, hills 2, desert 1, nothing else; one more for the eight nearest, three more for a special resource. None where a
   unit stands. Then the civ knows the land of that continent in the 45 squares about the city.
7. **With `s` a second city**, five steps away in one of the eight directions, on the same continent: grassland 4, plains 2, a river one more,
   the first best one. *A native quirk, kept:* the distance to the last unit outside a city must be 5; the smallest is reckoned too, and never
   looked at. Size 3, two Phalanxes or Warriors and Archers, Horsemen, two squares worked, and a road to the first city if that is less than
   23 away, none over rivers without Bridge Building, none where others stand.
   *Without a place:* Currency, Masonry, Construction, Mysticism, Code of Laws, and Monarchy (else The Wheel); size 7, a Colosseum, 25 gold more, two
   more squares, Archers, a Legion and Chariots.
8. Who knows Monarchy has it.

**Engine policy:** no second city on a square that has one. In the original two civs may choose the same, and both found there.

## Word of the setup line

`start=1` for turn 21, `start=2` for turn 41, written only when chosen; no correction is needed. In the clients "Accelerated Startup" under the
barbarians, and after it the original's box of the three years (`@ACCELERATED`), reckoned for the size of the world. Also `totctl campaign --start-turn
21|41` and `start_turn` of the MCP server's `choices`. 200 turns were played from both by `original-units-1` and `builtin-1`.

## Not done

The lists of the Science Fiction and Fantasy games, which the new game does not offer.

## Text for the shared registries

**CHANGELOG**

> **Begin later:** "Accelerated Startup" in a new game begins on turn 21 or 41, as in the original, with cities, advances, units and worked ground.

**docs/evidence/README.md**

> | `accelerated-start.json`, `accelerated-start-vectors.txt` | `tools/accelerated_start_check.py` | `0x48a428` after `0x487ea9`, 675 starts | `accelerated/tests.rs` |

**docs/evidence/mutations/README.md**

> | `accelerated.json` | `crates/engine/src/accelerated.rs` | `accelerated` | 16 |
> | `opponents.json` | `crates/engine/src/tribes.rs` | `opponents_are_chosen` | 5 |
