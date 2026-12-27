# Found: `original-units-1`

Agreed on 2026-12-27: nothing here changes play until the bench and the lab's table are measured. Each entry says what was seen, where from, and how much it moves as far as that is known.

| What | Source | Size |
| --- | --- | --- |
| A spent ship with a hold gets one more run at sea in the original (`0x51b660..0x51b74c`) where the engine decides that nobody sees it. | native probe, two warships of the Fall of Rome (1/17:677, 1/36:677) | **Traced on 2026-12-27; it is the row below.** The run is made for a ship a person's civ has *noticed* (`+0x0b & 0x60765b`) or beside a rival (`0x56af1f`). The rule is ours too; the byte is not. 2 of the sampled visits; the extra run changed nothing in either. |
| The noticed byte `+0x0b` is kept otherwise than in the original (decision 0010, point 7). | native probe; the rules below static | 70 of 9,596 whole visits (`ai-visit-live.json`). See below. **Not repaired**: it moves every game of the policy a little, and with them all visit vectors and the lab's tables. |
| A unit looked for a village, a city site, a coast to follow and a land to sail for without asking whether a scenario bars the ground. | native probe `barred-ground` | **Repaired** ([below](#barred-ground)). No village of the 23 installed scenarios stands on barred ground; city sites there could be meant. |

## Barred ground

`SiteMap::from_world` holds the ocean alone for closed. Four places of the unit AI took it as it is, where the others set the table of the rules: the look for a village and a city site (`0x5110d3`), the direction along a coast (`0x5057b1`) and the land a ship with a hold sets out for (`0x5156f5`). They use `SiteMap::of_the_ai` now.
`tools/barred_ground_check.py` runs the three with some terrains barred, the village test `0x57093f` unchanged: 1,500 + 1,000 + 1,000 contexts, all equal; without the repair all three replays fail. Mutations: `barred-ground.json`.
It holds at once for `original-units-1` (games of it begun in a scenario with barred ground may be refused, and say so). A unit lent to a person in a game of `builtin-1` (automated Settlers) goes on as before.

## The noticed byte, as the original keeps it (static)

* A step clears it for the unit and those it carries (`0x56adfe`, called at `0x54fd72`), then marks the owner of the ground it stepped on, if that is another civ (`0x56aebe` at `0x54fd8c`), then looks about (`0x41f704`), which marks the mover for those beside it and those it sees for the mover's civ. The port of the look-about (`refresh.rs`) computes these marks natively already and throws them away.
* So it is a memory: a unit that stands still stays noticed when the others have left. The engine asks who sees the tile now.
* New units have 0; a save holds it (`+0x0b` of the unit record).
* A repair keeps the byte in `UnitMemory`, clears it on a step and takes the marks from `refresh_seen`. It is small; what it costs is the recorded visits and campaign marks made anew.

## Texts for the shared registries

**docs/evidence/README.md**

> [`barred-ground.json`](barred-ground.json) and [`barred-ground-vectors.txt`](barred-ground-vectors.txt) (`tools/barred_ground_check.py`): how the original's unit AI looks at ground a scenario bars to units: the search for a village or city site `0x5110d3`, the coast direction `0x5057b1`, a ship's exploration target `0x5156f5`.

**docs/evidence/mutations/README.md**

> `barred-ground.json`: `crates/engine/src/site.rs`, filter `barred_ground`.
