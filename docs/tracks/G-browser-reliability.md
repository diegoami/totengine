# Track G: browser input and artwork reliability

Owner-approved 2026-12-22, from the track F triage ([triage-report.md](triage-report.md)). Issues: #498, #499, #291, #501 (first slice only).

**Goal.** A click never acts on a screen the player has not seen, and one failed image never blanks the game.

**Owns.** `crates/totui/src/client/play.js`, `play.html`, `browser.rs` (all in `crates/totui/src/client/`), a new `tools/check_browser_paint.cjs`, `crates/totui/build.rs` (new, only if the build stamp needs it), `docs/tracks/fragments/G.md`.

**Method.**
1. #498: take the request revision from the painted frame and refuse gameplay input while a newer frame is loading. Keep focus, display and opponent ticks working. The new test holds a sprite across a revision change.
2. #499: drop a rejected sprite promise from the cache and retry at a bounded rate. Test both the first frame and a later transition.
3. #291: tell the player to reload after a token 403, and show the version and short SHA on the page. The desktop title is left to the orchestrator.
4. #501, first slice: expose the active dialog's name, choices and selection outside the canvas for setup, research and city naming. If the frame lacks that data, stop and report, because adding it needs `client/mod.rs`.

**Done when.** The new test fails on the old `play.js` and passes on the new one, `tools/check_client_browser.cjs` still passes with the city fixtures, and the fragment gives the new `play.js` hash.

## Notes from the orchestrator

- Read each issue in full: its **Acceptance** paragraph is the test to meet. The issues' code links point at `980e6cc`; work from `main`.
- `play.js` is baseline-pinned (`docs/scenario-engine-baseline.json`): refresh the baseline and the inventory locally only, to prove `make test`, and restore them before committing.
- The build stamp must not make tests or goldens depend on the commit, and a build without git must still work (say "unknown"). Do not change `routes.rs`, `client/mod.rs` or the desktop client.
- #501 is the first slice only (setup, required research, city naming), and #291 stays open for the owner's acceptance: this track fixes its browser parts.
- Original artwork never goes into the repo; the new browser test uses synthetic frames and sprites.
- One commit per slice, in the order above. If slice 4 is blocked, finish and report slices 1-3.
