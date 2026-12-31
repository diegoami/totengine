# Warnings in time

Number 1 of `later-civs.md`; an addition of ours, 2026-12-31. `crates/engine/src/warnings.rs`, `client/warnings.rs`.

- **How it is known.** The person's own next city pass (`civ_city_phases`) runs on a copy of the world, and what it tells is read off.
  The copy's scripts are quiet and its lots are its own: the game, its checksum and its checkpoint are the same afterwards.
- **What it says**: hunger; stores that this turn will empty; disorder in a city that is calm now; growth that an aqueduct or a sewer
  holds up; an improvement or a wonder that is finished and that the city would go on with. Units and coins are gone on with.
- **Two words on food**, for the rule has two steps: a turn that begins with less than nothing in the stores costs people, whatever
  the city earns by then (`0x4c59b9`). So the warning that helps comes a turn before.
- **What it cannot know**: the others' moves in between, a scenario's scripts, and pollution, which is a matter of lots and is not told.
- **When**: once a turn, when nothing waits for an answer. Up to four cities of a kind have an entry each (five, if there is one more), the others one
  together. The log of messages has them too.
- Only in a person's own game with the option on; not in watched games, and not for programs.

## Checks

`engine::warnings`: thirty passes of The Fall of Rome for its two empires, each foretold and then done, exactly equal. In the client twelve
turns with the others playing (`client/tests/warnings.rs`). Mutations `docs/evidence/mutations/warnings.json` (11).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Warnings in time**, an addition of ours. As your turn begins, the list of events says what the next turn will bring your cities if nothing changes: which runs out of food now, which will starve or fall into disorder, which could grow but for an aqueduct or a sewer, and which finishes something with nothing to build after it. A click leads to the city. The game's own rules are asked, not a guess. "Warn of what the next turn brings the cities" in Game Options turns it off.
