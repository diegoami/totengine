# Row 18: scenario gaps (cities on the second map, ANYUNIT, the treasury's yearly limit)

Issues #864 (Lab), #866 and #865, rows 18 to 20 of `docs/codex-goal.md`. Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) under Unicorn; *static* = read in its
disassembly; *file* = read in the installed files and checked for consistency; *engine run* = our Rust; *engine policy* = our choice. No original game was run.

## #864: Warring States has its cities on the second map

**Cause.** The `0x33` files are read correctly; the zero was ours. All cities stand on the file's **second** map (map 1). The engine plays map 0 only and keeps the others as dead slots, and
`totctl boot` counted the living without saying so.

**What the reading rests on** (*file*; `civ2.bak` does not read version `0x33`):

| File | Cities (header) | On map 1 | Different tiles | City bit on the tile | Tile's owner is the city's | Live units map 0 / map 1 |
| --- | --- | --- | --- | --- | --- | --- |
| `Warring States.scn` | 120 | 120 | 120 | 116 | 120 | 1,321 / 120 |
| `Hu_Auto.SAV` | 120 | 120 | 120 | 116 | 120 | 1,305 / 120 |
| `deiYan.sav` | 122 | 122 | 122 | 122 | 122 | 1,318 / 122 |
| `deiQin.sav` | 132 | 132 | 132 | 132 | 132 | 1,503 / 132 |

Every name is valid, every coordinate a real tile, every unit type is below 189, every home city exists. Units, civs, maps and calendar were established in #331.

**New: ToTPP's section list** (*file*). Where a classic save has its `EVNT` block (1,953 bytes after the cities with one human leader; Midgard), a `0x33` file has a `u32` count and that many
sections: `u32` length, four capitals, the bytes. Then the file ends or `EVNT` follows. All four files frame to their last byte: `UNIT` 10,585 (one byte 189, then 56 for each of the 189 unit types),
`LAND` 273 (twelve place names with coordinates on map 1), and in `deiYan`/`deiQin` `LUAE`, the saved Lua state (5,472,530 and 5,477,285). The contents are not decoded further.

**What `boot` says now** (also the MCP tool `save_summary`), after `units / cities`, which still counts what is played:

- a file with several maps: a line for each map (live units, cities, cities on a city tile and on their owner's tile), then `not supported : playing more than one map; ...`;
- a `0x33` file: a `not supported` line for each ToTPP section, or that the data does not frame, and one for an `events.lua` beside the file;
- a file with one map and an older version: nothing new.

**What does not work:** a Warring States game with its cities. That needs several maps in play, which the owner has parked; the map `boot` plays holds armies only.
The scenario preflight already said how many units and cities are left out.

`parse_sav` and `engine::boot` are unchanged, so every file is read as before: over the 47 installed saves and scenarios the report of 38 is byte for byte the same, and 9 with several maps (Fantasy 2, Midgard 3, Warring States 4) only gain lines (*engine run*).

## `docs/evidence/README.md`

After "ToTPP 0x33 framing (#331)", add:

> ### Warring States: cities on the second map (#864)
>
> All cities of the four Warring States files stand on map 1: 120, 120, 122 and 132, each on a tile of its own whose owner nibble is the city's owner. The engine plays map 0, so a booted world has
> none; `totctl boot` lists the records of each map and names what is left out. 1,953 bytes after the cities (one human leader) stands ToTPP's section list: `u32` count, then `u32` length, a
> four-letter name and the bytes (`UNIT`, `LAND`, `LUAE`), up to the end of the file or the classic `EVNT` block. The `LUAE` lengths of §T0-7 are 4 bytes short.
> Re-derived by `crates/totctl/tests/boot_maps.rs`.

## `docs/evidence/mutations/README.md`

| `boot-maps.json` | `crates/tot-kit/src/coverage.rs` | `boot_maps`, with `-p tot-kit -p totctl --lib --test boot_maps` after the list | 17 |

`tools/mutation_check.py` takes cargo arguments after the list, in place of `-p engine --lib`.

## `CHANGELOG.md` (Unreleased)

- **`totctl boot`** says how many units and cities a file holds on each of its maps, and names what is not supported: further maps, ToTPP's own sections, Lua events (#864).

## `docs/scenario-engine-baseline.json`

Stale: `crates/totctl/src/main.rs` (#864). Not refreshed.
