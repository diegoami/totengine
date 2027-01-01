# A tribe of one's own (slice 2 of `new-game-choices-plan.md`)

The box of the tribes has the original's button **Custom**: what the people are called, what is theirs, and behind **Titles** the
leader's title under each of the seven governments. It was missing; the leader's name was there.

## The original (*static*, `0x416d3a..0x416fda`)

`CUSTOMTRIBE` asks for the leader, the tribe and the adjective, 23 characters each, written to the civ's names `0x5f5ef0 + 242 c`
at 2, 26 and 50. Its button leads to `CUSTOMTRIBE2`, seven titles of 23 characters at 74 + 24 g. Ours asks in one box after the
other, because our boxes have one field, and the leader's name keeps the box it has.

* The titles are only shown: in a scenario's file the client reads the same seven places.
* A city is named from the list of the leader's row, whatever the people are called (`city_names.rs`).

## Words of the setup line

`people=`, `adjective=` and `titles=`, written only when chosen, coded as `name=` is; `titles=` has seven entries with commas
between them, an empty one for the usual title, and is refused when all are empty. Every other line is byte for byte as it was.
Nothing in the play of a game reads them, so no correction is needed.

Also: `totctl campaign --people --adjective --titles`, and `people`, `adjective`, `titles` of the MCP server's `choices`.

## Not done

* The clients do not remember these names for the next new game, as they remember the leader's.

## Tests

`tribes/tests.rs` `a_people_of_ones_own`; `client/tests.rs` `a_tribe_has_names_of_ones_own`; the choices' test in `mcp.rs`.

## Text for the shared registries

**CHANGELOG**

> **A tribe of one's own** in a new game: "Custom" in the box of the tribes asks what your people are called, what is theirs, and by which title their leader goes under each government.
