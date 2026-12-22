# Track A: release housekeeping and the two review follow-ups

**Goal.** (1) Record the v0.27.0 release once the owner has published it; (2) fix #743; (3) fix #744.

**Owns.** `crates/totui/src/client/routes.rs`, `crates/totui/src/client/tests.rs`, `crates/engine/src/ai_ferry/units_loop.rs` (doc comments only), `tools/ai_loop_check.py` (docstring only),
`docs/tracks/fragments/A.md`. The orchestrator applies the registry text. Only this track may change `routes.rs` or the baseline-pinned UI files in this phase.

## A1 Record the release (only if `git ls-remote --tags origin v0.27.0` shows the tag)
Mirror the earlier release-recording commit (`git show 13937d3 --stat`): fragment text for `AGENTS.md` (status shorthand: "v0.27.0 is RELEASED at exactly reviewed SHA `1ede7aaf73c3db5b730bf17db71b12b2251c0424`,
Codex (GPT-6) AGREE on #738 round 2 after round 1's BLOCK at `e8abd30`"), the `[0.27.0]` readiness line (`docs/v0.27.0-readiness.md` status: released), and the CHANGELOG header date. Closing #738 and #739-#742 is the
orchestrator's job (comment ending with the repo footer), not yours. If the tag does not exist, skip A1 and say so.

## A2 #743: keyboard help rows under the Close button
Read the issue (`gh api repos/diegoami/totengine/issues/743`). The help overlay rows (`HELP` in `routes.rs`, pitch from `help_pitch()`) must stay clear of the Close button rectangle
(`(212, 595, 240, 40)` in `client/mod.rs`) as well as inside the 768-pixel canvas. Options: move the Close button below the rows, or paginate/redistribute the rows (two columns balanced, three sections moved).
Extend `keyboard_help_opens_from_map_button_and_city_and_is_inert` (or add a test) to assert both bounds: every help row's text box is inside the canvas AND outside the button rectangle drawn after it.
Verify the test fails on the old layout (change the code temporarily). The SDL/browser clients share the drawing code; check `play.js` still matches. Because `routes.rs` is baseline-pinned,
write in your fragment: "refresh the baseline hash of routes.rs and regenerate the inventory" and give the new sha256 you computed (`sha256sum crates/totui/src/client/routes.rs`); the orchestrator re-does it at merge.

## A3 #744: the transport retry is in the first pass
The retry (`pass != 0 ... continue`) runs in pass 0. Correct the prose in `units_loop.rs` (module doc), `tools/ai_loop_check.py` (docstring) and give the corrected sentence for `docs/evidence/README.md`
("The computer civ's unit loop") in your fragment. No code or vector change: confirm `cargo test -p engine --lib native_loop` still passes and the mutation anchors in `docs/evidence/mutations/ai-loop.json` still match once
(run the anchor check from the track README's pattern: `s.count(old)==1` for every entry).

## Done when
`make test` green on your branch (the inventory test fails until the baseline is refreshed: do that locally to prove it, and list it in the fragment), fragments written, report sent.
