# Track E: wiring design (documents only; no code until the owner decides)

**Goal.** Give the owner what is needed to decide whether and how the native-checked unit-AI kernels drive the built-in AI. Deliver `docs/decisions/<next number>-unit-ai-wiring.md` (check the numbering in `docs/decisions/`)
as a **draft decision record** with the options, a recommendation and the questions below. **No engine code.**

**Owns.** the decision draft and `docs/tracks/fragments/E.md`. Read-only elsewhere. Start only when the owner says so.

## Questions the record must answer
1. What drives what: an opt-in policy object (`UnitAiPolicy`) the turn loop calls per unit, replacing today's built-in unit orders, or a per-civ switch? Where exactly does the engine call the AI today (`crates/engine/src/{turn,ai*,player}.rs`)?
2. Inputs the kernels take that the engine does not model (list them from the kernel module docs: combat odds `0x541425`, defender `0x53fa30`, note lookup `0x479509`, attitude `0x4546ae`, reputation/pair-counter bytes,
   city counts per landmass, movement allowances, multi-map link table, the scenario globals): for each, state whether to model it, approximate it or drop the branch, and the evidence it would need.
3. Determinism and checkpoints: new state (AI notes, plan notes, the frame locals) and whether it enters round fingerprints and `docs/evidence/generated-campaign-v1.ctc` (which would force a golden refresh).
4. Behaviour risk: which scenarios/campaign goldens change, how to keep opt-in off by default, how to validate against native play (native observation evidence, Wine oracle).
5. Baseline-pinned files the wiring would touch (`lib.rs`, `player.rs`, ...), test strategy, and a slice plan with sizes.
Cite file:line for every claim about current code.

## Done when
The draft is complete and self-contained; report sent with the three decisions the owner must make.

## Started (owner, 2026-12-24): "yes, wire it"

The owner decided that the original unit AI is to be wired in. This is an exception to "full-AI implementation stays behind complete playable clients"
for the ported unit AI. The design record is still the first step; it now plans **how**, not whether, and the wiring follows it without waiting for a second
approval of the principle. The rules at the top ("start only when the owner says so", "no engine code") hold for the design step alone.

The record must also:

6. Build on the opponent policies that exist (`AiPolicy` in `crates/engine/src/campaign.rs`, `builtin-1`): start as a **new policy that a game can choose**, leaving
   `builtin-1` and its recorded games as they are. Say what must be shown before it could become the default; that switch is the owner's.
7. Use the state of the port as it is now (`docs/remote-handoff.md` has older notes; tracks B, C and D, `AGENTS.md` and `ai_ferry.rs` are newer), and say which parts of
   a unit's turn are still not ported or not replayed as one sequence.
8. Place the computer purchases (`engine::ai_purchase`): the three inputs whose producers are not decoded (`0x5f7270`, `0x5f68bf`, `0x6287e8`/`0x6287ec`), and what
   happens while production itself stays the built-in one (#119).
9. Checkpoints replay the recorded orders and store no game state: state that new policy needs is rebuilt by the replay. Check that this holds for everything proposed,
   and that the state is covered by the world checksum or by a fingerprint of its own.
10. Track R (#803) is changing the cost and refusal of steps. Plan the wiring on top of it; it touches `player.rs`, `ai.rs`, `goto.rs` and `movement.rs` until it is merged.
11. End with slices that can each be merged alone: files, size, evidence, test, and which can run in parallel. The first slice should let a headless campaign play.
