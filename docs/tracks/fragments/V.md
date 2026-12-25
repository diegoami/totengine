# Track V fragment: the Go To freeze, then two city defects

Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) run under Unicorn; *static* = read in its disassembly; *engine run* = our Rust run.
No original game was run in a window.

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

## `docs/evidence/mutations/README.md`

| `goto-loop.json` | `crates/engine/src/goto.rs` | `goto::tests` | 16 |

One more breakage survives and is not in the list: `came_back = ` for `came_back |= `, which asks only about the tile of the box itself. It is another policy, not an error:
every walk still ends, later on some maps. No walk of the vectors tells them apart.

## `CHANGELOG.md` (Unreleased)

- **A Go To over railroads no longer freezes the game** (#818). A unit that goes round in circles on free steps now stops and asks for orders, where the original asks "Continue moving
  unit?". Constantine can be played past its first turns as civ 5.

## `Makefile` (`py_compile` list)

`tools/goto_loop_check.py`

## `docs/scenario-engine-baseline.json`

No file pinned there changed in slice 1.
