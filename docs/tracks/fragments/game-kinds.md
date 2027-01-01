# The kinds of new game: Extended Original, Science Fiction, Fantasy

The owner asked for a page to begin a new game with other units and rules. This fragment has the facts first, then the slices.

## Slice 0: what the original does (2027-01-01)

Sources: **static** = read in the unpatched `civ2.bak`; **file** = the installed text files; **save** = `Fantasy/Ya_Auto.SAV`, which the installation ships: a new Fantasy game of the original on turn 1, world Small. Nothing of this was watched in a running original.

### Which files

| Kind | Folder of its texts | Second folder | Kind byte `0x607782` | Source |
| --- | --- | --- | --- | --- |
| Original | `Original` | the same | 0 | static, `0x4191ab` |
| Science Fiction | `SciFi` | the same | 1 | static |
| Fantasy | `Fantasy` | the same | 2 | static |
| Extended Original | `ExtendedOriginal` | `Original` | 0, and the mark `0x5cecd0` | static |

Each folder has its own Rules, Labels, Cities' names (`City.txt`), Describe, Pedia, Game.txt and Events. Extended Original has no unit, people or icon pictures of its own and takes `Original`'s; its own are `Cities`, `Terrain3` and `Terrain4`. Where a folder has no rules the menu greys out Science Fiction, or Fantasy together with Midgard (`0x419735..0x41980b`).

### Maps

* `@SECONDARY_MAPS` of the Rules has a row for each further map, at most three, of the same size as the first (static, `0x414079`, `0x417533`): Extended 1, Science Fiction 3, Fantasy 3; Original none.
* Each begins **as a copy of the first map** (`0x56ef8b`), and its first number says by which routine it is made (`0x405cf6`): 1 undersea `0x407443`, 2 underground `0x407a4f`, 3 floating `0x405e74`, 4 mostly land `0x408a0d`, 5 gas giant `0x406746`, 6 ordinary `0x4037a5`. The other numbers are sizes, bridges, rooms and ranges. Routines 1 to 5 with their helpers are some 3,500 instructions of plain rules, which draw from the C library's `rand`.
* In the underground the original leaves one way to the first map, a transporter of kind 2 (`0x4084cd`; save: at 23, 17), and a guarded place of four squares (`0x408689`). In a Fantasy game with the map, one Frost Giant of the barbarians stands on its first square of terrain 2 (`0x488e71`, `0x40893e`; save: type 59 at 10, 8 on map 2).
* Afterwards land numbers, regions and fertility are made for every map; on the Fantasy underground and sky other terrains are fertile (`0x40328f`).
* Names of the maps, `@TRANSPORTOPTIONS` (file): Earth, Centaurus; Funestis, Orbit, Naumachia, Nona; Surface World, Undersea World, Underworld, Cloud World.

### Peoples and their beginnings

* `@INITIAL_SETTINGS` has for each leader **the map it begins on, its settler and its defender** (static, `0x413aac`, read at `0x489290`, `0x489afd`, `0x489c40`). That also settles the byte `0x606f80` which `plan-several-maps.md` leaves open: it is the leader's home map.
* **Only the three alien peoples of Extended Original begin elsewhere**: Gazpichi, Brr'til and Treg, all of colour 7, on Centaurus, with a Chon-ee as defender, and the settler of row 0. In the other kinds everybody begins on the first map, with a settler of the people's own: Nidus for the alien half of the Science Fiction peoples; Goblin, Stygian, Merfolk, Elvish and Buteo settlers in Fantasy (file; save).
* Fantasy's events give Merfolk, Goblins, Stygians and Buteos a second settler on their own world on turn 2, and peoples their city style as an advance on turn 1 (file).
* The place is searched as in the Original game, on the people's map (`0x488499`); distances are to units of that map. Second units and first advances by the same balance (`0x487ea9`; kinds 1 and 2 give everybody a second unit on the highest level). `@LEADERS2` says which groups of advances a leader may have or research (`0x4a2098`, `0x4a2111`; known before).
* 21 leaders each. Fantasy has seven peoples, three leaders each (Readme, point 18).

### Ways between the maps

`@MAP_TRANSPORT_RELATIONSHIPS` and the fields B, D, E, F of `@UNITS_ADVANCED`, as in Midgard, where all of it is ported. Science Fiction has 12 links in use, and its events teach settlers to build transporters as advances 66, 13 and 79 are found (TRANSPORT). In Extended Original nobody reaches Centaurus before a ship has arrived or a transporter is built (Colonist, Mupbu).

### How it is won

| Kind | The ship | Besides conquest |
| --- | --- | --- |
| Extended Original | its arrival does not end the game: events land Colonists and Marines on Centaurus and open advance 63 to all | advance 99, Transcendence: ENDGAME. Bloodlust cannot be chosen (`0x4160c2`) |
| Science Fiction | no event takes it up, so the first arrival ends the game as in the Original | advance 81, the EarthGate: ENDGAME |
| Fantasy | the siege engine: an event for each size 1 to 4 tells the victory and ends the game | future advance 8, by lot one in 35: ENDGAME |

Source: the three event files; that an arrival without an event ends the game, `0x4740f9`.

### Calendar and boxes

The same turns and years as in the Original (no reader of the kind byte in the date; static). The words are those of `Labels.txt`: First Age and Second Age in Fantasy; A.P. in Science Fiction. The boxes are the same with other words (`Game.txt`): difficulty from Species to Phylum, barbarians from Wreckage Only to Wrath of Gaia.

**Not known:** anything that only a running original shows, such as how the page of starting years looks there.

### Everything else that asks for the kind

Some forty routines read the byte. Ported already: villages, barbarians, diplomats, city styles, production, the way between maps, second units. Not: the accelerated start of kinds 1 and 2 (`0x48a428` has lists of its own), and windows that look otherwise.

### How large the slices are

| Slice | What is missing | Size |
| --- | --- | --- |
| 2. Extended | a second map from our own generator with its own terrain table, a start on it, events in a generated game, resources by kind | middle: everything after the start is there from Midgard |
| 3. Science Fiction | the routines 3, 4 and 5 of the further maps with vectors, sixteen links | middle to large, nearly all in the generator |
| 4. Fantasy | the routines 1 and 2, the barbarians' giant, fertility by map | middle, after slice 3 |

The first map of every kind comes from our generator, as in the Original game.

## Slice 1: the page of a new game (2027-01-01)

**New Game** opens one page instead of a chain of boxes: the band with the kind of game, its picture and two lines, nine settings in one row, each with its value, and one gold button. `client/anew.rs` is the page, `client/setup.rs` the choices and the original's boxes, which a click on a setting opens.

* `Chosen` holds every choice. A setting keeps a copy before its first box: Esc out of it brings back all of it, OK leads to the page.
* Where the old boxes went: the custom features stand under Rules, but for the choice of opponents, which is beside their number, and the accelerated start, which is the setting "Begins in". "Customize World" is a link that asks for the five boxes of land and climate.
* Changed on purpose: the land and climate chosen last hold for the next game too, now that the page shows them. "All as usual" brings the original's defaults back. Before, "New game…" had the usual world and kept the others for "Customize World…".
* As long as there is one kind, no card is shown: a card that is the only one chooses nothing.
* The setup line is what it was for the same choices; the tests of the boxes compare the same lines as before.

> CHANGELOG, Changed: **New Game is one page** with every setting and its value, and one button that begins. A click on a setting opens the original's box for it.
