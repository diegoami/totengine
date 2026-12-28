# One title line, and the menus' words

Owner, 2026-12-27.

- The line at the right end of the menu bar: "ROMFALL · West Romans: May 430, turn 1 of 111"; in a watched game the scenario's name and the date that is told. What does not fit goes in this order: how many turns, a leader's name, the scenario's, the turn, the date; the tribe is never cut (#567).
- The entries have the words and the underlined letters of Test of Time's `Menu.txt` where it has them (static, the installed file); others are ours: New Game, Open Scenario, Inspect, Settings, Keys, Cities, the list of events, Full Screen, Research, Messages. The order was right already. The lines between kinds of entries are client policy: the file has none.
- An underlined letter picks its entry while the menu is open. In Orders the keys keep their meaning, for F and P stand for two orders each, by the unit.
- Checks: `docs/evidence/mutations/menus.json` (`chrome.rs`, `-p totui --lib`, filters `tests::marks` and `a_long_name_leaves`: run with `tests::`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **One title line** says whose game it is, the date and the turn of how many, and **the menus** have Test of Time's own words, with lines between kinds of entries and underlined letters that work.
