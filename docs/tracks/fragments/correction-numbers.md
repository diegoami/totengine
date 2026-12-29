# The number of the corrections has 64 bits

`WorldState::corrections` and all that pass it on are `u64` now. The bits 32 to 52 are free; `air::no_two_corrections_share_a_bit` holds every bit below 53, for a recording is JSON, whose numbers some programs read exactly up to 2^53 only.

* A save writes the number as before, as decimal text; every older save reads and writes the same. The world's checksum does not contain it.
* A recording's field `corrections` may be larger than 2^32; from 2^53 on it is refused. What this build does not know is left out, as before.
* A save that asks for a correction this build does not know is refused, not played by the lower half.
* `scripts::has_asked_for` read the number out of the text as 32 bits of its own and would have missed a larger one.
* A new correction takes the next free bit from 4294967296 on, still by asking first.

## Texts for the shared registries

CHANGELOG: nothing for players.
AGENTS.md, where the last free number is named: the next free ones are 2^32 to 2^52.
