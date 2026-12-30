# A scenario's difficulty can be chosen

Asked by the owner, 2026-12-30.

## The original

*Static*, `civ2.bak`: after `SCENARIO` or `SCENARIOLOADED` a scenario's own file asks for the civ and then `DIFFICULTY` (`0x4186d4`), with the file's level (`0x607658`) chosen beforehand (`0x4186ed`); the answer is written there (`0x418742`), and bit `0x100` of `0x60763a` is set for Chieftain and cleared for the others. Then come `GENDER` (`0x418771`) and the name. `BARBARITY` is not asked. The same boxes at `0x437860` and `0x4fae2e` ask the level in the same way and go on with the options of a game for several people (`ADVANCEDMP`), without civ, sex or name.

## Here

- `engine::human::ScenarioStart { all_maps, difficulty }`, for `HumanSession::scenario_begun` and `watch_scenario_begun`. The level is set in the booted world before the first turn's start and the events of the opening turn.
- **Saves**: the word `difficulty=N` at the end of the `setup` line, after `all-maps`, and the same in the order log. It is written only for another level than the file's; naming the file's own is no choice. So every other save, recording and checksum stays byte for byte, and an older build refuses the new ones ("invalid scenario setup"). It is no played input: a played input comes after the first turn's start and `SCENARIOLOADED`, which go by the level already.
- Only a scenario's own file can be begun at another level; a saved game is refused.
- **Clients**: "Difficulty" beside "You play" in the start box, in the words of `@DIFFICULTY`. The author's levels, which are other files, are "Its author's level" in the options, with the difficulty below it. Watching has it too, and `--watch=FILE --difficulty=0..5`. There is no word on the command line to open a scenario for playing.
- **The seat**: `difficulty=0..5` for `seat`, `seat.py`, `hand.py serve`, `judge.py --difficulty`; `hello.difficulty` and the record name the level that is played.
- **Open**: sex and name of the leader in a scenario; the bit `0x100` of `0x60763a`, which this engine does not keep.

## Checks

`human/difficulty_tests.rs`, `client/tests/start_box.rs`, `client/tests/start.rs`, `seat.rs`. Mutations: `docs/evidence/mutations/scenario-difficulty.json` (`crates/engine/src/human.rs`, filter `difficulty_tests`, `-p engine --lib`).
Against the build before it (`bbcccdfc`), without a chosen level: the Fall of Rome and Hannibal, 40 turns each with a save every ten turns, byte for byte the same; four recorded games of the two end on the same boards.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Choose a scenario's difficulty**: the box before a scenario begins has the six levels, with the author's chosen beforehand, for playing and for watching. A save of a game at another level cannot be read by an older ToTEngine; all others are as before.
