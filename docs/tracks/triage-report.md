# Backlog triage (track F)

Assessed on 2026-12-22 at `main` `98715d1`, which includes the merges of tracks A and B0.
Orchestrator's note at merge: #738-#742 were closed while this report was being written, so 100 of its 105 issues are open now.
The 16 other issues marked "fixed already" were closed on 2026-12-22 with the owner's approval.

**None of the 14 open MUST-FIX issues is still real.** All are fixed on `main` and can be closed. Ten review follow-ups are still real, all small.
The worst open defects a player can meet are two browser bugs, #498 and #499; both reproduce today.

**Recommended next two tracks: G (browser input and artwork reliability) and H (ending a game).** They can run together: the one shared file is `play.js`, where H's last slice adds a key, so G merges first.

| Group | still real | fixed already | obsolete | needs the owner | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| MUST-FIX | 0 | 14 | 0 | 0 | 14 |
| Review follow-ups | 10 | 5 | 0 | 1 | 16 |
| Other issues and umbrellas | 41 | 1 | 2 | 12 | 56 |
| Milestone stories | 13 | 0 | 0 | 6 | 19 |
| **All** | 64 | 20 | 2 | 19 | 105 |

How to read the verdicts:

- **still real**: the defect or the missing work is still there. For stories and umbrellas it means unfinished, not broken.
- **fixed already**: the commit is named. **obsolete**: overtaken by a decision or a release. **needs the owner**: a decision, or acceptance on both clients, is all that is left.
- "**Ran**" and "**Reproduced**" mark checks executed for this report. Everything else, including all of the last two groups unless marked, was reached by reading alone.
- The open pull requests (at least 100) were not triaged. The full `make test` was not run, because this change is documentation only.

## MUST-FIX issues

| # | Title | Verdict | Evidence |
| --- | --- | --- | --- |
| #375 | MUST-FIX: Accepted peace must leave the saved-initial-view epoch | **fixed already** | `0fe51b9`. `human.rs:2873-2880` clears `saved_initial` on `TalksStage::Accepted`. **Ran** `only_accepted_peace_leaves_the_saved_view_and_replays_the_transition`: green. |
| #428 | MUST-FIX: turn-49 exchange approach writes south instead of the witnessed east direction | **fixed already** | `7a6fb0c`. `scenario/opponent_stack.rs:1130-1133` writes `raw[13] = 1`. **Ran** `installed_turn49_exchange_approach_writes_the_witnessed_direction` with the install: green. |
| #430 | MUST-FIX: research-trait evidence mixes comparison bases and misstates leader modifiers | **fixed already** | `87bc335`. The evidence README (§Leader-trait slot sensitivity) uses the direct 56/68/73 comparison. Reading only; the probe was not regenerated. |
| #431 | MUST-FIX: research-trait live-zero witness reads uninitialized harness memory | **fixed already** | `87bc335` and `8c03a0d`. The leftovers named in the last comment are gone too: `tools/research_trait_live_check.py:18-24`, `docs/m17-import-progress.md:435-449`, PR #429 body. Reading only. |
| #434 | MUST-FIX: PR #433 scenario inventory is not reproducible at the reviewed head | **fixed already** | `8622f7c`, kept current since. **Ran** `tools/scenario_inventory.py --compact`: byte-identical to the committed inventory. All 39 `source_sha256` entries match. |
| #435 | MUST-FIX: PR #433 founding evidence still claims two turn-47 callbacks | **fixed already** | `8622f7c`. Three callbacks are described in the generator docstring, the artifact `scope`, `docs/import-initializer.md:729` and `scenario/opponent_founding.rs:1`. Reading only. |
| #448 | MUST-FIX: Preserve blocked-growth and starvation status in the city window | **fixed already** | `bb9e2c4`. `client/city.rs:45-69` (`growth_text`) puts debt, deficit and blocked growth before the estimate. **Ran** `food_storage_marks_debt_deficit_and_blocked_growth`: green. |
| #449 | MUST-FIX: Make the base frame measured-stone evidence self-contained | **fixed already** | `1b974ba` for the review fix; `docs/manual/screenshots/original/moving-units.png` is in the tree and the "lightened/pale/light stone" wording is gone. Reading only; the stone was not re-measured. |
| #450 | MUST-FIX: Correct the false original resource-icon gap | **fixed already** | `1b974ba` and `bb9e2c4`. The false "no icon sheet" claims are gone and the `Icons.bmp` crops are used (`chrome.rs:919`, `city.rs:256`, `atlas.rs:230`). Reading, plus the green atlas-manifest test. |
| #452 | MUST-FIX: Update fixture-enabled browser city routes to the new geometry | **fixed already** | `bb9e2c4`. **Ran** `tools/check_client_browser.cjs` in Chromium against a fresh `totplay`, with both `TOTENGINE_CITIZENS_FIXTURES` and `TOTENGINE_CITY_OPEN_FIXTURE` set from a newly generated population-five fixture: exit 0. |
| #453 | MUST-FIX: Restore Isotrident atlas keys required by the new frame and dialogs | **fixed already** | `1b974ba`. `client/isotrident.rs:233-234` inserts `band` and `panel-mid`. **Ran** `every_ui_tile_key_exists_in_the_loaded_atlas`: green. |
| #739 | MUST-FIX: Refresh the 100-round campaign golden for v0.27.0 | **fixed already** | `1ede7aa`. **Ran** `hundred_round_generated_campaign_matches_the_full_checkpoint_golden`: green. |
| #740 | MUST-FIX: Repair 33 mutation entries that cannot run on the release candidate | **fixed already** | `1ede7aa`. **Ran** an anchor count over the 124 lists in the README table (4,096 entries): every old text occurs exactly once. The mutations were not re-run. Two entries in lists outside the table are stale, see "New finding". |
| #741 | MUST-FIX: Exercise live unit slot 0 in the computer AI loop replay | **fixed already** | `1ede7aa`. `tools/ai_loop_check.py` now puts a live unit in slot 0 in some worlds and the README scopes the other slot-0 equivalents, which is what the issue asked for. **Ran** `native_loop_vectors`: green. The remaining blocks are track B, not this issue. |

## Review follow-ups

| # | Title | Verdict | Evidence |
| --- | --- | --- | --- |
| #347 | follow-up cleanup: one player-visible 'surface' string survives #324 (mod.rs:1466) | **still real** | `client/mod.rs:2129` still says "outside the supported surface context". Reading only. |
| #348 | follow-up documentation: stale '0x33 layout not supported' preflight message and decision-0008 example | **still real** | Both parts: `engine/src/scenario.rs:354-355` and `docs/decisions/0008-scenario-platform.md:140`. Reading only. |
| #349 | follow-up design: city window specialist buttons truncate at 12 (narrowed from 16; up to 63 possible) | **still real** | `client/city.rs:222` still has `take(12)`. Reading only. |
| #350 | follow-up design: event TEXT boxes in the side column on wide screens | **needs the owner** | A design choice (scenario text in the side column or as dialogs). The issue itself leaves it to the owner. |
| #370 | follow-up: Refresh retained dependency-evidence integration limits | **still real** | `tools/import_dependencies_check.py:53` and `docs/evidence/import-dependencies.json:152` still say the client routes are unchanged. Reading only. |
| #371 | follow-up: Retain real-client scenario source-recovery reproduction evidence | **still real** | No source replacement/removal step in `tools/check_client_browser.cjs`, `check_client_linux.py` or `check_victory_route.py`. Searched, reading only. |
| #372 | follow-up: Preserve inspection-list page across report paging | **still real** | **Reproduced.** With one PageDown added in the report, `installed_original_inspection_reports_the_saved_human_view` fails: page 0 after Back, expected 1. Cause: the fallback in `client/mod.rs:2210-2220`. |
| #373 | follow-up: Align inspection picker scope with Original SAV support | **still real** | `client/scenario.rs:75-91` opens the unfiltered list under the title "Inspect ToT save / scenario" (`client/mod.rs:4228`). Reading only. |
| #376 | follow-up: Narrow the stale no-diplomacy-UI evidence note | **fixed already** | `0fe51b9`. `docs/evidence/README.md:1128` names only the missing NEGOTIATION/Negotiator integration. Reading only. |
| #462 | follow-up: Observation::unit_orders has no test for its own-units-only filter | **still real** | `player.rs:967` filters to own units, but `observation_respects_fog` (`player.rs:2412`) never looks at `unit_orders`; the client tests read own units only. The code looks right, the test is missing. Reading only. |
| #463 | follow-up: the 'native triangular population table' claim for sizes 3 and 5 has no native evidence | **still real** | `client/style.rs:159` still says the native formatter gives 60,000/150,000 at sizes 3/5, and `CHANGELOG.md:1044` calls the table native. No artifact in `docs/evidence/` shows it. Reading only. |
| #622 | follow-up: staging recipe ladder grew to 21 near-identical variants (v0.23.0 #617) | **still real** | The V2-V21 variants are still there; `human/staged_round.rs` is 4,445 lines. Refactoring it only pays if staging resumes, so it waits for #570. Reading only. |
| #727 | follow-up: Skip coarse region map construction for aircraft Go To | **fixed already** | `23b9c1e`. `step_finder.rs:260-266` checks the domain first; **Ran** `aircraft_go_to_leaves_the_region_maps_unbuilt`: green. |
| #742 | follow-up: Keep the city shortcuts visible in keyboard help after adding map keys | **fixed already** | `1ede7aa`, then `655bfcf`. **Ran** `keyboard_help_opens_from_map_button_and_city_and_is_inert`: green. |
| #743 | follow-up: Keep the keyboard-help rows clear of the Close button | **fixed already** | `655bfcf` (track A, merged as `7c50398`). Same test: green. |
| #744 | follow-up: Document the transport retry in the first AI unit pass | **fixed already** | `5660115` (track A, merged as `7c50398`). Reading only. |

## Other issues and umbrellas

| # | Title | Verdict | Evidence |
| --- | --- | --- | --- |
| #16 | T1-7: Macro events interpreter | **still real** | Preflight still reports BRIBEUNIT and NEGOTIATION unsupported (`engine/src/scenario.rs:140`). BRIBEUNIT may be feasible now that inciting exists. |
| #19 | Epic T0 — Format toolchain & reconnaissance | **needs the owner** | The format tools exist and gate every run. Looks closable; not audited here. |
| #20 | Epic T1 — ToT mechanics and headless classic-scenario compatibility | **still real** | Umbrella for classic mechanics. |
| #21 | Epic T2 — Complete faithful desktop and browser clients, with optional QoL | **still real** | Umbrella for the complete clients. |
| #22 | Epic T3 — ToTPP/Lua scenario compatibility and extended resources | **still real** | Umbrella for ToTPP/Lua. |
| #23 | Epic RG — regular game track (new game, map generation, AI, victory) | **still real** | Umbrella; #96 and #97 are what is left. |
| #94 | T2: complete playable standalone desktop client | **still real** | Umbrella, as #125. |
| #95 | T1-10: oracle-parity turn replay | **still real** | No full turn comparison against an autosave pair. |
| #96 | RG-5: diplomacy model | **still real** | Peace talks and treaty effects exist; `TalksReply` (`human/diplomacy.rs:22`) has one proposal. Missing: tribute, technology, alliance, embassy exchange. |
| #97 | RG-6: victory & scoring | **still real** | No spaceship, conquest win, retirement or final score. `game_over` is set only by a scenario ENDGAME event (`effects.rs:165`). |
| #112 | Original AI A2: settlement and worker missions | **still real** | Gated. The settler block is ported but unwired. |
| #113 | Military capture: complete capital, technology and civilization consequences | **needs the owner** | The dispatcher `0x53c765` and the civil war are ported and wired (v0.26.0). Left: whole-capture comparison and the `move`/`occupy` question. Decide whether to close or narrow it. |
| #114 | Original AI A6: naval, air, transport and trade/space missions | **still real** | Gated. The AI ferry and air blocks are ported but unwired; wiring is track E. |
| #115 | Original AI A5: diplomacy, negotiation and diplomatic units | **still real** | Gated. The AI diplomat block is ported but unwired. |
| #117 | Original AI: full vanilla ToT port — scope and completion gates | **still real** | Umbrella for the original AI. |
| #119 | Original AI A1: port native production and integrate research faithfully | **still real** | Gated original-AI story. |
| #120 | Original AI A3: land military missions and complete conquest integration | **still real** | Gated. Unit-AI kernels are ported but unwired; wiring is track E. |
| #121 | Original AI A4: government, revolution, rates and strategic budgets | **still real** | Gated original-AI story, not started. |
| #122 | Original AI A7: matched full turns and standard-game completion | **still real** | Gated original-AI story, not started. |
| #123 | Original AI A8: full vanilla ToT maps and scenario completion | **still real** | Gated original-AI story, not started. |
| #125 | T2: complete playable browser client | **still real** | Umbrella. The coverage matrix still has missing rows, "Ending a game" among them. |
| #183 | Scenario platform: compatibility corpus, import and creation assistance | **still real** | Umbrella for #197, #198 and #208. |
| #184 | Headless scenario experiments: parameter sweeps and comparable run reports | **still real** | Umbrella; #204 is what is left. |
| #185 | Observer: scenario-aware live inspection, comparison and replay | **still real** | Umbrella; #205 is what is left. |
| #186 | Session recording: reproducible game, observation and experiment bundles | **still real** | Umbrella; #207 is what is left. |
| #187 | AI choices: evaluate C-evo and Freeciv adoption against ToT scenarios | **still real** | Umbrella; implementation is behind the client gate. |
| #188 | Client QoL: optional workflows with a faithful ToT baseline | **still real** | Umbrella for #189 and #190. |
| #221 | Tests: wire scenario inventory suite into GitHub CI with workflow-scoped credentials | **still real** | No inventory test in `.github/workflows/`; `Makefile:21` runs it locally only. Pushing it needs workflow permission. |
| #250 | MCP server: headless and client-attached agent interface | **still real** | Umbrella for #255, #257, #259 and #262. |
| #255 | MCP stage 2: advisor attached to a running browser/desktop game (read-only) | **still real** | The four owner questions are answered (2026-11-12). Not implemented. |
| #257 | MCP stage 3b: delegated actions in a human game, with per-action confirmation | **still real** | Not started; behind the client gate. |
| #259 | #256a: agent play — owner trial, quickstart and acceptance of the first slice | **needs the owner** | Waiting for the owner's own trial. |
| #262 | #256d: agent play — several agent civilizations in one game | **still real** | Not started: several agent seats in one game. |
| #266 | UI design alternatives: researched directions beyond the faithful ToT baseline (A faithful / B QoL overlay / C Freeciv-style / D modern hybrid) | **obsolete** | Decided on 2026-11-15 (A+B), recorded in the issue comment. |
| #283 | UI quality U1c: typography and feedback polish | **needs the owner** | Shipped; waiting for the type review and the 1x/2x legibility pass. |
| #284 | UI shortlist and Enhancements settings: notice log, tooltips, path preview, keyboard help (U2) | **needs the owner** | All six items are on `main`; waiting for acceptance. |
| #291 | Owner acceptance: Research/Cities buttons still reported dead after fixes — zombie tab / stale build triage | **still real** | The desktop coordinate hypothesis is superseded by SDL logical mapping. Missing: a reload hint for the token 403 (`client/browser.rs:179`) and a visible build stamp. Reading only. |
| #322 | Sound effects from the install's Sound folder (both clients) | **needs the owner** | No sound code in `crates/totui`. Decision 0008 line 145 pauses it; the owner restarts it. |
| #498 | Browser can send a click for a screen the player has not seen yet | **still real** | **Reproduced** in Chromium: revision 1 painted, sprite for revision 2 held, a click at (54, 24) posts revision 2. Cause: `paint()` assigns `frame` before the images load, and `send()` uses `frame.revision`. |
| #499 | Browser keeps a failed sprite request cached until the page reloads | **still real** | **Reproduced** in Chromium: after one 503, one sprite request in 4.8 s, `paintedRevision` -1, the error stays. Cause: `play.js:75-97` caches the rejected promise. |
| #500 | Give players accurate launch instructions for the binary download and current source | **still real** | `README.md:32` names v0.22.0; `docs/playable-clients.md:66` still calls SAV/SCN entry unimplemented. Reading only. |
| #501 | Expose the current browser dialog and focused choice to screen readers | **still real** | `client/play.html` still exposes one labelled canvas and an input named "Dialog text"; there are no other semantics. Reading only. |
| #502 | Try an optional Open demo opening that teaches the first city through its yields | **needs the owner** | Optional tutorial proposal that needs three outside playtesters. |
| #503 | Pilot a player-facing Fall of Rome scenario report with one verifiable moment | **needs the owner** | Content proposal; nothing in the repo. Independent of code. |
| #561 | Unit standing orders: fortify, sleep/sentry, disband, home city, pillage | **still real** | Pillage is done (`4dbcd05`). Missing: activating or disbanding a unit from the Support pane, which has only a sort action (`city_panels.rs:148`). |
| #562 | Go To: multi-turn unit movement order in both clients | **needs the owner** | The step finder and its coarse-region fallback are ported (`df860da`). Left: acceptance. |
| #563 | Sea transport: boarding, carrying and unloading land units | **needs the owner** | Shipped in v0.24.0. Left: acceptance on both clients. AI ferrying belongs to #114. |
| #564 | Air units: fuel/range, crashes, carriers, missiles, airlift and paradrop | **needs the owner** | Every listed mechanic is ported, including the fuel panel (`chrome.rs:1064`) and go home (`go_home.rs`). Left: acceptance on both clients. The coverage matrix still calls the fuel budget missing. |
| #566 | Caravan/Freight routes and wonder help; Diplomat/Spy missions for the human player | **still real** | Caravans and all Spy missions are done. Missing: the city window's supply/demand lines (`route_supply` is not read in `crates/totui`) and the owner-side notices. |
| #567 | New-game wizard parity: barbarians, leader/tribe, city style, custom world | **still real** | `newgame.rs:19-24`: `NewGameConfig` still has only world, seed, civilizations and difficulty. |
| #568 | Remaining original-frame differences after #439: Cheat/Map menus, yield and improvement icons, dialog titles | **still real** | Terrain, river, coast and improvement overlays are done. Missing: Cheat and Map menus, per-tile yield and improvement icons in the city window (`docs/ui/original-frame.md:243-246`). |
| #569 | Refresh stale orientation docs: BACKLOG.md says v0.18, AGENTS.md is mostly release history | **still real** | Worse than filed: `AGENTS.md` is 2,025 lines and `BACKLOG.md:98` still names v0.18.0 as the latest release. |
| #570 | Direction question: M17 per-turn staging of one save vs. general mechanics for a playable client | **needs the owner** | No recorded answer: `AGENTS.md:1361` says staging is paused at Turn 65, but `docs/plan.md` and decision 0008 do not mention it. |
| #610 | Game options, view presets, Find City and other small client gaps from the coverage matrix | **still real** | Zoom presets, grid, hidden terrain and Find City are done (`fe4bd73`, `f42c055`). Missing: the three option dialogs, Game Profile, Rename city, edge scrolling, mouse preference. Hotseat needs the owner. |
| #623 | Go To: the original's G is a city list and tile Go To is a map drag | **fixed already** | G opens the city list (`2c8d9f4`) and the map drag is bound (`897595a`, `fbfb252`). "Pick on map" (`client/mod.rs:3952`) is the opt-in the issue left to the owner. |
| #738 | Milestone v0.27.0 — the original unit AI, ported block by block (unwired) | **obsolete** | v0.27.0 is tagged at `1ede7aa` and recorded in `e859111`; only the closing is left. |

## Milestone stories

| Milestone | Stories and verdicts | What is missing |
| --- | --- | --- |
| 16. Science, rates, government | #194 **needs the owner** (Released in v0.18.0); #195 **needs the owner** (Released in v0.18.0); #196 **needs the owner** (Released in v0.18.0) | Only owner acceptance on both clients (`docs/v0.18.0-readiness.md`). |
| 17. Save and scenario entry | #197 **still real** (Experimental entry only); #198 **still real** (Experimental entry only) | Faithful admission of a profile: pending-choice and fog state, an admitted initializer, then atomic entry and acceptance. Blocked on #570. |
| 18. Diplomacy: contact and peace | #199 **needs the owner** (Built); #200 **needs the owner** (Built) | Only owner acceptance of the peace route (`docs/m18-diplomacy-readiness.md`). More exchanges are #96. |
| 19. Reports and help | #201 **needs the owner** (Eight families shipped in v0.19.0); #202 **still real** (Casualty Timeline and About missing) | The engine keeps no record of dead units (`human/reports.rs:226`), so the F2 casualties tab and Ctrl-D are missing. Then acceptance. |
| 20. Experiments | #204 **still real** (Not started) | Batch resume, first-divergence comparison, outcome reports. Possible now for generated worlds; scenario starts wait for #197. |
| 21. Observer | #205 **still real** (Not started) | Typed scenario events, custom labels, objective inspection. The stream carries events as plain strings (`observer.rs:29`). Waits for #197 and #204. |
| 22. Recording | #207 **still real** (Not started) | Start/stop/save/open and markers in both clients. `tot-record` can already build human bundles; `crates/totui` does not use it. The observer half waits for #205. |
| 23. Production queues | #189 **still real** (Not started) | Everything: queue state, commands, checkpoint format, UI. Needs a reviewed control design first. |
| 24. Rally points | #190 **still real** (Not started) | City setting, assignment on completion, UI. Its routing prerequisite (Go To) now exists. |
| 25. Author tools | #208 **still real** (Not started) | Reference lint with source locations, change diffs, dry runs. Lint could start alone; dry runs wait for #204. |
| 26. AI adoption | #209 **still real** (Gated) | Behind the client gate and #204. |
| 27. AI protocol | #92 **still real** (Gated) | Behind the client gate. |
| 28. AI tournaments | #93 **still real** (Gated) | Behind #92 and #204. |
| 29. Original-AI inventory | #118 **still real** (Gated) | Behind the client gate. The unit-AI ports cover part of the inventory. |

## New finding (no issue filed)

Two mutation entries are stale in lists outside the README table, so #740's repair did not reach them. `tools/mutation_check.py` reports `NOMATCH` when the old text does not occur exactly once:

- `region-step-finder-survivors.json`, "near test": 0 matches in `step_finder.rs`.
- `ai-ferry-city-survivors.json`, "share water args": 2 matches in `ai_ferry.rs`.

Both are documented as not killed, so no published kill count is wrong. Track B1 owns `ai-ferry-*`; the other entry fits track I.

## Proposed tracks

None overlaps tracks A to E. "Pinned" means listed in `docs/scenario-engine-baseline.json`, so the orchestrator refreshes the baseline at merge.
Sizes are in slices of one commit each. **I and J both edit `client/mod.rs`, and H's last slice does too: run those one after the other.** K is independent of everything.

| Track | Issues | Slices | Depends on | Pinned files |
| --- | --- | ---: | --- | --- |
| G. Browser reliability | #498, #499, #291, #501 | 4 | none | `play.js` |
| H. Ending a game | #97 | 6-8 | owner scope for the spaceship; G before its last slice | `turn.rs`, `human.rs`, `checkpoint.rs`, `lib.rs`, `player.rs`, `client/mod.rs`, `routes.rs`, `play.js` |
| I. Follow-up sweep | #347-#349, #370-#373, #462, #463, #500, #569 | 4 | none | `client/mod.rs`, `client/scenario.rs`, `engine/src/scenario.rs`, `player.rs` |
| J. City window and small client gaps | #561, #566, #568, #610 | 5 | after I | `client/mod.rs`, `human.rs`, `player.rs`, `checkpoint.rs` |
| K. Experiment batches | #204, generated worlds only | 3 | none | none |
| L. New-game wizard | #567 | 5 | after H and J | `human.rs`, `client/mod.rs`, `checkpoint.rs` |

### Track G: browser input and artwork reliability

**Goal.** A click never acts on a screen the player has not seen, and one failed image never blanks the game.

**Owns.** `crates/totui/src/client/play.js`, `play.html`, `browser.rs`, a new `tools/check_browser_paint.cjs`, `docs/tracks/fragments/G.md`.

**Method.**
1. #498: take the request revision from the painted frame and refuse gameplay input while a newer frame is loading. Keep focus, display and opponent ticks working. The new test holds a sprite across a revision change.
2. #499: drop a rejected sprite promise from the cache and retry at a bounded rate. Test both the first frame and a later transition.
3. #291: tell the player to reload after a token 403, and show the version and short SHA on the page. The desktop title is left to the orchestrator.
4. #501, first slice: expose the active dialog's name, choices and selection outside the canvas for setup, research and city naming. If the frame lacks that data, stop and report, because adding it needs `client/mod.rs`.

**Done when.** The new test fails on the old `play.js` and passes on the new one, `tools/check_client_browser.cjs` still passes with the city fixtures, and the fragment gives the new `play.js` hash.

### Track H: ending a game

**Goal.** A standard game can be won, lost or retired from, with a final score, on both clients. The coverage matrix lists this among the rows that decide whether sustained play works.

**Owns.** A new `crates/engine/src/victory.rs`, new probes, vectors and mutation list, the end-of-game call sites in `turn.rs`, `human.rs`, `human/checkpoint.rs`, `player.rs` and `lib.rs`, an end screen under `crates/totui/src/client/`, `docs/tracks/fragments/H.md`.

**Method.**
1. Decode the native end conditions and final score from `civ2.bak` (conquest, date limit, retirement). `docs/evidence/original-victory.json` covers only the scenario ENDGAME event.
2. Port them as a native-checked kernel, with a mutation list.
3. Wire conquest, defeat and the date limit into the round, checkpoint included. Expect a golden refresh.
4. Add Retire and the end screen on both clients. Ctrl+R must also be added to the key list in `play.js`, so do this slice after G is merged.
5. The spaceship (F12, parts, launch, arrival) is a separate second half. **The owner decides whether it is in scope now.**

**Done when.** A generated game ends by conquest, by defeat, by date and by retirement on both clients; replay is byte-identical; every reachable mutation is killed.

### Track I: follow-up sweep

**Goal.** Close the small review follow-ups that are still real, and make the first documents a session reads true again.

**Owns.** The lines named in the tables above in `client/mod.rs`, `client/scenario.rs`, `client/city.rs`, `client/style.rs`, `engine/src/scenario.rs`, the test module of `player.rs`; `tools/import_dependencies_check.py` and its artifact; `region-step-finder-survivors.json`; `README.md`, `docs/playable-clients.md`, `docs/milestones.md`; `docs/tracks/fragments/I.md`.

**Method.**
1. Client: keep the list page while paging a report (#372), name or filter the picker truthfully (#373), reach every specialist (#349), reword the "surface" error (#347).
2. Engine and evidence: the 0x33 message (#348), the `unit_orders` fog test (#462), the dependency limits text (#370), the population claim (#463), the stale mutation entry.
3. A scripted source-recovery route (#371).
4. Documents: launch instructions (#500); fragment text for a short `AGENTS.md` and a current `BACKLOG.md` (#569). Moving the release history changes what every session loads, so the owner should see it first.

**Done when.** Each issue has a test or a corrected line to cite, and the added PageDown from this report passes.

### Track J: city window and small client gaps

**Goal.** Finish the client rows that need no new native mechanics.

**Owns.** `client/city.rs`, `client/city_panels.rs`, `client/atlas.rs`, the needed parts of `client/mod.rs`, `chrome.rs`, `human.rs`, `player.rs` and `checkpoint.rs`, the atlas manifest, `docs/tracks/fragments/J.md`.

**Method.** One slice each: activate or disband from the Support pane (#561); supply and demand lines (#566); yield and improvement icons (#568); Rename city as a checkpointed command (#610); Game Options with the settings that have an effect today (#610). Compare each with a reference capture first.

**Done when.** Both clients pass their real-input routes, replay is byte-identical, and the coverage-matrix rows are updated. The matrix is behind the code: its fuel-budget and second-pillage-block notes are out of date.

### Track K: experiment batches for generated worlds

**Goal.** Resume an interrupted experiment and show where two runs first differ (#204, without scenario starts).

**Owns.** `crates/totctl/src/experiment.rs` and its tests, `docs/experiment-manifests.md`, `docs/tracks/fragments/K.md`.

**Method.**
1. Resume a partly finished batch: verify finished recordings, rerun the rest, reject a changed manifest.
2. Compare two recordings and report the first differing round and order.
3. Outcome reports with stall and stop reasons; unknown objectives stay unknown.

**Done when.** An interrupted and resumed batch is byte-identical to an uninterrupted one, and the comparison finds a planted divergence. The scenario half of #204 stays open.

### Track L: new-game wizard

**Goal.** Start a game with the original's choices: barbarians, tribe, leader, gender, city style and world shape (#567).

**Owns.** `crates/engine/src/newgame.rs`, `worldgen.rs`, the setup screens, `docs/tracks/fragments/L.md`.

**Method.**
1. Version the new-game descriptor so existing descriptors keep their meaning.
2. Add barbarian level, tribe, leader and city style, and show them in game.
3. Map land form, climate, temperature and age to generator parameters, labelled as engine design.
4. Build the dialogs in the original's order on both clients.

**Done when.** Each choice is visible in the running game, a seeded start is reproducible, and default starts are unchanged.

## Decisions for the owner

1. **#570:** is Milestone 17's per-turn staging over? This also settles #197, #198 and #622.
2. **#97:** is the spaceship part of the next end-of-game work?
3. **Acceptance on both clients:** #194-#196, #199-#201, #283, #284, #562-#564 are built and wait only for you; #259 waits for your trial.
4. **Closing:** the 14 MUST-FIX issues, the fixed follow-ups, #623, #738 and #266 can be closed. #19 and #113 need a short look first.
