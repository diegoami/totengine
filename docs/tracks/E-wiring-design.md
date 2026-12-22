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
