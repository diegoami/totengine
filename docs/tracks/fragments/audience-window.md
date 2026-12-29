# An audience that the person asks for: both clients, part (a)

By the owner's word of 2026-12-29, on the engine of [audience.md](audience.md).

- F3 has "Send Emissary" for every civ that would hear one (`HumanSession::audience`). Where the opponents have no such talks (scenarios, the older opponents) the window says so, and "Offer Peace" stands there in a war as before.
- One box for the menu and its lists (`client/audience.rs`): what was said stands above, the treasury as the talk stands, then the lines that apply in the installation's words (`DIPLOMACYMENU`, `GIFTMENU`, `TECHGIFT`, `TECHGIFT2`, `MONEYGIFT`, `MILITARYSOURCE`), else in ours. A click or Enter says a line. The first, "never mind" or goodbye, has the focus, and Esc says it.
- Cities are shown with how many of one's units stand there, units with "veteran", and all of the gold is called so. More than ten lines have pages.
- What the civ asks in between is the emissary's box as before. The last thing said is shown when the talk is over, then the minister again.
- The Game menu saves and loads during a talk, as with an emissary.
- Room for part (b): line 7 and the choice of a civ need a row in `open_audience` and nothing else.
- Tests: `client/tests/audience.rs`; mutations `docs/evidence/mutations/audience-window.json` (`crates/totui/src/client/audience.rs`, `-p totui --lib`, filter `audience`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Send an emissary of your own**: in a game against the original's opponents the Foreign Minister (F3) sends an emissary: ask for peace, an alliance, tribute or the withdrawal of troops, or give gold, knowledge and units.
