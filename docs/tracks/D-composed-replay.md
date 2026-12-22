# Track D: composed whole-function replay of `0x50ee31`

**Why.** Every block of the unit AI is replayed from its own sentinel frame; nothing checks the blocks in sequence (frame carry-over between blocks, the jump targets, early exits). This track adds the sequence check.
**Start only after tracks B and C are merged** (it changes the shared harness and needs the final probe set).

**Owns.** a new module `crates/engine/src/ai_ferry/compose.rs` (a `UnitAiFrame` carrying the locals the blocks read and write, and `unit_ai(...)` chaining the kernels by their stop addresses),
`tools/ai_whole_check.py`, `docs/evidence/ai-whole*.{json,txt}`, `docs/evidence/mutations/ai-whole.json`, `docs/tracks/fragments/D.md`.

## Method
1. Probe: call the unpatched routine whole (`o.call(0x50ee31)`, no arguments) over 2,000 random worlds built with the shared harness, the callees that need a UI or other kernels' state stubbed and recorded exactly as the block probes do
   (note writers, go-to `0x505b1f`, spend `0x56cddc`, remover `0x56c652`, the odds probe `0x541425`, defender `0x53fa30`, ...). Record the final unit record, the answer in `eax`, the frame-independent effects and the call log.
2. Kernel: a driver that starts from the prologue kernels (`unit_ai_prologue`, `ai_rest`, ...) and follows each block's `stop` to the next block, feeding the block inputs from the carried frame. Where a block's input is today a vector field
   that the original computes in an earlier block, derive it from the carried frame instead (this is where real mismatches will show: report each as a finding, fix in the kernel with its own mutation check).
3. Start with one section (the generic role code `0x518349..0x51aca2`, entered from a frame written by the preceding section) before widening to the whole function; commit that milestone and report it even if the whole is not reached.

## Done when
A stated share of the function (say which addresses) replays in sequence over 2,000 worlds with every reachable mutation of the driver killed; remaining gaps listed by address in the fragment. Report sent.
