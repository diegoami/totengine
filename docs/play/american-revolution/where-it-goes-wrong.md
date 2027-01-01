# The American Revolution, British — where it goes wrong

## The baseline

On `3947b48f`, `original-units-1` led the British (civilization 6) in the human seat and played every other side. The games used Prince (2) and the author's Roving Bands (1). The scenario file defaults to Deity (5). All eight games ended on turn 78. A marginal victory takes 24 points, and wonders score zero.

| Practice seed | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| British points | 14 | 19 | 24 | 7 | 17 | 22 | 14 | 10 |

**One win, three stalemates and four defeats**, averaging 15.9 points. The earlier baseline had two stalemates and six defeats, with scores of 10–20. These results are the paired controls for practice on `3947b48f`. [Earlier baseline](../standard.json)

## What cost points

I replayed seeds 2, 3 and 4 to their recorded final boards. All three took New York on turn 1 and held 13–15 points at the start of turn 19. What happened after that varied sharply.

- **Charlestown was slow and Philadelphia never fell.** All three attacked Charlestown on turn 1. It fell on turn 19 in seed 3 and turn 43 in seed 2, which lost it ten turns later. Seed 4 never took it. All 11 attacks into Philadelphia failed. Seed 3 spread seven attempts across five turns and reached 24 by taking more single-point towns.
- **The AI gave away points it had earned.** Every one of the 16 objective losses in those replays followed a turn with at most one land combat unit in the town. Ten had none. Seed 2 lost Charlestown and Hillsboro empty. Seed 4 lost New York empty on turn 23 and eventually lost both Salem and Hillsboro, finishing on 7 points. It also never took Boston despite 25 attacks there.
- **Too many attacks had poor odds.** Across all eight games, 278 of 808 attacks had an estimated chance below 10% from the seat's view. Of those, 272 failed.

## Three corrections to test

1. **Finish the opening at Charlestown.** Give the nearby fleet and a land unit a short assignment to clear and occupy the port while the main AI keeps its New York opening. The hand game took it on turn 3, well before the French landings around turn 19. Measure occupation by turn 5 and retention at turn 78. Holding it is worth **3 points**. [Hand game](../independence/diary.md)
2. **Keep a second defender where a point town is exposed.** Start with `guard_objectives` and measure New York and the other exposed holdings. Then measure a focused `Garrison` for Salem and Hillsboro separately. Each Carolina town held adds **1 point**, and holding New York avoids a **3-point loss**. Check that the added guards leave enough strength for the attack.
3. **Concentrate the siege on Boston and Philadelphia.** Try the library's `take_objectives` or `Targets`. Gather guns and use the hand game's turn-21 capture of Philadelphia with four or more guns as a benchmark. Philadelphia adds **3 points** and Boston supplies **3 of the expected 15**. With Charlestown and Philadelphia held, Wilmington, Albany and Savannah can provide the final three points. [Missing-points survey](../missing-points/american-revolution.md) · [Hand strategy](../independence/strategy.md)
