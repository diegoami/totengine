# Track U — pollution and global warming come into play (owner, 2026-12-24)

Difficulty: H (parity, both clients). Model: the strongest available. Issue #23 (W05). Follow `docs/tracks/README.md`, its supplementary rules included.

The rules are ported and native-checked (`engine::pollution`, `docs/evidence/README.md` §Pollution and global warming); track O's fragment
(`docs/tracks/fragments/O.md`, "Wiring left", steps 1 to 8) says where each call belongs. The owner approved turning them on, as the default, for every game.

## Slices

1. **The engine.** The counters in `WorldState` and in its checksum; the calls in the city phase and at the round's close, in the native order; the clean-up job's and the blasts'
   effect on the counters; the score. Checkpoints replay orders and store no world state: no format changes. Mix the counters into the checksum so that a world in which
   none was ever used keeps its fingerprint, as `game_over` and a tribe's style are mixed.
2. **The clients, only when the orchestrator says that track E1 is merged** (it is changing `human.rs` and `player.rs`): the original's notices (`POLLUTION`, `CHERNOBYL`, `FEARWARMING`,
   `GLOBALWARMING`) in both clients, filtered by what the person's civ can see; polluted tiles are drawn already; the manual.

## Owns

- Slice 1: `crates/engine/src/{pollution,city_phase,turn,terrain_work,nuclear,air,victory}.rs`; in `lib.rs` the one field with its default and checksum; every full `WorldState` literal that
  must name the field; tests whose expected numbers change; `crates/engine/src/sav.rs` only to read the counters of a scenario file; new `tools/pollution_turn_check.py` and its evidence and mutations; `docs/tracks/fragments/U.md`.
- Slice 2: `crates/engine/src/{human,player}.rs` for the notices alone, `crates/totui/src/client/**`, `docs/manual.md`, `docs/ui/**`.

## Rules

- The order of the calls in the turn is a static reading so far. Confirm it natively where it decides a draw or a result, or say what could not be run.
- Computer civs' cities never pollute, as in the original; games without a person must therefore replay unchanged. Show it with the campaign goldens.
- A person's game draws from `combat_rng` more often from now on: list what changes, and what a save of an older build does.
- An old scenario file's counters come from the file, never from counting tiles; no file seen so far holds one above 0, so say how far that is proven.
- No other rule, no AI wiring.

## Done when

A person's industrial cities pollute, a neglected reactor can melt down and the world can warm, natively checked step by step and shown in a long generated game; slice 1
is merged; slice 2 follows.
