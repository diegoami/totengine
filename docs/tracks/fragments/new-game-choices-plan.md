# The missing choices of a new game: what the original does, what we have, and a plan

Read in `civ2.bak` (static, nothing of it was run) and in `Game.txt`. Measured: 250 rounds of a generated game with each flag set by hand in a scratch copy, by our own bots and by `original-units-1`: all run to their end. Nothing is built. The asker of the single player's boxes is `0x415b74`, of the size `0x417670`.

## What each does

| Choice | The original | Here already | Missing |
| --- | --- | --- | --- |
| Simplified Combat | clears bit 0x10 of the options `0x607638`, read in 13 places: no lasting damage and no choice of sabotage among them | the bit in battle, movement, production, bribery and the original's AI | the choice; the 13 places one by one |
| Flat World | sets 0x8000: the map has edges in the east and west | scenarios have it; starts, distances and the AI go by it | the choice; our map maker joins the edges still. What the original's map maker does otherwise is not read |
| Don't Restart | sets 0x100: no new tribe after a loss (`0x489891`), and the score's bonus for conquest counts no turn before 250 (`0x486e64`) | both (`restart.rs`, `victory.rs`) | the choice |
| A size of one's own | X and Y from 20 to 250, X times Y from 1,000 to 10,000 (`0x4178f8`) | the setup line has width and height | the box; our limit of 256 columns is 500 there |
| Select Computer Opponents | after the player's own tribe, for each civ in play a list of the leaders of its colour, or Random (`0x417347`); the leader is put into `0x5d5718` and taken at the start (`0x489034`) | leaders by lot (`tribes.rs`) | the choice, and a leader given instead of drawn |
| One's own tribe | leader, people, adjective, 23 characters each (`0x416d3a`); the button Titles: seven titles, one a government, 23 characters each (`0x416e83`) | the leader's name | the people, the adjective, the titles |
| Accelerated Startup | normal, turn 21 or turn 41, named by their years. The later two run `0x48a428` for each civ | nothing | all of it |

**Accelerated Startup, `0x48a428(stage)`**, for every civ with a start: four advances (Horseback Riding, Ceremonial Burial, Alphabet, Bronze Working), in the second stage three more of its own choice; a city on the spot, of 3 or 5 people, with a Temple, and in the second stage a Granary, a Marketplace or Barracks by what is known; 25 to 74 gold, twice that in the second stage; units; improved ground around the city. The second stage also looks for a place for a second city, and where there is none gives advances, a building and units instead; a road seems to be laid from the city. Who knows Monarchy begins under it. The science fiction game has lists of its own. This is a port of some 1,500 instructions, with probes.

## Two faults of today's new games, met on the way

1. **The length of the game by the size of the world.** A world of 6,000 squares or more sets bit 4 of `0x607640`, one of fewer than 3,000 bit 8 (`0x4179a3`). They change the years of the turns, the cost of advances (times 5/4 or 4/5), and with bit 4 the unhappiness of large empires and more. The engine knows both bits, but a new game never sets them. So **Small and Quick Start** (2,000 squares) and **Large** (9,000) play otherwise than in the original; Normal (4,000) is right.
2. **Bit 1 of the options**, set by the original's standard and custom rules alike: barbarians who land later bring Pikemen, Musketeers and the like in place of older units (`0x46e97f`, `0x46ea49`, `0x46ea81`). Our new games do not have it.

Both need a correction, asked by new generated games only: **68719476736 (2^36)**. Communism's palace distance goes with them (`odd-rules.md`).

## Words for the setup line

Allowed by the owner, after the pattern of `race=0`: written only when the choice is made, every other line byte for byte as it is.

| Word | For |
| --- | --- |
| `combat=simple` | Simplified Combat |
| `world=flat` | Flat World |
| `restart=0` | Don't Restart Eliminated Players |
| `start=1`, `start=2` | Accelerated Startup, turn 21 and 41 |
| `rivals=9,-,14` | the opponents, a leader's number for each civ in play but the player's, `-` for Random |
| `people=`, `adjective=` | one's own tribe, coded as `name=` is |
| `titles=` | the seven titles |

A size of one's own needs no word.

## Slices

0. **The two faults and the palace distance**, alone and first.
1. **The three flags and the size.** Both clients, `totctl`, MCP. A probe for the 13 places of Simplified Combat, and what the original's map maker does with a flat world.
2. **One's own tribe**, titles with it: where the original shows them must be looked up first.
3. **The opponents.**
4. **Accelerated Startup**, the largest, with native vectors for the Original game.
