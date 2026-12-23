# Track J fragment: city window and small client gaps

## CHANGELOG.md (under [Unreleased])

### City window

- Both clients: the city window's Info panel lists the three commodities the city supplies and demands once the owner knows Trade, a
  commodity already carried by a route in parentheses (#566).

## docs/evidence/README.md (§Supply and demand, replace the paragraph starting "Other readers of the bytes")

Other readers of the bytes: the city window's Info pane `0x4e5d1e` (drawn as `Supplies: A, B, C` / `Demands: D, E, F` once `0x49c820(owner,
0x54)`, Trade, holds; `0x48f1da`/`0x48f1fb` bracket a negative entry; labels 86 and 87 at `0x4e5f5f`/`0x4e6108`), now shown by both
clients. `0x4c5fc4` picks the commodity of a newly built caravan (unit record `+0x0f`), and `0x4c6208` is the production completion that
calls it (the earlier text called these two the city window). Not yet ported: `0x4e68b4`, the helpers `0x430176`/`0x4301d4`, `0x421f5e`
and `0x40d29f`.
