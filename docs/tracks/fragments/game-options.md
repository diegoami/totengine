# Game Options and Graphic Options

Item 4 of [settings-audit.md](../../settings-audit.md), 2026-12-31. `client/options.rs`, `client/moves.rs`, `client/tutorial.rs`.

## The original

*Static*, `civ2.bak`: `@GAMEOPTIONS` (`0x4bb535`) are bits of the word `0x60763a`: `0x10` sound, `0x08` music, `0x4000` always wait at end of turn, `0x2000` autosave, `0x1000` show enemy moves, `0x800` no pause after them, `0x400` fast piece slide, `0x200` instant advice, `0x100` tutorial help, `0x80` mouse, `0x40` Enter closes the city. `@BUILDGRAPHICOPTIONS` (`0x4bb7f6`) are `0x40000` diplomacy screen, `0x80000` Civilopedia for advances, `0x1000000` animated units, `0x2000000` animated terrain.

- **Wait** (`0x4738bf..0x4738e6`): without it the turn ends by itself when a unit has been moved in it and none is left; where no unit could move it waits all the same.
- **Enemy moves** (`0x54f326`, `0x4a9418`): without it only those that go for something of the person's. The pause (`0x55012d`, `0x572616`) is left out by the second option or while Shift is held. The third (`0x537f7c`) leaves out the waits between the steps of a slide.
- **Tutorial**: the boxes of `Tutorial.txt`; the places stand in `tutorial.rs`.
- **Instant advice** (`0x4ebea3`, `0x4a0b9d`): the box for production opens with the Military and the Domestic Advisor beside it, each with an item (`0x47e26b`) and words of `Advice.txt`; the one for research with the Science Advisor.

## Here

- The box has the original's rows in its order and words, and the framed row tells below what it does here. All are the person's, kept beside the saves; none reaches the engine or a save. By default everything is as before: waiting on, the new ones off.
- **Enemy moves**: the others' work goes on item by item, and stops at each foreign unit that stands elsewhere in the person's view than before, or has come into it. The map goes there if need be, its square is framed, the unit slides for 240 ms (60 with "Fast piece slide") and the game rests 250 ms (none with "No pause"). These lengths are ours. The game is the same one as without (`enemy_moves_are_shown_one_after_the_other`). Moves for something of the person's are not told apart when the option is off.
- **Tutorial**: 21 lessons, each once in a game, in the installation's words or short ones of ours. What was told is not kept in a save. Left out: advice on squares for Settlers, on expansion, damage and schisms; and that the original switches the option on for a new game at Chieftain.
- **Civilopedia for Advances**: every advance the person gains opens its page, before the choice of the next.
- **Open**: Instant advice needs the choice `0x47e26b` for a person's city. The engine has it proven for the computers alone (`original_production`, which refuses a person's city), so this is engine work.

## Checks

`client/tests/options.rs`, `client/moves.rs`. Mutations, `-p totui --lib`, filter `options`, for `enemy-moves.json` `client`: `docs/evidence/mutations/game-options.json` (`client/options.rs`), `enemy-moves.json` (`client/moves.rs`), `tutorial.json` (`client/tutorial.rs`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **More Game Options**: let a turn end by itself after the last unit, watch the others' moves in your sight on the map (with or without a pause, slow or fast), lessons for beginners, and the Civilopedia's page for each new advance.
