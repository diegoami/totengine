# Ships are built by open water only (correction 2199023255552, 2^41, `open_water::SHIPS_ON_THE_SHORE`)

The city window has offered ships by open water only since `open_water.rs`. An order for one was still taken inland: from a
computer player of ours, a recorded game or a program that plays a seat. In new games it is refused.

## The original (static reading, no native run)

* `0x49ed55` says whether a civ can build a unit type in a city. For a type of domain 2 with a city given, it asks two of
  the city's flags and refuses without either: 0x200000 (`0x49effc`) and 0x80 (`0x49f021`).
* Both are set when a city is founded, `0x4331ea..0x43334a`: 0x80 when one of the eight neighbours is the sea, 0x200000 when
  that water has more than one square.
* A city of an original file has the flags. One founded here has the first alone, so the map answers for the second
  (`WorldState::reaches_open_water`; its test compares 2,911 cities of installed scenarios).

## Where it holds

`WorldState::can_build_by_rules` asks it. So it holds for orders, for what a captured city goes on with, and for what a
scenario's scripts are told the rules allow; a script may still allow more, as before. The original's AI has asked its own
copy of the two flags all along (`original_production/state.rs`).
Something that a city builds already when a scenario begins is left alone.

Games and records without the bit take the order as they did.

## Tests

`open_water::tests::a_lake_of_one_square_is_no_open_water`: the order inland, beside one square and beside two, with the bit
and without.

## Texts for the shared registries

**CHANGELOG**

> A city that does not lie by open water builds no ships, whoever orders them, as in the original.

**AGENTS.md**, bits of `corrections`: 2199023255552 is `open_water::SHIPS_ON_THE_SHORE`; the next free one is 4398046511104
(2^42).

**docs/evidence/mutations/README.md**

> | `ships-on-the-shore.json` | `crates/engine/src/open_water.rs` | `open_water` | 3 |
