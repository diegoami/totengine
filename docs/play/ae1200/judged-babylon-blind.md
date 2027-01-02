# Ancient Empires 1200 BC, Babylonians: may the army march to what nobody has seen?

**What is tried.** The judged program ([five sides](judged-five-sides.md)) with two numbers of `muster` changed: `blind`, it marches also to towns with points that nobody has seen, by the places the scenario names; and `busy` 99, it gathers also while the side grows quickly without it. So
`["press_on", "sortie", "guard_objectives", {"muster": {"shy": 4, "blind": true, "busy": 99}}]`, with changes of government.

**How it was chosen.** In practice on seeds 1 to 8 it had 25.8 points a game and one win, the judged program 21.1. With the Egyptians it was worse (13.0 against 18.0), so this is for the Babylonians alone.

**Criterion, written before any of the games (2 January 2027).** Babylonians (2) on seeds 52521 to 52544, which nobody has played; Prince, the author's barbarians, all others `original-units-1`; three arms on the same seeds: the new program, the judged program of today, and the standard AI alone.
**The new program takes the place of today's if the mean of the 24 differences in points, new less today's, is more than two standard errors above zero, and it is not wiped out more often.** Otherwise today's stays. A wiped-out side and a crash count 0 points. A side that only ends its turns is played too and shown.
If the new program passes and wins at least 12 of 24 (30 points), more than the standard AI and more than without an order, it is a winner as well.
