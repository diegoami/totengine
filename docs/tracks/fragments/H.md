# Track H fragment: ending a game (#97, without the spaceship)

## Slice 1: decode (unpatched `civ2.bak`; read from the disassembly, not executed)

Words used below: `0x607640` scenario/option word (bit 2 game over, bit `0x20` final score already recorded, bits 4/8
the two game-length options, bit `0x80` scenario), `0x607638` options (bit `0x100` no restart of destroyed civs),
`0x607648` turn, `0x60764a` year, `0x607658` difficulty, `0x607659` barbarian level, `0x60765a` civs in play,
`0x60765b` humans, `0x60765d` opposing civs at the start, `0x607664` turns of peace, `0x5f46f4` end reason.

### End reasons (`0x5f46f4`) and their setters

| Reason | Meaning | Setter |
| --- | --- | --- |
| 1 / 2 | a spaceship arrived (own / other) | `0x4702fc` at `0x470762`/`0x470771` (out of scope, not ported) |
| 3 | conquest: fewer than two civs left | `0x488499` at `0x489955` (also sets bit 2 of `0x607640`) |
| 4 | the human civ was destroyed | `0x48bb52` at `0x48c00a`, `0x4d1f1b` (event) at `0x4d1ff3` |
| 5 | date limit | `0x473e70` (sets bit 2) |
| 6 | scenario ENDGAME event | `0x575570` (sets bit 2) |

`0x475d1f`/`0x56371f` also write 1 when no civ at all is alive in the turn rotation (not reachable while the
barbarians are in the rotation).

### Destruction and restart (`0x48bb52(civ, killer)`)

Answers 0 (not destroyed) for civ 0, for a civ that owns any live city, and for a civ with a live unit whose role byte
(`0x5f4712 + 40*type`) is 5 (Settlers). Otherwise the civ is destroyed: the DESTROYED notice, every unit removed, then
the new-civ initializer `0x488499` for the same slot (the restart by a new tribe, `engine::new_civ`). A human civ leaves
`0x488499` at once (turn != 0). A computer civ is **removed for good** only when the leader roll or the start search
fails, when `0x607638 & 0x100` and turn != 0, or when `350 - 35*difficulty < turn` (`finish_civ`); only then are the
civs 1..7 counted, and fewer than two ends the game with reason 3. So conquest is not "no enemy left" but "no enemy
left and none can restart". Callers: capture `0x53ed67`, city lost to starvation `0x4c6abb`, the last settler unit
`0x56ac98`, events `0x4d2b87`, combat `0x544881`/`0x547f4e` and others.

### Date limit (`0x473e70`), run once per round after the new-turn step `0x4702fc`

Order of tests: nothing when `0x607640 & 2` or a reason is already set. Scenario (`0x607640 & 0x80`) with a turn limit
`0x5f5ea8 != 0`: at turn == limit - 5 the SCENARIOENDS warning, at turn == limit the SCENARIOEND box, bit 2, reason 5.
Otherwise: year == 2000 gives the PLANRETIRE warning, year == 2020 the DORETIRE box, bit 2, reason 5. Both are equality
tests.

### What follows (`0x4740f9`, after each civ's turn `0x474e14` and after the new round `0x4743ed`)

1. Per reason: 1/2 the spaceship screen `0x45d360`; 3 the victory video `0x4f3ec2`; 4 `0x45c870`; 5 the SCORE text
   `0x4f304b`; 6 nothing.
2. The power graph `0x428681`; unless `0x607640 & 0x20`: the score window `0x42c741`, the rating window `0x42cbfa`,
   the hall of fame `0x42da0c`.
3. Single player only: reason 4 ends the program's game without a question. Reasons 1, 2, 3, 6, and 5 **with year
   2020**, ask KEEPPLAYING (first answer "No" quits). Reason 5 at any other year (a scenario turn limit) asks nothing
   and play goes on. Then bit `0x20` is set ("no further score"). The reason word is cleared.

So play may continue after conquest, the 2020 limit, a scenario ENDGAME and a scenario turn limit. After KEEPPLAYING no
further date end happens (bit 2), and no further score is recorded (bit `0x20`).

Without a human: `0x473e70` and the conquest count run the same (bit 2 is set), single-player dialogs do not apply
(`HOTHUMANSDEAD` is a multiplayer path).

### Retirement (`0x4bcebd(1)`; `0x4bcebd(0)` is Quit)

REALLYRETIRE (No / Yes). Yes: `0x4f304b` (SCORE text), `0x428681`, then unless bit `0x20` the three score windows;
in a single-player game the game then ends (no KEEPPLAYING). RETIREDIE/RETIREAI are the multiplayer notices.

### Final score (`0x486a80(civ)`)

Citizens `0x628b9c` = `W1 * sum over own cities (size byte +0x0b + happy byte +0x54 - unhappy byte +0x55)`.
Achievements `0x628b7c` = `W2 *` (wonders among the 28 slots `0x607736` whose city is the civ's).
Spaceship `0x628b80`/`0x628bac` from `0x5519b3` and `0x5f73a4` (not ported; only an arrived ship, flag `0x10`, counts).
Pollution `0x628b78` = `W4 * sum over maps (0x607794[m] - 0x60778c[m])`: polluted tiles less those counted in computer
cities' work areas. The second array is zeroed by `0x46fa3e` every round and refilled only on a map switch, so in a
single-map game it is 0 when the score is taken.
Peace `0x628bb4` = from turn 200: `W5 * clamp(3 * 0x607664, 0, 100)`. `0x607664` goes up by one in `0x4702fc` when the new
turn is >= 200 and is cleared by an attack where neither side is the barbarians (`0x541ee2`).
Future technology `0x628b8c` = `W6 * byte 0x5f68b9` (research count of future advances).
Barbarians `0x628b94` = `25 * 0x607659 - 50`.
Casualties `0x628ba0` = `W8 * sum of the 80 per-type kill counters 0x5f69d0`.
Betrayals `0x628b98` = `W7 * reputation byte 0x5f68c6`.
`W1..W8` are the signed bytes `0x5f5ece..0x5f5ed5`, `@COSMIC` rows of Rules.txt, defaults 1, 20, 1, -10, 1, 5, 0, 0
(`0x412a3c`; `W3` is the spaceship's). Score `0x628bb0` = the sum, floored at 0.

Conquest bonus `0x628ba4`: 0 unless the civs in play without the barbarians are exactly the scored civ. Then
`100 * 0x60765d + 2 * (570 - t) + 400`, t = turn (at least 250 under `0x607638 & 0x100`), then `* 5 / 4` under
`0x607640 & 4` and `* 4 / 5` under `& 8`. **The final score is the larger of bonus and score**, not their sum; the window
labels it "Bonus Score" when the bonus is larger, else "Total Score".

A scenario with objectives (`0x607640 & 0x80` and `0x5f5e50 & 2`) takes another path (`0x486f3b`, objective points and
decisive/marginal thresholds, `0x628b88`). Not ported.

Score window line order (labels read from the install): Citizens, Achievements, Spaceship, Pollution, Peace, future
technology, Barbarians, Casualties, Betrayals, then Total or Bonus Score. Zero lines are left out except Citizens,
Achievements and Barbarians.

Rating window (`0x42c848`..`0x42c919`): `rating = factor * final / 100` with factor 4, 5, 6, 8, 10, 13 for difficulty
0..5; the title is the entry `n` of `@MALEFAME`/`@FEMALEFAME` where `n` is the largest `i` in 1..24 with
`i*i/3 <= rating`, less one (0 when none), at most 23. The hall of fame also stores the population sum `0x42fc04`.

### What the engine does today

- `Phase::Eliminated` is reached when the human has no live unit and no city (`WorldState::living_civs`). The original
  destroys a civ already when it has no city and no Settlers unit.
- A destroyed computer civ is not restarted by a new tribe (only the civil war hosts a new civ), and its other units stay.
- Turns of peace are not tracked. The scenario turn limit `0x5f5ea8` is not parsed (`tot-kit`).

## Slice 2: kernel and probe

`tools/victory_check.py` runs the unpatched `0x486a80`, `0x473e70`, the head of `0x48bb52` and `0x42c848..0x42c91e`
under Unicorn on synthetic worlds (city slot 0 and unit slot 0 live included) and writes
`docs/evidence/victory-vectors.txt` and `victory.json` (1500 score, 500 date, 750 destroyed-civ, 500 rating and 750
after-an-end cases; two runs are byte-identical). `engine::victory` is the port; `native_victory_*` replays every
vector.

Native-checked (executed by the probe): the score parts and the final score as the larger of score and conquest
bonus; the date test with its equality tests at 2000 and 2020; the destroyed test; the rating; and, in `0x4740f9`
for a single player, which end asks to keep playing, the answer, the score windows and bit `0x20`. Read only, not
executed: retirement `0x4bcebd`, the setters of reasons 3 and 4, the unit removal in `0x48bb52` and the peace
counter.

Mutations (`docs/evidence/mutations/victory.json`, 66): all killed. One equivalent left out of the list:
`rating`'s `.unwrap_or(1)` is never taken, since the final score is not negative (`total` is floored at 0) and
`1*1/3 == 0`. The clamp of `difficulty` to 5 only guards an out-of-range byte.

## Slice 3: engine wiring

`engine::victory` keeps the end state in `player::Game`; the world only gets `game_over`, as for a scenario ENDGAME,
whose behaviour is unchanged (no outcome or score is attached to it).

- After every order, round close and session step: a civ with no city and no unit of role 5 that had one before is
  destroyed and its units are removed, computer or human; the human's loss is a defeat, and fewer than two left is a
  conquest.
- After a round close: turns of peace (from turn 200, cleared by an attack between two non-barbarian civs), the
  year-2000 warning, the year-2020 end.
- `Command::Retire` and `Command::KeepPlaying` (checkpoint words `retire`, `keep-playing`; order-log lines
  `Q <turn> <civ> retire|play-on`). Existing checkpoints and logs are unchanged and load as before.
- Keeping play going runs what the end held back, judged by where the end fell and not by its cause: after a round
  close, the barbarians' city pass of a staged round and the human's turn start; after an end inside the human's own
  turn, nothing. The staged barbarian pass has no test of its own (staged sessions need the installed files).
- `HumanView` gains `ending` and `retirement_warning`; `totctl play` prints the outcome; the MCP agent summary gets
  an `ending` object.

Differences from the original, by choice or not ported:

- **Gap, closed by track M ([M.md](M.md)):** a destroyed computer tribe is not restarted by a new one, so **conquest comes earlier than in the
  original**, at the last rival's destruction. `engine::new_civ` has the three parts (`new_civ_setup`,
  `start_search`, `finish_civ`, and `WorldState::apply_new_civ_writes`). Wiring them needs: building `NewCivInputs`,
  `StartInputs` and `FinishInputs` from the world (leader table, start scoring), a `FinishEnv`, the restart limits
  (`0x607638 & 0x100`, `350 - 35*difficulty < turn`), a player for the new tribe, and the conquest count taken from
  `finish_civ`.
- The branch of `0x48bb52` at `0x48bf0d` that handles other civs' units with attribute 2 naming the destroyed civ is
  not ported.
- A scenario's turn limit (`0x5f5ea8`) is not parsed, so a scenario (`0x607640 & 0x80`, set in all 23 installed
  `.scn` files) has no date end, not the standard one; the original uses 2000/2020 for a scenario without a limit.
  Scenario objective scoring (`0x486f3b`) is not ported.
- Kill counters are not tracked (casualty weight is 0 by default).
- Turns of peace are counted for generated games. For a game booted from a save the count (`0x607664`) is not read,
  so the peace term is **missing** from its score, not guessed.
- The spaceship is out of scope: its statistics `0x5519b3`, score lines `0x486bf6..0x486c87`, screen `0x45d360`
  and end reasons `0x470762`/`0x470771`.

## Slice 4: clients

- `Ctrl+R` and Game > Retire ask first (`@REALLYRETIRE`, No first and focused). Command+R stays the browser's reload,
  and after the stale-host notice every key is the browser's (#750).
- One ending screen: outcome, year, the `@SCORE` text (date limit, retirement), the score lines, the rating and title,
  and after a conquest or the year 2020 the `@KEEPPLAYING` choices. The words come from the installation's `Game.txt`
  and `Labels.txt` when the box opens; without them the client uses its own.
- `desktop.rs` (not on the brief's list) got one line so that `Ctrl+R` reaches the desktop client.

Omitted or different:

- The videos (`0x4f3ec2`, `0x45c870`), the power graph `0x428681` and the hall of fame `0x42da0c`.
- The rating title is taken from `@MALEFAME`: the engine records no leader gender.
- After a defeat, a retirement or "No, I'm done." the client stays on the finished game; the original quits.
- The future-technology score line is labelled in our words (its original label comes from the rules).

Behaviour change seen by an existing test: `disband_asks_first_and_home_city_needs_a_city` disbands a new game's only
Settlers unit, which now destroys the civilization, as in the original. No golden changed.

AI-only runs against the base commit `6a5a104`: `totctl campaign`, 200 turns, 7 civs, seeds 1..3, both policies,
gave identical order logs; `totctl play --builtin` on the installed scenarios printed identical checksums (a scenario
without a `Rules.txt` beside it does not run that way, on either build). No civilization is destroyed in these runs
that changes them, and no golden changed.

## `CHANGELOG.md` (under `[Unreleased]`)

```markdown
### Ending a game

- A game is won by conquest, lost when your civilization is destroyed, ended by the date limit (warning in 2000,
  end in 2020) or retired from (`Ctrl+R`, Game > Retire), and shows the original's final score and rating
  (#97, without the spaceship).
```

## `docs/evidence/README.md`

```markdown
## Ending a game (#97)

`victory.json` and `victory-vectors.txt`: the original's final score `0x486a80`, date limit `0x473e70`,
destroyed-civ test `0x48bb52`, rating `0x42c848` and the keep-playing dispatcher `0x4740f9`, run under Unicorn on synthetic worlds
(`tools/victory_check.py`), replayed by `native_victory_*`.
```

## `docs/evidence/mutations/README.md` (table row)

```markdown
| `victory.json` | `crates/engine/src/victory.rs` | `victory` | 66 |
```

## `docs/ui/coverage-matrix.md`

Replace the two rows:

```markdown
| `GAME/Retire` | Ctrl+R | partial | `engine::victory`, client | Menu and key; asks first; final score | open | [#97](https://github.com/diegoami/totengine/issues/97) |
| `FLOW/Victory, defeat and score` | partial | `engine::victory` | U24 | — | [#97](https://github.com/diegoami/totengine/issues/97) |
```
