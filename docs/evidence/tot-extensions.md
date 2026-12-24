# What only Test of Time has

Design note of tracks Q and T (OpenCiv2 wave, 2026-12-24; #22, #183, #16, map work of #117). Neither OpenCiv2
reference covers this ground: both describe MGE. The base is Test of Time 1.1, `civ2.bak`, unpatched.
ToTPP changes some of it (its report in the installation names, among others, "Native transport",
"Teleporter improvement map check" and "Move unit event"), so a result here is not a result about a patched game.

Labels: **native** = `civ2.bak` run under Unicorn; **static** = read in its disassembly; **data** =
measured in the installation's files; **engine** = what our Rust does. "Unknown" means nobody has shown it.

No scenario is admitted by this note. The gates of #197 and #198 stay, and experimental entry stays experimental.

## Summary

| Extension | Engine today | Known of the original | Largest unknown |
| --- | --- | --- | --- |
| Several maps | Decodes every map, plays map 0; units and cities elsewhere become dead slots | Save framing; link table; who may cross, by itself or by a transporter, where to, and what the crossing does | What a turn does on the other maps |
| `0x33` saves | Framed and read as map 0; the tail is ignored | Framing, from one scenario family | The extra byte per tile, the block after the cities |
| Extended units and advances | Any number of `@UNITS` rows; 100 advances; three of the seven `@UNITS_ADVANCED` fields read (A, C, G) | 80 unit rows, all seven fields' places in the type record | How ToTPP stores more than 80 |
| Scenario overrides | Rules, events, labels, dates and art beside the file | Search order only as far as the resource work went | Per-map terrain and rules sections |
| Macro events | Eight triggers, fifteen actions and modifiers | Dispatcher, evaluators, `@AND`, DELAY, flags, JUSTONCE, NOSCHISM | BRIBEUNIT, NEGOTIATION, several actions |
| Lua events | Nothing runs; the preflight says so | The API's vendored description; state saved as text after `LUAE` | Callback order and all semantics |

## Several maps

**Engine.** `tot_kit::parse_sav` reads all `raw[7] + 1` maps (§Multi-map framing). `boot` keeps map 0 only.
`Rules::transport_relationships` reads the links; nothing uses them. Pillage ends a transporter's near end
only. `CHANGETERRAIN` on another map does nothing. The unit AI's multi-map blocks are ported as they behave without links.

**Known of the original.**

- *Data*: Midgard's file has four maps and twelve transporter records, the Warring States files have two maps, every other file of the corpus one.
- *Static*: `0x413f3d` reads `@MAP_TRANSPORT_RELATIONSHIPS` into `0x5f5380` (three bytes an entry, count
  `0x5f5a94`): at most 16 links, both maps clamped to 0..3, until an empty line or a comment line. Unused entries are -1. The third byte is
  set to 0; `0x572aa1` would read a value other than 0 as a one-way link. Apart from the network copy nothing found
  writes the table, so it comes from the rules and not from a save.
- *Static*: the seven `@UNITS_ADVANCED` fields go to the type record at `+0x14` (A, may build), `+0x15` (B,
  barred from map), `+0x18` (C, bribe), `+0x1e` (D, build transport site), `+0x20` (E, use transport site),
  `+0x22` (F, native transport), `+0x24` (G, flags). The loader copies four words a type (`+0x1c`..`+0x22`) out of
  a save (`0x461401`): 640 bytes for 80 types, the size of the block at save offset 12. The order inside the block is not proven.
- *Native*: `0x57393c`, whether a unit may cross at its own x, y without a transporter: §Map-link transit,
  `engine::map_transit`, called by nothing.
- *Native*: the choice of map `0x573e89` (`engine::map_choice`), the crossing `0x571fa0` (`engine::map_crossing`), the
  transporter test `0x573c1f` and a transporter's far end `0x572cbd` (`engine::map_transporter`); 2,000 contexts each, called by nothing.
  In short: a crossing keeps x, y and costs no movement; a ship takes its cargo; a foreign unit there, or terrain the unit may not
  enter, refuses it and cancels the unit's order; a city refuses nobody; the current map changes with the unit, and only the new map is explored.
- *Static*: its four callers are the order menu (`0x4c0197`), the human's command `0x549ce7` (outside a city: first a
  transporter by `0x573c1f` with its far end `0x572cbd`, else this test and the choice of map `0x573e89`, then the crossing `0x571fa0`), and the AI at `0x50a334` and `0x516a89`.

- *Static*: every caller of the crossing passes mode 2. A computer civ first rolls dice in `0x574505` (not ported; in one of the two
  places its policy for the landmass can skip that). In a city the command `0x549ce7` offers something else, a list of the civ's cities on other maps
  that have improvement 35.

**Unknown.** The travel between such cities; building, capturing and removing transporters, and their byte `+11`; what the turn does per map (cities, sight, AI, wrapping).
Pollution's counters are per map (track O, native).

### What `WorldState` must hold to play several maps

From what the four kernels read and write, and from the original's change of map. Checkpoints replay orders and store no world state
(#22), so this is a question of the state and its checksum, not of a file format.

**How the original does it.** *Native* (`map-crossing.json`, `map_switch`): it has one *current* map. `0x56e2c3` changes it: it sets
`0x6762f8`, points at that map's arrays (`0x5deaa8` the tiles, `0x5dead4`.. what each civ knows of them, eleven others not identified),
exchanges the four pollution counters, loads the map's seed `0x6705a8` and five more words behind it, and copies 18 blocks. One of them
is the terrain table (792 bytes a map, from `0x66f8b0`); what the other 17 hold was not looked at. Units, cities, civs and transporters are
in single tables, and each unit and city carries its map.

| State | Today | Needed | Who reads or writes it |
| --- | --- | --- | --- |
| Tiles, landmasses, knowledge, seed, hut switch | `map: MapState`, one | one per map, all of the same size (one width and height in the original) | all four kernels |
| Current map | none | a number; a crossing changes it | choice, crossing, refresh |
| A unit's map | dropped: units elsewhere boot as dead slots | a field; a tile is then x, y **and map**, also for stacks | all four |
| A city's map | `City::map_id` is kept, the city is dead | the city alive | every city search |
| Terrain rules | one `Rules` | impassable terrain per map at least; the per-map `TERRAIN%d` sections are not read yet | transit, crossing, transporters |
| Links | `Rules::transport_relationships`, unused | nothing in the state: rules (cut at 16, maps clamped to 0..3) | transit, choice, transporters |
| Transporters | the save's records are counted, not decoded | a table of two ends and byte `+11`; saved, built and removed in play | transporters |
| Fields B, E, F of a type | not read | a reader in `tot-kit`; rules, not state | transit, choice, transporters |
| Unit bytes `+0xd` (last direction or map), `+0x10` (return and refusal counter), `+0xb` (seen by), status `0x40`, `0x100`, `0x8000` | partly | the first two decide when an automatic order stops; the engine has its own form of the others | crossing |
| Pollution counters | none (track O) | one set per map | the map change |

**Checksum.** `WorldState::checksum` mixes `self.map` and no unit map. Mix the further maps, the current map, the units' maps and the
transporters only when a world has more than one map, as `civs[].style` is mixed only where it exists: every existing fingerprint then stays.

**Order of work.** (1) `maps` and the units' map in the state, map 0 played as now, other maps loaded, checked and otherwise untouched; the
scenarios' checksums change, generated games' do not. (2) Every tile lookup takes a map: `tile_stack`, `city_at`, combat, sight, movement and
the go-to search now compare x, y only, so a unit on another map would stand in the way. This is the large part. (3) The
transporter table and fields B, E and F. (4) The command, in the order of `0x549ce7`. (5) Clients: a map switch. The turn's own work on the other maps
(growth, AI, barbarians, victory) is not covered by any kernel and needs its own probes before (4) is offered in a scenario.

**The owner's decision**: whether several maps become a milestone, and whether an unfinished stage may already play a multi-map scenario.

## `0x33` saves

**Engine.** Framed like `0x32` with 14 bytes a tile (§ToTPP 0x33 framing), read as map 0 with the preflight's gap
list. The byte that follows each map's tile records and everything after the cities are not interpreted. The writer does not extend them.

**Known.** *Data*, from the four Warring States files alone: units and cities in the classic layout, the
calendar block at the classic offset, `LUAE` with the Lua state as text, then `EVNT`.

**Unknown.** The extra tile byte (0, 1 or 2 almost everywhere), the block between the cities and `LUAE`, and whether
another ToTPP version writes the same. `civ2.bak` cannot answer: it does not write this version. A second scenario family is needed.

## Extended units and advances

**Engine.** Unit rows are not limited; units of a type without a row are counted by the preflight and cannot
move. Field A decides building, C the bribe, G the flags ported so far; B and F are inputs of the transit
kernel, E of the transporter kernel, none of them read from the rules; D is not used.

**Known.** *Static*: the unpatched loader reads 80 rows (`0x4138cb`). *Data*: every game shipped in the installation has 100 advances;
one community scenario (`Scenario/china`) has 189 unit rows and one 81, which only ToTPP can load whole.

**Unknown.** ToTPP's limits and the place of the added types in its records and saves.

## Scenario overrides

**Engine.** The clients read the scenario folder's own Rules, Events, Labels, Describe and picture files, and
its calendar and currency; what each scenario still lacks is in its preflight.

**Known.** `@SECONDARY_MAPS` and `TERRAIN%d` are section names in the original's rules reader (*static*: the strings
stand beside the transport section's). *Data*: the four extended games fill `@SECONDARY_MAPS` with one or three rows.

**Unknown.** What those sections change in play. The engine does not read them, and no scenario outside map 0 can be judged before that.

## Macro events

**Engine.** `engine::events`; the list of gaps is `scenario::event_gaps`.

**Known.** Evidence sections on flags, actions and evaluators, and track P's paired case
([`editions/case-S02-event-once.json`](editions/case-S02-event-once.json)): in ToT the one-shot mark is set before
the actions, a missed one-shot Turn event fires at turns 22 and 42, and wildcard parties are restored afterwards; our engine agreed in
all 3,413 contexts. New: §NOSCHISM.

**Unknown or missing.** BRIBEUNIT and NEGOTIATION (no such feature yet), `CHECKFLAG technology=`, DELAY with
Randomize, and actions the preflight names per scenario. Parser differences found by the way are in §NOSCHISM.

**Which piece, and why NOSCHISM (#799).** #16 lists no open branch by name; the preflight does. Of those, BRIBEUNIT and NEGOTIATION wait
for game features. `CHECKFLAG technology=` (Midgard and Fantasy) is the best next piece. NOSCHISM comes first because it stands
in eight event files of the installation, always as `defender=ANYBODY`, and since v0.26.0 ignoring it does
something wrong and not merely nothing: a civil war that the author excluded. It is one routine with one caller.

## Lua events

**Engine.** `lua-host` is an empty crate. No script runs. The preflight says that scripts beside the scenario are not run.

**Known.** *Data*: the vendored API description (`docs/refs/`), Lua 5.3 state saved as readable text.

**Unknown.** Everything that matters for play: when each callback runs, in which order against macro events, what the setters
refuse. `civ2.bak` has no Lua, so the reference would be the patched game. Nothing is started here.

## First slices

1. **Done: who may cross by itself.** `engine::map_transit`. It needs a second map in the world to be of use.
2. **Done: the civil war's gate.** `engine::no_schism`. Wiring it is small (`docs/tracks/fragments/Q.md`) and is the first
   change of this note that a scenario player would notice.
3. **Done: the choice `0x573e89`, the crossing `0x571fa0` and the transporters `0x573c1f`, `0x572cbd`.** With 1 they are the human's
   command outside cities, over supplied maps.
4. **Before any wiring of maps:** the owner's decision above. It changes the state and its checksum, not the
   checkpoint, and is a milestone of its own.
