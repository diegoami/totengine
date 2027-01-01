# Which sides the standard AI wins with in a person's seat: the judgement

## The criterion, written before any of its games

- **Who is judged**: a side of an installed scenario that the standard AI won with in at least 3 of 4 practice games in a person's seat (seeds 1 to 4, `docs/play/standard.json`), and that wins fewer than 5 of 8 games
  (seeds 1 to 8) when nobody gives an order there. A side that wins 5 of 8 or more by doing nothing is not judged and is no partner: it is listed as "wins by itself".
- **The games**: 24, seeds 62001 to 62024, which nobody has played or looked at; Prince, the author's barbarians; every other side played by the standard AI. The build is one commit, named with the result.
- **What is a win**: the verdict of the scenario's own points at its end, decisive or marginal. A people that is wiped out has lost, whatever the points of the others say; so has a game that breaks off.
- **Passed**: 12 of 24 or more. A miss stays in the table as a miss, and no side is played again on other seeds.
- **No tweaks**: the AI plays as it is, and it knows more than the seat sees, as the original's does.

## An addition, written after the first count and before the second

The 15 sides of the first count were played by the Rust tool (`examples/results`). Beside a person sits `tools/player/standard.py`. Both ask the same AI for every order; but where an envoy asks something that the AI has no answer for, the
tool gives the game's default and the program its own (`skills.Player.on_question`). On seed 62001, looked at for each side before this was written, 13 of 15 games ended alike and two did not. So **the program itself plays the same 24 seeds**,
and its count is the one that a partner is shown with. The criterion is the same, 12 of 24; a side has to pass in both counts. Beside it stands what a seat that only ends its turns wins on the same 24 seeds.

## The result

*Not played yet.*
