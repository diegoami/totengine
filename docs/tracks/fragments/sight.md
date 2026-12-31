# Sight as in the original (issue 1014, correction 274877906944, 2^38, `player::FAR_SIGHT`)

New games ask for it when their Rules have a type with extended sight (type flag 1) or a submarine (flag 8): all 30 rule files here do. Recorded games play as they went.

| | The original | Ours until now | How it is known |
|---|---|---|---|
| Extended sight | the sixteen tiles beyond the eight neighbours too: aircraft all of them, land units those of land, ships those of the sea (`0x41f906..0x41f951`) | eight neighbours for every unit | native: 600 units on small worlds, flat and round, 339 of them seeing far (`sight_check.py`) |
| A submarine alone | noticed by a neighbour only with type flag `0x4000`; with company on its tile by any neighbour | always in view | the look-about `0x41f704` is proven (`refresh_check.py`); that a unit unnoticed is not drawn is static (`0x466ad6..0x466b2e`) |
| A stack whose first unit is a submarine | not seen from two tiles off (`0x420352`), nor told of by a city | in view | the same |
| Running into an unseen one | a person's unit stops, its orders gone and its movement kept, and the submarine is found; a computer's attacks (`0x54d4df..0x54d5e3`) | an attack | static |

**One place** gives a unit's tiles, `WorldState::sight_of`, with the Rules as the game in hand has them. `visible_indices` and `sees_now` ask it, and through them the person's session, observations, `recall`, exploring, watched moves and who notices a unit. Several maps and flat edges are kept. The outer ring brings no meeting: in the original too only neighbours meet.

A submarine that a civ has seen stays in view until it moves (`found_submarines`, no part of a save's text: it follows from what was played).

**Left as they were:** a submarine in a city is shown wherever the city's tile is in sight, and so is one within a city's radius but beyond its neighbours when another unit heads its stack.

The barbarians' aircraft and warships, the issue's last point: `barbarian-prowl.md`.

## Texts for the shared registries

**CHANGELOG**

> Units with extended sight, such as aircraft and most warships, see two squares far. Submarines are hidden from ships that cannot find them; a ship that runs into one stops and has found it.

**AGENTS.md**, bits of `corrections`: 274877906944 is `player::FAR_SIGHT`; the next free one is 549755813888 (2^39).

**docs/evidence/README.md**

> [`sight.json`](sight.json) and [`sight-vectors.txt`](sight-vectors.txt) (`tools/sight_check.py`): the tiles that 600 units see; replayed by `native_sight_vectors`.

**docs/evidence/mutations/README.md**

> | `far-sight.json` | `crates/engine/src/player.rs` | `sight` | 6 |
> | `far-sight-first-look.json` | `crates/engine/src/player.rs` | `a_person_with_far` | 1 |
> | `submarines.json` | `crates/engine/src/submarines.rs` | `submarine` | 7 |

**Makefile**: `tools/sight_check.py` to the compiled tools.
