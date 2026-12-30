# The leader of a scenario: a man or a woman, and the name

Asked by the owner, 2026-12-30.

## The original

*Static*, `civ2.bak`, after the difficulty: `GENDER` (`0x418771`) with the gender of the civ's leader row chosen beforehand (`0x606f4c`; a file keeps it with the rows). The answer goes to that row and to the bit `0x200` of the civ's word `0x5f68a0` (`0x418814..0x4188c0`). The titles of the row are set anew from those of the governments (`0x6069f0`, `0x4188c8..0x418963`), so a scenario's person has the title of `@GOVERNMENTS`, not one of `@LEADERS`. `NAME` (`0x418993`) then takes up to 23 characters, with the file's name in the field whatever the sex; going back from either leads to the difficulty.
*Checked*: in the 23 installed `.scn` files the bit and the row's gender are the same for all 161 civs, 6 of them women. So the bit alone is read.

## Here

- `engine::human::ScenarioStart { woman, leader }`, `engine::human::filed_leader`. Both are set in the booted world, like the levels.
- **Saves**: `woman=0` or `1` and `leader=NAME` (percent-coded as in a new game's setup) at the end of the `setup` line, after `barbarians=N`, and in the order log; each only where it is not the file's. An older build refuses such a save.
- **Clients** (`client/leader.rs`): under "You play" a button, "as Hannibal (male)", opens a page of the start box with the name, the two sexes in the words of `@GENDER`, and what the leader will be called. Esc leaves everything as it was. Another side has its own leader. Watching asks nothing: nobody leads.
- The heads of the reports and of the Science advisor name the ruler by title and name, in scenarios and in games with tribes: with the people, without them, or the people alone, as there is room.
- The seat and the records have neither, by the owner's order: such a game has the file's leader.
- With it: choosing all maps or the first alone no longer loses the levels chosen before it.

## Checks

`human/difficulty_tests.rs`, `client/tests/start_box.rs`. Mutations, filter `difficulty_tests`, `-p engine --lib`: `docs/evidence/mutations/scenario-leader.json` (`crates/engine/src/human.rs`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Lead a scenario under your own name**: before a scenario begins you choose your leader's name and whether a man or a woman, as in the original; the ruler's title goes with it, and the reports name both.
