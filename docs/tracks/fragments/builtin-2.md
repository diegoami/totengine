# `builtin-2`: our own AI, bettered

A policy of its own for watched scenarios and the arena, chosen by name (`--bots=builtin-2`, `builtin-1,1=builtin-2`) or by a seat's sign in *Who plays whom* (□). Saves and a person's game do not know it, as with `character-1`. `builtin-1`, `original-units-1` and `character-1` play as before. Measured and judged in `https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/builtin-2.md`.

## Texts for the shared files

**`CHANGELOG.md`** (Unreleased): **A better computer player of our own to watch, `builtin-2`**: it guards its border cities, gathers its armies and weighs its battles, buys the soldiers that beat the garrisons before it, storms in waves, and spends its gold. An experiment, for scenarios nobody plays: `totplay --watch=Scenario/Hannibal/Hannibal.scn --seed=1191 --bots=original-units-1,6=builtin-2 --follow=6`, or a click on a seat in *Who plays whom*. Everything else keeps the computer players it had.

**`docs/evidence/README.md`**: `builtin-2` (`crates/engine/src/ai/second.rs`) is engine policy, not the original's AI: guards by the distance of the enemy, a map of steps to the nearest foreign city, attacks by the exact odds of the engine's battle, soldiers chosen by the garrisons last seen, purchases at a person's price and conditions (`WorldState::hurry_price`). It is told only what its civ's player would see (`player::Closer`: damage bars, walls, objectives, prices of its own cities, and which of its units end the game by their death, read from the events in force as a person reads the scenario's messages). Judged by engine runs; the original game was not run.

**`docs/scenario-engine-baseline.json`**: changes the pinned `crates/engine/src/player.rs` (the observation's `closer`, asked for by `builtin-2` alone; the order cap per player) and `crates/engine/src/human.rs` (the same cap). No event, trigger, action, entry or checkpoint changed. With the two pins renewed `tools/test_scenario_inventory.py` passes.

**`Makefile`** (`test`): has the line for `test_bot_judge.py` already.

**Row 36**: `tools/scenario_guide.py search --later` can play its line-ups with `builtin-2` now. The lab's files are `https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/builtin-2.md` and `https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/data/builtin-2/`; the tools `tools/bot_audit.py`, `tools/bot_judge.py` and the example `bot_audit` belong to them.

**`docs/watching.md`**: the row `--bots=` can name `builtin-2` as our newer one. It shows most in one or two seats among another bot; with it in every seat the fronts of Napoleon and Constantine hardly move. Three games with commands: the end of section 9 of the lab's report.

**`docs/architecture.md`** or wherever the skills are listed: `skills/odds.rs`, the chance of a battle on land and who defends; `skills/landing.rs`, soldiers over the sea in waves; `skills/keep.rs`, a unit whose death loses the game stays far from the enemy (Hannibal, from part 2 on); `skills/tiles.rs`, ways by land and sea for these. For any policy; `builtin-2` uses them all.

**`docs/scenario-engine-baseline.json`**, again: `skills/keep.rs` changes the pinned `events.rs`, `human.rs` and `player.rs`: the observation of a policy that looks closer names the units whose death ends the game, read from the events in force. No event, trigger, action or save changed.

**`CHANGELOG.md`**, ships: **`builtin-2` goes over the sea**: soldiers who can reach no enemy by land gather in a port, cross in waves, and the ships come back for the next. Rome and Carthage gain most by it.

**`docs/evidence/README.md`**, ships: `builtin-2` leads its army over the water with `skills/landing.rs` (engine policy, not the original's AI). A policy with a road of its own (`second/road.rs`) keeps its own ships. Judged in section 9 of `https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/builtin-2.md`. No pinned file changed.
