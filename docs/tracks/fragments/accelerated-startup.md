# Accelerated Startup (slice 4 of `new-game-choices-plan.md`): what the original does

*Static*, read at `0x48a428(s)`, `s` = 0 for turn 21 and 1 for turn 41; the Original game alone (`0x607782` = 0). Not built yet.

1. **Where:** the square of each civ's last unit in the order of the units. A civ without one is left out.
2. **Advances**, each only if it can be learnt now (`0x4a2111`), given by `0x49dedf(civ, a, 0, 0, 1)`: 36, 9, 1, 8. The count of acquired advances
   (`+0x5f68b8`) is set to 4. With `s`: three times `0x4a145e(civ, 0)`, and the count goes up by one each.
3. **The city** (`0x432810`) on that square. Gold is *set* to `(rand % 50 + 25) * (s + 1)`. Size 3, or 5 with `s`. If more than one of
   the first stack there has the role counted by `0x56b64b(unit, 2)`, the first unit's home is the city.
4. **Units there:** the leader's own kind (byte `0x606f82` of the leader table), fortified; kind 6 if the city's byte `0x5fd18b` is 6, else 4,
   fortified; 16 if it knows advance 87, else 15. With `s`: 17 if it knows 64, else 16.
5. **Buildings:** 4. With `s`: 3 if it knows 65; 5 if it knows 20, else 2.
6. **Worked ground** (`0x489d71`): 2 squares, 4 with `s`.
7. **With `s`, a second city:** the eight squares five steps away (`0x5d1600`, `0x5d1610` times 5), on the map, land, of the same
   continent. The distance to the *last* unit that stands outside cities must be 5 or more: a native quirk, the smallest is reckoned and not
   looked at, and without such a unit the last value holds. Grassland is worth 4, plains 2, others nothing at all; a river one more. The first best one wins.
   * Found: size 3; by `rand & 1` two of kind 3, or one of 2 and one of 4, fortified; one of 15; 2 squares worked. If the two cities are less than
     23 apart, a road goes from it to the first, 50 steps at most by the way-finder `0x48c9c5`: no road on rivers without advance 7, none on
     squares of others.
   * None: advances 20, 47, 18, 56, 12 and 54 (else 87), each if it can be learnt; size 7; building 14; 25 gold more; 2 squares
     worked; units 4, 5 and 16.
8. Who knows 54 (Monarchy) then has government 2.
9. The turn is 21 or 41 (`0x607648`).

Still to read: `0x489d71`, `0x4a145e`, `0x49dedf`'s last argument, `0x5fd18b`, and which way-finder `0x48c9c5` is among those that are ported.
