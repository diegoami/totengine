# Found and not changed: `original-units-1`

Agreed on 2026-12-27: nothing here changes play until the bench and the lab's table are measured. Each entry says what was seen, where from, and how much it moves as far as that is known.

| What | Source | Size |
| --- | --- | --- |
| A spent ship with a hold gets one more run at sea in the original (`0x51b660..0x51b74c`) where the engine decides that nobody sees it. | native probe, two warships of the Fall of Rome (1/17:677, 1/36:677) | 2 of the sampled visits of the scenarios. The extra run changed no field of the unit and nothing elsewhere. Not traced further. |
| The noticed byte `+0x0b` is kept otherwise than in the original (decision 0010, point 7). | native probe | counted in both visit reports as "the original's own noticed byte" |
| A unit looks for a village beside it without asking whether a scenario bars the ground (`village_beside` leaves the landing table empty). | read in the source, **not** probed | none seen; needs a village on ground that a scenario's Rules bar |
