# Row 11 fragment: the small new-game setup defects (#784, #785, #787, #788)

Branch `claude/row11-setup-defects`. No rule, save, checkpoint or version change. The clients share the screens (`client/setup.rs`, `client/mod.rs`), so browser and desktop both change.

## What a player notices

* **#784:** a version 2 setup line (`setup 2 ...` in checkpoints, campaign files and recordings) is read only in the spelling the engine writes. Extra or other whitespace is refused. Version 1 lines read as before. The engine has only
  appended words to this format (history of `Options::words`), so every line it wrote is still read.
* **#785:** **New game…** keeps the remembered land mass, land form, climate, temperature and age; the game it starts still has the usual world.
* **#787:** **Random** on Land Form gives Varied, except one draw in three, which takes the land form that goes with the land mass. With Normal land mass it always gives Varied.
* **#788:** the setup screen says "barbarians at Villages Only" instead of "no barbarians". The guide says that no barbarians arrive by themselves, and that a village can still release them.

## Random buttons against the original (static reading of unpatched `civ2.bak`; no original game was run)

Land Form (`0x417bf9..0x417c2f`): value 0, and when `rand() % 3 == 0` the land-mass value `0x5ceaa8`.

The ranges of the other buttons agree with ours: land mass `0x417b33`, climate `0x417ced`, temperature `0x417dc0` and age `0x417e93` (`rand() % 3 - 1`), competition `0x415d28` (`rand() % 5 + 2` rivals), barbarians `0x415e06..0x415e79`.

Two other differences, **not changed**:

* The original does not store a drawn value as the remembered default of its box (the Random branch skips the write to `0x5f5e14`..`0x5f5e22`). We remember the row that Random selected.
* In the original the Random button ends the box: the value is drawn after the box has closed, and the next one follows. Ours selects the row and stays on the box.

## `CHANGELOG.md` (`[Unreleased]`, under a `### Fixed` heading)

- New game setup: a version 2 setup line has one accepted spelling (#784); "New game…" keeps the remembered custom-world choices (#785); Random on Land Form follows the Land Mass, as the original does (#787); the setup screen and the guide
  say "Villages Only" instead of "no barbarians" (#788).

## `docs/codex-goal.md`

Row 11 state: `done (<merge commit>)`. Log line:

- 2026-12-26: row 11 done at `<merge commit>`. "New game…" no longer resets the remembered world settings, Random land form follows the land mass, the setup screen says "Villages Only", and a version 2 setup line has one spelling. Two
  other differences of the Random buttons are noted in the [row 11 fragment](tracks/fragments/row11.md). Gate: `<counts>`.

## `docs/scenario-engine-baseline.json` and `docs/evidence/scenario-inventory-v1.json`

The one pinned file that changed is `crates/totui/src/client/mod.rs` (one setup-screen string): refresh it with `tools/refresh_scenario_baseline.py` and regenerate the inventory.

## `AGENTS.md`, `docs/tracks/STATUS.md`

Nothing but the row's merge commit and gate counts.
