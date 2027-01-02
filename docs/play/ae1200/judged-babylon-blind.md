# Ancient Empires 1200 BC, Babylonians: may the army march to what nobody has seen?

**What is tried.** The judged program ([five sides](judged-five-sides.md)) with two numbers of `muster` changed: `blind`, it marches also to towns with points that nobody has seen, by the places the scenario names; and `busy` 99, it gathers also while the side grows quickly without it. So
`["press_on", "sortie", "guard_objectives", {"muster": {"shy": 4, "blind": true, "busy": 99}}]`, with changes of government.

**How it was chosen.** In practice on seeds 1 to 8 it had 25.8 points a game and one win, the judged program 21.1. With the Egyptians it was worse (13.0 against 18.0), so this is for the Babylonians alone.

**Criterion, written before any of the games (2 January 2027).** Babylonians (2) on seeds 52521 to 52544, which nobody has played; Prince, the author's barbarians, all others `original-units-1`; three arms on the same seeds: the new program, the judged program of today, and the standard AI alone.
**The new program takes the place of today's if the mean of the 24 differences in points, new less today's, is more than two standard errors above zero, and it is not wiped out more often.** Otherwise today's stays. A wiped-out side and a crash count 0 points. A side that only ends its turns is played too and shown.
If the new program passes and wins at least 12 of 24 (30 points), more than the standard AI and more than without an order, it is a winner as well.

## Result: a miss. Today's program stays

| 24 games | Points | Wiped out | Won |
| --- | ---: | ---: | ---: |
| the new program, `blind` and `busy` 99 | 19.1 | 2 | 0 |
| **today's program** | **19.4** | 1 | 1 |
| the standard AI alone | 6.2 | 8 | 0 |
| no order at all | 1.4 | 6 | 0 |

New less today's: -0.3 points with a standard error of 1.2. More than two standard errors above zero were asked for, and it was wiped out once more often. **The 4.6 points of the practice were luck**, although no seed of the eight had been worse: eight games are too few even for that.

**A fault, found afterwards.** The change that brought `blind` put towns with points into the list of goals twice, also where `blind` is off. Both arms of this comparison ran with it, so "today's program" in the table is not quite the judged one. It is repaired, and `check_partners.py` now plays several records of a program; one had not been enough to show it.
The judged program was played again on the same 24 seeds: **19.9 points, 1 wiped out, 2 won.** In 12 of the 24 games the fault had changed nothing. The new program with its fault is 0.8 points behind that (standard error 1.3): a miss either way. `blind` without the fault has not been judged.

For the judged program this is a second measurement on fresh seeds: 19.9 here, 21.9 on [the first](judged-five-sides.md), **3 of 48 games won**; the standard AI 6.2 both times.

Lines per game: `babylonians-52521-new.jsonl`, `-today-with-the-fault.jsonl`, `-today.jsonl` (repaired), `-standard-ai.jsonl`, `-no-orders.jsonl`.
