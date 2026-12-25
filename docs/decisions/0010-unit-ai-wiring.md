# Decision 0010 — wiring the original unit AI

Status: **design, for building** (track E, 2026-12-24). The owner decided the same day that the original unit AI is wired in
([brief](../tracks/E-wiring-design.md), "Started"); this record says how. The three choices left to the owner are in §Owner choices.

Code is cited at `main` `0ccba47`, track R at its branch `2664d92` ([PR 805](https://github.com/diegoami/totengine/pull/805), a draft).
Bare file names are under `crates/engine/src/`, the unit-AI blocks under its `ai_ferry/`.
Labels: **native** = replayed against `civ2.bak` by an existing probe; **static** = read by this track in the disassembly of
`civ2.bak`, not run; **run** = a throwaway program of this track over the engine (not committed); **judgement** = mine.

## Decision

1. **A new opponent policy a game can choose, `original-units-1`.** `builtin-1` and its recorded games stay as they are.
   Research and production stay `builtin-1`'s; only units change hands.
2. **The engine runs the unit AI, through one new order.** The policy's player answers `Order::UnitAi` until the engine says it is done.
   Each such order runs one unit's visit of the original's loop `0x51b414` (all its dispatcher runs) inside `apply_order`.
   The log gets one line per visit, so an order log replays without the player.
3. **All new state lives in `WorldState`, in one optional block** (`native_ai: Option<Box<NativeAi>>`), created by the first
   `Order::UnitAi`. It joins the checksum only when present, so no existing fingerprint or golden moves.
4. **The unit AI gives orders; the ordinary step carries them out.** A new executor for `0x4a3369` asks the ported step finder for a
   direction and hands the step to the same functions as a move order, on track R's rules. No second movement, battle or capture code.
5. **Coverage grows by unit kind.** The first slice covers land fighters (roles 0 and 1). A kind not yet covered keeps `builtin-1`'s
   orders. The policy is called experimental until the acceptance list below is met.
6. **The largest missing piece is not in the unit AI.** The turn-start strategy pass `0x505df1` (3,803 instructions, static) writes most of the tables
   and unit missions the unit AI reads, and it is mostly unported. Land units can play without it; they will not play like the original.

## Slices

Sizes are judgement, in Rust lines with tests: S under 300, M 300 to 800, L 800 to 2,000. Every kernel slice follows the usual gate
(2,000 native contexts, replay, mutations). "Pinned" files need the baseline refresh by the orchestrator.

| # | Slice | Files | Size | Evidence and test | Needs | Parallel with |
| --- | --- | --- | --- | --- | --- | --- |
| **E1** | **Policy, state, loop, step executor, land fighters: a headless campaign plays** | new `engine/src/native_ai.rs`, `native_ai/{frame,run,step}.rs`; `campaign.rs`; pinned `player.rs`, `human.rs`, `lib.rs`; `unit_orders.rs`, `combat.rs`; draw inputs of six kernels | L | the kernels' vectors still replay; new native vectors for the odds mode; generated campaigns over 8 seeds to the date limit; log and checkpoint replay; goldens unchanged | R merged | E2's probe, E3, E5 |
| **E2** | The land path as one native sequence, `0x50ee31` to the return, on worlds taken from our campaigns | new `tools/ai_land_whole_check.py`, its evidence, a replay test in `native_ai/` | M | 2,000 native contexts through the driver E1 ships | probe: nothing; replay: E1 | E3, E5 |
| **E3** | Strategy pass, tables: `0x5063c6..0x50841e`, and the humans' wonder counts `0x473ac9` | new `engine/src/strategy_tables.rs`, `tools/strategy_tables_check.py`; one call in `native_ai.rs` | L | native contexts per part (2,044 instructions) | kernel: nothing; call: E1 | E1, E2, E5 |
| **E4** | Settlers: sites, founding, joining, terrain jobs | `native_ai/run.rs`, `founding.rs`, `terrain_work.rs` | M | E2's harness with role 5; campaigns: cities over time | E1, E2 | E6, E7 |
| **E5** | Strategy pass, missions: `0x5085bb..0x509a51`, `0x505df1..0x5063c6`, stance `0x50841e` | new `engine/src/strategy_missions.rs`, its probe; one call | L | native contexts (1,759 instructions) | kernel: nothing; call: E3 | E1 to E3 |
| **E6** | Notes written outside the unit AI | hooks in `movement.rs`, `combat.rs`, `capture_effects.rs`, `pillage.rs`, `city_phase.rs`; `native_ai.rs` | M | reuse `ai_notes`, `refresh` vectors; new probe for `0x4cad56` (194 instructions) | E1, E3 | E4, E7 |
| **E7** | Computer purchases | `production.rs`, `native_ai.rs` | S | existing 2,000 contexts; campaigns: gold and wonders | E3 | E4, E6 |
| **E8** | Diplomats and caravans (roles 6, 7) | `native_ai/run.rs`, `step.rs` | M | E2's harness | E1, E3 | E4, E6, E7 |
| **E9** | Ships and ferrying (`0x5125a8..0x515af3`) | `native_ai/run.rs`, `step.rs`; unported helpers | L | a second composed probe; a scenario with ships | E3, E6 | E10 |
| **E10** | Aircraft and missiles | `native_ai/run.rs` | M | the composed air replay exists; a scenario with aircraft | E1, E3 | E9 |
| **E11** | Scenario starts from saved tables; both clients offer the policy | `tot-kit/src/sav.rs`, `human.rs`, `client/**` (pinned) | M | saves round trip; both clients' input tests | E4; owner choice 3 | E8 to E10 |
| **E12** | Automate Settler for people (#560) | `automate.rs`, `unit_orders.rs`, `client/**` | S | `ai_human_loop` vectors; client tests | E4 | any |

**Order.** Start E3, E5 and the probe half of E2 now: they touch only new files. Start E1 when track R is merged. Slices that both edit
`native_ai/run.rs` (E4, E8, E9, E10) merge one at a time. **Production (#119) is not a slice here**, but see the next section: E8 to E10 do little
in generated games without it.

## What makes the plan doubtful

* **Generated games contain only land fighters, defenders and settlers.** Run: four `builtin-1` campaigns of 300 rounds (seeds 1 to 4, `Original/Rules.txt`)
  built 1,128 fighters, 650 defenders and 350 settlers, and no ship, aircraft, diplomat or caravan. The military choices filter `domain == 0`
  (`ai.rs:447`, `ai.rs:513`, `ai.rs:539`). So the ferry, air, missile, diplomat and caravan kernels run only in scenarios, from events and
  villages, until the original's production choice `0x47e26b` (8,020 instructions, static; #119) is ported.
* **72% of the routine has never run as one sequence** (table below), and entry frames in the existing composed replay are drawn independently
  (`docs/evidence/README.md`, §The unit AI's settler block and generic role code in sequence).
* **Nothing here shows how well it plays.** Slice E1 plays with a new civ's tables, before any strategy pass. It may be weaker than `builtin-1`.
* **The kernels would read wrong occupancy today.** See §Inputs, first row of the hazards.
* **No original game runs in the cloud.** Position-by-position comparison under Unicorn is possible; a whole native campaign is not.

## How a turn runs

**Today.** `Game::play_turn` gives each living civ's player an observation, takes one order, submits it, and repeats up to 200 times
(`player.rs:2101-2140`, `ACTION_CAP` at `player.rs:900`). The human session does the same one order per work item (`human.rs:3074`, `advance`). Policies are seated in
`campaign.rs:73-83` and `campaign.rs:131-143`, and in `human.rs:1551-1558` and `human.rs:3175-3184`. All cities are processed at the round's end (`turn.rs:52`).

**With `original-units-1`.** For one civ's turn:

1. The player (a wrapper around `BuiltInAi`) first returns research and production orders, as today.
2. It then returns `Order::UnitAi`. The first one of a turn runs the strategy pass (E3, E5) for the civ. The original runs it in the civ's turn after its
   cities and before its moves (static: `0x4725c8` calls `0x471cdf`, `0x4709d1`, `0x5292d6`, `0x505df1`, `0x472311`; then `0x51b414`).
3. Each `Order::UnitAi` advances the loop's cursor (pass, slot) to the next covered unit that can act, and visits it: up to 21 dispatcher runs
   (`units_loop.rs`), each the unit AI, then `0x4a399a`.
4. The result is `unit-ai <slot> ...` or `unit-ai-done`. After "done" the player lets `builtin-1` order what still has movement (kinds not covered yet), then ends the turn.

Rules for the builder:

* **`0x4a399a` is not a test.** The dispatcher kernel calls it "the job test" and takes its answer as an input (`dispatch.rs:7`). Static: it *carries out* the
  orders: jobs (`0x4a2560`), fortifying (`0x4a2f99`), and one go-to step (`0x4a3369`, which calls the finder `0x48e615` and the move routine `0x54c69b`).
  Nothing in the unit AI itself moves an ordinary unit.
* **The civ-start order pass must skip these civs.** `begin_civ_turn` (`unit_orders.rs:352-378`) already works jobs and advances fortifying for every civ;
  with the dispatcher doing it too, each job would get two turns of work per turn.
* **`Order::UnitAi` does not count towards `ACTION_CAP`** (`player.rs:2119`, `human.rs:3131`). The loop ends by itself: every visit ends with the unit spent, asleep, gone or cut off at the 21st run.
* **No observation is built for it** (run: about 0.13 to 0.26 ms each, on 9 to 92 units). A `Player` method saying so, default "needed", is enough.
* **Attacks must be reported in the result.** `Game::submit` ends the peace count only for `Order::Move` that attacked (`player.rs:1956-1978`).
* **Stop a visit when the game ends or the civ is gone**, and pass the event engine on, so that UNITKILLED and CITYTAKEN fire as in ordinary orders.
* It is not a human `Command` and not offered to MCP agents; `apply_order` accepts it for a computer civ only.

### The step executor (`native_ai/step.rs`)

`advance_goto` (`goto.rs:182`) is the human's: it walks until spent, never attacks, and stops at gates. The computer's version takes **one** step per call:

| The finder's tile holds | Goes to |
| --- | --- |
| a rival's units | the ordinary attack |
| an undefended rival city | `OccupyCity`'s entry (`capture.rs`, `occupation_entry`) |
| a city, for a caravan that routes | `caravan_route_on_step` (`caravan.rs:127`) |
| a rival city, for a Diplomat | `computer_diplomat_choice` (`diplomat.rs:314`) |
| anything else | track R's `step_unit` (`movement.rs:266` on its branch) |

After the step it applies the computer's arrival rule (static, `0x4a34a0..0x4a35c6`): flag `0x80`, orders `0xff`, and the movement is spent for a ship, or when byte `+0x10` is
at least 10 and no rival stands beside. A refused step clears the orders and leaves the movement; the 21-run cut-off then ends the visit. Not covered by any port:
the three refusals only computer units get, which track R recorded and left out for want of bytes `+0x0d` and `+0x10`. The new block holds both, so E1 can add them on R's vectors.

## State

### The new block

| Part | Content | Size |
| --- | --- | --- |
| `civs`, cursor | which civs it runs; pass, slot, strategy done this turn | small |
| per unit, by slot, with the unit's `id` | word `+6` bits `0x8`, `0x80`, `0x100`, `0x200`; bytes `+0x0b` (who sees it), `+0x0d` (last step), `+0x0e` (mission), `+0x10`. Byte `+0x0f` is already `Unit::work` (`crates/engine/src/air.rs:5-6`) | 10 bytes |
| per civ and landmass | policy `0x5f7270`, `0x5f7070`, `0x5f6f70` (bytes), wants `0x5f6a70`, fears `0x5f6c70` (words) | 1,792 bytes a civ |
| per civ | 48 AI notes, 16 plan notes; words `0x5f6916`, `0x5f6918`; wonders per group `0x5f68bf`; type counts `0x5f6980`; pair counters `0x5f68f0`; stamps `0x5f7380` | about 700 bytes a civ |
| generator | the state of `0x554aa0`'s generator | 4 bytes |

* Slots are reused (`allocation.rs:41`), so an entry counts only while its stored `id` matches the unit's; else it starts at the creation defaults.
* A civ's part is reset when a tribe restarts or a civil war makes a civ, to what the native initializer writes (policy 5 everywhere, both note tables cleared; native, `new_civ.rs:206-225`).
* **Already modelled, contrary to the older list in `docs/remote-handoff.md`:** city counts per landmass `0x5f6e70` and marks `0x5f7170`
  (`ai_state.city_landmasses`, `landmass_flags`; `sav.rs:843-844`, refreshed at `turn.rs:68-69`), reputation, attitudes, ranks `0x607772`.
* The unit AI's frame (55 or so locals) is rebuilt for every run and never stored.

### Replay, checkpoints, fingerprints

* A campaign checkpoint stores setup, policy id, order log and fingerprint; restoring plays the policy again and compares bytes (`campaign.rs:145-223`). A human
  checkpoint replays its journal the same way (`human/checkpoint.rs:211-250`). **So nothing new has to be stored**, and no format changes: the policy line already exists.
* An order log alone also replays (`player.rs:2145-2246`), without players. That is why the state must be in the world and change only through orders and the round:
  a loop hidden in the player would lose it. The seat is not known there, hence "created by the first `Order::UnitAi`".
* The checksum (`lib.rs:694`) gets one domain, mixed only when the block exists, as an ended game and a tribe's style are (`lib.rs:703-709`, `lib.rs:806-810`).
  It must also cover, for units of these civs, `goto`, `work`, `carrier`, `moved`, `paradropped`, which the checksum leaves out today (`lib.rs:162-186`)
  and which now steer play.
* **Goldens:** `generated-campaign-v1.ctc` (policy `ai-v1`) and the `builtin-1` tests must stay byte-identical in E1; that is an E1 test. A new small golden is added for the new policy.
* **Policy ids are frozen at release.** While unreleased, a save of an older build is refused by the replay itself. After a release, a behaviour change takes a new id.

### Randomness

The unit AI draws from `0x554aa0` (14 call sites, static). `engine::rng::OrigRng` is that generator. It gets its own instance in the block,
seeded from the game seed, so the AI's choices never move the battle stream; battles keep `combat_rng`. In the original the generator is shared, so draw-for-draw equality of whole campaigns is not claimed.

Six kernels take their draws as a list of finished answers (`hold.rs:32`, `penalty.rs:24`, `score.rs:43`, `seize.rs:36`, `strike.rs:75`, `pickers.rs:571`) and two take
one (`unit_ai.rs:67`, `ai_ferry.rs:251`). The range of a draw is known only inside the kernel. E1 changes these inputs to a closure
`(low, high) -> value`; the vector tests pass the recorded answers through it, so their coverage is unchanged.

## Inputs the kernels take and the engine does not have

The kernels' input structs hold 665 fields in 78 structs (counted from the source: every `*Inputs`, `*Env`, `*Tables`, `*Frame`, `*Type` struct of `unit_ai`, `ai_rest`, `ai_missile`,
`ai_diplomat`, `ai_caravan`, `ferry_search`, `ai_ferry/**`, `pillage`, `airdrop`). Most are frame locals passed on, unit-type and terrain rows, or world values under another name. What remains:

| Input | Status today | Choice | Slice and evidence |
| --- | --- | --- | --- |
| **Policy per landmass `0x5f7270`** | absent; written only by the strategy pass and the initializer (static) | model; 5 until E3 | E3 |
| Wants, fears, `0x5f7070` | absent; same producer | model; 0 until E3. Land fighters and settlers never read them (static: they are read at `0x5104d8` and `0x5104fb`, for diplomats, and in the ship section) | E3 |
| Marks `0x5f7170` | the hut-facing bits only (`statistics.rs:8-11`) | complete in E3; the unit AI also sets it | E3 |
| AI and plan notes | writers and lookup ported (`notes.rs`, `ai_ferry.rs:582`) | model; empty until written. 11 other call sites write them outside the unit AI and strategy pass (static) | E1 own writes, E6 the rest |
| **Combat odds `0x541425(unit, dir, 0)`** | the real battle is ported in `combat.rs:653`; its odds mode is described (`combat.rs:13-14`), not a function | model: split `attack`, skip the movement scaling, return `min(8A/(D+1), 0x400)` | E1; new native vectors |
| **Defender `0x53fa30`** | ported, private (`combat.rs:585`) | reuse. It answers none for a stack of land units at sea; the kernel already handles it (`strike.rs`) | E1 |
| Note lookup `0x479509`, attitude `0x4546ae`, reputation `0x5f68c6` | present | reuse | E1 |
| Pair counters `0x5f68f0` | reported as steps by `treaty_break`, not kept | model; 0 at first | E1 state, E6 writers |
| Movement allowance, moves left | present, in thirds | convert: spent = allowance - left. Exact only when the road multiplier `0x5f5eb8` is 3; refuse the policy for other Rules at first | E1 |
| Rank bytes, difficulty, human mask, turn | present | reuse | E1 |
| Network game `0x607652`, `0x65bbf8`, `0x65bbe5` | no such mode | constant 0 | E1 |
| Option words `0x607640`, `0x607638`, `0x5f5e50` | flags modelled | reuse; scenario bit `0x8000` branches stay reported until E11 | E1 |
| Landing table `0x66f8c6` | "ocean only" (`site.rs:247-250`) | keep | none |
| Map links `0x5f5380` | one map | drop: the kernels run with an empty table (`settler.rs`, `settler_maps`) | #123 |
| Capture of a lone stack `0x4a7eb3` | **unported** (722 instructions) | drop at first: the kernel reports the call, the driver ignores it. Two call sites (`0x51a00b`, `0x51a622`) | later, own probe |
| Site test `0x56af1f` (125), water body `0x4359f9` (105) | **unported** | needed for ships and role 2 only | E9 |
| Senate and space race `0x5537c9` | unported | answer 0 | #97 |

**Hazards found in the engine**

1. **The tile's unit bit is not kept.** Ordinary moves do not update `improvements & 1`, but the kernels read it: `unit_owner_at` (`step_finder.rs:161`, used by
   `unit_ai.rs:137` and `stack_walk.rs:136`), `pathfinder.rs:314`, `go_home.rs:116` and `SiteMap::from_world` (`site.rs:231-245`). Run: after 300 rounds 764 of 777 occupied tiles lacked the
   bit; in eight sampled worlds the prologue came out different for 17 of the 18 units beside a rival. City bits and tile owners were right. Setting the bit in the world
   would move every fingerprint, so **E1 derives it**: these readers must ask the live units. Track R found the same in the Go To search. For `pathfinder.rs`, coordinate: a change there alters people's Go To.
2. **A missing local panics** (`compose.rs:55-61`). Right for a probe, not for a game. In the driver it must end the visit, spend the unit and be counted; the campaign tests require a count of 0.
3. **`ComposeInputs` is eager.** It takes defenders, odds and notes as prepared lists (`compose.rs:137-141`). The driver needs a callee trait answered from the world, as `HumanCallees` does in `human_loop.rs`.

## What is ported, and what never ran in sequence

Instruction counts are a linear disassembly by this track (static). Older documents give about 7% more for the same routines.

| Part of `0x50ee31` | Kernel | Instructions | Replayed |
| --- | --- | --- | --- |
| `0x50ee31..0x50fd77` prologue A to F | `unit_ai.rs:152, 343, 477, 549, 633, 714` | 828 | block by block |
| `0x50fd77..0x50fe86` dispatch by domain | **none**: calls the air routine, the missile launch, or falls through | 57 | no |
| `0x50fe86..0x510ee4` roles 6 and 7 | `ai_diplomat.rs:90`, `ai_caravan.rs:108` | 1,039 | block by block |
| `0x510ee4..0x5125a8` rest, paradrop, healing | `ai_rest.rs:142, 256, 693, 933, 1203, 1416, 1602`, `airdrop.rs:166` | 1,302 | block by block |
| `0x5125a8..0x515af3` ships and ferrying | `ai_ferry.rs`, `ferry_search.rs`, `ring.rs`, `pickers.rs` | 3,252 | block by block; the ring as one |
| `0x515af3..0x517c24` pillage, Partisans, settlers | `pillage.rs:213`, `pickers.rs`, `settler.rs` | 2,022 | block by block |
| `0x517c24..0x51b2bf` settler block, generic role code, tails | `compose.rs:848` | 3,338 | **in sequence** (native) |

* 3,338 of 11,838 instructions (28%) are replayed in sequence. A land unit's path before that point is 4,209 instructions (E2). The air routine `0x50d562` is replayed whole; dispatcher and loop are replayed with scripted
  callees, never with the real unit AI inside.
* Land units leave the ship section at once (`sea_stack_pass`, domain not 2: exit `0x515af3`), so E1 and E4 need none of it. The paradrop block is on their path: E1 calls the ported drop (`airdrop.rs:294`) with the target of `ai_paradrop_target`.
* **Where each exit goes** (static; every `jmp` of the tail followed): the kernels' stops in `0x51b0c6..0x51b2b5` are single jumps. `51b2a6` goes to `0x512067`, `51b2ab` to `0x5125a8`,
  `51b274` to `0x511bc6`, `51b14d` and `51b157` to `0x517c24`, `51b1e8`, `51b1ed` and `51b1f2` to `0x512478`, `51b17a..51b1ac` to `0x51696c`. To `0x518a71`: `51b0e4`, `51b1b6`, `51b1d9`,
  `51b1e3`, `51b1f7`, `51b1fc`, `51b20b`, `51b242`, `51b247`, `51b256`, `51b25b`, `51b26f`, `51b28d`. To the apply block `0x51aca2`: `51b0df`, `51b12a`, `51b1b1`, `51b1cf`, `51b1d4`, `51b1de`, `51b215`, `51b21f`, `51b238`,
  `51b260`, `51b265`, `51b279`, `51b283`, `51b288`, `51b297`, `51b29c`. To the return `0x51b0bb` (answer `-0xe8`, 1 at entry): `51b0c6`, `51b0da`, `51b1c0`, `51b210`, `51b21a`, `51b224`, `51b233`, `51b24c`. `51b0b1` sets the answer to 0 and returns. All others go to the finish `0x51add9`.

**Not ported at all:** the strategy pass `0x505df1` apart from the city counts and the hut-facing marks (`statistics.rs`); the barbarians' AI `0x509a51` (2,015 instructions; barbarian units
have no player in the engine and stay idle); production `0x47e26b`; the lone-stack capture `0x4a7eb3`; `0x56af1f`; `0x4359f9`; the city's work request `0x4cad56`; and the human loop's settler advice and next-unit choice.

### The strategy pass by part (static)

| Part | Range | Instructions | Writes |
| --- | --- | --- | --- |
| type-13 units | `0x505df1..0x5063c6` | 362 | moves units of type 13; computer civs only |
| wonders, clearing | `..0x506700` | 208 | `0x5f68bf`; clears the tables |
| units | `..0x507210` | 627 | type counts, wants, `0x5f7070`, notes, word `+6` bits, orders `0xff` and `0x10` |
| strengths | `..0x507437` | 136 | fears, `0x5f6916`, `0x5f6918` |
| cities | `..0x507950` | 342 | counts, population, `0x5f6f70`, notes (engine has the counts) |
| landmasses | `..0x50841e` | 731 | marks `0x5f7170`, policy `0x5f7270` (values 0, 1, 4, 5) |
| stance | `..0x5085bb` | 98 | calls `0x48bb52`, `0x528781` |
| missions | `..0x509a51` | 1,299 | mission bytes, go-to orders, unit types, plan notes, note ageing |

## Computer purchases (`engine::ai_purchase`)

* **The three unknown producers are found** (static), so `docs/tracks/fragments/O.md` is out of date here. `0x5f7270` and `0x5f68bf` are written by the strategy pass (E3). `0x6287e8` and `0x6287ec` are
  written by `0x473ac9` (70 instructions) at the start of each round: per group, the fewest (from 99) and the most over the **human** civs' `0x5f68bf`. With no human civ they stay 99 and 0.
* The other inputs exist: `0x607771` and `0x607770` are `research_settings.reference_civ` and `ai_state.power_reference` (`power.rs:73-82`). No spaceship exists (#97): both flags are false.
* **Place:** at the end of `production_step` (`production.rs:169`, called at `city_phase.rs:202`), for civs in the new block only, before unit support.
* **While production stays `builtin-1`'s** the purchase speeds up what that policy chose. Where the original asks its chooser for a new item (an empty city, or one that lost a defender), the driver
  keeps the item; `builtin-1` revises it in the civ's next turn. That is an engine rule and must be labelled so until #119.
* The purchase spends gold `builtin-1` plans with (`ai.rs`, the affordability tests). E7 must show that treasuries do not run dry over the campaign seeds.

## Working on top of track R (#803)

R changes `player.rs`, `goto.rs`, `movement.rs`, `ai.rs`, `capture.rs`, `caravan.rs`, `effects.rs`, `step_finder.rs`, `transport.rs`, `air.rs` and `losses.rs`. E1 starts from its merge. What E1 relies on: `step_unit` as the one ordinary step; the zone refusal,
which spends nothing; and the failed roll, which spends the rest. The staged scenario code keeps the old step and `builtin-1`; the new policy is refused there.

Two other tracks touch the same ground (briefs on `main` after this record was begun). **Track S**, slice 3, edits `player.rs`, `capture.rs` and `effects.rs` after R:
merge it and E1 one after the other. **Track T** ports map crossings as kernels only; this plan keeps one map, and the unit AI's map-link blocks stay on their empty table.

## Tests, and what must be shown before it could be the default

Every slice: the vectors of the kernels it touches, `cargo test -p engine`, campaigns over fixed seeds with **zero** missing locals, both replays, and unchanged goldens for the old policies.

Proposed bar for the default (the switch is the owner's):

1. The land path replays natively in sequence (E2), and E3 to E6 are in.
2. **Matched decisions:** worlds exported from our campaigns are loaded into the native harness, `0x51b2bf` runs for one unit, and orders, mission, destination and notes agree with the engine. Report the share and every class of difference.
3. At least 32 seeds at three difficulties reach the end without a panic, a missing local or a visit cut off at 21 runs above an agreed share; speed is no worse than twice `builtin-1`'s.
4. A comparison with `builtin-1` over the same seeds: cities, population, advances, captures, wars, idle units. A campaign has one policy for all civs, so this compares games, not opponents in one game.
5. Observation of the original on the owner's machine for a few saved positions, and the owner's play in both clients.

## Owner choices

1. *Decided (owner, 2026-12-24): **yes**, as recommended; decision 0003 is amended.* **May this policy see the whole world, as the original does?** Decision 0003 gives players only what their civ sees, and
   [the AI scope](../original-ai-scope.md) says that boundary changes only with the owner's acceptance. The kernels read all units, treaties and cities. *Recommendation: yes*, for this
   policy alone, inside the engine, with `Observation` unchanged for people, `builtin-1` and outside agents. Without it, the original's decisions cannot be reproduced.
2. *Decided (owner, 2026-12-25): **yes**, after slice E1b: [track X](../tracks/X-original-production.md).* **Port the production choice (#119) next?** Without it no computer builds ships, aircraft, diplomats or caravans, and E8 to E10 stay idle in generated games. *Recommendation: yes, as its own track after E3*, and put E9 and E10 behind it;
   do not teach `builtin-1` to build them.
3. **When may players choose it in the clients?** *Recommendation:* command line and experiments from E1; both clients, marked experimental, after E3 to E6; default only by the bar above.

## Alternatives rejected

* **The player returns ordinary move and attack orders.** The log would look like today's, but notes, missions and half-finished go-to orders would live in the player, outside the checksum and lost to order-log replay.
* **One order for a whole civ's turn.** Fewer lines, but endings, tribe restarts and results would be seen only after every unit has moved.
* **Replace `builtin-1`'s movement in place.** Changes every recorded game.
* **Port the strategy pass first.** 3,803 instructions before anything plays; land fighters and settlers read only one of its tables, the policy byte at `0x50f25c`, besides those the engine already has (static); they do depend on its notes and missions.

## Corrections found while building

**Slice E3** (native unless marked; [`strategy-tables.md`](../evidence/strategy-tables.md)):

1. **"Wants" and "fears" are not that.** `0x5f6a70` counts the units of role 4 or less per landmass, `0x5f6c70` sums the attack of all counted units there (`statistics.rs` calls them so
   already). *Native.*
2. **The table "The strategy pass by part":** clearing ends at `0x506758`. What it lists as "strengths `..0x507437`" is the end of the units loop and no part of its own; the units part is
   `0x506758..0x5073fc` (two loops), the cities `0x5073fc..0x507957`. The units part also sets orders 3, city flags `0x40` and `0x1000`; the landmasses part also
   writes bit 2 of the civ word `0x5f68a0` (at war with somebody).
3. **The state list misses** `0x5f6a20` (cities building each type), `0x5f690e` (military units), `0x5f6912` (ships), `0x5f5a98` (units), the civ word's bit 2, and the two city
   flags.
4. **Marks:** the pass sets no bit that `statistics.rs` lacks (1, 2, 4, 8, `0x10`). "The hut-facing bits only, complete in E3" is wrong; only the unit AI's own `0x80` is
   missing.
5. **No random draw** in this range; the kernel takes no closure.
6. **`0x473ac9` has three call sites**, not one: `0x4743c2` (the round), `0x475d82` and `0x5637b9` (*static*, not followed).
7. The 2,044 instructions are right for the range.
8. **The original runs the pass for every civ, people included** (static), and the policy reads the other civs' tables. Run only for this policy's civs, it takes a
   landmass for empty of everybody else.

**Slice E5** (native unless marked; [`strategy-missions.md`](../evidence/strategy-missions.md)):

1. **The barbarians do not leave the pass at `0x50840f`.** They jump to `0x50996c` and get the city flags and the ageing of the notes. *Native.* `strategy-tables.md` and the E3 fragment say "civ 0
   leaves the pass there", which is wrong too.
2. **"Type-13 units": "moves units of type 13".** Type 13 only opens the part, by its advance and the count of the *last* pass; what moves is any unit whose type can paradrop. *Native.*
3. **"Stance" is not one.** It is the end of a civ (`0x48bb52`), the choice of a government (`0x528781`) and the weights of the notes. It ends at `0x508595`, where the loop over the units
   begins; `0x5085bb` is inside the loop. *Native.*
4. **What the missions part writes** is more than the table says: it also disbands units (with the counts `0x5f690e`, `0x5f6980`, `0x5f5a98` and a city's shields), clears the veteran
   bit, sets word `+6` bit `0x80`, and in the close part clears city flags `0x200` and `0x400`. *Native.*
5. **The state list misses** the liked governments `0x5f7372` (7 words a civ) and bits 1 and 2 of word `+6`.
6. **Randomness.** The one draw of the pass is the CRT `rand()` (`0x5b11d0`), not `0x554aa0`, in a branch for one scenario. *Native.*
7. **The pass changes the government**, so "only units change hands" needs a word on it: the driver must ignore the call. The pass also spends movement and gives shields.
8. The 1,759 instructions are right for the ranges.
9. `builtin-1`'s empty cities and old units: nothing in the pass replaces a disbanded unit; the original's production chooser does that (#119).

**Slice E1, merged** ([the numbers against `builtin-1`](../tracks/fragments/E1.md)):

1. **The odds are not only `min(8A/(D+1), 0x400)`.** With option bit `0x10` A and D are first multiplied by hit points left plus eight times firepower, and halved together until A is below 4000; an empty tile answers 999
   (native probe).
2. **The odds mode has an effect:** a Submarine-flagged attacker writes a plan note for the defender's civ. `attack_odds` reports it and the driver writes it; no kind covered here has the flag.
3. **`0x4a399a` never fortifies** a computer's unit (above).
4. **Two more rules for computer units** than the three refusals of track R: no attack with less than 2/3 of a move, and a won attack leaves by the refusal exit.
5. **Byte `+0x10` is 0 again at every turn's start** (`0x47023e`, *static*), so "at least 10" means ten refusals in one turn.
6. **`ai_paradrop_target` is not the whole paratrooper block.** The rest is now in the driver.
7. **Byte `+0x0b` is not stored** in the block, as the record planned: it is derived.
8. **Names:** the kernels' `present`, `b658` and `civ_byte` are the mask of the humans, the difficulty and the governments.
9. **The original copies a stale local.** `-0xa8` is read before it is written (`0x51abc0`); the copy is not used in that case. The driver supplies 0 and says why.
10. **`ai_rest::SiteInputs::hut` stays one answer for the whole ring**, where the original asks each tile (`0x57093f`). The driver corrects the direction, tested with rings in which only some tiles have a village.
11. Files the plan did not name: `ai_ferry/compose.rs`, `newgame.rs`, `movement.rs` (one line each for the new field), `examples/ai_policy_audit.rs`, `tests/generated_campaign.rs` (one arm each).

**Slice E1b, merged** ([three-way numbers](../tracks/fragments/E1b.md)):

1. **Slice E5's "restart" case does not arise in generated games:** 0 ends of a civ were asked for in 18,669 passes; `check_endings` is always first.
2. **The original does not run the pass for dead civs** (*static*: `0x4745bf` tests the alive mask before `0x4725c8`), and nothing clears a dead civ's tables per landmass. Ours stay too until a new tribe's first turn.
3. **`WorldState::capture_city`'s refresh (`capture.rs`) also counts every civ anew**, not only the round's close. City counts, population and cities per landmass are then current instead of each civ's own last
   ones. `capture.rs` is not this track's; the marks are not touched there.
4. **Notes are kept for a person's civ too**, with their ageing: the tables part counts founding notes among them. Nobody else reads them.
5. **The hop of a paratrooper and a disbanding write the tile's unit bit.** `asking_live_units` now keeps a bit that the pass changed and puts back all others.
6. E1's "known weakness: garrisons are never Fortified" is gone; "a village between two rivals" stays.

**Track X, slice 1, merged** ([map](../evidence/original-production.md)): the production choice also needs `0x5f7370` (the civ's best production, `0x4cb738`), the totals of the last computed city, and the city flags `0x800`,
`0x80000` and `0x200000` for founded cities. Most of its callers are in the city phase, not in the strategy pass.

## Documents that disagree with the code

* `docs/remote-handoff.md`, "Wiring prerequisites" and "Where the unit-AI chain stands", predate steps 75 to 117: the notes, air routine, tails and dispatcher are ported. It also asks for state "saved in the
  checkpoint" (checkpoints replay) and lists marks, counts, ranks and reputation as missing (they are in `ai_state`).
* The same file calls the `jmp 0x512067` behind exit `0x51b2a6` unreachable. The exit `0x51b2a6` **is** a jump to `0x512067` (static).
* `dispatch.rs` calls `0x4a399a` a test; it executes orders. The kernel is right, its prose misleads.
* The wave report and track O say three purchase inputs are undecoded; see above.
