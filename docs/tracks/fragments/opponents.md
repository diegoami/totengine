# Choosing the opponents (slice 3 of `new-game-choices-plan.md`)

"Select Computer Opponents", the third of the original's custom features, stands under the barbarians with the others. With it on, a
box for each opponent follows the box of the city style.

## The original (*static*)

* `0x417258` draws the slots, `0x4172e8..0x4174a8` asks for each slot in play but the player's: "Select Opponent #n", Random, and
  the leaders of that colour as "people (the man's name)". Who backs out is led back to his own tribe.
* The choice goes into `0x5d5718 + civ`; the start of a civ (`0x488fd9..0x489044`) draws its leader all the same, puts the chosen one
  in his place, and then draws whether it is a man or a woman. Ours does the same, so the other opponents stay who they were.

## Word of the setup line

`rivals=9,-,14`: a leader's number for each opponent by its slot, `-` for the lot, up to the last that is chosen. Refused: none chosen, more
than there are, a leader of another slot. Written only when somebody is chosen; no correction is needed.

Also: `totctl campaign --opponents 9,-,14`, and `opponents` of the MCP server's `choices`.

## Not done

* A civ that is born again later draws its leader, as in the original.
* The choice is not remembered for the next game.

## Tests

`tribes/tests.rs` `opponents_are_chosen_for_their_slots`; `client/tests.rs` `a_game_has_the_opponents_that_are_chosen`; the choices' test
in `mcp.rs`; mutations `docs/evidence/mutations/opponents.json`.

## Text for the shared registries

**CHANGELOG**

> **Choose your opponents** in a new game: turn on "Select Computer Opponents" under the barbarians, and for each opponent you choose one of its three tribes or Random.
