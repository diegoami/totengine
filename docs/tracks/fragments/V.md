# Track V fragment: the Go To freeze, then two city defects

Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) run under Unicorn; *static* = read in its disassembly; *engine run* = our Rust run.
No original game was run in a window.

## State (2026-12-25, handoff)

*Orchestrator, 2026-12-25: all three slices are merged and the registry texts below are in place; nothing of this track is left to do.*

* **Done:** all three slices. #818 is merged (PR 821); #809 and #813 are in PR 826, complete, waiting for its merge and the registry texts below.
* **Not done:** nothing of the brief. Open beside it: the findings of slice 1 (the box in the clients, slow opponent turns, the computer units' cost map) and the capital on another map (slice 2).
* **Next step:** merge PR 826, paste the registry texts of slices 2 and 3. Then the owner's word on the answer to "Continue moving unit?" (slice 1, engine policy).
* **Commands** (after `source $HOME/.config/totengine-cloud.env`, with the probe venv's `python`): `tools/goto_loop_check.py --check` (about two minutes);
  `tools/capital_search_check.py` and `tools/worked_tiles_check.py` with `--report` and `--vectors` (seconds; compare with the stored files);
  `cargo test -p engine --lib -- goto::tests yields:: connections:: workers::`.

## Slice 1: a Go To over railroads always ends (#818)

* **The original goes round in circles too** (*native probe*, `tools/goto_loop_check.py`). It ends such a walk by asking the person. The move routine counts
  (`0x550cbb..0x550dc6`, record byte `+0x10`): one for each step of the person's own unit on orders `0x0c`, fifteen more for a step straight back. At 48 the box
  `LONGMOVE`, "Continue moving unit?", comes up; any answer but "Yes" clears the orders, and the count starts again. On the two-tile loop the box comes after three or four steps
  of it. Answered "Yes", the walk never ends (*native probe*: up to 288 steps, six boxes; that nothing else ends it is *static*).
* **A computer civ's unit** is never asked; `0x51b414` spends its movement after the twenty-first run (*native probe*: 324 walks, no box, never more than 21 runs).
* **The finder is not at fault.** The engine's port goes the original's way step for step on all 324 walks (54 maps, 25 of the walks asked in circles, loops of 2 to 8 tiles).
* **The engine had no such count.** Engine policy, not native: no box is shown (the engine cannot ask in the middle of an order). The walk answers "No" when it has come back to a
  tile and "Yes" otherwise. So a walk has at most as many steps as the map has tiles, and 48 more; a journey over 48 railroad tiles goes on as before.
* **How common.** *Engine run*: of 21,600 walks over random railroad maps of the probe's kinds, 1,430 went round for ever before the fix, 1,410 of them between two tiles.
* **`Const.scn`**, civ 5, `builtin-1`, seed 1 (*engine run*, release build): turns 4 to 12 played, every turn ended at once.

| Integration level | #818 |
| --- | --- |
| A specification identified | no; no OpenCiv2 text was consulted |
| B original behaviour established | yes, native probe |
| C independent Rust | yes, `goto::StepCount`, `WorldState::walk_goto` |
| D checked against original execution | yes, 324 whole walks |
| E called by the engine | yes, every Go To of a person |
| F exercised in an ordinary game | yes, `Const.scn` for nine turns |
| G exposed in the client | partly: the unit stops and asks for orders; the box itself is not shown |

### Findings of slice 1, not fixed

1. **The box is not in the clients.** To show it, a walk must be able to stop at a question and be continued: `Command::GoTo` again is already "Yes" (it starts a new count). It needs
   `client/**` and `human.rs`.
2. **Opponents' turns are slow in a big scenario.** *Engine run*: `Const.scn` takes 10 to 16 seconds a round in a release build; stack samples stand in
   `research::TechTree::from_rules`, called again for every question to `active_wonder_city`.
3. `native_ai/step.rs` empties the finder's cost map at every step, where the original keeps it for the whole game; a computer unit's circle can differ from the original's. It ends in any case.

## Slice 2: razed capitals and two Palaces (#809)

* **Both claims hold** (*native probe*, `tools/capital_search_check.py`, 600 worlds; the whole search read, *static*, `0x4c13fe..0x4c18aa`). A razed city (id 0) is skipped. A
  city with a Palace of its own takes its connection from another Palace city when there is one.
* **More exact than the issue.** (1) A city *with* a Palace takes the **first** other Palace city by slot, not the nearest. (2) Its own answer (1, or 2 with Railroad) stands when
  the other is on another landmass, and is replaced, even by 0, on the same one. (3) Two Airports count only across the water. (4) With every Palace 32 or more away the first
  slot is still the capital, at distance 32.
* **The engine** had 156 of the 600 contexts wrong and has none now, where it holds the facts. `WorldState::capital_search` answers the distance, the waste exemption of #804 and the connection.
* **Not settled in the engine:** a capital on another map. The original compares landmass numbers of the two maps; the engine holds one map. It leaves the city what it has of its
  own, as before: 17 of 68 such contexts differ in the connection, and 1 of the 1,000 of `palace-waste-vectors.txt`, by four shields.
  A city razed on another map cannot be told from a living one there.

## Slice 3: citizens on airbases and transporters (#813)

* **The claim holds** (*native probe*, `tools/worked_tiles_check.py`, 400 radii, 7,245 tiles on the map). Only `& 0xC2 == 0x02` with an owner blocks a tile. Worked: an airbase `0x42`, a transporter or a polluted
  city's byte `0x82`, a polluted airbase `0xc2`, and a city's bit without an owner. The engine now asks `city_owner_at`.
* The yields of such tiles were already right: food, shields and trade of all 21 tiles agree.

| Integration level | #809 | #813 |
| --- | --- | --- |
| A specification identified | no | no |
| B original behaviour established | yes, native probe | yes, native probe |
| C independent Rust | yes, `WorldState::capital_search`, `capital_connection` | yes, `WorldState::worker_availability` |
| D checked against original execution | yes, 600 contexts, and the older 1,000 | yes, 400 radii, and the 156 stored ones |
| E called by the engine | yes: corruption, waste, city totals | yes: worker allocation, the city window's clicks |
| F exercised in an ordinary turn or game | partly: every campaign test calls it; none was checked to raze a capital | partly: every city phase calls it; none was checked to have an airbase |
| G exposed in the client | yes, the city window's numbers | yes, the tile can be clicked |

## `docs/evidence/README.md`

New section after "Go To (#562)":

> ## A Go To whose steps are free (#818)
>
> `tools/goto_loop_check.py` runs whole turns of the unpatched `civ2.bak` on 50 x 34 railroad worlds: the person's turn `0x47355b` with the choice of the unit `0x4728c3`, the unit loop
> `0x473127`, the Go To step, finder, coarse regions and move routine under it, and the computer's unit loop `0x51b414` (the unit AI `0x50ee31` replaced by "nothing to do").
> 324 walks each (`goto-loop-vectors.txt`, `goto-loop.json`), replayed by `goto::tests::native_go_to_loop_vectors`: every step, every box, the end, the movement and the random state.
>
> - The finder does send a unit round in circles, of 2 to 8 tiles here. Free steps never end by movement.
> - **Person:** after a successful step of the person at the screen on orders `0x0c` (or an automated unit, *static*), record byte `+0x10` rises by 1, and by 15 more when the direction is
>   the reverse of the last (`+0x0d`). From `0x30` on, the box `LONGMOVE` ("Continue moving unit?") comes up: answer 0 goes on, any other clears the orders and the automated mark; the byte is 0 again.
>   Any other step sets it to 0; so do the choice of the unit (`0x4729e1`) and the turn start (`0x47023e`) (*static*).
> - **Computer:** no box. The twenty-first run spends the movement.
> - A free step goes on inside `0x473127` (`0x54f402`); one that costs returns to `0x47355b`, which keeps the unit and its count.
> - *Engine policy:* `goto::goes_on` answers the box: "No" once the walk has come back to a tile.
> - *Not reached:* other units, cities and villages on the way, orders `0x1c`, ships, aircraft, a step onto another map (`0x57273d`, *static*: the same count).

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/goto_loop_check.py --check
```

In "T1-4 city totals", after the **Waste** lines:

> The capital (`0x4c13fe`, `tools/capital_search_check.py`, 600 contexts, `capital-search-vectors.txt`, #809): the nearest other living city of the civ with a Palace, the first slot on a tie, at
> distance 32 at most; for a city with a Palace of its own, distance 0 and the first other slot. Razed cities do not count, cities on another map do. Connection: 1 of its own Palace, 2 with
> Railroad; with another Palace city on the same landmass the road or railroad to that one instead; 1 with an Airport at both ends on different landmasses.

In "Native workers and combined city totals", after the availability paragraph:

> A tile is another city's only when `& 0xC2 == 0x02` and it has an owner (`0x57042e`): citizens work airbases and transporters (`tools/worked_tiles_check.py`, 400 radii,
> `worked-tiles-vectors.txt`, #813).

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/capital_search_check.py --report docs/evidence/capital-search.json --vectors docs/evidence/capital-search-vectors.txt
CIVTOT_HOME=/path/to/CIVTOT python3 tools/worked_tiles_check.py --report docs/evidence/worked-tiles.json --vectors docs/evidence/worked-tiles-vectors.txt
```

## `docs/evidence/mutations/README.md`

| `capital-search.json` | `crates/engine/src/yields.rs` | `yields::` | 14 |
| `capital-connection.json` | `crates/engine/src/connections.rs` | `capital` | 9 |
| `worked-tiles.json` | `crates/engine/src/workers.rs` | `workers::` | 6 |

Six entries of `palace-waste.json` were pointed at the new lines of the same rule.

| `goto-loop.json` | `crates/engine/src/goto.rs` | `goto::tests` | 16 |

One more breakage survives and is not in the list: `came_back = ` for `came_back |= `, which asks only about the tile of the box itself. It is another policy, not an error:
every walk still ends, later on some maps. No walk of the vectors tells them apart.

## `CHANGELOG.md` (Unreleased)

- **A Go To over railroads no longer freezes the game** (#818). A unit that goes round in circles on free steps now stops and asks for orders, where the original asks "Continue moving
  unit?". Constantine can be played past its first turns as civ 5.
- **A destroyed capital no longer lowers corruption and waste** (#809), and a civilization with two Palaces gets the original's waste.
- **Citizens can work a tile with an airbase or a transporter** (#813), as in the original.

## `Makefile` (`py_compile` list)

`tools/goto_loop_check.py tools/capital_search_check.py tools/worked_tiles_check.py`

## `docs/scenario-engine-baseline.json`

No file pinned there changed in any of the three slices.
