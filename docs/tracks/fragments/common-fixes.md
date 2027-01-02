# Common fixes for custom AIs

Owner, 2027-01-01: save the common remedies for custom AIs as a library, with a way to try them, for when one is stuck. The page for a user is
[common-fixes.md](../../play/common-fixes.md). Built on the city care of pull request 1040.

- **A fix** is a file of `tools/player/fixes/` with a class `FIX`: what it says of itself, `numbers` with defaults, `apply(seat)` after the moves of a turn, `before(seat, order)` (None, False
  or another order), `answer(seat, question)`. It needs `seat.Seat` only, no `Player`. It buys with `Fix.buy` alone, so its `spend` and `reserve` hold and the gold is counted.
- **`Kit`** runs a list of them and keeps what they remember together (`common.Memory`: towns won lately, soldiers on their way to a post). `fixed(Player, uses)` puts it into a program.
- **A refused order can come for ever**: a program that loops over its best attack asks again. After the third refusal the unit is skipped for the day, after fifty the order is let through.
- **Searches decide the time.** `common.board` builds the `View` anew only after an order; `city_care.nearby_costs` asks one search from the town where there was one for each soldier. 67 s became 8 s with the same
  162 orders (West Romans, seed 26301, eight turns). `tactics.LandSteps` keeps what each step on land costs from one view to the next: the fixes of the Confederates took 24 s over 41 days and take 6, same 2,589 orders.
- **`try_fixes.py`** names each kept game by the engine's file, the program's and its imports', and the fix's: whoever changes one plays anew. Start long trials from a worktree of their own, or an edit changes
  the names between two rounds.
- **`why_lost.py`** measures disorder, hunger, units gone without a battle and blows at bad odds, and prints `try:`. `whole_game` writes for it: of a city disorder, food box and shields left after its units; of a unit its home;
  and each round who is gone. Kept games of before are played anew (`FORM`).

- **The standard AI beside a person** (`client/together.rs`): the client keeps a `seat::standard::Adviser`, answers the action `standard` at once (it is no proposal and in no record) and puts its answer into each question.
  A copy is kept as each day begins: a day that begins again has it back, and the day on the copy (`plan::Drafting`) has one of its own. Without that the AI would think its units had been spoken of already.
- **Programs of several folders** (`together/link.rs`): a module that has others under it is given as a package. `programs::SOURCES` needs every file by its name with points, and the folder itself.
- **Judged:** the Confederates with `guard_objectives`, `spend_gold` and `calm_cities`, 24 of 24 at Prince. [The page](../../play/civil-war-south/judged.md).

- **A change of a fix changes the partners that use it.** `tools/player/check_partners.py` plays each on a judged seed and compares every order; run it after any change of `fixes/`, `tactics.py`, `city_care.py`, `standard.py` or the
  seat's words. A partner that plays otherwise needs a judgement of its own. Telling the seat of wonders had changed the Ptolemies unseen.

## AGENTS.md

**Common fixes for custom AIs** (`tools/player/fixes/`, `try_fixes.py`): a program or the standard AI is corrected by a list of names, each tried on the same seeds; `why_lost.py` says which to try. Every trial adds a line to
[common-fixes.md](docs/play/common-fixes.md), misses too. After a change run `tools/player/check_partners.py`. [Fragment](docs/tracks/fragments/common-fixes.md).

## CHANGELOG.md

- Common fixes for custom AIs: sixteen small remedies that a program switches on by name, `try_fixes.py` to try each on the same seeds, and `why_lost.py` names those that fit what it measured.
- **Judged:** The Rise of Rome with `guard_objectives`, `calm_cities` and `finish_wonders` at Prince: Carthaginians 12 of 24, Seleucids 17 of 24, the standard AI alone 0 and 0. Both are partners (`tools/player/tweaks/rise_of_rome_wonders.py`). [The page](docs/play/rise-of-rome/judged-carthage-seleucids.md).
- **Judged:** Ancient Empires 1200 BC, Egyptians with `guard_objectives` and `muster` at Prince: 15.8 points against 12.2 of the standard AI on 24 fresh seeds, 2.25 standard errors; nobody won. [The page](docs/play/ae1200/judged.md).
- **Judged:** Ancient Empires 1200 BC, one program for five sides (`tools/player/tweaks/ae1200.py`: `press_on`, `sortie`, `guard_objectives`, `muster`) at Prince: Egyptians 20.2 points, Sea Peoples 17.6, Babylonians 21.9, Assyrians 11.9, Greeks 6.2, the standard AI 9.4, 8.0, 6.2, 0.6, 4.4. One game of 120 was won. Shown with their points, not as winners. [The page](docs/play/ae1200/judged-five-sides.md).
- Ancient Empires 3500 BC: growth doubled, no side near five capitals. [What it would need](docs/play/ae3500/what-it-needs.md).
- **Judged:** The Rise of Rome, Romans, the program of Carthaginians and Seleucids without changes of government at Prince: 15 of 24, the standard AI 0. Macedonians (11 of 24 in practice), Independent Greeks (9) and Celts (2) stay without a partner. [The page](docs/play/rise-of-rome/judged-romans.md).
- **Judged:** The Rise of Rome by peace and wonders (`tools/player/tweaks/rise_of_rome_peace.py`) at Prince: Seleucids 24 of 24, all decisive (the older program 16 on the same seeds, which it replaces), Macedonians 19 of 24, the standard AI 0. `keep_peace` with everybody, and caravans that arrive: a fault of `finish_wonders` had kept them at the gate. [The page](docs/play/rise-of-rome/judged-peace.md).
