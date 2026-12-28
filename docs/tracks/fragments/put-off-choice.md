# A choice put off, and the names of ToTPP's grounds

Seen in Caesar's Gallic Wars, 2026-12-28.

- A required choice closed with Escape stops the turn's end: Ctrl+N and "End Player Turn" open it again and the line below says "The turn cannot end yet: choose what to research first." Before, the client asked about movable units and Accept answered "required decision does not match". Another order says "No orders yet: …" and opens nothing. Client policy; the rules are untouched.
- "(Terrain)" stood for every ground past the eleventh, though the Rules name it: the client read eleven names. A `@TERRAIN` of 48 rows has sixteen grounds, three rows each, as the pictures already took it (`Rules::ground_names`). The agent interface has all the names too.
- Checks: `docs/evidence/mutations/put-off.json` (`mod.rs`) and `ground-names.json` (`tips.rs`), both `-p totui --lib`, filter `tests::asking`.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Ending the turn over a choice that is still open** asks for the choice again and says why, and **the grounds that scenarios for ToTPP add** have their names in the panel.
