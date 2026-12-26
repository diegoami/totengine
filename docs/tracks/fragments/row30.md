# Row 30: names of new cities (in progress)

Findings so far. **The rule (`engine::city_names`) and the counters of saves (`SaveFile::name_counters`) are ported and held; no game uses them yet.** Labels as in the [row 9 fragment](row9.md): *static* = read in the disassembly of the unpatched `civ2.bak`, *file* = read in installed files.

## The original's rule

**Native** (`tools/city_names_check.py`, 1,500 contexts of four to eight new cities each, on city files the probe writes): steps 1 to 5. *Static:* the rest.

`0x4323af(city)`, called for every new city by the routine that creates one (`0x432e91`):

1. Each of the 21 leaders has a counter, byte `0x606f4d + 60 * leader`. It goes up by one, before anything is read.
2. The list is the section of `City.txt` named by the plural of the civ's **leader row** (word `+0x54` of `0x606f00 + 60 * leader`). The file is that of the game's own folder; the common one (`0x606a30`) counts only where the folder has none, and a tribe the folder's file leaves out gets nothing from it. The counter is the line to take. Whether renamed civs of a scenario use another name than the row's is open.
3. Past the list's `@STOP` it counts on in `@EXTRA`. Past the end of that, the counter goes to 0 and it begins again with the first name; it gives up after a second try.
4. **It never asks whether a city has that name already**: not after a capture, a loss or a renaming. After the end of `@EXTRA` names come twice.
5. Without a section for the tribe it writes no name: the record keeps what stood there. What the creating routine has put there by then is open. The counter goes up all the same.
6. A person sees the name proposed (`NAMECITY`). Cancelling takes the city back and the counter goes down by one (`0x547a57`), so the same name is proposed next time.
   A counter that runs round past 255 stands on the title's line: the city is called `@HUNS` (native).
7. A new civ's leader starts at 0 (`0x4890c9`).

A name is cut at 15 characters. The section's title is compared without regard to case. **The original crashes** (null pointer at `0x48655e`) when a tribe comes to the end of its list and the file has no `@EXTRA`, or the list ends with the file and no `@STOP`. The installed files have both; here such a file will simply begin again.

## Saves keep the counters (static and file)

After the city records a file holds three bytes for each of the 21 leaders: byte `+3` (the leader is taken), **the name counter `+5`**, byte `+4` (loader `0x4600ff`, `0x46013c`, `0x460179`). `crates/tot-kit/src/sav.rs` skipped them as terrain bytes and reads the counters now. In `Hannibal.scn` they are 45, 31, 8 and 18 for the four civs, which own 45, 31, 8 and 18 cities.

So a scenario goes on where its author's game stopped, and not with the first name.

Replay: `native_city_names_vectors`, 1,500 of 1,500. Mutations: `city-names.json`, 13 of 13 killed.

## Decided (orchestrator, 2026-12-26)

The lists become an input of the session, checked by the resource identity a checkpoint already has; no text of the installation in a save. A game without them (older saves, headless callers, the demo) names cities as today and replays. A save that needs them and does not find the same is refused in plain words. The counters come from saves and scenario files.
