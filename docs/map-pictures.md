# What lies on a square of the map

Which pictures the original paints on a square, in its order, and whether the clients do. Read in the program
(`civ2.bak`, the painter `0x464ebc`, called for the map at `0x466bba` and for the city window at `0x4de2fb` and
`0x4dec38`; where the pictures are cut, `0x43ad3a..0x43b005` and `0x43dc45..0x43dd36`). Not watched on the original's screen.
Code: `client/ground.rs` (both clients, map and city window), `client/atlas.rs`, `engine/src/human/finds.rs`.

| Layer, lowest first | From the zoom | Bare land shows it | Here |
|---|---|---|---|
| Ground, and its soft edges | all, edges from -4 | yes | drawn |
| Coast; river mouths | -4 | yes; no | drawn |
| Woods, hills, mountains | all | yes | drawn |
| River | -6 | no | drawn |
| Irrigation, farmland | -3 | no | drawn |
| **Shield on grassland** (`0x4095b0`; `Terrain1`, x 456, y 232) | -3 | yes | drawn since 2026-12-28 |
| **Resource** (`0x5707a6`; fourth and fifth picture of the ground's row, x 196 and 261) | -3 | yes | drawn since 2026-12-28 |
| Roads, railroads | -3 | no | drawn |
| Mine | -3 | no | drawn; over the roads since 2026-12-28, before that under them |
| Pollution | -4 | yes | drawn |
| **Village** (`0x57093f`; `Terrain1`, x 456, y 265) | -4 | no | drawn since 2026-12-28 |
| Fortress, airbase | -4 | no | drawn; over pollution and village since 2026-12-28 |
| **Transporter** (bits `0x82`; `Cities`, x 403, 468 and 533, y 423; the record's tag modulo 3, `0x572cbd`) | -4 | no | drawn since 2026-12-28 |
| The owner's colour on an airbase and a transporter (`0x4660f7`, `0x4661b4`) | -4 | no | **not drawn** |
| The dots of the unexplored | -3 | yes | drawn |
| **The palisade before a fortified unit** (`0x537162`; `Cities`, x 143, y 423) | with the unit | | drawn since 2026-12-28 for one's own units; the orders of others are not told to the client |

Also not drawn: the moving pictures of the resources (`Resource.spr`, `0x672278`); the still ones stand in their place.
`Resource.spr` lies in the installation's `Original`, `Fantasy` and `Scifi`.

The words of a square name the resource by the Rules' `@TERRAIN` ("Ocean, Whales"), and a shield, a village or a
transporter: in the panel, the line at the foot and the tooltips.

- A square tells nothing until the person has seen it. A village then stands until somebody enters the square, seen or not, as
  the original paints it.
- Grounds beyond the eleventh have resources of their own in their rows; each map takes its own sheets.
- The open demo has Freeciv's pictures where the pack has them by these tags, and else small marks of our own. The pack could
  not be fetched where this was built, so its tags are not checked.
- `docs/evidence/client-atlas-v14.json` lists the cut pictures: nine more than v13, the 14 x 14 icons of the city window's
  rows; v13 has eight more than v12, the explosion of a battle (`Icons`, 32 x 32 from
  x 1 + 33 n, y 356); none changed. The cloud of a nuclear strike is the resource 85 of `Tiles.dll`, eleven pictures of
  91 x 72, read like the pictures behind the reports.
- Where a scenario's own `Cities` ends before the transporters, a violet mark stands in their place.
