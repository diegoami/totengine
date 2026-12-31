# Settlers join a city

`crates/engine/src/join_city.rs`, `client/join.rs`, 2026-12-31.

## The original

*Native*, `civ2.bak` `0x547631`, 1,500 cases (`tools/join_city_check.py`): the key `B` and the menu call it, in a city and elsewhere.

- Only a unit of the role 5; else `@ONLYSETTLERS`. Not at sea (`@CITYATSEA`).
- In a city: from the size of `@COSMIC` "Aqueduct needed to exceed this size" (`0x5f5ec1`) on, `@ONLY10` with that number, aqueduct or
  not; below it the size grows by one, the unit is gone (`0x56a8c2(unit, 1)`) and the city window is refreshed (`0x4ee094`). No question,
  no word of the food, nor whose city it is.
- The routine does not look at the moves left. The key goes to the unit whose turn it is (`0x40fb4a`, *static*), which has some.
- The menu has two names for the row (labels 50 and 51). The routine that prepares the menus (`0x4bf9b6`) says "Join City" to a unit of
  the role 5 in a city, whosesoever, and "Build New City" to every other: a soldier in a city reads "Build New City", in grey. *Native*,
  the same 1,500 cases. "Join City" itself is grey from the size 10 on, whatever the Rules' number is: between the two sizes the original
  offers it and then refuses with `@ONLY10`. Ours is grey wherever the order would be refused, and says why.
- The computers' own way (`0x518a71`) goes up to size 10.

## Here

- The order `join-city` and the command of the same name come after all others: no old game has them, and none reads otherwise. The
  computers never give it. Seats for programs have `join_city`, play by hand `join U`.
- The city is worked out anew at once, so the new citizen has a tile.
- Before a city that is not the person's stands a box of ours. A civ without a city whose last settlers do this is gone.

## Checks

`engine::join_city`, `client/tests/join.rs`; mutations `docs/evidence/mutations/join-city.json` (11).

Played by hand in the desktop client under Xvfb: a city founded, "Join City" in the menu, `B`, size 2. The heights of its letters were
measured there against the browser's on the same window (`desktop.rs`, `line_top`): the text library begins a line with the face's whole
height and a gap, the browser with the letters' square.

## Registry texts

### Added

- **Settlers and Engineers can join a city**, as in the original: **B** in it, or Orders > Join City. The city has one citizen more and the unit is gone. It works only below the size that needs an aqueduct (8 in the usual rules). A city that is not yours takes them too, after a question. Programs that play a seat have it as `join_city`.

