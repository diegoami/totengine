# Small boxes for questions

Owner, 2026-12-27: no invasive boxes; a box only where the person is asked.

- **`client::asking`** draws the boxes of one question or one message (retire, a long Go To, ransom, emissary, every confirmation, purchase, sale, revolution, new game, quit, notices): as large as their words, 540 wide, at the first corner of the map that leaves the place in question in sight, in the middle over the city window and before a game. Names stand in their owners' colours. Lists, reports and forms keep their window.
- A message has one answer; Esc closes it as well.
- "Save pending choice" and "Load checkpoint" have left these boxes: over a ransom, an emissary's question and a long Go To the Game menu opens, with Save Game and Load Game only. The windows for research, a city's name, government, rates and talks keep their two buttons.
- Checks: `docs/evidence/mutations/asking.json` (`-p totui --lib`, filter `tests::`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Questions stand in small boxes** at a corner of the map, clear of the unit or city they are about, with the answers right below; the Game menu saves and loads over a question that must be answered.
