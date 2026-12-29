# ToTPP's extra advances, slices 1 to 4: read, researched, played by the computers, known to scripts (issue 974)

The plan with all that was read in the library: `totpp-advances-plan.md`. What is built:

* **How many**: `Rules::advances`, the row `NumberOfTechs` of `@COSMIC2` from 100 to 253, no more than there are rows. `Rules::advance_slot` knows `X64` and on. A file's 101st row without the row stays unread (The Lost Colony, New World, X-COM), now in the Civilopedia too.
* **The original's saves**: the section `TECH` (`tot_kit::sav`). We write no such saves. Nothing new stands in a checkpoint, a recording or an order.
* **The world**: 32 bytes a civ (`tot_kit::KnownAdvances`) for 13. The fingerprint has the first 13 as ever, the rest only where somebody knows more.
* **The game**: research, goal, exchange, tribute, huts, conquest, a spy's list, civil war, gifts and losses by events, `RECEIVEDTECHNOLOGY`; the computers' scoring and choice, `original-units-1` and our own bots; production by such advances. As in ToTPP a thief's chance finds only the first hundred, though its steps are more, and a new tribe is given 0 to 98 at most.
* **Lua**: `civ.getTech` answers for as many as the game has, and a script may write any of them into the rules, as `X68`. `hasTech`, `giveTech`, `takeTech`, `researching` follow.
* **Correction 17179869184** (`research::MORE_ADVANCES`): new games whose rules have more than 100 advances or name one that there is not. A generated game or campaign with such rules has it from the start: they were refused before.

## A name of no advance

Run natively, with ToTPP's patch and without (`tools/totpp_techs_check.py`): everybody has it (`0x49c820`). So an improvement or an advance that waits for it can be had from the start, and a wonder or a unit that ends with it never ends. A **unit** that waits for it is refused by the original (`0x49ee1a`) and allowed by the library (`0x1001b5b4`); ours does the first with 100 advances, the second with more or where the game follows ToTPP's rules. Before, the computers' scoring refused the whole scenario. Two places still say otherwise: the Civilopedia calls such an improvement one that cannot be built, and our own bots build no such unit.

## Evidence

* `docs/evidence/totpp-techs.json`: the names, who knows what, the unknown name, and the section as the library writes it, for eight values of the row.
* `crates/engine/tests/fixtures/totpp-research-value.txt` (`tools/totpp_research_check.py`): worth and choice in 42 contexts with 101, 160 and 253 advances by the original's routines with the library's patch, 7,196 values. All equal.
* `crates/engine/tests/more_advances_install.rs`: 320 rounds with the installed rules made longer; both kinds of computers learn beyond the hundredth, and the game repeats.
* **Not tried**: a real scenario with such rules. None is here; Colonialism is the only one known. The talks with more than 100 advances were not run natively.
* Mutations: `more-advances.json` (`crates/engine/src/research.rs`, filter `advance_tests`): 7; `more-advances-save.json` (`crates/tot-kit/src/sav.rs`, `-p tot-kit --lib`, filter `further`): 3.

## Texts for the shared registries

CHANGELOG: **More than 100 advances.** Scenarios made for ToTPP with up to 253 advances can be played, by you and by the computer players. An advance that a scenario's rules misspell no longer keeps the computers from playing it.
docs/evidence/README.md: `totpp-techs.json` (`tools/totpp_techs_check.py`): ToTPP's further advances and the original's answer to an unknown one. `totpp-research-value.txt` (`tools/totpp_research_check.py`): the worth of an advance with up to 253 of them.
Changed pinned files: `crates/tot-kit/src/sav.rs`, `crates/engine/src/effects.rs`, `crates/engine/src/turn.rs`, `crates/engine/src/player.rs`, `crates/engine/src/human.rs`, `crates/engine/src/lib.rs`, `crates/tot-kit/src/rules.rs`, `crates/engine/src/movement.rs`.
