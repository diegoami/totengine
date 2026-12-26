# Row 29: terrain the rules close

Branch `claude/row9-original-ai-clients`. No format or version change. Labels as in the [row 9 fragment](row9.md). No original game was run.

## The original's rule

**Native** (`tools/closed_terrain_check.py`, 1,700 steps of `0x54c69b`, a person's and a computer player's units):

* The last column of `@TERRAIN` closes a terrain. A unit that does not fly is refused there, unless its type has flag `0x10` of the advanced flags. The test `0x54cc29` stands **before everything else a step can be**: a zone of control, an attack, a landing from a ship, an empty city taken, a caravan's route, a Diplomat's mission. So nobody attacks a unit on closed terrain by land or from a ship.
* A refusal leaves the unit where it is, marked as moved, without orders. An automated unit loses its movement; a computer player's counts one refusal more. A person hears sound `0x69`; there is no box.
* **A paradrop is not refused.** `0x4a9014` never asks: 400 drops end the same with every terrain open and closed, 217 of them on closed terrain. *Static:* the aiming cursor does show "not here" (`0x40dbe6`), and the click drops all the same (`0x40e8aa`).
* *Static:* a unit created by an event, a village's barbarians and the barbarians' landings ask too (`0x4ca33f`, `0x54b7b6`, `0x46ee7a`). The engine had these.

Version 1.1 reads the column of the first eleven terrains only. The engine goes by the rules' word for all sixteen, as its route search always did (row 9, Hannibal).

## Here

* `WorldState::closed_to` is the test, `refuse_closed` the refusal. It is asked at the entrance of every order that steps onto a tile, and once more in the step itself, which Go To, landfall and occupation go through. A ship is offered no landfall there. `builtin-1` marks the tile as barred for the turn, as with a zone of control. Barbarians and automated Settlers move by the same orders.
* **A game asks for it**: `Command::CloseTerrain`, `close-terrain` in the checkpoint, `Q <turn> <civ> close-terrain` in the order log. Only at the start, and only where the rules close something, so generated games and Constantine keep the checkpoint they had. Both clients send it with a new scenario game, after the opening events. **Older games play on without it.**
* `original-units-1` keeps to the rule in every game, as before (row 9).
* The watching mode (row 28) has no journal: call `Game::close_terrain(viewer)` after the opening events in `HumanSession::watch`. Not done here, it is not in `main` yet.

**Engine policy:** a person's refused order costs nothing at all (the order is taken back, as with a zone of control), and the status line says why. The sound is not played. The cursor for a paradrop does not warn.

## Evidence

`closed-terrain.json`, `closed-terrain-vectors.txt`; replay `native_closed_terrain_vectors`: all 1,700 agree, through each order and through the step. The same contexts in a game that has not asked change nothing. Mutations: 12 of 12 killed.

## To try by hand

1. **Open scenario**, the Fall of Rome or Hannibal, any opponents. Steer a land unit at the closed terrain (Hannibal: the Appenines, which still look like open ground): it stays, and the status line says why. Go To goes round.
2. Load a scenario game saved before: the same step is possible.

## Texts for the shared files

### `docs/evidence/README.md`

> **Closed terrain** (row 29): who may step onto terrain the rules close, 1,700 contexts of the move routine, and that a paradrop never asks. `python3 tools/closed_terrain_check.py --check`. Needs both editions' files (`bash tools/cloud_setup.sh mge`), runs ToT only.

### `docs/evidence/mutations/README.md`

| `closed-terrain.json` | `crates/engine/src/movement.rs` | `closed_terrain_vectors` | 12/12 |

### `Makefile`

Add `tools/closed_terrain_check.py` to the `py_compile` list.

### `CHANGELOG.md`, `[Unreleased]`, Changed

- New scenario games: units keep off terrain the scenario's rules close, as in the original. Aircraft, exempt types and paradrops excepted.

### `docs/scenario-engine-baseline.json`

Pinned files changed: `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/movement.rs`, `crates/engine/src/newgame.rs`, `crates/engine/src/player.rs`, `crates/totui/src/client/scenario.rs`. Not refreshed.
