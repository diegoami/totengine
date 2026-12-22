# Track D: composed replay of `0x50ee31`

## `crates/engine/src/ai_ferry.rs` (mod list, after `pub mod air;`)

```rust
pub mod compose;
```

## `docs/evidence/README.md` (new section after "The unit AI's direction loop")

## The unit AI's generic role code in sequence (`0x518349` to the return)

Each block above is replayed from its own sentinel frame. [`tools/ai_whole_check.py`](../../tools/ai_whole_check.py) checks the hand-over between them:
it enters the unpatched civ2.bak routine `0x50ee31` once, at `0x518349`, from a sentinel frame holding only the locals the preceding section writes, and
lets it run on by itself to the epilogue `0x51b2ba` or to the exit `0x5125a8` ([`ai-whole.json`](ai-whole.json),
[`ai-whole-vectors.txt`](ai-whole-vectors.txt), 2,000 native contexts). [`engine::ai_ferry::compose`](../../crates/engine/src/ai_ferry/compose.rs)
(**not wired**; `native_whole_vectors`, **247 breakages**, 2 documented equivalents, [`mutations/ai-whole.json`](mutations/ai-whole.json)) chains the
block kernels by their stop addresses over one carried frame and compares, per context: the block entries in order (every loop iteration), every frame
local written, the unit record (orders, mission, flags, spent movement, step byte, go-to), the city sizes, the answer in `eax` and the calls with their
arguments, in order. A local read before any write fails the run. All 2,000 contexts replay; **no mismatch in a block kernel** was found.

Sequence coverage: `0x518349..0x51b2ba`, that is the go-to, role-1 and join-city blocks, the walk set-up, the whole direction loop `0x518c2a..0x51abec`, the
pick, the apply block `0x51aca2` and the finishing block `0x51add9`. Cases reaching each block entry are in the report (`cases_reaching`). The go-to
`0x505b1f` runs natively and the driver models its record writes (orders `0x0c`, mission, destination), which the finishing block then reads. A live unit
is in slot 0 in 570 of the 2,000 cases.

What the composed replay does **not** check: `0x50ee31..0x518349` (the prologue and every section before the generic role code), and the sea-domain pass
behind `0x5125a8`. The entry locals are drawn independently, so combinations the preceding code could not produce are included, and relations it enforces
between them are not checked. Part of the draws are focused
(the sea-pass exit, the role-1 want mask, empty foreign cities, the two captures, the arrival, a go-to unit at the walk), added where a driver mutation
survived for lack of cases. The world does not change during the loop: the capture `0x4a7eb3`, the remover `0x56c652` and the city refresh are
recorded stubs.

One branch of the `strike` kernel has no counterpart in the original: `if def < 0 { return }` after the defender choice. The original does not test the
answer of `0x53fa30` and reads the record before the unit table. The chooser answers -1 only for an ocean tile whose stack holds no sea or air unit (a
state the game does not produce), so the probe's chooser stub answers a member of the asked stack, as the block probe's does.

## `docs/evidence/README.md` (in "Where the unit AI stands")

Replace "what is not: a composed replay of the whole function `0x50ee31` (each block is checked from a sentinel frame at its entry, not in sequence), and
the wiring" with "the code from `0x518349` to the return is also replayed in sequence (above); what is not: a composed replay of
`0x50ee31..0x518349`, and the wiring".

## `docs/evidence/mutations/README.md` (table row and equivalents)

| `ai-whole.json` | `crates/engine/src/ai_ferry/compose.rs` | `native_whole` | 247 (+2 equivalents, below) |

`ai-whole` equivalents (both inside the composed driver): the `strike` block's `-0xa8` read as 0 (the kernel stores `-0xa8` only after setting it to 1 or
2, so the value read is never used); the pick's `-0xc4` read as 0 (in sequence the walk set-up writes `-0xc4 = 8` together with `-0x4c = 0` and every
best-direction update writes a direction below 8 together with `-0x4c`, so `-0xc4 == 8` never meets a set `-0x4c`; the block's own replay kills it).

## `docs/remote-handoff.md` (in "THE UNIT AI IS BLOCK-COMPLETE")

Replace "Not ported: a composed whole-function replay of `0x50ee31` and the wiring (the owner's call)." with "`0x518349` to the return is replayed in
sequence (`engine::ai_ferry::compose`, `tools/ai_whole_check.py`, track D). Not done: the composed replay of `0x50ee31..0x518349` and the wiring (the
owner's call). Lesson: `0x53fa30`'s answer is not tested by the unit AI, so a probe's defender stub must answer a stack member."
