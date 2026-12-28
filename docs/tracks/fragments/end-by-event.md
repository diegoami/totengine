# How an end by an event looks

Owner, by way of the coordinating session, 2026-12-28. Before, a person saw one line in the list and "Game over: scenario event".

- Where an event (`ENDGAME`) or a script ends the game, a screen "The end of the scenario" opens once, after all texts, and in a watched game after all is told: the author's words that stand right before the `ENDGAME` first, then the date, the objectives and the points.
- A verdict by the objectives stands there only where the author asks for the original's closing screens (`endscreens=yes`): without them the original gives none, and a game that its author calls won could look lost. Nothing of ours says who has won.
- Of a long text the end is shown, for there the author says how it went; the list has all of it.
- Checks: `docs/evidence/mutations/event-end.json` (`result.rs`, `-p totui --lib`, filter `event`). Seen: `road-seed41.orders`, Hannibal, turn 64, in the desktop client; a private copy that ends on turn 2, played in the browser.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **When a scenario's author ends the game**, a screen has the author's last words, the objectives and the points.
