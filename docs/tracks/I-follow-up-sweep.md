# Track I: follow-up sweep

Started 2026-12-23, from the track F triage ([triage-report.md](triage-report.md)). Issues: #347, #348, #349, #370, #371, #372, #373, #462, #463, #500, #569.

**Goal.** Close the small review follow-ups that are still real, and make the first documents a player or a session reads true again.

**Owns.** The places the issues name in `crates/totui/src/client/{mod,scenario,city,style,tests}.rs`; the message text in `crates/engine/src/scenario.rs`; the test module of `crates/engine/src/player.rs` (not its code);
`tools/import_dependencies_check.py`, `docs/evidence/import-dependencies.json`; `docs/evidence/mutations/region-step-finder-survivors.json`; a client check script for #371; `README.md`, `BACKLOG.md`, `docs/playable-clients.md`,
`docs/milestones.md`, `docs/decisions/0008-scenario-platform.md`; `docs/tracks/fragments/I.md`. Track M edits `human.rs`, `victory.rs`, `campaign.rs` and may edit the code of `player.rs`: leave those alone.

**Method.** Read each issue in full; its acceptance text is the test to meet. The triage's line numbers are from `98715d1`: find the places again. One commit per slice.
1. Client: keep the list page while paging a report (#372, the triage names the failing test), name or filter the picker truthfully (#373), reach every specialist (#349), reword the "surface" error (#347).
2. Engine and evidence: the 0x33 message and the decision example (#348), the own-units-only test of `Observation::unit_orders` (#462: it must fail when the filter is removed), the dependency limits text (#370), the population claim (#463), the stale mutation entry "near test".
   For #463 look for the native table first (a probe may settle it); if you do not settle it, say "engine's table" and drop the claim.
3. A scripted source-recovery route with the real client (#371), with synthetic or restored private inputs that are never committed.
4. Documents: launch instructions checked by running them (#500), a current `BACKLOG.md` (#569; latest release v0.28.0, 2026-12-23). `AGENTS.md`: do not edit it. Put a proposal for a shorter one into the fragment; the owner decides, because it changes what every session loads.

**Done when.** Every issue has a test or a corrected line to cite, and the PR says `Closes #N` only where the whole acceptance is met. #569 stays open for the `AGENTS.md` part.
