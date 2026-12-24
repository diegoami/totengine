# What only Test of Time has

Design note of track Q (OpenCiv2 wave, 2026-12-24; #22, #183, #16, map work of #117). Neither OpenCiv2
reference covers this ground: both describe MGE. The base is Test of Time 1.1, `civ2.bak`, unpatched.
ToTPP changes some of it (its report in the installation names, among others, "Native transport",
"Teleporter improvement map check" and "Move unit event"), so a result here is not a result about a patched game.

Labels: **native** = `civ2.bak` run under Unicorn; **static** = read in its disassembly; **data** =
measured in the installation's files; **engine** = what our Rust does. "Unknown" means nobody has shown it.

No scenario is admitted by this note. The gates of #197 and #198 stay, and experimental entry stays experimental.

## Summary

| Extension | Engine today | Known of the original | Largest unknown |
| --- | --- | --- | --- |
| Several maps | Decodes every map, plays map 0; units and cities elsewhere become dead slots | Save framing; link table; who may cross by itself (`0x57393c`) | The crossing itself, and what a turn does on the other maps |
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
- *Static*: its four callers are the order menu (`0x4c0197`), the human's command `0x549ce7` (outside a city: first a
  transporter by `0x573c1f`, else this test, then the choice of map `0x573e89` and the crossing `0x571fa0`), and the AI at `0x50a334` and `0x516a89`.

**Unknown.** The crossing `0x571fa0` (what it costs, what happens to cargo, sight and hostile units); how `0x573e89` chooses
among several maps; building and capturing transporters; what the turn does per map (cities, sight, AI, wrapping);
which tables are per map. Pollution's counters are (track O, native).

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
kernel, not read from the rules; D and E are not used.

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
3. **Next, bounded and native: the crossing `0x571fa0` with the choice `0x573e89`**, as a kernel over supplied maps.
   With 1 it completes the human's command outside cities.
4. **Before any wiring of maps:** a decision on how `WorldState` holds several maps, since it changes the
   checkpoint. That is an owner's decision and a milestone of its own.
