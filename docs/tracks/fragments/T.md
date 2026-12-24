# Track T fragment: crossing between maps

Three native-checked kernels that **nothing calls**, and the note on what several maps would take. No rule, state, save, checkpoint,
scenario or client changed. Labels: *native probe* = `civ2.bak` (Test of Time 1.1, unpatched) run under Unicorn; *static* = read in its
disassembly. No original game was run. ToTPP's report names a fix "Native transport": the patched game may answer differently, and nothing here is about it.

* `crates/engine/src/map_choice.rs`, `tools/map_choice_check.py`: the choice of map `0x573e89`.
* `crates/engine/src/map_crossing.rs`, `tools/map_crossing_check.py`: the crossing `0x571fa0`.
* `crates/engine/src/map_transporter.rs`, `tools/map_transporter_check.py`: the transporter test `0x573c1f` and the far end `0x572cbd` (mode 1).
* `docs/evidence/tot-extensions.md`: "What `WorldState` must hold to play several maps".

The crossing was not split: it is one routine, and everything it calls on the way ran unchanged except what is listed below.

## Integration levels (owner's supplementary rules, 1)

| | Choice of map | Crossing | Transporters |
| --- | --- | --- | --- |
| A specification identified | no: neither reference covers ToT's maps (track Q); neither was opened | no | no |
| B original behaviour established | yes, native probe | yes, native probe; network games not | yes, native probe, for a transporter that exists |
| C independent Rust kernel | yes, `engine::map_choice` | yes, `engine::map_crossing` | yes, `engine::map_transporter` |
| D kernel checked against original execution | yes, 2,000 contexts | yes, 2,000 contexts | yes, 2,000 contexts |
| E called by the engine | **no** | **no** | **no** |
| F exercised in an ordinary turn or game | **no** | **no** | **no** |
| G exposed in the client | **no** | **no** | **no** |
| Production caller | the human's command `0x549ce7`, the AI at `0x50a377`, `0x516adb` | the same, `0x50a3b1`, `0x516b46`, `0x516c63` | the command, the AI at `0x516bbc`, the site search `0x57448f` |
| Missing | several maps in `WorldState`, field F | several maps, the current map, the refresh per map | the transporter table, field E |
| Would wiring change default behaviour | no: generated games have one map and no link | no | no |
| Smallest wiring task | stage 1 of the note: further maps and the units' map in the state | the same | decode the save's 14-byte records |
| Issue | #22, #183 | #22, #183 | #22, #183 |

## Findings

* **A crossing costs no movement** (*native probe*: every loss of movement in the contexts comes with a refusal or a missing map). It also refuses
  no unit for having none left; whether the callers do was not looked at.
* **The three tests do not agree with each other** (*native probe*). `0x57393c` refuses a barred map (field B), any city there and impassable
  terrain; the choice looks at neither the barred map nor the terrain; the crossing looks at the terrain only; the transporter test at no
  city, sea or barred map. So a player with two links may pick a barred map, and the crossing puts a unit into a foreign city that has nobody
  in it (25 contexts) without taking it.
* `0x57393c` asks for the whole stack of a type with a hold, but only a **ship** takes anybody along.
* A refusal cancels the unit's order; every caller passes mode 2 (*static*), so the discovery of a hidden submarine (mode bit 0) is reached
  by the probe and by no caller found.
* `0x5724f9..0x57259e` is dead code: it needs the unit's owner to differ from the unit's owner.
* The original clears the flag of the tile it leaves only when nobody stays, and keeps its owner, as an ordinary move does.
* The engine's `MapState::hut_at` still lacks two conditions of `0x57093f`, impassable terrain and the per-map switch (known); the kernel has its own test.

## What was replaced, and what was not reached

* Choice: the menu object (its entries, greyed ones and first entry are recorded, the pick is an input), the text lookup `0x486659`. When the text is
  missing the original shows no menu and answers no map (43 contexts); not ported. Not reached: a negative turn, more than 16 links.
* Crossing: the refresh `0x41f704` and the hut's outcome `0x54ab80` are recorded, each with one varied effect; the question `0x436000` is answered; texts,
  redraws, pauses, the message pump and the resource pictures do nothing. In 400 further contexts the refresh ran unchanged with a
  lone unit: it explored tiles on the new map only, for the unit's civ only. `engine::refresh` was not composed with the kernel. Not reached: network
  games, a unit off the map or not on the current map, `0x5de648` other than 0, a broken stack list.
* Transporters: nothing is replaced. Without a live transporter `0x573c1f` reads the 14 bytes before its table; its callers look at the tile first, the
  probe does not run it there (502 contexts run the far end only). `0x572cbd` modes 2 and 3 were not run.

## Mutations

155 of 155 killed (26, 111, 18), no equivalents. `tools/mutation_check.py` ran in a small workspace holding the same kernel files, tests and
vectors, so that a mutation compiles in a second; the records run in the repository as they are. The first run let five through; the
probe then got cases with two civs on a tile, unseen submarines, empty foreign cities and huts on impassable terrain.

## Wiring (nothing below is done)

The order is in the note. For the kernels themselves: `map_crossing::Callees::refresh` is `engine::refresh` on the new map,
`Callees::hut` is `huts.rs`, `Setting::allowance` is `movement_allowance`, `Setting::policy_one` is the civ's policy byte `0x5f7270` for the
landmass (decision 0010 needs it too). Stack links become `stack_pos`; `place_at_head` and `select_cargo` of `transport.rs` do
nearly the same for an ordinary move and could be compared with `Passage::detach`, which also has carriers, submarines and a computer
civ's garrison rule.

## What the references contributed (supplementary rules, 6)

Cleanroom: nothing. Reconstruction: nothing. Neither was opened or restored. Existing Rust confirmed: the ship-first order and the cargo
order of `transport.rs` (its description, against the original's routine), the hut pattern. Found wrong: nothing.

## `docs/evidence/README.md`

In §Map-link transit replace nothing; add after it:

### Choice of map (#22, #183)

`tools/map_choice_check.py` executes `0x573e89(unit, x, y, map)` whole: 2,000 contexts, 824 with a map, 212 with a menu. The arguments x, y and map are not read.

* Reachable are the other ends of the links field F allows; open are those without an owned city, without a foreign unit and with sea or
  land as here (aircraft: either) at the unit's x, y.
* A human gets a menu of the reachable maps, closed ones greyed and the first open one chosen, when there are two or more; a single one is
  taken without a question, or is no map when closed.
* A computer civ takes the only open map, or the first open one from `(turn + unit number) mod maps` on.
* Field B (barred) and impassable terrain are not asked.

`engine::map_choice` replays it (`native_map_choice_vectors`; 43 contexts without the menu's text are checked for the original's answer only); 26 of 26
mutations killed. **Not wired.**

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/map_choice_check.py --report docs/evidence/map-choice.json --vectors docs/evidence/map-choice-vectors.txt
```

### Crossing to another map (#22, #183)

`tools/map_crossing_check.py` executes `0x571fa0(unit, map, mode)` whole on up to about fifteen units and four maps: 2,000 contexts, 913 crossings, 236 of them
with company. Recorded or answered: the refresh, the hut's outcome, the question, texts and redraws.

* Refused, in order: impassable terrain for land and sea units (unless field G has `0x10`), a unit on a tile of another civ, land unit to
  sea, ship to land. A city refuses nobody.
* A crossing costs no movement. A ship takes its cargo (own sentries first, up to the hold; 20 for barbarians; carriers and
  submarines air units and missiles); the group heads the stack there, an unarmed unit goes to the bottom.
* The group's seen-by byte is cleared, then the tile's owner sees it. The current map changes; the refresh explores the new map only (400 contexts).
* Byte `+0xd` keeps the map number. For a unit on automatic orders each crossing counts 1, and 16 when that byte with bit 2 flipped is the
  new map; at 48 the player is asked whether it shall stop.
* A refusal cancels the order; a computer civ's unit loses its movement at the twentieth, one on automatic orders at once.
* Map -1 spends the movement and answers yes.

`engine::map_crossing` replays all contexts with tiles, units, calls and their order (`native_map_crossing_vectors`); 111 of 111 mutations killed. **Not wired.** The report
also lists what the change of map `0x56e2c3` copies.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/map_crossing_check.py --sight 400 --switch --report docs/evidence/map-crossing.json --vectors docs/evidence/map-crossing-vectors.txt
```

### Transporters between maps (#22, #183)

`tools/map_transporter_check.py` executes `0x573c1f(unit, x, y, map)` (1,498 contexts, 500 allowed) and `0x572cbd(1, x, y, map)` (2,000 contexts, 1,421 with a far end) whole, with nothing replaced.
A unit may use a transporter when a link that field E allows joins its two maps, no foreign unit stands at the unit's x, y on the other map, and the terrain
there is not impassable for it. City, sea or land, field B and byte `+11` (except -1, removed) are not asked.

`engine::map_transporter` replays it (`native_map_transporter_vectors`); 18 of 18 mutations killed. **Not wired.**

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/map_transporter_check.py --report docs/evidence/map-transporter.json --vectors docs/evidence/map-transporter-vectors.txt
```

## `docs/evidence/mutations/README.md`

| `map-choice.json` | `crates/engine/src/map_choice.rs` | `map_choice::` | 26 |
| `map-crossing.json` | `crates/engine/src/map_crossing.rs` | `map_crossing::` | 111 |
| `map-transporter.json` | `crates/engine/src/map_transporter.rs` | `map_transporter::` | 18 |

## `CHANGELOG.md` (Unreleased)

- Research: `engine::map_choice`, `engine::map_crossing` and `engine::map_transporter` (where a unit crosses to, what the crossing does, who may use a
  transporter), checked against the original and not yet used by the game (#22, #183).

## `AGENTS.md` ("Kernels of the OpenCiv2 wave that nothing calls")

(track T) `engine::map_choice` (`0x573e89`), `engine::map_crossing` (`0x571fa0`) and `engine::map_transporter` (`0x573c1f`, `0x572cbd`) join `engine::map_transit`: they wait for
several maps in `WorldState`. What that takes: `docs/evidence/tot-extensions.md`, "What `WorldState` must hold to play several maps".

## `docs/remote-handoff.md`

Where the transit test is named as waiting for `0x573e89` and `0x571fa0`: both are ported.

## `Makefile`

Add to the `py_compile` list: `tools/map_choice_check.py tools/map_crossing_check.py tools/map_transporter_check.py`.

## `docs/scenario-engine-baseline.json`

Stale because of `lib.rs` (three `pub mod` lines). Not refreshed, nor the inventory.

## Issues #22 and #183

Nothing to close. The owner's decision they wait for is at the end of the note.
