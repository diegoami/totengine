# The Civilopedia

Finding 17 of the comparison with OpenCiv2. `client/pedia.rs`, `client/facts.rs`, 2026-12-31.

## The original

*Static*, `civ2.bak`: the pages are `0x52c3dd` (advances), `0x56555d` (units), `0x5546fd` (improvements), `0x4cfd4a` (grounds). They
stand on a stone tiled from a square of 64 pixels (`0x4ce789`), not on a dark picture like the reports.

## Here

- A line of a page is made of words and of things (`facts::Bit`). A thing that has a page is a link with its picture; one that the
  lists leave out, as an advance that nobody can learn, is a word.
- Following a link keeps the page one comes from, so Enter and Esc go back step by step, to the box from which the Civilopedia was
  opened, and the frame stands on the link again.
- New lines: until when a unit is built (field `until` of `@UNITS`), where it goes and what its role does, and what an advance ends.
  The abilities are those of `PEDIAUNITFACTS`; without an installation they have words of ours.
- The list has three columns of 14. The alphabet leaves out "The" and takes numbers by their size. The order chosen is not kept
  when the client closes.
- The menu has the seven parts of `Menu.txt` `@PEDIA`, each opening there. A part with nothing in it is greyed and says why.
- In the list a picture is scaled by the part of its cell that is drawn, for a unit's cell is mostly empty.
- Behind it lies the resource 90 of `Tiles.dll`, a dark rosette. That is our choice, for light letters as in the reports.
- The names within the installation's long texts are no links.

## Checks

`client/tests/pedia.rs`: links by click and key and back, the two orders, and all 180 pages of The Fall of Rome with their pictures
and links inside the window.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The Civilopedia has pictures and links.** Every page shows its unit, improvement, wonder, advance or ground from your installation. What a thing needs, allows, replaces or becomes are links, by click or by Tab and Enter, and Esc comes back page by page. A unit's page says what it can do and until when it is built. The window is as wide as the reports, with 42 names at once instead of 12, in alphabetical order or as in the rules (O).
