# Who plays whom in a game a person plays

Asked by the owner, 2026-12-31. What was decided for each place that asked for the one policy, and the checks:
[the evidence note](../../evidence/seats-in-play.md).

- Engine: `HumanSession::{scenario_begun, seats, player_of, sheet_mark, moving}`, `LineUp::{against, summary}`.
- Client: the page of the start box (`client/seats.rs`) serves playing and watching. The person's seat says "you"; given to a bot
  as well, the scenario is watched. Kept for each file in the setup memory (`scenario_seats`, at most 50).
- Command line: `--play=FILE`, `--as=CIV`, with `--bots` and the levels.
- Records: `policy` is a line-up, `characters` the mark of the characters' settings.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Choose who plays whom in a scenario you play**: each of the others can have its own computer player: the original's AI, one of
  ToTEngine's two, or a character of ours where there is one, as Carthage in Hannibal against you as Rome. The start box and the
  Foreign Minister say who plays whom, saved and recorded games keep it, and `--play=FILE` begins such a game from the command line.
