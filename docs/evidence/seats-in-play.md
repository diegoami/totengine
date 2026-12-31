# Who plays whom in a scenario a person plays

Engine policy and client work, asked for by the owner on 2026-12-31 ("Add it to played games"). Nothing here is a finding about the
original: to it a civ is a computer's or a person's. No AI's judgement, no rule and no correction bit was changed.

`HumanSession::scenario_begun` takes a policy for all or an `engine::lineup::LineUp`. The person's own seat has no player. In the
line-up it counts as the rule of the others (`LineUp::against`), so a line-up in which only it was different is alike, and is
written `policy original-units-1` as before.

## Every place that asked for the one policy

| Place | Before | Now |
| --- | --- | --- |
| Seating the players, `human.rs` `with_game` | one policy for all | each civ's own (`LineUp::of`) |
| Plans from the scenario's file, `take_over_plans` | with `original-units-1` | if the original's AI or a character plays any seat. The plans of the others' civs are read and have no reader |
| The unit table's end (`end_unit_table`), a scenario begun without its plans | with `original-units-1` | the same condition |
| Which civs the ported AI owns (`NativeAi::civs`, `others`) | all but the person | `others_play` before the first move, as in watched games: such a civ gets its tables once a turn, its treaties grow older, its attack ends a peace |
| Hannibal's character | watched: counted as the original's, though its army is ours | in a person's game counted as ours, for it would neither age its treaties nor renew its tables. Watched games stay as they were. Arena, 20 games, seeds 7000 to 7019: Carthage won all 20 with either |
| Emissaries of a meeting, `relations.rs` `talk` | every computer civ comes | only the original's (and the characters on it); one of ours is met without a word, as in a game of its policy alone |
| Demands and an ally's call for help, `parley.rs` `await_talk` | every computer civ | the same |
| Sending an emissary, `dispatch.rs` `audience` | the session's policy | the civ's own: in a mixed scenario the original's players receive emissaries, unless its author forbids the talk, and ours do not. F3 says which it is |
| Peace talks a person offers | any civ at war | unchanged |
| Moods, `mood_towards` | every computer civ | none for a civ of ours: its AI goes by none |
| News of the others' moves, `reports_moves` | with `original-units-1` | of all civs, if the original's AI plays any; without it none, as before |
| Ransom of a barbarian leader, the barbarians' own moves | not by policy | unchanged |
| Questions before a long move, `long_move_question` | about the person's own units | unchanged |
| The correction for whole talks, `may_correct` | with `original-units-1` | if the original's AI or a character plays any seat; asked once for the game |
| Players seated anew after the corrections, `seat_players_anew` | the one policy | each civ's own |
| A civ born of a civil war, a new tribe, `adopt_new_civ` | the one policy | the player chosen for its slot. In a character's slot it is the AI the character ran on, without its settings: the original's, for Carthage `builtin-2` |
| Computer spaceships, city production, research, purchases | the civ's bit | unchanged: they already asked per civ |
| `builtin-1` cannot read the Rules | the client falls back to `ai-v1` for all | the same, and such a scenario has no page: the original's AI needs `builtin-1` too |
| Several maps, `player_in` | `builtin-1` and `builtin-2` with a player for each joined map | unchanged, for each seat |
| A world of one's own, `generated_with_policy` | `character-1` and `builtin-2` refused | the same, now said as "only in scenarios" |
| Saves, `checkpoint.rs` | `policy NAME` | `policy LINE-UP` and, with a character, ` sheet MARK`; alike as before. An unknown word or another mark is refused in words |
| Initializer of a saved round, `initializer.rs` | the policy's name | the line-up; alike as before |
| Records, `seat.rs`, `tools/player/seat.py` | `policy` | the line-up, and `characters` with the mark |
| Client: moves in one tick | the session's policy | that of the civ that moves |
| Client: why no emissary can be sent (F3) | one sentence for each policy | a third for a mixture |
| Client: "Again" with the opponents of the last game | one policy | the line-up |

The mark is `fnv64` of the settings of the characters that play (`Cast::digest`): a sheet may change for one civ without closing the
games against another.

## Where it is not offered

Where the original's AI cannot play against the chosen seat, the page is not offered, as before; the options say so and why.

## Checks

`human/seats_tests.rs`: Rome against Carthage's character, the Visigoths against West Rome's, two mixtures; each saved in the
middle and gone on with equals the game that was never put aside, checkpoint for checkpoint. `client/tests/seats.rs`,
`client/tests/replay.rs`, `client/tests/start.rs`: the choice, the save, the minister, a record shown to its board, the command line.
Mutations: `docs/evidence/mutations/seats-in-play*.json`.
