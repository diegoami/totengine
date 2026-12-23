# Track J: city window and small client gaps

Started 2026-12-23, from the track F triage ([triage-report.md](triage-report.md)). Parts of #561, #566, #568, #610. Track I is merged; track M (tribe restart) is still running and edits `human.rs`, `player.rs`, `victory.rs`.

**Goal.** Finish the city-window rows that need no new native mechanics, on both clients.

**Owns.** `crates/totui/src/client/{city,city_panels,atlas,isotrident,chrome,mod,routes,tests}.rs`; the needed parts of `crates/engine/src/{city_info,human,player}.rs`, `human/{checkpoint,tests}.rs`; the client-atlas evidence;
the rows of `docs/ui/coverage-matrix.md` and `docs/ui/original-frame.md` this track settles; `docs/tracks/fragments/J.md`. `play.js` only if a key must be added, and then without loosening its rule that input acts only on the screen the player saw.

**Slices, one commit each, in this order** (client-only first, so that track M can merge before slice 4).
1. **Supply and demand lines** (#566). The three goods a city supplies and demands (`City::route_supply`, `route_demand`, kept by `engine::supply_demand`), names from the rules, for the human's own cities; mark a good already used by a route as the original does if a capture or the code shows how.
2. **Icons** (#568). The per-tile yields on the city radius map and the improvement icons in the Improvements pane, from measured crops of the player's install, with matching Isotrident fallback keys. The numbers must stay readable where icons do not fit; say which rule the original uses if you find it.
3. **Activate or disband a unit from the Support pane** (#561). Activate closes the window and selects the unit where it can act; disband asks first and uses the existing order. Note that disbanding the last Settlers of a civilization without a city is a defeat (`engine::victory`).
4. **Rename city** (#610) as a validated, checkpointed command with a text field: length limit and allowed characters from the native record and dialog, replay and restore byte-identical, reports and map labels follow, other civilizations see the new name as native does.
   Before it, merge `origin/main` into the branch.
5. **Game Options** (Ctrl+O, #610): only settings that have an effect today. If fewer than two do, write down what each native option would need and skip the slice.

**Method.** Compare each slice with a reference first: `docs/manual/screenshots/original/`, `docs/ui/original-frame.md`, `Menu.txt`/`Labels.txt`/`Game.txt` of the install. A claim "like the original" needs a capture or an address; else call it ours. Original art and text never go into the repo.
Test every action through the client's real input path. Old checkpoints must still load.

**Not in this track.** Cheat and Map menus, the owner-side Spy notices, hotseat, Game Profile, edge scrolling. Say `Part of #N` in the PR: none of the four issues is met in full.

**Done when.** The slices are done or explained, the full `make test`, the desktop suite and `make check-browser` are green, `tools/check_client_browser.cjs` passes with the citizens and city-open fixtures (recipe: `docs/evidence/README.md`), and the PR on the v0.29.0 milestone has a screenshot description of each changed pane.
