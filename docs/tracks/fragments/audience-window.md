# An audience that the person asks for: both clients

By the owner's word of 2026-12-29, on the engine of [audience.md](audience.md).

- F3 has "Send Emissary" for every civ that would hear one (`HumanSession::audience`). Where the opponents have no such talks (scenarios, the older opponents) the window says so, and "Offer Peace" stands there in a war as before.
- One box for the menu and its lists (`client/audience.rs`): what was said stands above, the treasury as the talk stands, then the lines that apply in the installation's words (`DIPLOMACYMENU`, `GIFTMENU`, `TECHGIFT`, `TECHGIFT2`, `MONEYGIFT`, `MILITARYSOURCE`), else in ours. A click or Enter says a line. The first, "never mind" or goodbye, has the focus, and Esc says it.
- Cities are shown with how many of one's units stand there, units with "veteran", and all of the gold is called so. More than ten lines have pages.
- What the civ asks in between is the emissary's box as before. The last thing said is shown when the talk is over, then the minister again.
- The Game menu saves and loads during a talk, as with an emissary.
- Proposals (`FAVORMENU`): an exchange of knowledge, or a war against another civ (`MUSTATTACK`). Beside each civ stands how one stands to it, or "not met"; that is ours. The box's third line, the exchange of maps, is not shown.
- `NOEXCHANGEWONDER` is in our words, because which wonder it is about is not told.
- The reader of the installation's boxes takes `@width-320`, a slip in `PERHAPSSECRET0` and `1`; until then they had our words.
- Tests: `client/tests/audience.rs`; mutations `docs/evidence/mutations/audience-window.json` (`crates/totui/src/client/audience.rs`, `-p totui --lib`, filter `audience`) and `audience-words.json` (`client/emissary.rs`, the same).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Send an emissary of your own**: in a game against the original's opponents the Foreign Minister (F3) sends an emissary: ask for peace, an alliance, tribute or the withdrawal of troops, give gold, knowledge and units, exchange knowledge, or pay for a war against another.
