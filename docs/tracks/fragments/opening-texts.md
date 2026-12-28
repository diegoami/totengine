# A scenario's opening texts, and "more"

Owner, 2026-12-28, by way of the picture of Caesar's Gallic Wars.

- When a scenario begins and the list of events cuts one of the author's texts, all of them come once in one small box, before the first choice that must be made: "May 58 · message 2 of 6", Next [Enter], Back [←], Close [Esc]. It stands beside the list, the map in sight. After that no box opens by itself. A saved game that is loaded has no opening.
- An entry with more words than its three lines ends in "… more"; a click opens the same box at that text, with the author's others of that turn. A text that is too long for the box has several pages: before, its end was left out there.
- Client policy: the original opens a box for each text. With the list off (View menu) each still has its own.
- Checks: `docs/evidence/mutations/reading.json` (`reading.rs`) and `list-more.json` (`watch/list.rs`), both `-p totui --lib`, filter `own_list`. Seen in Caesar's Gallic Wars and Warring States.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **A scenario's opening** can be read in one box, page by page, before the first choice, and an entry of the list that is cut says "more".
