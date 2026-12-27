# The list of events of a watched game

Owner, 2026-12-27, after watching OpenCiv2 play Hannibal: telling who is who comes first when a game is watched; a list of events at the right, as later Civilization games have it, with every name in its owner's colour. OpenCiv2's look is no model for watching, and the plates of the cities stay.

- **`client::watch::list`**: the entries, their drawing, the click and the wheel. The newest is the lowest: the list reads downwards, and a new line always comes at the same place. It keeps 5,000 entries. While the reader is further back, what is new does not move the page.
- **`client::watch::show`** chooses. `entries_of` makes one entry an event; attacks of one civ on another at one place are one entry. `Speed::entries` says how many a round may have (16, 12, 8, 5): cities before wars and treaties, before the fights of the civ followed, before armies and other fights. An entry comes with the scene that shows it (`Beat::List`, `Beat::Decide`), so that the list tells nothing before the picture does.
- Of several attacks, the winner is who lost fewer units, or whoever takes the city in that round. *Client policy.*
- **`Draw::Words`** is a line of several colours for both clients, with a dark edge and a room it never leaves; `style::wrap_parts` breaks it into lines. It is not tied to watching.
- **`Sight::Pact`** (`engine::human::watch`): two civs stand otherwise to each other than before the step, read from the treaty words. It reaches no rule and no random number.
- **M** goes from the list to one line for each scene (as before the list) and to nothing.
- **On the way to a turn** (`watch::jump`) each round brings the entries that the fastest speed would; the way takes no longer for it (Fall of Rome to turn 111, browser client: 30 s, 33 s before; engine run). Going back clears the list, for the game is played anew.
- The menu bar's date is that of the head line: the round being told, not the one the engine has reached.
- Checks: `docs/evidence/mutations/watch-list.json`, `watch-choice.json` (both `-p totui --lib`, filter `watch::tests`, with `CIVTOT_HOME`) and `watch-pact.json` (filter `human::watch`).
- Open: a click on the list while the game runs at the fastest speed can meet the entry that has just moved up; paused or scrolled back it cannot.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **A list of events beside a watched game**: fights, cities, armies, wars, treaties and the scenario's messages, every name in its owner's colour, with a heading for each turn; a click takes the camera there and pauses, the wheel goes back through the game.
