# Units that nobody fought are not called attacked

A fault found by the player session in Napoleon (turns 37 and 39), given by the coordinating session, 2026-12-28: a unit of the person's that was missing after another civ's order was told as "attacked", whatever had happened.

- `Dispatch::Gone`: units lost with their home town ("Lost with Vienna: ..."), or taken by a script or an event ("We no longer have ..."). News only: no rule, no order log, no saved game.
- "Attacked" stays for real blows, for the squares about a nuclear strike (now with the missile's name), and for barbarians, who keep no list of their blows.
- Tests: `units_that_nobody_fought_are_not_called_attacked` (mutations `docs/evidence/mutations/units-gone.json`, `crates/engine/src/human/dispatch.rs`, `-p engine --lib`, filter `nobody_fought`); the two sentences in `client/tests/emissary.rs`.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Lost with their town**: units that vanish with their home town or by a scenario's script are no longer reported as attacked.
