# Common fixes for custom AIs

Owner, 2027-01-01: save the common remedies for custom AIs as a library, with a way to try them, for when one is stuck. The page for a user is
[common-fixes.md](../../play/common-fixes.md). Built on the city care of pull request 1040.

- **A fix** is a file of `tools/player/fixes/` with a class `FIX`: what it says of itself, `numbers` with defaults, `apply(seat)` after the moves of a turn, `before(seat, order)` (None, False
  or another order), `answer(seat, question)`. It needs `seat.Seat` only, no `Player`. It buys with `Fix.buy` alone, so its `spend` and `reserve` hold and the gold is counted.
- **`Kit`** runs a list of them and keeps what they remember together (`common.Memory`: towns won lately, soldiers on their way to a post). `fixed(Player, uses)` puts it into a program.
- **A refused order can come for ever**: a program that loops over its best attack asks again. After the third refusal the unit is skipped for the day, after fifty the order is let through.
- **Searches decide the time.** `common.board` builds the `View` anew only after an order; `city_care.nearby_costs` asks one search from the town where there was one for each soldier. 67 s became 8 s with the same
  162 orders (West Romans, seed 26301, eight turns).
- **`try_fixes.py`** names each kept game by the engine's file, the program's and its imports', and the fix's: whoever changes one plays anew. Start long trials from a worktree of their own, or an edit changes
  the names between two rounds.
- **`why_lost.py`** measures disorder, hunger, units gone without a battle and blows at bad odds, and prints `try:`. `whole_game` writes for it: of a city disorder, food box and shields left after its units; of a unit its home;
  and each round who is gone. Kept games of before are played anew (`FORM`).

## AGENTS.md

**Common fixes for custom AIs** (`tools/player/fixes/`, `try_fixes.py`): a program or the standard AI is corrected by a list of names, each tried on the same seeds; `why_lost.py` says which to try. Every trial adds a line to
[common-fixes.md](docs/play/common-fixes.md), misses too. [Fragment](docs/tracks/fragments/common-fixes.md).

## CHANGELOG.md

- Common fixes for custom AIs: sixteen small remedies that a program switches on by name, `try_fixes.py` to try each on the same seeds, and `why_lost.py` names those that fit what it measured.
