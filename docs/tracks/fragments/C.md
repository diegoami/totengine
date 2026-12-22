# Track C fragment: the human player's unit loop

Everything below is ready to paste. The module does not compile into the crate until the first item is in.

## crates/engine/src/ai_ferry.rs

Add after `pub mod hold;`:

```rust
pub mod human_loop;
```

## Makefile

In the `python3 -m py_compile tools/unit_orders_check.py …` line, after `tools/ai_loop_check.py`:

```
tools/ai_human_loop_check.py tools/ai_human_turn_check.py
```

## docs/evidence/README.md

New section, after "The computer civ's unit loop (`0x51b414`)" and its "Where the unit AI stands" paragraph:

---

## The human player's unit loop (`0x473127`), wait loop (`0x4734b9`) and turn (`0x47355b`)

The loop that runs the dispatcher for the human player's automated units, and the two routines around it. [`tools/ai_human_loop_check.py`](../../tools/ai_human_loop_check.py)
([`ai-human-loop.json`](ai-human-loop.json), [`ai-human-loop-vectors.txt`](ai-human-loop-vectors.txt)) calls `0x473127` and `0x4734b9` whole (`Original.call`) over 2,000 random unit tables;
[`tools/ai_human_turn_check.py`](../../tools/ai_human_turn_check.py) ([`ai-human-turn.json`](ai-human-turn.json), [`ai-human-turn-vectors.txt`](ai-human-turn-vectors.txt)) calls their caller `0x47355b`
whole over 2,000 more, with both loops native inside it. The world is a bare table of 16 units (slot 0 live in most cases) and 8 unit types. The dispatcher `0x51b2bf`, the order pass `0x4a399a`, the message
pump `0x40bf70`, the tutorial's `0x472ce8` and `0x477090`, and in the turn the next-unit choice `0x4728c3` and the cursor modes `0x472ada`/`0x472864` are recorded stubs that take the case's script: an answer and
one effect on the state (movement spent, orders, the automated mark, another active unit or none, a changed unit count, a gate). An exhausted script ends the turn. All other callees are recorded with their arguments; the unit
test `0x56c960`, the moves left `0x568f99` and the spend-all-movement `0x56cddc` run natively. Port: [`engine::ai_ferry::human_loop`](../../crates/engine/src/ai_ferry/human_loop.rs) (**not wired**;
`native_human_loop_vectors`, `native_human_turn_vectors`; **183 breakages**, all killed, and 4 documented equivalents, [`mutations/ai-human-loop.json`](mutations/ai-human-loop.json)).

- **Unit loop.** It serves the active unit `0x60764e` while the unit test holds (alive, on the map, of the civ `0x607655`, orders not 2 or 3, movement left, flag `2` of `+6` clear), the waiting flag `0x5d1574` is set or the resume byte
  `0x5dd1c4` is 2, the turn and the game run (`0x5f5a6c`, `0x5d156c`), the unit count `0x607666` is unchanged and the player's civ `0x67a6e0` is present (`0x60765b`). An automated unit (bit `0x8000` of `+6`) runs the dispatcher; after the
  **twenty-first** run (`inc`, `cmp 0x14`, `jle`; every spend in the vectors follows 21 dispatcher calls) its movement is spent. Another unit runs `0x4a399a`, and when that answers 0 the pump `0x40bf70` gives the player the keyboard. The answer is 1 when that
  happened. With no round run, no unit is active afterwards (`0x60764e` = -1).
- **Resume.** The move routine sets `0x5dd1c4` to 2 (`0x54f402`, read only). The loop then sets the waiting flag again and clears it in the same round unless the active unit is on go-to orders (`0x0c`).
- **Native quirk.** The automated test, the order pass and the spending use the slot that was active when the loop began (`[ebp-0x1c]`, not updated in the loop); the unit test and the go-to test read `0x60764e` each round.
- **Tutorial, not debugging.** The block behind `0x60763b & 1` is the tutorial: the boxes come from the file named at `0x5d0a14` ("TUTORIAL"), and `0x5d5180` is "DAMAGE". For an idle unit that is not automated, a role-5 unit that can move gets the settler advice
  `0x472ce8` (read, **not ported**: keys FERTILE, TAXES, BUILDCITY, EXPAND1, MINING, IRRIGATE, ROAD in the data beside it); any other attacker with 5 or more damage gets the box once below a third of its hit points (`0x607644` bit `0x80`) and once from a third
  (`0x40`, which sets both bits), when `0x6031b8` is 0 and its type has no range. The bits are set even when the box is held back.
- **Wait loop.** `0x4734b9` pumps messages while there is no active unit, until the waiting flag, the turn, the game, the cursor mode `0x67a6e8` (must be 0) or the unit count changes.
- **Turn.** `0x47355b` starts with no active unit, then per round: chooses the next unit (`0x4728c3`) unless the active one can go on, is on the current map and the unit count is unchanged, else shows it; runs the unit loop or, with no active unit, the wait loop; and stops when
  the turn or the game ends or the player's civ is gone. With no unit left, the player given the keyboard earlier, `0x60763b & 0x40` clear and mask `2` of `0x60763e` clear, the turn ends at once. At the end, when `0x607652` is not 0, every live unit of the civ has its
  movement spent. A game that has ended (`0x5d156c` = 0) skips the whole end.
- **Native quirk.** The turn's postponed network calls (`0x5d4f80`, 8 marks) are meant to test the marked civ, but the mark is cleared before it is read (`0x4735e2`, then `0x4735f5`), so civ 0 is always tested; ported as is.

Not established: what the callees recorded by address do (`0x450421`, `0x5b0a5c`, `0x5346be`, `0x4bf9b6`, `0x524466`, `0x45a4b0`, `0x41af00`). `0x4a399a` is ported elsewhere (`engine::unit_orders`) and is a scripted answer here.

---

In "Where the unit AI stands", replace "what is not: the human player's unit loop `0x473127` (a UI event loop that calls the dispatcher for automated units, counts twenty runs and spends the unit's movement as the computer loop does), a composed
replay" with "the human player's unit loop `0x473127` is ported below; what is not: a composed replay".

In "Automate Settler" (the paragraph "Found by reading, not run: the human's unit loop **`0x473127`**"), replace "and spending the unit's movement (`0x56cddc`) after 20" with "and spending the unit's movement (`0x56cddc`) after the twenty-first
(run natively since: §The human player's unit loop)", and "goes to `0x472ce8` (not read)" with "goes to the tutorial's settler advice `0x472ce8`".

## docs/evidence/mutations/README.md

Table row, after `ai-loop.json`:

```
| `ai-human-loop.json` | `crates/engine/src/ai_ferry/human_loop.rs` | `native_human` | 183 (+4 equivalents, below) |
```

Paragraph, after the unit loop's equivalents:

The human loop's equivalents (`ai-human-loop.json`; not in the file, each run and survived): the unit test's lower bound (`slot >= 0`: the port reads a negative slot as a dead unit, which the alive test rejects; a live unit in slot 0 is in the vectors and the `> 0`
mutation is killed); the round's `game == 0` test at the turn's end (a game that ended after the loops has already returned, and on the other path into the test the turn flag is 0); and the turn's two writes of the waiting flag (`waiting = 1` before the
loops, which both set it themselves, and `waiting = 0` after them, which both have cleared it). A replay fails after 10,000 recorded calls, so a breakage that never ends is killed quickly instead of filling the memory.

## AGENTS.md

New step, after the hundred-and-fifteenth:

The hundred-and-sixteenth step ports **the human player's unit loop** `0x473127` with the wait loop `0x4734b9` and their caller, the turn `0x47355b` (`engine::ai_ferry::human_loop`, `tools/ai_human_loop_check.py`, `tools/ai_human_turn_check.py`, 2,000 native
contexts each, 183 breakages killed, evidence §The human player's unit loop). An automated unit's movement is spent after its **twenty-first** dispatcher run, and the block behind `0x60763b & 1` is the tutorial. Callees are a trait (`HumanCallees`) that
changes the state. **Not wired.** **Not ported:** the settler advice `0x472ce8`, the next-unit choice `0x4728c3`/`0x56cb3d`. **Open:** a composed replay of the whole `0x50ee31` and the wiring decision (the owner's call).

In the hundred-and-fifteenth step, drop "the human player's unit loop `0x473127` (UI), " from **Open**.

## docs/remote-handoff.md

In "THE UNIT AI IS BLOCK-COMPLETE", replace "Not ported: the human's unit loop `0x473127` (UI), a composed whole-function replay" with "The human's unit loop `0x473127`, wait loop `0x4734b9` and turn `0x47355b` are ported too
(`engine::ai_ferry::human_loop`, step 116). Not ported: a composed whole-function replay". Add to its lessons: the base harness also stubs `0x5346be` and `0x40d7e7` (`airlift_paradrop_check.STUBS`), `0x58fa3b` (`sea_transport_check.STUBS`) and
`0x472ada`; to record such a stub, override the method that makes it (`_value`, `_fixed`, `_stub`, `_activate`) instead of hooking the address again.

In the "Also not modelled" paragraph, replace "the unit AI dispatcher `0x51b2bf`'s caller loops (`0x473127` human, `0x51b414` computer) and the 20-run bound of an automated unit; the shared tails" with "the shared tails" (both loops and the bound are ported).

## CHANGELOG.md

Under `[Unreleased]`:

- **The human player's unit loop, wait loop and turn are ported** (groundwork, not wired): `0x473127`, `0x4734b9` and `0x47355b` (`engine::ai_ferry::human_loop`), 4,000 native contexts (`tools/ai_human_loop_check.py`, `tools/ai_human_turn_check.py`),
  183 mutations killed. An automated unit of the human player runs the unit AI at most twenty-one times before its movement is spent.

## For the orchestrator (not a registry text)

- `crates/engine/src/ai_ferry/units_loop.rs` and the evidence of `0x51b414` say "the twentieth run". The port's code (`runs > 0x14`) is right, but the count passes 20 at the 21st count, and a unit neither on go-to orders nor in the air counts two for each run, so it gets eleven runs.
  Only the prose is off; those files are not track C's, so nothing was changed.
- The brief says the special cases sit behind a debug flag and that the movement is spent at the twentieth run; the disassembly and the vectors show the tutorial option and the twenty-first.
