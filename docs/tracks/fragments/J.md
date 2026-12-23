# Track J fragment: city window and small client gaps

## CHANGELOG.md (under [Unreleased])

### City window

- Both clients: the city window's Info panel lists the three commodities the city supplies and demands once the owner knows Trade, a
  commodity already carried by a route in parentheses (#566).
- Both clients: a unit in the city window's Support list or among the units present can be activated (closing the window) or disbanded
  after a confirmation (#561).
- Both clients: the radius map shows worked squares' yields as the original's food, shield and trade icons (other squares no longer show
  figures; the Info panel has the selected square's), and the Improvements panel shows each improvement's picture (#568).

- Both clients: a city can be renamed from its window (1 to 15 Latin-1 characters, as the original's record holds); the new name shows
  on the map and in the reports and survives a checkpoint (#610).

- Both clients: Game Options (`Ctrl+O`, Game menu) turns mouse movement and "Enter closes the city window" on or off (#610); the
  choice is saved beside the saves.

## docs/evidence/README.md (§Supply and demand, replace the paragraph starting "Other readers of the bytes")

Other readers of the bytes: the city window's Info pane `0x4e5d1e` (drawn as `Supplies: A, B, C` / `Demands: D, E, F` once `0x49c820(owner,
0x54)`, Trade, holds; `0x48f1da`/`0x48f1fb` bracket a negative entry; labels 86 and 87 at `0x4e5f5f`/`0x4e6108`), now shown by both
clients. `0x4c5fc4` picks the commodity of a newly built caravan (unit record `+0x0f`), and `0x4c6208` is the production completion that
calls it (the earlier text called these two the city window). Not yet ported: `0x4e68b4`, the helpers `0x430176`/`0x4301d4`, `0x421f5e`
and `0x40d29f`.

## docs/evidence/README.md (new section, "City window icons (#568)")

`client-atlas-v4.json` adds 71 `Icons.bmp` crops to v3: the yield icons 10x10 at (49, 334) food, (60, 334) shield, (71, 334) trade and (82,
334) "no output" (sprite arrays `0x5ee0f0`, `0x5efac8`, loaded at `0x43c3c7`), and `improvement-1..67`, 36x20 cells at `(343 + 37 * (id %
8), 1 + 21 * (id / 8))`. The radius map's layout is read from `0x4de52e..0x4de8c7`: worked squares only (`0x4c135f`), counts food
`0x653838`, shields `0x65383c`, trade `0x653840`, step `0x51b770(n, icon + 1, width - 2 * margin)`, centred, one row. The 15x15 size at the
reference window matches `docs/manual/screenshots/original/city.png` (nearest-neighbour 150% of the 10x10 cells).

## docs/evidence/README.md (new section, "City rename, unit popup and Game Options (#561, #610)")

Read statically from `civ2.bak`, not executed. Rename: the city window's key (`0x4edd41`) calls `0x4ecf8a`, which for the human's own city
opens `@RENAMECITY` through `0x41b1f0(name, 15, current, out)` and copies the result into the record name (`0x5fd150 + 0x22`); the dialog
`0x4f68bb` rewrites leading spaces and tabs to `_` (`0x4f695b`). Unit popup: `0x4e5643` builds `Unit Information` with, among others,
Disband and "Activate and Close". Ours accepts 1 to 15 printable Latin-1 characters and refuses an empty name, which the original's caller
does not check. Game Options: two of `@GAMEOPTIONS`'s rows are offered; the original's defaults are not established.
