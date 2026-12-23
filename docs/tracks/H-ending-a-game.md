# Track H: ending a game

Started 2026-12-23 after the v0.28.0 review's AGREE, from the track F triage ([triage-report.md](triage-report.md)). Issue: [#97](https://github.com/diegoami/totengine/issues/97), first half.

**Goal.** A standard game can be won by conquest, lost, ended by the date limit or retired from, with the original's final score, on both clients.

**Not in this track.** The spaceship (F12, parts, launch, arrival). Whether it is in scope is the owner's open decision, so #97 stays open: the PR says `Part of #97`.
Where the native end-of-game code reads spaceship state, record the read and keep that branch out, with its address.

**Owns.** New: `crates/engine/src/victory.rs`, `tools/victory_*.py`, `docs/evidence/victory-*`, `docs/evidence/mutations/victory*.json`, `crates/totui/src/client/ending.rs`, `docs/tracks/fragments/H.md`.
Call sites only: `crates/engine/src/{turn,human,player,lib,effects,events}.rs`, `human/{checkpoint,tests}.rs`, `crates/totui/src/client/{mod,routes,chrome,tests}.rs`, `play.js`,
`crates/totctl/src/{main,mcp_agent}.rs`. Goldens this change really moves.

## What exists

- `WorldState::game_over: Option<EventGameOver>` (`crates/engine/src/lib.rs:326`) is set only by a scenario ENDGAME event (`effects.rs:165`). `turn.rs`, `human.rs` and `player.rs` already stop play on it.
  It enters the fingerprint only when set (`lib.rs:695`): keep checkpoints and goldens of unfinished games unchanged.
- `Phase::Eliminated` exists in `human.rs:37`: find out what reaches it today before adding a defeat path.
- F9 already shows the native power score (`human/reports.rs`, `power.rs`). It is not evidence for the final score: decode that on its own.
- `calendar.rs` ports the turn-to-year conversion `0x46da89`. `docs/evidence/original-victory.json` covers only the ENDGAME event.
- `Game.txt` has `@RETIREDIE`, `@RETIREAI`, `@REALLYRETIRE`, `@PLANRETIRE`, `@DORETIRE`, `@DESTROYED` and `@SCORE`: the callers of these keys are a good way into the native code.

## Slices, one or more commits each

1. **Decode.** Find in the unpatched `civ2.bak` the end conditions (conquest, the human's destruction, the date limit with its warning, retirement) and the final score. Write addresses, inputs and order of the tests in the fragment.
   State what native does after a civ is destroyed (restart by a new tribe included, see `new_civ.rs`), when the game may continue after its end, and what happens in a game without a human.
2. **Kernel and probe.** Port the decisions and the score as pure functions, replayed against native vectors on synthetic worlds (live unit and city slot 0 included), with a mutation list: every reachable mutation killed, true equivalents documented.
3. **Engine wiring.** Conquest, defeat and the date limit end the game at the native point of the turn. Retire is a recorded command. Checkpoint, replay and order log stay byte-identical; old checkpoints still load.
   Scenario ENDGAME keeps its behaviour. Headless `totctl` runs report the outcome. A golden may change only if a game in it really ends; explain each change in the fragment.
4. **Clients.** Retire (Ctrl+R and the Game menu entry) with its confirmation, and one ending screen (outcome, year, final score with its components), on browser and desktop.
   Wording and order follow the native keys, read from the install at run time; never commit the original's text or art. Omitted videos and hall-of-fame art are listed as omissions.
   In the browser, Ctrl+R must reach the game and not reload the page while the game has the keyboard, but must stay with the browser after the stale-host notice (#750).

## Notes from the orchestrator

- `play.js`, `human.rs`, `client/mod.rs` and others are baseline-pinned (`docs/scenario-engine-baseline.json`). Refresh the baseline and inventory locally to prove `make test`, and restore them before committing. CI will fail on that check until the orchestrator refreshes them on the branch; say so in the PR.
- `play.js` had three review rounds. Its rule: input acts only on the screen the player saw. Do not loosen it. The strings that `the_script_uses_the_shared_map_drag_hold` looks for must stay. Run `make check-browser`.
- Shared registries go to the fragment (rule 3 of [README.md](README.md)), the coverage-matrix rows (`GAME/Retire`, `FLOW/Victory, defeat and score`) included.
- `main` takes no merges until the v0.28.0 tag exists. Work from this branch, which starts at the reviewed commit; keep the PR a draft until all slices are done.
- Stop and report after slice 1 if native behaviour contradicts this brief. If only one end condition is hard, finish the others and list the gap.
- Do not call something native-checked unless a probe executed it. Keep every claim about the original tied to an address or a capture.

**Done when.** A generated game ends by conquest, by defeat, by date and by retirement on both clients, each with a test through the client's real input path; replay is byte-identical; the full `make test`, the desktop suite
(`cargo test -p totui --features desktop`) and `make check-browser` are green (the baseline check excepted as above); PR ready for review and assigned to the milestone; report sent.
