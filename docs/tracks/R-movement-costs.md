# Track R — ordinary steps cost what the original charges (owner, 2026-12-24)

Difficulty: H (parity, core movement, both clients). Model: the strongest available. Issue #803.
Follow `docs/tracks/README.md`, its supplementary rules included.

**Owner's decision (2026-12-24): the original's step rules become the default** for people and computer civs. This settles the "open
owner decision" in `docs/evidence/README.md` (the 2026-11-25 correction to the movement kernel). No option keeps the old rules.

## Owns

`crates/engine/src/{movement,goto,step_finder,caravan,transport,capture,effects,player,ai}.rs`, only as far as a step's cost, refusal or
result passes through them; tests of other modules whose expected numbers the new rules change; `crates/totui/src/client/**`
for the refusal's message and its tests; `docs/manual.md`, `docs/ui/**`; new `tools/movement_step_check.py`,
`docs/evidence/movement-step*` and `docs/evidence/mutations/movement-step*.json`. Everything else goes into `docs/tracks/fragments/R.md`.

## What native ToT does

`docs/evidence/editions/case-U02-step.json` (track P) ran the step routine `0x54c69b` and lists four causes of difference. They are
leads: that record's engine side is a transcription, and its bounds are narrow.

1. **Road and railroad** discounts need a road, railroad or city at both ends.
2. **River**: a diagonal step along a river. Units that treat all squares as road.
3. **Zone of control**: a step between two tiles in it is refused, not charged. Take the exceptions (own city or units, alliance, the type flag, kind of
   terrain, air and sea units, what the refusal writes and spends) from the native routine. `step_finder.rs` holds `0x56b307`, native-checked.
4. **The partial-move roll**: ordinary orders pass no roll today, so a unit with any movement left always arrives. Establish what native does
   for a human's and a computer's ordinary step, and match it. Its own commit, because it also moves the random sequence.

## Method

1. A native probe of `civ2.bak` with recorded contexts (1,000 to 2,000), covering the exceptions above, a human's step as well as a
   computer's, and the edges of the map. Reuse track P's harness. Then a Rust replay of those contexts through the function that ordinary orders use.
2. Mutations: at least ten, every reachable one killed.
3. Every route of an ordinary step uses the one rule: move order, Go To, landfall, occupying a city, caravan arrival, event-aware moves. Keep the staged
   scenario code (`scenario/**`), which supplies its own route, byte for byte the same in its results; if it cannot be, stop and report.
4. Built-in computer players must not repeat a refused step for ever or lose their turn to it. Show it with full generated campaigns
   over several seeds, before and after: the end of every game, turns, cities, units, refused orders.
5. Go To: the walk pays what its search assumed, and stops cleanly on a refusal.
6. Both clients tell the player why a step was refused, in the original's words if its text can be identified, with automated input tests.

## Rules

- A test whose expected value changes is changed only with the native reason beside it. Never drop or loosen one. List them all in the report.
- Goldens and campaign evidence: say which change and why before regenerating; compare old and new.
- **Saved games.** Checkpoints and campaign files replay orders under an engine version string. Find out what a v0.30.0 save does on this branch: a clear
  refusal, a silent divergence, or neither. Do not change the format or the version; report it with a proposal.
- No AI wiring, no checkpoint or save format change, no other rule. #800, #804 and #799 are not part of this.

## Done when

The native contexts replay through ordinary orders, the campaigns finish, both clients explain a refusal, the whole gate is green
(baseline and inventory excepted: the orchestrator refreshes those), and the pull request is ready.
