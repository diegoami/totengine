# Ships are built by open water only (correction 4398046511104, 2^42, `open_water::SHIPS_ON_THE_SHORE`)

The city window has offered ships by open water only since `open_water.rs`. An order for one was still taken inland: from a
computer player of ours, a recorded game or a program that plays a seat. In new games it is refused.

## The original

* `0x49ed55` says whether a civ can build a unit type in a city. For a type of domain 2 with a city given, it asks two of
  the city's flags and refuses without either: 0x200000 (`0x49effc`) and 0x80 (`0x49f021`).
* Both are set when a city is founded, `0x4331ea..0x43334a`: 0x80 when one of the eight neighbours is the sea, 0x200000 when
  that water has more than one square.
* A city of an original file has the flags. One founded here has the first alone, so the map answers for the second
  (`WorldState::reaches_open_water`; its test compares 2,911 cities of installed scenarios).

**Checked natively:** `0x49ed55` itself was run for the evidence of the original's choices
(`original-production-eligibility-vectors.txt`). In its 131 cases of a ship and a city, the 100 without both flags are all
refused; with both, 11 of 31 are allowed, the rest refused for other reasons. **Static:** when the flags are set, and who asks.

**The original's AI** scores only types that this routine allows, in our port too, so it can want no such ship. The recorded
choices do not show it: neither the 858 from saved games nor the 151 prepared ones hold any ship, by the water or inland.

**A ship under way inland** (static): the city's own production step (`0x4c6210`) does not ask, so it is finished. The routine
is asked when a city is founded (`0x432810`), handed over (`0x4b98db`) and taken (`0x53c765`), by the list of a person
(`0x4ec239`) and by the AI's choice (`0x47e26b`). Ours does the same for the list, the choice, the capture and the step.
Compared by reading, not checked: founding and handing over.

## Where it holds

`WorldState::can_build_by_rules` asks it. So it holds for orders, for what a captured city goes on with, and for what a
scenario's scripts are told the rules allow; a script may still allow more, as before. The original's AI has asked its own
copy of the two flags all along (`original_production/state.rs`).
Something that a city builds already when a scenario begins is left alone.

Games and records without the bit take the order as they did.

## Tests

`open_water::tests::a_lake_of_one_square_is_no_open_water`: the order inland, beside one square and beside two, with the bit
and without; a ship under way is finished.

## Texts for the shared registries

**CHANGELOG**

> A city that does not lie by open water builds no ships, whoever orders them, as in the original.

**AGENTS.md**, bits of `corrections`: 4398046511104 is `open_water::SHIPS_ON_THE_SHORE`; the next free one is 8796093022208
(2^43).

**docs/evidence/mutations/README.md**

> | `ships-on-the-shore.json` | `crates/engine/src/open_water.rs` | `open_water` | 3 |
