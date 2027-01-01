# The standard AI as a base, and the page of facts

## For CHANGELOG.md

- `tools/player/why_lost.py` makes a page of facts from games that the standard AI plays by itself: points by turn, which objectives were lost to whom and how
  they were held, which were never attacked, idle soldiers, unused gold ([why-lost.md](docs/play/why-lost.md)).

## For the Makefile

- `tools/player/why_lost.py` in the list of `py_compile`.

## Pinned files changed

- none for the page of facts: `crates/engine/src/victory.rs` (new `city_objectives`) and `crates/engine/src/human/watch.rs` (`Standing::of` is public) only give out more.
