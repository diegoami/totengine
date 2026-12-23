# Track L: new-game choices

Started 2026-12-23 after v0.29.0, from the track F triage ([triage-report.md](triage-report.md)). Issue: [#567](https://github.com/diegoami/totengine/issues/567). Milestone: [v0.30.0](https://github.com/diegoami/totengine/milestone/34).

**Goal.** Start a generated game with the original's choices: barbarian activity, tribe, leader name and gender, city style, and the world's land form, climate, temperature and age. Each choice is visible in the running game, on both clients.

**Owns.** `crates/engine/src/{newgame,worldgen,restart,barbarians}.rs`, a new `crates/engine/src/tribes.rs` if useful, the names and `human/checkpoint.rs` parts of `crates/engine/src/{human,campaign,player,lib,victory}.rs`, their tests;
a new `crates/totui/src/client/setup.rs`, the setup parts of `crates/totui/src/client/{mod,routes,storage,atlas,isotrident,city,chrome,ending,tests}.rs`, `play.js` and `desktop.rs` only for a missing key; `crates/totctl/src/{main,mcp,mcp_agent,experiment}.rs` where a setup is described;
new `tools/new_game_*.py` and evidence; goldens this change really moves; `docs/tracks/fragments/L.md`.

## What exists

- `NewGameConfig` (`crates/engine/src/newgame.rs`): world size, land percent, world seed, gameplay seed, civilizations, difficulty. `descriptor()` is a nine-field text with a version; checkpoints, recordings, experiments and order logs embed it.
- The barbarian level is the low byte of `WorldState::seed_word`, read by `barbarians.rs`, `huts.rs` and the final score. A generated game has 0 today.
- `engine::restart` reads `@LEADERS` (colour, gender, trait, names) and renames a restarted tribe, except in generated games, which keep `Civilization N`: `leader_rows`, `rename`, `initial_uses`. With real tribes that exception goes away for games that have them.
- `BuiltInAi` reads the leader table for its research; know what a chosen leader changes there before wiring `leader_ids`.
- `ending.rs` always uses the male title list, because no gender is recorded.
- The setup screen is in `client/mod.rs` (`Action::Civs`, `Action::Difficulty`, ...). Discovery U15 in `docs/ui/discovery.md` lists the original's order; the box texts are in the install's `Game.txt` (`@SIZEOFMAP`, `@DIFFICULTY`, `@ENEMIES`, `@BARBARITY`, `@GENDER`, `@TRIBE`, `@NAME`, `@CUSTOMCITY`, `@CUSTOMLAND`, `@CUSTOMFORM`, `@CUSTOMCLIMATE`, `@CUSTOMTEMP`, `@CUSTOMAGE`).

## Slices, one or more commits each

1. **Design note** in the fragment, pushed before code: the native meaning of each choice (addresses read in `civ2.bak`: what the dialog writes, how rivals get tribes, what city style and gender change), the new descriptor, and what is ours. Which defaults the original offers, and which we keep.
2. **Engine: descriptor and civilizations.** A game with default choices keeps today's descriptor text, world, order log and fingerprint byte for byte, and existing v1 descriptors keep their meaning. Then barbarian level, the human's tribe, leader name and gender, rivals' tribes, city style; validated; in checkpoints, replay and observation.
   Restarted tribes and civil-war tribes get names no living tribe has.
3. **Engine: world shape.** Land form, climate, temperature and age mapped to generator parameters. The generator is ours, not the original's: say so in the code, the docs and the dialog help. The neutral setting is today's world, byte for byte. Tests show that each choice moves the terrain mix in the promised direction over several seeds.
4. **Clients.** The choices as a sequence in the original's order with Back, and a Quick start that skips it; the last choices are remembered (`storage::load_setup_memory`). Wording is read from the install at run time, with our own words for the open demo. City style draws the matching city pictures; the tribe and leader show in the title, reports, contacts and the ending screen, the female title list included.
5. **Tools.** `totctl campaign`, experiment manifests and the MCP tools accept the new settings, with today's defaults.

## Notes from the orchestrator

- Goldens, the 100-round campaign and every existing test world must not move. If one does, find out why before changing it.
- Two rules from the v0.29.0 reviews: every turn starts through `Game::begin_turn`, and code that can kill outside an order is followed by `check_endings`. And in the browser, input acts only on the screen the player saw: text fields hold a queued key (`play.js`), so a name field in a sequence of dialogs needs a test for a fast Enter.
- Game types beyond Original, custom rules and pre-made worlds are out: list them as unsupported, do not hide them.
- Original text and art never go into the repo. No claim "native-checked" unless a probe executed it.
- Baseline-pinned files: refresh baseline and inventory locally only and restore them before committing. Shared registries go to the fragment.
- Stop and report after slice 1 if a choice cannot be given a meaning without a product decision by the owner.

**Done when.** In both clients a player picks every choice above and sees it in the game; a seeded start is reproducible from its descriptor; default starts are unchanged; the full `make test`, the desktop suite, `make check-browser` and `tools/check_client_browser.cjs` with the citizens and city-open fixtures are green; the PR
(`Closes #567` only if its whole acceptance is met) is on milestone 34 and ready.
