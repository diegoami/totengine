# Row 30: names of new cities (in progress)

Findings so far. **Nothing is built and no probe is written.** Labels as in the [row 9 fragment](row9.md): *static* = read in the disassembly of the unpatched `civ2.bak`, *file* = read in installed files.

## The original's rule (static)

`0x4323af(city)`, called for every new city by the routine that creates one (`0x432e91`):

1. Each of the 21 leaders has a counter, byte `0x606f4d + 60 * leader`. It goes up by one, before anything is read.
2. The list is the section of `City.txt` named by the plural of the civ's **leader row** (word `+0x54` of `0x606f00 + 60 * leader`), first in the game's folder, then in the second path `0x606a30`. The counter is the line to take. Whether renamed civs of a scenario use another name than the row's is open.
3. Past the list's `@STOP` it counts on in `@EXTRA`. Past the end of that, the counter goes to 0 and it begins again with the first name; it gives up after a second try.
4. **It never asks whether a city has that name already**: not after a capture, a loss or a renaming. After the end of `@EXTRA` names come twice.
5. Without a section for the tribe in either folder it returns and writes no name. What stands in the record then is open.
6. A person sees the name proposed (`NAMECITY`). Cancelling takes the city back and the counter goes down by one (`0x547a57`), so the same name is proposed next time.
7. A new civ's leader starts at 0 (`0x4890c9`).

## Saves keep the counters (static and file)

After the city records a file holds three bytes for each of the 21 leaders: byte `+3` (the leader is taken), **the name counter `+5`**, byte `+4` (loader `0x4600ff`, `0x46013c`, `0x460179`). `crates/tot-kit/src/sav.rs` skips them and calls them terrain bytes. In `Hannibal.scn` they are 45, 31, 8 and 18 for the four civs, which own 45, 31, 8 and 18 cities.

So a scenario goes on where its author's game stopped, and not with the first name.

## To decide

The engine sees `Rules.txt` and the events, not `City.txt`. A checkpoint replays inputs, so it must find the same lists again. Either the lists join the session's inputs, checked by the resource identity a checkpoint already has, or the names a game may need go into its journal. The first keeps text of the installation out of saves and is what I would do.
