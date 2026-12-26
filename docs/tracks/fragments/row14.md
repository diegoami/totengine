# Rows 14 and 15 fragment: "Continue moving unit?" and the small client gaps of #610

Branch `claude/row14-client-items`. Labels: *native* = the unpatched `civ2.bak` under Unicorn; *static* = read in its disassembly; *engine run* = our Rust run; *policy* = our choice. No original game was run in a window.
No save, checkpoint or version change: two new command words, as every new command brought; older files hold none of them.

## Row 14: the box

* **What a player sees.** A Go To that walks very far in one turn, or to and fro on a railroad, stops at the original's box (`@LONGMOVE`, title, text and answers from the installed `Game.txt`; our own words without one). **Yes** (Enter) goes on and counts anew, **No** or Esc clears the orders;
  the unit then waits for orders with what movement it has. Both clients.
* **Where it asks**: the step the original asks at. *Native*: all 324 walks of `goto-loop-vectors.txt` are replayed through the real stop and answer; boxes, place, movement, orders and random state agree.
* **At a turn's start** the units after it wait behind the box, as in the original's unit loop (*static*), and the order pass goes on after the answer. Required choices (government, research) come first (*policy*).
* **Save and reload.** The question is not stored; the replay of the recorded commands comes to it again. Tested in the engine and by the clients' own save and load; a browser save was loaded in the desktop client at the open question (*engine run*).
* **Older journals and headless callers.** The box exists only after the recorded command `ask-long-moves`, which a client sends before the first Go To, or before ending a turn with a Go To standing. Without it the automatic answer stands.
  `the_automatic_answer_is_what_it_was` holds a digest of the 324 walks taken from the code of `fd9b85e` before the change.
* **Bounded.** At most 48 steps between two questions; the automatic answer is bounded as before.
* **Kept on the automatic answer** (*policy*): the `0x1c` variant, which the original never asks about, and the very first turn of a scenario with a standing Go To, which is played before a client can speak.
* **Other limits**: `HumanSession::long_move_question` is a query of its own, not a `Decision`, so that the lab stream's `mcp_agent.rs` stays untouched.

## Row 15: what was there, what changed

All items had been shipped before (keys, menus, picker, `CITY/Rename city`). Reading the original showed three of them wrong or guessed:

* **Zoom** (*static*): sixteen levels, -7 to 8, drawn at `(8 + level) / 8`; presets 8, 0, -3, -7. We had 2, 1, 0.64 and 0.5 with steps of a quarter; now 2, 1, 0.625 and 0.125 with steps of an eighth. Small maps leave out what the original's do. A round world narrower than the map is drawn once (*policy*).
* **Show Hidden Terrain** (*static*, flag `0x5d4900`): rivers, irrigation, farmland, mines, roads, fortresses and airbases disappear too, not only units and cities. The box covered most of the land it should show; it is now small and in the corner.
* **Find City** (*static*, `0x40b9ee`): the scope was right (own and known cities). A test now holds that an unseen foreign city is not listed and that the hidden-terrain view draws seen tiles only.
* **Map grid, Rename City**: unchanged, tests were there.

**Left, with the reason:**

* needs a capture of the original: its name font at small levels, the place of a world smaller than its window, the exact corner of the Hidden Terrain box;
* the owner's people in brackets behind a foreign city in Find City: the player's view does not carry other civs' adjectives;
* edge and drag scrolling, the option dialogs, hotseat: outside the order.

**Seen beside it, not touched:** in Constantine (`Const.scn`) many hill and mountain pictures, and the units, have purple corners: the background colour of the scenario's own art is not made transparent.

## To try by hand

1. Load a game with railroads, send a unit far along them (G, or Shift + drag), and answer the box with Yes, No and Esc; save while it is open and load again.
2. View menu or keys: Ctrl+Z, Shift+Z, Shift+X, Ctrl+X, then Z step by step; Ctrl+G; T; Shift+C.

## Pinned files that changed

`crates/engine/src/human.rs`, `human/checkpoint.rs`, `lib.rs`, `movement.rs` (a test's world only), `player.rs`; `crates/totui/src/client/chrome.rs`, `desktop.rs` (a test only), `mod.rs`, `routes.rs`. Not pinned: `newgame.rs`, `goto.rs`, `unit_orders.rs`, `ending.rs`, `selection.rs`, `browser.rs`.

`lib.rs`, `newgame.rs`, `player.rs` and `unit_orders.rs` are outside the row's file list. The waiting walk needs a place in the world (one field, `long_moves`), the order log two line kinds, and the turn's order pass a point to go on from.

In a scratch copy the refreshed baseline made `test_scenario_inventory.py` pass, and only `baseline_sha256` and `full_report_sha256` of the inventory changed.

## `docs/evidence/README.md`

In "A Go To whose steps are free (#818)", replace the *Engine policy* item by:

> - A person at a client is asked: `goto::LongMoves` keeps the waiting walk, `Game::answer_long_move` goes on or clears the orders (`a_person_is_asked_where_the_original_asks`, the same 324 walks). *Engine policy:* without the recorded `ask-long-moves`, `goto::goes_on` answers "No" once the walk has come back to a tile.

## `docs/evidence/mutations/README.md`

`goto-loop.json` keeps its 16 breakages, pointed at the new lines; 15 are killed. "The start is no tile of the walk" survives, and it already did on `fd9b85e`: no walk of the vectors comes back to its start alone just when the box is due. New:

| `long-move.json` | `crates/engine/src/goto.rs` | `long_move` 8, `goto::tests` the other 3 | 11 |

## `CHANGELOG.md` (`[Unreleased]`)

- **A long Go To asks "Continue moving unit?"**, as the original does, instead of stopping by itself. The open question survives a save.
- **The zoom has the original's sixteen steps**; Max Zoom Out shows a whole world. **Show Hidden Terrain** shows the bare land, without roads, rivers and improvements, and its box no longer covers the map (#610).

## `docs/codex-goal.md`

Rows 14 and 15: `done (<merge commit>)`. `AGENTS.md`, `Makefile`: nothing.
