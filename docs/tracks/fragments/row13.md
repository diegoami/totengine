# Row 13 — a person's Go To goes round the units that stand there now (#803)

The last part of row 13 of [the goal list](../../codex-goal.md); the computer units' half came with [row 7](row7.md). Branch `claude/row10-13-person-goto-settlers`. No save, checkpoint or version change. No original game was run.
Labels: **native** = `civ2.bak` (Test of Time 1.1, unpatched) under Unicorn, **static** = read in its disassembly, **engine run**, **policy**.

## What the original's person sees

`tools/goto_units_check.py`, **native**: 1,000 cases on 40 maps with walls of ocean and narrow gaps. Units of the person and of three other civs (at war, at peace, allied) stand about the gaps and make 9,131 ordinary steps through the whole move routine `0x54c69b`; then the person's turn `0x47355b` runs, the person gives the walker a Go To
at the message pump, and the walk goes on for up to three turns.

* **The bits are right.** After every step and every walk the unit bit (byte `+1`, bit 0) and the owner nibble of all 850 tiles say what the unit records say: 0 wrong tiles.
* **The search asks the map, not the person's knowledge.** In about half of the cases the person has never seen a tile; the walks obey the same rule.
* So the original's person goes round a rival's unit that stands in the way now, seen or not, and through a gap that a rival has left.

**The engine, before**: ordinary moves write a tile's owner but not its unit bit. **Engine run**: with the bits from before the steps 139 of the 1,000 walks differ from the original's (34 of the 250 that the test plays so). **Now**: all 1,000 are equal step for step, with place, movement, orders and the random state after each turn.

## What was done

* `WorldState::with_live_units` puts a question with the live units' bits and owners on the map and puts the stored ones back. Asked so: the step finder of a person's Go To (route search and coarse regions), and Set Home City outside a city (`0x4a3a6f`: whose units hold an airbase, `0x57054f`).
* **A game asks for it**: `Command::LiveUnits`, journal `live-units`, log `Q <turn> <civ> live-units`. Both clients send it before the first Go To, before Set Home City, and before an End Turn with a Go To standing, as they do `AskLongMoves`.
* **Older checkpoints replay as they went**: without that line the stored bits are read as before. A digest of 250 walks, taken with the old search call, holds it (`native_go_to_sees_the_live_units`); the policies' games do not come here. Headless callers and MCP agents that do not send the command keep the old way.

## #803, item by item

| The issue | Today | Held by |
| --- | --- | --- |
| Road and railroad need both ends | `movement::step_cost` | 2,000 native steps, `native_movement_step_vectors` |
| A third along a river, diagonally | the same | the same |
| Units that treat all squares as road | the same | the same |
| Step between two tiles in a zone is refused | `zone_refuses_step` | the same, exceptions from the native routine |
| Reach: move orders, Go To, landfall, occupying a city, event-aware moves | all call `step_unit`; `move_unit` and `move_unit_with_routes` have callers in the staged `scenario/` code alone | read in the source |
| *Native step contexts replayed by a Rust test* | yes | `movement::tests` |
| *Cost and refusal match through ordinary orders* | yes; the refusals only computer units get since row 7 | `movement::tests`, `native_staged_visits` |
| *Go To plans and pays the same costs* | yes | 800 native searches, 800 + 300 step finder contexts, 324 railroad walks, and these 1,000 |
| *Both clients explain a refused step* | the original's `@ZOC` box, for a move and for a Go To | `totui` client tests |

**Nothing of the issue is left**; it can be closed.

## Not in the issue, named here

* **Policy** (since #562): each walk starts with an empty cost map. The original keeps one map for the whole game, so a second search for the *same* goal with no other search in between is answered from the first. In a game with computer civs their searches come between.
* **Not reached** by this probe: cities, ships and aircraft among such units, goals 23 steps away or more (the region distances search without a civ, so units do not matter to them: static), and tiles whose unit was lost (`tools/unit_loss_check.py`; our `remove_land_unit` clears the bit).
* **Engine policy**, unchanged: a person's Go To never attacks.

## Try by hand (both clients)

Send a unit by Go To past a gap or road where a rival's unit stands now, and again after it has left: it goes round, then through. An older saved game opens as before; from its first new Go To on it plays the new way.

## For the registries

**`docs/scenario-engine-baseline.json`**: pinned files changed: `crates/engine/src/player.rs`, `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`, `crates/totui/src/client/mod.rs`. `test_scenario_inventory.py` fails for them until they are refreshed.

**`Makefile`** (`py_compile`): `tools/goto_units_check.py`

**`docs/evidence/README.md`**, after "A Go To whose steps are free (#818)":

> ## A person's Go To among units that moved (#803)
>
> [`goto-units.json`](goto-units.json), [`goto-units-vectors.txt`](goto-units-vectors.txt): 1,000 walks of the original's person's turn `0x47355b` among units of four civs that had made 9,131 ordinary steps (`0x54c69b`), by `tools/goto_units_check.py --check` (about 70 seconds on four cores), replayed by `goto::tests::native_go_to_sees_the_live_units`.
> After every step the unit bit and the owner of every tile are those of the live units, and the search goes by them whether or not the person has seen the tile. [Row 13 fragment](../tracks/fragments/row13.md).

**`docs/evidence/mutations/README.md`**: `| goto-units.json | crates/engine/src/goto.rs | live_units | 14 |`

**`CHANGELOG.md`**, Unreleased, Rules:

> - **A Go To goes round the units that stand in the way now** (#803), as in the original. It searched with the places units had at the start of the game. Saved games open as they were and play the new way from their next Go To on.

**`docs/codex-goal.md`**: row 13 done, #803 can be closed. **`AGENTS.md`**: nothing.
