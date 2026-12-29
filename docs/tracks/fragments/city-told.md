# What the cities say of their turn, and names in the reports

By the coordinating session's order, 2026-12-28: lines 1 and 4 of `docs/screens.md`. A city in disorder was heard and never read.

- `engine::city_told::CityTold`: disorder (each turn that it lasts) and order restored, "we love the king" day begun and over, stores empty (a unit, people or the food route lost), stores low, growth stopped by a missing building, a unit that has no support, an improvement sold. The conditions are the original's; the addresses stand in the code. For a person's cities alone, no rule, no order log, no word in a saved game: a replay says it again.
- Words: the installation's `Game.txt`, else our own. The list has each with its city to click. With the list off a box has disorder, hunger, units lost and sales, at most six lines; the rest is among the messages.
- F7 has every wonder of the world with its city and civ, also lost ones, as in the original. F8, F9 and F11 have the civs' names.
- Not here: production orders upgraded (`UPGRADED`) and the switches of "City Report Options" (step 7 of `docs/screens.md`). The original's own "Expired" beside a wonder in F7 is not shown.
- Tests: `client/tests/told.rs`, `human/tests.rs`, `city_told.rs`; mutations `docs/evidence/mutations/city-told.json` (`crates/engine/src/city_phase.rs`, `-p engine --lib`, filter `a_city_says`) and `city-told-words.json` (`crates/totui/src/client/news.rs`, `-p totui --lib`, filter `told`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Your cities speak up**: disorder and order restored, celebrations, hunger, low stores, growth that waits for an Aqueduct, units without support and improvements sold for want of money stand in the list of events, in the original's words, each with its city to click.
- **Reports with names**: the top cities, the score and the demographics name the civilizations, and F7 lists all wonders of the world, the lost ones too.
