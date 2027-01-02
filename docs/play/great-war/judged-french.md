# The French of The Great War, with sorties

The standard AI won 18 of 24 with them, and a seat that only ends its turns 12 of the same 24 ([the judgement](../standard-partners.md)): a good part of that is the failure of the Central Powers, whose points decide. Can one of the common
fixes add more of its own?

## Practice

Seeds 1 to 8, Prince, the author's barbarians, `governs`, build 78f5a6ab. "Theirs" are the points of the Central Powers at the end, in the order of the seeds; fewer are better.

| Player | Won | Decisive | Theirs |
| --- | ---: | ---: | --- |
| the standard AI | 6 of 8 | 0 | 34, 37, 39, 39, 27, 26, 35, 33 |
| with `guard_objectives` | 4 of 8 | 1 | 16, 39, 40, 42, 31, 31, 37, 39 |
| **with `sortie`** | **8 of 8** | 4 | 3, 38, 37, 16, 5, 15, 32, 38 |
| with both | 3 of 8 | 1 | 9, 39, 43, 41, 40, 30, 41, 32 |

The same for the West Europeans of WW79: 7 of 8 without a fix, 8 of 8 with each of the three, never decisive. That is no clear gain, and they keep the standard AI as it is.

## The criterion, written before the games of the judgement

- The player is `tools/player/tweaks/great_war_french.py`, the standard AI with `sortie` and nothing else, as it is in this commit.
- 24 seeds that nobody has played, 64001 to 64024; Prince, the author's barbarians. A win is the scenario's own verdict, decisive or marginal; a game that breaks off is lost.
- On the same seeds: the standard AI without the fix, and the seat that only ends its turns.
- It **passes** with 12 of 24 or more. It **takes the place** of the standard AI beside a person only if it wins at least 3 games more than that on these seeds, or as many and at least 6 more of them decisive. Otherwise the standard AI stays the partner, and this page says so.

## The result

Played on 2 January 2027, build 78f5a6ab, no game broke off. Seeds 64001 to 64024:

| Player | Won | Decisive | Points of the Central Powers, mean |
| --- | ---: | ---: | ---: |
| with `sortie` | 19 of 24 | 6 | 28 |
| the standard AI | **20 of 24** | 3 | 32.5 |
| a seat that only ends its turns | 12 of 24 | 0 | 38.5 (23 games; in one the French were gone) |

**It passes and does not take the place.** It wins one game less than the standard AI, not three more, so the standard AI stays the partner of the French. What the eight practice games promised was mostly luck. Something is in it: the Central
Powers are broken altogether in five games (0 to 6 points) against one, but in the five lost games they reach 40 or more. Whoever goes on here looks at those: seeds 64003, 64005, 64011, 64021, 64023.

The 20 of 24 are a second count of the standard AI on seeds that were fresh to it: together 38 of 48, against 24 of 48 without an order.
