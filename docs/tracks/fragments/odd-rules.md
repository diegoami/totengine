# What the original's AI could not read (correction 34359738368, 2^35, `odd_rules::ODD_RULES`)

The owner's survey of 196 scenarios counted `unported` with `original-units-1` in five. Each has one cause.

| Scenario | Cause | Mended by | How it is known |
|---|---|---|---|
| Mafia | `@COSMIC` says 0 for the road steps; no city chose anything, and everybody's roads were those of 3 | the first thirty rows stay within the bounds of the original's reader, `0x412a2c`; 0 is 1 | native: 142 files of 30 rows. ToTPP's patches for movement leave the reader and its bounds as they are |
| Warring States | units of the kinds 129 to 188; one alive stopped every city | they are counted among a civ's units; no city builds them | ToTPP's limit, static |
| Napoleon I | 20 moves of 12 parts are 240, read as a signed byte | a byte without a sign, and at most as many whole moves as 255 parts hold | native: the original divides by zero there; ToTPP's library changes the read (`0x485bb9`) and the product (`0x1001849c`) |
| Frederick the Great | land units with the role of a transport; when their Go To is broken off (`0x518492`) the original goes on at `0x5125a8`, which sends all but ships on to `0x515af3` | the same | native: 258 whole turns of the unit AI |
| Battle of Italy | not to be had here (forum only) | see below | |

After it all four count 0. New games whose Rules have one of the cases ask for the correction; all others keep their checksums, and older saves and recordings play as before.

**Row 17, communism's palace distance.** The Rules that come with the game say 0, and the original reads 1. The correction keeps that bound too, but a game does not ask for it on account of this row alone, or every game would. The difference is 3 in 140 of a communist city's trade and shields, rounded down: nothing below 47. New generated games have it by another correction (`new-game-as-original.md`).

**Other rows that change play** where files are out of bounds: 30 rows of food in Napoleon I and Vietnam are 20; the riot factor 8 in El Aurens is 10; 10 free units under Fundamentalism in most of the older scenarios are 8. The tech paradigm of a scenario comes from its file, not from this row.

## The survey

`scenario_survey` opens a scenario on all its maps, as the clients do, and names what it counts (`unported_kinds`: names and numbers of our own code). Of the fourteen it had reported as refused, the ten that are to be had were played by the original's AI, with 0 missing: El Aurens v2, Midgard, Necrociv, Dracula, Time Threat (both), Vietnam, Iwo Jima, Kyokujitsu (both). Dalek Tyranny and Mordor (both) are not here.

**For Battle of Italy**, on the owner's computer: `cargo run --release -p totui --example scenario_survey -- FILE original-units-1 100`, and the `unported_kinds` of its line.

## Open

* Communism's palace distance of 1 for every ordinary game (row 17, above): it goes along with the next correction that every ordinary game asks for (decided 2026-12-30).
* The clients' preview of a way over several turns (`client/paths.rs`) does not know that 255 parts are the most; it matters for a type of more than 21 moves at 12 parts.

## Texts for the shared registries

**CHANGELOG**

> The original's AI plays Mafia, Warring States, Napoleon I and Frederick the Great as it should: its cities stood still or units lost their turn. Numbers in a scenario's Rules that the original does not accept are read as the original reads them, for roads, food and the like, in new games.

**AGENTS.md**, bits of `corrections`: 34359738368 is `odd_rules::ODD_RULES`.

**docs/evidence/README.md**

> [`odd-rules.json`](odd-rules.json) and [`odd-rules-vectors.txt`](odd-rules-vectors.txt) (`tools/odd_rules_check.py`): the reader of `@COSMIC` with its bounds, and a unit's moves in the price of the production chooser, with and without ToTPP's patches; replayed by the tests of `odd_rules`.
> [`ai-porter-whole.json`](ai-porter-whole.json) and [`ai-porter-whole-vectors.txt`](ai-porter-whole-vectors.txt) (`tools/ai_porter_whole_check.py`): 258 whole turns of land units with the role of a transport; replayed by `native_porter_whole`.

**docs/evidence/mutations/README.md** (under `crates/engine/src/`)

> `odd-rules.json` (`odd_rules.rs`, filter `odd_rules`): 14. `odd-rules-porter.json` (`native_ai/run.rs`, `native_porter`): 3. `odd-rules-kinds.json` (`native_ai/production/inputs.rs`, `kinds_past`): 5. `odd-rules-session.json` (`player.rs`, `a_road_multiplier`): 2. `odd-rules-movement.json` (`movement.rs`, `a_road_multiplier` and `kinds_past`): 2. `odd-rules-parts.json` (`file_sets.rs`, `odd_rules_of`): 1.

**Changed expectations**: the numbers of the corrections that a new game asks for grow by 34359738368 in four tests of `human/tests.rs` and one of `native_ai/tests/scenarios.rs`, for the rows of our fixture are out of bounds. The games of `person_against_ai.rs` and of `human/ship_tests.rs` leave the correction out: their seeds were found without it.
