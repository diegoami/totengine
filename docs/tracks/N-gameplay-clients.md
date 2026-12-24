# Track N — gameplay and the clients (OpenCiv2 wave, 2026-12-24)

Difficulty: slice 1 is E (text); the rest is H (both clients, baseline-pinned files). Model: Sonnet for
slice 1, the strongest available model after it. Depends on nothing. Follow `docs/tracks/README.md`.

## Owns

`crates/totui/src/client/**`, `docs/ui/**`, `docs/manual.md`,
`crates/engine/src/{human,player,campaign,restart,tribes,newgame}.rs`; for slice 1 only, the wording in
`crates/engine/src/scenario.rs` (preflight strings), the module docs of `crates/engine/src/capture.rs`
and `crates/engine/src/trade_routes.rs`, and the rows named in #793 of `docs/ui/coverage-matrix.md`.
Everything else goes into `docs/tracks/fragments/N.md`.

## Slices

1. **#793** (E). The scenario preflight still says MAKEAGGRESSION's consequences are not modelled and that
   the engine never runs a civil war; both run since v0.26.0. Correct the preflight strings, the two module
   docs and the coverage-matrix rows named in the issue. Keep each claim to what the code does; do not
   describe the unwired parts as done (per-type counts, the captor word and the notices are not modelled).
   Check the strings' tests (`crates/engine` scenario tests) and the clients' preflight tests.
2. **One bounded client package** (H). From `docs/ui/client-milestones.md` and the open rows of
   `docs/ui/coverage-matrix.md` (#561, #566, #568, #610), take the smallest package whose contract is fully
   written in `docs/ui/screen-contracts.md`. Both clients, with their automated input tests. If two
   candidates are equally small, take the one a player meets earliest in a game.

## Rules

- No new rule and no change to a default: a package shows what the engine already decides.
- The original game is the look and layout target (`docs/decisions/0009-client-design-direction.md`).
- Owner acceptance of a new route stays open; say so in the fragment and the report.
- Slice 2 waits for nothing, but rebase on `main` before its pull request: track Q may follow slice 1.

## Done when

Each slice is merged (or its pull request is ready with green CI), its fragment is written, and the report
names the routes a player should try by hand on each client.
