# A scenario's difficulty and barbarians can be chosen

Asked by the owner, 2026-12-30.

## The original

*Static*, `civ2.bak`: after `SCENARIO` or `SCENARIOLOADED` a scenario's own file asks for the civ and then `DIFFICULTY` (`0x4186d4`), with the file's level (`0x607658`) chosen beforehand (`0x4186ed`); the answer is written there (`0x418742`), and bit `0x100` of `0x60763a` is set for Chieftain and cleared for the others. Then come `GENDER` (`0x418771`) and the name. `BARBARITY` is asked for a new world alone (`0x415d71`, `0x4f715f`). The same boxes at `0x437860` and `0x4fae2e` ask the level in the same way and go on with the options of a game for several people (`ADVANCEDMP`), without civ, sex or name.

## Here

- **The barbarians' level is an addition of ours**, by the owner's wish of 2026-12-30.
- `engine::human::ScenarioStart { all_maps, difficulty, barbarians }`, for `HumanSession::scenario_begun` and `watch_scenario_begun`. The levels are set in the booted world before the first turn's start and the events of the opening turn. The barbarians' is the low byte of `WorldState::seed_word` (`0x607659`).
- **Saves**: the words `difficulty=N` and `barbarians=N`, in this order, at the end of the `setup` line after `all-maps`, and the same in the order log. Each is written only for another level than the file's; naming the file's own is no choice. So every other save and checksum stays byte for byte, and an older build refuses the new ones ("invalid scenario setup"). They are no played inputs: those come after the first turn's start and `SCENARIOLOADED`, which go by the levels already.
- Only a scenario's own file can be begun at other levels; a saved game is refused.
- **Which settings a game was played with** is always said: `hello` and every record (`difficulty`, `barbarian_level`), the prompt's first line and `s`, `seat.py replay` (on the error stream), `judge.py`, `arena`, `scenario_survey`; in the clients the start box, About This Scenario and the last screen (`client/levels.rs`), with the author's where they are others. Older records name none and mean the file's own.
- **Clients**: two lines beside "You play" in the start box, in the words of `@DIFFICULTY` and `@BARBARITY`. The author's levels, which are other files, are "Its author's level" in the options, with the difficulty below it. Watching has both too, and `--watch=FILE --difficulty=0..5 --barbarians=0..3`. There is no word on the command line to open a scenario for playing.
- **`PlayableDifficulties`** of ToTPP (the lowest bit is Chieftain): the line says of a chosen level whether the author means it too, "What is different here" names them all, and any can be taken. No installed scenario has the row in use.
- **Open**: sex and name of the leader in a scenario; the bit `0x100` of `0x60763a`, which this engine does not keep.

## Checks

`human/difficulty_tests.rs`, `client/tests/start_box.rs`, `client/tests/start.rs`, `seat.rs`. Mutations, filter `difficulty_tests`, `-p engine --lib`: `docs/evidence/mutations/scenario-difficulty.json` (`crates/engine/src/human.rs`).
Against the build before it (`bbcccdfc`), without a choice: the Fall of Rome and Hannibal, 40 turns each with a save every ten turns, byte for byte the same; four recorded games of the two end on the same boards.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Choose a scenario's difficulty and barbarians**: the box before a scenario begins offers both, with the author's levels chosen beforehand, for playing and for watching; the barbarians' is an addition of ours. The game, its last screen and every recorded game say at which levels it was played. A save of a game at other levels cannot be read by an older ToTEngine; all others are as before.
