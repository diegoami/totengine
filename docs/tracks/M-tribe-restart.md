# Track M: a destroyed tribe is restarted

Started 2026-12-23: the main gap track H left ([fragments/H.md](fragments/H.md), "Destruction and restart" and "Differences from the original"). Part of [#97](https://github.com/diegoami/totengine/issues/97).

**Goal.** When a computer civilization is destroyed, a new tribe takes its slot as in the original (`0x48bb52` -> `0x488499`), and conquest comes only when fewer than two civilizations are left **and** none restarted.

**Owns.** New `crates/engine/src/restart.rs`, its tests, a probe `tools/tribe_restart_check.py` with vectors and mutation list if you add native claims, `docs/tracks/fragments/M.md`; edits in `crates/engine/src/{new_civ,victory,campaign,human,lib,civil_war}.rs`,
`human/tests.rs`, and the call sites in `player.rs`; `crates/totctl/src/{main,mcp_agent}.rs` only if an outcome needs it; goldens this change really moves. Track I owns the client files, `engine/src/scenario.rs` and the test module of `player.rs`: leave them alone.

## What exists

- `engine::new_civ` ports `0x488499` whole, each part replayed against native runs: `new_civ_setup`, `start_search` (its map helpers are `engine::site::SiteMap`) and `finish_civ`. They answer with memory writes and recorded calls. `WorldState::apply_new_civ_writes` applies the words the engine models.
- `WorldState::host_new_civ` (`civil_war.rs`) already runs the first part for a civil war and states its policy for inputs the world lacks (leader table and others). Share that code; do not copy it.
- `Game::check_endings` (`victory.rs`) detects the destruction, removes the units and decides defeat or conquest. The restart belongs there, before the conquest count.
- `HumanSession::adopt_new_civ` and `Campaign::adopt_new_civs` give a player to a civ born of a civil war. Check both for a **reused** slot: `initial_living` and an old player that still holds the dead tribe's plans.
- `engine::unit_create` and `unit_place` port unit creation and placement.

## Slices

1. **Map it.** For every input of the three parts: engine value, or policy with the reason. For every recorded call and unmodelled write: applied, or dropped with the reason. Include what a restart must clear in the engine's own state (attitudes, treaties, contacts, knowledge, reputation, wonders,
   names, colours, trade routes, notices). Write it in the fragment and push it before coding. Note when native restarts at once and which callers of `0x48bb52` matter for timing.
2. **Engine.** The restart, with the limits (`0x607638 & 0x100`, `turn > 350 - 35*difficulty`, no leader left, no start position), the human never restarted, civ 0 never. Random draws come from the engine's CRT generator in the native order.
   A failed restart leaves the slot dead and only then counts for conquest.
3. **Sessions.** Player for the new tribe in human sessions, campaigns, `totctl` and replay; checkpoint and order-log replay byte-identical; the human sees the new tribe only by contact, and the old tribe's contact, treaty and embassy do not carry over unless native does so.
4. **Evidence.** Tests for restart, for each limit, for conquest after a failed restart, for two destructions in the same round, and a long AI-only campaign in which a tribe restarts and replay matches. Run `totctl campaign` for at least 3 seeds and both policies, 300 turns, before and after: list each destroyed tribe, its turn and what changed.

## Notes from the orchestrator

- Games in which nobody is destroyed must stay byte-identical: no golden may move for them. Explain every golden that moves.
- A civil war must keep its present results; its tests stay unchanged.
- Existing checkpoints replay their log, so a checkpoint in which a tribe was destroyed may no longer restore. Find out how the engine version guards this, and say in the PR what a player with such a file sees. Do not bump the version.
- Scenarios: check which of the 23 installed ones set the no-restart bit, and test one with and one without.
- `human.rs`, `player.rs` and `lib.rs` are baseline-pinned: refresh baseline and inventory locally only and restore them before committing.
- Stop and report after slice 1 if an input that decides *whether* or *where* a tribe restarts cannot be derived from the world.

**Done when.** The slices are done, the full `make test` is green (the baseline check excepted), mutations of the new code are killed or explained, and the PR (`Part of #97`) is ready on the v0.29.0 milestone.
