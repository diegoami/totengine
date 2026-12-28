# Who is who on a person's own map

Owner, 2026-12-27: telling who is who comes first, in a person's own game as in a watched one.

- **`client::marks`** draws the cities and units of a person's game: the city over its garrison (as the original does; before, units hid their city and its name), a size box, a plate in the owner's colour, and a shield with the letter of the orders, the health and a second shield for a stack.
- One colour for a civ: that of a watched game (`watch::draw::color`), on the map, the overview and in the list of events. Before, the West Romans were yellow when played and red when watched. On the dark overview the barbarians' black is light grey.
- `display_units` leaves out the units in cities but the active one, so what is drawn and what a click finds stay the same. The city window and the band's keys reach the others.
- The number after an own city's name counts the person's own units there; of others' cities nothing is said.
- The letters are those of the Rules' `@ORDERS`, by the order's number (1 Fortify to 10 Build Airbase, Go To the twelfth row); `*` is `0x535fc3`. Another civ's orders are not known, so its shield has no letter.
- Checks: `docs/evidence/mutations/marks.json` and `marks-units.json` (`selection.rs`), `-p totui --lib`, filter `tests::marks`.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Who is who on your own map**: cities stand over their garrisons with their size and a plate in their owner's colour, units bear a shield with orders, health and stack, and a civilization has the same colour everywhere.
