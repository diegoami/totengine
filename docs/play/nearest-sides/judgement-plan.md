# Prince judgment for four sides without partners

The standard AI (`original-units-1`) plays every opponent. All arms use
Prince (2) and the barbarian setting from the scenario file. The standard AI
uses its default whole-board view in both active arms. The tweaks use the
seat's observations and the scenario's public objectives.

Practice uses seeds 1 through 8. A candidate reaches judgment at 5 wins in 8
practice games. Commit and push its exact configuration before opening the
held-out seeds. Run the candidate, the plain AI in that same seat, and an
idle seat (`judge.py --idle`) on the same 24 seeds. A pass requires at least
12 candidate wins and strictly more wins than each control. Use the engine's
win verdict and count crashes or hangs as losses. Publish all three counts,
including any failures. Each judgment gets one run.

| Side | Seat | Judgment seeds | Winning score | Author's difficulty | Barbarians |
| --- | ---: | --- | --- | --- | --- |
| Federals | 5 | 58501–58524 | 46 Federal points | Deity (5) | Roving Bands (1) |
| Japanese | 2 | 58201–58224 | 28 Japanese points | Prince (2) | Villages Only (0) |
| Allies | 6 | 55601–55624 | At most 16 Axis points | Deity (5) | Restless Tribes (2) |
| Vandals | 4 | 57401–57424 | 14 Vandal points | Deity (5) | Raging Hordes (3) |

Stop work on a side after four investigated causes if no candidate reaches
3 wins in 8 practice games, or after three hours.


## Frozen Vandal candidate

The Vandal candidate is `tweaks.fall_rome_vandals` from the commit adding this
section. Its 5/8 practice result came from the African objective column with
early muster. The same commit supplies the engine sources for all three arms.
The 24 seeds are 57401–57424, with Prince (2), Raging Hordes (3), and
`original-units-1` on all other sides. A pass requires at least 12 wins,
strictly more than both the plain standard-AI and idle controls. Each game's
engine verdict decides whether it counts as a win.
