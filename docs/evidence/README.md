# Tier-0 Evidence — first format probe results (2026-11-01)

## Original save event trailer (#197)

The pinned Original save reaches the native event reader at city-table end
plus 1,853 bytes. A prefix trace from `0x461748` measures each file read in the
prepared single-player branch. It consumes 1,513 bytes in the earlier reads
and 340 at `0x461bef`. Cutting one byte from the 340-byte read reaches
failure branch `0x463052`. The trace supplies the save's header and substitutes
bounded file I/O and five initialization, calendar, or presentation helpers.
The marker matches the
executable's `EVNT` constant. The reader at `0x461d7b` reads that marker,
the four-byte count, two 276-byte records, and 15 NUL-terminated strings for
this save. Those reads account for the final 1,276 bytes through EOF.
The measured trigger, action, and modifier words match the two halves of
the previously decoded victory rule. The first record specifies anybody
and Future Technology 5. The second has random denominator 3. Both contain
action mask `0x5001` and the ending-screen bit. The report binds this check to
the previously verified `Original/Events.txt` identity. Native stores map
the 15 string reads to eight slots on the first record and seven on the
second. All payloads match the pinned event file byte for byte after
removing trailing ASCII spaces and tabs from its TEXT lines. This covers
the receiver on the first record and the six TEXT lines and video argument
on each record. A same-length TEXT edit fails the comparison. The report
keeps slots, sizes, counts, and input hashes.

The probe executes the outer loader and replaces five file/comparison/
allocation/string helpers with bounded substitutes. Controlled marker
mismatch and truncation cases record the native branches under those
substitutes. The successful trace executes the empty callback at `0x4ac0f5`
and observes the round-start flag change from zero to one. A separate trace
of `0x4744ed` shows that the flag still skips event dispatch for a resumed
civ with no restart. The restart and fresh-round cases reach dispatch.

The prefix and event fields have measured extents. Their semantic meanings,
event persistence, and pending choices
still require evidence for admission. The [numeric report](import-event-tail.json)
retains offsets, sizes, stop addresses, and SHA-256 input identities.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_event_tail_check.py --out /tmp/event-tail.json
cmp docs/evidence/import-event-tail.json /tmp/event-tail.json
```

The [event state report](import-event-state.json) follows the writer at
`0x4605df` and the same reader over two synthetic records. The writer's two
file-output helpers are replaced with bounded in-memory capture. With the
round flag set, it writes the marker, count, and the two 276-byte records.
With the flag clear, it skips the event section. All 16 combinations of
the two active marks in the modifier words and the two spent marks in the
action words survive the write/read boundary. The pinned victory records
have neither active nor spent marks set.

A separate fragment at `0x463fa7` runs the game-start event selector on the
records produced by the traced reader. With the round flag set, the native
selector at `0x4d3285` returns without dispatching the pinned victory records
or changing any record bytes. The same holds for all 16 synthetic mark
combinations. With the round flag clear, startup skips the selector. A control
with one trigger changed to SCENARIOLOADED reaches the dispatcher boundary.
The probe stops before its first action. At the separate round-start guard
`0x4744ed`, a normal resume skips the reset and preserves both record
buffers. A fresh round executes `0x575d9a` and stops at `0x474520`, before
delay or trigger evaluation. Across all 16 non-Continuous combinations,
the only changes are cleared active marks. Spent bits persist. The loader
code between these fragments and engine restoration remain open.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_event_state_check.py --out /tmp/event-state.json
cmp docs/evidence/import-event-state.json /tmp/event-state.json
```

The [history block report](import-history.json) accounts for the 340 bytes
read immediately before the event marker. The native append fragment at
`0x48be1f` increments the signed count, stores the current turn, fills two
byte arrays, and stores a label. It appends at counts 0 and 11 and leaves a
full 12-entry buffer intact. The probe supplies an authored label through
two substituted name helpers. The native reset at `0x487e4a` clears the
count, turn array, first byte array, and first byte of each label. The pinned
save has zero entries. Remaining payload meanings and unused bytes stay open.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_history_check.py --out /tmp/history.json
cmp docs/evidence/import-history.json /tmp/history.json
```

## Saved-round and research-entry boundaries (#197, 2026-11-21)

[`import-phase.json`](import-phase.json) and
[`import-phase-vectors.txt`](import-phase-vectors.txt) retain 98 loader-suffix,
280 civ-loop guard and 2,016 science-entry cases plus one pinned human-entry
prefix. Reproduce with `CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3
tools/import_phase_check.py --out /tmp/phase.json --vectors /tmp/phase.txt`.
No callee is replaced; stopped callees never execute. Code-range and binary
SHA-256 identities, stop addresses and the copied source identity are retained.

The loader suffix selects the player and clears round-start state while keeping
civ/unit/city blocks intact. The unforced resumed civ skips turn-start. For the
pinned player 4 context, native human preparation returns with advice disabled;
the trace reaches unit setup `0x472ada`, first clearing the saved active-unit
slot (file @674 / RAM `0x60764e`) from 0 to -1. No research selector executes in
this prefix, and civ/unit/city records remain identical. The stop precedes unit
setup itself and does not establish the full UI/input path.

Research entry `0x4a1ebf` runs through its original empty helper `0x40106b`
and stops at return, project cost, advisory or project selection. Nonpositive
science changes nothing. Positive science wraps the signed progress word; an
empty target reaches selection only if the result is nonzero, possibly via
advice. A running target reaches cost evaluation, which is not executed here.
Every other civ byte stays unchanged. The pinned 0/-1 research state returns
on science 0 and reaches selection on science 1. This executes the previously
static accumulation/choice guard (§Research selection), not the chooser/RNG.

`scenario::phase` supplies pure transcriptions and a conservative context
checker, unused by existing constructors/restore. Active/player mismatch and
unknown road-multiplier contexts reject rather than receive fresh-turn fallback;
those stricter preparation checks are not original-game legality claims. No
profile, full pending-state coverage or live modal timing is admitted.
[Scope and remaining work](../import-phase-boundaries.md).

## First Original dependency capture (#197, 2026-11-20)

[`import-dependencies.json`](import-dependencies.json) binds the installed
reference Original set: twelve rules/events/text/BMP dependencies plus the
selected private save, with SHA-256 rows and the explicit no-AVI/ending-screens
presentation policy. Reproduce with `CIVTOT_HOME=... python3
tools/import_dependencies_check.py --out /tmp/dependencies.json`.
With `CIVTOT_HOME` set to the reference install, `make evidence-check`
compares this report, `import-snapshot.json` and `import-saved-view.json` with
fresh outputs. `make evidence-regen` refreshes them. The two saved-state
reports record hashes of checkpoint bytes that include the engine version.

The Rust adapter captures each file once and parses/decodes those owned buffers;
Python independently verifies every reported content hash. Captured sheets and
the resulting 153-sprite shared atlas equal the existing Original adapter.
Authored fixtures cover missing/changed inputs (including same-length edits),
case ambiguity, root-fallback refusal, Lua, escaped paths, immutable captures
and failed revalidation. Raw original bytes/text never enter public evidence.

This is the known first dependency set, not native custom-resource lookup or
universal official-install/translation acceptance. Existing constructors/routes
and checkpoint formats are unchanged. It activates no session; record/phase/
pending-state, knowledge continuation, admitted initializer and #198's private
snapshot/atomic entry gates remain. [Scope](../import-stock-dependencies.md).

## Classic snapshot preparation and normalization (#197, 2026-11-20)

[`import-snapshot.json`](import-snapshot.json) measures the pinned Original
save through the read-only `scenario::snapshot::CheckedSnapshot` policy and
the existing schema-2 human constructor. Reproduce with
`CIVTOT_HOME=... python3 tools/import_snapshot_check.py --out /tmp/snapshot.json`.
This executes Rust checks, not original-game code or UI. Proven framing,
coordinates, identities and link accessors retain their separate native evidence.

All 37 live units (38 slots) and ten live cities pass the conservative record
check. Per-record comparisons retain unit state/stack order, city stores and
output caches, finances/research/government, map exploration and seven memory
arrays. Complete booted-state comparison, after erasing only movement, is
identical; both seeded RNGs have zero draws. Movement rows include already
spent/overdrawn contexts. Authored regressions additionally retain signed food
debt and unusual caches/treasury through construction and checkpoint restore.

The checker rejects malformed live references/occupancy/stack graphs and
preserves deleted-slot and inactive-route payloads. It is not yet called by
session factories/restore. Its result grants no admission: 3,129 bytes after
the city table remain outside this check, and pending-state/phase, resource
closure, admitted knowledge continuation/initializer and both-client entry
remain independent gates. [Scope](../import-snapshot-validation.md).

AI/client adoption source study: [C-evo and scenario record](cevo-source-assessment-v1.json)
pins the downloaded source, media-license exception and an installed Roman Civil
Wars fixture. [Assessment](../ai-client-reuse-assessment.md) follows the owner's
ToT-scenario compatibility direction; source inspection is not an AI benchmark
or native scenario acceptance.

Unreleased client artwork study: [Isotrident fallback](isotrident-fallback-v1.json)
records Freeciv 3.2.7 source/pack identities and install-free browser/Linux/Windows
routes with seven identical checkpoints. This is artwork integration evidence,
not original ToT rule parity; [assessment and limits](../ui/freeciv-assessment.md).

Artifacts produced by `tools/totctl.py` (Python reference probe) against the local
install `/mnt/d/games/CIVTOT`. These validate the feasibility claims in
[../feasibility.md](../feasibility.md) with measured data.

#### Record framing FIXED: units and cities in the game's own framing (2026-11-03)

**Supersedes every older unit/city offset in this file** (T0-6, T1-4, T1-8,
the T1-6 "unit-record corrections"). Both walkers (`tot-kit` `sav.rs`,
`tools/totctl.py`) framed records wrongly: unit records 6 bytes late, city
records 34 bytes late. The region arithmetic `blob end → first name =
40·N + 34` was always right; the 34 bytes are the **head of city record
0**, not a unit preamble. So the units are exactly `40·N` from the blob
end, and each city record starts 34 bytes before its name.

Proof (re-derived by `crates/tot-kit/tests/framing_install.rs` and reported
per file as `cities.homes_measured` in the walk JSONs):

- **Home city.** Every homed unit standing on a city tile is homed in that
  city: ROMFALL **349/349** in true framing, **0/342** in the old one.
  Standard-game lab turn 44: 10/12 vs 0/10.
- **Owner.** City u8@10 equals the owner of every unit in it (ROMFALL
  116/116). The old "owner u16@50" (true @84) is not the owner: Roma
  reads 3 there.
- **Geography.** In the old framing each name carried the *next* city's
  coordinates, which put Brundisium west of Roma. True framing gives Roma
  (47,79), Brundisium (54,84) east-south-east, Syracusae (47,93) south.
- **Size = u8@11.** It reads the City Status values for all 8 WRE cities
  (15,5,11,6,12,4,11,10) **and** reads cleanly in standard games and for
  AI civs, where the old "u16 at base−13" read 0.
- **The Madrid "mirage" was real.** True framing puts Madrid at **(53,9)**,
  the position the screen showed; (43,37) is Pasargadae. The T1-4 note that
  "settled" (43,37) was the mistake (its RAM patch proved nothing either
  way).

True layouts (the classic Civ2 records shifted by two bytes):

| Unit (40 B) | | City (92 B) | |
|---|---|---|---|
| x u16@0, y u16@2, z @4 | | x u16@0, y u16@2, map i16@4 | |
| attr u16@6 (0x2000 veteran) | | owner u8@10, size u8@11, original owner u8@12 | |
| type u8@8, owner u8@9 | | food box u16@28, shield box u16@30, u16@32 open | |
| moves spent @10, visibility @11 | | name 16 B @34 | |
| damage @12, last dir @13 | | net science u16@76, net taxes u16@78 | |
| orders @17, home city @18 | | gross trade u16@80, food u8@82, shields u8@83 | |
| stack prev/next i16@26/@28, id u32@30 | | u8@84 open (old "owner"), city id u32@86 | |

Identity widths above correct the superseded u16 claims: native dword writes
and cases above 65,535 are recorded in §Live hut-entry parity and unit allocation
and [unit-allocation.json](unit-allocation.json) (review follow-up #109).

Old-to-new translation: unit `old − 6` with index `old + 1`, and old
record 0's bytes 0..5 were the previous unit's tail. City fields at old
`@0..57` → `+34`, same record. Old `@58..91` (x/y, the boxes, "tail90") →
`−58` **in the next city's record**, so every old per-city box value
belonged to the following city.

Consequences: the engine's unit index now equals the game's (the battle-2
defender is `units[510]`, game unit 510). The old walker invented a fake
last unit out of city 0's head (a "leader" at (47,79)) and dropped real unit
0. The engine's city owners and positions were wrong for every city.
**Open:** the T1-4 growth/box samples (Madrid, Carthage, Little Bighorn
turn citations) were read in the old framing, i.e. off by one city. The
growth rules still fit true-framing data (Carthage turn 13→14: size 1→2,
box 18→2 within one record), but the per-sample citations need
re-reading. The 0x33 (ToTPP) records were not re-checked: their unit
layout differs (id@0, x@10) and the home test is inconclusive there (2/3).
**Corrected (#331):** that "different layout" was a misframing; 0x33 units
and cities use this same classic layout (§ToTPP 0x33 framing (#331)).

#### Headless turn loop (v0.2.0, 2026-11-03)

`engine::turn` (`WorldState::run_turn`) runs one turn in three steps:
1. Cities grow or starve on the replayed T1-4 model. Gross food is the
   save's value, held constant.
2. TURN, TURNINTERVAL and RANDOMTURN events fire and apply. RANDOMTURN
   rolls `next_below(n) == 0` on the kernel generator.
3. The turn advances and movement resets.

**Step order and the RANDOMTURN generator are engine choices, not
decoded**; TURNINTERVAL is modelled as `turn % interval == 0`.
*(Superseded: the turn-start order, TURN, TURNINTERVAL and RANDOMTURN were
decoded later; see §TURN, TURNINTERVAL and RANDOMTURN evaluators (#328).)* The loop is
deterministic. Checks:
- `turn::tests` (asset-free, CI): 50 turns, same seed ⇒ same
  fingerprints.
- `fallrome-50turn.txt` (golden.sh run50): FallRome with its own Rules and
  Events.
- `standard_game_install.rs`: a standard game, `Original/Ph_Auto.SAV`,
  50 turns.

Fixed on the way: `totctl run` read FallRome's non-UTF-8 Rules.txt with
`read_to_string`, so the old 50-turn golden had silently run with **no
rules**.

#### T1-4 growth replayed on the whole std1 series (2026-11-03)

With true record framing (§Record framing FIXED), **settlers are visible**:
they are units of type 0/1 homed in the city (u8@18). The old note "settlers
are invisible in the save" was a framing artifact.
`tools/growth_series.py` writes the lab's 26 saves as
`docs/evidence/t1-4-growth-series.tsv` (turn, city, size u8@11, box u16@28,
gross food u8@82, settlers). The engine test
`cities::tests::std1_series_replays` steps the model across every save
pair:

- **126 transitions checked (10 of them growth events), 125 exact, including 9 of the growths**.
  Pairs where the settler count changes mid-span, or where growth
  re-assigns tiles before the last step, are skipped. One mismatch: Ur,
  turn 40→41, box 1 observed vs 2 predicted, while its F moved 4→5
  across the growth.
- Food eaten = 2 × size + 1 per settler, the standard `@COSMIC` rows
  "food each citizen eats" = 2 and "Settlers eat (govt <= Monarchy)" = 1.
- Growth when the box **exceeds** `(rows − 1)(size + 1)` (18/27/36).
- **On growth the box restarts at that turn's surplus, not the overflow.**
  This corrects the old "carry" rule, which was fitted on mis-paired
  cities. Utica, turn 41: 28 + 1 = 29 at size 1 → size 2, box 1 (carry
  would give 11). Persepolis, turns 22→27 (box 22 after a settler
  shrink): grows, then +1 × 4 = 5 (carry would give 9).
- Building a settler shrinks the city by one and keeps the box (Persepolis
  turn 20, Utica turn 40).

#### T1-7 treasury + effects applied to the world (2026-11-03)

- **Treasury = i32@10 of each civ-properties block.** There are 8 blocks
  of 3348 B at save @2944, indexed by owner (0 = barbarians), and they end
  exactly at the transporter section @29728. ROMFALL:
  `[4050, 10000, 200, 100, 100, 200, 10000, 208]`.
  **Oracle patch-and-prove:** the live game keeps the same table at VA
  `0x5F68A0`, located by scanning for ROMFALL's untouched civ 0/6 block
  bytes. The WRE value read 9919 and the status panel showed
  "9919 Gold". Writing 12345 there and pressing W made the panel show
  "12345 Gold"; the value was then restored.
- **Three more interpreter bugs found against Macro.txt and FallRome's
  Events.txt:**
  - GIVETECHNOLOGY was read through a `tech=` key that never occurs (the
    file writes `technology=<index>` + `receiver=`), so it never fired.
  - CHANGEMONEY dropped its `receiver=`.
  - CITYTAKEN's `city=` was not matched at all, so taking any city fired
    all 9 CITYTAKEN events.
  - Action civ parameters now resolve `TRIGGERATTACKER` /
    `TRIGGERDEFENDER` (Macro.txt) against the trigger context; FallRome
    uses both.
- **`engine::effects`** applies the effects: `WorldState::apply_effects`,
  `fire_event` (fire + apply), and `move_unit_with_events` (a kill fires
  UNITKILLED). CHANGEMONEY stays within 0 and 30,000 (§ChangeMoney). CREATEUNIT places
  `count` units at the first valid location. **"Valid" is the engine's
  rule, not oracle-checked**: on the map, terrain fits the domain, no
  other civ's units. GIVETECHNOLOGY grants the advance (#327, see
  §GIVETECHNOLOGY executor below). `crates/engine/tests/events_install.rs` fires the
  real Events.txt against the booted ROMFALL: Merchant kill → WRE
  10000 → 10050; Theodoric I's death → a veteran Theodoric II for the
  Visigoths at (24,60), once.

#### T1-7 events: matching and CREATEUNIT corrected against Macro.txt (2026-11-03)

The game ships its own macro-language reference, `$CIVTOT_HOME/Macro.txt`.
Three interpreter behaviours were wrong against it, and the two env-gated
event tests asserted content that is not in the install's FallRome
Events.txt (`owner=TRIGGERDEFENDER`, 7 locations). The real file, identical
under `FallRome/` and `Scenario/FallRome/`, has `owner=Visigoths` and 6.

- **Names match exactly** (case-insensitive), not by prefix. Macro.txt:
  "unit types, civilization names, and so on must match the corresponding
  names in the rules.txt file exactly". Prefix matching made a Theodoric I
  kill also fire FallRome's "Theodoric II dies" event.
- **`locations … endlocations` belongs to the preceding CREATEUNIT**. The
  parser used to emit it as a separate action, so the interpreter created
  nothing. Points may carry an optional `,z` (map); it is parsed and
  dropped.
- **CREATEUNIT creates `Count` units (default 1) at the first valid
  location**, with later ones as fallbacks. The interpreter used to emit
  one unit per location. `Randomize` and `InCapital` are not modelled.
- UNITKILLED: "Attacker is the civilization that killed the unit, defender
  is the one who owned the unit", and it fires whichever side initiated
  unless `Defender Only` is given (used by `combat::Battle::unitkilled_ctx`).

#### Advance references resolve by fixed slot identifiers (2026-11-18, #329)

This is a static decode of `civ2.bak` (method as above).

- **Fixed table.** Each of the 100 advance records (20 bytes, VA
  `0x5d0a18`, file offset `0x1cf018`) starts with a slot identifier
  ("AFl", "Alp", "Amp", … "X7").
  - Apart from one whole-table copy (`0x46af03`), no code writes those bytes.
    In particular, the Rules loader doesn't, so a renamed advance keeps its
    slot identifier, whatever its row comment says.
  - `tot_kit::ADVANCE_IDS` holds the 100 identifiers.
    `crates/tot-kit/tests/advance_ids_install.rs` re-derives them from the
    install.
- **Resolver `0x490440`:**
  - "no" gives -2 and "nil" gives -1.
  - Otherwise the first slot whose identifier equals the text under
    `0x5b4050`, the CRT `strcmp` (exact, **case-sensitive**).
  - An unknown name gives -3. The @CIVILIZE loader (`0x4130c6`) keeps -3
    and calls a report routine (`0x546fe8`); it doesn't stop.
- **Row counts.** The loader always reads 100 @CIVILIZE rows (`0x412f9c`)
  and exactly 80 @UNITS rows (`0x413559`).
- **The engine used row comments.** Roman Civil Wars writes `; Mat;50` and
  AE 1200 BC and Constantine write `; AFl Advanced Flight`, so references
  failed to resolve. The built-in AI rejected those Rules, and the research
  tree marked advances defective.
- **The engine now uses the slot table:**
  - `Rules::advance_slot` and `TechTree` use `ADVANCE_IDS` for a complete
    100-row section.
  - Shorter sections are not game files (engine fixtures). They keep
    case-insensitive comment matching.
  - The scoring adapter reads only the first 80 unit rows, so Roman Civil
    Wars' 81st row "not used z" is ignored as in the original.
- **Check.** All references in five installed Rules resolve (FallRome,
  Hannibal, Roman Civil Wars, AE 1200 BC, Constantine), and `BuiltInAi::new`
  accepts every one (`crates/engine/tests/scenario_rules_install.rs`).
  Before this change, Roman Civil Wars, AE 1200 BC and Constantine fell back
  to AI v1.
#### GIVETECHNOLOGY executor (2026-11-18, #327)

Static decode of `civ2.bak` (the unpatched executable; disassembly per
`docs/environment.md`). Re-derive with `objdump -d -M intel` around the
addresses below.

- **Parse** (`0x4d89c7`, keyword string `0x5d9c00`): `receiver=` is resolved
  by civilization name (`0x4d1240`) into byte `+0x107` of the action record,
  and `technology=` is parsed with `atoi` (`0x52c190`) into the signed byte
  `+0x106`. When both are present, flag `0x800` is set in the record's action
  mask (`+0x4`).
- **Execute** (handler `0x4d201e`, called at `0x4d3d34` by the action
  dispatcher `0x4d3ae8`, which first checks JUSTONCE; corrected in #328): a receiver of -3 is replaced by the
  trigger context's `+0x1c`, and -4 by `+0x20` (trigger-party wildcards; a
  second -4 test is dead code, and -2 is not substituted). Which of those
  fields holds the attacker and which the defender is not decoded here; the
  engine resolves `TRIGGERATTACKER`/`TRIGGERDEFENDER` by name (Macro.txt). A
  receiver outside 1..=7, or one not set in the alive mask `0x60765a`, does
  nothing. Otherwise the action calls
  **`0x49dedf(civ, tech, 0, 0, 0)`**, the same advance grant that research
  completion uses (`0x4a159e`) and that the engine models as
  `grant_advance_with_rules` (bit/count/target bookkeeping, Leonardo, the
  Library follow-on).
- Index base: Rules @CIVILIZE row order from 0, as in Macro.txt ("index
  numbers begin at zero (AFl)"). Future Technology is row 89 in `Original`
  (Macro.txt's "(90)" is a count), and the grant routine handles it.
- **Not decoded:** what the zero arguments 3–5 turn off (the source civ and
  the UI/silent path), the `tech_group_flag` 2 ("can't own") interaction, and
  first-discovery or diplomacy side effects. The engine keeps those out of
  scope, as on its other grant paths.
- Check: `crates/engine/tests/events_install.rs` takes Tyras from the Huns
  in FallRome. `receiver=TRIGGERATTACKER` gives the Byzantines advance 99,
  `Applied::Advance`.

#### Event flags, @AND and Continuous (2026-11-18, #328)

Static decode of `civ2.bak`, the same method as above. Each event is a
0x11c-byte record (allocator `0x4d170c`): `+0x0` trigger mask, `+0x4` action
mask, `+0x8` modifier/state bits. Spot-checked addresses are marked ✓.

- **Storage.** `@INITFLAG` (`0x4d42b2`) creates a list record whose
  `+0x88 + civ*4` are the flag words of civs 0..=7. `+0xb4` is **one**
  continuous mask shared by all civs. Without `@INITFLAG`, FLAG does nothing
  (`0x5759af`) and CHECKFLAG never fires (`0x574cd7` ✓).
- **FLAG** (action bit `0x200000`, parse `0x4daab7`; run by `0x5757b7`,
  dispatched at `0x4d3e04` ✓):
  - `who=`: no `who=` or Everybody means civs 7 down to 1, not the barbarians (`0x575904`, native, §Words of an event file). TriggerAttacker/TriggerDefender use the trigger's
    civs. Anybody, Somebody and unknown names do nothing (`0x575899`).
  - Bits are `flag=N` (1<<N) or `mask=` (`0b…`/`0x…`).
  - Setting ORs the bits into each civ's word. With `Continuous` it also ORs
    them into the continuous mask; without it, it clears them from that mask
    (`0x57591e` ✓).
  - Clearing removes the bits from the civ words and from the continuous
    mask (`0x575959` ✓).
- **Turn start.** At each game turn start the original runs, in order
  (three identical call sites, e.g. `0x47451b`…`0x47456f` ✓):
  1. Clear @AND activations (`0x575d9a`).
  2. Run the turn-trigger evaluators.
  3. Evaluate CHECKFLAG (`0x574c3e`).
  4. Inside that pass, clear every flag bit not in the continuous mask
     (`0x5750e5` ✓).

  A non-continuous flag therefore lives until the next turn-start check,
  which still sees it. This is the only place flags decay.
- **CHECKFLAG** (trigger mask exactly `0x2000`, `0x574ce1` ✓):
  - Bits come from `flag=N` (N < 32) or `mask=`. On/Set counts set bits,
    Off/Clear counts clear ones.
  - `Threshold`/`Count` defaults to 1. Values ≤ 1 become 1, and values are
    capped at the mask's bit count (`0x4d68cb`).
  - The test is `matches >= N`. `Count`'s equality test falls through to
    the same `>=` test on a miss (`0x574dd9`…`0x574e47`), so Count behaves
    like Threshold.
  - `who=name` tests that civ, and its actions see it as TriggerAttacker.
    `who=` naming the barbarians never fires (`0x574d52`).
  - Somebody tests civs 1..=7 one by one and runs the event once per
    matching civ, as that civ (`0x574e79`…).
  - Everybody ORs the words of civs 1..=7 and tests once.
  - Anybody and unknown names never fire.
- **@AND** (`0x4d4056`, gate `0x575cbe`):
  - Each half is its own record, and the first half gets a copy of the
    actions at @ENDIF.
  - A firing half marks itself and runs the actions only if the other half
    is already marked. Two halves true in one pass therefore run once.
  - Marks are cleared at turn start unless that half's trigger is
    `Continuous`. The first half inherits the second's Continuous bit
    (`0x575dc4` ✓).
  - JUSTONCE marks both halves done (dispatcher `0x4d3ae8` ✓).
- **Order matters for Roman Civil Wars.** 25 of its events are
  `CHECKFLAG @AND RANDOMTURN`. They work because the RANDOMTURN roll comes
  before the CHECKFLAG pass in the same turn start.
- **Engine.** `engine::events` models all of the above:
  - `EventEngine::turn_start` runs the turn-start sequence; flags live in
    the event engine and rebuild by replay.
  - The trigger-evaluator order is the engine's existing
    TURN/TURNINTERVAL/RANDOMTURN. Mapping the original's evaluators
    `0x4d2df7`…`0x4d306f` to keywords is inferred.
  - CHECKFLAG `technology=` (`+0x30`) is not modelled; such a trigger never
    fires and preflight lists it.
- **Not modelled or not decoded:**
  - Both parse loops stop once their required parameters are present, so a
    later `Threshold` (CHECKFLAG) or `who`/`Continuous` line (FLAG) is
    ignored by the original. The engine reads every line; Roman Civil Wars
    is unaffected.
  - Whether flags persist in a `.sav` (the record copy at `0x4abbba`
    suggests so).
  - What `0x575e21` and the hook `0x493cfc` do.
- **Checks:**
  - Unit tests in `crates/engine/src/events.rs` cover decay, `@INITFLAG`,
    Somebody/Everybody/Count, and @AND lapse and Continuous.
  - `crates/engine/tests/events_install.rs` fires Roman Civil Wars'
    CITYTAKEN events. The sixth lost Gaulish city sets the sixth continuous
    flag, and the next turn start gives the Gauls advance 33, once.

#### Native saved-map knowledge readers (2026-11-19, #197)

Evidence/design before implementation: [`import-knowledge.json`](import-knowledge.json)
and [`import-knowledge-vectors.txt`](import-knowledge-vectors.txt) are derived
from unpatched `civ2.bak`. `tools/import_knowledge_check.py` executes 378
controlled city/unit map-admission cases, 189 displayed-city-size cases,
140 remembered-improvement reads and 240 unit-exploration contexts
(including 96 on tiny maps).
Renderer fragments stop before drawing; no
callee replacement or live Wine session is used.

- City admission `0x4664b9..0x46656c`: the tile must be explored by the
  viewer. Own cities then pass; foreign cities also require the viewer's
  bit in city +14 and a nonzero remembered-size byte +15+viewer.
- Unit admission `0x466ab8..0x466b35`: the tile must be explored. Own
  units then pass; foreign units also require the viewer's bit in unit +11.
  These are per-record admission gates after the native stack/city lookup,
  not a proof of complete pixel composition or stack selection.
- City size `0x538304..0x538395`: normal foreign-city drawing uses the
  remembered byte +15+viewer, not current city size. Own cities use current
  size. Debug/reveal overrides are outside the selected context; native
  drawing reads signed bytes, so a bounded projection rejects sizes >127.
- Terrain/improvement reader `0x46513e..0x465182` takes the supplied human
  civ's remembered improvement byte, independently of today's byte +1;
  terrain/river byte +0 comes from the current explored tile record.
- `0x41f8a7..0x41fa2a`, the unit exploration loop: ordinary units explore
  the eight neighbors and center. With unit-type u32 +4 mask `0x1` set, outer
  offsets in the 25-entry table are also eligible: domain 1 accepts either
  terrain, domain 2 only ocean, and domains 0/3 only land. The original map
  helpers execute wrapping/bounds checks and copy the current improvement
  byte into the exploring civ's remembered array. This fragment proves
  exploration writes, not the later contact/invisibility/diplomacy lifecycle.
  Wrapping helper `0x566ae2` makes one horizontal correction, not repeated
  modulo; tiny-map vectors retain this boundary explicitly.
- Remembered-byte accessor `0x57008f` and writer `0x571819` index the seven
  arrays by civ 1..7. Refresh `0x57027a` copies the actual improvement byte
  for its supplied civ; callers select the observing civilizations.

On the pinned `Original/Ph_Auto2.SAV`, the normal stored-state gates project
59 explored tiles, unit slots 6/9/18/26, and city slot 5 at size 2. Tile
(54,12), which the current engine additionally reveals inside Madrid's
21-tile working radius, is unexplored in the save. A working radius cannot
be substituted for the saved exploration mask during initial projection.

The implementation boundary is a read-only, bounded classic single-map
projection and preflight disclosure of engine-sight differences. It must keep
remembered improvements, unit visibility and remembered city sizes separate
from current full-save data, reject unsupported record contexts, and never
activate faithful continuation merely because a projection can be derived.
Ongoing native contact/visibility updates and loader timing remain open;
existing generated/experimental runtime policy is unchanged by this slice.

`engine::saved_knowledge::SavedMapKnowledge` projects stored fields without a
turn or sight refresh. Unsupported map/owner/coordinate/display-size contexts
reject; complete stack lookup and native runtime admission remain separate.
The installed regression compares the native counts/slots/sizes and identifies
the same extra engine tile. The experimental preflight shows this discrepancy
for the file's player and retains the existing ending-screen disclosure.
[`import-knowledge-clients.json`](import-knowledge-clients.json) records completed
real Chromium and Linux SDL preflight/cancel routes and seven identical
generated-game checkpoints afterwards. Set `TOTENGINE_KNOWLEDGE_PREFLIGHT` to
`Original/Ph_Auto2.SAV` in the existing browser/SDL input runners, with scratch
saves and the original installation; browser hosts use `--no-open`, port 8831+.
No original snapshot/artwork is committed and no Windows/owner acceptance is
claimed.

Reproduce (original resources remain outside Git):

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/import_knowledge_check.py --out /tmp/import-knowledge.json \
  --vectors /tmp/import-knowledge-vectors.txt
```

#### Native unit knowledge writes (2026-11-20, #197)

[`import-visibility.json`](import-visibility.json) and
[`import-visibility-vectors.txt`](import-visibility-vectors.txt) retain 768
numeric transitions from unpatched `civ2.bak`. The probe executes
`0x41f8a7..0x4205a7`, the exploration loop and both adjacent/outer entity
observation loops, with **original callees and no replacements**. Locals select
normal single-player/non-cheat observation; every live unit is awake and lacks
invisibility flag 8, and all foreign relationships have bits 1/4/8. It stops
before presentation. A hook fails on first-contact/presentation entry, rather
than suppressing it. Native AI sighting bookkeeping may execute; it is outside
the knowledge comparison and is not implemented by the new kernel.

The vectors vary observer civ 1/4/7, all four domain bytes, both extended-sight
flags, all 24 neighboring offsets, cities at either/both endpoints, foreign
exploration of the scout's tile, zero/nonzero scout attack, flat/wrapped edge
contexts, and initial entity masks 0/1/128/255. Friendly and foreign endpoints
are covered, with complete two-unit stacks or no neighboring units (city-only
and empty-tile contexts). Out-of-bounds neighboring endpoints are absent. The native output
check asserts that only the observer's explored bits/improvement cache, city
knowledge/size, and unit visibility fields change within the compared
map/city/unit records. Other civs' improvement caches and all other record
bytes remain identical.

Findings within that context:

- Exploration refreshes actual improvement byte +1 in the observer's cache;
  its footprint matches the earlier 240 exploration vectors.
- Adjacent foreign cities update `known_to` and the observer's remembered size
  through `0x42fa90`; they also see the scout's whole stack through `0x56aebe`.
- Adjacent ordinary stacks see one another, except that a stack inside a city
  is not revealed by this path. City observation and unit visibility are
  separate writes.
- In the outer ring, extended sight admits city memory and ordinary foreign
  stacks according to domain/terrain. An extended foreign stack can see the
  scout in return, independently of the scout's own range. A foreign city can
  see an armed scout if its owner has already explored the scout's tile.
- These loops OR entity masks; they do not clear old visibility. A separate
  reset/lifecycle is still required before these masks can drive runtime fog.

`engine::saved_knowledge::unit_knowledge_after` implements **only those knowledge
writes**, returning a new decoded snapshot. It accepts coherent ordinary
surface stacks with matching sight properties, owner/occupancy agreement,
awake non-invisible units, bounded city sizes and established treaty bits
1/4/8; other contexts reject without mutating the input. The Rust suite compares
all 768 native outputs, checks writes are restricted to knowledge fields,
checks idempotence, rejects unsupported contexts, and retains remembered city
size after a scout leaves. This is an internal continuation building block,
not an exporter or playable import path. Human/world runtime, format-2/3
checkpoint semantics and profile admission are unchanged.

Outside this kernel: the complete visibility-reset lifecycle, first contact, invisibility/detectors,
order wakes, AI sighting bookkeeping, city-phase/alliance/Apollo refreshes,
loader/startup timing, and versioned runtime/checkpoint integration. No native
movement, live UI, full continuing-knowledge parity or faithful entry is claimed.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/import_visibility_check.py --out /tmp/import-visibility.json \
  --vectors /tmp/import-visibility-vectors.txt
```

#### Native stack reset, order wakes and contact boundary (2026-11-20, #197)

[`import-contact.json`](import-contact.json) and
[`import-contact-vectors.txt`](import-contact-vectors.txt) retain 1,304 numeric
cases from unpatched `civ2.bak`: 24 complete stack resets, 1,261 completed
observation updates and 19 contact-call boundaries. `tools/import_contact_check.py`
executes reset `0x56adfe` in full, or the same observation fragment
`0x41f8a7..0x4205a7` as the preceding evidence. Some cases compose the reset
and observation. All callees remain original. The native redraw-enable byte
`0x5d156c` is zero; redraw callees execute their own disabled branch.
At a call to `0x526aca` the emulator stops at entry and captures its five
arguments; it does **not** replace or execute the conversation.

The probe varies all four scout/neighbor domains, land/ocean at both
endpoints, human masks 0/16/32/48, treaty words 4/5/13, native role 0/7,
orders 0/3/4/12/28/255, city/stack contexts, native contact
argument 0/1, literal unit-type slot 9 and optional reset before observation.
This set enables extended sight at both endpoints; the earlier 768 vectors
vary it, and the later submarine/mixed-stack set directly checks disabled
extended sight and goto-ordered tails too.
Completed cases compare explored bits, all seven improvement caches, city
knowledge/sizes, unit visibility and unit orders; other map/city/unit bytes
must remain identical. Conversation-boundary cases compare the exact caller,
other civ, logical coordinates and map argument, without asserting outcomes.

- Reset walks from the stack head even when called with the tail. It clears
  visibility byte +11 for the complete stack, leaving neighboring stacks and
  orders unchanged (`0x56adfe` → `0x56add6`). The full movement caller also
  invokes this reset at `0x54fd72` before its later `0x41f704` call at
  `0x5500e2`; this is not evidence for the full movement operation or its
  intervening city/cargo/visibility side effects.
- Sentry wake (`0x41f63d`) changes order 3 to 255 for the observed stack,
  except land units on ocean. Goto wake (`0x41f5e4`) changes orders whose low
  nibble is 12, except native role 7. Adjacent/outer, alliance, human-mask and
  land/ocean conditions determine which calls occur; the numeric vectors
  cover those conditions separately from visibility.
- Active contact is not simply a test for an unknown civ. Ordinary adjacent
  land-unit encounters can call `0x526aca` with contact bit 1 already set.
  Air-unit-without-city, land/ocean and literal type-slot-9 checks can suppress
  that path. A city without a unit uses a separate missing-contact-bit gate,
  which does not have the same type/domain checks. Updater argument 0 skips
  contact calls; argument 1 enables them. No meaning is inferred for a
  conversation that the original callee subsequently declines.

`unit_observation_after` implements the bounded non-invisible normal-context
knowledge and order writes. It no longer requires every unit to be awake or
treaty bits 1/4/8 to be set, but retains the coherent single-surface, unflagged
owner, matching stack sight properties and bounded-size guards. A native
conversation attempt returns `UnitObservationError::ContactRequired` with the
native arguments and no partially changed result. `clear_unit_stack_visibility`
implements the separate reset; `unit_observation_after_reset` composes both
kernels atomically. These APIs accept a coherent snapshot and do not move units.
The earlier knowledge-only API retains its awake/treaty guards.

Rust compares every new native result, verifies the permitted write footprint
and unchanged inputs on contact/errors, and rejects broken stacks. The earlier
768 observation vectors and 947 reader/exploration vectors remain covered.
Invisible units/detectors, actual conversations, city-phase/alliance/Apollo
memory, AI sighting bookkeeping, complete movement/startup timing and
versioned runtime integration remain open. Human/world/client runtime and
format-2/3 checkpoints are unchanged; no faithful profile is admitted.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/import_contact_check.py --out /tmp/import-contact.json \
  --vectors /tmp/import-contact-vectors.txt
```

#### Native submarine flags, detectors and mixed stacks (2026-11-20, #197)

[`import-submarine.json`](import-submarine.json) and
[`import-submarine-vectors.txt`](import-submarine-vectors.txt) retain 1,452
further numeric contexts from unpatched `civ2.bak`. The original observation
loops `0x41f8a7..0x4205a7` and their callees execute unchanged; redraw uses the
original disabled branch, and conversation cases stop at `0x526aca` entry.
The same footprint checks cover knowledge/orders and all other map/city/unit
record bytes. This extends the prior 1,304-case evidence rather than replacing
it; the earlier evidence files and outputs remain unchanged.

These contexts vary each member's extended-sight (value 1), submarine
(value 8) and detector (`0x4000`) flags, four domain bytes, endpoint terrain,
cities, alliance/human contexts and optional resets. They include a single
foreign unit, paired/mixed stacks, reversed heads at either endpoint and
land-domain tails in other-domain stacks. The original stack counter
`0x56b64b(slot, 2)` executes in every context and is asserted to return the
linked member count (1 or 2), including when the supplied slot is a tail.
Twelve explicit regression contexts pin disabled extended sight and
goto-ordered tails, addressing the non-blocking #358 review notes. The probe
also requires numeric witnesses for a hidden single submarine, a detected
single submarine, and a two-member stack with a submarine head seen without
a detector.

Findings are specific to these normal surface observation loops:

- Submarine scouts still refresh explored terrain/improvements through the
  normal exploration kernel. Adjacent city memory refresh happens before the
  submarine/land-neighbor early exit; its separate reveal-to-city path is
  suppressed for a submarine scout.
- Adjacent reciprocal detection uses the neighboring stack **head's** detector
  flag. A detector in a non-head member does not replace that gate. Visibility
  writes still cover the whole linked stack once admitted.
- A foreign submarine head is hidden from the scout when it is a single unit
  and the scout lacks the detector flag. A stack count greater than one
  bypasses that particular gate; the counter counts all linked members, not
  only ordinary units. The retained numeric witnesses verify this otherwise
  surprising behavior directly against the original.
- Outer-range observation has a separate submarine-head exclusion, without
  that adjacent stack-size/detector exception. It can still refresh city
  memory. Submarine scouts also skip the outer reciprocal unit/city reveal
  and outer neighbor-wake paths. These are not universal statements about
  every renderer, cheat mode, transport or direct reveal action in the game.
- Goto wake targets the native head/selected slot; sentry wake walks individual
  members with their own domains. Reversed-head and mixed-domain vectors
  distinguish link order from record-slot order. Goto-ordered tails remain
  unchanged in the explicit ordinary adjacent contexts.

`unit_observation_after` and its reset composition now implement these flags
and coherent mixed stacks, reading each member's Rules properties and native
link order. The earlier `unit_knowledge_after` remains the conservative awake,
non-submarine, matching-sight/treaty API. All prior native-vector suites still
pass. Rust compares the 1,452 new results and permitted write footprint, using
the same contact/error atomicity checks as the earlier observation suite.

This still activates no HumanSession/WorldState/client policy and changes no
format-2/3 checkpoint recipe or admitted profile. Complete movement and its
intermediate side effects, direct reveal actions, city-phase/alliance/Apollo
memory, actual conversations, AI sighting bookkeeping, loader/startup timing
and versioned runtime integration remain open. No combat, cargo, live original
UI or complete continuing-knowledge parity is claimed.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/import_submarine_check.py --out /tmp/import-submarine.json \
  --vectors /tmp/import-submarine-vectors.txt
```

#### Native post-processing city-size memory (2026-11-20, #197)

[`import-city-memory.json`](import-city-memory.json) and
[`import-city-memory-vectors.txt`](import-city-memory-vectors.txt) retain
1,248 original `civ2.bak` contexts for `0x470bd1..0x470c4e`, immediately after
one surviving city's processing. The fragment runs unchanged without callee
replacements and stops before the following UI query. It does not execute
the economic city phase or decide whether a city survived it.

Inputs cover phase/city owners 0..7, each individual alliance bit and combined
masks, current sizes 1/7/127, three selected city slots, arbitrary previous
knowledge/size bytes, and Apollo table words -2/-1/0/7. Reverse-direction
treaties deliberately differ, except on the shared diagonal. Native checks
compare all 276 bytes of the three city records, not just the selected output.

- The writer reads the **city owner's row**, `diplomacy[owner][viewer] & 8`.
  It refreshes viewer slots 1..7; slot 0 stays unchanged. The owner's own
  remembered-size slot has no implicit exception to this predicate.
- Apollo uses raw saved table entry 25 at `0x607768` (`0x607736 + 2*25`),
  tested against **-1**, rather than the generic active-wonder predicate.
  Thus -2 also refreshes all seven sizes here. City creation's separate
  nonnegative gate and Apollo completion's one-off reveal remain as previously
  documented; this fragment does not replace either rule.
- It copies the current size into the selected remembered-size bytes only.
  City knowledge mask +14, other cities, tile exploration and remembered
  improvements remain unchanged. In particular, gaining a size value alone
  must not make an undiscovered foreign city appear.

`saved_knowledge::city_phase_memory_after` returns a new decoded snapshot;
`WorldState::refresh_city_phase_memory` supplies the same kernel for a future
versioned runtime policy. Both require a live surface city with owner 0..7 and
current size 1..127; the snapshot adapter also enforces classic single-player,
single-surface framing. They update only remembered sizes, reject unsupported
contexts before mutation, and do not run growth/production or reveal anything.
Rust compares every native vector through **both** adapters, verifies the
snapshot write footprint and restored WorldState checksum, checks idempotence,
and covers undiscovered-city privacy, the self/slot-0 rules and invalid slots/
owners/maps/sizes. The raw -2 Apollo predicate is pinned explicitly.

Neither `run_turn` nor `run_city_phase` calls the new method. Generated/legacy
world checksums, format-2/3 checkpoint recipes, client observation and profile
admission are unchanged. Call timing after deletion/capture, complete city and
unit knowledge lifecycle, actual conversations/AI sightings, startup/dependency
admission and versioned runtime integration remain separate work. First-profile
admission follows the frozen entry contract, which explicitly excludes
original AI mission/cache/shared-RNG continuation; these broader boundaries
are not all additional first-profile prerequisites. No full phase,
native UI or faithful continuation is claimed by this memory-only check.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/import_city_memory_check.py --out /tmp/import-city-memory.json \
  --vectors /tmp/import-city-memory-vectors.txt
```

#### Saved initial human view in the experimental clients (2026-11-20, #197)

[`import-saved-view.json`](import-saved-view.json) records the installed
human-session integration regression, re-derived by
`tools/import_saved_view_check.py`. This is engine integration using the
earlier native-verified reader gates, not new original-game/UI execution.
The source SHA-256 must equal the existing pinned reader input.

Eligible saved-round starts now use format-3 initializer **schema 2**, profile
`experimental-saved-view-v1`, in both clients' existing experimental route.
Construction skips the generic sight refresh and installs the stored tile/
remembered-improvement, unit admission and city-mask/size projection before
the first human view. On `Original/Ph_Auto2.SAV`, that means **59 tiles**, unit
slots **6/9/18/26**, and city **5 size 2**, without the old extra Madrid tile.
World state equals boot plus the existing declared movement normalization;
no city processing or income occurs. The existing engine derives its research
prompt from the unselected project; native prompt timing remains unclaimed.

Schema 2 deliberately declares `saved-initial-then-engine-v1`. Polling,
goal edits and production-window closure keep the initial epoch. Failed
requests keep it too. The first accepted gameplay order starts engine
observation; on this save, choosing research produces **60** known tiles.
That measured continuing difference is disclosed before Start, and the
profile remains experimental, not an admission of faithful continuing fog.
Startup-event contexts, unsupported projections, another human seat and fresh
starts keep the schema-1 recipe. The explicit legacy constructor and restore
dispatch preserve old recipes rather than silently upgrading them.

Authored regressions distinguish hidden nearby units from saved visible units
outside engine sight, remembered foreign-city size from its current private
size, and unknown city/failed-order probes from accepted gameplay. They cover
initial/repeated/no-work views, the transition and partial opponent replay,
unknown/tampered schema/profile/assertions before journal replay and the
legacy fallback. Both schemas seal their captured dependencies and assert
initial/final knowledge and RNG state.

[`import-saved-view-legacy.json`](import-saved-view-legacy.json) pins a
905-byte **self-authored synthetic** schema-1 checkpoint, generated against
reviewed main `47b1f5b` in an isolated checkout. The new implementation emits
byte-identical output and restores it. The regression substitutes only the
engine-version header on package version changes. No original SAV bytes are
embedded in this fixture.

[`import-saved-view-clients.json`](import-saved-view-clients.json) records
completed Chromium/Playwright and SDL/XTest input: preflight/cancel, the
generated ten-round route, saving/restoring the saved initial epoch under
research, choosing research, ENDGAME and terminal restore. All **11** checked
checkpoints match across clients, including all seven unchanged generated
baseline hashes. The private controlled ending fixture changes future tech,
science rates and event prose; it is not the pinned admission candidate.
Screenshots, inputs and copied original resources stay outside Git.

No classic-surface profile or #198 route is activated. Stock dependency,
record/phase/pending-state admission and the admitted knowledge/continuation
recipe still require completion and both-client owner acceptance. Original
AI/cache/shared-RNG continuation remains outside the first-profile contract.
No native UI, Windows input, owner acceptance, milestone review or tag is
claimed here.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/import_saved_view_check.py \
  --out /tmp/import-saved-view.json
```

#### Versioned experimental initializer (2026-11-19, #197)

This is engine persistence policy, not a claim about additional native bytes.
[The schema/design](../import-initializer.md) defines human checkpoint format 3,
initializer schema 1, and the explicitly unadmitted `experimental-scenario-v1`
profile. New experimental scenario sessions in both clients bind the source
snapshot, captured dependency identities (including labels/description text),
normalization mode, saved round position, human/phase/cursor, policy/seed,
initial world/knowledge/choice/event state, and both RNG states/draw counts.
Initializer assertions are verified before any operation journal entry;
final RNG assertions join the existing canonical replay checks. Generated and
legacy scenario checkpoints keep format 2 without automatic upgrade.

[`import-initializer-v1.json`](import-initializer-v1.json) records the controlled
Original fixture, source hashes and completed real browser/SDL input. All four
terminal save/reload checkpoints match the shared fixture byte for byte.
Reproduce with the private fixture recipe in §Original victory event below:
the current `installed_victory_input_fixture` author now emits format 3 plus
an `initializer.json` summary. No original snapshot or resource bytes are
committed. The browser runner waits for acknowledged logical stage width
after resize before sending its next key.

Engine initializer tests cover changed/missing inputs, metadata mutation before
replay, changed event text with identical initial world, startup DELAY/one-shot
state, partial opponents, terminal replay and legacy format preservation.
Shared-client/resource tests cover captured optional text and atomic rejection
of changed snapshots, rules, events, labels and artwork. This closes persistence
assertions for the experimental reconstruction path; native knowledge,
complete dependency/admission checks and #198's faithful entry/owner routes
remain separate gates. No native AI/RNG continuation, SAV export, milestone
acceptance or release is claimed.

#### Original victory event (2026-11-19, #197)

Design/evidence before implementation: `Original/Events.txt` has one
RECEIVEDTECHNOLOGY `receiver=anybody`, **`futuretech=5`**, @AND RANDOMTURN
`denominator=3` block, with TEXT, ENDGAME `endscreens=yes` and PLAYAVIFILE.
The file identity and controlled native executions are retained in
[`original-victory.json`](original-victory.json). Reproduce:

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/original_victory_check.py --out /tmp/original-victory.json
```

Static decode of unpatched `civ2.bak` (not ToTPP):

- `0x4d5510..0x4d5571` parses the **value of futuretech=** into event
  byte +0x30 and sets bit 0x100 at +8. No technology= line is required.
  `0x4d306f` compares the civ's unsigned Future Technology count
  (`0x5f68b9 + civ*3348`) for **equality**, not a minimum. The previous
  description as a modifier of technology= was incorrect. The native
  @AND gate executes; 160 controlled contexts cover below/equal/above,
  living/dead, Anybody/named receiver and the other half active/inactive.
- `0x4da070` sets ENDGAME's action bit 0x4000 at +4;
  `0x4da0ae..0x4da187` sets/clears +8 bit 8 for endscreens yes/no.
  Handler `0x575570` ORs 2 into word `0x607640`, sets reason
  `0x5f46f4` to 6, and, when endscreens is false, ORs 8 into
  `0x60763e`. Single-player executions preserve unrelated flag bits.
- The dispatcher `0x4d3ae8` calls PLAYAVIFILE (`0x5676a0`), TEXT
  (`0x4d1bf6`), then ENDGAME (`0x575570`), regardless of their source
  order. The probe replaces only video/TEXT presentation in this check;
  ENDGAME executes original instructions. The video filename is parsed
  by `0x5684a4` into +0x84. No live video, ending-screen or scoring
  equivalence is claimed.

Implementation boundary: preserve the compound poll and native order for
these three actions; add a terminal, checksummed event-game-over state,
reconstructed by checkpoint replay. Both clients must still show the event
TEXT after termination, block gameplay and permit checkpoint save/load.
**Presentation policy:** videos are not opened or decoded; show the requested
filename with a notice that playback is omitted. Preserve endscreens in the
outcome and disclose that the original ending/scoring screens are unavailable.
Neither omission changes whether the event terminates the game. This closes
only the bounded event dependency; faithful import remains unadmitted.

Regression coverage: `events::tests::original_futuretech_value_and_random_half_must_both_match`
checks the 160 native contexts and activation lapse between turns.
`events_install::original_events_victory_terminates_a_full_round_and_stays_terminal`
uses the installed, unchanged Original event across 16 engine seeds, with a
controlled living human Future Technology count of five and no science income.
The human-session test verifies terminal rejection, both outcome checksum fields
and checkpoint replay. Existing non-terminal goldens retain their fingerprints.

Both-client real-input recipe (private paths below are examples, never the
owner's previews):

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/prepare_victory_input.py --out /tmp/victory-install
CIVTOT_HOME=/tmp/victory-install TOTENGINE_VICTORY_OUT=/tmp/victory-fixtures \
  cargo test -p totui --lib installed_victory_input_fixture -- --ignored
```

Build the clients with the desktop feature. Set
`CIVTOT_HOME=/tmp/victory-install` and
`TOTENGINE_VICTORY_FIXTURES=/tmp/victory-fixtures` for
`tools/check_client_linux.py`. For the browser, start `totplay --no-open
--port=8831` with the same copied install and an empty private `TOTENGINE_SAVES`;
run `tools/check_client_browser.cjs` with the same fixture directory,
`TOTENGINE_CLIENT_SAVES` set to that host's saves directory and
`TOTENGINE_CLIENT_ORIGIN=http://127.0.0.1:8831` (Playwright via NODE_PATH).
Both runners compare the post-victory and restored checkpoints byte for byte.
The private input changes RANDOMTURN to denominator=1 and uses authored prose;
it proves terminal client routing, not the original video's playback or native
human acceptance. No original save or resource copy is committed.
The completed Chromium and Linux SDL runs are recorded in
[`original-victory-clients.json`](original-victory-clients.json), including
all four checkpoint comparisons and source hashes. Real input exposed and
verified the fix for terminal Ctrl+N opening a movable-unit confirmation;
the input runners also now recognize the `date · Turn N` sidebar label.

#### Event actions: TAKETECHNOLOGY, DELAY, CHANGETERRAIN, MAKEAGGRESSION, CREATEUNIT, RECEIVEDTECHNOLOGY, SCENARIOLOADED (2026-11-18, #328)

This is a static decode of `civ2.bak`, using the same method as the section
above. Addresses marked ✓ were spot-checked by hand.

**Dispatcher** (`0x4d3ae8` ✓):
1. JUSTONCE latches the event (done bit `0x20000000`, set on both @AND
   halves).
2. A DELAY with `delay > 0` queues the event and returns.
3. The action handlers run in order of their bits. For example, CREATEUNIT
   `0x4d2102`, CHANGETERRAIN `0x4d2a3a`, MAKEAGGRESSION `0x4d1dab` →
   `0x53ac50`, GIVETECHNOLOGY `0x4d201e`, TAKETECHNOLOGY `0x567ab4`, TEXT
   `0x4d1bf6`, FLAG `0x5757b7`.

**Turn start** (`0x47451b`…`0x47456f` ✓):
1. @AND lapse `0x575d9a`.
2. **DELAY countdown `0x575e21`** ✓.
3. TURN `0x4d2df7`.
4. TURNINTERVAL `0x4d2efa`.
5. RANDOMTURN `0x4d2fa6`.
6. **RECEIVEDTECHNOLOGY `0x4d306f`**.
7. CHECKFLAG `0x574c3e`.

**TAKETECHNOLOGY**
- Parse `0x5681df`: `whom` goes to `+0x107`, `technology` to `+0x106`, and
  Collapse to `+0x10d`.
- The handler (`0x567ab4`) requires a living civ 1..=7, then calls
  `0x4a2363(civ, tech, collapse)` (✓ call at `0x567b89`).
- With Collapse it first takes every known advance that transitively
  depends on the taken one (`0x49c8d4`), in index order, depth first.
- It then clears only the advance bit (`0x4a2427` ✓). The advance count,
  research target and global who-knows mask are untouched. Future
  Technology is never a bit, so it cannot be taken.

**DELAY**
- Stored in `+0xf6`. `0x575fbb` queues a node with the countdown, the event
  index and the trigger context (`+0x1c`/`+0x20`/`+0x28`/`+0x32`).
- At each turn start `0x575e21` decrements the countdown (`0x575e76` ✓). At
  zero it re-dispatches the event in that context, so the actions run that
  many turn starts after the trigger.
- JUSTONCE has already latched, so a JUSTONCE event queues once. Without
  JUSTONCE, each firing queues its own timer.
- `Randomize` on DELAY is rolled once at load with CRT `rand()`
  (`0x4d9bfa`).

**CHANGETERRAIN** (`0x4d2a3a`)
- Area: x runs from corner 1 to corner 2, y from corner 1 to corner 4,
  inclusive. Tiles whose terrain is set in `exceptionmask` are skipped.
- First pass: cities on the tiles are destroyed (`0x43456d`, the engine's
  `destroy_surface_city`) and all units there are deleted.
- Second pass: tile byte 0 becomes the terrain (clearing river and
  resource); bytes 1–3 (improvements, site bits, landmass) are zeroed; bytes
  4–5 are kept.
- Not modelled:
  - maps other than 0;
  - the civ-elimination check `0x48bb52`;
  - the transporter-site removal;
  - the immediate city refresh. Cities refresh at round close.
- The engine clears the remembered byte for selected seeing civs here
  (observer selection inferred). The native refresh `0x57027a` copies the
  current improvement byte, which is zero after this terrain clear; see
  §Native saved-map knowledge readers for the later execution check.

**MAKEAGGRESSION** (`0x53ac50` ✓)
- The treaty word is `civA + 0x28 + 4·B` (the engine's `diplomacy[A][B]`).
- Clear helper `0x454500` ✓ acts in both directions. It first cascades
  alliance 4 → 8, war 0x2000 → 0x1800 and contact 1 → 0x2000.
- Set helper `0x4545d2` ✓ acts in both directions:
  - 8 also sets 4;
  - any of 0xe clears 0x2a60;
  - war 0x2000 clears 0xe and adds 0x200000.
- Sequence:
  1. Clear 0x60.
  2. Note the treaty-break call `0x44af04`. It runs when whom's word for
     who has 0x6 and a party is human. **It is not modelled**; the engine
     reports it.
  3. Clear 0xc.
  4. If who's word has contact (1): set 0x2000; set the attitude bytes
     `civ+0x48+other` to 100 both ways (`0x4546dc` ✓); and if neither word
     has 0x1000, set 0x1000 on who's word.

**CREATEUNIT** (`0x4d2102`)
- Each unit scans up to 10 locations, from 0, or under Randomize from CRT
  `rand() % n` (one draw per unit, none when n ≤ 1), with no wraparound.
- A location is valid when its terrain is open to units (`0x57073a`: the rules' last `@TERRAIN` column, or the type's flag `0x10`), for every kind of unit, and
  - a ship is on ocean, whoever is there, or in the owner's city with flag 0x80;
  - any other unit is not on ocean (air excepted), not in another civ's city, and no other civ's units are there.
- No valid location ends the action.
- InCapital, with or without a valid location, moves the unit to the owner's first city with a Palace (a
  sea unit only if that city is coastal).
- `homecity=` is the first city of that name, used only if it is the
  owner's.
- `count` is a signed byte, so 128–255 creates none.
- The engine draws from the CRT generator it already uses for combat.

[`create-unit.json`](create-unit.json) and [`create-unit-vectors.txt`](create-unit-vectors.txt) retain 3,010 runs of the whole handler (#873). Replayed by `native_create_unit_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/create_unit_check.py --report docs/evidence/create-unit.json --vectors docs/evidence/create-unit-vectors.txt
```

**RECEIVEDTECHNOLOGY** (`0x4d306f`)
- It is polled at turn start, not fired by the grant. Neither `0x49dedf`
  nor research completion calls into the event code.
- It is true while the receiver (a living civ, not the barbarians) knows
  the advance. `futuretech` compares the Future Technology count instead.
- Anybody tests each civ in turn. The receiver is the trigger's
  TriggerReceiver/TriggerDefender.
- A non-JUSTONCE event therefore fires every turn.

**SCENARIOLOADED**
- Evaluated by `0x4d3285` (no @AND gate). It is called only from the
  game-start routine `0x4639bf` (`0x463fb9` ✓), so the original also fires
  it when loading saved games.
- The engine fires it once when an experimental scenario session starts,
  before the first view. Checkpoint replay rebuilds it from there.

**Still unsupported:**
- The actions of a NEGOTIATION clause (see §NEGOTIATION).
- PLAYWAVEFILE and the other actions the preflight lists.
- *(Done in §TURN, TURNINTERVAL and RANDOMTURN evaluators: the TURN
  `Continuous` and turn-22/42 cases and RANDOMTURN's CRT roll.)*

**Checks:**
- Unit tests in `engine::effects` and `engine::events`.
- `human::tests::scenario_loaded_fires_at_start_and_replays`.
- Install tests: AE 1200 BC turn 45 floods (128,60) to terrain 2, and the
  every-turn MAKEAGGRESSION applies.


#### TURN, TURNINTERVAL and RANDOMTURN evaluators (2026-11-19, #328)

Static decode of `civ2.bak`, same method as above. Each evaluator walks
the whole event list (`this+0x698`, next `+0x114`) and passes a match to
the @AND gate `0x575cbe`, then the dispatcher `0x4d3ae8`. None skips spent
JUSTONCE events; the dispatcher refuses them (`0x4d3b04`, done bit
`0x20000000` in the action word `+4`. JUSTONCE uses `0x40` there).

**TURN** (`0x4d2df7`, code 4; parse `0x4d6e09`…`0x4d6f73`):
- `turn=` is a word at `+0x2a`; `Every` is stored as -1 (`0x4d6e91`).
- `continuous` sets `+8` bit `0x80` (`0x4d6e42`).
- With `n` the event's turn and `t` the current turn, it fires when:
  1. `n == -1` or `n == t`;
  2. `t` is 22 or 42, `n < t`, and the event has JUSTONCE and is not spent
     (`0x4d2e53`…`0x4d2e8b`). This is a catch-up for one-shot events that
     never ran;
  3. `continuous` and `n < t` (`0x4d2e91`…`0x4d2ea8`).

**TURNINTERVAL** (`0x4d2efa`, code 8): fires when `interval == 0` or
`t % interval == 0` (signed `idiv`). It does not count from the last
activation as Macro.txt says.

**RANDOMTURN** (`0x4d2fa6`, code 0x40):
- `denominator` is a word at `+0x2c`.
- When `n > 1`, `r = rand() % n + 1`, where `0x5b11d0` is the MSVC CRT
  `rand()` (state `0x5e2590`, `·214013 + 2531011`, bits 16–30). The
  engine's `combat::CrtRand` is the same generator. Otherwise `r = 1`, with
  no draw.
- It fires when `r == n`. So `n == 1` always fires and `n < 1` never does.
- Spent events still draw, so they still advance the generator.

**NOSCHISM** is a trigger, not an action: §NOSCHISM and the civil war's gate.

**Engine** (`engine::events`):
- `turn_fires` and `random_turn_roll`.
- `fire_with` evaluates spent events so they still draw, and passes the
  event's JUSTONCE to the TURN test.
- `run_turn` rolls on the world's `combat_rng` instead of the kernel
  generator.
- FallRome's 50-turn golden changed: 88 event firings, previously 98. Its
  seven RANDOMTURN events now draw from the CRT generator.

**Limits:**
- The CRT stream is shared with combat, huts and CREATEUNIT Randomize, so
  roll outcomes match the original only when every earlier draw does.
  Full AI-turn parity is not claimed.
- A missing `denominator` still defaults to 2, and a missing `interval`
  still never fires. The original's values for an absent line come from
  the record's initial state, which is not decoded.
- A `.sav` loaded mid-game starts with every event unspent, so turn 22 or
  42 can replay a JUSTONCE TURN event that already ran in the original
  game. The [event state probe](import-event-state.json) measures spent-bit
  persistence in the native event section when that section is written.
- Sounds and videos (PLAYWAVEFILE, PLAYAVIFILE) are not played. Sound is
  paused (#322).

**Checks:**
- `events::tests::turn_fires_on_its_turn_every_turn_continuous_and_the_22_42_catch_up`.
- `events::tests::turninterval_zero_fires_every_turn`.
- `events::tests::random_turn_rolls_the_crt_and_spent_events_still_draw`.
- The preflight wording test in `engine::scenario`.

#### T1-8 save writer (2026-11-03): surgical edits accepted by the original

- `tot-kit::sav::SavEditor` — surgical `0x32` writer: validates the file
  with the same gates as the parser, then applies typed edits to proven
  offsets: turn@668, year@670, difficulty@684, rivals@689, unit x@0/y@2/
  type@8 (40-B records), city name@34 (16-B slot, ≤15 bytes), city
  x@0/y@2 (92-B records) — game framing, see §Record framing FIXED (the
  offsets here were old-framing until 2026-11-03). A no-edit round trip is **byte-identical**
  on ROMFALL.scn, ROMFALL_WRE.scn and Va_Auto.SAV (env-gated test).
- **Oracle acceptance**: a Va_Auto.SAV copy with city 0 renamed
  "Roma"→"TESTCITY" (`EDITEST2.SAV`, 8 bytes changed) was loaded by the
  original through its own *Load a Saved Game* dialog; the game's
  **Find City list shows `TESTCITY (OBJECTIVEx3)`** (the OBJECTIVE tag
  proving the edit landed in the right record), and the game's own
  *Save Game* (`429dec.sav`, same 226,336 bytes) **preserves
  TESTCITY** through a full save cycle.
- **Re-save diff is field-explained**: our input vs the game's re-save =
  974 differing bytes in 161 regions: one byte per unit record (diffs at
  a 40-byte stride — the game's per-unit bookkeeping byte), front bytes
  655–658/674, and one map byte at 34663 (fog/visibility). No structural
  drift, identical size, identical turn/year.
- Finding: the displayed scenario date ("Dec 429") is **not** driven by
  the year field@670 — the edited −3000 year left the display unchanged.
  Scenario calendar source still open (likely the scenario date
  settings; matters for T1-7/T1-4 displays).
- Multi-map saves (Midgard.SCN) are correctly **refused** by the parser
  (the unit-region gate fails; the walker cannot locate them either) —
  no fabricated tables.

### T1-4 live-RAM city struct + the @58 coordinate problem (2026-11-03 late)

RAM-diff experiment (toggle one worked tile in Madrid's city view, diff
full 383 MB address space — `tools/oracle/ramdump.py`):

- **The live city-view econ struct** sits at ~0x653848 for the viewed
  city: F/S/T as **u32s in 32-bit layout** (F@+0, S@+4), four bytes
  00→01 nearby (worked-tile flags), a 02→00 (entertainer count) — the
  record array at 0x19c0xxx ALSO updated on the toggle (F@48 6→4→6,
  S@49, owner/lux byte@51), so **@48/@49/@46 live-sync with the game**.
- The @58 scare (record (43,37) vs apparent live (53,9)) is **resolved:
  @58 is the true position** (see the settled note above). The 0x653848
  live-struct finding itself stands: F/S/T u32s + worked-flag bytes +
  entertainer count, live-syncing with @48/@49/@46 in the record.
- The worked-tile flags found in RAM are NOT a map-parallel 0xFF array;
  they are per-view-struct bytes (only the opened city's struct
  appears; Carthage's F/S/T signature sits 0x280E0 away — cache, not
  an array).
- Experiment plan (next session): open each city's view once (Find City
  + dblclick), toggle a tile, diff — collect every city's live struct +
  true position, then map record↔live (slot permutation? second table?)
  and decode the worked-tile set per city.

### T1-4 tile yields: first fits + open geometry (2026-11-03 night) — SUPERSEDED by §T1-4 tile yields DECODED (2026-11-04)

- **@TERRAIN fields 3/4/5 = food/shields/trade** (classic layout,
  Original/Rules.txt); special resources are further rows of the same
  table with the same columns (Oasis 3,1,0; Gold 0,1,6; Fish 3,0,2 …).
- **Madrid exact fit**: center Grassland (2,1,0) + 2 worked grass tiles
  = the recorded (F6, S3, T0) — with rivers NOT adding trade (its tiles
  carry the 0x80 river flag yet T=0). But Persepolis (T3) fits only
  WITH river-trade (+1T) — and Carthage/Little Bighorn/Utica fit under
  no rule tried. Conclusion: the radius-shape offsets and/or the
  special-id decode are still wrong; city-sum achievability is too weak
  a channel. Next: per-tile ground truth (city-screen yield labels,
  tile by tile) before more fitting.
- **REVERSED by §Record framing FIXED**: Madrid is at (53,9); the
  verdict below read the next city's coordinates.
- *(superseded)* **Settled by patch-and-prove (final)**: @58/@60 IS the city's true
  map position. Patching Madrid's record x 43→44 in RAM changed nothing
  on screen (the record array is the save buffer, not the render
  source) — but patching the "live" 0x653860 field (53→54) ALSO changed
  nothing, including after reopening the view: that struct's 53/9 is
  cursor/goto data (a unit path list through (53,9) sits at 0x5f73b0).
  The city view's radius matches the (43,37) decode (ocean NNW/NNE,
  mountain NW, grass E), and the panel's "Loc (53,9)" is the SELECTED
  PHALANX's position (home Madrid ≠ on Madrid). The screen-vs-save
  conflict was a vision mirage after all; the original verdict stands.
  Lesson: settle screen-vs-save with a memory patch, not with more
  screen reads.
- The standard-game save's unit coords are **@6 (x,y)** in the walker
  frame (the @10 pair is something else) — the garrison check passes
  10/10 with @6 vs cities@58; the earlier "0/10" used the wrong field.

### T1-4 walker fixes + young-city quirk (2026-11-03 night)

- **Two-character city names are real**: "Ur" in the standard-game corpus
  broke the name-chain at the 3-char minimum, hiding every later city
  (Malaca sat undetected behind it). Both walkers now accept 2..15-char
  names (Rust `sav.rs`, Python `totctl.py`).
- **Young city records are half-initialized**: a freshly founded city
  carries placeholder coords (x=1, y=256-pattern) and zeroed boxes until
  its first full processing (Madrid @turn 25, Malaca @turn 43 — same
  signature). Not corruption; do not reject on it.
- The "**post-city block**" interpretation from T0-6 is revised: at least
  part of it is the *extended city array* (cities beyond the walked chain)
  followed by end-game quote strings ("…Theory is to be…", "WE WON THE
  GAME!") — not a fixed per-city structure.
- `xtool resize` added (XResizeWindow, no WM needed): the game WINDOW
  resizes but the DirectDraw surface stays 600×440 — city views stay
  clipped; not a path to bigger screenshots.
- @TERRAIN fields 3/4/5 = food/shields/trade (classic layout); the city
  screen's worked-tile labels agree on the samples read (grassland tile
  "2F+1S" = 2,1,0). Full verification needs the worked-tile array, which
  is NOT a 0xFF-sentinel map-parallel array (scan found none) — next
  experiment: RAM-diff while toggling a worked tile via the city screen.

### Historical T1-4 city-model hypothesis (2026-11-03 evening, superseded)

A fresh STANDARD game driven turn-by-turn through the original under the
memspool daemon (`tools/oracle/stdloop.sh`), autosaves harvested per turn
(`~/review-tmp/oracle-runs/std1/`): 5 AI capitals + a human-founded Madrid,
turns 4–43, zero war noise.

**Historical hypothesis, not the current algorithm.** The following notes
used the old record framing and selected series observations. Native growth,
worker and city-phase checks below supersede the capacity/collection claims.
The approximation and its self-replay tests have been removed from the engine.

**Growth model (7 growth events, turn-by-turn samples, 4 cities):**
- **Food box = u16@86** (true framing: u16@28 of the *next* record — §Record framing FIXED; sample citations below are off by one city); ticks by surplus (`gross_food@48 − food_per_citizen×size
  − settler_food×settlers`) each turn.
- **Growth capacity = (rows − 1) × (size + 1)** with `@COSMIC` rows=10 →
  **18 at size 1, 27 at size 2**. The `@COSMIC` comment
  ("rows * city_size+1 = box") is garbled — the measured rule is
  (rows−1)×(size+1).
- **Growth is strictly greater**: a box sitting exactly at 18/27 persists
  (Madrid fb 18@t36, LB/Carthage 18@t22/27@t40 — all sat a full turn).
  Overflow carries: `box −= cap` (Madrid 18+4=22 → grow → 4 ✓ t38;
  Carthage 27+2=29 → grow → 2 ✓ t41).
- The former `engine::cities` approximation implemented this hypothesis; it
  has been removed in favor of the checked native phase.
- **Shield box = u16@88** (true: u16@30, same caveat): ticks by net shields (S − unit support), resets
  on production completion (Carthage 35→3, 15→3, 31→12…). Production
  items themselves not located yet — open.
- **Settlers eat** (`@COSMIC` rows 6/7) and are INVISIBLE in the save:
  Madrid's box only decodes with 2 supported settlers (surplus 6−2−2=+2),
  LB's post-t42 ticks need a settler too. Full-series replay tests are
  therefore impossible without settler counts — transitions are covered
  by unit tests instead.
- **u16@90 is NOT size** (Babylon stays 3 through a growth; correlates
  with size+capital for most cities — open).
- **City size = u16 at city_base − 13** holds for WRE cities in
  FallRome (8/8 vs the City Status report) but reads 0 for standard-game
  cities and some AI civs — per-civ encoding open. The walker exposes it
  as `CityRecord::size` (0 = unknown).
- FallRome/standard contradiction resolved as **war contamination**: the
  earlier FallRome turn-1 "shield box at @86" fit was a coincidence on
  small deltas; the peaceful lab is authoritative.
- Standard-game saves now parse (chain gate ≥8 → ≥2; orig-A turn01/02 =
  2/6 AI-capital cities, arithmetic gate 11514 = 40×287+34 intact).

**Rig lessons (std lab):** the autosave rotates Ph_Auto/Ph_Auto2 per turn
(harvest by mtime); Ctrl+S saves into the LAST-USED folder (FallRome!) and
colliding names stack overwrite prompts that wedge everything; SPACE does
NOT skip units (arrow-move settlers to exhaust them, then Return; Return
only ends the turn when no unit has moves); AI turns under Xvfb take
minutes with dialog waves — `drain_dialogs.sh` + patience.

### T1-4 city records (2026-11-03): economics fields oracle-verified

Oracle channel: the game's own **City Status report** (Advisors→City Status,
F1) lists the human civ's cities in *save-record order* with size + gross
Food/Shields/Trade — cross-read against saves and RAM (memspool, city array
at RAM stride 92 identical to the save record).

Proven (7/7 rows match, FallRome/Va_Auto state):
- **u8@48 = gross food**, **u8@49 = gross shields**, **u16@46 = gross
  trade** — exactly the City Status columns.
- **u16@42 = net science**, **u16@44 = net taxes** (city-screen Net values;
  trade×rates then improvement multipliers: Roma 29T @7.0.3 → 20/9, market
  +50% → 30 tax, library → 13 sci).
- *(superseded by §Record framing FIXED: owner is u8@10, size u8@11, all
  offsets below +34)* **u16@50 = owner** (1..7 like units), **u16@52 = city id** (sequential,
  i+1).
- **City size = u16 at (city_base − 13)** — duplicated byte at −14/−13 for
  WRE cities (15,5,11,6,12,4,11,10 all verified); for some AI/other-civ
  cities those bytes read 0/bogus → the *encoding* there is still open.
- `@COSMIC` (FallRome): **citizens eat 3 food/turn** (Roma 45F = 15×3 →
  surplus 0 = city screen Net Food 0), settlers eat 2, food/shield box =
  "10 rows × size(+1)", aqueduct >8, sewer >12.
- Independent-run comparison (two turn-0→1 runs from the same base): F/S/T
  + sci/tax are **deterministic** (tile economics); the short accumulators
  @86/@88/@90 tick differently — **@86 behaves like the shield box**
  (net = S − support on 7/7 sampled cities), @88 ~+1/turn typical with
  unexplained big jumps on war-event cities, @90 mostly static. Exact
  accumulator semantics open — best answered in a peaceful standard-game
  lab (war events distort FallRome turn 1+).
- Famine signal: Chersonesus @86 went 72 → −2 (s16) in one turn — the food
  box draining past zero (famine/capture), consistent with @86-as-storage
  but the dual use vs shields is unresolved.

Rig lessons (this session): the "Viewing Pieces" viewer swallows keys —
`v` exits it; queued AI-turn dialogs (Defense/Domestic Minister, Civ
Tutorial after capital loss, Game-saved toasts) block turn end AND Ctrl+S
— `drain_dialogs.sh` (allowlist dismiss, return-to-accept); Ctrl+S only
works with a movable unit active; a FallRome turn end takes minutes under
Xvfb (dialog waves) — patience + drain beats retrying; turn@668 of the
newest save is the only reliable turn counter (panel date is event-driven,
frozen "Dec 429" for turns).

### T1-3 movement (2026-11-02 night): Rules columns + kernel

- **`@UNITS` field 3 (written `N.`) = movement rate** — proven twice:
  (a) the game's unit panel reads **"Movers 1"** for standard Settlers
  (`Settlers, Exp, 0, 1.,0, …`); (b) editing that field to `4.` in both
  the global and `Original/Rules.txt` and starting a fresh standard game
  made the panel read **"Movers 4"** (install restored + sha256-verified
  afterwards). Cross-checked against classic Civ2 values across ~25
  units: Trireme 3, Caravel 3, Galleon 4, Destroyer 6, Transport 5,
  Cruise Missile 12, Nuclear Missile 16, Diplomat 2, Spy 3, Caravan 1.
- **`@UNITS` field 9 = shield cost / 10** (Trireme 40, Ironclad 60,
  Battleship/Carrier 160, Settlers 40, Spy 30 — all classic).
  **Field 10 = transport capacity (hold)**: Trireme 2, Caravel 3,
  Galleon 4, Transport 8, everything else 0.
  Fields 5–8 = attack/defense/hits/firepower (`Na`/`Nd`/`Nh`/`Nf`).
- **`@TERRAIN` field 1 = movement cost** — global file matches classic
  Civ2 on all 11 base terrains (Desert/Plains/Grassland 1, Forest/Hills/
  Tundra/Glacier/Swamp/Jungle 2, **Mountains 3**, Ocean 1; FallRome
  tunes Mountains to 4). **Field 2 = defense bonus** (classic relative:
  Plains 2 < Forest/Swamp/Jungle 3 < Hills 4 < Mountains 6).
- **`@COSMIC` "Road movement multiplier" = 3** (three road tiles per
  movement point) — comment-keyed row.
- Engine kernel (`engine::movement`): movement tracked in thirds of a
  point; terrain = 3×cost thirds; road = 1 third (multiplier 3);
  railroad = 0; classic "any movement left ⇒ one tile" rule; classic ZOC
  (moving from enemy-adjacent to enemy-adjacent tile ends movement);
  domain gating (sea↔ocean, land↔non-ocean). ROMFALL boots with 641/710
  units movable.
  **Correction (2026-11-25, measured):** the native does not merely end
  such moves — it **refuses** the same-enemy crossing outright. The
  turn-49 `zone_refusal` and turn-50 `turn50_zoc_refusal_snapshot_state`
  sections of `import-opponent-trade-contact.json` show return 0 with
  the done-flag write; the turn-50 measurement additionally claims the
  origin tile owner byte for the moving civ. The engine kernel's
  relocate-and-zero reading for this class diverges from the native;
  `scenario::opponent_stack` never admitted it (`stage` rejects
  `zoc_ended`), and the staged route drops to engine observation at
  the refusal. The owner decided on 2026-12-24 that the original's step rules are the default (#803): §What an ordinary step costs. The staged scenario code
  keeps the old step (`WorldState::move_unit`), whose results its witnesses pin.
- In-world input on the rig: winject's SendInput was being discarded
  until a **`winject focus <hwnd>`** command (thread-attach +
  SetForegroundWindow + SetActiveWindow + SetFocus) made the game the
  Wine foreground window — then keys land. This is the fix for the
  post-reboot silence; keep it in every in-world recipe (focus, then
  key). XTest remains useless for the DirectDraw surface as documented.
- **Movement cost confirmed live**: with Settlers at move 4 (the rules
  edit), stepping onto **Forest** dropped the panel to **Movers 2** —
  exactly the parsed `@TERRAIN` Forest cost (field 1 = 2). Terrain cost
  deduction is oracle-verified end-to-end.

## T1-2 boot (2026-11-02 night): ROMFALL headless + checksum

- `totctl boot <file.sav|scn>` parses the proven 0x32 layout (Rust port of
  the Python walker) and boots the engine world state; `--turns N` / `--seed S`
  drive the kernel skeleton. ROMFALL.scn boots to **710 units / 146 cities /
  9000-tile 75×120 stored map**, civil names extracted as printable runs
  (leader first: "Valentianus III", "West Romans", "West Roman").
- **Checksum reproducible** (env-gated acceptance test
  `crates/totctl/tests/boot_romfall.rs`, runs in `make test`): boot is pure
  (same file + seed ⇒ same 64-bit FNV checksum); kernel turns are
  deterministic given the seed; the skeleton consumes no randomness yet.
- Layout finding from the port: the transporter section starts at
  **29728** (`168 + 4 + 14×N`), so the map header sits at **29900 only
  when N = 0** — which is every standard-game/ROMFALL file measured so
  far (Midgard's N=12 shifts it by 168).
- Civ-name blocks are extracted as printable runs (Python `null_strings`
  semantics); **per-slot field semantics stay unproven** — ROMFALL reads
  `leader, plural, adjective` but no offset→field mapping is claimed.
- Kernel skeleton deliberately omits the year-advance schedule (no
  oracle-verified table yet — folklore banned); year stays put until a
  turnloop experiment lands in T1-3. RNG: `GameRng` trait + placeholder
  MMIX LCG. *(Superseded: the original generator was identified and
  runtime-verified in T1-6 on 2026-11-03 — see §T1-6 above.)*

## RG-1 findings (2026-11-02, eighth+tenth sessions — standard-game setup state)

Materials: rig-driven **standard Original-game** new games with
**vision-verified wizard answers**, load-time autosaves
(`Original/Ca_Auto*.SAV` — the standard game autosaves into the game folder,
prefix from the ruler name; slots ROTATE, see the staleness lesson in
`../lessons.md`). Verified family (ninth session): **C2** = Large/Emperor/5civ,
**D2** = Large/Emperor/3civ, **E2** = Normal/Emperor/5civ, **S2** = Small/
Emperor/5civ, plus **S2b/S2c** repeats of S2's exact answers
(`/home/diego/review-tmp/oracle-runs/orig-{C2,D2,E2,S2,S2b,S2c}`). Older
A/B/C runs (all-Return rides, answers inferred): A = Chieftain + out-of-box
defaults, B = Deity + defaults, C = Emperor + defaults.

### Decoded setup fields

1. **`save[684] = difficulty level`** (0=Chieftain … 5=Deity, Rules.txt
   @DIFFICULTY order) — A/B/C = 0/5/4; C2/D2/E2/S2/S2b/S2c all = 4 (Emperor).
2. **`save[689] = rivals`** (number of AI civilizations) — competition
   dialog answer minus one: 5 Civs → 4 (C2/E2/S2 agree across three
   different worlds), 3 Civs → 2 (D2), 7 Civs → 6 (A and C, whose
   competition was the out-of-box default — see the dialog defaults below).
3. **Map dimensions at 29900 = `(2×height, width, height×width)`** —
   confirmed on all three sizes: Small 40×50 → `(80, 50, 2000)`; Normal
   50×80 → `(100, 80, 4000)`; Large 75×120 → `(150, 120, 9000)`. The wizard
   dialog's "40x50 squares" reads height×width. Save size tracks world size:
   ~70,047 (Small) / ~96,6xx (Normal) / ~162,8xx (Large).
4. **No front-section byte encodes the size ANSWER** — the three-way
   isolation (C2/D2/E2, plus S2) shows size only manifests structurally
   (dims at 29900, file length, map block); every other front-section
   candidate (660, 807, 826, 853, 894, 962 …) wobbles across same-size
   worlds, i.e. is world-noise.
5. **`save[698]` is world-derived, not a settings field** — 5–13 across
   worlds including same-answer repeats (S2=6, S2b, S2c differ); earlier
   "civs placed" reading retired. `save[655]` = 0x32/0x33 and 814/815, 842,
   853, 871, 892/893, 962 move with the world too.
6. Load-time saves all read **turn=1, year=−4000**.

### World generation is NON-deterministic (CORRECTION)

**S2, S2b, S2c — three runs with identical, vision-verified answers —
produced three DIFFERENT worlds** (~3.5k differing bytes each; same
structure: length 70,047, dims, 684, 689). The world-gen seed comes from a
non-settings source (time / PRNG state at load).

An earlier revision of this section claimed the opposite ("C ≡ D ≡ E
byte-identical ⇒ deterministic"). That was an artifact: D's and E's harvests
copied C's STALE autosave (the fresh saves had rotated into the other
`Ca_Auto*` slot — E's true save was a 162,927-byte Large world, initially
mistaken for a "stray"). The lesson: harvest checks must compare mtimes of
all rotating slots AND byte-compare against the previous baseline
(`docs/lessons.md`). Consequence for planning: RG-2 starting placement is
NOT reproducible from wizard settings alone; the T1-6 RNG-state hunt (RAM,
via `memspool.py`) is the path to reproducibility.

### City founding: `create_city` decoded in part (2026-11-04, v0.6.0)

Source: `civ2.bak` `0x432810` = `create_city(x, y, civ, map)`, 6
callers. Engine: `engine::founding`.

**Decoded:**
- **Slot:** a free slot (city id @86 = 0) is reused, else the city count
  (RAM `0x607668` = save @700) grows, up to 255.
- **Record:**
  - x@0, y@2, map@4, owner@10, original owner@12;
  - city id @86 from a global counter (`0x5d1504`);
  - flags @6 = `0x20000` (`mov` at `0x432b2f`), a **transient
    refresh-pending bit**. The city-totals function `0x4c45ff` calls
    `0x430232` (`0x4c46b7`), which runs its body when that bit is set
    (`test byte @8, 0x2` at `0x43024b`), when the global `0x607657` is set,
    or every 16th turn per city (`(turn + city) & 0xF == 0`). It clears the
    bit first (`and …, 0xfffdffff` at `0x43028c`). Two other writers set
    it too (`0x433503`, `0x433570`; not identified). So the bit never
    survives to a save: 0 of 1,480 city records in 51 saves carry it, including six cities
    saved 0–2 turns after founding (review #102). The engine sets it in
    `found_city` and clears it in the turn's production step;
  - size @11 = 1;
  - boxes @28/@30, u16@32, worked tiles u32@50 = 0;
  - improvements @54 cleared.
- **Civ:** the civ's city count (civ block u16@112) increments, and the
  founding turn is stored at civ @22.
- **Tile:** gets the city bit (byte +1 `0x02`).
- **First city:** the civ's first city gets the Palace (`0x4300af`).
- **Build item @59:** the buildable unit of role 1 (defend) with the best
  defence / cost, ties to the later unit (`0x432d47`..`0x432e02`). The
  tribe's default unit is overridden whenever any defender is buildable.
- **Flags:** `0x80` when a neighbour is ocean, plus `0x200000`
  (`0x4332c8`) when a neighbouring water tile's body has more than one
  tile in the landmass table (`0x61bcac`). The std1 data confirms both on
  all five coastal foundings (review #102). **The engine does not set
  `0x200000` yet**: its map keeps no landmass table. Nothing in the engine
  reads it.

**Not decoded, and the engine's rules instead** (flagged in
`founding.rs`):
- the name (`0x4323af` uses per-tribe lists);
- the first worked tile (the original reassigns workers later);
- founding validity (land, no city within distance 1);
- the population cost of Settlers: no size write was found in the
  production step, so it is in the unit-creation path or elsewhere. The
  engine uses the classic one population, and a size-1 city waits.

### T1-4 production DECODED (2026-11-04): shield box, rows, completion

Source: `civ2.bak`. The production step is `0x4c6210`; shield rows come
from `0x4c1bdf`. Engine: `engine::production` (`production_step`,
`shield_rows`), wired into `run_turn` after growth.

**The step:**
- **Net shields** = the city's shields (after multipliers and waste) −
  unit support. 0 while flag `0x1` (disorder) is set; never negative.
- **Box:** grows by net, except when the build item (record i8@59) is −39
  (Capitalization).
- **Cost:** Rules cost × rows.
  - Units: @UNITS field 9; improvements: @IMPROVE field 1.
  - **Human rows:** @COSMIC row 4.
  - **AI rows (corrected 2026-11-05, #89):** `13 − d`, +1 if d < 3,
    +1 if d = 0. Only if cosmic != 10: multiply by cosmic/10, then round
    up to even. Default rows by difficulty are **15/13/12/10/9/8**.
  - **Runtime check:** the live global `0x6537fc` reads 10 at
    difficulty 4.
- **Completion:** `box ≥ cost` → the box drops by the cost; the unit is
  created (homed in the city), or the improvement bit set (`0x4300af`).
- **Not modelled:**
  - obsolete-unit switching (the build moves to the newer unit once the
    civ knows its advance);
  - wonders (ids ≥ 40; one path resets the box to 0);
  - veteran units;
  - the Settlers-at-size-1 case at Chieftain;
  - AI build choice.

**Replay** on the std-lab series, the one-turn pairs only (turn t → t+1,
using t's stored shields and computed support): **53/70** boxes exact.
The misses are explained by shields that the original recomputes at
processing time, after growth: the stored @83 of turn t is the previous
evaluation. They all fit rows = 10 with a net 1–2 higher. Exact
turn-pair parity is T1-10.

**AI rows and late adjustment (#89, 2026-11-05):**
`production-rows.json` and `production-row-vectors.txt` re-derive 1,108
cases by executing original `0x4c1c2c..0x4c1dd3` and its clamp callee.
This fragment begins after unit support and ends before the unit loop;
there are no call stubs. Reproduce with `CIVTOT_HOME=... PYTHONPATH=...`
`python3 tools/production_check.py --vectors /tmp/production-rows.txt`.

At turn >= 200 and difficulty > 1, if the power leader is human, start
adjustment at 2. With wonder slot 23 != -1 and some AI knowing advance 73,
subtract 1, and another 1 unless humans know both 73 and 58. With wonder
slot 25 != -1 and some AI knowing advance 76, subtract 1, and another 1
unless humans know 76. Clamp adjustment to 0..2 and subtract from AI rows
before optional cosmic scaling. The original sign-extends the knowledge
mask bytes before `mask & ~humans`; preserve this for civ 7. Destroyed
wonders (-2) satisfy the original != -1 test.

RAM `0x60777a..0x607782` maps to file bytes 974..982: the power order,
weakest to strongest, populated from civ ranks at `0x46e238..0x46e2ab`.
The row code reads its last slot at `0x607781`. Global advance-owner masks
start at RAM `0x6076d2` (file 806); discovery sets the owner's bit at
`0x49e091..0x49e0c0`. All 100 masks equal the corresponding per-civ tech
bitfield union in the standard and FallRome saves. The engine derives
these masks from live knowledge and retains the saved power order in its
checksum. Updating the power ranking itself remains separate work.

### Happiness and disorder (#86, 2026-11-05)

Sources: `civ2.bak 0x4c4925..0x4c4fa9`, normalization `0x4c3d3b`,
unit unrest `0x4c1bdf`, disorder `0x4c999a` (happy minus unhappy < 0).
`happiness.json`, `happiness-vectors.txt` and `happiness-saved-vectors.txt`
are derived artifacts. Reproduce with optional external Unicorn:

```
CIVTOT_HOME=... PYTHONPATH=... python3 tools/happiness_check.py --vectors /tmp/happiness.txt --saved-vectors /tmp/happiness-saved.txt
```

The 1,000 invented cases execute original happiness/normalization/building/
wonder callees, supplying luxury arrows, military unrest and garrison
counts. The garrison lookup is explicitly excluded in those cases. The
156 saved-input checks additionally execute original unit support, unrest,
finance and the actual garrison lookup, with original saved records and
decoded Rules type fields. They cover governments 0/1/2 on the surface map;
fundamentalist type flags and scenario-specific air exceptions are excluded.
Tile trade and shield totals are supplied from stored records, and specialist
counts from the packed specialist slots. This is not a complete-turn claim.

- Human initial unhappiness is `size + 1 - (cosmic[7] - difficulty)`.
  A Palace with no military unrest or home military count floors the
  content term to 2 when it would be lower. Empire factor is
  `max(1, (cosmic[8] - 2*difficulty + (game_flags[660]&4 ? 2 : 0)) *
  ((government>>1)+2) / 2)`. Except under Communism, add
  `(saved_civ_city_count - factor + city_index % factor) / factor`, with
  signed truncation. AI initial unhappiness is `size + 4 - cosmic[7]`.
- Track overflow unhappiness separately as angry citizens. Normalize
  before and after each effect group, including the specialist population
  cap, cancellation between happy/unhappy and angry-citizen conversion.
  Luxury happiness starts at `luxury_arrows >> 1`.
- Colosseum (14) removes `3 + knows(24)` unhappiness. With advance 55,
  Cathedral (11) or wonder 10 removes `3 - knows(15) + knows(82)`.
  Temple (4) removes `knows(56)+knows(9)`, doubled by wonder 5.
  A Courthouse or Palace adds one happy citizen under Democracy.
- Fundamentalism clears unhappiness/anger. Governments below Republic
  use martial law: up to 3 armed garrison units, or twice their number up
  to 6 under Communism. Republic exempts its first unrest unit; Democracy
  doubles unrest. Police Station (33) or wonder 21 subtracts one from that
  multiplier. Aircraft/away units and nearby fortresses enter through
  the separate unrest computation; fortress distance is the original
  wrapped Manhattan sum / 2 (`0x566c40`).
- Wonder 1 adds one happy citizen throughout the owner's cities and two
  more locally; wonder 27 adds one; local wonder 13 clears unhappiness;
  wonder 15 removes two unhappy citizens. All use active-wonder lookup.

The engine matches native recomputation on **156/156** inputs. Stored
happiness matches **10/10 standard** and **131/146 FallRome**. Original
bytes reproduce the same 15 FallRome stored discrepancies, listed in the
artifact; their historical cause is unresolved. Do not relabel this as
exact save/turn parity. `run_turn` writes happy/unhappy bytes and updates
disorder before production; an install test proves production stops and
can resume when the mood changes.

Civ i16@112 (RAM `0x5f6910`, stride 3348) is the saved city count used
for empire unhappiness: founding increments it at `0x4329ee`, removal
decrements it at `0x434750`. Retain it in the world/checksum and increment
on founding. Some FallRome saved counters differ from the current record
owner count, so silently replacing them with a recount loses source state.
Military input checks beyond the saved governments, celebration/turn-order
effects and the independent #13 city-turn gate remain outstanding.
Ten additional invented military cases execute full original `0x4c1bdf`
under Democracy: home/own/foreign cities, open ground, near/far/foreign
fortresses and aircraft roles. Rust world-level cases match those results.
The scenario-specific air exception and non-surface cases remain unmodelled.

### Treasury and maintenance (2026-11-05)

Sources: income `0x4c9d58..0x4c9d95`, upkeep `0x4ca5ae`, payment loop
`0x4ca6e0`, caller `0x4cb6b7..0x4cb6e5`. The caller charges upkeep
only to civs in the saved human mask. Income is skipped under anarchy or
negative happy-minus-unhappy. Assigning an engine AI player leaves this
mechanics mask unchanged.

`maintenance.json`, `maintenance-vectors.txt` and
`maintenance-saved-vectors.txt` are derived by:

```
CIVTOT_HOME=... PYTHONPATH=... python3 tools/maintenance_check.py --vectors /tmp/maintenance.txt --saved-vectors /tmp/maintenance-saved.txt
```

@IMPROVE field 2 supplies table byte `0x5f6685 + 8*id` (loader
`0x4133d5`). Barracks (2) subtracts one at difficulty < 2 if its base is
nonzero, adds one for advance 35, and another for the enabled advance 53.
The original follows a disabled advance's first prerequisite before the
knowledge check; `no` (-2) returns false. The Rules loader sets availability
from the first prerequisite at `0x413146..0x413170`. The current Rules
fixtures exercise both ordinary and disabled slots. Other costs are direct.
An active wonder 17 makes an adjusted cost of exactly 1 free. Under
Fundamentalism, Temple (4), Cathedral (11) and Colosseum (14) are free.

Payment skips anarchy, visits improvements 1..39 in ascending order (the
original building accessor rejects 36+), and subtracts each applicable fee.
If the balance becomes negative, it is reset to 0, that improvement is
removed, and its full Rules cost times shield rows is credited. This can
pay for subsequent improvements in the same pass. The executable check
starts at 0 with Barracks/Granary/Temple charging one each: Barracks is
removed, its 40-shield cost credited, the later two fees paid, leaving 38.
It sets original global `0x6031b8=1` to suppress notifications; monetary
and building mutations execute from original bytes without call stubs.

All **1,000 invented fees** and **490 saved Rules/civ fees** match the
original. Rust also checks AI/anarchy gates, bankruptcy order and two
successive tax/upkeep turns. Current turn integration credits the existing
pre-production finance result, then charges upkeep after production.
Original overall phase order and exact city-turn parity remain #13;
these fee checks do not establish either.

### Wonder completion (#88 in progress, 2026-11-05)

`wonder-completion.json` is re-derived by `tools/wonders_check.py` using
original registration `0x4c7910..0x4c7936` and box reset
`0x4c7f97..0x4c7fae`, across all 28 slots. It checks these isolated writes,
not the UI or entire completion dispatch. Table entries are city indices,
-1 unbuilt and -2 destroyed; only -1 can be built. The successful
single-player path sets city flag 0x100 and resets the entire box, losing
overflow. Subsequent successful unit/improvement production clears 0x100
(`0x4c6575` / `0x4c7777`). Human ordinary improvements also take the box
reset path; ordinary AI improvements branch to `0x4c7ff5`, preserving
overflow. The engine formerly preserved human improvement overflow too.

Completion dispatch `0x4c8f7d..0x4c8fa3` calls `0x4a145e(civ,0)` twice
for wonder slot 18 (Darwin). The engine grants the selected target, clears
progress, and keeps the remaining choice pending for `SetResearch`; with
no target both choices are pending. This interaction state is engine-owned,
checksummed and visible through `ResearchView.free_advances`. Existing
active-wonder consumers provide yield, finance, veteran and happiness
effects when the table changes. Other one-off completion effects remain
open: do not close #88 on this lifecycle slice.

### T1-4 city totals DECODED (2026-11-04): corruption, waste, multipliers, unit support

Static decode from `civ2.bak`. The city-totals function `0x4c45ff`
stores the record fields:

| Record field | Holds | Source |
|---|---|---|
| @80 | trade after routes and corruption | — |
| @82 | food | global `0x653848` |
| @83 | shields | global `0x65384c` |
| @76 | science | `0x6537f8` |
| @78 | taxes | `0x6537d4` |
| @84 | happy count | `0x6537d0` |
| @85 | unhappy count | `0x653828` |
| u16@32 | trade − corruption, before trade routes | — |

The globals `0x653848/4c/50` are the food/shield/trade sums of the tile
loop (`0x4c2b81`).

**Corruption / waste** (`0x4c35a2(city, amount, waste?, mode)`):
- `amount ≤ 0` gives 0.
- **Non-communist:** `amount · d · 3 / (f · 20)`, where:
  - `d` = the distance (`0x566dad`) to the nearest same-civ city with a
    Palace (improvement 1); 0 in the capital, 32 with no capital
    (`0x4c13fe`);
  - for waste `d` is capped at 16;
  - under anarchy/despotism, a human civ uses
    `d = clamp(difficulty + d, 0, 32)`;
  - `f = 4 + (g≥1) + (g≥2) + (g≥3) + (g≥5)` (`0x4c3551`), where g is the
    government, +1 while celebrating.
- **Communism** (g = 3): `rate · amount · 3 / (f · 20)`, with the rate
  byte at RAM `0x5f5ec8`.
- Clamped to [0, amount], then halved by a Courthouse (7) or Palace (1).
- Trade corruption is zeroed under Fundamentalism (4) and Democracy (6).

**Shields** (`0x4c3919`):
- **Multipliers:** with `q` = 2 per Factory (15) and Manufacturing Plant
  (16), and `p` = 2 with any power plant (19/20/21/29) or Hoover Dam
  (wonder 22) but capped at `q`:
  `shields += shields·p/4 + shields·q/4`.
- **Waste:** `w = corruption(shields − support, waste)` (support =
  `0x6537e8`, a unit-support count from a separate function), then:
  - `w = w · (3 − conn) / 3`;
  - `w = w / ((g>>1) + 1)`;
  - capped at the shields;
  - zero for barbarians, Democracy or Fundamentalism.
- **The only Palace:** no waste is charged in a city whose item is a Palace (-1) while no other living city of its civ has one (`0x4c3cf9..0x4c3d17`):
  `tools/palace_waste_check.py`, 1,000 authored contexts, `palace-waste-vectors.txt` (#804).

  `conn` (`0x6537f4`) is 1 in the capital (+1 with Railroad), 1 when both
  cities have improvement 32, else the road/rail route test `0x471a13` to
  the capital.

The capital (`0x4c13fe`, `tools/capital_search_check.py`, 600 contexts, `capital-search-vectors.txt`, #809): the nearest other living city of the civ with a Palace, the first slot on a tie, at
distance 32 at most; for a city with a Palace of its own, distance 0 and the first other slot. Razed cities do not count, cities on another map do. Connection: 1 of its own Palace, 2 with
Railroad; with another Palace city on the same landmass the road or railroad to that one instead; 1 with an Airport at both ends on different landmasses.

**Replay status (2026-11-04, after an oracle hook):** the formula is
`amount · d · 3 / (f · 20)`.

The `· 3` (`lea eax,[eax+eax*2]` at `0x4c36c3`) had been dropped by a
disassembly filter. A hook on `0x4c35a2` in the live game (lab save
loaded, one turn ended) logged Utica's call as amount 4, d 10, which
needs corruption 1; the decode without `· 3` gives 0. With it:

- **Trade after corruption:** exact in **145/145** ROMFALL cities without
  trade routes and **10/10** standard-game cities.
- **Shields after multipliers and waste:** exact in **141/146** ROMFALL
  and **10/10** standard, with unit support taken as 0 and the road
  connection as capital-only. Each of the 5 misses is the model one
  shield low (waste too high), the direction support and connection
  would correct. "Homed units minus N free" fits no better than 143/146,
  so support needs its own decode.

**Unit support** (`0x4c19e0` loop + `0x4c18af`):
- A unit counts when it is alive (id ≠ 0), owned by the city's civ,
  homed in the city, and of Rules role < 6.
- The n-th counted unit costs a shield when n exceeds the free
  allowance:
  - anarchy/despotism: the city size;
  - monarchy/communism/fundamentalism: @COSMIC rows 13/14/15 (0-based;
    RAM `0x5f5ec5..c7`; rows start at `0x5f5eb8`);
  - republic/democracy: none.
- Fundamentalism exempts unit types with type-table flag `0x08` (not yet
  mapped to Rules).

At the initial support decode, shields replayed **143/146** (ROMFALL)
and 10/10. The subsequent connection decode below improves this to
145/146; Aventicum remains one shield low. The initial hypothesis that
connections alone explained all three differences was not borne out.

Engine: `WorldState::city_output`, `corruption`, `capital_distance`,
`unit_support`. Tests: `crates/engine/tests/yields_install.rs`. Recurring
route arrows were subsequently decoded below; the connection test follows.

### Recurring trade-route arrows DECODED (#85 slice, 2026-11-05)

Sources: original `civ2.bak` city totals `0x4c45ff`, route loop
`0x4c46bf..0x4c4890`. Derived artifacts: `trade-routes.json` and
`trade-route-vectors.txt`; reproduction:

```
CIVTOT_HOME=... PYTHONPATH=... python3 tools/trade_routes_check.py --emulate --vectors /tmp/route-vectors.txt
```

Unicorn is an optional development dependency outside the workspace. This
probe executes the original loop with its real building/connection callees;
it starts after city refresh and stops before final corruption. It therefore
checks route arithmetic, not a complete original-game turn.

- City record i16@32 (RAM `0x5fd170`, stride 92) is tile trade minus the
  first corruption pass (`0x4c46ab`). Source trade is refreshed before the
  loop; partner trade is read from that partner's cached record.
- i8@60 (`0x5fd18c`) is the route count; three i8 commodity slots start at
  @67 (`0x5fd193`), parallel to three i16 partner city indices at @70
  (`0x5fd196`). These indices are city array slots, not city IDs.
- Base arrows: `(source_cache + partner_cache + 4) >> 3`, using signed
  values. Connection factor starts at `0x471a13` (0/1/2). If both cities
  have Airport (32), it is at least 1; source Superhighways (25) adds 1.
  Add `(base * factor) >> 1`. A negative commodity makes the result zero;
  a same-owner partner halves the result afterward with arithmetic shift.
- Arrows are added to **raw tile trade**, not to the already corrupted
  source cache. Final corruption then runs on the combined trade at
  `0x4c489e` (mode 1). With the network-bookkeeping global disabled, the
  mode changes no returned corruption arithmetic; Fundamentalism and
  Democracy explicitly zero it afterward. Network statistics are unmodelled.

All **288 synthetic cases** match original execution, covering three
connection factors, airports, Superhighways, domestic/foreign ownership,
negative/zero/positive commodity IDs and rounding boundaries. The current
standard save has no routes. FallRome city slot 16 has one route to slot
14, commodity -1, cached trade 7/12, and zero arrows; original execution
agrees. This saved route supplies no positive-income campaign validation.

`engine::trade_routes` retains these fields in the checksum and uses cached
partners without recursive city evaluation. `run_turn` refreshes the source
cache before finance, following the existing engine city order. Tests cover
mutual routes, multiple slots, cache changes, invalid/dead partners,
route-inclusive science/tax and install-gated cache refresh. The run50
fingerprints change intentionally with the new state; its gameplay rows are
otherwise unchanged. Source supply/demand refresh (`0x430232`), creation,
delivery rewards, non-surface routes and original turn-order parity remain
open. Do not close #85 based on this isolated income slice.

### Capital road/rail connections DECODED (#84, 2026-11-04)

Source: unpatched `civ2.bak`, connection `0x471a13`, path search
`0x48c9c5`, capital wrapper `0x4c1736..0x4c18aa`. Artifact:
`connections.json`; derived Rust cases: `connection-vectors.txt`.
Re-derive with:

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn python3 tools/connections_check.py \
  --emulate --vectors /tmp/connection-vectors.txt > /tmp/connections.json
CIVTOT_HOME=... cargo test -p engine --test connections_install --test yields_install
```

The probe loads original PE sections, runs the connection and all its
callees from their original bytes, bounds execution at 20 million
instructions and requires return to a sentinel. There are no call stubs
and no new Wine run. Inputs come from surface tiles, saved diplomatic
words and Rules, with type 2's land domain asserted. The passability
input is normalized to its effective blocked-terrain set; other unit
properties do not affect this uniform-cost search. **123 saved pairs**
(5 standard, 118 FallRome) and **12 invented cases** match the decoded
Python implementation. Rust independently matches every saved-pair vector.

Newly retained fields: city i16@4 is its map ID (loads `0x4c1444`,
`0x4c1824`, comparison `0x4c1857`); civ u32@40+4*other holds the word
whose bit `0x08` permits crossing another civ's occupied tile (RAM
`0x5f68c8`, tests `0x471bc8`, `0x471c20`). No broader diplomatic meaning
is assigned here. Tile +3 was already proven as landmass (`0x5701d1`);
it now survives engine boot. All three join the world fingerprint.

The live engine uses its current city/unit objects for occupied-tile
checks: movement and deaths must not leave a route blocked by the boot
save's unit-presence bit. A regression moves and removes a blocker without
altering the boot tile flags. This is the engine state representation of
occupancy, rather than an additional original-game rule.

The helper returns 0/1/2 for none/road/rail. It first requires matching
landmass IDs (ocean is -1) and wrapped `(abs(dx)+abs(dy))/2 < 23`.
It searches backwards from the destination over passable land with
uniform edge costs, in the 48-by-48 diamond work area, then chooses a
decreasing-cost neighbour, breaking ties by smaller geometric distance
and then direction order. Road flags do **not** guide this search. The
chosen path is then checked for roads, rails and occupied-tile permission.
An own intermediate city immediately succeeds. Endpoints and that city
need no road and do not downgrade rail. The original selector checks its
raw neighbour bounds before wrapping; a synthetic map-seam route is
therefore rejected even when a road exists. The probe preserves this.

Rules loader `0x4141f4` writes terrain field 15 to terrain-record +22;
the terrain token decoder `0x4904f4` maps `no` to -1, `yes` to -2.
`0x57073a` excludes -2 unless unit advanced field 6 bit `0x10` is set
(loader `0x413a52..5d`). FallRome marks terrain 9 impassable. The engine
tests exclusion and the unit override without game assets.

Capital wrapper: Palace factor is 1, plus 1 with Railroad advance 67.
Otherwise it uses the nearest alive own Palace. Two Airports (32) give
factor 1 across differing landmasses; on the same landmass the road test
replaces that factor. `city_output` now uses this factor in
`waste * (3 - connection) / 3`. FallRome shield totals improve to **145/146**;
Aventicum remains engine 5 versus stored 6, cause unproven. Standard save
totals retain the existing exact comparisons. Scope: surface map and land
type 2; sea/air type replacements and non-surface paths remain open.

`make evidence-regen` intentionally refreshes `fallrome-50turn.txt`:
all fingerprints include the new state, and 13 per-turn build-count rows
shift because reduced waste changes production timing. Total completed
items, growth counts and event counts over that run are unchanged.

### Science and tax split DECODED (#87, 2026-11-04)

Source: unpatched `civ2.bak`, `0x4c3f0c` (normal totals mode 0).
Artifact: `t1-4-finance.json`. Re-derive with
`CIVTOT_HOME=... python3 tools/finance_check.py`; Rust record comparisons:
`CIVTOT_HOME=... cargo test -p engine --test finance_install`.
This is a static decode checked against game-written records, not a new
live oracle run.

**Fields:** civ byte @27 = science rate, @28 = tax rate, in tenths
(RAM `0x5f68bb/bc`, loads at `0x4c3f8a`/`0x4c3fa3`). Government
remains @29. City u32@24 is sixteen two-bit specialist slots
(`0x4c1002`, load `0x4c102f` from `0x5fd168`): 0 unused, 1 entertainer,
2 tax collector, 3 scientist. Records remain in the already proven framing.

**Calculation** (`T` = trade after routes/corruption):

- Luxuries = `clamp((T * (10 - science_rate - tax_rate) + 4) / 10, 0, T)`.
- Under Fundamentalism, cap the science rate at @COSMIC row 21, after
  computing luxuries. Science =
  `clamp((T * science_rate + 4) / 10, 0, T - luxuries)`.
- Taxes receive the remainder `T - science - luxuries`. Thus the half-way
  case rounds down: one arrow at 50% science gives zero science, one tax.
  The +4 rounding instructions are `0x4c401b` and `0x4c4047`.
- A Fundamentalist AI transfers allocated luxuries to science first.
  Specialists then add 2 luxuries / 3 taxes / 3 science per matching slot.
  Fundamentalism subtracts `science * @COSMIC[17] / 100`, including
  specialists (`0x4c41dc` onward).
- Fundamentalist tithes (`0x4c4208`–`0x4c4371`): Temple adds the number of
  known advances 56/9, doubled by active wonder 5; Cathedral adds 3,
  +1 with advance 24; advance 55 plus a Colosseum or active wonder 10
  adds `2 + knows(15) + knows(82)`; active wonder 15 adds 2.
- Marketplace/Bank/Stock Exchange (5/10/22) add
  `base * count / 2` to taxes and luxuries, including specialists/tithes
  (`0x4c43c9`–`0x4c43e7`). Science improvements 6/12 and either 26 or
  active wonder 26 give the same additive half-base bonus. In the city
  with active wonder 16, that improvement bonus uses the full base
  (`0x4c44b0`), not half. Active wonder 11 doubles the resulting science.
- Capitalization (build item -39) adds positive shields after unit support
  to taxes **after** multipliers in normal mode 0 (`0x4c4513`). Alternate
  UI preview modes and network-game bookkeeping are outside this API.
- Active-wonder lookup (`0x444a28`/`0x4449b0`): negative city slots have
  no effect; any player's discovery of the @ENDWONDER advance obsoletes
  the wonder. Read physical row IDs, retaining repeated scenario labels.

**Record replay:** exact science and taxes in **146/146** ROMFALL cities
(including 14 with specialists and 2 building Capitalization), and **10/10**
current `Original/Ph_Auto2.SAV` cities. Inputs are their stored trade and
shields; this isolates finance from still-open trade-route/waste inputs.
Fundamentalism and the science-wonder ordering additionally have synthetic
arithmetic tests backed by the static decode; no claim of live runtime
coverage for those branches is made.

Engine: `engine::finance`. `run_turn` refreshes the city science/tax fields
before production completion using the current engine's computed trade.
Trade routes remain #85; per-civ research accumulation, maintenance and
actual treasury income are not supplied by this slice. New rates and
specialists join the checksum; run50 fingerprints are intentionally
regenerated, with all non-checksum columns unchanged.

### Per-civ research DECODED (v0.8.0, #82 dependency)

Source: unpatched `civ2.bak`: cost `0x4a1ae0`, accumulation `0x4a1ebf`,
completion `0x4a145e`, advance grant `0x49dedf`, city science `0x4ca000`.
Derived artifacts: `research.json`, `research-cost-vectors.txt`.

**Saved inputs:** per-civ properties (same @2944 + civ*3348 framing):

| Offset | Meaning | Original access |
|---|---|---|
| i16@16 | science progress | `0x4a1eee`/`0x4a1f09` |
| i16@18 | target (-1 none; 89 repeatable future tech) | `0x4a1f21` |
| u8@24 | acquired-advance cost counter | `0x4a1afb` |
| u8@25 | future-tech counter | `0x49e0db` |
| u8@26 | additional cost counter, wider meaning open | `0x4a1b14` |

The acquired counter is persisted, not inferred from known-tech bit count:
starting grants at turn zero do not increment it (`0x49e0e2`–`0x49e137`).
A normal grant sets the known bit; a future grant increments @25 instead;
post-turn-zero grants increment @24, and a matching target is cleared.

Game word **@660** is the raw flags word read at `0x607640` (research uses
0x80/0x04/0x08); word **@702** is the enabled-advance count
(`0x60766a`), and byte **@964** is the comparison slot (`0x607770`). The
advance loader zeros the count at `0x412f84` and increments it for enabled
advance rows at `0x4132a3`; it is **89 in Original and 52 in ROMFALL**.
It is not a map dimension. The cost routine uses the saved comparison slot
as a civ index; its broader ranking policy is not implemented by the engine.

For classic 0x32 scenarios, writer `0x4600ba`–`0x46053a` places a 100-byte
scenario block after the cities and: 21*3 terrain bytes, 4 cursor bytes,
60 bytes per human leader (one when game byte @678 is zero), 1200 bytes,
106 bytes and 8*10 bytes. Thus the block starts at
`city_end + 1453 + 60*leaders`. Research uses its i16@82 paradigm and
i16@84 skip-adjustment setting (RAM `0x5f5ea2/a4`). ROMFALL reads
**(100, -5)**. The parser requires the whole block to fit, and does not
apply the classic tail formula to 0x33 scenarios (**since #331 it does**:
0x33 files keep the block at this offset). Unknown scenario cost
settings yield `None` and disable research accounting/orders for that
scenario, rather than using fabricated defaults. Non-scenario games use
@COSMIC row 11 and need no scenario tail.

**Cost arithmetic**, in original order (each division truncates toward zero):

1. `raw = counter24 + counter26`, `n = max(raw, 1)`,
   `d = min(difficulty, 4)`. Base factor is `2*d + 6` for a human slot,
   otherwise `14 - d` (`0x4a1b34`–`0x4a1b7c`).
2. Unless scenario flag 0x80 and its skip-adjustment setting are both set:
   compare the saved comparison civ's raw counters with n. If ahead,
   subtract 1 except on difficulty 0; subtract a second 1 on difficulty 5
   when ahead by more than 4 and turn > 150. Otherwise add `(n-ref)/3`.
   For n >= 20 additionally add `clamp(n-turn/8, 0, 6)`.
3. Multiply factor by the applicable paradigm / 10. Add a bonus of
   `(factor*3)>>2`, scaled by `raw/20` while raw < 20, with division only
   after multiplying (`0x4a1d54`–`0x4a1de2`).
4. When enabled-advance count > 67, scale by 67/count. Flags 0x04 and
   0x08 scale by 5/4 and 4/5 respectively, sequentially. For humans clamp
   factor upward to `11-n`.
5. Cost = factor*n; results outside 1..32000 become 32000, including
   zero/negative results (`0x4a1e8a`–`0x4a1eb2`).

**Accumulation/completion:** positive city science is added to the signed
16-bit progress word (`0x4a1ef6`, low-word store). With a selected target,
progress >= cost triggers completion. Completion writes progress = 0 and
target = -1 (`0x4a154b`/`0x4a1565`): excess science is discarded. An
external grant (e.g. hut scroll) clears a matching target but preserves
progress. The city helper skips anarchy and doubles Chieftain human
science toward an already globally discovered non-future advance. The
late spaceship-related AI doubling path is not implemented.

**Checks:**

- `tools/research_check.py --emulate` loads the user's original PE into
  Unicorn and executes the actual cost routine and its original clamp
  callee, with a verified return and bounded instruction count. The decoded
  formula matches **1,014 cases** (14 civ/save input sets and 1,000 seeded
  generated cases across difficulty, counters, flags, paradigm and scaling
  boundaries). This is original-code emulation, not a new Wine run.
- 128 derived cases are committed as text for asset-free Rust regression
  checks. The source executable's SHA-256 is in `research.json`; no
  executable bytes are committed.
- Existing `std1` saves contribute **20** exact one-turn progress additions
  with stable positive city science and **four** discovery/reset boundaries.
  One is 33+3 science against cost 35, then progress 0: overflow is lost.
  The artifact records the selected transitions and selection method;
  this is not a claim to replay the whole original turn loop.
- Engine integration: a 50-turn AI v1 increment on the current standard
  save discovers **14** additional advances and replays the complete world
  and research state identically. Install tests:
  `crates/engine/tests/research_accounting_install.rs`.

Re-derive (Unicorn is optional development tooling, not a runtime dependency):

```sh
uv --cache-dir /tmp/research-uv-cache pip install --target /tmp/research-deps unicorn
CIVTOT_HOME=... PYTHONPATH=/tmp/research-deps python3 tools/research_check.py \
  --emulate --vectors /tmp/research-cost-vectors.txt --series /path/to/std1
cmp docs/evidence/research-cost-vectors.txt /tmp/research-cost-vectors.txt
```

Without `--series`, only cost checks run. Without `--emulate`, the script
reports decoded costs without claiming execution parity. The archived
std1 series is local oracle data, not distributed assets.

Engine policy boundaries: `SetResearch` accepts prerequisite-valid choices
and preserves progress on a change; the original rotating UI subset and
ToTPP tech groups are not recreated. A discovered target stays unset until
the next player order phase; intervening science is banked. The saved
comparison slot is preserved rather than recomputing original rankings.
Diplomacy rewards, first-discovery rewards and technology-event hooks are
not implemented by the shared grant helper. AI v1's initial research policy
uses Rules AI value with lowest-ID tie breaks; it is our policy, not a
claim of original-AI parity. Run50 goldens were regenerated intentionally:
only checksum columns changed in this run.

### T1-4 tile yields DECODED (2026-11-04): the original's tile-yield function

Source: the unpatched `civ2.bak`, function `0x4c22a7(city, radius index k,
kind)` (0 food, 1 shields, 2 trade), with its helpers. Engine:
`engine::yields` (`WorldState::tile_yield`, `worked_yield`).

**City side** (the RAM city table `0x5fd150` uses the save's 92-B record
layout):
- worked tiles: u32@50, bit k = radius tile k;
- the radius offset tables: `0x5d1620` (dx) / `0x5d1650` (dy), 21 entries,
  index 20 = the centre;
- improvements: bitfield @54 (`0x43002e`);
- flags: u32@6, bit `0x2` = celebrating.

**Civ side** (civ block, RAM `0x5f68a0` + civ·3348):
- government: byte @29;
- advances: bitfield @96 (`0x49c820`).

**The yield:**
- **Base:** `Rules @TERRAIN[special·11 + terrain]` fields 3/4/5 (RAM
  table `0x5d11f2`, 24-B rows).
- **Special** (`0x5707a6`): none if tile byte +0 has `0x40` (so `0x40`
  is a *suppression* flag) or the tile is grassland. Otherwise, with
  `a=(x+y)>>1`, `b=x−a`: special iff
  `(a&3) + 4(b&3) == (seed + 11(a>>2) + 13(b>>2)) & 15`. Its kind is 2 if
  `a&k == b&k` with `k = 1 << ((seed>>4)&3)`, else 1.
- **Ocean:** +1 food with Harbour (`0x1e`), +1 shield with Offshore
  Platform (`0x1f`), +1 trade with Colossus (wonder 2) in this city.
- **Food:** irrigated (`+1 & 0x04`) or the centre adds the terrain's
  irrigation bonus (field 7). Supermarket (`0x18`) then adds +50% on
  farmland (`0x08` too) or the centre.
- **Shields:**
  - mine only (`& 0x0C == 0x08`), or the centre on a terrain with no
    irrigation bonus, adds the mine bonus (field 11);
  - grassland keeps its shield only where `(-x - a) & 2 == 0`
    (`0x4095b0`);
  - the centre makes at least 1.
- **Trade:** +1 river; +1 road or centre where the terrain is desert,
  plains or grassland or the tile already yields trade; +1 Colossus where
  there is trade.
- **Then, in order:**
  - +1 shield with King Richard's (wonder 8);
  - shields +50% on railroad, or on the centre once the civ knows
    Railroad (advance `0x43`);
  - −1 on any yield above 2 under anarchy/despotism (government ≤ 1)
    unless celebrating;
  - +1 trade where government ≥ 5, or ≥ 2 while celebrating;
  - trade +50% on road or centre with Superhighways (`0x19`);
  - pollution (`+1 & 0x82 == 0x80`) halves, rounding up; floor 0.

**Replay against game-written city records** (sum over worked tiles vs
record food u8@82, shields u8@83, trade u16@80):
- **Standard-game lab** (std1 turn 26, `Original/Ph_Auto2.SAV`): 9/10
  cities exact in all three; Utica's trade is 1 lower in the record.
- **ROMFALL:** food exact in 144/146. Trade is below the tile sum in 100
  cities and never above. Shields differ both ways (21 above, 11 below).
- Reading: the record holds shields and trade **after** waste,
  corruption and the production multipliers. Those are the next decode.

Tests: `crates/engine/tests/yields_install.rs`. The irrigation and mine
bonuses are read from Rules as written; zeroing them for "no" terrains
changes no match.

### Map tile framing FIXED (2026-11-04): the game's own tile record

The 6-B tile records start right after the 7 B/tile block, at
`map_data + 7·area`. The 2 bytes Mercator lists after the maps are a
trailer, a copy of the resource seed (ROMFALL: `0c42` at both places).
This is Mercator's order. The 2026-11-02 "phase correction" put the 2
bytes first, so every record was read 2 bytes late.

Proof:
- In a live standard game (RG-2 pl1), the tile array at `[0x5deaa8]`
  equals the save's block at `map_data + 7·area` byte for byte (12,000 B).
- The accessors are read from the binary:
  - tile pointer `0x56fff0`: `base + 6·(w·y) + 6·(x>>1)`, so the index
    is `y·w + x/2`;
  - bounds `0x4030f0`: `x < raw[0]`, `y < raw[1]`.

| byte | content | evidence |
|---|---|---|
| +0 | terrain `& 0x0F`, `0x40` special flag, `0x80` river | `0x5700ff` (`== 10` is ocean, `0x57012c`); ROMFALL 146/146 cities on land |
| +1 | `0x01` unit, `0x02` city, `0x10` road, `0x20` railroad; `0x04`/`0x08`/`0x40` other improvements | ROMFALL: `0x01` on exactly the 423 unit tiles, `0x02` on exactly the 146 city tiles |
| +2 | top 3 bits: a site value (`0x57024c`, start placement) | meaning open |
| +3 | landmass id; the 10240-B blob is the landmass table (256 × 40 B, RAM `0x61bca8`) | `0x5701d1`; RAM table = save blob |
| +4 | per-civ visibility bits | `0x489b66` tests it against the human mask |
| +5 | fertility `& 0x0F`, owner `>> 4` (`0xF` = none) | `0x570390`/`0x570169`; ROMFALL 146/146 city tiles carry the city's owner |

How the road and rail bits were identified:
- Road `0x10` and railroad `0x20` were identified by network shape.
- **Road (ROMFALL):** 84 % of `0x10` tiles have one or two `0x10`
  neighbours. The `0x04`/`0x08` bits cluster instead.
- **Railroad (Warring States):** all 297 `0x20` tiles also carry `0x10`,
  and 99 % have one or two rail neighbours.
- Neither bit is oracle-checked.

What the old framing got right and wrong:
- **Terrain, river and special were right.** The 2-byte shift and the old
  `6t+4` + index `−1` cancel out: the old terrain equals byte +0 of the
  true tile on 8,880/8,880 ROMFALL tiles.
- **Road and rail were wrong.** The old "road/rail" byte at `6t+14` is the
  *next tile's visibility byte* (8,880/8,880). So the "3,497-tile road
  network" was the fog of civs 6 and 7. Real ROMFALL roads: 461; railroads: 0.

Consequences:
- The engine's road and rail flags change (FallRome 50-turn fingerprints
  regenerated; only the checksums moved).
- All six oracle battles still pass. Battle 2's defender stands on
  Grassland + river; the old decode said Forest, and both give ×1.5.

### RG-2 goody huts, oracle-checked (2026-11-04)

Huts are not stored; the seed and the tile decide them (`0x57093f`). A
tile holds a hut iff all of these hold:
- it is land;
- it is unowned (tile byte +5 `>> 4 == 0xF`);
- huts are enabled on its map (RAM `0x5f5ed6` bit; save location not
  found);
- with `a = (x+y)>>1` and `b = x − a`:
  `(a&3) + 4(b&3) == (seed + 13(b>>2) + 11(a>>2) + 8) & 31`.

The hash selects one of the 32 (a, b) positions in each 4 × 4 block, so
about 1 tile in 32. The pinned default world (seed `0x1357`) has 31 huts
on 975 land tiles.

**Oracle check** (pinned default world, human civ 4, settlers at (62,26)):
- The formula predicts exactly one hut visible to civ 4, at (63,25).
- Moving a settler there (RAM select + numpad-9) opened the "Village"
  dialog: *"You have discovered valuable metal deposits worth 100 gold."*
  The treasury went from 0 to 100.
- Moving the other settler to (61,25), predicted hut-free, gave no dialog
  and no gold.

**How a hut is taken:**
- *Any* unit entering a tile sets the tile's owner nibble to its civ:
  (61,25) `f0` → `40`.
- The owner stays after the unit leaves: (62,26) keeps owner 4.
- So a hut is gone once any civ's unit has stepped on it. There is no
  separate "taken" flag.

Engine (`MapState::hut_at`, `MoveOutcome::hut`) follows this.

**Not decoded:** the hut *outcome* (gold / tech / units / barbarians /
nothing) and its random draws. The engine reports the entry and applies
no effect (RG-11).

### Record counts: i16@698 = units, i16@700 = cities (2026-11-04)

The game block carries the table sizes:
- i16@698 = unit count: RAM `0x607666`, the loop bound of start placement
  and of the unit loops.
- i16@700 = city count.

Evidence:
- Both equal the counts the old name-chain scan derived, on every save it
  could frame: ROMFALL 710/146, the std-lab series 10/4, Ph_Auto2 38/10.
- They also frame a fresh turn-1 game with 7 units and 4 cities (Moscow,
  Kyoto, Beijing, Paris), which the chain scan could not anchor on. The
  cities match the starts of the same pins (fixture world pl2) as
  follows:
  - Moscow (43,41), Kyoto (2,12) and Beijing (30,24) stand exactly on the
    starts of civs 1, 2 and 5.
  - Paris (45,9) is one diamond step from civ 3's start (46,8); civ 3's
    settler had moved there before founding it (run record o1 lists it at
    (45,9)).
  - That save's own draw log is not committed; the match rests on the
    pl2 fixture, which uses the same pins (reviewer finding #71).

Both decoders now frame units (`40·N` after the 10240 blob) and cities
(`92·M` after the units) from these counts. Every city slot must hold a
NUL-padded name at +34 (the #49/#58 anti-fabrication gate).

Multi-map files (Midgard) did not frame until #331: the map count is
header `raw[7] + 1`, not `max(raw[3], 1)` (see §Multi-map framing (#331)).

### RG-2 start placement DECODED, oracle-exact (2026-11-04)

`engine::placement::place_starts` reproduces the original's start
placement draw for draw. Every CRT draw, call site and state, matches the
`randhook.py` log of three pinned worlds:

| world | CRT pin | draws | civs placed (tries) |
|---|---|---|---|
| pl2 | 0x5678 | 218 | 1 (6), 2 (10), 3 (1), 4 (53), 5 (8) |
| pl3 | 0x9999 | 214 | 3 (4), 4 (28), 5 (2), 6 (30), 7 (12) |
| pl4 | 0x2468 | 136 | 1 (13), 3 (8), 4 (4), 5 (7), 7 (5) |

Fixture: `docs/evidence/rg2-placement-fixture.txt`, derived by
`tools/oracle/placement_fixture.py`. It holds the setup, the CRT states,
the starts, and the 190 sampled tiles (not a map).

How the fixture was captured:
- `seeded_start.sh` with `DUMP_INTRO=1` dumps the tiles from RAM at
  "In the Beginning": after placement, before any AI move.
- The turn-1 save is not a pre-placement map. AI civs found cities on
  turn 1, which rewrites fertility and site bits around them.

The algorithm:
- **Civ loop** (`0x48c5ce`): one `rand() % 50`, then `0x488499(civ)` for
  civ 0..7. Civ 0 (barbarians) draws nothing.
- **Per civ 1..7** (`0x488499`):
  - 7 attitude draws, one per civ 1..7 (`rand()%80 + 10`, or toward a
    human civ `clamp(rand()%80 + 5·difficulty + 10, 10, 75)`);
  - for an AI civ, a tribe pick (`rand() % candidates`) and a `rand() % 3`;
  - for a civ in the civs-in-play mask (save @686), location tries.
- **A try:** `x = rand() % w2`, `y = rand() % h`; if x is odd, x −= 1; if
  y is odd, x += 1. With n = the try number, a try is rejected when:
  - the tile is ocean;
  - `site < 12 − n/32`, where site (`0x5703be`) = `+2 >> 5` if set, else
    `max(fertility, 8)` if fertility > 0, else 0;
  - `near < 16 − n/128`, where near = distance to the nearest placed
    settler (30 when none); also `near < 2` while n ≤ 2000, or `near < 1`;
  - `landmass[+2] < 32 − turn/16 − n/64`;
  - a hut (`0x57093f`) while n ≤ 2000;
  - the tile is occupied (`0x570599`).
- **After 2000 tries** an AI civ accepts any tile.
- **Distance** (`0x566dad`): with dx wrapped unless flat, `m = (dx+dy)>>1`;
  then `dy − ((m−dx+1)>>1)` if dy ≥ dx, else `dx − ((m−dy+1)>>1)`.
- **Huts** derive from the resource seed: `a=(x+y)>>1`, `b=x−a`; hut iff
  `(a&3) + 4(b&3) == (seed + 13(b>>2) + 11(a>>2) + 8) & 31`.

What the data checks:
- The oracle tries exercised the ocean, site, distance and landmass tests.
- Mutating the distance threshold, the `rand()%3` draw or the parity fix
  breaks the replay.
- The site and landmass constants (`0xc`, `0x20`) are binary constants
  the samples do not bracket: no try had site 9–11.
- The hut, occupancy and 2000-try branches, and the flat-world margin
  (`rand()%(w2−16)+8` when bit `0x8000` of `0x607638` is set and w2 > 80),
  are decoded but not exercised.
- Preset (Earth-map) starts are not modelled; their tables are −1 on
  random maps.

Two decodes from the same work:
- `0x607638 & 0x8000` = flat world. The distance wrap (`0x566b9e`) and the
  margin branch both test it.
- The tile record framing: see §Map tile framing FIXED.

Still open for RG-2 (2026-11-04 later: huts done, §RG-2 goody huts;
barbarians moved to RG-9):
- what the AI civs do on turn 1 (cities on their starts).

### RG-2 reproducible new-game starts: the four entropy inputs (2026-11-04)

**A new standard game is fully determined by four values, all writable
while the City Style dialog is open.** Two runs with the same four values
give the same turn-1 autosave; changing one changes the world. Run record:
`docs/evidence/rg2-seeded-start.txt`. Tool: `tools/oracle/seeded_start.sh`.

| Input | Where | Why it varied |
|---|---|---|
| NR LCG state | `0x5dd53c` | startup `exchange_state(GetTickCount())` |
| CRT `rand()` state | `0x5e2590` | startup `srand(GetTickCount())` |
| 5 world parameters | 5 × i32 at `0x5ceaa8` (each −1/0/1) | drawn `rand()%3 − 1` at `0x41223f`, **before** City Style, from the tick-seeded CRT |
| Map resource seed | u16 `0x6705a8` (save 29914) | `0x56fa66`: `GetTickCount() & 0x7fff`, during generation |

The map seed cannot be written in advance (generation overwrites it), so
the tool patches the 5-byte `call 0x41aee0` at `0x56fa6c` into
`mov eax, MAPSEED`.

Results:
- **Original Game:** o1 and o2 match in the front section, the map, and
  the cities/units block. They differ only in 15 tail bytes, which are
  serialized heap pointers (`0x02fbxxxx` vs `0x02f9xxxx`).
- **Fantasy Game:** pa1, pa2 and ss1 (ss1 made by the committed tool) are
  byte-identical, 192,851 B.
- **Controls:**
  - a different CRT value gives a different world and different starts;
  - a different MAPSEED changes the map and derived bytes, not the starts.
- The pre-pin parameters differed on every run (e.g. `(0,0,1,0,−1)` vs
  `(0,0,−1,1,0)`). That is why pinning NR and CRT alone failed on
  2026-11-03.

How it was found:
- `tools/oracle/randhook.py` hooks CRT `rand` and logs each draw's call
  site.
- Two runs with only NR and CRT pinned agree for 40 draws. At draw 40 one
  run makes an extra `rand()` at `0x405164`, guarded by
  `[0x5ceaac] + 1 > 0`, which is world parameter 2.
- Who draws during setup (`0x415b74`, the new-game function, and its
  callees), all from the CRT `rand`:
  - rivals: `rand()%5 + 2` when random;
  - barbarian level (`0x607659`): `rand()%2`/`%3` + difficulty-dependent
    offset;
  - the **civs-in-play mask** (`0x60765a` = human mask | 1, then one
    `rand()%8` bit per rival, retrying taken bits);
  - the map generator (`0x403xxx`–`0x409xxx`, called from `0x4174dd`);
  - start placement (`0x488499` per civ: `rand()%width`, `rand()%height`
    until valid).
- While a wizard dialog sits idle, neither generator moves (sampled at
  0.5 s for 10 s). Draw counts are not timing-driven.

**Correction to §RNG / seed state below:** save 684–689 =
`difficulty | barbarian level | civs-in-play mask | human mask | mask copy
(set at 0x48c65e) | rivals`. The "seed word" was the mask: `0x3f` = civs
0–5 for 4 rivals + human civ 4 (`0x10`), and S2f's `0xdb` decodes the
same way. It is not a seed.

Still open for RG-2 (engine side):
- ~~reproduce the placement algorithm~~ done: §RG-2 start placement;
- the map generator itself is RG-3 (our own generator, flagged);
- why the Original tail holds heap pointers (not game state; the T1-8
  writer should treat them as opaque).

### RG-2 new-game seeding: what reseeds, and a negative experiment (2026-11-03) — EXPLAINED 2026-11-04 (above)

Static (live `.text`, ToTPP build):
- **`0x41562b` seeds both generators from the clock**:
  `srand(GetTickCount())` (CRT, `0x4156dc`) and `exchange_state(GetTickCount())`
  (NR LCG, `0x4156ea`). `0x554a00` is an **XOR-swap**: it installs the
  argument as the new NR state and returns the old one. The only caller is
  `0x41a6f9`, in an init-style function (`0x41a68c`).
- **Local, deterministic reseeds** save the NR state, install a seed and
  restore it afterwards:
  - `0x445eb2`: seed = `(city x << 8) + city y + u16@0x6705a8`, per city.
  - `0x5602d3`: seed = `object[+0x100]`, restored at `0x560cc1`.
  These are not world-generation sources.
- `srand(time())` at `0x598423` (CRT, startup).

**Negative experiment** (scratch script driving the `lab_std.sh` wizard
flow; placement read from the live unit table):
1. At the City Style dialog, write NR := `0x1234` and CRT := `0x5678`.
2. Optionally patch `0x41562b` to `ret` through `/proc/<pid>/mem` (new
   `memspool.py` write fallback for read-only pages).
3. Finish the wizard.

Result: **two runs still produced different start positions**, with and
without the patch. Even the settings seed word differed (`0x103f` vs
`0x103b`). So pinning both known generators at City Style does not
determine the new game: entropy enters elsewhere (earlier wizard steps,
another tick read, or timing). RG-2 "same-seed oracle starts" needs that
source found first.

### RNG / seed state (T1-6 notes, 2026-11-02 night) — "seed word" CORRECTED 2026-11-04 (§RG-2 reproducible starts: it is the civs-in-play mask)

- **Save 684–689 is a byte-for-byte copy of a RAM globals block at
  `0x607658`**: `difficulty | 0x02 | seed-word | seed-word | rivals`
  (the seed word is `0x02XX`, i.e. one random byte + constant 02,
  duplicated). Verified live: in-world RAM at 0x607658 reads exactly the
  save's 684–689 bytes (S2f: `04 02 db 02 db 04`).
- The seed word is a **placeholder (`0x0200`) while the City Style dialog
  is open, set by the time the "In the Beginning" intro opens, and stable
  through world-gen into the save** (pre-gen vs post-gen RAM snapshots,
  runs S2d/S2f).
- **Patching it at City-Style gets overwritten by gen** (write 0x0237 →
  save came out 0x02db) — 0x60765a is a serialized MIRROR, not the live
  generator state. And two runs with the same final seed word (P1 vs S2f,
  both 0xdb) still produced different worlds → the 685–688 word is the
  classic combat/event-replay seed, NOT the world-gen state.
- **The game imports NO `rand`/`srand`/`time`**: exactly one
  `GetLocalTime` (call site 0x463369 — date-string formatting), one
  `GetSystemTime` (0x5b598a, adjacent to another GetLocalTime — a
  formatting pair), and three `GetTickCount` calls (0x58fc60/0x58fca5/
  0x592a66 — all inside ToTPP's own appended code, timing helpers).
  World-gen entropy therefore does NOT come from a time import in the
  original code — candidate sources: uninitialized memory, timer-driven
  UI event counts, or a hardware-derived value. This also explains how
  identical-answer rides can still diverge.
- LCG constant scan of `.text`: `214013/2531011` (MSVC rand) found only at
  **0x5b11f1** and `0x19660D` at **0x554a4f** — both in ToTPP's appended
  code region (its bundled msvcrt `rand`, e.g. for Lua `math.random`),
  NOT in the original game's code. The original RNG's constants are
  unknown — next step: disassemble the writer of the 0x607658 block (find
  code storing to 0x607658..0x60765d) and walk back to the generator.
- Exe layout notes for that hunt: `.text` 0x401000–0x5c3fde (original game
  code roughly below ~0x5a0000, ToTPP appended at the end), `.rdata`
  0x5c5000, `.data` 0x5cc000, `.idata` 0x691000, `totpp` section
  0x6b6000 holds the import table. Game runtime globals cluster at
  0x6076xx (between `.data` end and `.idata` — an unlisted block; code
  at 0x463322/0x46334a reads globals at 0x60764a/0x607652).
- **0x607658 is the global SETTINGS struct, not an RNG variable**: a
  store-site scan of `.text` finds hundreds of references (reads like
  `mov al, [0x60765b]`, writes like `mov [0x60765a], al`) scattered
  across the whole codebase — every subsystem touches the block, and the
  save serializes a copy of it at 684–689. So the 685–688 word is a
  *field of the settings struct* whose meaning (probably the game's
  combat-replay seed) cannot be inferred from the block alone. The true
  world-gen PRNG (which produced different worlds for identical
  settings) still has not been located; candidates remain uninitialized
  memory and a timer-driven event count. Next concrete step: trace the
  function that *initializes* the settings block on new-game start
  (write sites with immediate/zero stores) rather than reading it
  everywhere.

### Wizard reference (all items + defaults, vision-read)

- **Game-type list** (remembers last selection): 1 Original Game, 2 Science
  Fiction Game, 3 Fantasy Game, 4 Extended Original Game, 5 Begin the
  Midgard Scenario, 6 Begin a Scenario, 7 Load a Saved Game., 8 Play a Mod.
  The list WRAPS (Up from 1 → 8).
- **Start-mode menu** (after game-type, titled "The Test of Time"):
  Start a New Game (default) / Start on Pre-made World / Customize World.
- **Size of World**: Small 40×50 / Normal 50×80 / Large 75×120 (+ Custom
  button).
- **Difficulty Level**: Chieftain/Warlord/Prince/King/Emperor/Deity; the
  list wraps (5 Downs from Deity → Emperor — retro-explains C=4).
- **Level of Competition**: 7/6/5/4/3 Civilizations (+ Random); out-of-box
  default **7 Civilizations**.
- **Barbarian Activity**: Villages Only / Roving Bands / Restless Tribes
  (remembered default) / Raging Hordes (+ Random).
- **Game Rules**: Use Standard Rules (default) / Customize Rules.
- **Gender**: Male (default) / Female. **Tribe**: 21 tribes in 3 columns,
  Romans default. **Name**: Caesar. **City Style**: Bronze Age Monolith /
  Classical Forum (default) / Far East Pavilion / Medieval Castle.
- **Dialogs remember previous answers** across restarts (difficulty, size,
  competition, game-type all verified remembering). Never assume defaults —
  the remembered value IS your baseline; restore knobs changed by earlier
  variants before isolating a new one.
- **Arrow keys can be silently swallowed** when racing a dialog's opening
  (two early knob variants silently produced baseline settings). Reliable
  pattern: wait for the window TITLE → focus the NEW dialog HWND → keys
  ≥0.7 s apart → vision-verify the highlighted item → Return.
- **The new-game wizard chain**: game-type list → start-mode menu → Select
  Size of World → Select Difficulty Level → Select Level Of Competition →
  Select Level Of Barbarian Activity → Select Game Rules → Select Gender →
  Select Your Tribe → Please Enter Your Name → Select Your City Style →
  "In the Beginning" intro → Civ Tutorial popups → in-world (autosave
  written at world load). Plain Return confirms every dialog.

### Methodology

**Vision-model screen reading** (screenshots → PNG → a vision-capable model
reads dialogs literally) and **live memory access** (`tools/oracle/memspool.py`
— the game runs as a descendant of a spawner daemon, so `/proc` reads work;
snapshot/diff/scan commands). Both documented in `tools/oracle/README.md`.

## Files

| File | Produced by | What it shows |
|---|---|---|
| `rules-summary.json` | `totctl rules Rules.txt` | All 22 `@`-sections parsed; `@COSMIC` values, terrain/unit/government tables |
| `world-mp.png` / `world-mp.json` | `totctl map World.mp --rules Rules.txt` | ToT world map rendered to PNG (terrain-colored, voids black) |
| `world-mp-rivers.png` | `totctl map World.mp --scale 3` | River overlay (word bit `0x80`) — dendritic Earth river networks |
| `romfall-scnmap.png` | `totctl scnmap FallRome/ROMFALL.scn` | Embedded scenario map with river/road/railroad overlays |
| `anticchina-map.png` | `totctl map Scenario/china/AnticChina.MP` | ToTPP-era paired-slot `.MP` flavor: China with river networks + improvement flags |
| `romfall-walk.json` | `totctl save ROMFALL.scn` | Structural walk of a classic scenario (ToT 1.1, `0x0032`) |
| `warring-states-walk.json` | `totctl save "Warring States.scn"` | ToTPP-extended save (`0x0033`) walked: two 14-B/tile maps, classic units/cities (#331; this pristine scenario has no `LUAE` — the Lua tail framing appears in the deiYan/deiQin ladder rows) |
| `golden/warring-auto-walk.json`, `golden/warring-yan-walk.json`, `golden/warring-qin-walk.json` | `totctl save` on the 0x33 ladder | regression-protected turns 1/2/11 walks (T0-7) |
| `research.json` / `research-cost-vectors.txt` | `tools/research_check.py --emulate` | Per-civ research: original-x86 costs, existing saved increments/discoveries, asset-free cost vectors |
| `t1-4-finance.json` | `tools/finance_check.py` | Science/tax record replay: 146/146 FallRome, 10/10 standard cities; static original-binary operand checks |
| `crosscheck-mp.json` | `tools/crosscheck_mp.py` (runs both decoders) | Rust `tot-kit` vs Python probe: layout/dims/top-6 histogram must match |

## Findings (verified)

1. **`.MP` map format (ToT variant) — decoded.**
   8-byte header: `word width, word height, dword real_tile_count`; then
   `width×height` slots of **3 bytes**: `word` (little-endian) + 1 extra byte.
   - Terrain id = `word & 0x7F`; bit `0x80` = **river** *(corrected 2026-11-01,
     third session — initially mis-attributed to special resources; see
     finding 7 below for the proof)*
   - Void/non-existent tile = `extra & 0xF0` (marks Civ2's round-world voids)
   - `World.mp`: 150×120 = 18,000 slots; declared real-tile dword = 9,000,
     **counted non-void slots = 8,568** (both decoders agree — the 432-tile
     gap between dword and count is open), 90-byte tail

2. **The decode is provably correct — geography check.** Terrain histogram of real
   tiles: Ocean 5,633 (66%), Grassland 673, Plains 518, Forest 508, Tundra 279,
   Desert 273, Hills 210, Jungle 179, Glacier 143, Mountains 121, Swamp 31 — Earth's
   surface fractions. Mean-latitude per terrain: Glacier 0.081 and Tundra 0.144
   (polar), Forest 0.235 (boreal belt), Desert ~0.49 (mid-latitudes), Jungle 0.670
   (tropical). The rendered PNG is Earth with correct biomes.

3. **`Rules.txt` is fully machine-readable.** `@TERRAIN` rows 0–10 are the base
   terrains in id order (`Desert, Plains, Grassland, Forest, Hills, Mountains,
   Tundra, Glacier, Swamp, Jungle, Ocean`) — matching the MP bit decode exactly;
   subsequent rows are special-resource overlays.

4. **SAV/SCN structural walk works on real scenarios.** ROMFALL.scn (`0x0032`):
   turn 0; 7 civ name blocks decode — the walker extracts every NUL-run in
   each block (e.g. `Hengist`/`ief`/`Anglo-Saxons`/`Anglo-Saxon`: leader,
   an encoding-artifact fragment, plural and singular adjective); 56 techs
   pre-discovered; 10 wonders
   built, 1 destroyed; map header `[150, 120, 9000, 1, …]` consistent with the MP
   findings.

5. **ToTPP `0x33` saves keep the base layout at the front.** *Warring States.scn*
   walks successfully through settings + civ names ("Xiao", "Qin") at the same
   offsets as `0x32` — extension differences start later. (The `0x33` tail was
   decoded later the same day — see §T0-7.)

6. **The save-differ turns file sizes into semantics.** Two real autosaves 1.5 h
   apart: size delta exactly **−40 bytes = one ToT unit record** (a unit died or was
   disbanded); first changed region is offset 668–677 — precisely the `game` block
   where turn/year live. This is the oracle methodology of docs/plan.md working
   end-to-end on day one.

### T1-6 combat round formula DECODED and oracle-exact (2026-11-03, late night)

Artifact: [`t1-6-combat-oracle.json`](t1-6-combat-oracle.json) (six live
battles, all derived numbers). Replayed by `engine::combat` tests
`oracle_battle_1..6`.

- **Combat randomness is the MSVC CRT `rand()`, not `rand_int`.** VA
  `0x5b11d0` (`srand` `0x5b11b0`), state at VA **`0x5e2590`**:
  `x = x·214013 + 2531011`, return `(x >> 16) & 0x7fff` (the multiplier is
  built by a lea/shl chain; restated in a unit test). It has **269** static
  call sites, which is why the 58-site `rand_int` survey below found nothing
  combat-shaped. How it was found: `0x5dd53c` stayed at the seeded `0x1`
  through a whole battle, so `.data`+heap were snapshotted around an attack
  and every u32 tested for `after = step^n(before)`. Only `0x5e2590`
  matched (23 MSVC steps), and it is quiet when the game is idle.
- **Round loop** (inside the combat function `0x541425(attacker, dir,
  real)`, VA `0x543b3d..0x543c43`):
  `a = A>1 ? rand()%A : 0; d = D>1 ? rand()%D : 0; attacker wins iff a > d`
  (strict). The winner deals its firepower as damage (unit +0x0c). The loop
  runs while `hp·10 − damage > 0` for both sides. An optional defender
  re-roll (`[ebp-0xc8]`, set only in barbarian-attacker/difficulty
  branches) rolls a second pair and overturns an attacker win if `a2 < d2`.
  **Exactly one more `rand()` follows the last round**: the promotion roll
  (below). Draws per battle = 2·rounds + 1 (+2 per re-rolled round).
- **`real = 0` is the AI's odds probe.** It returns `min(A·8/(D+1), 0x400)` with no rolls and no partial-move scaling, after multiplying A and D by hit points left plus eight times firepower when option bit `0x10` is
  set, and 999 for an empty tile: §The odds mode. of the battle routine.
- **Attack strength** (`0x53f604`), fully decoded: `attack·8`, then `+= >>1`
  for veteran (attr `0x2000`) and again for attr bit `0x10` (meaning open).
  In the combat function: `A·min(moves_left, M)/M` with `M` = byte
  `@0x5f5eb8` (when `real`), and, when the defender is a barbarian, `×2` if
  the attacker's civ has wonder 6 (`0x444a61(civ, 6)`). The latter applies
  to every battle here (48 → 96, 16 → 32).
- **Defence strength** (`0x53f67a` + TOTPP.dll hooks), decoded for the
  land path and runtime-proven: `def·4·(terrain_def + river)` (ToTPP base
  hook `0x76c14f86` → terrain hook `0x76c14f23`: Rules @TERRAIN defence
  column in halves, plus the tile's river bit 7; air/sea defenders use it
  too when ToTPP's two options are on, which they are here, else a flat 2).
  Then a multiplier in halves (`0x65b49c`). It starts at 2. Fortified land
  unit (orders 2) → 3. Fortress tile (flags `&0x42 == 0x40`) vs a non-air
  attacker that doesn't negate walls → 4, *replacing* fortified. In a city
  with City Walls (improvement 8) **or** the defender civ owns wonder 6, vs
  a land attacker that doesn't negate walls → 6. Non-land defenders reset
  to 2. The ToTPP hooks store the configurable values 3/4/6 (read live from
  TOTPP.dll data). Veteran ×1.5 last. Observed D: 54 (vet def 3 on
  Grassland/Plains + river), **81 with the defender fortified** (battle 5,
  set via RAM, predicted statically before the fight), 24 (non-vet,
  Grassland, no river; battle 6).
- **Wonder 6** is FallRome's **Hadrianus' Wall** (Great Wall slot, in
  Eburacum, WRE): A ×2 vs barbarian defenders, barbarian A halved vs its
  owner, walls everywhere. It is why every WRE-vs-barbarian battle had A ×2,
  and why the Anglo-Saxon battle 6 did not.
- **The trailing draw is the promotion roll** (VA `0x544554`/`0x5445dc`):
  `r = rand() % (A+D)`. The winner is promoted if `r <=` the **loser's**
  strength (underdog wins promote more often), or always if the winner's
  civ has wonder 7 (FallRome: Warrior Culture, the Sun Tzu slot).
  Promotion (`0x53ff5e`) sets attr `0x2000` unless already veteran or
  one-shot (type flags bit 12). **Battle 6 predicted it**: seed `0x1008`
  chosen so a non-veteran defender wins and passes the roll, and the
  original set its attr `0 → 0x2000`.
- Unit-type flags (u32 at type +4) are the Rules flag string read right to
  left: bit 6 negates walls, bit 10 pikemen, bit 12 one-shot, bit 4
  can-attack-air.
- **All strength modifiers of the routine are implemented** (#815): §Real battles with every modifier.
- **Oracle proof, six battles, all bit-exact** (outcome, damage, round
  count, CRT end state). Battles 4–6 were **predictive**: we wrote the CRT
  seed (`0x12345678`, `0x0badf00d`, `0x1008`) and the engine's prediction
  matched the original's outcome and end state. In battles 3–6, A, D and
  individual rolls were **polled from the live combat stack frame** during
  the animation (the frame stays up for over a second), and the polled
  rolls sit at the predicted round positions.

**Turn-loop wiring facts** (decoded for `WorldState::attack`; acceptance
test `crates/engine/tests/combat_install.rs` replays battle 2 from the real
ROMFALL.scn + Rules: A 96, D 54, outcome, CRT end state and the dying unit
all equal the oracle):

- **Defender choice** (`0x53fa30`): walk the tile's stack list (game
  record +0x1a prev / +0x1c next, game indices; totctl i16@32/@34) and
  skip land units on an ocean tile. Rate each unit
  `defense_strength(unit, attacker)`, scaled by `hp_left/hp_max` when game
  flag `0x10` is set. Pikemen get +1. Vs an air attacker, AEGIS gets ×5
  (missile) or ×3, and a fighter-flag unit vs a fighter-flag attacker
  gets ×2. Ships in a city are halved, but ×2 vs air when the city lacks
  improvement 0x1b. The **last** unit with `rating >= best` defends.
  ROMFALL (22,30): list 689 → 510, and 510 defended battle 2, 689 battle
  3, which matches.
- **Game-flags word = save @652** (RAM `0x607638` aligns byte for byte with
  the save from 652 on; tot-kit called 652..667 "menu"). Bit `0x10`: damage
  persists. Without it the HP helper `0x568d3e` zeroes damage before use.
  ROMFALL `0x81bf`. Same alignment: **active unit = save @674**,
  **difficulty @684** (`0x607658`, used as `(diff+1)·A/4` for barbarian
  attacks), **human-players bitmask @687** (`0x60765b`; ROMFALL `0x02` =
  WRE). So @687 is not part of a "seed word".
- **The combat RNG is seeded from the wall clock**: `srand(time())` at VA
  `0x598423` (`0x5b5970` = GetLocalTime-based `time`), plus a second
  `srand` at `0x4156dc`. A save does not determine combat; the engine
  seeds `combat_rng` from its own seed.
- **`has_wonder(civ, w)`** (`0x444a61`): false when the wonder is obsolete.
  That is decided by `0x4449b0`: ANY civ 1..7 knows the obsoleting tech
  (ToTPP hook `0x76c2b575`). Otherwise the owner byte (+6) of city
  `wonders[w]` (save @906) is compared. Obsolescence is not modelled yet
  (no per-civ techs in the world state).
- **Attack cost**: the attacker stays on its tile and spends one movement
  point (battles 2–4: spent 0 → 15 = one FallRome point). The only
  observed case is 1-move units.
- **Civ-name block slots** (242 B @1250): leader @2, plural @26, adjective
  @50, 24 B each, NUL-terminated. All 7 ROMFALL plurals read clean and are
  exactly the names FallRome's Events.txt uses.
- **UNITKILLED semantics** from the game's own `Macro.txt`: "Attacker is
  the civilization that killed the unit, defender is the one who owned the
  unit". It fires whichever side initiated, unless `Defender Only` is
  given. `Battle::unitkilled_ctx` builds exactly that, and the acceptance
  test fires it against the real FallRome Events.txt.

**Unit-record corrections that fell out of this** (these supersede the
40-byte record notes elsewhere in this file; the framing itself is now
fixed in both walkers — §Record framing FIXED, which also covers cities):

- totctl/tot-kit frame each unit record **6 bytes late**. The true record
  starts at the units region start (ROMFALL 159438; the "34-byte preamble"
  is record 0 minus its first 6 bytes), with **x@0, y@2, z@4, attr u16@6,
  type@8, owner@9, moves spent@10, visibility@11, damage@12, last
  dir@13, orders@17, home@18, id u16@30**. In totctl offsets that is +6, so
  totctl's x@6/type@14/owner@15/id@36 are right *within its framing*, but
  its index is the game's index − 1 and its bytes 0..5 belong to the
  previous unit. The game's own index (the active-unit field) proves the
  true framing.
- **u8@16 (totctl framing) = moves spent, not a per-owner value.** It is
  in units of the byte `@0x5f5eb8`, which is **15 in FallRome** (Rules says
  road multiplier 3, so ToTPP aggregates movement multipliers). The panel
  shows "Moves: 0 12/15" for 3 spent. The "3 WRE / 15 ERE / 30 emperors"
  pattern is spent movement in the saved turn. This matters for T1-3: the
  engine's "thirds" equal the original only when that byte is 3.
- **Damage = true@12** (totctl u8@18), HP = Rules `h`·10. Dead units get
  x/y/z = −200 (killed attacker) or −100 (killed defender) and id 0. A lost
  defence killed **only the defender**; its stack-mates survived (FallRome,
  open field). *Corrected 2026-12-03 (#563, §Unit losses):* that is ToTPP's
  NoStackKills patch, enabled in the reference install's `TOTPP.ini`.
  Unpatched `civ2.bak` kills the whole stack there.
- attr bit `0x0100` is set on fortified/sentried units and keeps them out of
  the `W` rotation; orders `0xff` none / `1` fortifying / `2` fortified.

**Live addresses** (ToTPP relocates the unit and unit-type tables to the heap
and patches the `.text` immediates, so stock-exe disassembly shows different
addresses; read them from the live `.text`, as `tools/oracle/unitram.py`
does): units base = imm32@`0x5414de` − 9 (`0x19e0028` this run), types base
= imm32@`0x53f623` − 0xc (`0x76c5a430`; stride 40: +10 move, +12 att, +13
def, +14 hp·10, +15 fp, +16 cost, +17 hold, +18 role, +19 prereq). Cursor:
i32 y@`0x5f46f8`, x@`0x5f46fc`. Active unit: u16@`0x60764e` (in the RAM
copy of the game block; written by the game, not a selector). Map view
struct @`0x61fb34` (i16 centre x/y, then i32 left/top/right/bottom, then
tile px 64×32).

**Still open for T1-6**: the special cases listed as not implemented;
fortress/walls/palace/SDI need tile and city improvements in the world
state; wonder obsolescence needs per-civ techs; `Defender Only`. (The
stack-insertion point for moved units was open here until v0.24.0:
entering a tile puts a unit at the head of the stack, native-checked in
§Sea transport, #638.)

### T1-6 combat: still OPEN, and what has been ruled out (2026-11-03 night) — SUPERSEDED

*Superseded by §T1-6 combat round formula DECODED above. Kept for the record.
Two claims below were wrong: combat does **not** go through `rand_int` (it uses
the CRT `rand()` at 0x5b11d0), and `u8@16` is moves spent, not a per-owner value.
Navigation was not the blocker either: units are driven through RAM
(`tools/oracle/unitram.py`).*

The combat round formula is **not** decoded yet. Recorded so the next session
does not repeat the dead ends:

- All gameplay randomness funnels through `rand_int(lo, hi)` at VA `0x554aa0`
  (58 static call sites; the float draw `0x554a43` has no other caller, and
  `0x5dd53c` is touched only by the RNG functions and the context-swap sites).
  So combat *must* consume randomness through `rand_int` — but **none of the 58
  call sites passes combat-shaped bounds** (most are literal small ranges
  0..7 or one variable bound with `lo=0`). Either combat's rolls are among the
  variable-bound sites and the bounds are built by a helper we have not traced
  (candidates: `0x428fc5` `hi=[ebp-0x710]-1`; `0x51a1bc`
  `hi=ecx-table[eax*4+0x5f68bd]`; `0x53213f` `hi=ecx`), or there is a second
  RNG entry point reached by an indirect call.
- `0x5602d3` (the "combat context" function previously noted at 0x5602cf —
  which is actually the `pop esi` of the *previous* function) is a **UI/dialog
  builder**: it saves `0x5dd53c`, loads `[this+0x100]`, calls `0x55fb2c` with
  `0x5ddea8`, then issues a long run of `0x57de0c` control-creation calls. It
  is a good model of the context-swap pattern, not the combat math.
- `0x5dea8` stays all-zero in `.data`, so it is a scratch object, not a
  pre-seeded table.
- Unresolved prerequisite: the **unit record's HP field is not identified**.
  Of the 0x32 40-byte unit record (`totctl` proves the region arithmetic
  exactly: ROMFALL `159472 + 710*40 = 187872` = city block start), bytes
  16..35 are still open; `u8@16` looks like a per-owner value (3 for WRE, 15
  for ERE, 0 for most barbarians, 30 for emperors), **not** HP. Without HP the
  round-by-round outcome cannot be read back, which is why a save-diff around
  a single attack is the decisive experiment.
- The experiment is blocked only by **rig navigation** (see
  `tools/oracle/README.md` §Navigation, 2026-11-03): there is no reliable way
  yet to place the cursor on a known tile, and a session of blind clicking
  consumes every unit's orders. Once the view origin is readable from RAM, the
  plan is: seed `0x5dd53c=1`, save, press the attack direction, read the new
  state (draw count), save again, diff the two unit records — that yields both
  the HP field and the per-round outcome for a known roll sequence.

### T1-6 the whole RNG *API* decoded from the binary (2026-11-03 night)

Static decode of the four functions around VA 0x554a00 (`civ2.exe`, `objdump
-M intel`; `.text` VMA 0x401000 / file 0x400):

| VA | role | semantics |
|---|---|---|
| `0x554a00` | context exchange | `x ^= a; a ^= x; x ^= a` on `0x5dd53c` — i.e. store `a`, return the old value. The per-context swap primitive. |
| `0x554a43` | **the draw** | `state = state*0x19660d + 0x3c6ef35f`; returns a `double` `state / 4294967295.0` (`fild` of the 64-bit-zero-extended state over 0xFFFFFFFF) |
| `0x554aa0` | **`rand_int(lo, hi)`** | the only random function gameplay code calls (58 static call sites) |
| `0x5b4f70` | float→int | truncation (the `(int)` in `rand_int`) |

`rand_int(lo, hi)` in full:

```text
if lo == hi:            rnd(); return lo           # burns one draw anyway
if hi <  lo:            swap(lo, hi)
span = hi - lo
return lo + trunc( (state / 4294967295.0) * (span + 0.999999) )
```

`0.999999` is a `double` constant at VA **0x5c62f0** (`e9 0b 21 e7 fd ff ef 3f`),
read directly from `.rdata`. The range is **inclusive of `hi`**, and the
`lo == hi` case still consumes a draw — so every call is exactly one draw,
which is what makes draw-count parity checkable.

**Shipped**: `engine::rng::GameRng::next_between(lo, hi)` implements that
formula verbatim; `next_below(n)` is now `next_between(0, n-1)`, replacing the
previous multiply-shift *approximation* (the doc comment said so). Tests
restate the binary formula independently and check the degenerate-range draw
burn. Golden `run50` fingerprints regenerated for the (now exact) mapping.

### T1-6 PRNG RUNTIME-VERIFIED (2026-11-03 night) — the original generator is in the engine

- **Patch-and-prove, end to end**: writing `state = 1` into the live
  game's `0x5dd53c` and reading it later returned **0x0438e694 — exactly
  LCG step 9 from 1** (`x = x·1664525 + 1013904223 mod 2³²`). Game rolls
  flow through this recurrence and the post-roll state persists in the
  global (the earlier "survived unchanged" reading was a mid-swap
  restore leftover, not the live state).
- `engine::rng::OrigRng` now implements exactly this (with
  `set_state`/`state` for the original's save/swap/roll/restore context
  pattern); the unit test reproduces the oracle step-9 value. The
  placeholder MMIX LCG is gone (`Lcg64` is now an alias).
- Golden corpus regenerated for the semantic change (run50
  fingerprints) — all checks green.
- Still open for T1-6: which ctx (`ctx+0x100`) feeds combat vs turn
  processing, the per-action roll counts, and the combat round formula
  itself. **Correction (2026-11-03):** the function previously filed here as
  "combat at RVA 0x5602cf" is `0x5602d3` — a UI/dialog builder, and 0x5602cf
  is just the `pop esi` of the preceding function. It is a *model* of the
  save/swap/roll/restore pattern (load `[this+0x100]`, call `0x55fb2c` with
  `0x5ddea8`, then a long run of `0x57de0c` control creation), not the combat
  math. See §T1-6 combat: still OPEN for the current state of that hunt.

### T1-6 PRNG identified statically: Numerical-Recipes LCG at RVA 0x554a4f (2026-11-03 late)

- The exe contains **`state = state * 1664525 + 1013904223`** (Numerical
  Recipes constants, adjacent at file offsets 0x153e4f/0x153e56, RVA
  0x554a4f) operating on the global at **0x5dd53c**; the post-step value
  is used as a **float in [0,1)** (`fild; mov [ebp-0x1c],0x4f000000`
  trick at RVA 0x554a64-0x554a94).
- **0x5dd53c is a swap slot, not the turn RNG**: callers follow a
  save/swap/roll/restore pattern — save [0x5dd53c] to a local, load a
  per-context state from **[ctx+0x100]** into the global, roll, restore
  (RVA 0x5602ea load / 0x560cc2 restore). Only 9 references to
  0x5dd53c exist in .text.
- Runtime: writing state=1 into 0x5dd53c survived a full turn end
  unchanged, and no LCG^n(1) (n ≤ 200) appeared anywhere in low RAM —
  turn processing does not roll through the global; the live states are
  the per-context [ctx+0x100] fields. **Next hunt: identify the ctx
  struct (likely per-unit or the combat context) and the new-game
  seeding site; the save-serialized combat seed is one of those +0x100
  fields.**
- The setup seed (save 685-688) is constant across all 24 std-corpus
  saves (f510f502) — confirmed NOT the evolving state.

## T0-6 findings (2026-11-01, second probe session)

`totctl save` now walks deep into `0x32` saves. Verified on ROMFALL.scn, Va_Auto.SAV
and the ROMFALL_{ERE,HUN,VIS} variants:

1. **Section arithmetic closes exactly.** After the map header at 29,916:
   map data `13×9000+2 = 117,002` → blob `2×38×30 = 2,280` → `10,240` blob ends at
   **159,438**, which is precisely where ROMFALL's long zero run ends.
2. **`turn`/`year` proven.** Offset 668/670: ROMFALL turn 0 → Va_Auto2 turn 1 with
   year 5159 → 5164 (+5/turn for FallRome's 5-year turns); Warring States starts
   year −4000. The field is a turn counter — the *display* year ladder
   (Game.txt/initial settings) is still to be mapped.
3. **City block fully located.** 92-byte records, 16-byte name at record start;
   ROMFALL: **146 cities** (all named), Roma first, block [187,872, 201,304).
   One grid member, *Arsinoë* (Latin-1 `0xEB`), breaks ASCII-only scanning — the
   walker accepts Latin-1. Pre-name bytes belong to the previous record's tail
   (city-size-like shorts: Roma 29, Ravenna 8, Lambaesis 1 … per-field decode open).
4. **Unit section bounds & count via exact arithmetic.** Region between the 10,240
   blob and the city block: ROMFALL `28,434 = 34 + 40×710` and Va_Auto
   `28,474 = 34 + 40×711` (one more unit in-game — matches the autosave size delta).
   So: 34-byte preamble + N×40-byte records. The unit count is *not* in the preamble
   (only a state u16 at +30 changed: 2134 scenario vs 1 in-game).
5. **Unit field semantics remain open.** Records show x/y-like columns at bytes
   6–10 (values fit 150×120) and variant bytes at 14–19, but type/owner guesses did
   not validate — the next step is the in-game cheat screen and/or a
   move-one-unit save-diff pair. (Resolved by T0-6 — issue #3, closed.)
6. **Va_Auto saved at turn 0 with 711 units vs the scenario's 710** — consistent
   with a SCENARIOLOADED event creating a unit on load (Events.txt has
   CREATEUNIT-on-load logic); worth confirming via the events interpreter in T1-7.

## T0-11 findings (2026-11-01, third probe session)

1. **`.MP` word bit `0x80` is RIVER, not special-resource — correction.** Evidence:
   on `World.mp` the 246 bit-0x80 tiles are 100% on land (ocean specials would
   exist if these were specials), form chains up to 10 tiles (105 adjacent pairs
   vs ~60 expected for random isolated dots), and an ASCII render places them in
   dendritic networks matching Earth: a long southward chain in eastern North
   America (Mississippi system), clusters across Africa and Australia (Murray),
   one chain wrapping the x=0/x=149 seam. Special resources are **not stored in
   `.MP` at all** — they are RNG-placed per game (map tail likely holds seeds).
2. *(Framing and items 4–5 SUPERSEDED 2026-11-04, §Map tile framing FIXED:
   records start at `map_data + 7·area`, terrain is byte +0, road/rail are
   byte +1 `0x10`/`0x20`; the `6t+14` "road" bits were the next tile's
   visibility.)* **The embedded SCN/SAV map section is decoded (ROMFALL, `0x32`).** Per Mercator's
   ToC the per-map block is Visible Improvements (7 B/tile) + Map (6 B/tile) + 2.
   The stored grid is **dense**: `width = hdr0/2 × hdr1 = surface` tiles
   (ROMFALL 75×120 = 9,000; `hdr0` = 150 is the *display* width — ToT tiles
   span 2 display columns). **Byte-position correction (2026-11-02, review
   #35):** the 6-B-stride tile fields read cleanly at fixed phases —
   terrain|river|special byte at `map_base + 6t + 4`, road/rail bits at
   `map_base + 6t + 14`; the exact interleaving of the fields inside the
   section (and the role of the 2-byte values Mercator places after the
   maps) is open. The original "+2 before the tile blocks" note came from a
   mis-phased reader; the corrected phases reproduce every histogram below.
3. **Terrain byte: terrain = `&0x3F`, `0x40` = special resource, `0x80` =
   river.** ROMFALL terrain histogram under the `0x3F` mask: ocean
   2,838 (including 70 special-resource ocean tiles), plains 1,756 / forest
   1,448 / grass 1,050 / hills 870 / desert 800 … A `0x7F` mask
   mis-decodes those 70 special ocean tiles as a nonexistent terrain id 74
   (`0x40|10`) — fixed 2026-11-02. Rivers: 534 tiles.
4. **Improvements: road = bit `0x40`, railroad = bit `0x80` at
   `map_base + 6t + 14`.** Verified spatially on ROMFALL: 3,497 road tiles
   form a connected empire-wide network; 413 railroad tiles cluster densely
   in the Italy/Gaul core. Of the rail tiles, 128 carry the road bit too
   (rails DO set `0x40` when a road is also present) and 285 are rail-only.
   ASCII renders show the Mediterranean, Italy's boot and the road/rail
   networks in historically sensible places. Remaining bits
   (`0x02` base, `0x08/0x10/0x20` variants — irrigation/mine/farmland/fortress
   candidates) are open; oracle save-diffs will pin them.
5. **The 7 visibility bytes per tile show near-identical per-byte distributions**
   (~530 nonzero each on ROMFALL) — consistent with per-civ fog-of-war snapshots
   (7 civs); unproven, needs a fog-changing oracle pair.
6. **`totctl` UX (T0-11):** `CIVTOT_HOME` env resolves relative input paths and
   defaults `--rules`; `--scale` on renders; new `scnmap` subcommand renders the
   embedded scenario map with river/road/railroad overlays (artifacts:
   `romfall-scnmap.png`, `warring-states-scnmap.png` where applicable).

## T0-8 findings (2026-11-01/02, fourth probe session)

**`AnticChina.MP` (ToTPP-era `.MP` flavor) decoded** — artifact:
`anticchina-map.png` + `golden/anticchina-map.json`.

1. **Layout:** `u16 display_width=224, u16 height=250, u16 real=28000,
   u16 maps=1` + a 90-byte front blob (`44 ae 38 00 3f 00` + 84×`0xFF`) +
   `6 × real` tile bytes + `real` per-tile flag bytes. Exact:
   `196,098 = 98 + 7×28,000`.
2. **Per stored tile: 6 bytes = [data slot][pad slot].** Data slot = `u16`
   word + 1 extra byte — the extra byte takes exactly 8 values in 0x20
   steps: 0x00 (25,955) / 0x20 (657) / 0x40 (305) / 0x60 (215) / 0x80 (253)
   / 0xA0 (199) / 0xC0 (169) / 0xE0 (247); its low 5 bits are always 0 and
   its meaning is open. Pad slot = `u16` word + 1 extra byte: word 0x003F
   on 22,488 records, 0x0001 on 4,293, and 22 further values (mostly
   `0xXX3F`: 0x023F 340, 0x043F 166, 0x103F 153, 0x803F 133) on the
   remaining 1,219; extra byte: 0xF0 on 25,882, 0xFF on 1,219, high-bit
   variants of 0xF0 (0xF7 268, 0xFE 150, 0xFD 85, 0xFC 57, …), and 264
   records with a LOW high-nibble (0x10 82, 0x20 37, 0x40 30, 0x70 26,
   0x50 19, 0x60 19, 0x30 16, 0x00 6, plus two-digit oddities like
   0x77/0x37/0x47) — semantics open. Dominant
   combinations: (0x003F, 0xF0) 20,884 and (0x0001, 0xF0) 4,209. The stored
   grid is dense `112×250` (display width 224
   = 2× stored — the ToT half-tile display convention, matching the SCN map
   headers).
3. **Data word = terrain | flags**, unifying with the stock `.MP` word:
   terrain = `word & 0x3F` (Warring States' own `Rules.txt` uses ids > 10:
   Town, Nomad Settlement, Deep Desert…), special resource = `0x40`
   (2,008 tiles — coastal clustering, fish-type specials *are* stored in this
   flavor), river = `0x80` (3,454 tiles), improvement flag = `0x3000`
   (304 tiles, 43% river-adjacent; exact meaning open).
4. **Verified spatially:** the decoded 112×250 grid renders as China — the
   Yellow River and Yangtze `0x80`-river networks, ocean east, Himalaya
   mountain chains west, `0x3000` improvement clusters in the river valleys.
5. **Open:** pad-slot low bits, the per-tile flag byte (mostly 0; values 1
   [240×] and 2 [180×] observed — start-position candidates), the 90-byte
   front blob (mirrors the stock format's 90-byte *tail*).

## T0-6 findings (2026-11-02, fifth probe session — unit & city records decoded)

Controlled experiments over ROMFALL + its playable-civ variants (ERE/HUN/VIS)
+ the Va_Auto session pair closed the unit/city records:

1. **Unit record (40 B) field map, proven:**
   - `u16@6 = x`, `u16@8 = y` on the **logical** 150×120 grid
   - `u8@14 = unit type` — index into the scenario's `Rules.txt @UNITS`
     (ROMFALL's 39 distinct types map to sensible rosters: WRE/ERE Legion &
     Infantry, Hun Warrior, B. Warriors …)
   - `u8@15 = owner` — **civ 0 = barbarians, civs 1–7 = the players**
     (`civ_names[n-1]`), bit `0x10` = leader unit (the single owner-16 unit
     is *Pope Leo I*)
   - `u16@36 = unit id` — **re-assigned on every save** (ROMFALL_ERE differs
     from ROMFALL at bytes 36–37 of 709/710 unit records — per-save ids.
     Outside the unit section the two files differ in 324 more bytes:
     **292** in the city records (all 146 cities differ at bytes 52–53,
     2 B each — owner re-assigned to the ERE civ, the ERE save being a
     later game state) and **32** elsewhere (5 settings bytes: 674,
     679–681 = human civ 1→6, 687; 3 civ-block bytes; 2 unit-preamble
     bytes; 22 post-city bytes). Total 1,418 + 292 + 32 = 1,742
     differing bytes.
2. *(superseded by §Record framing FIXED — x/y are u16@0/@2 of a record
   that starts 34 B before the name)* **City record (92 B): `u16@58 = x`, `u16@60 = y`** (logical grid, same
   space as units). Tail shorts @86–91 measured, e.g. Roma (5, 5, 8) —
   **not** the city size: a size-like short sits in the two bytes
   immediately BEFORE each name (Roma 29 = its in-game size; see item 3 of
   the second session above), i.e. at the final short of the preceding
   92-B slot; the exact field boundary is open.
3. **The map geometry is settled.** The terrain grid stored in the map
   section is **75×120 dense** (`hdr0/2 × hdr1`); unit/city coordinates live
   on the **logical 150×120** grid. Mapping (proven by a unique alignment
   optimum): `sx = (x − (y&1))//2 − 1, sy = y` — diamond tiles spanning 2
   logical columns with 2 border columns at the west edge.
4. **Verification (measured per file by the walker — `garrisons_measured` /
   `city_terrain_measured` fields):**
   - 145/146 cities have a garrison unit on their exact tile (holds for
     ROMFALL, ROMFALL_ERE and Va_Auto alike);
   - under the diamond mapping, 141/145 cities sit on land, 0 on ocean
     (4 on desert — North-African cities), at the unique optimum dx=−1;
   - of 710 units, the **32 sea-domain units** (per the scenario's own
     `Rules.txt @UNITS`: Scan. Warship ×5, Roman Warship ×13, V. Warship
     ×7, Heavy Warship ×7) **all sit on ocean tiles** under the mapping,
     and all 678 remaining units sit off ocean — the domain check
     supports the mapping. (Independently re-verified with a raw decode
     in both round-2 reviews; a round-1 objection to this check used a
     wrong domain mapping — from the global instead of the scenario
     Rules.txt — and was withdrawn.)
5. **The Va_Auto/Va_Auto2 autosaves are from different play sessions** (the
   id ranges 2..711 vs 1452..2171 prove re-registration) — they are *not* a
   clean one-turn diff pair; true same-session pairs need the T0-10 oracle.

## T0-7 findings (2026-11-02, sixth session — 0x33 tail framing)

> **Superseded in part (#331).** The front does *not* end after one 13-B/tile
> map: 0x33 files carry `raw[7] + 1` maps of 14 B/tile + 2 (§ToTPP 0x33
> framing (#331)). The `LUAE`/`EVNT` tail findings below stand.

Materials: `deiQin.sav` (turn 11) / `deiYan.sav` (turn 2), Warring States.

1. **The `0x33` tail is framed by magics.** After the base-`0x32` front
   (which applies unchanged: map arithmetic `13×28,000+2`, header
   `[224, 250, 28000, 1, …]`, 10,240-blob ending at 411,214) comes the
   ToTPP extended state, then **`LUAE`** + the **serialized Lua state as
   plain readable text** (`return { ["tableTileCulture"] = { ["tile(18:4)"]
   = {…} … } … }`), ending with an **`EVNT` + 4-byte trailer** at EOF.
2. **The Lua blob is the scenario's persistent state**: deiQin carries
   5,477,281 bytes of it with 23,969 `tile(x:y)` entries (86% of the
   28,000-tile map) under tables like `tableTileCulture`/`cityTileWealth` —
   this is why Lua-scenario saves are megabytes.
3. **ToTPP writes plain `0x32` (no tail) for scenarios without Lua events** —
   verified via the T0-10 oracle on Midgard. So `0x33` ⇔ Lua/extension data
   present, which also scopes T1/T3 save writing.

## T0-7 findings (2026-11-02, seventh session — mid-region decoded)

> **Superseded (#331).** This decomposition started from the wrong front end
> (one 13-B/tile map, 411,214). With two 14-B/tile maps the blobs end at
> 831,216 and units/cities follow in the **classic** layout; the "different
> unit layout" below is that layout read one record plus 30 bytes off
> (its id@0 is the classic id@30, its x@10 the next record's x@0). Kept as
> history; the `ext033` walker was removed.

Materials: the four-file Warring States ladder — `Warring States.scn`
(pristine, turn 1), `Hu_Auto.SAV` (oracle rig autosave, turn 1),
`deiYan.sav` (turn 2), `deiQin.sav` (turn 11). All offsets relative to the
end of the base front (411,214 here):

| Range | Content |
|---|---|
| `[+0, +32+15×surface)` | extended per-tile arrays, mostly sparse; a dense **6 B/tile band** (168,960 B = 6×28,160 — 960 B beyond 6× the 28,000-tile surface; exact structure open) and a **10,240-B blob** sit inside; sub-layout open |
| `[+32+15×surface, …)` | **unit records, 40 B each, count-based** (no fixed cap written) |
| `+4 B` | interlude |
| next | **city records, 92 B each, count-based** (same record layout as 0x32: name@0, x u16@58, y u16@60) |
| `[city end, LUAE/EOF)` | fixed-size post-city block (~12.9 KB here; trade-route-like records + sequential u16 id lists; internal layout open) |

**The 0x33 unit record is a different layout from the 0x32 base record**:

- `@0 u16 id` — sequential, **re-assigned on every save** (proof: scn ids
  6527..7967 → Hu_Auto ids 10..1450, sequential from 10 with **17 records
  carrying id 0**; same 1,442 units, of which **1,352** sit at an (x,y)
  that occurs somewhere in the .scn after load+autosave);
- `@10/@12 s16 x/y` — **logical** grid coords (not the stored/diamond
  space); off-board units carry negative coords (−100…−700 observed:
  −200 deiQin, −700 deiYan/Hu_Auto);
- `@18 u8 type` — Rules.txt @UNITS index (190 rows in Warring States,
  values 0..188 observed);
- `@19 u8 owner` — 0=barbarians, 1..7 = civs (exactly 8 distinct values);
- `@28 u16` optional link, 0xffff = none (home city?);
- rest flags/counters (open).

**Decomposition** (walker `ext033`; the arithmetic is *descriptive* — the
post-city term is the leftover by construction — so validity rests on the
falsifiable structural checks in `ext033.checks`: the formula landmark
sits inside the measured block, city-0 name is printable, and no competing
92-B name grid exists
outside the walked one; corrupting a unit id flips them to FAIL):

```
deiQin   510821 = 419992 + 40*1647 + 4 + 92*132 + 12801
deiYan   501981 = 419992 + 40*1449 + 4 + 92*121 + 12893
scn      501513 = 419992 + 40*1442 + 4 + 92*119 + 12889
Hu_Auto  501513 = 419992 + 40*1442 + 4 + 92*119 + 12889
```

The unit-start formula `32+15×surface` is a *landmark* that lands one
record into the block: an id-0/f4-0 slot precedes the f4=2 bulk in all four
files (whether it belongs to the unit array or terminates the preceding
per-tile section is open). deiQin − deiYan = **+198 units (+7,920) + 11
city slots (+1,012) − 92 in the post-city block = +8,840 exactly**. The
turn-1→2 delta (+468) decomposes as +7 units, +2 city slots, +4 bytes in
post-city. The landmark formula held for all four files (one map);
re-verify on a second 0x33 map before trusting it generally.





## Hut mercenaries, metals and tribe additions (#79, partial)

`tools/huts_check.py` loads the user's unpatched executable into Unicorn
and executes three supplied-dispatch fragments, their original CRT calls
and the original building-bit callee (no replacement callees):

- `54bae5..54bd12`: mercenary candidates use **global** advance ownership
  for 11/64/55/42/17 and 34/35/39. Random draws precede later candidate
  overrides; preserving only the final unit would lose RNG parity.
  Modes 0/1 use classic candidates; mode 2 uses fantasy candidates and
  map-1/map-2 overrides. The engine currently runs the surface map only.
- `54b453..54b4d1`: 25/50/100 gold by the decoded difficulty rolls; double
  only when saved year >1000; the treasury addition wraps as original x86.
- `54af81..54b03c`: at year **>=1000**, size `rand()%4+1`, Temple always,
  Market/Granary/Library when subsequent `%2`/`%3`/`%4` is zero. Earlier
  years retain size 1 and do not consume these four draws.

The probe executes 1,000 contexts per fragment and commits 256 of each
in [hut-outcome-vectors.txt](hut-outcome-vectors.txt), with the next CRT
state. Rust compares every committed vector, including that state.
[hut-outcomes.json](hut-outcomes.json) records executable hash and scope.

The additional 128 cases execute complete `5703be` with real map-access
callees on invented tiles. The site value is tile +2 >>5 if nonzero;
otherwise fertility (+5 &15), raised to 8 when nonzero. A tribe needs
value >=12 (`54af24..54af3c`). MapState now retains these proven tile
fields and fingerprints them. Nearest-city lookup `435dd0` uses the
existing `566dad` distance, respects flat-world wrapping and excludes
empty city slots. Tribe creation calls `432810` directly (`54af76`):
it does not create or consume an explorer/settler unit.

The game-family byte is file @982 / RAM `607782`, following the saved
power order. Original loader `41924f` sets 0 for Original, `4192bf` sets
1 for SciFi, `41932f` sets 2 for Fantasy (the preceding path strings
identify these families); both reference saves carry 0. It is retained
and fingerprinted. Mode-specific non-surface outcomes are not exercised
by the engine yet.

Reproduce (optional Unicorn dependency installed outside the repo):

```sh
CIVTOT_HOME=... PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/huts_check.py --vectors /tmp/hut-vectors.txt
```

### Hut dispatch, nomads and barbarian ring (#79/#83)

The same probe now additionally executes 1,000 contexts each for selection
`54acbf..54adb7`, nomad redirects `54b09b..54b1ac`, barbarian gates
`54b520..54b704` and ring placement/type selection `54b704..54babd`.
Rust compares 256 selection, 128 nomad, 256 barbarian gate and 128 ring
vectors: [dispatch](hut-dispatch-vectors.txt),
[nomads](hut-nomad-vectors.txt), [gates](hut-barbarian-gate-vectors.txt),
[ring](hut-barbarian-vectors.txt). Selection and gate vectors compare the
next CRT state, including the conditional AI-assistance and turn-30/50/75
draws. Ring vectors compare every spawn request in order on invented
maps with blocked, rough, water and impassable neighbours, edge clipping
and east-west wrapping. The ring probe **records** `56a1c0` creation
requests assuming success and **skips** `467d19` redraw; other placement
and type helpers execute original bytes. It does not assert original
unit-record mutation or allocation-cap parity.

Selection keeps the original `%5` draw and human `%3` draw, then forces
tribe when the saved city count is nonzero, the landmass city cache is
zero and either the low-seven-bit flag test is zero or nearest-city
distance is >12. These caches are retained, not inferred from ownership:

| Saved field | Civ-block/file location | Original use/writer |
|---|---|---|
| leader-table index | civ i16 +14 | `54b1df` indexes a 60-byte leader row |
| landmass city-count bytes | civ +0x5d0, 256 bytes | `54ad4b`; statistics pass clears at `507437`, increments own land-city count at `5078e1` |
| landmass flags | civ +0x8d0, 256 bytes | `54ad6f` tests `&127`; surface refresh is proven in §Hut-facing landmass strategy flag lifecycle |
| power-reference byte | file @965 / RAM `607771` | barbarian assistance at `54b584` |
| per-civ power ranks | file @966..974 / RAM `607772` | rank comparison at `54b58b..54b59e` |

`SavedAiState` preserves and fingerprints all of these fields. They do
not yet refresh through a full original AI statistics pass; that is an
open sustained-play gate, alongside power refresh in #89.

Nomads redirect to gold when any civ owns advance 28; otherwise they
redirect to scrolls when unhomed settler-role units exceed saved city
count >>3. Surface nomad type is `INITIAL_SETTINGS[leader][1]`, loaded to
`606f81 +60*leader` by `413b95`, selected by `54b1df..54b1f6`. Without
that section the original initializes it to 0 (`413b02`). Scrolls now
exclude disabled advances and apply `4a2098`'s `CIVILIZE2`/`LEADERS2`
group restriction: group -1 passes, otherwise the leader's group byte
must be zero. Loader paths `415192` and `41526a` establish these inputs.
The integrated regression checks leader-dependent nomads and a disabled
scroll candidate. Original new-unit movement-spent byte is zero
(`56a594`), hence hut units receive their full Rules movement allowance.

Barbarian huts redirect to mercenaries near any city (<4), or before turn
50 with no city. For AI civs, a stronger referenced power rank can replace
the result with a tribe on `rand()%8 < difficulty`. Below barbarian level
3, nearby own-city/landmass checks can suppress the encounter in early
turns. Early surviving encounters spawn one unit; later rings step by
`clamp(4-city_count,1,4)`, starting at turn%8. Rough terrain (>2 movement)
chooses infantry; other valid land chooses cavalry. Types use global
advances 51/34 and the **Rules prerequisite of unit 22** (read via
`5f4a83`), with fantasy surface variants. The ring excludes occupied,
water, impassable and out-of-map tiles.

Reproduce all retained vectors:

```sh
CIVTOT_HOME=... PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/huts_check.py --vectors /tmp/hut-outcomes.txt \
  --dispatch-vectors /tmp/hut-dispatch.txt --nomad-vectors /tmp/hut-nomads.txt \
  --ring-vectors /tmp/hut-ring.txt --barbarian-gate-vectors /tmp/hut-gates.txt
```

Still open: complete same-seed hut-entry/state comparisons, runtime cache
refresh, non-surface scenario cases and turn-time barbarian arrivals
(#83). These checks do not close either issue by themselves.

## Original calendar and leader technology groups (v0.8 integration)

The round-close caller `470305..47034e` runs barbarian arrivals before
incrementing the turn, then computes/stores the year with `46da89`.
`tools/calendar_check.py` executes that complete routine and its real
clamp; [calendar.json](calendar.json) records the four original six-stage
tables at `5d4fa8`, executable hash, 2,068 executions and two saved-input
comparisons. Both reference dates match exactly: Original turn 43,
year -1900; FallRome turn 0, raw date 5159. The latter is a scenario date
with increment -5/start 5160, rather than a conventional AD year integer.
Rust compares all 324 retained [vectors](calendar-vectors.txt).

Difficulty is adjusted by flags +660 bit4 (-1) and bit8 (+1), then
`clamp(adjusted-1,0,3)` selects the table. Turn 0 and 1 both use the first
date; standard calendars skip year zero. With scenario flag 0x80 and
nonzero increment/start, the date is `turn*abs(increment)+start-1`.
The signed word file @672 / RAM `60764c` is the turn of the first spaceship launch (`0x551eb9`),
-1 before; from it on each turn adds one raw year. It is no limit (#875, §The end of a scenario).
Scenario increment/start are parameters i16@84/@86 (`5f5ea4`/`5f5ea6`).
This also identifies the research-cost tuple's second word: the original
cost routine uses calendar increment !=0 to skip catch-up adjustments.

World turn advancement now updates the date using these inputs, including
signed-word turn wrapping. Unlocated 0x33 scenario parameters are retained
as an unknown calendar and keep their date; no custom-calendar bytes are
guessed. This is a documented remaining decoder limit. (**Resolved by #331:**
the 0x33 block sits at the classic offset; §ToTPP 0x33 framing.)

`tools/tech_groups_check.py` executes both original group gates, 1,000
contexts, with 128 retained [vectors](tech-group-vectors.txt) and provenance
in [tech-groups.json](tech-groups.json). `4a2098` permits a hut advance
only for group -1 or a zero leader-group flag; `4a2111` excludes research
only when that flag is 2. Thus flag 1 blocks huts but permits research.
The shared engine lookup reads `CIVILIZE2` and the saved leader's
`LEADERS2` row; runtime research choices and hut scrolls apply their
respective gates. No replacement callees are used in these probes.

```sh
CIVTOT_HOME=... PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/calendar_check.py --vectors /tmp/calendar.txt
CIVTOT_HOME=... PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/tech_groups_check.py --vectors /tmp/tech-groups.txt
```

## The end of a scenario (#875)

[`scenario-deadline.json`](scenario-deadline.json), [`scenario-deadline-vectors.txt`](scenario-deadline-vectors.txt) and [`scenario-deadline-files.txt`](scenario-deadline-files.txt) retain 1,500 contexts and the 46 installed files, each through the loader's fragments, the briefing and the date test
`0x473e70` for the turns 0..700. Maximum Turns is i16@88 of the scenario parameters (`0x5f5ea8`), in files with flag 0x40 or 0x80; 0 is none. The briefing prints its date, or the number 2000; the game ends when the turn counter reaches it. Replayed by `native_scenario_deadline_vectors` and, on the
installed files, by `installed_scenarios_end_where_the_original_ends_them`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_deadline_check.py --report docs/evidence/scenario-deadline.json --vectors docs/evidence/scenario-deadline-vectors.txt --files docs/evidence/scenario-deadline-files.txt
```

### The deadline and the events of its turn (#890)

[`scenario-deadline-order.json`](scenario-deadline-order.json) and [`scenario-deadline-order-vectors.txt`](scenario-deadline-order-vectors.txt) retain 1,004 rounds of the main loop from `0x4743b8`: counter, date test, score, then the events of the new turn. Replayed by `native_scenario_deadline_order_vectors`; through a session by `the_deadline_is_seen_before_the_events_of_its_turn`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_deadline_order_check.py --report docs/evidence/scenario-deadline-order.json --vectors docs/evidence/scenario-deadline-order-vectors.txt
```

## A scenario's protagonist and objective thresholds (#888)

[`scenario-objectives.json`](scenario-objectives.json), [`scenario-objectives-vectors.txt`](scenario-objectives-vectors.txt) and [`scenario-objectives-files.txt`](scenario-objectives-files.txt) retain 1,500 contexts and the 46 installed files, each through the loader's fragments and the whole score `0x486a80` for eight civs.
The scenario parameters hold the protagonist (i16@90, 0 for none) and the thresholds of decisive victory (@92), marginal victory (@94), marginal defeat (@96) and decisive defeat (@98). They decide only with bit 2 of the option word @0. The unpatched original does not count major objectives (city byte +9, `0x10`); ToTPP does.
Replayed by `native_scenario_objectives_vectors` and, on the installed files, by `installed_files_keep_their_objectives`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_objectives_check.py --report docs/evidence/scenario-objectives.json --vectors docs/evidence/scenario-objectives-vectors.txt --files docs/evidence/scenario-objectives-files.txt
```

## Live hut-entry parity and unit allocation (#79, v0.8)

[Eight controlled live entries](huts-live.json) compare the actual engine
WorldState dispatcher with the running ToTPP oracle: gold 50, mercenary
Horsemen, advance 65, a late size-3 tribe with Temple/Granary, Settlers
nomads, a barbarian Horseman, an empty encounter, and a landmass-forced
size-1 tribe. Every gameplay CRT draw count/state matches, as do the
resulting treasury/knowledge and created-unit slot/type/location/home/
veteran/movement and tribe population/improvements. The retained
[plain vectors](huts-live-vectors.txt) run in `huts_install.rs` against
the user's reference save/Rules. Each case reloads that save before the
listed RAM-controlled inputs; executable/save/Rules hashes are retained.

The live probe `tools/oracle/hut_entry.py` pins CRT at hut entry and
records callers/pre-draw states through exit. It separates three
**presentation** callers (`55852f`, `581d96`, `582b9b`) into their own CRT
state while executing the original rand routine. The first two render
reward windows; `582b72..582bbc` generates a nonzero UI object token at
object+0x408. A gold entry otherwise consumes 176 additional presentation
draws. This controlled stream is necessary for a reproducible headless
comparison; there is no claim of matching the UI's random progression.
All hooks/cave bytes are restored in finally. The oracle README gives
entry/collection commands and the explicit patch controls.

The captures also establish creation details missed by the earlier port:
new units reuse deleted **slots**, appear at the stack **head** (mercenary
slot 34: prev=-1/next=9; explorer 9: prev=34/next=-1), and start with zero
movement spent. The human mercenary inherits nearest city 5 as home;
nomads explicitly clear home. Constructor `56a51d..56a579` uses the nearest
city (of any civ) and retains it only if owned by the recipient. The hut's
AI/non-displayed path clears home at `54bd93`; the headless engine uses
the preserved human mechanics mask for this distinction.

`tools/allocation_check.py` executes the original first-free/capacity
fragment in 124 contexts, including 2,040/2,048 slot limits and the 1,948
military-count boundary. It stops before allocation UI/initialization.
[unit-slot-vectors.txt](unit-slot-vectors.txt) compare those decisions;
alive identities in the probe exceed 16 bits. Original `56a45c` and load
writer `45f0d7` store **dwords** at unit+30 and city+86; four retained
[identity write cases](unit-allocation.json), including 65,536 and
0xfffffffe, correct the old u16 accessor claims. The loader (`45f03b..e4`)
renumbers alive identities on each load. The engine preserves imported
identities and uses a fingerprinted monotonic counter for its own units;
it does not compare those transient numeric IDs across oracle loads.
Production/events/huts share slot allocation. Blocked engine production
retains its completed box/population; full original capacity-failure city
behavior is not established by the allocation-only fragment.

Still open for sustained campaigns: updating the saved AI statistics/
landmass caches, turn-time barbarian arrivals (#83), and broader city-turn
parity (#13). The live surface entry checks do not assert non-surface
scenario behavior.

## Reproduce

```bash
G=/mnt/d/games/CIVTOT   # or export CIVTOT_HOME=...
python3 tools/totctl.py rules  $G/Rules.txt -o /tmp/rules.json
python3 tools/totctl.py map    $G/World.mp --rules $G/Rules.txt \
        -o /tmp/world.png --json /tmp/world.json
python3 tools/totctl.py save   $G/FallRome/ROMFALL.scn -o /tmp/walk.json
python3 tools/totctl.py diff   $G/Scenario/FallRome/T4PAIR_A.SAV \
                                $G/Scenario/FallRome/T4PAIR_B.SAV -o /tmp/diff.json
```


### Round-end barbarian arrival phase (#83, partial)

`engine::barbarians` ports original `0x46e6cd..0x46f6a2`; the round-close
caller at `0x470314` invokes it before advancing the turn (except turn zero).
`tools/barbarians_check.py` executes that original routine, CRT and map/city
helpers in Unicorn. It substitutes successful allocation records at `0x56a1c0`,
passenger sentry at `0x5692f7`, ship stack reordering at `0x569c88`, and UI string,
notification and redraw calls. Notification suppression uses the original
`0x6031b8` gate. This is request/state parity at those boundaries, **not** a
full original turn, real capacity-failure or sustained live-game comparison.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/barbarians_check.py --gold /tmp/barbarians.json \
  --vectors /tmp/barbarian-vectors.txt
cmp docs/evidence/barbarians.json /tmp/barbarians.json
cmp docs/evidence/barbarian-vectors.txt /tmp/barbarian-vectors.txt
cargo test -p engine --lib barbarians
```

[barbarians.json](barbarians.json) records provenance and counts;
[barbarian-vectors.txt](barbarian-vectors.txt) retains 1,024 derived synthetic
contexts, 123 with arrivals (734 requested units), on 64×48 land, water and
mixed maps. Rust compares every request's type, coordinates, sentry order and
veteran flag plus the final CRT state. Cases vary difficulty, level, turn,
family, flat/wrapped maps, technology masks, human mask, city size, treasury,
population cache, government and original owner.

Notable literal behavior: the city lottery advances to the slot *after* the
selected surface slot before checking it; land x offsets are `2*(rand()%13)-6`;
level 1/2 group-size cases fall through to the level 3 size assignment. Sea
search exhaustion aborts the entire phase after the 1,001st pair of draws.
Sea passengers are sentried and the ship has a 50% veteran roll; land groups
include a Diplomat before the raiders. Runtime per-civ population is the saved
signed word at civ +116 (`0x53ae5e`, denominator cache+1); the sea size gate uses
landmass table word +4 (corrected by §Sustained live barbarian arrivals).
Runtime city statistics and 64 sustained live phases are now checked below;
non-surface arrivals are not represented by this engine map.


### Runtime city statistics and power ranking (#79/#83/#89)

The native per-civ statistics pass is `0x505df1`, called at `0x472756` for
human and AI slots alike, after its city processing call (`0x470b69` →
`0x4cb01d`). Its own-city cache slice filters deleted records, invalid
coordinates, and foreign owners (`0x507491..0x50754c`), increments the city
count and signed population cache (`0x507794..0x5077ee`), then counts each
non-ocean city's landmass (`0x507845..0x507908`). Counts wrap as a byte;
population wraps as a signed word. `engine::statistics` refreshes these
fields after the engine's city processing. Hut-facing surface landmass flags
now refresh too (§Hut-facing landmass strategy flag lifecycle); the complete
original per-civ city/movement phase schedule is not claimed.

`tools/statistics_check.py` executes the admitted-city slice and its real
landmass helper. [city-statistics.json](city-statistics.json) and
[city-statistics-vectors.txt](city-statistics-vectors.txt) retain 128 cases,
including ocean exclusion, landmass 0/255, and 260 cities causing byte-count
and signed-population wrapping. The Rust test also checks deleted/invalid
records against the enclosing original filters. Non-surface city populations
are counted, but their landmass is unavailable to the surface-only model.

`engine::power` ports `0x46de84..0x46e354`. Standard score is acquired
advances×3 + cached population×8 + (treasury arithmetic-shift-right 5).
The original computes a unit-strength sum but does not add it to the score.
Scenario flag bit 2 instead scores twice the objective-city count, adding
wonders if bit 4 is also set. Objective is city flag `0x04000000`; the scenario
flags are word +0 of the already-proven scenario parameter block (same base
as calendar/research fields). For unlocated 0x33 tails (none since #331), score refresh waits
rather than guessing scenario behavior. The alive mask is saved byte @686,
the byte read at `0x46dea8` (RAM `0x60765a`). It remains the original saved
mask; complete civ elimination/revival behavior is not yet implemented.

The pass ranks all seven player slots including inactive zero-score slots,
resolving ties in favor of the lower civ number for the stronger position.
It writes only live slots into the order table, then finds strongest/weakest
human **rank indices**, stored in game bytes @964/@965. Consumers use these
bytes literally even where they subsequently index civ data. Refresh runs
after barbarian arrivals and before advancing the turn, except on turn zero,
as the round-close caller `0x47030e..0x470337` does. Its later diplomacy/war
adjustments are excluded.

[power.json](power.json), [power-vectors.txt](power-vectors.txt), and
[power-saved-vectors.txt](power-saved-vectors.txt) record 256 native synthetic
executions and recomputation from `Original/Ph_Auto2.SAV` and
`FallRome/ROMFALL.scn`. The latter loads the actual civ/game/city/scenario
inputs internally; no original records are emitted. Rust checks scores,
ranks, order and both reference bytes. These are native recomputations,
not assertions that all saved caches are fresh.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/statistics_check.py --gold /tmp/city-statistics.json \
  --vectors /tmp/city-statistics-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/power_check.py --gold /tmp/power.json \
  --vectors /tmp/power-vectors.txt --saved-vectors /tmp/power-saved-vectors.txt
cmp docs/evidence/city-statistics.json /tmp/city-statistics.json
cmp docs/evidence/city-statistics-vectors.txt /tmp/city-statistics-vectors.txt
cmp docs/evidence/power.json /tmp/power.json
cmp docs/evidence/power-vectors.txt /tmp/power-vectors.txt
cmp docs/evidence/power-saved-vectors.txt /tmp/power-saved-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT cargo test -p engine --test power_install
```


### Wonder one-off effects and remembered world state (#88)

`engine::wonders` now implements Leonardo (14), Eiffel Tower (20), Manhattan (23)
and surface Apollo (25), in addition to Darwin. `tools/leonardo_check.py`
executes original `0x49d4f9` including active-wonder/expiry/knowledge tests
and the entire candidate scan, suppressing only redraw and selecting AI
inputs (so upgrade notification branches are absent). [leonardo.json](leonardo.json)
and [leonardo-vectors.txt](leonardo-vectors.txt) retain 256 synthetic cases,
106 with a changed type. Cases include deleted/foreign units, unavailable
wonders, knowledge, civilization masks, candidate roles/costs, damaged and
veteran units. Sixteen unit types vary; remaining native slots are unavailable.

The original chooses the **last** qualifying type, with prerequisite equal
to the known obsoleting advance, equal role, and cost at least the old cost.
For role 1, a weaker defence than slot 7 plus knowledge of advance 35 forces
that obsoleting advance. An upgrade clears veteran, preserves damage and
leaves the original spent-move byte untouched. Rust preserves spent moves
within its remaining-movement representation (already-overdrawn imported
moves are clamped by that existing model). Completion and Rules-aware
research/hut grants invoke this path; the raw `grant_advance` API remains
bookkeeping-only. Capture-triggered upgrades await the city capture path.

The unit civilization mask is @UNITS_ADVANCED field 0: the loader at
`0x4138a7` selects that section; `0x4138e5` defaults +20 to 255 when absent;
`0x413993..0x41399e` parses/stores its binary field. `0x486960` converts the
binary token, and the upgrade routine tests the civ bit at `0x49d65d`.
Rust's native-vector tests parse each synthetic mask through this Rules field.
Obsolete production also tests the mask before selecting its successor.

`tools/diplomatic_wonders_check.py` executes full Eiffel Tower `0x4c6121` and
Manhattan `0x4c8ddf..0x4c8f7d`, with the existing notification-suppression
flag. [diplomatic-wonders.json](diplomatic-wonders.json) and
[diplomatic-wonder-vectors.txt](diplomatic-wonder-vectors.txt) retain 256 cases.
Eiffel Tower acts once (civ flags +0, bit 16): halves its civ's byte +38,
subtracts 25 from other civs' attitudes toward it (clamped 0..100), and
clears their treaty bit 16. Attitudes are civ bytes +72..80, read/set by
`0x4546ae`/`0x4546dc`. Manhattan replaces **all seven** player bytes +38 with
`min(6, ceil(old/2))`, including inactive slots. Flags, reputation byte +38,
and attitudes are now retained/fingerprinted; these checks prove their
mutations, not a complete diplomacy model or government-selection interface.

`tools/apollo_check.py` executes `0x4c8fcf..0x4c91d7` with **no replacement
callees**, stopping before completion UI. [apollo.json](apollo.json) and
[apollo-vectors.txt](apollo-vectors.txt) retain 32 synthetic 8×4 surface maps.
Every tile's visibility becomes 255, all seven civs' remembered-improvement
bytes receive tile byte +1, and each live city gets knowledge mask 255 and
its current size in all eight remembered-size slots. Dead city slots remain
unchanged. Rust compares all these fields. It retains city byte +14 and
sizes +15..23; creation initializes global knowledge only when the Apollo
table entry is nonnegative (`0x432b4f..0x432ba9`).

This also identifies the formerly unnamed 7 B/tile save block: seven
remembered-improvement arrays in civ 1..7 order. The original file loop
`0x56fbb6..0x56fc07` transfers each civ array, one byte per tile, before the
6-B tile-record block. `0x57008f` indexes its per-civ pointer plus tile index;
Apollo uses that real accessor through `0x571819`. Boot retains these arrays
and fingerprints them. General movement-time updates of remembered city/map
state and non-surface maps remain separate work; this is not fog-of-war UI
parity or full completion-dialog parity.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/leonardo_check.py --gold /tmp/leonardo.json --vectors /tmp/leonardo-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/diplomatic_wonders_check.py --gold /tmp/diplomatic-wonders.json \
  --vectors /tmp/diplomatic-wonder-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/apollo_check.py --gold /tmp/apollo.json --vectors /tmp/apollo-vectors.txt
cmp docs/evidence/leonardo.json /tmp/leonardo.json
cmp docs/evidence/leonardo-vectors.txt /tmp/leonardo-vectors.txt
cmp docs/evidence/diplomatic-wonders.json /tmp/diplomatic-wonders.json
cmp docs/evidence/diplomatic-wonder-vectors.txt /tmp/diplomatic-wonder-vectors.txt
cmp docs/evidence/apollo.json /tmp/apollo.json
cmp docs/evidence/apollo-vectors.txt /tmp/apollo-vectors.txt
cargo test -p engine --lib wonders
```


### Native growth preparation (#13)

The former `engine::cities::CityEcon` was an observed-series approximation,
not the original growth algorithm. `engine::growth` holds independently checked
preparation arithmetic and is now integrated by `run_city_phase`/`run_turn`.
The controlled comparisons below do not close #13's live-save acceptance gate.

`tools/growth_check.py` executes food-row routine `0x4c19e0` (including its
original clamp) and positive-box growth `0x4c5cdb` through explicit stops
before UI/worker assignment. Its growth-limit helper `0x434ce5`, building
lookup and Pyramids ownership/expiry helpers run from original bytes, without
replacement callees. [city-growth.json](city-growth.json),
[food-row-vectors.txt](food-row-vectors.txt), and
[city-growth-vectors.txt](city-growth-vectors.txt) retain 1,024 cases each.
Rust compares row results, growth thresholds, granary/Pyramids storage and
Aqueduct/Sewer blocking with the original results.

Confirmed ordering: `0x4cb15d` prepares growth using the **starting** food box,
then `0x4cb17d` refreshes city totals/workers; `0x4cb1da..0x4cb23d` collects
food and charges citizens and homed settlers. This explains why the observed
series appeared to carry the current surplus after growth. The original
threshold is starting box >= `(size+1)*civ_food_rows`, not the old approximation
of adding food then comparing against `(cosmic_rows-1)*(size+1)`. AI food rows
follow the shield-row arithmetic, except the late adjustment begins at
**turn >200** (shield rows use >=200). Government >2 selects the high settler
food cost. Standard-game lab difficulty is 4, so its early AI rows are 9;
that must not be generalized to every civ or game.

An allowed growth increments size and resets the box to zero, or to
`(new_size+1)*floor(raw_cosmic_rows/2)` with Granary (improvement 3) or active
Pyramids (wonder 0). Aqueduct (9) and Sewer (23) checks use the pre-growth
size against the respective cosmic limits; a blocked growth rolls back size
**after** resetting storage. Negative food boxes use a separate original
starvation path and must not be clamped away before its next processing.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/growth_check.py --gold /tmp/city-growth.json \
  --rows-vectors /tmp/food-row-vectors.txt --growth-vectors /tmp/city-growth-vectors.txt
cmp docs/evidence/city-growth.json /tmp/city-growth.json
cmp docs/evidence/food-row-vectors.txt /tmp/food-row-vectors.txt
cmp docs/evidence/city-growth-vectors.txt /tmp/city-growth-vectors.txt
cargo test -p engine --lib growth::tests
```


### Native workers and combined city totals (#13/#84/#85/#86)

`engine::workers` implements original allocation `0x4c2c14`, with unavailable
radius slots supplied separately. [workers.json](workers.json) and
[worker-vectors.txt](worker-vectors.txt) cover 1,024 native executions: worker
preservation/reselection, food preference, weighted remaining choices, surplus
citizens, flags and signed food-debt normalization. Only `0x4c22a7` tile-yield
calls are replaced with supplied synthetic triples. Scoring divides by current
city totals before multiplying candidate yields. The center is not collected
twice when it was preserved; the original temporary array aliases its center
marker. Packed specialist normalization (`0x4c34b6`) preserves existing types,
fills free zero-type slots with entertainers and clears unused trailing slots.

[worker-availability.json](worker-availability.json) and its
[vectors](worker-availability-vectors.txt) cover all 156 saved cities using
original radius/overlap routines `0x4c109f` and `0x4c13fe..0x4c1710`, with no
replacement callees. Visibility, hostile stacks, city markers and neighboring
cities' worked tiles all affect availability. [tile-yields.json](tile-yields.json)
and [tile-yield-vectors.txt](tile-yield-vectors.txt) cover 3,276 original per-radius
food/shield/trade triples, all matching `WorldState::tile_yield`. The original
also disagrees with two stored FallRome food values; saved caches alone do not
prove an arithmetic bug.

A tile is another city's only when `& 0xC2 == 0x02` and it has an owner (`0x57042e`): citizens work airbases and transporters (`tools/worked_tiles_check.py`, 400 radii,
`worked-tiles-vectors.txt`, #813).

[city-totals.json](city-totals.json) and
[city-total-vectors.txt](city-total-vectors.txt) execute radius, capital,
support, allocation (auto mode), food routes, specialists, trade, finance and
happiness in native city-index order. All callees execute original bytes.
Rust matches all 14 fields for 312 recomputations: 156 fixed workers and 156
automatically assigned workers, across standard and FallRome inputs. This
includes all 156 fixed-worker shield totals: Aventicum recomputes to 5 shields
in both implementations, while its stored cache is 6. Two food differences
required the native `0x4c506e` transfers: each outgoing negative-commodity route
costs one food; each incoming one adds one food, independently of ownership.
No claim is made for growth, collection into boxes, production, treasury,
full-turn ordering or 50-turn parity. Worker helpers are now called through `run_city_phase` by `run_turn`.

```sh
# The external Unicorn dependency is documented above; original bytes remain local.
export CIVTOT_HOME=/mnt/d/games/CIVTOT
export PYTHONPATH=/tmp/totengine-research-deps
python3 tools/workers_check.py --gold /tmp/workers.json --vectors /tmp/worker-vectors.txt
python3 tools/availability_check.py --gold /tmp/worker-availability.json --vectors /tmp/worker-availability-vectors.txt
python3 tools/yields_check.py --gold /tmp/tile-yields.json --vectors /tmp/tile-yield-vectors.txt
python3 tools/city_totals_check.py --gold /tmp/city-totals.json --vectors /tmp/city-total-vectors.txt
# Compare each report/vector pair with its corresponding docs/evidence artifact.
cargo test -p engine --lib workers::tests
cargo test -p engine --test workers_install --test yields_install --test city_totals_install
```


### Native starvation decisions (#13)

[city-starvation.json](city-starvation.json) and
[city-starvation-vectors.txt](city-starvation-vectors.txt) retain 1,024 executions
of the negative-box branch `0x4c59b9..0x4c5c97`. The first live role-5 unit
homed in the city is selected in slot order, without an additional owner check.
If the outgoing-food count is positive, the city cancels every negative-commodity
route to the selected partner instead of losing a settler or population.
The selected partner is the last outgoing-food partner from `0x4c506e`.
Route deletion `0x433444` executes unchanged, compacts live slots without
clearing the tail and sets the refresh marker `0x20000`.

Otherwise, a homed settler is removed if the city belongs to a human-mask civ
or its known-to mask intersects that mask. An AI city unknown to humans retains
the settler and population. With no homed settler, population decreases by one
and zero requests city destruction. Non-destroyed cities reset food storage to
zero. The vectors cover 127 unit-removal requests and nine destruction requests.
`engine::growth` matches these decisions and route compaction.

The check skips notification-string setup, records the unit-removal helper
boundary without executing it and stops before city destruction. It supplies
the preceding totals pass's outgoing-food globals, including deliberately
inconsistent combinations to distinguish the branch inputs. It does not prove
unit/city destruction side effects, full turns or live-game parity. The turn loop now uses these decisions through `run_city_phase`.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/starvation_check.py --gold /tmp/city-starvation.json \
  --vectors /tmp/city-starvation-vectors.txt
cmp docs/evidence/city-starvation.json /tmp/city-starvation.json
cmp docs/evidence/city-starvation-vectors.txt /tmp/city-starvation-vectors.txt
cargo test -p engine --lib growth::tests
```


### Controlled 50-turn city-phase sequence (#13)

`tools/city_phase_check.py` executes the full original `0x4cb01d` city routine
for 50 consecutive city rounds, retaining its gameplay callees. It starts from
the standard reference world's terrain, city positions and governments, with
explicit controls: human mask 255, difficulty 0, all cities reset to size one,
empty food boxes, only their saved Palace retained, center-only workers,
Capitalization, 100% taxes and all units unhomed. The original produces 500
city transitions, retained in [city-phase.json](city-phase.json) and
[city-phase-vectors.txt](city-phase-vectors.txt). Only the open-city-window query
`0x411c50` and map redraw `0x467c89` boundaries were reached/replaced; the
notification boundaries listed in the script were not reached.

An install-backed Rust comparison using `city_growth_context`, native growth
preparation, `refresh_city_totals`, food collection, existing production,
post-production totals and treasury matches all economic fields for all 500
transitions: size, signed boxes, workers, specialists, pre-route trade,
science/taxes/trade, food/shields, happiness and treasury. It also compares city
flags except `0x80000`: the original's end-of-city settler-job planner
`0x4cad56` sets that flag and its work-request state, which are not ported.
The original flag remains in the artifact. Balanced cities set `0x4000` when
net shields are positive and the collected food surplus is nonnegative
(`0x4c9c2d..0x4c9c8c`).

This verifies the positive-growth/two-totals-pass sequence in a controlled
setting; **the original sequence test calls `run_city_phase`; a second, civ-ordered
sequence now also checks `run_turn`**. It is not a Wine/autosave comparison, ordinary unit/building
production sequence, starvation/destruction or disorder/celebration replay,
research campaign, or complete original turn/PRNG parity. Those remain part
of the outstanding #13 integration and live acceptance work.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/city_phase_check.py --gold /tmp/city-phase.json \
  --vectors /tmp/city-phase-vectors.txt
cmp docs/evidence/city-phase.json /tmp/city-phase.json
cmp docs/evidence/city-phase-vectors.txt /tmp/city-phase-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT cargo test -p engine --test city_phase_install --test city_totals_install
```


### Surface city destruction (#13)

`engine::removal::destroy_surface_city` follows `0x43456d` for retained state:
remove city identity, decrement its civ's city count, handle homed units in
reverse slot order, compact incoming routes, mark hosted wonders destroyed
(-2), clear the city's tile marker and invalidate nearby fertility/site caches.
Type 9 becomes homeless instead of dying. A non-human unit in another live
city can be rehomed there if it has role 1 and is the only role-1 unit in that
stack; otherwise the other city gets flag `0x20` before removal. This test is
about role-1 stack count, not total stack size. Human homed units are removed.

[city-destruction.json](city-destruction.json),
[city-destruction-vectors.txt](city-destruction-vectors.txt) and
[city-destruction-map-vectors.txt](city-destruction-map-vectors.txt) cover
30 native surface removals: all ten standard cities under human masks 0, 16
and 255, with every saved unit homed to the target, the first unit changed to
type 9, synthetic incoming routes and wonder table. Original unit removal,
route compaction and map mutation helpers execute. Only map redraw/city-window
callbacks are replaced; the engine's represented identity/home, city flags,
routes, wonder slots, counts and all surface improvement/site/fertility/owner
arrays match. The map artifact records changed numeric fields, not map assets.
The original 45-offset neighborhood is retained as derived coordinates.

Interior dead city slots remain available for reuse. Last-slot extent
reduction is checked separately below. Non-surface refresh, sea-transport cargo,
unit-known-by fields and caller civilization elimination are outside this
comparison. The surface removal is now integrated into the city phase. These fixtures do not close #13's live-save acceptance gate.

The original caller `0x470aa5..0x470b69` visits a civ's cities in **descending**
city-index order for each map, unlike the older engine's ascending global loop.
The negative-box branch also reads food-route globals from the preceding totals
calculation; those transient inputs are explicit in the starvation vectors.
The controlled 50-turn sequence above supplies a different, explicitly stated
city schedule and does not claim original whole-round scheduling.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/city_destruction_check.py --gold /tmp/city-destruction.json \
  --vectors /tmp/city-destruction-vectors.txt --map-vectors /tmp/city-destruction-map-vectors.txt
cmp docs/evidence/city-destruction.json /tmp/city-destruction.json
cmp docs/evidence/city-destruction-vectors.txt /tmp/city-destruction-vectors.txt
cmp docs/evidence/city-destruction-map-vectors.txt /tmp/city-destruction-map-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT cargo test -p engine --test city_destruction_install
```


### End-of-city unrest and celebrations (#13/#86)

`engine::happiness::transition` now follows `0x4c998e`, which runs **after**
production and a second city-total refresh. [mood-transitions.json](mood-transitions.json)
and [mood-transition-vectors.txt](mood-transition-vectors.txt) retain 2,048
native cases with supplied city totals, covering unrest escalation/clearance,
income, celebration start/end, additional population and revolution requests.
Original Aqueduct/Sewer checks execute unchanged. Presentation, original AI
production selection and revolution dispatch are replaced at explicit call
boundaries; the latter two requests are recorded and checked, not performed.

The first unrest sets `0x4001`; continued unrest sets `0x2000`, and an already
set `0x2000` also sets `0x100000`. Balance clearing unrest removes `0x102001`.
A balanced city with positive net shields and nonnegative collected food
surplus sets `0x4000`; other non-rioting cases clear it. Taxes credit the
civ only outside anarchy and with nonnegative happy-minus-unhappy; barbarian
owner zero returns without processing. Human Democracy with continued unrest
requests revolution, except a scenario with parameter bit `0x10`; its civic
flags end with bit 0 (`0x1`) set around dispatch. Original AI build selection is
requested on new/continued unrest and when ending disorder.

Celebration requires zero unhappy, size >2, happy >= `(size+1)/2`, and a
non-anarchy government. The first qualifying turn sets flag `0x2`. On an
already-celebrating turn, Republic/Democracy with food strictly above citizens
and settlers' consumption gains an additional citizen if growth limits allow;
this does not reset the food box. A lost celebration clears flag `0x2`.
The controlled 500-transition city-sequence test uses this checked transition
helper too. `run_turn` integration, actual revolution/government mutation,
original AI production selection and live-save parity remain open. Runtime
now applies these arithmetic transitions in `run_city_phase`.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/mood_transition_check.py --gold /tmp/mood-transitions.json \
  --vectors /tmp/mood-transition-vectors.txt
cmp docs/evidence/mood-transitions.json /tmp/mood-transitions.json
cmp docs/evidence/mood-transition-vectors.txt /tmp/mood-transition-vectors.txt
cargo test -p engine --lib original_mood_transitions
```


### City unit support and disband selection (#13)

`engine::support` follows `0x4c18af` support charging and `0x4c92a4` disband
selection. [support-disband.json](support-disband.json) and
[support-disband-vectors.txt](support-disband-vectors.txt) retain 1,026 native
synthetic surface contexts. Both the pure selector and the WorldState context
adapter match native removal order, final city flags and shield-box results.
The native check only replaces presentation and the deletion boundaries
(`0x56c652`/`0x56a8c2`), marking selected slots dead; support, eligibility,
distance comparisons and restart loops execute original bytes. Unit deletion
itself has the separate saved-state city-removal comparisons above.

A shield shortage selects the farthest live homed role <6 unit on the same
map, using original `0x566dad`; equal distances keep the first slot. The city
restarts its support scan after each removal. Original AI Republic/Democracy
can also disband during disorder when `(turn+unit_index)%8 == 0`; this path
excludes settlers, city tiles and fortresses within `0x566c40` distance three
of an own city. The unrest disband requires distance >0 and clears riot flags
`0x102001`. The two distance functions differ: `0x566c40` is wrapped
`(abs(dx)+abs(dy))/2`, while `0x566dad` uses the already decoded diamond metric.

Fundamentalism's exemption is type-table byte `+5 & 0x08`, which is Rules
unit flag `0x800` (the full flag word is already decoded at +4).
`WorldState::unit_support` now honors it. Exempt types still consume an ordinal
in the free-unit allowance; exemption is applied when charging that unit.
The selector takes pre-production shields/rows explicitly so new buildings or
advances cannot silently change the current pass's cached inputs.

The original contains a shield-refund branch after unrest selection, but the
containing-city lookup repeats the city-marker helper that normally excluded
that candidate. These vectors produce **zero refunds**. Dedicated cases with
city+fortress bits verify that bypassing the first city-owner check does not
invent a refund: the second lookup fails too. The native raw flags and branch
conditions are retained; positive refunds are not claimed proven here.
Sea cargo, unit-map retention, the game-options AI-stat branch and full city
phase integration remain outside these contexts.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/support_disband_check.py --gold /tmp/support-disband.json \
  --vectors /tmp/support-disband-vectors.txt
cmp docs/evidence/support-disband.json /tmp/support-disband.json
cmp docs/evidence/support-disband-vectors.txt /tmp/support-disband-vectors.txt
cargo test -p engine --lib support::tests
```


### Forced human anarchy (#13/#86)

`WorldState::force_human_anarchy` follows the human zero-government dispatch
`0x52588e -> 0x52522f`. [anarchy.json](anarchy.json) and
[anarchy-vectors.txt](anarchy-vectors.txt) retain 49 native executions over
all seven civs and starting governments 0..6 on the standard reference world.
The human mask selects the target civ, incoming treaty words are supplied,
and all city queues start with literal unit 8. **No callees are replaced**:
original city total/worker refresh runs for every affected city. Rust matches
resulting government, all eight incoming treaty words and thirteen retained
fields for each of ten cities, including the build queue.

A changed government becomes Anarchy (0), clears bit `0x10` from incoming
treaties, and refreshes own live surface cities in ascending index order.
Queued unit 8 changes to literal unit 11 when outside Fundamentalism, matching
the original's Fanatics-to-Riflemen switch. Already-Anarchy does not refresh
cities or clear those treaties. The city unrest caller separately clears civic
flag `0x1` before dispatch and sets it after returning; the mood-transition
vectors cover that request/flag boundary.

This supports forced human Democracy collapse from city unrest. It does not
implement player-selected revolutions, non-surface refresh, the original AI's
diplomatic notification path, or later government selection. City-phase runtime integration now invokes this dispatch on a revolution request.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/anarchy_check.py --gold /tmp/anarchy.json --vectors /tmp/anarchy-vectors.txt
cmp docs/evidence/anarchy.json /tmp/anarchy.json
cmp docs/evidence/anarchy-vectors.txt /tmp/anarchy-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT cargo test -p engine --test anarchy_install
```


### Rates, revolution and government selection (#194)

Source: unpatched `civ2.bak`, SHA-256 in [rates-government.json](rates-government.json).
Four routines are **executed natively** under Unicorn on the standard reference
save (1,963 cases, deterministic; 414 of them drive `0x409704` with a remembered
opening value `W` that differs from the current slider, the case the dialog reaches
after several drags; vectors in
[rates-government-vectors.txt](rates-government-vectors.txt)):

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
  python3 tools/rates_government_check.py --gold /tmp/rg.json --vectors /tmp/rg.txt
cmp docs/evidence/rates-government.json /tmp/rg.json
cmp docs/evidence/rates-government-vectors.txt /tmp/rg.txt
```

The only replaced callee is `0x52588e` (the human chooser trigger, which opens
modal UI); the run records its arguments and returns 0. Government order is the
installed `@GOVERNMENTS`: 0 Anarchy, 1 Despotism, 2 Monarchy, 3 Communism,
4 Fundamentalism, 5 Republic, 6 Democracy. Civ block byte @29 is the government,
@27 science and @28 tax in tenths, luxury is `10 - science - tax`.

**Rate cap `0x40966b(civ)`** (tenths; 256 government bytes executed): government
0 or 1 → 6, 2 → 7, 3, 4 or 5 → 8, 6 and every higher byte → 10. Anarchy therefore
shares Despotism's 60% cap in this binary. The cap bounds *each* of tax, luxury and
science. It is separate from the Fundamentalism science cap (`@COSMIC` row 21,
already in `engine::finance`). The ToTPP-patched executable was not re-checked.

**Slider redistribution `0x409704(X, Y, Z, W, LY, LZ)`** (621 sampled legal states,
every cap, each lock mask, each moved slider). The three handlers (`0x409844`,
`0x4099d7` and the luxury handler at `0x409b6a`) clamp the requested value to
`[0, cap]`, make it `X`, and pass the other two sliders in the cycle
tax→science→luxury→tax as `(Y, Z)`. `W` is the remembered opening value of `Y`
and each slider has its own lock. Dialog fields: cap `+0x740`, tax/luxury/science
`+0x744/+0x748/+0x74c`, remembered `+0x750/+0x754/+0x758` (written only when the
dialog opens), locks `+0x7b0` tax / `+0x7b8` luxury / `+0x7b4` science. Then:

- while `X + Y + Z < 10`: if `Y < cap && W > Y && !LY` raise `Y`; else if
  `Z < cap && !LZ` raise `Z`; else if `Y < cap && !LY` raise `Y`; else raise `X`;
- while `X + Y + Z > 10`: lower `Y` if it is positive and unlocked; else lower `Z`
  if positive and unlocked; else lower `X`.

In the sampled domain the result always sums to 10 and never exceeds the cap.
With both other sliders locked the moved slider returns to the remainder, i.e.
the request is effectively rejected. This reproduces the U32 observation as one
case; it is the full algorithm for the dialog, including its locks, but only in
the sampled states.

**Government eligibility `0x525468(civ, gov)`** (144 cases). Anarchy, Despotism
and any government ≥ 7 are always eligible. Monarchy, Communism, Fundamentalism,
Republic and Democracy need the civ to know advance 54, 15, 31, 71 and 21
respectively (installed `@CIVILIZE` rows), **or** to hold an active Statue of
Liberty (wonder 19 = improvement 59 − 40, via `0x444a61`). Knowing another
government's advance does not help. Fundamentalism has one extra gate: the byte
`0x5d0c91` must be non-zero even with the advance or the wonder. That byte is
record #31 (+17) of the 20-byte advance table at `0x5d0a14`; the `@CIVILIZE` row
loader `0x412f54` sets +17 to 1 only when the row's first prerequisite is not
`nil` (static decode of the loader; the executed cases set the byte directly).

**Anarchy resolution `0x5292d6(civ)`** (528 cases, run to its common exit
`0x529453`). It clears civ flag bits `0x48`, then does nothing unless the civ is
in Anarchy. For a human civ in Anarchy: when `turn & 3 == 0` (`turn` = game block
i16 @668, RAM `0x607648`) it opens the government chooser (`0x52588e(civ, 1)`)
unless flag bit `0x1` is set, in which case it only clears that bit (also with the Statue of
Liberty); when `turn & 3 != 0` it does nothing, except that owning the Statue of
Liberty opens the chooser and clears bit `0x1`. The AI branch opens on a multiple
of four or with the Statue and never touches bit `0x1`. (An earlier summary said
the Statue opens the chooser on every pass; the 528 vectors show the aligned-turn
flag case does not.) So a
**voluntary revolution lasts until the next turn whose counter is a multiple of
four** (1–4 turn steps depending on when it starts), not a fixed number of
rounds. U31's "chooser at the first end-turn" is consistent with that and
fixture-specific. The only caller is `0x47274a`, in the per-civ turn step
`0x4725c8` after `0x471cdf`/`0x4709d1` and before `0x505df1`. Static order of the
main loop: the round-close routine `0x4702fc` increments the turn counter
(`0x470337`, after barbarian arrivals), and the per-civ steps `0x4725c8` (called
from `0x474bc0`) run afterwards, so `0x5292d6` sees the **already incremented**
counter. This is a decode of the call order, not a native round trace; the engine
runs the step when the human's turn begins after `close_round`.

**Statically decoded, not executed** (UI-bound; treat as decode, not oracle):

- Revolution command `0x40bde1` (Shift+R): returns at once if `0x607640 & 0x80`
  and `0x5f5e50 & 0x10` (a scenario restriction; bit meaning unconfirmed). If civ
  flag `0x8` is set it re-opens the chooser (`0x52588e(civ, 1)`); the flag is set
  whenever that routine opens the chooser and is cleared at the next `0x5292d6`
  pass. If already Anarchy it returns. Otherwise it asks a Yes/No question and
  proceeds only when the answer is 0 (Yes); any other result returns with no
  change. On Yes it plays a sound, shows a notice and calls `0x52522f(civ, 0)`,
  which sets Anarchy immediately. The voluntary path does **not** set flag `0x1`;
  the city-unrest path sets it after its dispatch (`0x4c9c05`), so a forced anarchy
  consumes its first aligned turn (4–7 turn steps).
- Government setter `0x52522f(civ, gov)`: stores the government; clears incoming
  treaty bit `0x10` when the new government is Anarchy or the civ is not human;
  refreshes own surface cities and maps queued unit 8 to 11 outside
  Fundamentalism (the existing forced-anarchy decode); for a human civ with
  `gov ≥ 1` and `0x6031b8 == 0` opens the rate dialog `0x40b783`.
- Chooser `0x5255c4(civ, mode)`: mode 0 lists governments 1..6 filtered by
  `0x525468`; any non-zero mode lists 0..6 unfiltered (scenario/event use). A
  negative selection returns −1 with no change, which leaves Anarchy in place
  until the next qualifying `0x5292d6` pass; whether the installed dialog exposes
  such a cancel is untested. Choosing Republic or Democracy shows a one-time
  advisory when `0x60763b & 1` and `0x607644 & 0x20` is clear, then sets that bit.
- Rate dialog open: loops lower tax then science to the cap (moving the excess to
  the other when it has room), then caps luxury by raising tax/science, then stores
  the three values as the remembered set and runs `0x409704` once (its two lock
  arguments are a local flag, assumed clear). Commit (`0x40b50c`–`0x40b5a0`)
  writes dialog tax/science back to `@28/@27` and runs a city loop only when a
  value changed (loop body not decoded). Locks appear to persist across openings
  through globals `0x5cead0..8` (copies at `0x40b2e4`/`0x40b36a`/`0x40b4e1`).
  Shift+T opens the dialog during Anarchy; no Anarchy gate was found in its entry
  `0x40b783`, which only requires a human civ and no dialog already open.

**Not established (rates/government):** what the `0x607640 & 0x80` /
`0x5f5e50 & 0x10` revolution restriction means; whether Escape on the
revolution question returns a non-zero value natively (the U31 observation says
Escape started the revolution); the engine-side civ-flag/queue effects of
`0x4bf9b6`, called after a voluntary revolution; custom-rules caps under ToTPP.

#### Second-government fixture (#194)

`tools/government_fixture.py --out DIR` derives two **private** saves from
`Original/Ph_Auto2.SAV` (never committed; `DIR/Rules.txt` is a symlink): the human
civ (civ 4, Despotism, knows only Bronze Working, turn 43) receives Monarchy and
its prerequisite closure (advances 1, 9, 12, 54) and its acquired counter, while
it stays in Despotism (`monarchy.SAV`); `anarchy.SAV` also sets Anarchy. Only civ
block bytes 24, 29 and 96–102 change; both derived saves parse with `totctl save`.
Retained evidence: [government-fixture.json](government-fixture.json) (hashes,
changed offsets) and [government-fixture-vectors.txt](government-fixture-vectors.txt),
reproducible and deterministic.

Native results on the derived saves (same harness and replaced callee as the
rates check; the advance table's enabled byte for the five government advances is
set from `Rules.txt` because the harness does not load that table):

- chooser list (`0x525468`): baseline save offers `{Despotism}`; the fixture offers
  `{Despotism, Monarchy}`;
- caps `0x40966b`: Anarchy 6, Despotism 6, Monarchy 7 (tenths);
- rate route from the saved 4/0/6 (tax/lux/sci) through `0x409704`, no locks: under
  Despotism science 7 and 8 are clamped to the cap and leave 4/0/6, tax 7 gives
  6/0/4, luxury 3 gives 1/3/6; under Monarchy science 7 gives 3/0/7, science 8
  clamps to 3/0/7, tax 7 gives 7/0/3, luxury 3 gives 1/3/6;
- Anarchy resolution (`0x5292d6`, saved flags): the chooser opens at turns 44, 48
  and 52 and at none of 43, 45–47, 49–51.

**Live load, 2026-11-15:** the original (ToTPP `civ2.exe`, Wine oracle)
accepts the derived bytes — `anarchy.SAV` loaded to the world twice (RAM turn
43, 38 units, 10 cities; menu bar, fogged map and globe minimap rendered), and
the pristine `Ph_Auto2.SAV` baseline loaded and stayed alive idle. Both fixture
loads then exited silently after ~4–5 minutes in-world (no backtrace; the
baseline did not), and the session's in-world input path was dead for every
save (SendInput, XTest and window-focus all produced no state change; the
game's world window was not enumerable by external wine processes while its
dialog windows were). The on-screen turn-44 chooser therefore remains
**unconfirmed in the live original**; the rig regression is recorded in
`docs/lessons.md`. Autosave slots were restored and sha256-verified after the
runs; no screenshots retained. Full record:
[government-fixture.json](government-fixture.json) `live_load`.

**Not done:** the on-screen government chooser at turn 44 in the live original
(input-path regression above), and an engine/client version of this fixture;
the latter belongs to the #195/#196 routes.

#### Research selection, goal and mid-project changes (#194)

Source: unpatched `civ2.bak`. The candidate filter is **executed natively**
([research-choice.json](research-choice.json),
[research-choice-vectors.txt](research-choice-vectors.txt); 48 seeded states over
every civ slot and difficulty 0–5, 100 advances probed in each):

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
  python3 tools/research_choice_check.py --gold /tmp/rc.json --vectors /tmp/rc.txt
cmp docs/evidence/research-choice.json /tmp/rc.json
cmp docs/evidence/research-choice-vectors.txt /tmp/rc.txt
```

`0x49f98b(civ)` (the recommender) applies the same filter as the human project
chooser in `0x4a0ab4`; a candidate's membership is read by making it the unique
best value (replaced callees, recorded: `0x5b11d0` rand → 1 and the value
function `0x49c95d`). Predicates `0x49c820`, `0x49ecb6`, `0x4a2098` run
natively. The advance table is synthetic and seeded (the `@CIVILIZE` loader
`0x412f54` is a static decode); the Python model of the loop matches native
membership in all 48 states (0 mismatches), and removing the thinning rule below
changes the list in 28 of them, so the rule is exercised.

A human-visible candidate `a` (0..99), in ascending order, must pass **all** of:

1. record enabled (+17 non-zero);
2. not already known (`0x49c820`; advance 89 is never "known");
3. both prerequisites satisfied by `0x49c820`: `nil` (−1, any negative id except −2) is always satisfied, `no` (−2) never is, so either `no` prerequisite excludes the advance (decode of `0x49c820`; the "not both −2" test in the chooser is then redundant, and the probe's seeded table only uses −2 as its absent marker, so −1 is not exercised by the vectors);
4. tech-group gate `0x4a2098`: group −1, or the leader's group flag is **0**
   (flag 1 blocks it; this is the stricter gate, not `0x4a2111`'s "≠ 2");
5. **human thinning:** once at least one candidate has been accepted, and the
   difficulty byte (save @684) is non-zero, skip `a` when
   `(a − acquired) % 3 == 0`, with `acquired` = civ byte @24. The first
   candidate is always accepted. The chooser applies this only for mode 0 and
   when `0x607640 & 0x80` is clear (static decode of `0x4a11a6`–`0x4a1200`).

**When the human is asked (static decode).** Research accumulation `0x4a1ebf`
adds science to progress (@16). If a target (@18) exists and progress reaches
`0x4a1ae0`'s cost it calls the discovery routine `0x4a145e`. If there is **no
target**, a non-zero progress after adding triggers the chooser (`0x4a1436` =
`0x4a0ab4(civ, 0)`), preceded by a one-time advisor text for a human with
`acquired ≤ 1` when `0x60763b & 1`. Discovery with no target also opens it. The
chooser is silent (adopts `0x49f98b`'s pick, no dialog) when turn is 0, the civ is
not human, or `0x6031b8 != 0`; it returns −1 when nothing is researchable. After
a discovery the target is −1 and progress is 0 (`0x4a154b`; the guard
`0x5d6454 != 2` is true in practice: that word is 0 in the image and no writer
exists).

**There is no human path that changes a running project.** Every writer of the
target (@18) was enumerated: new-game init (`0x48c528`), discovery completion
(`0x4a1565`), the chooser's own writes (`0x4a126f`, `0x4a13d1`), the grant-advance
routine `0x49dedf` (`0x49dff7`: gaining the advance you are researching sets the
target to −1 and **keeps progress**) and scenario/event actions in `0x5219xx`
(case 7 calls the chooser with mode 1, which skips the thinning rule but
still applies every other filter; case 8 sets progress; case 9 clears the
target). So a "mid-project change" exists only as a scenario/event action, and the
F6 "Goal" screen never edits the active project.

**Goal.** The goal is one global int (`0x5d6450`, image value −1), set by the
goal chooser (`0x4a0886`/`0x4a0a30`) and cleared when that advance is
discovered (`0x4a1581`). It is not per civ. It sits in `.data` outside the
game, civ, city and unit blocks that saves map, so a native reload is expected to
reset it; no reload run confirmed that. While building the chooser, each
accepted candidate on the path to the goal (`0x49c8d4(goal, a)`) is pre-written as
the target and the first such candidate is the default selection; the dialog
still runs, so a goal never skips the required prompt.

**Recommender RNG.** Building the list consumes the CRT `rand()` once per
accepted candidate (human value `v + rand%3 − 1`), so opening the chooser advances
that generator. Replay equivalence with native requires either reproducing that
consumption or recording the recommendation as part of the decision.

**Engine comparison and what #195 changed.** `WorldState::observe_research` still
gates on `tech_group_flag != 2` (`0x4a2111`, the separately vector-checked hut/AI
list in [tech-group-vectors.txt](tech-group-vectors.txt)) and has no thinning.
Human sessions now use `WorldState::human_research_candidates` instead for the
prompt list and `SetResearch` validation of a human-mask civ: gate `== 0`, thinning,
the native `nil`/`no` rule, over the engine's existing enabled proxy (`no`/defective
rows). The pure rule `research::human_research_list` is regression-tested against the
48 executed states, whose per-advance inputs (enabled, known, prerequisites, group
gate) are now part of the vectors file. Hut grants and AI civs keep the old list, so
all-AI trajectories and goldens are unchanged. Remaining differences: the engine
prompts at the start of the human phase when the target is unset or free advances
remain (native: at the research step with non-zero progress); the recommender's
default pick and its CRT `rand()` consumption are not reproduced; the enabled byte is
approximated by the `no`/defective test. The goal is stored in the human session
(`Command::Goal`, `HumanView::goal`), replayed through checkpoints, cleared once the
advance is known, and only sets the prompt's `default` to the first candidate on its
path (`0x49c8d4`: the goal or a transitive prerequisite); it never changes a running
project.

**Not established (research):** the `@CIVILIZE` row loader's treatment of the
`no` prerequisite and the Rules.txt → advance-record mapping beyond the
executed table fields; the free-advance (Philosophy/Darwin) prompt path; the
scenario `0x607640 & 0x80` mode; Great Library and tech-trade grant effects
beyond `0x49dff7`.

### Integrated surface city phase and controlled full-round replay (#13)

`WorldState::run_turn` now calls `run_city_phase` in civ order 0..7, descending
city slots within each civ, replacing the removed observed-series approximation.
It processes live surface cities even when their old stored food cache is zero.
Each city prepares growth/starvation from its starting signed box, recomputes
workers/totals, collects food, produces using the previous disorder flag,
enforces support/disband rules, recomputes totals again, resolves unrest and
celebration, collects science, and accounts for taxes/upkeep. A completed Library
therefore affects the same city's post-production science, and newly detected
unrest stops the **next** production phase. Forced human Democracy collapse
runs the checked Anarchy dispatch. Deleted cities leave observations and no
longer block founding or accept production orders.

[city-round.json](city-round.json) and [city-round-vectors.txt](city-round-vectors.txt)
repeat the controlled standard-world experiment in civ/descending-city order.
The install test now calls the actual `run_turn` for 50 rounds and matches all
500 city economic transitions plus end-of-civ treasury balances. Native
`0x4cb01d` and its gameplay callees execute; only open-city-window query and map
redraw boundaries are replaced. As above, the native settler-job-planner flag
`0x80000` remains in the artifact but is excluded from the economic comparison.
Barbarian level is zero in the headless comparison; the native probe invokes
city processing only. The original ascending-city sequence also still matches
through the same `run_city_phase` helper.

The round begins with empty transient food-route inputs; each totals pass
updates them, and the subsequent city's starvation branch reads those prior
inputs, as native `0x4c596b` does. This initialization, civ scheduling after
all player orders and turn-event dispatch remain headless engine policy.
Pollution/settler-job planning and their CRT draws, original AI build selection,
non-surface cities and sea cargo are not ported by this change. Surface landmass flag lifecycle is now checked below. City-slot
reuse/truncation is checked below. These scoped checks are not a live Wine/autosave comparison, complete
original-round RNG replay, or completion of #13's live-save gate.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/city_phase_check.py --round-order --gold /tmp/city-round.json \
  --vectors /tmp/city-round-vectors.txt
cmp docs/evidence/city-round.json /tmp/city-round.json
cmp docs/evidence/city-round-vectors.txt /tmp/city-round-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT cargo test -p engine --test city_phase_install
```


### City-slot allocation and deletion extent (v0.8.0)

`tools/city_allocation_check.py` executes the original allocation fragment
`0x432927..0x4329de`, stopping before city initialization or capacity UI.
[city-allocation.json](city-allocation.json) and
[city-allocation-vectors.txt](city-allocation-vectors.txt) contain 46 allocation
cases: reuse the first dead slot regardless of current extent, otherwise append
only below 255 slots. Human-mask selection changes notification, not admission.
Cases include imported extents above the classic limit; an existing dead slot
can still be reused. Patched ToTPP capacity is outside this proof.

Fifteen original `0x4348d7..0x4348ef` cases show that destruction reduces the
extent by exactly one if the deleted city was last. It does not trim earlier
dead records. The engine's city vector now follows that extent, preserving
interior indices; barbarian city-slot sampling therefore uses the reduced count.
The older full destruction fixture captures inactive storage too, which its
comparison reconstructs outside the active extent.

Four `0x432ad7..0x432af6` cases confirm full-width identity writes and increments
including 65,536 and 4,294,967,294. As for unit identities, the engine retains
imported IDs and initializes its creation counter above their maximum, rather
than emulating loader renumbering. That counter survives deletion and is part
of the deterministic fingerprint.

Capacity failure leaves a founding settler intact. The native hut caller at
`0x54af7b` stores the allocation result and proceeds directly to record writes
without checking for -1 (`0x54afa5..0x54afb2` in the later-year branch). The
engine returns `HutOutcome::Nothing` instead of writing outside the city table;
this deliberate safety behavior is not claimed as native outcome parity.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/city_allocation_check.py --gold /tmp/city-allocation.json \
  --vectors /tmp/city-allocation-vectors.txt
cmp docs/evidence/city-allocation.json /tmp/city-allocation.json
cmp docs/evidence/city-allocation-vectors.txt /tmp/city-allocation-vectors.txt
```


### AI v1 campaign development (#82)

`crates/engine/examples/ai_curve.rs` exports numeric metrics without original
records or names. [ai-v1-engine-curve.tsv](ai-v1-engine-curve.tsv) covers 50
rounds from the archived standard campaign's turn-4 `turn01.sav`, seed 3,
with AI v1 controlling every living player. The original difficulty/mechanics
mask are retained. [ai-v1-oracle-curve.tsv](ai-v1-oracle-curve.tsv) measures
archived original saves by their decoded counters; harvest labels are not
turn numbers. Repeated turn-4 labels and the final turn-43 save are deduplicated.
[ai-v1-curves.json](ai-v1-curves.json) retains source hashes and aggregates;
[ai-v1-power.svg](ai-v1-power.svg) plots the verified power formula over time.

The common initial totals are 4 cities, 4 population, 7 units, 5 acquired
advances and power 47. At turn 20, original/AI-v1 power is 108/179; at turn 43,
267/287. At that final comparable turn both have 10 cities and 27 advances;
original/AI-v1 population is 21/24, units 37/25 and improvements 5/12. AI v1
expands faster early and invests more in buildings, with fewer military units.
This supports plausible campaign growth under #82; original human actions
and policy differ, so neither score equality nor original-like AI is claimed.
AI v1 reaches turn 54 with 11 cities, 27 population and power 328. The
install-backed AI test independently runs 50 rounds twice, checks exact logs,
replays them, and requires actual founding, investments and research gains.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT cargo run -q -p engine --example ai_curve -- \
  --saved /home/diego/review-tmp/oracle-runs/std1
CIVTOT_HOME=/mnt/d/games/CIVTOT cargo run -q -p engine --example ai_curve -- \
  /home/diego/review-tmp/oracle-runs/std1/turn01.sav 50 3
```

The economic view exposes only this civ's own cities. A regression checks
that observation leaves fingerprints unchanged and foreign private building
and finance caches cannot alter the own-city economic view. Normal unit
production now applies the already decoded @UNITS_ADVANCED civilization mask,
as obsolete production and Leonardo upgrades already do.


### Live city-save comparison (#13)

The earlier native-only city fixtures are now accompanied by
[city-live.json](city-live.json) and [city-live-vectors.txt](city-live-vectors.txt):
50 consecutive controlled surface city rounds in the owned Wine game, with
all ten reference cities retained between rounds. The game itself writes each
save through its ordinary save dialog; derived vectors are decoded from those
files, rather than copied directly from live RAM. The report records every
save's SHA-256, the untouched reference save and runtime executable hashes.
Raw saves stay under `review-tmp/oracle-runs/v08-city-series`, outside Git.

`full_round_city_math_matches_fifty_live_original_saves` compares actual
`run_turn` output against all 500 saved city transitions: population, signed
food/shield boxes, workers/specialists, flags (apart from the documented
planner bit 0x80000), route cache, science/taxes/trade, food/shields, mood,
and each civ's final treasury. All match. This supplies the controlled
50-save city-math gate; independent growth/debt, support, mood and production
fixtures cover additional branches not exercised by this quiet campaign.

Fixture inputs match `city_phase_check.py --round-order`: existing standard
terrain/positions/governments, all-human mechanics mask, Chieftain, size-one
zero-box start, center workers, saved Palaces only, Capitalization, 100% tax,
and unhomed units. Process civs in order and city slots descending. Only
`0x411c50` (open city-window query) and `0x467c89` (map redraw) are replaced
while calling the live city routine; original gameplay callees run. The helper
suspends the GUI thread during each isolated call and restores code/control
inputs before saving. No original AI policy, pollution, ordinary unit builds,
calendar advancement or complete round RNG sequence is being compared here.
The saved turn counter advances once per controlled city round.

```sh
# Owned, backed-up rig only; read tools/oracle/README.md and docs/lessons.md.
/home/diego/review-tmp/llvm-mingw/bin/clang --target=x86_64-pc-windows-gnu \
  -O2 -o /tmp/totengine-call-game.exe tools/oracle/call_game.c -luser32
CIVTOT_HOME=/mnt/d/games/CIVTOT DISPLAY=:99 \
  WINEPREFIX=/home/diego/.wine_civ2tot tools/oracle/load_save.sh original/ph_auto2.sav
CIVTOT_HOME=/mnt/d/games/CIVTOT DISPLAY=:99 \
  WINEPREFIX=/home/diego/.wine_civ2tot python3 tools/oracle/city_series.py \
  --helper /tmp/totengine-call-game.exe \
  --output /home/diego/review-tmp/oracle-runs/v08-city-series \
  --gold /tmp/city-live.json --vectors /tmp/city-live-vectors.txt
```

The tool reserves numeric save labels 8701 onward, refuses occupied labels,
and removes only its just-created install-side numeric save after copying it
outside the install. Stop the owned rig and restore its initial SAV/INI backup
after experiments, as the launcher itself can update INI state.


### Combat defence context and stable casualty slots (v0.8.0)

`tools/combat_defense_check.py` executes the complete original `0x53f67a`,
including its original city, building and wonder lookups, without replaced
callees. [combat-defense.json](combat-defense.json) and
[combat-defense-vectors.txt](combat-defense-vectors.txt) retain 1,536 derived
contexts across domains, terrain/river, veterans, fortification, fortress,
City Walls and attacker wall-negation/interception/missile flags. The pure
Rust strength calculation and its World/Rules adapter both match every case.
In-city intercepting air defenders gain the original multiplier against air
attackers, except one-shot missiles; fortified/fortress/walls precedence is
retained. This supersedes the earlier claim that the city/air branch was absent.

Combat now reads actual fortress and City Walls state and Palace protection,
and uses globally active wonders rather than raw ownership. Dead cities are
excluded from lookups and city counts. The ship-selection branch reads the
actual building 27 (SAM Missile Battery; the earlier text called it SDI).
The later combat-only SAM/SDI/coastal-fortress strength and naval-firepower
branches remain outside this defence-helper proof.

`tools/combat_land_check.py` executes `0x5416fa..0x5417bc` and
`0x541cf4..0x541d82` with original movement, maximum-HP and wonder helpers,
without replacements. [combat-land.json](combat-land.json) and
[combat-land-vectors.txt](combat-land-vectors.txt) retain 1,024 cases.
The pikemen flag adds half defence only against a land attacker with exactly
two movement points **and 10 maximum HP**, before barbarian reductions.
Barbarian type 4 always has halved defence (minimum 1); type 5 does too unless
any human-mask civilization knows advance 39 (Iron Working). Synthetic World
battles additionally check four dedicated native contexts through `attack`.

Casualties now retain a dead unit slot instead of shifting later indices;
existing native-checked land removal clears empty tile markers and compacts
remaining stack positions. Removed coordinates use the documented -100/-200
sentinels. The real FallRome battle-2 integration still matches A/D, rounds,
damage and CRT end state, while checking that both the survivor and casualty
keep their original slots. Movement and defender selection ignore dead units.
The campaign curve was regenerated after this identity fix; its last turn
has one fewer newly founded city, while the turn-43 comparison is unchanged.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/combat_defense_check.py --gold /tmp/combat-defense.json \
  --vectors /tmp/combat-defense-vectors.txt
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/combat_land_check.py --gold /tmp/combat-land.json \
  --vectors /tmp/combat-land-vectors.txt
```


### Sustained live barbarian arrivals (#83)

[barbarian-live.json](barbarian-live.json) and
[barbarian-live-vectors.txt](barbarian-live-vectors.txt) record 64 consecutive
arrival phases (turns 128..191), a continuous mechanics CRT seeded to 1, and
200 actual new units in the owned Wine game. Cities and created units persist
between phases. `same_seed_arrivals_match_sixty_four_live_original_phases`
starts from the same reference save and matches every slot/type/position,
orders, veteran flag, and per-phase final CRT; final state is 3,502,493,852.
Native creation, reused dead slots, stack insertion and order-setting execute;
the earlier 1,024 synthetic vectors stopped at a successful allocation boundary.

This caught an import error hidden by the uniform synthetic maps: the sea
admission check at `0x46e8ce` reads **landmass-table word +4** (`0x61bcac`),
whereas boot had supplied word +2 (the separately decoded start-placement
input). `MapState::landmass_values` now imports +4, and the complete 64-phase
comparison passes, including all naval arrivals. The deterministic fingerprints
are intentionally regenerated for the corrected imported field.

The fixture fixes level 3, difficulty 4, human mask 254 (all player civs;
barbarians excluded), treasury 32000 for civs 1..7 and the original quiet
notification context `0x6031b8=1`. Terrain, technologies, governments, city
records and existing units come from the reference save. It executes only
arrivals; no player/AI, city, pollution, research, calendar or full-round RNG
parity is claimed. The preceding phase's final CRT is restored before the next
phase, excluding unrelated repaint draws between calls. Original network/UI
callbacks `0x569c88`, `0x40cef0` and `0x467d19` are suppressed; text helper
`0x42095e`, allocation and order-setting execute unchanged.

`tools/oracle/call_gui.c` temporarily redirects the suspended GUI thread to a
wrapper in the dead startup cave, preserving registers/flags and resuming at
the exact interrupted instruction. It restores its wrapper only after the
thread has left the cave. This avoids a suspended-GUI loader-lock deadlock in
the worker-thread calling method. The native quiet-context switch suppresses
visible-arrival alerts (the diagnostic 64-phase attempt blocked at turn 185
without it). A timeout stops the owned game before any cave restoration.

```sh
/home/diego/review-tmp/llvm-mingw/bin/clang --target=i686-pc-windows-gnu \
  -O2 -o /tmp/totengine-call-gui.exe tools/oracle/call_gui.c -luser32
CIVTOT_HOME=/mnt/d/games/CIVTOT DISPLAY=:99 \
  WINEPREFIX=/home/diego/.wine_civ2tot tools/oracle/load_save.sh original/ph_auto2.sav
CIVTOT_HOME=/mnt/d/games/CIVTOT DISPLAY=:99 \
  WINEPREFIX=/home/diego/.wine_civ2tot python3 tools/oracle/barbarian_series.py \
  --helper /tmp/totengine-call-gui.exe --turns 64 --seed 1 \
  --gold /tmp/barbarian-live.json --vectors /tmp/barbarian-live-vectors.txt
```

Both live acceptance runs are finished. The owned game was stopped, all 50
numeric city-test saves were removed after checking their saved hashes, and
the initial 25 SAV/INI backup hashes were reverified. No original assets enter
Git. City economic observations also now resolve prerequisite choices once
per civ observation instead of rebuilding the tech tree for every city/item;
the existing 100-turn AI v0 and two-run/replay AI v1 checks pass in about 30 s
combined on this machine, versus about 365 s before that equivalent refactor.

### Positive route income with final city corruption (#85/#86)

[city-route-totals.json](city-route-totals.json) and
[city-route-total-vectors.txt](city-route-total-vectors.txt) execute the complete
original `0x4c45ff`, with original callees and no replacements. Ten standard
cities are tested under seven governments and human masks 0/254. Each has
three positive commodity routes (count @60, commodities @67, partner slots
@70), with controlled partner trade caches. All 140 cases have positive route
arrows and 40 also have positive final corruption. The World adapter matches
all 16 retained city totals, including route arrows, final corruption, mood,
shields, taxes, luxuries and science. This complements the earlier isolated
route arithmetic and checks their composition. Route creation/delivery and
non-surface maps remain outside #85's recurring-income implementation.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/city_route_totals_check.py --gold /tmp/city-route-totals.json \
  --vectors /tmp/city-route-total-vectors.txt
```

### Wonder integration audit (#88)

Wonder IDs follow physical Rules row order: **19 is Statue of Liberty; 20 is
Eiffel Tower**. Earlier prose mislabeled the native-checked slot-20 reputation
and attitude completion effect; code and native vectors already used 20.
`diplomatic-wonders.json` and its probe now use the correct name.

[Library vectors](library-vectors.txt) and [library.json](library.json) retain
512 executions of the original discovery follow-on slice
`0x49ebb5..0x49ec5c`, including original owner/expiry/knowledge/group helpers.
There are 29 grant requests. A newly granted advance propagates to an active
Great Library owner when at least two player civilizations know it, the owner
does not, and its technology-group flag is not 2. This is a discovery-triggered
follow-on, not a round polling policy. Reserved Future Technology 89 does not
qualify. The Rust test checks every recipient and exercises those 29 grants
through the shared discovery path (which also runs Leonardo).

[wonder-yields.json](wonder-yields.json) and
[wonder-yield-vectors.txt](wonder-yield-vectors.txt) record 168 native tile-yield
triples: 21 radius tiles under eight combinations of Colossus/King Richard
ownership and global foreign-civ expiry. Original `0x4c22a7` and its callees
execute; all triples match the World/Rules adapter. Finance, tile bonuses,
Hoover power, veteran eligibility and combat now use the common active-wonder
lookup instead of treating a completed but obsolete wonder as active.

For #822, the engine caches the resolved expiry advances per ruleset and
checks current civilization knowledge on every lookup. The 168 native tile-yield
vectors regenerated byte for byte. The Constantine profile and replay
comparisons are recorded in the [wonder expiry report](../tracks/fragments/822.md).

[production-veterans.json](production-veterans.json) and
[production-veteran-vectors.txt](production-veteran-vectors.txt) retain 512 native
eligibility checks at `0x4c6728..0x4c68aa`, with original improvement/wonder
helpers. One-shot flag `0x1000` prevents automatic veterans even with the
corresponding Barracks/Port/Airport/Sun Tzu/Lighthouse context. The unit
production adapter matches every vector.

[movement-allowance.json](movement-allowance.json) and
[movement-allowance-vectors.txt](movement-allowance-vectors.txt) retain 1,024
complete `0x568da2` calls without replacement callees. Sea movement gains one
point from Nuclear Power, two from Magellan and one from active Lighthouse
unless type flag 32 excludes it. Persistent damage scales non-air movement,
rounding upward to a whole point, with minima of one point on land/two at sea;
zero-base-movement types stay immobile. The engine and its World/Rules adapter
match all cases with the engine's three-thirds quantum. Turn resets, created
units, discovery/Leonardo changes and post-combat remaining movement use this
allowance. The pikemen check uses the current effective maximum movement.
Custom ToTPP movement quanta, transport and trireme sinking remain separate.

The shipped effect inventory is: city food storage, tile food/shields/trade,
happiness/disorder, science multipliers, upkeep exemptions, defence, automatic
veterans, naval movement, Library discoveries and the decoded Darwin,
Leonardo, Eiffel, Manhattan and surface Apollo one-offs. Marco Polo, Statue of
Liberty and UN effects require diplomacy/government-selection workflows that
this headless API does not yet expose. They can be built and registered, but
those interactions are not claimed here. Pollution, space victory and later
naval/air combat-only modifiers are also outside this release's effect proof.

```sh
export CIVTOT_HOME=/mnt/d/games/CIVTOT
export PYTHONPATH=/tmp/totengine-research-deps
python3 tools/library_check.py --gold /tmp/library.json --vectors /tmp/library-vectors.txt
python3 tools/wonder_yield_check.py --gold /tmp/wonder-yields.json --vectors /tmp/wonder-yield-vectors.txt
python3 tools/veteran_check.py --gold /tmp/production-veterans.json --vectors /tmp/production-veteran-vectors.txt
python3 tools/movement_allowance_check.py --gold /tmp/movement-allowance.json --vectors /tmp/movement-allowance-vectors.txt
```

### Hut-facing landmass strategy flag lifecycle (#79)

`engine::statistics::refresh_landmass_flags` now refreshes the flags consumed
by hut selection instead of retaining stale imported flags. Original military
counts include admitted types with role <=4; strength sums their signed attack
bytes (all admitted roles), excluding types with attack >=99. Both sums wrap
as words. Surface landmasses 1..254 are compared using original city counts,
treaty and attitude gates. Bits 1/2 describe non-allied city presence and bits
4/8 military presence, split by treaty bit 4. Bit 16 uses the original hostile
or treaty-32 strength/city test. Landmasses 0/255 and barbarian flags stay clear.

[landmass-flags.json](landmass-flags.json) and
[landmass-flags-vectors.txt](landmass-flags-vectors.txt) retain 512 native
contexts. `tools/landmass_flags_check.py` executes admitted-unit accumulation
at `0x506e5e..0x506ec7` and `0x50733d..0x5073f7`, then flag calculation at
`0x507a87..0x507ff4` and the bit-16 write at `0x508275..0x5082be`.
Original diplomacy/attitude callees execute, with no replacements. The skipped
intervening calculation changes the separate landmass build-strategy byte,
not these flags. The Rust World adapter builds units/cities from each numeric
fixture and matches every flag, also excluding deleted/invalid unit slots.

The headless loop refreshes city caches and flags at round close. It does not
claim the original's complete per-civ scheduling or AI planning, and the
surface-only unit model cannot resolve non-surface military caches. Earlier
sections identifying this lifecycle as open are superseded for surface flags.

```sh
CIVTOT_HOME=/mnt/d/games/CIVTOT PYTHONPATH=/tmp/totengine-research-deps \
  python3 tools/landmass_flags_check.py --gold /tmp/landmass-flags.json \
  --vectors /tmp/landmass-flags-vectors.txt
```

### Engine-designed world generator prototype (#90, v0.9)

`engine::worldgen` is **our algorithm**, not a decoded original generator.
It uses integer smoothed fields and ranked sea level, latitude/moisture
biomes and sea-rooted drainage; east/west neighbors wrap. `totctl
worldgen` exports the proven stock `.MP` slot shape for the existing Rust and
Python decoders. No unknown original metadata or game assets are copied.
Successful decoder round trips do not claim original-game import.

[worldgen-v1.json](worldgen-v1.json) records the first calibration data,
original source hashes and limitations. [worldgen-v1-metrics.tsv](worldgen-v1-metrics.tsv)
contains raw numeric counts for 16 engine seeds and the retained RG-2 original
worlds pl2/pl3/pl4. Only pl2/pl3 share default world parameters; pl4 is a
changed-settings control and is not pooled into the default reference.
These original inputs were already produced by `seeded_start.sh` and used
for start-placement evidence; no new live oracle run is claimed.

The default land target is 47%, versus original pl2/pl3 mean 47.225%.
**Statistical acceptance is not met:** prototype tundra/glacier cover
13.8063% of real tiles versus original 6.025%, rivers cover 0.4188% versus
4.025%, and hills/mountains are too sparse. The original baseline also needs
more controlled seeds. [Seed 7 render](worldgen-v1-seed7.png) uses Original
Rules terrain names/colors and was inspected: separated land regions, polar
bands and river marks are present, with the above calibration gaps visible.

The generator's dimensions and land settings are validated. Regressions
check repeatability/different seeds, every exported terrain/river cell via
the actual `.MP` decoder, invalid input rejection and CLI refusal to overwrite
an existing map. These are format/determinism checks, not original generator
parity or a complete campaign. Generated maps do not yet initialize a game.

```sh
cargo run -q -p totctl -- worldgen /tmp/generated-seed7.mp --seed 7
python3 tools/totctl.py map /tmp/generated-seed7.mp \
  --rules "$CIVTOT_HOME/Original/Rules.txt" -o /tmp/generated-seed7.png --scale 6
# RG2_RUNS points to retained original seeded-start captures, outside Git:
cargo run -q -p engine --example worldgen_metrics -- \
  "pl2=$RG2_RUNS/pl2/Original_Ph_Auto.SAV" \
  "pl3=$RG2_RUNS/pl3/Original_Ph_Auto.SAV" \
  "pl4=$RG2_RUNS/pl4/Original_Ph_Auto.SAV"
```

#### Algorithm v2: climate and basin drainage

The v1 artifacts above are historical measurements of commit `245d70f`.
Current exports identify algorithm **v2**, whose deterministic bytes differ.
V2 narrows polar bands and adjusts moisture/relief thresholds. It floods
outward from every ocean tile, assigning each discovered land tile an
already visited downstream parent at its lowest spill height. Reverse
traversal accumulates integer rain (1 + moisture/250); flow of at least 12
marks a river. Parent order prevents drainage cycles, and increasing flow
keeps marked channels continuous to the sea. These are engine policies.

[V2 numeric counts](worldgen-v2-metrics.tsv) contain the same three retained
original worlds, 16 calibration seeds (0–15), and 64 fresh engine seeds
(16–79). Original source hashes were rechecked against
[the v1 manifest](worldgen-v1.json); no new Wine run was performed.
[The reproducible report](worldgen-v2.json) separates the cohorts, keeps pl4
as a changed-settings control, and records means, sample standard deviations,
ranges and mean differences. Percentages use all 2,000 real tiles as the
denominator and give each map equal weight.

| Measure | Original pl2/pl3 mean | V2 calibration mean | V2 fresh-seed mean |
| --- | ---: | ---: | ---: |
| Land | 47.225% | 47.000% | 47.000% |
| Plains | 8.750% | 8.3688% | 7.8742% |
| Hills | 9.625% | 8.950% | 9.350% |
| Mountains | 4.050% | 4.350% | 4.4102% |
| Tundra | 2.800% | 2.8875% | 2.7617% |
| Glacier | 3.225% | 3.0812% | 2.7797% |
| Rivers | 4.025% | 3.7625% | 3.4312% |

The remaining biome means are in the report; all fresh-seed biome means
are within 0.9 percentage points of the small original reference. Individual
maps vary substantially (e.g. seed 79 has 8.55% jungle), so matching means
alone does not establish statistical parity. **#90 acceptance remains open:**
the two original maps are still insufficient, and spatial coherence has not
yet been measured against a broader matched-settings original cohort.

Inspected renders: [seed 7](worldgen-v2-seed7.png),
[fresh seed 31](worldgen-v2-seed31.png), and
[fresh seed 79](worldgen-v2-seed79.png). All show separated land regions and
climate/relief patches; seed 79 is visibly wetter with more tropical terrain.
The decoder's alternating padding slots remain visible in these diagnostic
renders. Regression checks independently flood river cells from the ocean
to reject isolated inland networks, including an artificial depression with
a flat rim and generated maps up to 256×256 logical dimensions at 80% land.

```sh
cargo run -q -p engine --example worldgen_metrics -- --seeds 80 \
  "pl2=$RG2_RUNS/pl2/Original_Ph_Auto.SAV" \
  "pl3=$RG2_RUNS/pl3/Original_Ph_Auto.SAV" \
  "pl4=$RG2_RUNS/pl4/Original_Ph_Auto.SAV" \
  > /tmp/worldgen-v2-metrics.tsv
cmp /tmp/worldgen-v2-metrics.tsv docs/evidence/worldgen-v2-metrics.tsv
python3 tools/worldgen_compare.py docs/evidence/worldgen-v2-metrics.tsv \
  --reference pl2 --reference pl3 > /tmp/worldgen-v2.json
cmp /tmp/worldgen-v2.json docs/evidence/worldgen-v2.json
python3 -m unittest discover -s tools -p 'test_worldgen_compare.py'
# Render each of 7, 31, 79 with the command above and these Rules:
# Original/Rules.txt SHA256 640ae61d6c6e871131a01647099983913e1a1bb98ce1e6503be5b9bc9da8adef
# Generated MP SHA256s:
# 7: ff08e7103e805883c0897141f293f5fbf1f78c8391a65b619acea7d1617c12bf
# 31: 1dff44f6c2d4cb2653e65359acf5c8e0880d093fbfb34090fc81723c090b8ebb
# 79: 0577a847e24bb982db3a02b58fa2531b8c5857660200655baf2b4d46dced342f
```

### Fresh generated-world campaign (#91, v0.9)

`engine::newgame` constructs a world directly from Rules and generator v2;
no stock save, city, unit or cache is imported. Setup resources, synthetic
civ names, separate land/sea components and food-based fertility estimates
are explicit initialization policy v1. The decoded start sampler operates
on those inputs. Power/statistics caches derive from the fresh state.
[Usage, defaults and limits](../generated-campaign.md) give the complete
contract; original new-game initialization parity is not claimed.

[generated-campaign-v1.json](generated-campaign-v1.json) records Rules hashes,
setup and validation context. [The full authored-rules checkpoint golden](generated-campaign-v1.ctc)
contains every order and round fingerprint for 100 rounds of AI v1, with the
final fingerprint `2e0fa3e866680306`; at round 100 it has 25 cities, 35 population, 24 units and 35 acquired advances. It was made again when new
worlds took the original's site values and leaders and civs the original's starts (rows 3 and 22 of the goal list, 2026-12-26; before: `c58c699ec25f924a`). [The authored trajectory](generated-authored-campaign.tsv)
and [Original Rules trajectory](generated-standard-campaign.tsv) contain
numeric-only round data. With the user's Original Rules, the same setup
reaches 15 cities, 39 population, 53 units and 29 acquired advances, fingerprint
`e870ec194de83abf` (was `05a0554914995ceb` before the same change). These trajectories compare two Rules inputs on our world;
they are not comparisons against original-game AI.

The authored test Rules are original project data with synthetic balance;
no original Rules or save bytes are committed. Checkpoints are explicitly
engine replay files, not native `.SAV` exports. Restore replays AI from setup
and requires identical transcript/state, restoring private AI state as well
as the world. The 32-seed, 100-round suite compares uninterrupted runs with
37 rounds + checkpoint restore + 63 rounds and independently reapplies every
logged order through the generated-game replay API. The install-backed
Original Rules test verifies the same continuation and replay properties.

```sh
cargo test -p engine --test generated_campaign --release -- --include-ignored
cargo test -p totctl --test campaign
CIVTOT_HOME=/path/to/CIVTOT cargo test -p engine --test generated_campaign_install
cargo run -q -p engine --example generated_campaign_metrics -- \
  crates/engine/tests/fixtures/campaign-rules.txt 7 100
cargo run -q -p engine --example generated_campaign_metrics -- \
  "$CIVTOT_HOME/Original/Rules.txt" 7 100
```

The generated checkpoint's engine package version is part of its identity.
Intentional engine/version changes require regenerating the authored golden
and its hash; the per-round fingerprints continue to verify mechanics state.

#### Expanded original-map comparison and start inputs (#90)

[The frozen protocol](worldgen-comparison-protocol.json) tests generator v2
without further tuning: eight new original worlds (varying the declared CRT
seeds, fixing NR/resource seed and five world parameters) plus retained pl2/pl3,
versus the 64 engine seeds 16–79 excluded from tuning. All are the 80×50 logical
Original profile. Pl4 remains an excluded changed-settings control.
Live captures use the standard Wine/ToTPP oracle build; the manifest records
both its executable hash and the unpatched executable's identity.
[Source identities and native region counts](worldgen-original-cohort.json)
record ten distinct source hashes, matching turn-1/difficulty/rival/barbarian/
family/resource-seed/advance-count fields, and all new save terrain/river cells
equal to their pre-AI RAM capture. The install's 25 save/configuration hashes
match the pre-capture backup; the game was stopped before verification.
Only numeric summaries/hashes and our renders are committed.

[Expanded raw counts](worldgen-v2-expanded-metrics.tsv) and
[the complete comparison](worldgen-v2-expanded.json) retain ranges, sample
deviations, calibration/holdout separation and every coverage-budget check.
**The predeclared mean-coverage gate passes.** Land means are original 48.175%
versus engine 47.000%; river means 3.635% versus 3.4312%. All ten land biomes
pass `max(0.75 percentage points, 25% of original mean)`. Land's absolute
budget is 3 percentage points and rivers' 1.5 points. This is practical
coverage parity under one controlled profile, not a claim of identical
distributions or a recreation of the original algorithm. Renders inspected:
engine seeds 7/31/79 above and original captures [0](worldgen-original-0.png)
and [7](worldgen-original-7.png). The original diagnostic uses stored pixels;
MP diagnostics include alternating padding slots, so pixel scales differ.

**Spatial parity is not met or claimed.** Directed neighboring land/water
transitions average 27.5906% in the original cohort versus 10.1172% for the
engine holdout. Same-terrain edges are 50.6633% versus 69.0932%; largest land
component shares are 89.1324% versus 80.8910%; component counts average 7.2
versus 3.4219. Our coasts and biome patches are smoother, and the component
distribution differs. These diagnostics were declared separately from #90's
written land/biome-coverage acceptance. They are a material limit for review,
not an additional passed claim. Other settings/sizes and original MP import
remain outside the comparison.

Across all **89 occupied native regions** in the eight new pre-AI captures,
table words +0/+2/+4 equal respectively non-ocean count, plains-plus-grassland
count, and ocean count of tiles carrying that region ID. Every comparison
passes. Some native IDs associate land with coastal water. The fresh-game
constructor uses the proven plains/grassland input meaning, with its own
separate connected land/sea region policy. Original Rules have 100 advance
rows but 89 enabled rows (neither prerequisite `no`); the saved count is 89
in every cohort member. These are measured input meanings, not claims that
the original region-assignment or fertility algorithms have been decoded.

Reproduction (`CAPTURES` and `RG2_RUNS` point outside Git):

```sh
# Captures use seeded_start.sh + DUMP_INTRO=1, the protocol's seeds/settings,
# and DIALOG_GUARD_DIR outside Git; stop the game and verify install restoration.
python3 tools/worldgen_capture_manifest.py "$CAPTURES" "$RG2_RUNS" \
  > /tmp/worldgen-original-cohort.json
cmp /tmp/worldgen-original-cohort.json docs/evidence/worldgen-original-cohort.json
# worldgen_metrics --spatial --seeds 80, with label=save arguments from the
# manifest in source order, plus pl4 as a control, re-derives the retained TSV.
python3 tools/worldgen_compare.py docs/evidence/worldgen-v2-expanded-metrics.tsv \
  --reference original-0 --reference original-1 --reference original-2 \
  --reference original-3 --reference original-4 --reference original-5 \
  --reference original-6 --reference original-7 --reference pl2 --reference pl3 \
  --protocol docs/evidence/worldgen-comparison-protocol.json \
  > /tmp/worldgen-v2-expanded.json
cmp /tmp/worldgen-v2-expanded.json docs/evidence/worldgen-v2-expanded.json
```

## Original research selection (v0.10, #106)

`ai-research-choice.json` records 512 executions of the original selector
`0x49f98b` and CRT `0x5b11d0`. Winner, final CRT state and draw count agree
with the decoded implementation. The probe supplies availability (`0x49ecb6`),
group permission (`0x4a2098`) and context-dependent advance value (`0x49c95d`);
these are explicit replaced decision boundaries, not a full original AI check.
The native two-`no` prerequisite rejection executes unchanged.

AI selection assigns each admitted advance `rand() % value` for value > 1,
otherwise zero without drawing; the earliest maximal score wins. The human
advisor branch adds `rand() % 3 - 1` and above Chieftain omits later admitted
IDs congruent to the acquired count modulo three. All six difficulties, empty,
singleton, zero/tied candidates, mixed gates and signed arithmetic boundaries
are checked. `crates/engine/tests/fixtures/ai-research-choice.txt` retains 128
native outputs; the asset-free Rust test compares winner and randomness.
`engine::ai_research` is not yet wired into campaigns: full native advance
valuation remains the next step (decision 0007).

Reproduce with Unicorn installed outside the repository:

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
  python3 tools/ai_research_choice_check.py --vectors /tmp/ai-research-choice.txt \
  > /tmp/ai-research-choice.json
cmp /tmp/ai-research-choice.json docs/evidence/ai-research-choice.json
cmp /tmp/ai-research-choice.txt crates/engine/tests/fixtures/ai-research-choice.txt
cargo test -p engine --test ai_research_choice
```

## Complete original research valuation (v0.10, #106)

`ai-research-value.json` records **12,800 advance valuations and 128 complete
research selections** from authored numeric Rules/cache contexts. The probe
`tools/ai_research_value_check.py` executes 0x49c95d and 0x49f98b with **no
replacement callees**. Native dependency traversal (0x49c8d4), packed knowledge
(0x49c820), wonder expiry/ownership (0x4449b0/0x444a28/0x444a61), eligibility,
group gates and CRT all execute original bytes. The retained numeric fixture
`crates/engine/tests/fixtures/ai-research-value.txt` contains no original names,
assets, executable bytes or saves. The asset-free Rust regression compares all
values, complete-choice winners and final CRT states. Eligibility bits supplied
to the Rust selector are native outputs; this does not prove a future adapter.

The value routine uses signed byte Rules values and leader modifiers, including
an effective-modifier reduction for stronger human civilizations with treaty
bit 8192 and shared city landmasses. It adds priorities from prerequisite chains
of unit types 32/33/35/43, the sea-unit count divided by four for improvement 34's
advance, city growth limits for improvements 9/23, active wonder expiry and
human ownership of nuclear/space technology. It applies 21 leader-specific
cases, an unowned-advance bonus and penalties for known direct dependents, then
clamps to at least one. Future Tech (89) never passes the native packed-knowledge
helper, even if its bit is set. The supplied global owner-mask cache is kept
consistent with packed knowledge; stale-cache divergence is outside this test.

The signed sea-unit count is civ +114 (`0x5f6912 +3348*civ`): the statistics
writer at 0x5072ba..0x5072f7 increments it for unit domain 2, whose Rules field
mapping is separately checked by the existing availability/movement probes.
The growth check ignores deleted city slots and uses signed city size.

At 0x49cc67 the inner foreign-civ loop reads the **own** landmass byte again;
the surrounding own-presence guard makes the "isolated" flag unreachable.
The port retains this behavior. It does not substitute foreign presence based
on an interpretation of the apparent intent. Dependency traversal is bounded
for malformed cyclic Rules; comparisons use acyclic trees. All 21 leader cases,
human/AI masks, signed modifiers, active/expired wonders, city deletion and
landmass IDs 1/2/254/255 are exercised across 128 contexts. Selection contexts
span all six difficulties; valuation itself does not read difficulty directly.

The kernel is not yet a campaign policy. Its native context includes foreign
information which cannot silently enter the fog-limited player observation;
Rules/world adapters and the policy/checkpoint identity remain open (decision
0007). No live original-AI round or whole-campaign parity is claimed.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
  python3 tools/ai_research_value_check.py --vectors /tmp/ai-research-value.txt \
  > /tmp/ai-research-value.json
cmp /tmp/ai-research-value.json docs/evidence/ai-research-value.json
cmp /tmp/ai-research-value.txt crates/engine/tests/fixtures/ai-research-value.txt
cargo test -p engine --test ai_research_value
```

## Research Rules/world adapters (v0.10, #106)

`ai-research-adapter.json` records 1,400 native advance scores, 1,400 eligibility
results and 84 complete research choices on the retained Original and FallRome
positions (seven civs, six difficulties). The install-backed Rust test decodes
these saves, parses their own Rules, constructs `ValueRules`/`ValueContext`, and
checks scores, gates, choices, final CRT state and unchanged world checksum.
Native scoring, eligibility, group and selection routines execute unchanged.
The numeric fixture contains only paths and derived numbers, with no assets.

The context uses the flags word **file @660 / native 0x607640**, not the distinct
options word at file @652. The fresh-world regression deliberately sets these
two words differently. Ownership masks and domain-2 live unit counts are
reconstructed before native execution; other caches are copied from the saved
inputs. The report preserves saved/refreshed naval totals: FallRome differs.
This tests the prepared mechanics context, not a complete native statistics
pass. Saved custom human-leader overrides are not loaded; traits come from Rules.

The separate leader-loader experiment executes original `0x41447d`, replacing
only section/row/string/numeric token readers. It verifies all 21 field-9 values
from each Rules file land in `0x606f4a +60*leader` (42 rows). The full scoring and
selection comparisons use no callee replacements. Original `0x490440` also
checks every encountered reference token without replacements: 90 Original,
52 FallRome. FallRome comments `*Ind` / `*E2` still denote slots 37 / 24, while
references omit the asterisk. The scoring adapter normalizes this annotation
and matches case-insensitively. General `TechTree`/AI v1 behavior is unchanged;
arbitrary comment relabelling versus native fixed identifiers remains outside
this bounded adapter comparison.

The native selector uses `0x4a2098` (zero leader-group flag) rather than the
broader `0x4a2111` player research gate. Flag 1 therefore blocks the native
selector but permits the player to request the advance. Both the asset-free
adapter test and the saved-input check retain that distinction. Missing or
malformed required scoring tables fail explicitly; a final text-only unit
annotation is accepted. No privileged inputs are added to `Observation`.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
  python3 tools/ai_research_adapter_check.py --vectors /tmp/ai-research-adapter.txt \
  > /tmp/ai-research-adapter.json
cmp /tmp/ai-research-adapter.json docs/evidence/ai-research-adapter.json
cmp /tmp/ai-research-adapter.txt crates/engine/tests/fixtures/ai-research-adapter.txt
CIVTOT_HOME=/path/to/CIVTOT cargo test -p engine --test ai_research_adapter_install
cargo test -p engine --test ai_research_adapter
```

### Built-in policy production comparison (#106, v0.10)

`tools/ai_production_compare.py` executes the complete original build selector
`0x47e26b` on prepared saved inputs, with **no replacement scoring callees**.
It restores the baseline memory for every live non-barbarian city and each of
six difficulties, seeds both original generators to 106 and records the
selected item and final generator states. Inputs include native-resolved
technology references, leader/group tables, full unit scalar fields
(including obsolescence, civ mask, hit-point scaling and Rules movement
multiplier), improvements/upkeep and the saved map/city/civ caches. City
accounting collection is off and presentation context is quiet. These are
prepared independent choices; they are not executions of complete native
turns or a reconstruction of all campaign caches.

The engine example collects both policies' production intentions through
the player interface, before the turn kernel's existing obsolete-build
replacement. A raw unit-ID mismatch can therefore still produce the same
upgraded unit; the percentages do not measure completed production. Its observation and private RNG differ from the
original's privileged context and shared RNG. `ai-production-comparison.json`
and `ai-production-choices.txt` retain **918 choices**:

| Input | Partition | Choices | AI v1 exact | Built-in exact |
|---|---|---:|---:|---:|
| Standard initial save | Calibration | 60 | 0 | 48 |
| FallRome | Holdout | 750 | 42 | 42 |
| std1 turn 01 | Holdout | 24 | 12 | 12 |
| std1 turn 10 | Holdout | 24 | 0 | 24 |
| std1 final | Holdout | 60 | 0 | 48 |

The standard archived holdout improves from 12/108 to 84/108 exact choices.
FallRome stays at **42/750 (5.6%)**: advanced worker/settler production,
development and scenario-specific planning remain substantial differences.
No acceptance budget was frozen and these percentages are descriptive. The
calibration changes were made using the standard initial position; the
remaining positions were retained for the reported holdout evaluation.
The retained std1 saves include the historical oracle/human workflow and are
not claimed to be controlled all-AI original campaigns.

```sh
cargo build -p engine --example ai_build_choices --release
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
  python3 tools/ai_production_compare.py \
  --engine-example target/release/examples/ai_build_choices \
  --holdout-root /path/to/retained/std1 \
  --vectors /tmp/ai-production-choices.txt > /tmp/ai-production-comparison.json
```

The report and vectors reproduced byte-for-byte after integration. The
retained private saves are identified by hashes in the report; obtaining
those exact archived inputs is required for the full reproduction.

### Military capture subkernels (#106, v0.10)

`capture-kernels.json` and `capture-kernel-vectors.txt` retain **843 native
checks**: loot `0x53adc6` (75), building attrition
`0x53d9ac..0x53da34` (192), and military population loss for non-barbarian
conquerors `0x53da34..0x53dc1f` (576). The instruction ranges use authored
caller frames and stop before city destruction/ownership transfer. A control
hook stops the size-one recapture exit; it replaces no callee or decision.
Cases cover both alternating masks, recapture, capture modes, positive
signed-byte city sizes, low/high treasury arithmetic, population caches,
human masks, city knowledge and saved power ranks. Final CRT states are
checked alongside values. No original game records/assets are retained.

An additional eight native checks at `0x53f522..0x53f55c` prove that city
byte +12 records the previous owner after capture; it is not an immutable
founder identity. They are retained as `owner_history_checks` in the report.

The Rust kernel test consumes every vector. Player tests cover defended-city
rejection without state/RNG change, occupation and transferred economy,
rehoming a lone defender, size-one destruction with route/wonder cleanup,
and an authored CITYTAKEN effect with independent order-log replay. The
explicit order preserves earlier `move` replay semantics. The enclosing
engine occupation transition remains partial: no native capital relocation,
civil war, technology plunder, civilization respawn, full diplomacy or cargo
handling is claimed. See decision 0007.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
  python3 tools/capture_check.py --vectors /tmp/capture-kernel-vectors.txt \
  --report /tmp/capture-kernels.json
cargo test -p engine --lib capture::tests
cargo test -p engine --test builtin_campaign
```

### Built-in opponent in the browser (#106)

`builtin-observer.json` and `builtin-observer.png` retain a real Chromium
observer demonstration on the standard save with seed 7 and the built-in
policy: **100 rounds / 101 frames**, 88 battles, 41 founding results and 25
occupations (seven razed). The order log contains no rejected orders. The
final frame is turn 143, checksum `95887f80394d960d`, with 43 cities and 174
units. All map rendering is the observer's own geometric artwork.

The existing `tools/test_observer_browser.cjs` checks fog, step/back,
play/pause, restart during seek, archive download/import, malformed archive
rejection and identical final replay canvas pixels. Separately, the CLI
install test requires all 51 frames from a 50-round built-in run to equal
verified order-log replay byte for byte. This demonstrates the resulting
engine opponent; it is not an original-game campaign comparison.

```sh
cargo run --release -p totctl -- observe \
  "$CIVTOT_HOME/Original/Ph_Auto2.SAV" --builtin --turns 100 --seed 7 --port 0
# Against the printed loopback URL, with external Playwright/Chromium:
node tools/test_observer_browser.cjs http://127.0.0.1:PORT
```

### Built-in campaign cohort (#106)

`ai-campaign-audit.json` retains **64 runs** comparing AI v1 and `builtin-1`:
three generated-world seeds × six difficulties × two policies (100 rounds),
two standard-save seeds × six difficulties × two policies (100 rounds), and
one FallRome seed × two endpoint difficulties × two policies (25 rounds).
Every case reaches its requested round count, independently replays its
complete order log and has zero rejected orders. All 36 generated runs also
restore a halfway checkpoint and require byte-identical continuation. The
scheduled authored-rules suite independently covers 32 seeds for each policy.

The built-in cohort makes 90 generated-world occupations, 254 standard-save
occupations and 114 FallRome occupations. Final city ranges and baseline
comparisons are in `docs/v0.10.0-readiness.md`. These are engine sustainability
and replay checks; they execute no native original turns and establish no
original campaign or AI-strength parity. Source hashes and numeric metrics
are retained; original saves/Rules are read only. Difficulty changes use the
typed editor on an in-memory copy. The mechanics cohort disables events;
the separate browser run uses normal sibling-event loading. FallRome takes
minutes under both policies; the shorter scenario window is explicit.

```sh
cargo build -p engine --example ai_policy_audit --release
CIVTOT_HOME=/path/to/CIVTOT python3 tools/ai_campaign_audit.py \
  --engine-example target/release/examples/ai_policy_audit \
  --report /tmp/ai-campaign-audit.json
```

### The original's production choice, mapped (track X, #119)

`0x47e26b` can be cut into fifteen parts and 14 inner seams: run part by part, with only the declared locals handed on, it gives the same scores, answer, memory and draws as the whole
routine in 5,808 native contexts (`original-production.md`, `original-production.json`, `original-production-scores.txt`). It uses the totals of the **last computed city**, because
`0x4c5268(city, 0)` compares its cache with itself. The lowest score wins. `tools/original_production_check.py --check docs/evidence` repeats everything in about two minutes.

Those 918 choices, and track P's contexts of A02, were made with city totals of zero (no computation had run before the call). They stay valid regressions. 48 of the 918 (`std1` turns 1 and 10) cannot be repeated
from the private fixtures: the saves are not in them.

### Production situation kernel (track X slice 2, #119)

[`original-production-situation.json`](original-production-situation.json) identifies the original executable and records coverage for the initial situation, census, room, early decision and defence.
The Rust replay matches all 1,536 synthetic single-map situations. The probe supplies the original's cached city totals and the answers at the ring, unit eligibility, stack and map boundaries.
`tools/original_production_check.py --situation --check docs/evidence` regenerates the report and vectors from unpatched ToT 1.1.

### Production eligibility kernel (track X slice 3, #119)

[`original-production-eligibility.json`](original-production-eligibility.json) records 1,510 synthetic unit, improvement and wonder queries and 199 of 210 branch outcomes in unpatched ToT 1.1.
Eighteen additional native controls reached the eleven spaceship outcomes outside the Rust replay. `tools/original_production_eligibility_check.py --check docs/evidence` regenerates the report and vectors.

### Production ring, sales and airlift (track X slice 4, #119)

[`original-production-effects.json`](original-production-effects.json) records 512 ring contexts and 1,024 post-defence contexts in unpatched ToT 1.1. The replay covers the ring gift, sales, airlift and interception order, and the city-slot value that reaches scoring.
`tools/original_production_effects_check.py --check docs/evidence` regenerates both evidence files. The kernel returns effects for the caller to apply.

### Home improvement scores and weights (track X slice 5, #119)

[`original-production-home.json`](original-production-home.json) records 1,317 native scoring contexts, 80 weighting controls and 24,785 eligible scores. The replay compares raw points, marks, weighted scores and both best choices.
`tools/original_production_home_check.py --check docs/evidence` regenerates both evidence files.

### War and coastal improvement scores (track X slice 6, #119)

[`original-production-war-coast.json`](original-production-war-coast.json) records 1,544 framed native contexts, 6,385 item scores, 343 ties, and 101 of 104 branch outcomes in the owned cases.
The Rust kernel computes the raw points and marked flag. The native probe also records the weighted score and running best. `tools/original_production_war_coast_check.py --check docs/evidence` regenerates both evidence files.

### Wonder scoring (track X slice 7, #119)

[`original-production-wonders.json`](original-production-wonders.json) records 1,418 synthetic contexts, 9,017 candidate scores and 207 of 208 branch outcomes. The replay compares raw and weighted scores, marks, both best slots and the defined rivalry inputs.
`tools/original_production_wonders_check.py --check docs/evidence` regenerates both evidence files.

### Envoy and trade-unit scores (track X slice 8, #119)

[`original-production-envoys.json`](original-production-envoys.json) records 1,173 native scoring contexts and 80 weighting controls. The replay compares 4,347 candidate scores, the unit-limit jump and all three best slots.
`tools/original_production_envoys_check.py --check docs/evidence` regenerates both evidence files.

### Unit scoring (track X slice 9, #119)

[`original-production-units.json`](original-production-units.json) records 1,536 native contexts, 15,807 scored candidates and 298 of 302 branch outcomes. The replay compares eligibility order, intermediate points, final scores and both outgoing best records.
`tools/original_production_units_check.py --check docs/evidence` regenerates both evidence files.

### Composed production chooser and wrapper (track X slice 10, #119)

[`original-production-composed.json`](original-production-composed.json) records whole native chooser comparisons for the independent Rust sequence. [`original-production-wrapper.json`](original-production-wrapper.json) records native queue, choice, stock and notice changes.
[`original-production-chooser-wrapper.json`](original-production-chooser-wrapper.json) records nine shared-world cases with the real Rust chooser driving the wrapper. The legacy chooser regression writes only scratch vectors. Each retained report gives its reproduction command and boundaries.

### Transient production state (track X slice 11, #119)

[`original-production-state.json`](original-production-state.json) records 1,088 native cases covering the last-city cache, best production, queue counts, founding flags, work requests and support. The independent tracker has a read-only world adapter.
`tools/original_production_state_check.py --check docs/evidence` regenerates both evidence files. The tracker adds no serialized fields.

### Experimental production calls (track X slice 12, #119)

Generated `original-units-1` campaigns call the chooser and wrapper through the city and strategy passes. The [runtime record](../tracks/fragments/X.md#slice-12--experimental-production-calls) describes the call sites, the modeled inputs and the gaps in the live projection. The [campaign golden](original-units-campaign-v1.json) records the resulting deterministic engine replay. The native evidence covers individual call contexts and their composition.

## Playable-client UI discovery (v0.11, second pass, #107)

`ui-discovery.json` records source identities, private screenshot hashes and
33 inspected route groups from the installed ToTPP reference UI. The manifest
contains 115 references to 112 private capture filenames with 111 unique content
hashes: the improvements panel and return after cancelling sale are identical.
All retained capture/source hashes were rechecked for the planning candidate.
Owner acceptance of the prototype and first scope is recorded alongside the
explicit native-coverage limits; this is not playable-client validation. Routes,
reinspection procedure and explicit gaps are in `docs/ui/discovery.md`.
Three sessions used copied install/Wine directories on an owned Xvfb display;
no RAM or presentation patches were applied. Original screenshots and the
generated human save remain outside Git. This is visual workflow evidence,
not unpatched-UI equivalence or automated pixel/next-turn parity.

The routes include map/city/production, distinct science-goal and required
project-choice screens, rates/revolution, FallRome foreign-report/refusal/
presentation entry, fresh standard setup, founding and scratch save/reload.
The reload retains the visible selected research project. Overwrite refusal
returns to the chooser; full persistence fidelity is not established.
The second pass adds worker/specialist edits, purchase and sale cancellation,
support/happiness panes, city navigation and a production change; advisor/world
reports and standard/scenario score forms; plain-dialog negotiation through
peace/advance exchange and intelligence; Fantasy unit transfer; classic custom
scenario labels/resources; Lua-extension and authored-invalid-file rejection.
An explicitly focused revolution question followed by Escape alone yields the
revolution notice and Anarchy in the installed reference. It is not proof of
unpatched equivalence or a general rule for every dialog. A later government
chooser leads to rate review and a newspaper notice in the small standard case.

`docs/ui/client-prototype.html` and its map/city/report/diplomacy PNG previews are authored
design fixtures, not reference screenshots. Their proposed interactions and
browser-only validation are recorded in `docs/ui/client-design.md`.
`docs/ui/screen-contracts.md` separates proposed interface/decision contracts
from reference observations; `docs/ui/client-milestones.md` records the owner-
accepted first scope and live decomposition (decision 0005, 2026-11-06). Later
release versions, dialog redesigns and sustained-play/native-parity acceptance
remain explicitly unassigned or unproven.


## Installed-art client prototype (#107, v0.11)

`client-artwork.json` records eight installed Original-profile source hashes,
browser-decoded dimensions and five numeric foreground/transparency samples.
The local tool reads selected BMP/GIF files from `CIVTOT_HOME`; no artwork,
extracted sprites, base64 data or installed-art captures are committed.
`docs/ui/asset-preview.md` documents the measured crop/matte recipes, explicit
lookup policy and limits. These are visual prototype examples, not a complete
original renderer, palette/adjacency decoder, scenario adapter or game client.

Re-derive with a local preview server and optional Playwright:

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/preview_client.py --profile Original
NODE_PATH=/path/to/external/node_modules node tools/test_client_artwork.cjs \
  http://127.0.0.1:8765 /tmp/client-artwork.json
```

The check verifies served bytes against the manifest, foreground/transparent
sample pixels, zoom, simulated move/redraw, citizen imagery and all main screens.
The JSON contains no original pixels. Install-free selection, fallback and
bounded-route tests run through `tools/test_preview_client.py` in make test/CI.

## Desktop toolkit feasibility (milestone 10, #126)

`desktop-feasibility.json` retains numeric reports/source hashes for the isolated
SDL2 application: native Linux and Windows, shared Original artwork loader,
scripted accented-name fixture, real OS input/focus/resize/close and packaged
launches. Windows ran on the actual Windows host, not Wine. All original pixels,
fonts and executable/DLL packages stay outside Git. Timing-dependent counters
are observations rather than golden byte-parity assertions. Commands, dependency
notices and explicit limitations: [desktop feasibility](../ui/desktop-feasibility.md)
and [spike README](../../tools/desktop-spike/README.md). This is not human gameplay
or a full native-renderer claim.
## Playable human clients (milestone 10, v0.12 released)

`client-atlas-v1.json` retains numeric identities/dimensions/opacity/fingerprints
for the 141 Original-profile crops used by both clients. Regenerate/check with
`CIVTOT_HOME=... cargo test -p totui installed_atlas_matches`; an explicit
`TOTENGINE_ATLAS_MANIFEST_OUT` writes a candidate numeric manifest. A different
owned installation is supported but does not claim to reproduce this corpus.
No sprite pixels are retained.

`client-input-route-v1.json` is an authored/recorded 879-input generated-game
route (seed 2, 32×24, two civs, human 1, difficulty 0), with a ground battle
and city occupation by round 67. It contains no original map/save/artwork.
`CIVTOT_HOME=... TOTENGINE_ENCOUNTER_OUT=/tmp/client-encounters cargo test -p
totui generated_land_encounter -- --ignored --nocapture` reconstructs private
before/after engine checkpoints. Existing built-in policy authored the route;
this is automation evidence, not human-play acceptance or a new AI port.

`playable-client-checks.json` retains cross-client/cross-platform checkpoint
hashes and exact scope/status for real browser and native-window input checks.
The browser/Linux extended routes match pending-choice continuation and
combat/capture results byte-for-byte; Windows ten-round checkpoints match.
Stopped Windows package attempts are explicitly recorded, not counted as passes.
Reproduction, packaging, owner acceptance and limits:
[`v0.12.0-readiness.md`](../v0.12.0-readiness.md). The original AI completion
program remains gated behind full playable-client completion.

## City citizens (v0.13 in progress)

`citizen-edits.json` and `citizen-edit-vectors.txt` retain 1,548 raw original
worker/specialist edit comparisons from unpatched civ2.bak: worker entry/stop
0x4dddc6/0x4ddec9, specialist entry/stop 0x4dd19f/0x4dd24d. UI current-city
access returns synthetic city 0 and the small-city message is recorded; native
branches and packed helpers run unchanged. Original arithmetic is compared at
a synthetic packed-field boundary, not a complete city/window transition.
The population-five role restriction executes in those original cases.
Re-derive with tools/citizens_check.py (Unicorn outside Git, CIVTOT_HOME); the
Rust regression test consumes numeric vectors without assets.

`client-atlas-v2.json` adds four measured People.bmp crops to v1's 141 sprites;
`city-citizens-v1.json` records generated turn-72 population-five fixture and
role/continuation/navigation checkpoint hashes, actual browser/Linux input
comparisons and explicit remaining platform/manual gates. All retained data is
numeric or authored input; original screenshots, sprites, maps and saves stay
private. Scope, exact commands and limits: [v0.13 readiness](../v0.13.0-readiness.md).

## Playable-client control corrections (v0.13 preparation)

`client-controls-v1.json` records the generated-warrior activation/movement
regression, original manual and installed-menu source identities, twelve matching
real-input checkpoints across browser/Linux/Windows, and presentation-only
blinking checks. `client-input-route-v2.json` translates the older UI shortcuts
without changing its generated engine trajectory; the v1 artifact stays intact.
Sources and limits: [original controls](../ui/original-controls.md). Reproduction:
[v0.13 readiness](../v0.13.0-readiness.md#reproduction).
Historical status of the rejected preview: owner retesting was pending; these
checks did not complete the human gate. The replacement build subsequently
received the separate owner acceptance recorded below.

## Original selection study after rejected preview

`ui-selection-study-v1.json` records nine directly inspected reference observations
from normal production/play in a private copied ToTPP installation. It includes
source/configuration identities, 22 key capture hashes and 48 temporal captures;
no images/assets/saves are committed. The one-setting indicator-patch comparison
has an explicit negative/uncertain result rather than an unpatched UI claim.
Read [the study and replacement contract](../ui/selection-and-movement-study.md).
The prior control-check evidence does not cover switching units by mouse while
Moving and does not satisfy the owner's selected-unit blink requirement. The
owner rejected that preview. No client code was changed during this study.

## Revised client selection contract implementation

`client-selection-v1.json` records the normal-play two-unit fixture and new
browser/Linux/Windows checks after the rejected preview. Selection-only actions,
stack choice and zoom/resize retain the whole checkpoint. Movement, skip and
next-turn results match across all adapters. Sprite-body pixels, rather than an
arbitrary marker, verify selected-unit blinking and hidden-phase activation.
`client-input-route-v3.json` adds explicit actor identities to the historical
879-input route and reproduces the same battle/capture/final game checkpoints.
Reproduction and 2026-11-07 both-client owner acceptance: [v0.13 readiness](../v0.13.0-readiness.md).
The reference-study facts and configured-ToTPP limits remain unchanged; the new
automated checks are not human acceptance or a claim of full original UI parity.

## Post-v0.13 asynchronous browser focus ordering

`client-focus-order-v1.json` records #146: delayed older focus refreshes may not
overwrite newer blur. Its controlled Chromium request/event route fails against
the unchanged v0.13 release and passes with focus-event epochs, followed by the
ten-round/pending-choice continuation route. It controls presentation HTTP and
window events only, not game state; physical OS focus transitions are outside
this synthetic-event regression. Released v0.13 evidence/tag stays unchanged.

## City production arithmetic and confirmed transactions (v0.14 work)

`city-production-v1.json` / `city-production-vectors.txt` retain 4,091 comparisons
against unpatched `civ2.bak`: 1,800 hurry prices, 1,024 shield-retention contexts,
42 sale values, 344 confirmed purchase ledger/shield writes, 102 confirmed sale
refund/building/flag writes, 125 treasury/disorder admissions and six standard
already-sold gates, plus 648 accepted transitions across 162 prepared switching
sequences. Purchases also compare rebasing the captured shield budget. The tool executes the original clamp, category capture and
packed-building helpers; current-city index and name formatting are explicit
UI substitutions. Confirmed fragments stop before redraw/refresh/notifications.
Engine regression checks actual WorldState buy/sale methods, including effects
on treasury, shield boxes and building masks, plus atomic stale/ownership/funds
rejections. Human/controller tests cover recorded-play funding, purchase before
creation, completion next phase, sale, cancel and checkpoint continuation.

This is not complete native city-window/dialog parity. The original retains an
initial category/shield budget independently of the current production item; its
engine owns and records this budget, captures on the first accepted switch,
rebases on buying, clears on close/navigation/turn and restores through replay.
Controller tests cover draft cancellation and return-to-original restoration.
Auxiliary native queued-unit fields and complete window lifecycle parity are
outside these isolated comparisons; actual adapter checks remain a release gate.
Scope: [v0.14 city production](../ui/city-production-milestone.md). Reproduce:

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
  python3 tools/city_production_check.py --gold /tmp/city-production.json \
  --vectors /tmp/city-production-vectors.txt
cargo test -p engine --lib city_production::tests
```

`client-city-production-v1.json` retains source hashes, authored UI inputs and
before/after checkpoint hashes for nine generated production scenarios. Actual
Chromium, Linux SDL/XTest and Windows SDL/SendInput each match all nine expected
full checkpoint results (27 comparisons). The fixture is generated through
recorded play, including treasury funding and natural building completion;
original resources and checkpoints stay private; the only committed original
game screenshots are the five owner-scoped reference captures in
`docs/manual/screenshots/original/` (owner decision 2026-11-25). It covers poor
purchase rejection, buy/sale cancel/accept, category-switch draft cancellation,
accepted penalty, restoration after active-context reload and city close. The owner accepted the requested both-client production routes on 2026-11-07
(“great, it works, let us continue”). Independent review #155 returned AGREE;
v0.14.0 was released at exactly `5e3be851782a5b4b9bc253d127f1b27212dad50a`.
Reproduction/current gates:
[v0.14 readiness](../v0.14.0-readiness.md).

The same v0.14 artifact also records 63 expanded previous-route checkpoint
comparisons: 21 each on Chromium, Linux and Windows, covering citizens, two-city
navigation, selection/resize/exhaustion, battle/capture and ten-round/pending
choice continuation. Historical v0.13 evidence is retained unchanged.

## City information panel study and happiness stages (v0.15 work)

`city-panels-study-v1.json` records eleven private capture identities, source
hashes and five bounded observations of original Info/Support/Improvements/Happy
panels. A new copied install/prefix ran on an authenticated private X display;
no owner game or original install was driven. Happy omits unchanged stages;
Roma → Rhegium retained Happy and the return retained Improvements. Info's
commodity text and native unit-list actions remain explicit later work. Images
stay outside Git; native ToTPP UI is not claimed as unpatched equivalence.

`happiness-stages-v1.json` / `happiness-stages-vectors.txt` retain 1,280 original
normalized snapshots across 256 contexts, 240 with stage changes. The original
five normalization calls return base/luxury/building/military/wonder results.
The engine's final result now reuses the same five-stage kernel and still
matches the previous final arithmetic. The existing probe's garrison-input
substitution boundary remains explicit; map lookup and icon interpretation are
not established by these numeric snapshots. Reproduce with Unicorn available:

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
  python3 tools/happiness_stages_check.py --gold /tmp/stages.json --vectors /tmp/stages.txt
cmp docs/evidence/happiness-stages-v1.json /tmp/stages.json
cmp docs/evidence/happiness-stages-vectors.txt /tmp/stages.txt
cargo test -p engine --lib happiness
```

Scope and remaining acceptance: [city information milestone](../ui/city-information-milestone.md).

`city-double-click-v1.json` records the own-city entry follow-up: 118 full
checkpoint comparisons across actual Chromium/Linux SDL/Windows SDL input,
including a delayed first browser click at a scaled viewport. Source hashes
and the final third-click guard's separate shared/SDL test scope are explicit.
Generate the citizens mature fixture as above and pass it through
`TOTENGINE_CITY_OPEN_FIXTURE` to each client input checker. No original saves,
assets are retained in Git and the only committed original screenshots are the
user guide's five scoped reference captures. Owner panel approval is recorded
separately from automated double-click validation.

First independent review #162 blocked that candidate on browser races #166/#167
and recorded five follow-ups. `client-v015-review-r2.json` records all seven
fixes, source hashes and validation: 45 current Chromium / 39 Linux full
checkpoint comparisons, controlled busy-input/opponent-timer regressions,
discriminating ready-unit and eleven-to-ten sale tests. Windows results remain
pre-review evidence. The browser checker automatically includes the new race
helper when `TOTENGINE_CITY_OPEN_FIXTURE` is set. Original source hashes/counts
above stay historical; independent owner-launched re-review is required.

Round two verified the first fixes and blocked SDL batch invalidation #171,
with follow-ups #172–#174. `client-v015-review-r3.json` records the current
adapter fix, reconnect recovery, non-Info panel reload and CityInfo upkeep/
wonder integration coverage. Native event-pump and ready-unit batch tests keep
stale gameplay rejected while canceling the gesture. Actual Chromium/Linux
perform 54/47 full checkpoint comparisons, including eight panel reloads and
browser recovery after two failed tick attempts. Windows QA stopped at its
initial foreground guard before input; prior results remain historical.
No new native arithmetic or human acceptance is claimed. The third review is
owner-launched; no tag is approved by the previous BLOCK verdicts.


## v0.15 released packages

`client-v015-release.json` records third-round AGREE #162, exact tagged SHA
`948b0d2b94d22315190c664340d080062629c8ea`, uploaded archive/manifest hashes
and final packaged input: 54 Chromium / 47 Linux SDL / 47 Windows SDL full
checkpoint comparisons. The final Windows run acquired foreground focus and
completed; earlier guard-stopped runs above remain historical. Original assets,
fonts, saves and captures stay outside Git. Both archives include notices plus
a release-status/known-follow-up note; downloaded bytes match retained hashes.
Non-blocking #176–#179 remain open. The release closes milestone 13/#157–#159,
not complete-client #94/#125 or original-AI gate #117.

## Client input and reconnect follow-ups (#176–#179)

The post-v0.15 fixes and real-input regression scope are recorded in
[client-input-recovery-v1.json](client-input-recovery-v1.json). A queued invalid
second click remains authoritative over a later third event; a disappearing
entry clears its pending edit; map/setup checkpoint loads reset the city panel
to Info while an open workspace retains its panel/page. Browser refreshes may
finish an already advancing opponent round through tick POSTs; GET itself is
inert and reconnect never ends another human turn.

Run `tools/check_client_browser.cjs` with `TOTENGINE_CITY_OPEN_FIXTURE` set to a
private generated citizens `mature.cth`, and `TOTENGINE_PANELS_FIXTURES` set to
the generated panel routes. `tools/check_city_gesture_races.cjs` holds the first
click POST across invalid detail-2 and valid detail-3 events, combines a canceled
queued edit with two failed tick attempts, and holds the original tab while a
fresh tab completes opponents. It compares each result with the ordinary-round
checkpoint. Both browser and native panel helpers also check map-load Info and
open-workspace Happy retention against the original saved production context.
The shared Rust tests cover failed loads, setup loads and list-page retention.
No new native format/mechanics claim, release or human acceptance is implied.

## Combined client resources and recovery (milestone 14)

[client-foundation-v1.json](client-foundation-v1.json) records the integrated
production source, both verified package manifests, real Chromium/Linux/Windows
original/demo input and 26 + 7 matching output checkpoints. The Windows run
includes the map-load Info/open-workspace Happy recovery check; the browser
retains all seven request-race cases. [Readiness and owner previews](../client-foundation-readiness.md)
keep automation separate from human acceptance: the owner deferred #210, so no
new version, frozen candidate, independent review or release is claimed. The
older individual-feature records remain historical validation snapshots.

## Client setup feedback: Quick Start, random seeds and demo labels

[client-quick-start-v1.json](client-quick-start-v1.json) records #213's actual
Quick Start/research/legacy-save browser route, shared-client checks and seven
fixed-seed demo checkpoints unchanged in Linux desktop input. Demo names are
presentation aliases; original rules, demo rules and checkpoint identities are
preserved. Owner preview hosts and launchers use the rebuilt packages. Earlier
combined foundation evidence remains a historical snapshot, not acceptance of
these later feedback changes. Human/release gates #210/#211 remain open.

## v0.16.0 candidate: resources and recovery

[client-v016-candidate.json](client-v016-candidate.json) and
[readiness](../v0.16.0-readiness.md) record the versioned candidate checks,
rederived fixtures/campaign, package hashes and explicit owner acceptance #210.
The campaign golden was regenerated at v0.16: only its engine-version header
changed, with all other bytes and final fingerprint unchanged. Versioned
checkpoints do not imply cross-version migration or native SAV import/export.
The exact candidate SHA and independent verdict are authoritative on the live
milestone review issue; neither human acceptance nor this evidence launches a
review or creates a tag. Earlier client-foundation and Quick Start records
remain historical preview validation.

## v0.16.0 release closeout

[client-v016-release.json](client-v016-release.json) records first-round Kimi
AGREE on #216, the exact reviewed/tagged SHA, archive/package checksums and
verified downloaded payloads. Published binaries/art match the reviewed
candidate; additive RELEASE.md records approval and known limits. Later fixes
for #217–#219 are unreleased and do not alter the immutable tag/assets. Owner
previews/games remain preserved; full client/AI/scenario claims remain limited.

## Scenario corpus inspection (milestone 15)

[scenario-inventory-v1.json](scenario-inventory-v1.json) is a compact, reproducible
view of the five private corpus entries: input/sheet identities, structural
probe counts, lexical macro requirements and implementation gaps. Generate it:

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_inventory.py --compact --out /tmp/scenario-inventory.json
# Exit 1 is expected: Midgard/location and Roman/trailing-content diagnostics; report is retained.
cmp docs/evidence/scenario-inventory-v1.json /tmp/scenario-inventory.json
```

Omit --compact for all line diagnostics; the compact view retains exact full
report size/hash, totals and eight examples. No original bodies are committed.
[Inspector/schema](../scenario-inspection.md) and
[first entry contract](../scenario-entry-contract.md) keep parsing distinct from
runtime admission. Reports retain all five entries; three have report-available
inspection. Midgard/location and Roman Civil Wars/trailing-content diagnostics
make those two incomplete, without proving native invalidity. None is admitted for
full simulation/human entry. Original events include compound/endgame behavior;
FallRome/Roman technology effects remain skipped, Midgard framing/maps remain
partial, and Warring States requires unimplemented Lua/extended state. These are
current coverage findings, not newly verified native behavior or a game port.
The existing format golden corpus remains byte-identical after snapshot-helper
extraction, including CR/LF and Latin-1 line handling.

## v0.17.0 scenario-inspection candidate

[scenario-v017-candidate.json](scenario-v017-candidate.json) and
[readiness](../v0.17.0-readiness.md) separate the read-only tool/conditional
contract from runtime admission. Current thirty inspector + thirteen existing
Python tests and full unchanged install goldens pass. The second-round reviewer
reproduced 265 Rust tests in both debug/release, strict Clippy and 32 seeds/policy;
these runtime files are unchanged in the third candidate. No new GUI-package or native-gameplay
claim follows. The rederived campaign changes only its engine-version header;
old owner binaries/saves remain preserved. Direct new-suite CI wiring requires
workflow-scoped credentials (#221); make test runs the suite locally.
Round-one #224 findings #225–#230 are fixed: structural failures affect entry
status/exit, huge location tokens cannot abort reports, audit metadata is
validated, misplaced directives are visible and scanner work/vocabularies have
entry/shared budgets. Re-derived corpus counts/input hashes are unchanged;
producer/full-report hashes and incomplete inspection statuses are refreshed.
Round-two #232/#233 reject stray terminators in every non-payload phase and
inspect inactive trailing content under the existing budgets. Active event
counts stay unchanged; Roman Civil Wars now has a trailing-content diagnostic.
Kimi K3.1 Pro agreed in round three at exactly
`70dea8d7e61e74125c9faa027bf7a6abb7cbdaff`, now tagged/published as v0.17.0.
[Release record](scenario-v017-release.json) retains the exact reviewed report
hash and validation. No new client package or native gameplay claim follows.

Post-tag #235 suppresses angle-bracketed non-directive tail prose with a fixed
placeholder. Its full/compact regression fails on the released scanner and
passes with the fix. Current compact producer/full-report hashes are refreshed;
all five corpus entries (including diagnostics/counts/support) remain identical
to the release. The release/candidate artifacts retain the historical hashes.

#### Rate dialog opening and who calls the rate/government handlers (#194/#195)

Static decode of `0x40a6c3` (the dialog constructor `0x40b783` runs): before the
single `0x409704` pass it rewrites the civ's science/tax bytes (@27/@28) directly
with three loops: while tax exceeds the cap, tax -1 and science +1 if science is
below the cap; while science exceeds the cap, science -1 and tax +1 if tax is below
the cap; while luxury (10 - tax - science) exceeds the cap, tax +1 if below the cap,
else science +1. It also sets a dialog-changed flag (+0x7ac) on each adjustment.
`engine::rates::open_normalize` transcribes this and is checked for legality and
idempotence on legal splits, not against executed vectors. `0x40b8a7` (cap test that
opens the dialog when a share exceeds the cap) and `0x40b783` are event-action
handlers reached through the dispatcher `0x468ade`, not a per-turn check. The
engine opens a required `Decision::Rates` only after a government is chosen,
matching the setter `0x52522f`.

## Milestone 16 real-input route (#196)

[client-government-route-v1.json](client-government-route-v1.json) summarizes the
recorded science/rates/government route replayed through real SDL (Xvfb/XTest) and
Chromium input: 69 steps, nine checkpoints, byte-identical in the recorder and both
clients, with the dialog title checked after every step. Recorder, runners and
commands: [v0.18.0 readiness](../v0.18.0-readiness.md). Windows input and owner
acceptance are not part of this evidence.

## Civilopedia text structure (#201)

[pedia-structure-v1.json](pedia-structure-v1.json) summarizes every `Describe.txt` of the
reference install (root, five rulesets, three scenarios): size, SHA-256 and, per section,
entry count, index length, described entries and unresolved index values. Counts and hashes
only; the copyrighted text is never committed. Reproduce:

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/pedia_inventory.py --out /tmp/pedia.json
cmp docs/evidence/pedia-structure-v1.json /tmp/pedia.json
CIVTOT_HOME=/path/to/CIVTOT cargo test -p tot-kit --test pedia_install
```

The Rust decoder and the Python inventory are independent implementations and agree on every
count. The file's own header documents the format; shipped files deviate in two harmless
ways (index numbers without the trailing comma, and indentation), recorded in
[the milestone note](../ui/reports-milestone.md). Whether the native loader tolerates the
same deviations was not verified.

## Multi-map framing (#331)

Static decode of `civ2.bak`. The map header's RAM mirror is `0x6705a0`; its
`raw[7]` (u16 `0x6705ae`) is the highest map index:

| VA | what it does |
|---|---|
| `0x56fa9d` | writer: header (16 B), then for `m = 0..=raw[7]`: select map `m` (`0x56e2c3`), the seven per-civ `raw[2]`-byte arrays, the `6 × raw[2]` tile records, the 2-B resource seed |
| `0x56fcb1` | loader: the same loop (`0x56fea6..0x56ffa0`, bound `cmp eax=raw[7], [0x6762f8]; jl`) |

So a `0x32` file carries `raw[7] + 1` map blocks of `13 × raw[2] + 2` bytes,
then the `2 × raw[5] × raw[6]` blob, the 10240-B landmass table, units and
cities. `raw[3]` is not the map count (#58). Every classic file in the corpus
has `raw[7] = 0`; Midgard has `3`.

Checks on the installed Midgard files (re-derived by
`crates/engine/tests/scenario_multimap_install.rs`):

- With four maps, `Midgard.SCN`, `Oc_Auto.SAV` and `Oc_Auto2.SAV` frame: every
  city slot holds a valid name (8, 8, 10). With one map, nothing frames.
- The landmass table lands right: 38 of the 40 landmass ids on map 0 have their
  exact tile count at table entry `+0` (0 of 40 with the one-map framing).
- Unit byte `+4` is the unit's map: all 70 on-board Midgard.SCN units stand on
  a unit-flagged tile (`+1 & 0x01`) of that map, and only the 51 map-0 units
  do so on map 0 (Oc_Auto2: 79 of 79). City word `+4` is the city's map:
  8 of 8 Midgard.SCN cities stand on a city-flagged tile of their map.
  Oc_Auto2's Edgetown (map 0) is the one city whose tile lacks the flag; why
  is not decoded.

### ToTPP 0x33 framing (#331)

ToTPP's `0x33` files use the same structure with one difference: each map
block is `14 × raw[2] + 2` bytes — the classic seven per-civ arrays, the 6-B
tile records at `+7 × raw[2]`, then one extra byte per tile (values 0/1/2
almost everywhere; meaning not decoded), then the 2-B seed. Checked on the
four Warring States files (`raw[7] = 1`, two maps), re-derived by
`crates/engine/tests/scenario_multimap_install.rs`:

- The blobs end at 831,216 in all four files; units (40 B) and cities (92 B)
  framed by the @698/@700 counts follow, and every city slot holds a valid
  name (120, 120, 122, 132).
- Landmass table: 15/21 (map 0) and 14/20 (map 1) landmass ids have their
  exact tile count at entry `+0`; 0/21 with the old one-map framing.
- Unit/city fields are classic. Live units on a unit-flagged tile of their own
  map: 1441/1441, 1425/1425, 1403/1440 (deiYan; why 37 tiles lack the flag is
  not decoded) and 1633/1635. Cities on a city-flagged tile: 116/120 in the
  pristine `.scn`, 132/132 in deiQin. Every city is on map 1; map 0 holds the
  armies (and towns modelled as unit types).
- The scenario parameter block sits at the classic `city_end + 1453 +
  60 × leaders`: all four files carry the same block there (word +0 `0x71`,
  increment −3, start −1404). The engine's calendar on it reproduces the
  saved years: Hu_Auto (turn 1, −1402) advanced gives −1399 at turn 2
  (deiYan's saved year) and −1372 at turn 11 (deiQin's).
- The pristine `.scn` and deiQin round-trip byte-identically.

After the cities, populated saves carry ToTPP's own block, then `LUAE` and the
Lua state (§T0-7); that tail is not decoded. Only one 0x33 scenario family is
installed, so the 14-B rule rests on it alone.

The engine plays map 0 only: at boot, units and cities on other maps become
dead slots (`id` / `city_id` 0), so record indices stay valid, and the
experimental preflight says how many were left out.

### Warring States: cities on the second map (#864)

All cities of the four Warring States files stand on map 1: 120, 120, 122 and 132, each on a tile of its own whose owner nibble is the city's owner. The engine plays map 0, so a booted world has
none; `totctl boot` lists the records of each map and names what is left out. 1,953 bytes after the cities (one human leader) stands ToTPP's section list: `u32` count, then `u32` length, a
four-letter name and the bytes (`UNIT`, `LAND`, `LUAE`), up to the end of the file or the classic `EVNT` block. The `LUAE` lengths of §T0-7 are 4 bytes short.
Re-derived by `crates/totctl/tests/boot_maps.rs`.

### Words of an event file (#866)

[`event-words.json`](event-words.json) and [`event-words-vectors.txt`](event-words-vectors.txt) retain 3,111 event files read by the original's parser `0x4d3e44` and asked by its evaluators or run by its dispatcher; 189 more were
refused for an unknown unit name. `ANYBODY` (`0x4d1240`), `ANYUNIT` (`0x4d139e`) and `ANYCITY` (`0x4d3a12`) are wildcards, each in its own kind of parameter; elsewhere they are names. `ANYONE` names nobody. A unit name means the first
type that bears it. Replayed by `native_event_words_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_words_check.py --count 300 --report docs/evidence/event-words.json --vectors docs/evidence/event-words-vectors.txt
```

### NEGOTIATION (#870)

[`negotiation.json`](negotiation.json) and [`negotiation-vectors.txt`](negotiation-vectors.txt) retain 1,009 event files read by the original's parser and 3,015 questions to its evaluator `0x4d3450`; the report adds the four places that ask it, 400 meetings `0x526aca` three ways each, and an ally's call for help `0x44b355`, which does not ask.
A matching clause forbids the talk, with or without actions. Replayed by `native_negotiation_vectors`; on the installed files by `fall_of_rome_forbids_the_west_romans_most_talks`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/negotiation_check.py --report docs/evidence/negotiation.json --vectors docs/evidence/negotiation-vectors.txt
```

### Negotiator (row 23)

[`negotiator.json`](negotiator.json) and [`negotiator-vectors.txt`](negotiator-vectors.txt) retain 803 event files read by the original's parser, whose events act through the dispatcher `0x4d3ae8` and the handler `0x5759da`, with both words of every clause after each step and the evaluator's answers between them.
Replayed by `native_negotiator_vectors`; on the installed file by `the_roman_civil_wars_lift_the_ban_on_the_gauls`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/negotiator_check.py --report docs/evidence/negotiator.json --vectors docs/evidence/negotiator-vectors.txt
```

### Options of UNITKILLED and CITYTAKEN (row 23)

[`event-options.json`](event-options.json) and [`event-options-vectors.txt`](event-options-vectors.txt) retain 1,509 event files read by the original's parser and asked by `0x4d32f7` and `0x4d399d`. `Defender Only` passes over a unit that dies in its own civ's turn; `Map=` is cut to the last map; `UnitType=Spy` is tested on the first event of the file alone. Replayed by `native_event_options_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_options_check.py --report docs/evidence/event-options.json --vectors docs/evidence/event-options-vectors.txt
```

### The events of a scenario's first turn (row 23)

[`scenario-opening.json`](scenario-opening.json) and [`scenario-opening-vectors.txt`](scenario-opening-vectors.txt) retain 1,200 starts from the round's guard `0x4744ed` on: a scenario that begins asks the seven routines of a round before the player's turn, a resumed save none. Replayed by `native_scenario_opening_vectors`; on the installed file by `installed_opening_events_lift_the_ban_on_the_gauls`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_opening_check.py --report docs/evidence/scenario-opening.json --vectors docs/evidence/scenario-opening-vectors.txt
```

### Cities and reputation in events (row 23)

[`event-cities.json`](event-cities.json) and [`event-cities-vectors.txt`](event-cities-vectors.txt) retain 1,800 event files read by the original's parser and asked by CITYPRODUCTION `0x5747e0` and CITYDESTROYED `0x5749f5`, or run by ModifyReputation `0x5755fc`; the report adds a FLAG that stands as a trigger and never runs. Replayed by `native_event_cities_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_cities_check.py --report docs/evidence/event-cities.json --vectors docs/evidence/event-cities-vectors.txt
```

### Gifts and advance groups in events (row 23)

[`event-gifts.json`](event-gifts.json) and [`event-gifts-vectors.txt`](event-gifts-vectors.txt) retain 2,000 event files read by the original's parser and run by BestowImprovement `0x575159` or EnableTechnology `0x567ba2`. Replayed by `native_event_gifts_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_gifts_check.py --report docs/evidence/event-gifts.json --vectors docs/evidence/event-gifts-vectors.txt
```

### Bribing a unit (#883, row 23)

[`bribe.json`](bribe.json) and [`bribe-vectors.txt`](bribe-vectors.txt) retain 2,500 contexts of `0x4a88c9`, the step of a Diplomat or Spy onto units in the open: who can be bribed, the price, who pays, the unit after it, a Spy's sabotage, and the events of BRIBEUNIT `0x574aeb`. Replayed by `native_bribe_vectors`; within whole visits by `native_staged_visits`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/bribe_check.py --report docs/evidence/bribe.json --vectors docs/evidence/bribe-vectors.txt
```

### The limits of a treasury at a turn start (#865)

[`treasury-limit.json`](treasury-limit.json) and [`treasury-limit-vectors.txt`](treasury-limit-vectors.txt) retain 3,000 runs of `0x4725c8`: before the unit upkeep the civ's gold is cut to 30,000, a debt below -16,384 becomes 30,000, any
other debt 0; civ 0 like the others. Replayed by `native_treasury_limit_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/treasury_limit_check.py --report docs/evidence/treasury-limit.json --vectors docs/evidence/treasury-limit-vectors.txt
```

## Scenario dates and labels (#330)

Static decode of `civ2.bak`; every claim below is re-checked by
`crates/engine/tests/scenario_dates_install.rs` against the installed files.

- **Formatter `0x46dca5(buf, date)`**. With game flag 0x80 (RAM `0x607640`,
  file @660) and a negative scenario increment (`0x5f5ea4`), a date counts
  months: the month is `date % 12` for a positive date and `11 + date % 12`
  otherwise (C truncating remainder), written as label `0x1a4 + month`
  (`Labels.txt` index 420..431, Jan..Dec), a space, then `|date / 12|` with
  no era. Otherwise the date is a year: `>= 0` writes label 1 ("A.D."), a
  space and the number; below zero writes `|date|`, a space and label 0
  ("B.C."). The era goes after the number for `date >= 0` only when
  `0x5d158c` (the CIV.INI "Language Preference", 0 for English) is nonzero;
  the engine uses the English order.
- The month branch appends the month and space to the global text buffer
  `0x62d3f0` and only the number to `buf`. Callers that pass `0x62d3f0`
  (wrapper `0x41b220`: city window title, status sidebar, Game.txt
  templates) get `"Dec 429"`; callers with another buffer (`0x41e0a0`,
  `0x41ee50`, `0x4b4aa0`, `0x4b52c1`, `0x4f384f`) receive only the number.
  The engine always shows month and year.
- The status sidebar (`0x53302b`) writes the population line, then the date
  via `0x41b220`; it shows no turn number. The load dialog preview
  (`0x41e037..0x41e0a0`) recomputes the date from the saved turn with
  `0x46da89` instead of reading the year field, which matches the oracle's
  observation that an edited year left the display unchanged (§T1-8 save
  writer). The engine likewise computes the shown date from the turn.
- **Labels.txt**: `@LABELS`, a count line, then one label per line from
  index 0. Scenario folders ship their own copy: Constantine renames label 1
  to "Anno Domini"; Fantasy and Midgard use "First Age"/"Second Age" and
  their own months; Sci-fi uses "A.P."/"P.E.". The client reads the profile
  folder's `Labels.txt`, else the root's; trailing blanks are trimmed for
  display (whether the original keeps them is not checked).
- **Load-time scenario flag** (`0x4615b4..0x46164a`): a file with flag 0x40
  or 0x80 runs with 0x80 set; 0x40 additionally clears flag 0x10, RAM
  `0x60763a` bit 15 and byte `0x607657` (the last two are not modelled);
  0x40 is always cleared. AE 1200 BC's `ae-1200b.scn` carries 0x50, not
  0x80; the parser previously skipped its scenario parameters and the engine
  used the standard calendar (4000 B.C.). Reading the parameter block for
  0x40 files at the same offset gives increment 5 / start −1204, exactly the
  values in `Ag_Auto.SAV`, which the original wrote after loading that
  scenario (flags 0x80, turn 1, year −1200). The engine now boots 0x40 files
  this way (`engine::loaded_flags`).

Installed starting dates: FallRome Dec 429 (five months a turn), Hannibal
Oct 219, Roman Civil Wars Dec 55, Constantine Aug 306 (turn 4), AE 1200 BC
1200 B.C. Month calendars print no era even for years before year zero, as
the original's formatter does. A scenario whose parameters are not located
(0x33 files) has no date; the preflight says dates show as turn numbers.
None of the installed scenarios that open is such a file.

### Saved round position (2026-11-19, #197)

This is a static decode of `civ2.bak` (the unpatched executable). The save
records where in the round it was written, and the loader resumes there. A
save offset `o` in the game block maps to RAM `0x6073ac + o`: turn @668 is
`0x607648`, as in §Anarchy resolution.

- **Fields.**
  - u8@678 (`0x607652`) is the multiplayer type, 0 for a single-player game.
    It is the same byte the scenario-leader count tests.
  - u8@680 (`0x607654`) is the player's civilization. The loader copies it
    to the viewer civ `0x67a6e0` (`0x461c09`).
  - u8@681 (`0x607655`) is the civilization whose step was running. The
    main loop writes it as each civ's step begins (`0x4745e4`).
  - The installed autosaves agree: `Original/Ph_Auto2.SAV` and `Ph_Auto.SAV`
    have 0/4/4 with human mask `0x10`, `Original/Ca_Auto2.SAV` has 0/1/1
    with mask `0x02`, and `FallRome/ROMFALL.scn` has 0/1/1 with mask `0x02`.
- **Loader, single player (`0x461d10`…`0x461d6c`).** The resume civilization
  `0x5d1570` is set to the player (`0x67a6e0`). In multiplayer
  (`0x461c31`) it is set to byte 681, or to the first civilization in play.
  The loader then clears `0x5d0a0c` (`0x461d71`).
- **Main loop (`0x474574`…).**
  - The civ loop skips every civilization below `0x5d1570` (`0x4745a5`), so
    the earlier civilizations have already moved this round.
  - For the resumed civilization, with `0x5d4fa0` = 0, it jumps past the
    per-civ turn-start step `0x4725c8` (`0x474b62`…`0x474b78`). That step
    holds the city phase and anarchy resolution. So spent movement and every
    city and treasury value stand as saved.
  - After that civilization it resets `0x5d1570` to 0 (`0x474cd1`…`0x474cdd`).
    Later civilizations run their full step, and the round closes as usual.
  - The round's turn-start event checks (TURN, TURNINTERVAL, RANDOMTURN,
    CHECKFLAG at `0x474516`…`0x47456f`) run only when `0x5d0a0c` is set and
    the round is not resuming (`0x4744ed`…`0x474510`). They don't run again
    for the loaded round.
- **Engine (`engine::scenario::resume_blocker`, `Game::scenario_human`).**
  - A plain single-player save played by its own player resumes. A plain
    save is one without scenario flags `0xc0` (`resume_blocker`).
  - The human moves first, with each unit's allowance less its saved spent
    byte (+10), clamped at zero. The human's turn-start step does not run.
  - The human's knowledge starts from its saved visibility bits, and out of
    sight from its remembered-improvement array (§Apollo; `0x10` road,
    `0x20` railroad).
  - Later civilizations and the round close follow the engine's round.
- **Not resumed:**
  - scenario files (flag 0x40), because beginning one sets the restart word `0x5d4fa0`, and the
    turn-start step runs;
  - multiplayer saves;
  - another civilization than the file's player;
  - Rules whose road multiplier is not 3, where the saved byte is not in the
    engine's thirds (§T1-3: ToTPP's FallRome byte is 15).

  All of these keep the fresh engine turn, and the preflight says which
  case applies.
- **Check.** `crates/engine/tests/import_resume_install.rs` runs on
  Ph_Auto2. It checks:
  - phase Human at revision 0;
  - the remaining movement of two in-memory moved units, one of them clamped;
  - every saved tile kept;
  - a checkpoint that replays.

  The autosave was written as civ 4's turn began, so none of its units had
  moved.
- **Known difference.** Ph_Auto2 shows one extra known tile, stored
  (27, 12), inside Madrid's radius. The engine's own sight model (decision
  0003) lets a city see its whole 21-tile radius, while the save says civ 4
  never saw that tile. The original's reveal rules are not decoded.
- **Unit test.** `resumed_save_keeps_remembered_improvements_out_of_sight`
  covers the remembered-improvement path on the synthetic save.

### Saves of a running scenario (#874)

[`scenario-resume.json`](scenario-resume.json) and [`scenario-resume-vectors.txt`](scenario-resume-vectors.txt) retain 2,000 ways of a game through the writer (`0x45f9aa`: 0x40 only for "Save as scenario"), the loader (`0x4615b4`, `0x461d10`), the end of a scenario's start (`0x4189d4`) and the round's guards
(`0x4744ed`, `0x474b62`). `0x4639bf` loads both kinds. The report also lists each installed file's kind, its events' marks and its units' spent bytes. The save's `EVNT` block stands 340 bytes after the scenario parameters (or their place); record word +0 names the trigger, +4 bit 0x20000000 a one-time event that has
happened. Replayed by `native_scenario_resume_vectors`; installed saves by `crates/engine/tests/scenario_save_install.rs`.

`crates/engine/tests/scenario_save_replay.rs` opens the installed `429dec.sav` as West Rome (321 units, 124 cities, 9,919 gold), takes one step, and lets a second process restore the checkpoint, end the turn and reach the same next checkpoint.
`TOTENGINE_WEST_ROMAN_SAVE=/path/to/save` runs it on another save of turn 0 with its `Rules.txt` and `Events.txt` beside it, as the lab's own (#882).

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_resume_check.py --report docs/evidence/scenario-resume.json --vectors docs/evidence/scenario-resume-vectors.txt
```

## Leader-trait slot sensitivity and the loaded-game presentation (#turn-50 follow-up, corrected)

The built-in research selection derives its leader modifier from Rules
(`LEADERS` column 9); the standalone native comparisons matched on that
basis because the harness writes the modifier into `0x606f4a +
leader*60`. This probe (`tools/research_trait_live_check.py`,
`docs/evidence/import-research-trait-live.json`) measures the slot's
score impact and what the prepared-save native paths do with it.
An earlier revision of this section claimed the live game presents an
all-zero table; that claim is **retracted** - the prepared-save driver
starts from zeroed emulation memory, and its zero readings were harness
defaults, not game behavior (review finding #431).

- **The slot matters.** Direct native comparisons on the standalone
  harness - leader-trait slot zeroed versus the Rules modifier written -
  differ in 56, 68 and 73 of 100 advance scores (leaders 0, 1, 2; Rules
  modifier +1 each). The research valuation's leader trait is not
  cosmetic.
- **The observed play paths never touch the table.** The nonzero control
  preloads all 21 trait slots with the Rules modifiers, then runs the
  same observation/input handoff, city-entry sequence and turn-44
  annual: every preloaded value survives unchanged at each point. These
  paths neither clear nor rewrite the trait table.
- **Consequence.** The engine's Rules-derived basis matches every
  behavior this probe can observe: nothing in the measured play paths
  modifies the Rules-populated presentation. Where the table's values
  come from in a real session (boot-time Rules population versus save
  restoration - the save carries 60-byte blocks for human leaders that
  the decoder skips) is not established by this probe and needs a true
  boot-path measurement. Static accessor references to `0x606f4a` show
  several index scalings (32/48/60 by call site), an open decoding
  detail; the harness's stride-60 convention is what the 12,800-value
  comparison validated. The earlier engine-divergence claim and the
  trade-turn staging decision it motivated remain under the owner's
  review; no engine change is implied by this evidence.

## Turn-start movement refresh at the civ-2 turn-50 boundary (#turn-50 continuation)

`tools/import_turn_start_refresh_check.py`
(`docs/evidence/import-turn-start-refresh.json`) reuses the measured
turn-49 trade-turn reconstruction so the probe's state is the checked
engine's staged snapshot context, restores the pre-order substitutions,
and runs the two native candidates for the movement refresh with write
hooks on the unit-record region. The published turn-50 refusal
measurement used the staged snapshot's stale end-of-49 exhaustion
record; this witness establishes the runtime state the orders actually
execute from. Byte-identical across reruns.

- **The annual refreshes movement.** The round-close entry
  (`0x4702fc`, completed) zeroes the spent byte (`raw[10]`, u8@10 —
  the decoded `moves_spent`) and the order counter (`raw[16]`) of
  every live slot (positive transient id at +30; deletion markers
  `-100*(civ+1)` and empty slots are skipped): the civ-2 mover's spent
  6 thirds writes `[6] -> [0]`. The flag word at +6 is stored back
  unchanged. One CRT draw; viewer caches unchanged; the only map
  writes are seven byte-1 bookkeeping flags (unit-presence and
  improvement mirrors reconciled after the round's moves — no terrain,
  visibility or owner byte moves, so no knowledge row changes).
- **The per-civ turn start clears done flags.** `0x4725c8` for civ 2
  (stopped at its first map write, before any AI order) rewrites the
  +6 word of exactly the live owner-2 slots within the snapshot's
  38-slot scan — `{0, 3, 8, 13, 23, 25, 27}` — clearing only bit
  `0x40` (PC `0x471d85`), plus a same-value rewrite at `0x4c1e8f`.
  Zero CRT draws. Its first map write is tile record 1271 (31,31)
  byte +2 — the open-meaning attribute byte — 64 -> 0 on a tile
  unseen by the viewer; presentation-scoped, not staged. The scan
  bound is the witnessed state's own array: units created after the
  snapshot (the engine's slots 38/39 by turn 50) are outside the
  witness; their flag bytes are already clear in the engine, so the
  staged clear is a no-op there.
- **The refreshed order matches the engine's refusal write shape.**
  The recorded southward order measured from the refreshed state
  (flag 0, spent 0, counter 0 — the refreshed mover record is
  retained verbatim in the artifact) returns 0 with mover writes
  `[[6, 0, 64], [16, 0, 1]]` — the done flag set by the refusal plus
  the counter bump, exactly the write shape `scenario::opponent_stack`'s
  refusal paths already apply — and the native origin-tile owner
  transition `[8771, 86, 38]`, measured from the probe's substituted
  tile input. In the engine this owner write is currently a no-op:
  the staged turn-49 hop (41,35) -> (42,36) runs the generic move
  path, whose destination owner claim is itself an unwitnessed staged
  reconstruction (the native's turn-49 trade measurement claims
  record 1420 at hop time and leaves record 1461 at owner 5 for the
  turn-50 refusal to claim), so the tile reaches the refusal already
  owned by civ 2 and the observable outcome matches. CRT unchanged;
  59 tiles retained.
- **Consequence.** `raw[10]` is spent movement; the annual zeroes it
  (matching the orig-A consecutive-save readings of acting units), and
  the attempt-20 reset's `spent := allowance` is the exhaustion marker
  for the rest of the round. Staged (2026-11-27): the naval-allocation
  route applies this refresh at the witnessed boundary — the annual's
  spent/counter zeroing at the turn-49 -> 50 close, the turn start's
  flag clears at civ 2's turn-50 pass start — and the re-admitted
  turn-50 zone case stages the southward refusal with its owner-byte
  claim; the route now replays civ 2's whole turn-50 pass with all 59
  human tiles retained. The turn-start map write is presentation-scoped
  out (open-meaning attribute byte, unseen tile); the annual's byte-1
  reconciliation scoping-out is an argument from the staged orders'
  witnessed tile writes and the engine's unit model, not a measured
  equivalence to the native's reconciliation pass.

## Civ 5's turn-50 order from the refreshed state (#444)

`tools/import_turn50_civ5_check.py`
(`docs/evidence/import-turn50-civ5.json`) answers the question left open
after the turn-start refresh witness: civ 5's order 2 on the naval-allocation
route, slot 19's fortified type-2 unit at (44,40) stepping south into its own
size-one city 9 at (44,42). The tool rebuilds the published staged snapshot,
places the civ-5 record and city, applies the measured annual round-close
reset and civ 5's per-civ turn start (`0x4725c8`), then runs the recorded
southward order through the native movement entry. Each control and refresh
case prepares a fresh emulator, then records its own tile, cache and observation
deltas. Reproduce with the Unicorn environment in `docs/environment.md`:

```sh
python3 tools/import_turn50_civ5_check.py --out /tmp/import-turn50-civ5.json
cmp docs/evidence/import-turn50-civ5.json /tmp/import-turn50-civ5.json
```

- **Control, no refresh.** The turn-49 pre-order record returns the published
  refusal: done flag `raw6` 0->64, counter 0->1, no movement spent, no tile,
  cache or observation change.
- **Refreshed state.** The order is **accepted**. Native moves the unit from
  (44,40) to (44,42), spends its 3 thirds, sets the done flag and direction,
  raises the order observation and updates civ 5's knowledge caches; the
  viewer's 59-tile explored count is unchanged. Applying the annual alone
  (done flag still set) or manually clearing the flag after the annual
  yields the same movement, tile changes and civ-5 cache changes. The
  annual's spent/counter reset is sufficient in this reconstructed state.
- **Consequence.** The refusal class measured on turn 49 does not carry over
  after the annual reset. The engine's plain-move resolution of this order
  matches the native movement: the staged route test now steps three times
  after the human ends turn 50, logs the two recorded orders and pins slot 19
  at (44,42) with no moves left — the same endpoint and 3-thirds cost measured
  here. The saved-view fallback is the projection boundary, not a movement
  divergence. Scope: the staged snapshot is the engine's construction, the
  native state after civs 2-4's turn-50 passes is not witnessed, and nothing
  is staged by this measurement.

### Linked pair at the checked turn-50 boundary

The installed route reaches the second order with slot 41 at the head of
the origin stack and slot 19 at its tail. The first civ-5 probe uses a lone
mover. The [linked-pair probe](import-turn50-civ5-pair.json) obtains the two
records, local tile fields, remembered improvements, city 9 and the CRT
state from the installed replay immediately before the fallback. It applies
those fields to the earlier prepared native context and runs the second
order with civ 5 active. It keeps the remaining prepared state and records
the host and display substitutes.

Slot 19 enters city 9 and spends three thirds. Both stack links clear.
Slot 41 keeps the origin occupied, so the only tile change is byte +1 at
record 1702 (2→3). Civ 5's remembered improvement changes at the same
record. The player's 59 explored tiles and full remembered-improvement
array stay intact. The city record and CRT state stay intact.

The result supports this move from the exported local state. The intervening
native turns and the broader civ-5 turn-start reconciliation remain open.
The engine regression still records the current fallback.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn50_civ5_pair_check.py --out /tmp/import-turn50-civ5-pair.json
cmp docs/evidence/import-turn50-civ5-pair.json /tmp/import-turn50-civ5-pair.json
```

### Civ 7's road approach and spent-in-place attempt

The [two-order probe](import-turn50-civ7-road.json) exports the engine
boundary before slot 33 moves southwest from (14,42) to (13,43). It
substitutes the three local tiles and cache values plus slots 7, 28 and 33
into the prepared native context. Slot 28's exported position matters:
the earlier prepared record still places it on the intermediate square,
which the replay has already vacated.

The road step moves slot 33, writes direction 4 and spent byte 1, updates
the two occupancy bits and civ 7's cache, and uses no CRT draw. The next
order attempts to enter (12,42), where slot 7 stands. It returns 1 and
spends the remaining two thirds, but leaves the mover at (13,43). It
takes one CRT draw from `b404d22d` to `a2731c3c`. There are no stack-link
changes, observation callbacks, tile changes or cache writes on this
attempt. The human retains 59 explored tiles and the same memory.

The schema-20 engine route currently keeps spent byte zero after the first
step and moves into the field stack on the second. These results bound
that divergence to the checked reconstruction. The broader native turn
sequence and turn-start reconciliation remain outside the probe.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn50_civ7_road_check.py --out /tmp/import-turn50-civ7-road.json
cmp docs/evidence/import-turn50-civ7-road.json /tmp/import-turn50-civ7-road.json
```

### Civ 7's later arrival from an unconnected road approach

The [arrival probe](import-turn50-civ7-arrival.json) runs the two witnessed
slot-33 orders, then compares the resident's record, destination tile,
cache bytes and CRT against the schema-21 replay. It substitutes the
exported slot-42 mover and its origin tile/cache. The intervening slot-40
order is outside this reconstruction.

Slot 42 moves west from (15,43) to (13,43). It spends three thirds, records
direction 5 and becomes the head of a two-unit stack over slot 33. The
origin loses its unit bit in the map and civ 7's cache. The destination
was occupied already. The CRT and the human's 59 explored tiles and
memory stay intact.

The checked engine replay takes the same step at a cost of one third and
falls back to ordinary observation. The difference is measured for this
local context. The probe does not establish a general road-entry rule.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn50_civ7_arrival_check.py --out /tmp/import-turn50-civ7-arrival.json
cmp docs/evidence/import-turn50-civ7-arrival.json /tmp/import-turn50-civ7-arrival.json
```

### First eastward order on the turn-51 route

The [turn-51 probe](import-turn51-east.json) exports the local state before
civ 2's first order on the schema-22 route. The engine has given slot 3
six thirds at (42,36), while the saved record's spent byte still reads
six. The probe prepares three independent native contexts from the export.
It runs the order directly, after the annual refresh, and after the annual
refresh and bounded civ turn start. Every order starts from the same CRT
value.

The annual refresh clears the spent byte. The civ turn start clears the
done flag before the first map-write boundary. The eastward order returns
0 in every case and leaves the unit at (42,36). It increments the attempt
counter, setting the done flag again when the civ turn start cleared it.
The order changes no tile or cache bytes and draws no CRT value. The
human retains 59 explored tiles. The staged engine instead moves to
(44,36) and falls back to 60 tiles. The comparison covers the reconstructed
callback inputs and refresh work up to the recorded native boundaries.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_east_check.py --out /tmp/import-turn51-east.json
cmp docs/evidence/import-turn51-east.json /tmp/import-turn51-east.json
```

### Turn-51 eastward retries

The [retry probe](import-turn51-retries.json) runs the refreshed first
refusal and verifies that the five local records, two tile records,
their remembered bytes and the CRT match the engine before its next
attempt. The engine reaches that boundary after five other orders.
The probe then supplies the same native movement order repeatedly.
It measures the counter without replaying those five orders or asking
native AI to choose a move.

Attempts 2–19 increment only the counter. Attempt 20 resets it to zero
and writes six spent thirds. Attempts 21 and 22 still return zero and
increment the counter with the spent byte at six. Every measured
attempt leaves the unit at (42,36) and the done flag set. The map,
remembered bytes and CRT stay intact, and the human retains 59 tiles.

Schema 23 currently falls back on the second attempt. The controlled
native inputs measure the retry response through exhaustion.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_retries_check.py --out /tmp/import-turn51-retries.json
cmp docs/evidence/import-turn51-retries.json /tmp/import-turn51-retries.json
```

### Turn-51 human input under supplied anchors

The [human input probe](import-turn51-human.json) exports schema-24's
state at the human's turn 51. The full unit, city, tile and memory
export stays private. A fresh native input preparation uses those
fields, the engine's research fields and CRT, and one supplied anchor
per case. It measures the selector, first input poll, an empty poll
iteration and the first Wait callback after that poll.

The native and engine selectors agree at all five anchors. The native
input poll retains 59 tiles and research target 1 with progress 4.
Wait sets the selected unit's deferred flag and preserves the tile,
memory and CRT values in each native case. From slot 9 it selects
slot 6, and from slot 26 in the city stack it selects slot 36.
The schema-24 engine rejects Wait on the three observed actors outside
the stack during candidate selection. For slot 26, the stack passes
candidate selection and the next-unit observation check rejects the
command. At anchor (61,5) the shared client cycles from slot 9 to slot
18 without adding a Wait to the checkpoint.

The supplied anchors, displayed state and running project are inputs
to this probe. The surrounding native turn sequence, city pass and
the provenance of the turn-51 viewport remain outside the comparison.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_human_check.py --out /tmp/import-turn51-human.json
cmp docs/evidence/import-turn51-human.json /tmp/import-turn51-human.json
```

### Turn-51 Wait cycle at (61,5)

The [cycle probe](import-turn51-wait-cycle.json) starts at the prepared
input poll with slot 9 selected and supplies 13 Wait commands. It records
the next selected slot and every deferral write. Commands 5, 9 and 13
clear the earlier deferrals and keep the current actor deferred. The
civ, unit and city records and the selected slot match after commands 5
and 13. The player retains 59 explored tiles. The tile fields, caches
and CRT stay intact across all 13 callbacks.

Schema 25 defers slot 9 and selects slot 6. Its second Wait is outside
the checked command, so the shared client cycles to slot 9 with the
same checkpoint. Native defers slot 6 and selects slot 26.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_wait_cycle_check.py --out /tmp/import-turn51-wait-cycle.json
cmp docs/evidence/import-turn51-wait-cycle.json /tmp/import-turn51-wait-cycle.json
```

### Turn-51 Skip at (61,5)

The [Skip probe](import-turn51-skip.json) uses fresh preparations at the
supplied (61,5) anchor. It dispatches Skip directly for slot 9 and, in
the second case, dispatches the first Wait and then Skip for slot 6.
Both Skip callbacks spend three thirds and set the last direction to
255 without moving the unit. The callback keeps its original active
slot. A separate call to the selector from that slot returns 6 in the
first case and 26 in the second, where slot 9 stays deferred.

The tile fields, memories and CRT stay intact. Schema 26 rejects both
Skip commands and preserves the checkpoint. The probe measures the
callback and selector in isolation from the larger native turn and
input loop.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_skip_check.py --out /tmp/import-turn51-skip.json
cmp docs/evidence/import-turn51-skip.json /tmp/import-turn51-skip.json
```

### Turn-51 northwest city departure

The [departure probe](import-turn51-city-departure.json) reaches slot 26
in the prepared input from (53,9) directly and from (61,5) after Wait and
Skip. In the second case the measured selector return is installed as
the active slot before supplying Northwest.

Both callbacks move slot 26 from (53,9) to (52,8) at a cost of six thirds.
Slot 36 remains in the city and the links between the two units clear.
The destination gains its occupancy bit and owner byte, and the human's
remembered-improvement byte gains the occupancy bit. The explored
count stays at 59 and the CRT stays intact. A separate selector call
from the exhausted unit returns slot 18. Slot 9 stays deferred on the
Wait-and-Skip route.

The installed engine regression matches the captured bytes and restores
the same focus on both routes. The shared client test exercises the
Wait, Skip and Northwest sequence and restores slot 18 from the private
checkpoint. The controlled preparation measures these callbacks rather
than the native turn sequence or operating-system input.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_city_departure_check.py --out /tmp/import-turn51-city-departure.json
cmp docs/evidence/import-turn51-city-departure.json /tmp/import-turn51-city-departure.json
```

### Turn-51 northwest continuation and field-stack boundary

The [follow-on probe](import-turn51-followon.json) composes the two
prepared city-departure paths. The measured selector chooses slot 18.
The probe installs that slot and supplies Northwest. Slot 18 moves
from (51,9) to (50,8), spends six thirds and records direction 6.
The callback reveals exactly one tile at (48,8), bringing the explored
count to 60. It clears the origin's occupancy, claims the destination
and writes the two matching remembered-improvement bytes. It draws
no CRT value. The separate native selector returns slot 36.

The installed engine regression restores after the city departure,
executes this order and matches the complete saved projection. The
shared client restores the post-move checkpoint with slot 36 selected.

The next callback moves slot 36 from (53,9) to (52,8) for six thirds.
It becomes the head of the field stack over slot 26. The city loses
its unit bit in the map and human memory. The 60 explored tiles and CRT
stay intact. The separate selector chooses slot 9. On the
Wait-and-Skip path it also clears that unit's defer bit, since it is the
only ready unit. The schema-27 engine rejects the stack arrival on
both paths and keeps the checkpoint.

The surrounding native turn and operating-system input remain outside
the prepared comparison.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_followon_check.py --out /tmp/import-turn51-followon.json
cmp docs/evidence/import-turn51-followon.json /tmp/import-turn51-followon.json
```

### Civ 5's turn-51 two-order exhaustion at the 60-tile boundary

The [civ-5 probe](import-turn51-civ5-exhaustion.json) starts from the
checked replay after the human's turn-51 orders and End Turn. It
installs the complete surface, seven memory arrays, unit and city
records, treaty rows and CRT before slot 30's first recorded move.
The export stays private. The report retains input hashes and the
changes from the two supplied native callbacks.

The northeast move from (41,41) to (42,40) spends three thirds,
writes direction 0, and updates occupancy and civ 5's matching cache
bytes. It draws no CRT value. The northward attempt toward the
slot-41 stack at (42,38) spends the remaining three thirds and draws
once from the CRT. Slot 30 stays at (42,40), with no stack, map, cache
or observation change from that attempt. Both callbacks retain the
human's 60 explored tiles and memory.

Schema 28 moves to (42,40) and leaves the saved spent byte at zero.
It then moves into the field stack and falls back to 61 tiles. The
native probe measures the two inputs under the supplied preparation.
It covers neither the preceding native turn nor AI order scheduling.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_civ5_exhaustion_check.py --out /tmp/import-turn51-civ5-exhaustion.json
cmp docs/evidence/import-turn51-civ5-exhaustion.json /tmp/import-turn51-civ5-exhaustion.json
```

### Civ 5's first turn-51 combat after exhaustion

The [combat probe](import-turn51-civ5-combat.json) uses the actual
schema-29 state after slot 30 exhausts and slots 32 and 35 move. It
supplies the complete surface, memories, records and treaty rows to
the prepared context, sets the exported CRT, and executes slot 41's
northward order from (42,38).

The native callback removes slot 3 at (42,36), spends three thirds
on slot 41 and records seven damage. Slot 41 stays at (42,38).
The native allowance routine returns six thirds before combat and
three after the damage, leaving zero after the three spent thirds.
The reciprocal treaty rows change from `0x405` to `0x202601` (2→5)
and `0x203601` (5→2) before the observation callback.
The defeated unit's tile and civ-5 memory lose their occupancy bits.
The report records 35 CRT draws and the observation callback.
The human retains all 60 explored tiles and the same memory.

On the checked engine route civ 5 wins the attack and the projection
falls back to 61 tiles in schema 29. The installed regression pins
this boundary. Schema 30 stages the captured records and treaties,
matches the observation and retains 60 tiles. Other civ-byte deltas
are retained as raw evidence outside the staged model.
The native probe runs a supplied order in the prepared context.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_civ5_combat_check.py --out /tmp/import-turn51-civ5-combat.json
cmp docs/evidence/import-turn51-civ5-combat.json /tmp/import-turn51-civ5-combat.json
```

### Civ 7 founds city 12 on turn 51

The [founding probe](import-turn51-civ7-founding.json) starts from the
schema-30 boundary after the measured combat and civ 6's pass. It
supplies the surface, seven memories, unit and city tables, treaty rows,
city counts, technologies and CRT to the prepared native context.
The raw export and native city name stay private.

The callback consumes slot 4 and adds city 12 at (16,46). The native
city has size one, flags 128, build item zero, a zero worked mask and
native ID 3. The founder receives the deletion coordinates (-800,-800)
and map word -800, and its ID clears. Civ 7's city count advances from
two to three. The site, fertility and occupancy changes and the seven
memory mirrors are retained in the report. The human keeps 60 explored
tiles, with the new city bit in memory at the hidden site.
CRT remains `075b2bb5`.

The installed schema-30 route founds the city and falls back to 61
tiles. The probe measures a supplied callback under preparation. The
surrounding native turn and its AI choice remain outside the probe.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_civ7_founding_check.py --out /tmp/import-turn51-civ7-founding.json
cmp docs/evidence/import-turn51-civ7-founding.json /tmp/import-turn51-civ7-founding.json
```

### Civ 7's slot-33 refusal on turn 51

The [slot-33 probe](import-turn51-civ7-stack.json) uses the schema-31
boundary after the founding and three further engine orders. The
prepared native callback receives the exported surface, seven
memories, unit and city records, treaty rows, city counts, technology
ownership and CRT. Slot 33 attempts to move southwest from (13,43)
toward slot 7 at (12,44).

Native returns zero. The mover stays in the origin stack, the
attempt byte rises from zero to one, and its order becomes 255.
Movement spent stays at three. The full surface, memories, cities,
civ records and CRT remain intact. The human keeps 60 explored tiles.
The schema-31 engine route moves the unit and falls back to 61 tiles.
The probe measures only the supplied callback.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_civ7_stack_check.py --out /tmp/import-turn51-civ7-stack.json
cmp docs/evidence/import-turn51-civ7-stack.json /tmp/import-turn51-civ7-stack.json
```

### Civ 7's slot-42 refusal on turn 51

The [slot-42 probe](import-turn51-civ7-slot42.json) uses the schema-32
boundary after the slot-33 refusal and slot 40's intervening move.
Slot 42 attempts the same southwest step from (13,43) to (12,44),
with slot 33 behind it and slot 7 at the destination. The native
callback returns zero and increments only slot 42's attempt byte.
Its order stays at 255 and its spent value stays at six. Both
stacks, the surface, all memories and the CRT remain intact.
Schema 32 moves the unit and falls back to 61 explored tiles.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_civ7_stack_check.py --slot 42 --out /tmp/import-turn51-civ7-slot42.json
cmp docs/evidence/import-turn51-civ7-slot42.json /tmp/import-turn51-civ7-slot42.json
```

### Civ 7's slot-33 retries on turn 51

The [retry probe](import-turn51-civ7-retries.json) starts from the
schema-33 state after both first refusals. It supplies 193 consecutive
slot-33 southwest orders from (13,43) to (12,44) to the prepared
native callback. All return zero. Only the unit's attempt byte
changes. It starts at one, wraps every twentieth refusal and ends
at 14. Its order stays at 255 and its spent value stays at three.
The surface, seven memories, city and civ records and CRT remain
unchanged after every call, with 60 human-explored tiles.

The 193-order length comes from the engine's 200-action cap.
The probe covers the supplied callbacks. The engine determines the
order selection, round close and route to human turn 52.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn51_civ7_stack_check.py --retries --out /tmp/import-turn51-civ7-retries.json
cmp docs/evidence/import-turn51-civ7-retries.json /tmp/import-turn51-civ7-retries.json
```

### Annual movement refresh into turn 52

The [round-close probe](import-turn52-round-close.json) supplies the
schema-34 state after the engine's action cap to the prepared native
annual callback. Its final deltas are 11 live unit spent bytes and two
attempt bytes, all cleared. It keeps all 60 explored tiles, all seven
memory arrays and the city records. Schema 34 retains the saved unit
bytes at this boundary. Schema 35 applies the measured refresh.

The single native CRT draw returns to `0046ec27` in barbarian city
selection. It counts 13 surface slots and advances to slot 13, past the
city extent, before the next chance check. The engine annual path
without event evaluation ends at the same state, `a4d02fa4`. Its
complete round ends at `ed499fd7` with the draw from turn-start event
evaluation. The native turn-start event scheduler is outside this probe.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn52_round_close_check.py --out /tmp/import-turn52-round-close.json
cmp docs/evidence/import-turn52-round-close.json /tmp/import-turn52-round-close.json
```

### Civ 2's turn-52 city pass and planning

The [civ-2 probe](import-turn52-civ2-pass.json) starts just before the
schema-35 engine city pass. It runs the prepared native turn-start
callback twice from the same boundary. Only city 8's food, shields
and build item differ between the native cases. The native AI tables
and allocation serials come from preparation.

In both runs the city callbacks visit slots 11, 8 and 3. With the saved
records, the type-15 birth appears between the callbacks for cities
8 and 3. With the live engine values for city 8, no unit is born. The
saved record has 3 food, 16 shields and item 15. The live city has
19 food, 22 shields and item 0. The engine's city pass advances that
live city to 21 food and 25 shields, with item 0.

The native city pass uses no CRT draw. Two calls after it return to
`005294cf` and `005294f3` in AI planning. The two native cases and
the engine pass all keep 60 explored tiles and the same human memory.
The engine city pass draws zero and retains its saved observation
records. Full native AI and the other prepared state differences
remain outside this comparison.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn52_civ2_pass_check.py --out /tmp/import-turn52-civ2-pass.json
cmp docs/evidence/import-turn52-civ2-pass.json /tmp/import-turn52-civ2-pass.json
```

### Human turn-52 field-stack input

The [human input probe](import-turn52-human.json) supplies the schema-35
turn-52 boundary. The native selector chooses slot 26 at (53,9) and
produces a stable result across all 2,000 map anchors. It chooses
slots 6, 9, 18 and 26 respectively 880, 49, 962 and 109 times.

Separate prepared callbacks set slot 26 active and the display mode
to Moving Units. Wait sets its deferral bit and selects slot 36.
Skip spends three thirds, sets the last direction to 255 and
selects slot 36 on the following selector call. Both keep all
60 explored tiles, all memories and the CRT. The native turn
scheduler and live input handoff are outside the prepared probe.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn52_human_check.py --out /tmp/import-turn52-human.json
cmp docs/evidence/import-turn52-human.json /tmp/import-turn52-human.json
```

### Human turn-52 slot-36 follow-up

The [slot-36 probe](import-turn52-slot36.json) supplies both schema-36
states after slot 26's first input. In each state the prepared native
selector chooses slot 36 at (53,9). Separate Wait and Skip callbacks
use that slot as the active unit in Moving Units mode.

Wait sets the deferral bit and selects slot 18. Skip spends three
thirds and writes direction 255, then selects slot 18 on the next
selector call. All four cases preserve the surface, all seven
memories and the CRT. The native turn scheduler and live input
handoff remain outside the probe.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn52_human_check.py --follow-up --out /tmp/import-turn52-slot36.json
cmp docs/evidence/import-turn52-slot36.json /tmp/import-turn52-slot36.json
```

### Human turn-52 slot-18 follow-up

The [slot-18 probe](import-turn52-slot18.json) uses the four actual
schema-37 checkpoint states after slot 26 and slot 36 have each
performed Wait or Skip. It supplies slot 18 as the active unit and
the Moving Units display mode for separate prepared Wait and Skip
callbacks in each state.

Wait sets the deferral bit and selects slot 9. Skip spends three
thirds, writes direction 255 and selects slot 9 on the next selector
call. All eight cases keep the 60 explored tiles, all seven memories
and the CRT. The native scheduler and live input handoff remain
outside the probe.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn52_human_check.py --slot18 --out /tmp/import-turn52-slot18.json
cmp docs/evidence/import-turn52-slot18.json /tmp/import-turn52-slot18.json
```

### Human turn-52 slot-9 follow-up

The [slot-9 probe](import-turn52-slot9.json) uses the eight actual
schema-38 checkpoint states after slots 26, 36 and 18 have each
performed Wait or Skip. It supplies slot 9 as the active unit and
the Moving Units display mode for separate prepared Wait and Skip
callbacks in each state.

Wait sets the deferral bit and selects slot 6. Skip spends three
thirds, writes direction 255 and selects slot 6 on the next selector
call. All 16 cases keep the 60 explored tiles, all seven memories
and the CRT. The native scheduler and live input handoff remain
outside the probe.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_turn52_human_check.py --slot9 --out /tmp/import-turn52-slot9.json
cmp docs/evidence/import-turn52-slot9.json /tmp/import-turn52-slot9.json
```

## Standing unit orders (#561)

[`unit-orders.json`](unit-orders.json) and
[`unit-orders-vectors.txt`](unit-orders-vectors.txt) retain 2,100 contexts
executed from unpatched `civ2.bak` under Unicorn by
`tools/unit_orders_check.py` (byte-identical reruns). Each context is one
single-unit stack on a synthetic 20×20 map whose terrain, improvement byte,
owner nibble, neighbours, unit domain/flags/movement/orders and goto field
vary. Disband and Home City cases add the city search `0x42fe9b`, and replace the
dialog `0x436000` (key recorded), the unit picture loader `0x41f4b8`, the
city-window query/refresh `0x411c50`/`0x4ee094`, the map redraw `0x467c89`,
the removal `0x56c376` and the go-home goto `0x4a3a6f`. Original callees
execute unchanged: tile readers `0x5700ff`,
`0x570f15`, `0x570169`, city/airbase tests `0x57042e`/`0x5704a5`, stack
counter `0x56b64b`, sentry `0x5692f7`, spend-all-movement `0x56cddc` and the
movement allowance `0x568da2`. Only the UI calls are replaced: tile redraw
`0x467d19`, unit-panel refresh `0x4ede27` and the `CANTDO` message box
`0x41b190`, whose call is recorded as the refusal.

- **Fortify** (human command `0x54895b`, active unit `0x60764e`): refused on
  ocean for every domain; an air unit needs a city (`improvements & 0xc2 ==
  0x02`) or an airbase (`& 0x42 == 0x42`) with an owner nibble other than 15.
  Accepted: orders 1 and spent movement = the full allowance (no moves left).
- **Sleep** (human command `0x548a6e`): an air unit needs a city, or at sea a
  carrier in its stack (`0x56b64b` kind 9, Rules flag `0x80`), or, for a
  missile (flag `0x1000`), a submarine (kind 10, flag `0x08`); an airbase is
  not enough. A coast-bound unit (flag `0x20`) needs a non-ocean tile among
  the native list `0x5d1600/0x5d1610` (eight neighbours, then the tile).
  Accepted: orders 3; the goto field `+0x14` is cleared unless already 3;
  movement is not spent.
- **Turn-start order pass** (`0x4a399a`, called per unit from the owner's
  unit loop `0x473127` and the AI path `0x51b2bf`): its byte table
  `0x4a3a46` and jump table `0x4a3a32` send orders 1 to `0x4a2f99` (orders
  become 2; for a human owner nothing else changes), 4..11 to the settler-job
  routine `0x4a2560`, 12 and `0x1c` to goto `0x4a3369`, and 2, 3, none and
  the rest to "no activity". The vectors cover none, 1, 2 and 3 for human
  owners; settler jobs and goto are #560/#562.
- **Disband** (human command `0x547c1d`, answering the `@DISBAND` "Yes"):
  a human-owned unit whose `@UNITS_ADVANCED` field G has `0x02`
  ("non-disbandable (human players only)"; loader `0x413a5d` stores field G
  at type `+0x24`) gets the `NONDISBANDABLE` dialog and stays. Otherwise, on
  a city tile (`0x42fe9b`: city tile bits with an owner and a live city
  record there) the city's shield box `+0x1e` gains `cost * rows / 2`
  (type `+0x10` times `0x5f5ebc` = @COSMIC row 4, halved toward zero), and
  the unit is removed (`0x56c376`, recorded, not executed: the engine keeps
  its decoded removal). 300 vectors.
- **Set Home City** (human command `0x54884e`): on a city tile the unit's
  home `+0x12` becomes that city, except a Caravan-role unit (role 7) that
  already has a home, which gets `CARAVANHOME` and keeps it. Off a city the
  command calls `0x4a3a6f` (go home), which the engine ports since the sixth
  air slice (§Go home). 300 vectors. The Unit Information choices 5 (home), 7 (disband in city, the
  same refund) and 8/9 (activate: orders `0xff`) agree.
- **Clear orders**: Labels.txt lines 98–102 are the Unit Information
  (`UNITOPTIONS`) choices "No changes.", "Clear orders.", "Sleep / Board next
  ship.", "Fortify.", "Move to front."; the dialog's switch `0x4e5c92`
  writes orders `0xff` for choice 1 (`0x4e5a95`).

`engine::unit_orders` re-derives these rules and its tests compare every
vector. The runtime wake after a move (`WorldState::wake_orders_after_move`)
ports the order writes of the observation loops `0x41f8a7..0x4205a7` (sentry
wake `0x41f63d`, goto wake `0x41f5e4`); `tests/import_visibility.rs` runs it
on every non-contact vector of `import-contact-vectors.txt` and
`import-submarine-vectors.txt` (2,696 contexts) and matches the native
orders, and an install-backed test matches the SaveFile kernel on the
Original saves.

The engine's Disband and Set Home City (`disband_unit`, `rehome_unit`) use
these rules; their tests compare every disband/home vector and run both
commands on a synthetic world.

Engine policy, not native evidence: the turn-start pass runs once per civ
per round before the civ's first observation or order (a resumed save marks
the human's turn as begun); the client sends *Clear orders* when the player
explicitly chooses a unit with a standing order; for Settlers-role units F
is Build Fortress (terrain job 4, §Settlers and Engineers terrain work). The native move routine
`0x54c69b` writes the mover's own orders under conditions that are not
decoded, so a move leaves the mover's orders unchanged. AI Fortifying units
take the further AI branch of `0x4a2f99`, not modelled; engine AI policies
never give these orders.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/unit_orders_check.py --report docs/evidence/unit-orders.json \
  --vectors docs/evidence/unit-orders-vectors.txt
```

## Settlers and Engineers terrain work (#560)

[`terrain-work.json`](terrain-work.json) and
[`terrain-work-vectors.txt`](terrain-work-vectors.txt) retain 1,680 contexts
executed from unpatched `civ2.bak` under Unicorn by
`tools/terrain_work_check.py` (byte-identical reruns). The probe writes the
terrain table `0x5d11f0` from the installed Original `Rules.txt` in the
original loader's layout (`0x4141f4`): move cost `+0`, transform `+5`,
irrigation/mine results `+6/+7` (`0x4904f4`: "no" -1, "yes" -2, otherwise
the executable's built-in abbreviations at `0x5d11e8`), turns `+0xa/+0xb`.
The derived numeric table and @COSMIC row 12 (`0x5f5ec4`, "Base time for
engineers to transform terrain") head the vectors file; an install-backed
test checks that the engine's own reading of Original `Rules.txt` gives the
same table. Original callees run unchanged (tile writer `0x570f40`, terrain
change `0x571096`, water source `0x547f75`, advance test `0x49c820`, the
owner-memory update `0x57027a`); only UI calls are replaced, with message
keys and requested advances recorded (report lists each one).

- **Job command** `0x548073(job)` (1,120 `job` vectors): Settlers role (5)
  only (`ONLYSETTLERS`). Airbase (10): Radio (`0x42`); refused in a city, on
  a fortress or at sea (`CANTIMPROVE`), on an airbase (`ALREADYAIR`), on
  pollution (`POLLUTED`). Fortress (4): Construction (`0x12`); refused in a
  city, at sea, on an airbase or a fortress (`CANTIMPROVE`; the fortress
  test at `0x5483ec` precedes `ALREADYFORT`). Road (5): refused in a city or
  at sea; a river needs Bridge Building (7); `ALREADYROAD` on railroad; a
  road needs Railroad (`0x43`) to upgrade. Irrigation/mine (6/7): a terrain
  result changes the terrain without further checks; "no" and cities are
  refused; a mine refuses an existing mine (`ALREADYMINING`); irrigation
  needs water on a diagonal neighbour or here (ocean, river or irrigation;
  `NOWATER`), refuses farmland (`ALREADYFARMLAND`) and needs Refrigeration
  (`0x46`) to make farmland (`FARMLAND`). Transform (8): refused at sea; only
  Engineers (`ENGINEERS`). Pollution (9): needs pollution (`NOPOLLUTION`).
  An accepted command performs the first turn of work at once (`0x4a2560`).
- **Job progress** `0x4a2560(unit, job)` (560 `work` vectors), run by the
  owner's order dispatch `0x4a399a` for orders 4..11: the unit takes over the
  work counter (`+0x0f`) of the first other Settlers-role unit in its stack on
  the same job, then adds 1, or 2 for Engineers (type id 1, or @UNITS_ADVANCED
  G `0x20`). Needed turns (`0x4a26fd`): fortress `move/2 + 3`; road
  `(road ? 4 : 2) * move + (river ? 2 : 0)`; irrigation/mine the row's turns;
  transform `move * row12`; pollution and airbase 4. On completion every
  Settlers-role unit on that job in the stack returns to no orders and work 0,
  and the tile changes (`0x4a2ecf`): fortress sets `0x40` and clears `0x02`
  outside a city; road sets `0x10`, or with a road (or a city) sets `0x30`
  when Railroad is known; irrigation/mine either change the terrain (then
  drop irrigation/mine the new terrain cannot hold) or, in place, irrigation
  turns irrigation into farmland with Refrigeration, otherwise replaces a mine
  with irrigation, and a mine replaces irrigation; transform changes the
  terrain with the same clean-up; pollution clears `0x80`; airbase sets
  `0x42` outside a city. Work cases use Settlers-role units and tiles the
  command could accept (a forced ocean transform ORs the -1 result into the
  terrain byte, a state no human command reaches).

`engine::terrain_work` re-derives these rules; its tests replay every
vector. Jobs run in `WorldState::begin_civ_turn`, the owner's turn-start
pass (`unit_orders`), in slot order. Engine limits: the teleporter job (11)
needs multiple maps (#331); the global pollution counter `0x607662` that
clean-up decrements is not modelled; only the owner's remembered tile is
updated (`0x57027a`), as natively; Automate Settler and AI terrain work are
not included. Clients draw the original's improvement pictures from
`Terrain1` (§Improvement overlays).

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/terrain_work_check.py --report docs/evidence/terrain-work.json \
  --vectors docs/evidence/terrain-work-vectors.txt
```

## East-west map wrap (#565)

The original corrects x through `0x566ae2` (178 call sites in unpatched
`civ2.bak`): when the game-flags word `0x607638` (save @652, the engine's
`game_flags`) has bit `0x8000` clear, an x below 0 gains the logical width
`0x6705a0` and an x at or past the width loses it, once; with `0x8000` set
(a flat world) x is returned unchanged. The verified observation kernel
`saved_knowledge::nearby` already applies this single correction, and the
native neighbour loops of the sentry command (`0x548bcd`) and the
irrigation water test (`0x547fac`) call `0x566ae2` too.

`WorldState::wrap_x`, `offset_tile` and `adjacent` implement it. Movement,
attacks, city occupation, order validation and ZOC use `adjacent`; the
standing-order sentry test, the observation wake (#561) and the water
source (#560) use `offset_tile`. Vision already measured distance with wrap
(`sees_now`, `placement::diamond_distance`); that pre-existing code still
assumes a wrapping world regardless of the flat bit. Generated games keep
game flags `0x10`, so they wrap. The opt-in path preview wraps too
(`totui::client::paths`, through `Observation::wrap_x`; its test routes
round through the seam). Not changed: the AI policies' own route choices
do not plan across the seam.

## Go To (#562)

[`goto.json`](goto.json) and [`goto-vectors.txt`](goto-vectors.txt) retain
900 contexts executed from unpatched `civ2.bak` under Unicorn by
`tools/goto_check.py` (byte-identical reruns). Each context is a 20×20 map
(wrapping, or flat with game flag `0x8000`) of land and ocean with optional
roads, landmass/body numbers in tile byte +3, up to three foreign units and
one unit of a random domain with a destination. The original pathfinder
`0x48e615` and the adjacent-foreign-unit test `0x56b0d3` run unchanged.
Replaced, and declared in the report: the unit move `0x54c69b` (the stub
records the direction, applies it with the original direction tables when
the case allows the move and returns 1, else 0), the G dialog object
(listed cities recorded; it returns the case's choice) and UI/text helpers.

- **Step `0x4a3369`** (400 contexts, plus 200 map-drag and 100 dispatch
  contexts that end in it). One pathfinder answer, one step per call. A
  negative answer, which the pathfinder also gives when the unit already
  stands on its destination (it never answered 8 here), writes orders
  `0xff`. A refused move leaves the orders in this routine. A move clears
  record attribute bit `0x80`. Arriving on the destination writes orders
  `0xff` and sets `0x80` for orders `0x0c`, while the `0x1c` variant
  keeps its orders. The destination words `+0x14/+0x16` are never
  cleared. AI units also run the arrival branch's further checks (recorded,
  outside engine scope).
- **Dispatch `0x4a399a`.** Orders 12 and `0x1c` both reach `0x4a3369`, and
  the dispatch reports 1.
- **Map drag** (`0x40e83b..0x40e86f`, in the map-window click handler when
  its cursor mode is `0x1fe`). Straight-line code writes the release tile
  to `+0x14/+0x16` and orders `0x0c`, then calls `0x4a3369` once. The probe
  reproduces those three writes and executes the step. The entry of the
  drag is read from the disassembly, not executed. The left-press handler
  `0x40deb9` does nothing unless the game is in Moving Units mode
  (`[0x67a6e8] == 1`) and the previous map event was not a release or double
  click (`0x40e10c`); then, with Shift down (`GetKeyState(0x10)`), it enters
  mode `0x1fe` at once, and otherwise arms a 400 ms timer (`0x190`) whose
  callback `0x40de0d` enters it. The release handler `0x40dffc` cancels the
  timer and the click handler `0x40e3b6` (arguments: x, y, 0 for the left
  button) takes the release tile and, in mode `0x1fe`, runs the three writes
  and the step for the active unit `[0x60764e]` with no further check: the
  step finder answers for an unreachable tile. A release off the map
  (`0x4030f0` false) does nothing. Both clients bind the Shift route
  (`Input::Drag`) and the 400 ms hold route (`client::map_drag_press`,
  decided on the release in both clients; the hold's figure is read from the
  disassembly, not executed). A drag released on the unit's own tile stays a
  click (engine policy).
- **G `0x5493c7`** (600 contexts: 200 `city` and 400 `list`; key `0x40f483`,
  Orders menu `0x4bd8d8`, dialog key `GOTO`, title "Select Destination for
  %STRING0", one button "All Players"). G is a list of cities, not a tile
  pick. Choosing one writes orders `0x0c` and that city's tile, with no move
  and no step; cancelling changes nothing. The list is one loop over the city
  slots, run again with "All Players" set when the first run lists nothing:
  a slot counts with its name word `+0x56` set on the current map; without
  the toggle only the unit owner's (`+0x0a`); with it any city, but a foreign
  one must be known to the owner (`+0x0f + owner`, or the debug flag
  `0x607657`, not modelled). Then by the type's domain (native 0 land, 1 air,
  2 sea): land needs the city on its landmass (tile byte `+3`); air with a
  range needs the city within the fuel figure of the panel; sea on an ocean
  tile needs a city that touches the unit's body of water (`0x4358f8`: one
  of the city's eight neighbours is ocean with that number, which is never
  255), in a port (`0x42fe9b`) a city touching a body the port touches
  (`0x435ca5`). Each item also carries a decoration, recorded per listed
  city by hooking `0x40cec0` and `0x40ce90`: when the active unit's type has
  role 5 (Settlers, byte `+0x12`), the count of tiles among the twenty outer
  work-area offsets (`0x5d1620`/`0x5d1650`, x wrapped by `0x566ae2`, bounds by
  `0x4030f0`) whose flag byte (`0x570f15`) has `& 0x82 == 0x80`, emitted when
  above zero; and, for a city whose owner byte `+0x0a` is the unit's owner with
  an Airport (`0x43002e(city, 0x20)`), the marker string `[0x5f6780]`. The
  `list` vectors' last field lists them per item (`3`, `2a`; map letters
  `w`/`q`/`s` are polluted ocean/land/road land; city records gain an Airport
  flag), replayed by `goto_city_marks` with 4 of 4 mutations killed (mask,
  role, owner gate, offsets). The surrounding punctuation and the wording
  are UI text helpers, not decoded; the clients use their own. The 200 `city`
  contexts predate the domain fix (their ships stand on land outside any
  city, where the original reads the slot before slot 0) and only check the
  writes; the 400 `list` contexts place ships on the water or in a coastal
  port, aircraft anywhere with a range, fuel and spent movement, and number
  the water 255 in 12 % of them. `engine::goto_list::goto_city_list` is the
  port and `native_g_list_vectors` replays every `list` context (listed
  slots), with all 13 mutations of the filter killed. A ship on land outside
  any city lists nothing (engine policy, tested).
- **Wake and go home.** The goto wake `0x41f5e4` is ported with #561
  (`wake_orders_after_move`). Set Home City outside a city calls `0x4a3a6f`
  (go home), recorded by the unit-orders probe (§Standing unit orders) and
  executed by `tools/go_home_check.py` (§Go home).

Until the post-v0.23.0 fix, the probe wrote each city's owner at record
`+8`. The native owner byte is `+0x0a` (read by the list filter at
`0x5495a2`), so the released G contexts all took the "no own cities"
branch. The regenerated vectors place the owner correctly. G's writes were
unaffected.

The earlier prose in this section called `0x549b19` a step at once. It is
the G dialog's destructor funclet. The immediate step belongs to the map
drag.

`engine::goto::step_orders` is the step's orders rule, and
`native_go_to_vectors_match_step_orders` replays every vector. That test
covers the orders after each step, the untouched destination words, the
recorded attribute bit, the dispatch and the G command's writes. The
engine keeps the destination after a Go To ends, like the record.

**Engine policy, not native:**
- **Route choice.** Ported: every step is the original's step finder
  (§Go To step finder, wired into `goto::advance_goto`; a behaviour change from
  the old engine route over explored tiles). A Go To never attacks: the search
  does not treat a foreign unit as a wall, so a step onto one is refused.
- **Refused step.** It clears the orders. `0x54c69b` writes orders `0xff`
  on several of its own paths and is not executed here, so the native
  result of a refused step is not claimed.
- **Attribute bit `0x80`** is not modelled.
- **Aircraft.** No fuel limit: the pathfinder and the Go To step read no
  range. The only fuel budget is go-home's (§Go home).
- **Client bindings.** **G** opens the city list on both clients (shared
  modal; accepting sends the unit with the same command as the map drag, which
  steps at once, where the original steps at the unit's next dispatch, right
  after in play). The map drag is bound as Shift + drag or a 400 ms hold on both clients (`Input::Drag`: the same command, so the same one step at once, the release
  tile as destination). The list's "Pick on map" button stays as an opt-in
  stand-in.
- **Scope.** Go To runs for human-owned units; AI policies choose their own
  moves.

The pathfinder `0x48e615` is ported (§Go To step finder); its first-step
answers for every context are in the vectors.

## A Go To whose steps are free (#818)

`tools/goto_loop_check.py` runs whole turns of the unpatched `civ2.bak` on 50 x 34 railroad worlds: the person's turn `0x47355b` with the choice of the unit `0x4728c3`, the unit loop
`0x473127`, the Go To step, finder, coarse regions and move routine under it, and the computer's unit loop `0x51b414` (the unit AI `0x50ee31` replaced by "nothing to do").
324 walks each (`goto-loop-vectors.txt`, `goto-loop.json`), replayed by `goto::tests::native_go_to_loop_vectors`: every step, every box, the end, the movement and the random state.

- The finder does send a unit round in circles, of 2 to 8 tiles here. Free steps never end by movement.
- **Person:** after a successful step of the person at the screen on orders `0x0c` (or an automated unit, *static*), record byte `+0x10` rises by 1, and by 15 more when the direction is
  the reverse of the last (`+0x0d`). From `0x30` on, the box `LONGMOVE` ("Continue moving unit?") comes up: answer 0 goes on, any other clears the orders and the automated mark; the byte is 0 again.
  Any other step sets it to 0; so do the choice of the unit (`0x4729e1`) and the turn start (`0x47023e`) (*static*).
- **Computer:** no box. The twenty-first run spends the movement.
- A free step goes on inside `0x473127` (`0x54f402`); one that costs returns to `0x47355b`, which keeps the unit and its count.
- A person at a client is asked: `goto::LongMoves` keeps the waiting walk, `Game::answer_long_move` goes on or clears the orders (`a_person_is_asked_where_the_original_asks`, the same 324 walks). *Engine policy:* without the recorded `ask-long-moves`, `goto::goes_on` answers "No" once the walk has come back to a tile.
- *Not reached:* other units, cities and villages on the way, orders `0x1c`, ships, aircraft, a step onto another map (`0x57273d`, *static*: the same count).

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/goto_loop_check.py --check
```

## A person's Go To among units that moved (#803)

[`goto-units.json`](goto-units.json), [`goto-units-vectors.txt`](goto-units-vectors.txt): 1,000 walks of the original's person's turn `0x47355b` among units of four civs that had made 9,131 ordinary steps (`0x54c69b`), by `tools/goto_units_check.py --check` (about 70 seconds on four cores), replayed by `goto::tests::native_go_to_sees_the_live_units`.
After every step the unit bit and the owner of every tile are those of the live units, and the search goes by them whether or not the person has seen the tile. [Row 13 fragment](../tracks/fragments/row13.md).

## A person's Go To into a foreign city

[`goto-city.json`](goto-city.json), [`goto-city-vectors.txt`](goto-city-vectors.txt): 1,000 contexts by `tools/goto_city_check.py`, each run twice from the same memory of the unpatched `civ2.bak`: the
plain step `0x54c69b(unit, direction, 3)`, and the Go To step `0x4a3369` of a person's land unit with orders `0x0c` whose destination is the neighbouring tile, with the finder, the move and all between them executed.

**Proven:** the Go To step calls the unit move once, in the destination's direction and with the flags 3 of the number keys, and what comes of it is the same in all 1,000 contexts (calls, tile, movement, draws).

| The neighbouring tile | The Go To |
| --- | --- |
| an empty city, no treaty (also the war bit and others) | goes in and reaches the capture `0x53c765` (136) |
| an empty city, cease-fire or peace | asks the incident check `0x53aede` with mask `0xE`: a yes goes in and captures (141), a no stays beside it with its orders cleared (150) |
| an ally's city, empty or guarded | rests before it, `ALLIEDREPAIR` (216) |
| a guarded city | reaches the battle, as the plain step does (157) |
| a city of its own | goes in (200) |

**Not proven:** a destination farther off than one tile (the finder's own probes have that), ships, aircraft and helicopters, caravans and Diplomats, the boxes themselves (the incident check's answer is the case's, and the capture returns at
its entry; both have probes of their own), and anything seen in a window of the original.

**Engine:** with the correction `goto::TAKES_TOWNS` (2^44), on in new games, a Go To takes an empty city and rests at an ally's (`goto::tests::go_to_takes_an_empty_enemy_city`, `native_go_to_city_vectors`).
Before it the unit walked in and the city stayed the other's; recorded games go on so. *Engine policy:* under a cease-fire or a peace the walk ends beside the city, for a Go To has no box to ask with; the person's own step asks. A Go To still attacks nobody, where the original's would.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/goto_city_check.py --check
```

## Sea transport (#563)

[`sea-transport.json`](sea-transport.json) and
[`sea-transport-vectors.txt`](sea-transport-vectors.txt) retain 800 contexts
executed from unpatched `civ2.bak` under Unicorn by
`tools/sea_transport_check.py` (byte-identical reruns), 100 of each kind.
Seven kinds run the unit move `0x54c69b(unit, direction, 3)`; flags 3 is
what every native caller passes (keypad `0x40e946`/`0x4108e3`, Go To step
`0x4a33e9`, stack move `0x40e39f`). The kinds:

- board: a land unit steps onto ocean;
- carry: a ship moves at sea with land units;
- depart: a ship leaves its own city;
- arrive: a ship enters its own city;
- unload: a land unit steps from ocean to land;
- beach: a ship is steered onto land without a city;
- walk: a land-to-land control.

The eighth kind runs the Unload command `0x549b3d` on the active unit.

Each context is one human civilization's units (land units of 1–3 moves,
ships of holds 0–4) on a 20×20 wrapping map, with land only within 4 tiles
of the mover and no foreign units. Units are placed with the original
placement routine `0x569856`, so the tile stacks (record `+0x1a/+0x1c`) are
the original's. The cargo word `+0x14` of land units is randomized among
-1, the ships on the tile and other slots.

Original callees run unchanged, including:

- the stack walkers `0x56909a`/`0x568fdf`;
- the capacity counter `0x56b64b`;
- the stack checker `0x568860`;
- the ship move `0x5373eb`, the stack move `0x569f41` and the can-move test `0x56c960`.

Replaced, and declared in the report:

- the CRT `rand` `0x5b11d0`, which returns the case's value; draws are counted;
- the message box `0x40cf90`, with its key recorded;
- the choice dialog `0x436000`, with its key recorded; it returns the case's choice;
- unit activation `0x472ada`, with the active slot recorded;
- UI, animation, network and debug-log helpers.

The Rules.txt terrain move column is written into `0x5d11f0`.

What the original does, and what `engine::transport` implements:

- **Stacks.** A unit entering a tile goes to the head of its stack. This
  holds for plain land moves too (the `walk` kind), through `0x569856` and
  `0x569113`. A ship enters with its cargo as one group, ship first. The
  units a departing ship leaves behind are re-ordered ships first,
  otherwise in order.
- **Room.** A land unit may step onto ocean only when the own ships there
  hold more than the land units already there (holds summed).
- **Boarding.** The unit spends all its movement. Its carrier is the
  first ship in the stack with a hold, and the carrier's orders are
  cleared. The carrier then gathers cargo where it lies, as a moving ship
  does: each gathered unit, the boarding unit first, gets orders 3 (sentry)
  and `+0x14` set to the carrier's slot.
- **Cargo selection.** A ship takes land units in stack order, up to its
  hold.
  - It takes first the sentried units whose `+0x14` names it, then every
    other eligible unit.
  - A sentried unit naming another unit is never taken.
  - At sea, any other land unit is eligible. In port, only sentried ones
    are.
- **Carrying.** Cargo moves without spending movement and is sentried and
  named. A ship pays one movement point per step, in port too. A human
  ship with a hold entering its own city wakes every sentried unit there.
- **Landfall.** A ship steered onto land without a city and without
  foreign units looks for the first land unit in its stack that is not
  sentried for another unit and has a full move left. (The move attacks
  foreign units first and meets a city before it ever offers landfall;
  §Unit losses, kind coast.)
  - If there is one, the game asks `LANDFALL` ("Stay With Ships" / "Make
    Landfall"). On Make Landfall, that unit's orders are cleared and it
    makes an ordinary land move.
  - If some unit qualified but lacked the move, the game says `NOLANDFALL`.
  - Otherwise nothing is said. The ship never moves.
- **Unloading** from a ship onto land is an ordinary land move, with the
  usual partial-move roll for land units only (`0x54eb47`).
- **Unload `0x549b3d`** sets ship attribute `0x4000`. It wakes every
  sentried land unit in the stack, whatever its carrier, and activates the
  last of them that can still move.

`engine::transport::tests::native_sea_transport_vectors` replays every
context through `move_unit_with_routes` (with the roll, its `rand`
reproduced exactly), the landfall pair and `unload_stack`. It compares:

- the result and what is offered;
- every unit's position, orders and movement;
- the carrier of every sentried unit;
- both tile stacks in order.

Record attribute bits `0x40`, `0x1000` and `0x4000` are recorded, not
modelled. `settlers_ferried_by_trireme_found_a_city_on_another_landmass`
plays the issue's route with the Original rules and replays its order log
to the same checksum.

**Not covered here:**

- naval combat and cargo lost with its ship;
- Trireme loss at sea (`@TRIREME`);
- attacks from ships (refused by both clients);
- AI ferrying;
- cargo counts on the map.

## Unit losses (#563)

[`unit-loss.json`](unit-loss.json) and
[`unit-loss-vectors.txt`](unit-loss-vectors.txt) retain 1,300 contexts
executed from unpatched `civ2.bak` under Unicorn by
`tools/unit_loss_check.py` (byte-identical reruns): 200 of each of the
first five kinds and 300 coast contexts. Each
runs the unit move `0x54c69b(unit, direction, 3)`, which reaches the battle
routine `0x541425` when the destination holds foreign units. The kinds:

- sea: a civ 1 ship, perhaps with cargo and a second civ 1 ship beside it,
  attacks civ 2 ships and their cargo at sea;
- shore: the same attackers against civ 2 land units on land;
- land: a land unit attacks a land stack on a tile that may hold a fortress
  (`0x40`), an airbase (`0x42`) or a road, owned by either civ or none;
- trireme: a ship, usually with the Trireme flag (`0x20`), steps from ocean
  to ocean, perhaps with cargo and another own ship (with cargo) waiting at
  the destination; the Lighthouse, Seafaring, Navigation and the `@COSMIC`
  chance vary;
- amphibious: a land unit aboard a ship at sea attacks land units on an
  adjacent land tile, with or without the amphibious flag (`0x4`). These
  200 come after the first four kinds, from their own random stream, so
  the first 800 stay byte-identical to the vectors of #629;
- coast (v0.24.0 review, #633/#634/#635): a civ 1 ship, perhaps loaded
  and perhaps a Trireme spending its last move, is steered onto an
  adjacent land tile that is empty, holds civ 1 or civ 2 units, or holds a
  size-3 city of civ 1 or civ 2 (record `0x5fd150`, tile bit `0x02`, the
  tile owned by the city's civ) with or without defenders; in a third of
  them the destination is a one-tile island. The `LANDFALL`/`NOLANDFALL`
  choice (`0x436000`) is answered either way; every other choice dialog
  gets 0 as in the other kinds. These 300 come last, from a third stream,
  so the first 1,000 lines are unchanged.

The CRT `rand` `0x5b11d0` is replaced by the CRT recurrence itself, from
the case's seed, so every round and roll draws what the original would; the
draw count and end state are recorded. Difficulty (0–5) varies and civ 2 is
sometimes human. Game flag `0x10` is set as in every real game: without it
the hit-point helper `0x568d3e` clears damage and a battle stops after one
round. The Original terrain move and defence columns are written into
`0x5d11f0` (`+0`, `+1`, as the Rules loader does), the destination's tile
owner after placement (placement claims the tile), and each unit's last
direction (`+0x0d`) is -1 so the AI's no-reversal rule (`0x54ee56`: an AI
unit stepping straight back, outside the air and in a stack of at most two,
ends its move) never applies. Original callees run unchanged, among them
the defender choice `0x53fa30`, the stack kill `0x53fef0`, the single kill
`0x53fd49`, the deletions `0x56a8c2`/`0x56c376` and the cargo walk
`0x56b9a4`. Replaced and declared: the message boxes `0x40cf90`/`0x435fd0`
(keys recorded), the casualty report `0x556837` and the UNITKILLED check
`0x4d32f7` (both recorded; events are on), and UI, animation, sound,
network and debug helpers.

What the original does, and what the engine implements (`engine::losses`,
`WorldState::attack`, `attack_in_context`, `battle_firepower`):

- **Stack kill** (`0x544698`). A defender beaten on a tile without a city,
  a fortress (`& 0x42 == 0x40`) or an owned airbase (`== 0x42` with a tile
  owner) dies with every unit on the tile, head of the stack first
  (`0x53fef0`). Otherwise only the loser dies (`0x53fd49`). The reference
  install's ToTPP has `[NoStackKills] Enabled=1` (its `TOTPP.txt` lists
  "Configurable stack kills"), which is why the live FallRome battle kept a
  stack-mate; `crates/engine/tests/combat_install.rs` asserts the engine's
  stack kill and re-reads that setting.
- **Sunk ships.** An attacking ship that loses dies with its cargo, the
  land units it would carry if it sailed on (cargo selection as in §Sea
  transport). Other ships, and units sentried for them, survive. Units
  still sentried for the sunk ship beyond its hold are woken (orders
  `0xff`), and the tile's stack is re-ordered ships first.
- **UNITKILLED.** `0x53fd49` calls the event check `0x4d32f7(type, killer
  civ, owner civ)` (trigger 1, with "Defender Only" against the current
  player) when events are on (`0x5d0a0c`). So a stack kill raises one per
  unit, head first, and a sunk attacker raises one for each cargo unit
  (last selected first) and then itself. A Trireme lost at sea raises none.
- **Firepower** (`0x541a44`..`0x541be4`). A ship attacking a land unit:
  both 1; this rule is pinned by the vectors' draws (sea, shore and coast
  kinds). Read from the same disassembly and implemented, but **not
  exercised by any vector** (#636): a Submarine-flagged defender (`0x8`)
  fights at 1, since no probe type has the flag; and a ship defending on
  land (in port) against a non-ship fights at 1 while the attacker's
  doubles, since no context puts a defending ship on land.
- **Difficulty** (`0x5424da`). With a civilized attacker: halved against a
  human defender at difficulty 0–1, doubled for a human attacker at
  difficulty 0. The diplomacy branches before it (`0x542155`, `0x542203`)
  need a treaty and are not modelled.
- **Attacks from ships.** A land unit at sea that attacks a foreign
  neighbour without the amphibious flag gets `AMPHIB` and nothing else
  happens, except that its orders are cleared (a sentried unit is woken).
  With the flag (Marines) it fights as on land. The engine refuses the order
  as "ground units must land before attacking".
- **A ship steered onto land** (kind coast). The move routine attacks
  foreign units first, so a loaded ship fights shore units exactly as an
  empty one does, and a ship attacks the defenders of an enemy city. A
  ship entering its own city sails in. An undefended enemy city refuses it
  with `OCCUPY` and nothing happens. Only land with no city and no foreign
  unit offers `LANDFALL` (or `NOLANDFALL`), own units there or not. The
  battles at a size-3 city without improvements draw as elsewhere and leave
  the city's owner and size unchanged; city improvements, larger cities and
  capture are not covered. The engine's `WorldState::landfall_at` holds
  this precondition; `make_landfall`, `HumanSession::preview_landfall` and
  so the clients' landfall dialog go through it, and only a ship can make
  landfall.
- **Trireme loss** (`0x55053d`). For the local player's unit (`0x67a6e0`;
  the engine's one human) whose type has the Trireme flag, with no
  movement left after a move or after an attack it won, unless its civ owns
  an active Lighthouse (wonder 3): chance = `@COSMIC` row 2 (`0x5f5eb9`),
  `max(2c, 2)` with Seafaring (75), doubled again with Navigation (57).
  With a chance above 1 it draws `rand() % chance`; otherwise the roll is
  0. A roll of 0 sinks it unless land is found among nine offsets
  (`0x5d1600`/`0x5d1610`, read from `civ2.bak`): the eight neighbours and,
  ninth, `(0, 0)`, the ship's own tile. A ship in port is on land (a city),
  so it takes the roll and stays afloat (kind coast: every Trireme ending
  its move in its own city, on one-tile islands too). Otherwise it sinks
  with every unit on its tile, other ships and their cargo included
  (`0x56c376` -> `0x56b9a4(ship, 0, 0)`). The local player gets `TRIREME`.

The engine test `losses::tests::native_unit_loss_vectors` replays all 1,300:
who lives, where, orders, movement left, damage, veteran status, both tile
stacks, CRT draws and end state, the UNITKILLED reports in order, the
`TRIREME` notice and, for kind coast, the landfall offer, `OCCUPY` and the
city's owner and size afterwards. Six deliberate breakages (fortress
protection, the Seafaring minimum, ship-versus-land firepower, the
Chieftain doubling, the Trireme's whole-tile loss, waking leftover cargo)
each fail it, and so do the v0.24.0 review fixes undone one at a time (the
own-tile land test, and the foreign-unit, city and ship conditions of
`landfall_at`). Original-rules tests: `trireme_entering_its_own_island_city_stays_afloat`
and `loaded_ship_attacks_the_shore_and_lands_only_on_empty_land`. Outside
the vectors: city defence improvements, larger cities and capture in naval
contexts, ships defending in port, Submarines, air units, ToTPP's patched
behaviours and the AI's own move rules.

**Drawing a stack.** The original's tile lookup `0x5691ed` returns the head
of the stack found on a tile (`0x56909a`), and the tile drawing `0x4683f8`
calls it. This is read from the disassembly, not executed. Both clients
draw the stack's head (the active unit stays on top), so a ship is drawn
above its cargo.

## Air units (#564)

[`air-units.json`](air-units.json) and
[`air-units-vectors.txt`](air-units-vectors.txt) retain 1,000 contexts
executed from unpatched `civ2.bak` under Unicorn by
`tools/air_units_check.py` (byte-identical reruns), 200 of each kind. Each
runs the unit move `0x54c69b(unit, direction, 3)` on the synthetic map of
§Unit losses; direction -1 is Skip Turn (`0x547530` calls the move routine
in place). The probe types mirror the Original rules' air rows (Fighter,
Bomber, Helicopter, Stealth Fighter, Cruise Missile, a range-4 aircraft),
the Carrier (flag `0x80`, hold 0) and the Submarine (flag `0x08`). The
kinds:

- fly: an aircraft of civ 1, perhaps damaged, with any count of turns
  aloft up to its range, steps onto land or ocean that is empty or holds a
  city of civ 1, an airbase, a fortress, a road, civ 1 ships (a Carrier, a
  Submarine, another ship), land units or aircraft; enemy land units may
  stand next to the origin and the destination;
- skip: the same aircraft skips its turn on such a tile;
- attack: it attacks civ 2 land, sea or air units (in the open, in a city,
  on an airbase), or flies at an undefended city of civ 2;
- ground: a civ 1 land unit or ship steps onto a tile holding civ 2
  aircraft, perhaps with ground units or ships;
- carrier: a civ 1 Carrier or Submarine sails one step with civ 1
  aircraft (and sometimes land units) on its tile under various orders.

Turns aloft are unit byte `+0x0f`, the byte settlers use for terrain work;
the range is type byte `+0x0b` (the `@UNITS` range column). What the
original does:

- **Moving.** An aircraft pays one movement point per step on any terrain
  and ignores zones of control. The spent byte may overshoot the allowance
  (`+3` per step).
- **Landing and refuelling** (`0x550186`..`0x5503a5`, after every step,
  attack and Skip Turn). The unit's own tile refuels it when it holds a
  city (`0x57042e`), an owned airbase (`0x5704a5` returns the airbase tile's
  owner, -1 for none) or, in its stack, a unit with the Carrier flag; a
  missile (flag `0x1000`) also refuels with a Submarine. Refuelling resets
  the count, ends the unit's movement (`0x56cddc` sets the spent byte to
  the allowance) and puts the unit at the bottom of its stack
  (`0x569cd5(unit, 1)`). The exception: a range-1 unit that has just
  attacked and has movement left does not refuel.
- **Crashing** (`0x5503aa`). Otherwise an aircraft with a range and no
  movement left adds a turn aloft; when the count reaches its range it is
  deleted (`0x56a8c2`, no UNITKILLED) and the local player sees `FUEL`. A
  Fighter (range 1) must therefore end every turn in a safe place and a
  Bomber (range 2) every second one. A helicopter (range 0) never counts.
  Skip Turn spends the unit's movement, so it takes the same check: an
  aircraft that skips in the field counts a turn.
- **Attacking** (`0x54502c`). An attacker of range other than 1 that
  survives spends all its movement; a missile is deleted by its own attack
  (`0x5451d4`). The fuel check then runs on the attacker's tile.
- **`FIGHTER`** (`0x54d6f1`). An attack on a tile with no city and no
  owned airbase is refused when the tile holds an aircraft of range above
  1 (`0x56b64b` mode 7) and no Carrier (mode 9) and the attacker lacks the
  attack-air flag (`0x10`). Fighters, missiles and helicopters can be
  attacked from the ground; Bombers only in a city, on an airbase or with
  a Carrier.
- **`OCCUPY`** (branch `0x54e6e8`). An aircraft of range above 0 does not
  enter an undefended foreign city. A helicopter (range 0) takes the land
  units' path, which captures the city (`0x53c765`); see §Taking an
  undefended city.
- **Carriers** (`0x54c69b` with a ship). A Carrier sails with every
  aircraft of its owner on its tile, whatever its orders or movement; a
  Submarine only with the missiles. Sentried aircraft stay sentried; any
  other order is cleared. Land units on a Carrier's tile stay behind.
- **Land onto ocean.** A land unit stepping onto an ocean tile that holds
  foreign units (ships or aircraft) does nothing, with no message.

The engine test `air::tests::native_air_unit_vectors` replays all 1,000:
who lives, where, orders, movement left, damage and turns aloft; both tile
stacks; CRT draws and end state; the UNITKILLED reports in order; and the
`FUEL` (162 contexts), `FIGHTER` (77) and `OCCUPY` (24) messages. Thirteen
deliberate breakages each fail it: Carrier refuelling, the crash
threshold, the airbase owner, refuelling to the bottom of the stack, the
attack charge, the spent missile, the `FIGHTER` refusal, the Carrier's
aircraft, the one-point step, zones of control, the range-1 attack
exception, the land-onto-ocean refusal and the cleared cargo orders.
Original-rules tests: `fighter_out_of_range_crashes_and_replays`,
`bomber_returns_home_or_runs_out_on_its_second_turn` and
`fighter_on_a_carrier_refuels_and_sails_with_it`.

Declared limits of the probe and the engine:

- Every probe unit is seen by every civ (byte `+0x0b` = `0xff`). The
  original silently stops a human's move onto a lone enemy Submarine it has
  not seen (`0x54d4df`); the engine does not model that.
- The destination's owner is recorded but not compared: the engine claims
  every tile a unit enters; the original's placement (`0x569113`) does not
  always. The engine's Skip Turn claims an unowned tile for an aircraft
  (every native skip did), so that an airbase there counts as owned.
- The AI attacker's advance into an emptied tile, which also counts a turn
  aloft (`0x545125`), is not reached (civ 1 is always human).
- An AI civ's cities react to an attack in their region (`0x4357ec` calls
  `0x434d81(city, 0x63)`); the probe replaces that call and records it as
  `ALERT:city:code`.
- Helicopter attrition at turn start is §Turn-start unit upkeep below.
  Helicopter capture, airlift, paradrop and nuclear attacks are not
  covered here.

## Turn-start unit upkeep (#564)

[`unit-upkeep.json`](unit-upkeep.json) and
[`unit-upkeep-vectors.txt`](unit-upkeep-vectors.txt) retain 1,000 contexts
executed from unpatched `civ2.bak` under Unicorn by
`tools/unit_upkeep_check.py` (byte-identical reruns). Each runs the per-civ
unit pass `0x471cdf(civ)` for civ 1 or 2 on a 20x20 map holding 4 to 12
units of civs 1 and 2 (land, ships, aircraft of range 0, 1 and 2, and
types with `@UNITS_ADVANCED` flag `0x04`), on land or ocean, with flags
`0x40`/`0x10`/`0x2000`, damage and orders (none, sentry, fortified,
fortifying, a terrain job) drawn at random, near or on up to four cities
of either civ with any of Barracks, Airport and Port Facility, on tiles
with no improvement, a fortress, an airbase or a road owned by nobody,
the barbarians, civ 1 or civ 2. Every tile without a unit or a city is
unimproved ocean. 1,794 units heal, 283 lose hit points and 123 wake up.
`upkeep::tests::native_unit_upkeep_vectors` replays every context.

The pass is reached from a civ's turn start `0x4725c8`, just before the
civ's city pass `0x4709d1`. For each live unit of the civ, in slot order
(`+0x1e` non-zero, owner byte `+0x09`), it clears flags `0x40` and `0x10`
(`and 0xffaf`). Flag `0x40` means the unit tried to move: the move
routine sets it on entry for every direction but Skip Turn (`0x54cbfe`; its
twin `0x572190` likewise), and only the allied-city rest in the move
routine (`0x54d2b4`) and this pass clear it; no other code writes the bit.
Then:

- **Attrition.** If the flag was set, a unit of an air type (domain 1) of
  range 0, on a tile whose improvements `& 0x82` are not `0x02` (no city),
  whose type byte `+0x24` (`@UNITS_ADVANCED` flags, `0x413a5d`) lacks
  `0x04`, gets damage `0x566a30(damage + hp/10, 0, hp - 1)`, where `hp`
  is type byte `+0x0e` (`0x568d14`, h·10) and `0x566a30(v, lo, hi)` is
  `min(max(v, lo), hi)`. Nothing else happens to a unit that moved.
- **Healing.** A unit that did not move and is damaged heals by
  `amount`, computed as follows. `amount` = 1, +1 on a fortress
  (improvements `& 0x42 == 0x40`). The nearest city is `0x42ffcc(x, y,
  map, civ, landmass, -1)` (`0x435dd0`): among the civ's live cities on
  the map, the last slot at the least `0x566dad` distance; its landmass
  argument never filters, because `0x5701fc` returns the same landmass
  byte on land and -1 at sea. The distance used is then `0x566c40`
  (wrapped Manhattan / 2), 9999 without a city. Within distance 3 a land
  unit gets +1, and +1 more if that city has Barracks (improvement 2,
  `0x43002e`). At distance 0, with the building for the unit's domain
  (Barracks, Airport 32, Port Facility 34) the amount doubles and is marked
  complete; at distance 0 it doubles again. Then `amount *= hp / 10`. A
  complete amount, or an air unit on an airbase whose owner (`0x5704a5`) is
  above 0 (not the barbarians, not unowned), heals all damage. Damage
  drops by `min(damage, amount)`.
- **Waking.** A unit healed to 0 damage under orders 3 (sentry) gets
  orders `0xff`, unless it is a land unit on an ocean tile (`0x57012c`:
  terrain 10), i.e. aboard a ship.

The pass also redraws visible tiles (`0x467d19`, replaced) and shows a
progress display when `0x607652` is 3 or more (`0x468ade`, unreached).
Not covered: the move routine's allied-city rest (`0x54d1ca`..`0x54d2bd`:
a non-air unit or a helicopter moving at a city of another civ with
which its civ's treaty flags have `0x08` heals a tenth of its hit points,
twice that with the building for its domain, spends its movement and
clears flag `0x40`; read from the disassembly, not executed), since the engine has no alliances in
movement yet. The engine sets `Unit::moved` whenever a move reaches its
move routine; orders the engine refuses before that (in the player layer)
do not set it, while the original's in-routine refusals do.

## Taking an undefended city (#564)

[`helicopter-capture.json`](helicopter-capture.json) and
[`helicopter-capture-vectors.txt`](helicopter-capture-vectors.txt) retain
500 contexts executed from unpatched `civ2.bak` under Unicorn by
`tools/helicopter_capture_check.py` (byte-identical reruns), on the harness
and line format of §Air units. In each, a civ 1 unit steps from an
adjacent tile into a city of civ 2 that no unit defends: 100 land units,
200 helicopters (air, range 0), 100 other aircraft (range 1, 2 or 4) and
100 ships, perhaps damaged, veteran or part-way through their movement,
always with movement left. The capture routine `0x53c765(city, civ, mode)`
is replaced: the probe records its arguments and the mover's state at the
call, and returns without capturing.
`air::tests::native_helicopter_capture_vectors` replays every context
through the engine's occupation move (`WorldState::occupation_entry`,
with the partial-move roll) or, for refused units, the move routine.

- **Who may enter** (branch `0x54e6e8`). A land unit, or an air unit of
  range 0, takes the land path; any other unit with an attack below 99 is
  refused with `OCCUPY` (99 and above lead to the nuclear path, not probed).
  All 200 helicopters reach the capture call; 82 land units do and 18 fail
  their partial-move roll; every other aircraft and every ship gets
  `OCCUPY`.
- **The refusal wakes the unit.** The move routine's common refusal exit
  (`0x550dd7`, then `0x550e90`) sets the mover's orders to `0xff`; refused
  sentried or fortified aircraft and ships come out with no orders.
- **Entering.** The unit moves into the city (`0x569f41`), then, just
  before the capture call (`0x54fe75`), its damage byte is set to 0 for
  every capturer; the call is `0x53c765(city, civ, 0)`. Because the
  original keeps movement *spent*, a damaged land unit's movement allowance
  grows back with the damage cleared: a unit whose allowance damage had cut
  to 3 and that paid 6 to enter has 6 - 6 = 0 left, one that paid 3 has 3.
  A helicopter refuels in the city after the call (§Air units), ending its
  movement.

What the capture routine does to the city is the engine's existing,
partly native kernels (`engine::capture`, `capture-kernels.json`), not this
probe; the probe also does not follow the move routine past a real capture.

## Airlift and Paradrop (#564)

[`airlift-paradrop.json`](airlift-paradrop.json) and
[`airlift-paradrop-vectors.txt`](airlift-paradrop-vectors.txt) retain 2,000
contexts executed from unpatched `civ2.bak` under Unicorn by
`tools/airlift_paradrop_check.py` (byte-identical reruns, seed 5645), on the
harness and line format of §Air units: 400 Paradrop commands (`0x549316`),
800 paradrop executions (`0x4a9014`) and 800 Airlift commands (`0x54a474`,
execution `0x4a8e2c`). Original callees run unchanged; replaced ones are
declared in the report (the CRT `rand`, whose draws are counted, dialogs and
message boxes, the target mode, the diplomatic-incident check `0x53aede` and
the capture routine `0x53c765`, which is recorded). The engine replays every
context in `airdrop::tests::native_airlift_paradrop_vectors`, comparing the
draws and generator state, the unit, city, tile and stack end states and the
message keys; the 20 branches of the vectors are pinned by count.

- **Paradrop command.** A unit with `@UNITS` flag `0x100` must have spent no
  movement and not have dropped this turn (record flag `0x10`, cleared by the
  turn-start unit pass), else `PARADROPRULES1`; it must stand on a tile whose
  flag byte `+1` has `& 0x82 == 2` (a city or an airbase that is not
  polluted tile fails the mask), else `PARADROPRULES2`.
- **Paradrop target.** Ocean (`PARADROPTARGET`), a tile held by another civ's
  units, and a tile farther than `@COSMIC` row 19 (10 in Original; byte
  `0x5f5ecb`) by the distance `0x566c40` (wrapped Manhattan / 2,
  `PARADROPTARGET1`) are refused with no effect. A city of a civ the dropper
  holds a treaty with (any of word bits `0x0e`) asks the incident check for
  a human and, for an AI unit, spends all its movement and refuses. A
  landing clears the unit's orders and carrier, puts it at the head of the
  target's stack, marks the tile occupied and owned, and sets flag `0x10`.
  One CRT draw is taken per neighbour of the target on the map (the landing
  animation's direction). An empty enemy city is then captured: an AI unit
  spends its movement, every unit's damage is cleared, and `0x53c765(city,
  civ, 0)` runs.
- **Airlift.** Ships (`LIFTSHIP`) and aircraft (`LIFTPLANE`) are refused. The
  city needs an Airport (improvement 32; `NOAIRPORT`, or `NOAIRPORT2` when
  no other city has one) and must not have lifted this turn (city flag
  `0x10000`, `ALREADYAIRLIFT`, cleared by the owner's city pass
  `0x4709d1`). The destinations are the civ's other cities with an Airport;
  a destination that has already lifted is refused after the pick. Enemy
  Fighters (AI role 3, at war) whose movement points reach either city
  count one each, a veteran two; with any, the original asks
  `ENEMYFIGHTERS`. A lift flags both cities, spends the unit's movement,
  clears its orders and puts it at the head of the destination stack. Each
  interceptor draws one CRT value `% 6`; the first 0 shoots the unit down
  (`SHOTDOWN`, `0x56a8c2`, silently: no UNITKILLED).
- **Engine policy.** The incident check's verdict is stubbed in these
  contexts (the case's verdict); the check itself is §Incident check, which
  the engine's human drop now runs (the vectors replay with the verdict
  given). The Airlift order's `risk` flag is the player's yes to
  `ENEMYFIGHTERS`; an unconfirmed lift with interceptors is refused.

## Unit panel fuel (#564)

[`unit-fuel-panel.json`](unit-fuel-panel.json) and
[`unit-fuel-panel-vectors.txt`](unit-fuel-panel-vectors.txt) retain 1,000
contexts executed from unpatched `civ2.bak` under Unicorn by
`tools/unit_fuel_panel_check.py` (byte-identical reruns), on the harness of
§Air units. The probe runs the info panel's redraw `0x533329` in the Moving
Units mode (mode word `0x67a6e8` = 1) with an active unit, replaces the text
append helpers (`0x4094d0` clear, `0x409520` label, `0x40ce10` `:`,
`0x40cdf0` space, `0x40ce50`/`0x40ce70` parentheses, `0x40cec0` number,
`0x5b1230` strcat) and the layout/drawing helpers by recorders or zero
stubs, and stops at the first drawn text, the Moves line. Probe unit types
of every domain and range (0, 1, 2 and 4), damaged, part-way through their
movement and with any turns aloft up to and a little past their range.
`air::tests::native_unit_fuel_panel_vectors` compares every line with
`WorldState::unit_fuel` and the engine's moves text; three deliberate
breakages each fail it.

- **The line.** Label 12 (`Labels.txt`, "Moves"), `: `, the whole moves
  `(allowance - spent) / 3`, and, when the remainder is not 0, a space,
  the remainder, `/` and the divisor byte `0x5f5eb8` (3 in the probe).
  The original therefore writes "0 1/3" where our tooltips and the
  viewing panel write "1/3" (`tips::moves_text`); the Moving Units panel
  keeps the existing form.
- **The fuel figure.** When the unit type's range (type byte `+0x0b`) is 1
  or more, a space, `(`, `((range - turns aloft) * allowance - spent) /
  divisor` and `)` follow, with the turns aloft unit byte `+0x0f`, the
  allowance `0x568da2` and the spent movement unit byte `+0x0a`; C integer
  division, so a unit past its range shows a negative figure. A unit with
  no range (land units, most ships, helicopters) shows no figure. There is
  no "Fuel" word on the panel: the Labels entry of that name is the
  spaceship's.
- **Not in the original.** No low-fuel warning exists in the routines read:
  the only fuel message is `FUEL` at the crash.

## Go home (#564, #562)

[`go-home.json`](go-home.json) and [`go-home-vectors.txt`](go-home-vectors.txt)
retain 1,000 contexts executed from unpatched `civ2.bak` under Unicorn by
`tools/go_home_check.py` (byte-identical reruns), on the harness of §Air
units. The probe runs `0x4a3a6f(unit)` itself, with every helper it calls
unchanged (the wrapped distance `0x566c40`, tile readers `0x5700ff`,
`0x570f15`, `0x570169`, `0x5701d1`, the airbase test `0x5704a5`, the
allowance `0x568da2` and the moves left `0x568f99`); a counter on Skip Turn
`0x56cddc` tells a skip from no action. The contexts are a 20x20 map, wrapping
or flat, with several landmasses and ocean bodies, cities of two civs (some
dead slots), airbases and fortresses (occupied or not, of any owner), other
units (Carriers, Submarines, air units) and a unit of any probe type, with
damage, spent movement and turns aloft; the human mask is 0, 2, 4 or 6.
`go_home::tests::native_go_home_vectors` compares every line with
`WorldState::go_home` (the result, the orders, the destination and whether
the unit's movement ended); eleven deliberate breakages (the fuel budget up
and down a tile, the `>` of the gate, the `+ 1` on the turns aloft, the
landmass filter, the three tie rules, the missile/Submarine pairing, the
occupied-airbase and ocean skips, the human test of the gate) each fail it.

- **Who calls it.** The human Set Home City command `0x54884e`: with a city
  on the unit's tile it sets the home city; otherwise it calls `0x4a3a6f`.
  Ten AI call sites do too (`0x50bb58`..`0x50fc2a`). The routine never reads
  the unit's home city: before this slice the engine sent the unit to its
  home city by its own route policy, which the original does not do.
- **The refuge.** The nearest city of the unit's civ (strictly nearer
  wins, so the lowest slot among equals); a land unit (type domain 0) counts
  only cities on its own landmass (tile byte `+3`), any other unit every
  city. An air unit (domain 1) also counts the nearest of its civ's units that
  carry air units (type flag `0x80`, or, when the unit is a missile (`0x1000`),
  a Submarine (flag `0x08`)), anywhere on the map and itself included, and the
  nearest airbase among 45 offsets (table `0x5d1620`/`0x5d1650`, the unit's
  own tile among them) that is not ocean, has an owner (`0x5704a5`) and is
  not occupied by another civ (`0x57054f`: the tile owner nibble when the
  tile's occupied bit is set). The city wins ties, then the airbase over the
  carrier, each only when strictly nearer.
- **On an airbase.** An air unit that already stands on an owned airbase
  (any owner) does nothing, or, for a civ that is not human (mask `0x60765b`),
  ends its movement (`0x56cddc`).
- **The fuel budget.** For a human civ's unit whose type has a range
  (type byte `+0x0b` not 0), the distance to the refuge must not exceed
  `((range - (turns aloft + 1)) * allowance + moves left) / divisor`, with
  the turns aloft unit byte `+0x0f` read as a signed byte and C integer
  division. It is the figure of §Unit panel fuel. Otherwise the routine
  returns: no order, no message. An AI civ's unit is not checked.
- **The result.** A refuge on the unit's own tile ends its movement
  (`0x56cddc`). Any other refuge becomes Go To orders (`+0x11` = `0x0c`) with
  the tile at `+0x14/+0x16`; **no step is taken**, unlike the map drag's
  `0x4a3369`: the unit leaves with the owner's next order pass.
- **Go To has no fuel budget of its own.** No instruction between `0x48e615`
  (the pathfinder) and `0x4a3a6e`, which holds the Go To step `0x4a3369` and
  the order dispatch `0x4a399a`, reads the type's range (`0x5f470b`): the only
  range check on this path is the one above. The engine's Go To route
  policy (§Go To) is unchanged and does not limit aircraft.
- **Engine policy.** The engine runs the routine for the human command
  only; the AI policies make their own choices. The result of a human
  command with no refuge in reach is the silent `no-refuge`.

## AI Paradrop (#564)

[`ai-paradrop.json`](ai-paradrop.json) and
[`ai-paradrop-vectors.txt`](ai-paradrop-vectors.txt) retain 1,500 contexts
executed from unpatched `civ2.bak` under Unicorn by
`tools/ai_paradrop_check.py` (byte-identical reruns), on the harness of
§Airlift and Paradrop. The probe enters the paratrooper block `0x5115e7` of
the unit AI `0x50ee31` at its first instruction, from a frame it builds (the
unit's slot, civ and position, and the nearest own city's distance, from the
original's `0x42fffc` run natively); the block, its helpers and the paradrop
executor `0x4a9014` run unchanged, up to the block's four exits. Exits over
the 1,500 contexts: 312 drops, 988 reached the end of the city list without
one, 96 not at home (`0x511ae4`), 104 no paratrooper (`0x511bc6`). Of the
drops 204 land on the target city, 63 on another tile, and 45 are refused by
the executor, which the AI ignores. The contexts vary the dropper (a
paratrooper or not; in a city of its civ or elsewhere; spent movement; Go To
orders; type byte `+0x24` bit `0x10`; AI civ, human mask), up to four cities
of the other civs and its own (war word `0x2000`, peace, cease-fire, with
treaty bits beside war; empty, held by foreign units), units of the dropper's
or another civ around the cities, ocean cities, fortress and airbase tiles
(flags `0x40`, `0x42`) around them, the paradrop range and wrapping.
`airdrop::tests::native_ai_paradrop_vectors` compares each line with
`WorldState::ai_paradrop_target` (the drop or the exit, the distance 0 test,
the executor's effects through the §Airlift and Paradrop checks and its CRT
draws); eleven deliberate breakages (the war test, the range of the city
and of the tiles, the empty-city test, the Go To orders test, the unmoved
test, the own-unit give-up, the ocean test of the type, the scan order, the
tie rule, the scores of the defence, the distance and the city tile, the
fortress mask) each fail it.

- **The AI never airlifts.** The airlift executor `0x4a8e2c` has a single
  caller, the human Airlift command `0x54a474`; no routine of the unit,
  city or transport AI reaches either. The Paradrop executor `0x4a9014` has
  three callers: the human click handler `0x40e8aa`, the paratrooper branch
  of `0x50ee31` (this section) and `0x540f35` (below).
- **The block.** A paratrooper (type flag byte `+5` bit 0) of an AI civ that
  stands in a city of its civ (the nearest own city, `0x42fffc`, at
  distance 0), has spent no movement (record `+0x0a`) and has orders other
  than `0x0c` (Go To) takes the first live city, in slot order, on the
  current map, of a civ other than its own whose diplomacy word for the
  unit's civ has `0x2000`, within the paradrop range (`@COSMIC` row 19,
  byte `0x5f5ecb`; the distance `0x566c40`) and whose tile holds no units
  (`0x57054f` below 0). It then scans the ten offsets of `0x5d1600`/
  `0x5d1610` around the city, index 9 down to 0 (`(1,-1) (2,0) (1,1) (0,2)
  (-1,1) (-2,0) (-1,-1) (0,-2) (0,0) (0,0)`: the neighbours, then the city
  tile twice): a tile off the map, not landable for the type (`0x57073a`:
  type byte `+0x24` bit `0x10`, or the per-map table `0x66f8c6` not -2 for
  the terrain; the probe marks ocean -2) or farther than the range is
  skipped; a tile with units of the dropper's own civ **gives the city up**
  (the block goes on to the next city); a tile with other units is skipped;
  a free tile scores 500 for index 8, 50 for a fortress without a city
  (flags `& 0x42 == 0x40`), three times the terrain's defence byte and its
  distance, and the strictly highest score wins (so the first in the scan
  among equals). The best tile is dropped on; with none, the next city
  follows, and the end of the list leaves the block.
- **What follows from it.** The city tile scores 500 and nothing else comes
  near 75, so an empty enemy city that can be landed on is always dropped on
  itself, and the neighbours matter only as a veto (own units next door)
  and, for a city on ocean for the type, as the landing tile. The 500 and the
  50 are therefore only pinned to "larger than any other score": breakages to
  400 and to 40 are equivalent and survive.
- **Not covered.** What precedes the block in `0x50ee31` (earlier branches
  that might send the unit elsewhere first) is not run, so the verification
  is of the block, not of the whole routine. The dropped flag `0x10` is left
  clear in the contexts: the executor does not read it (only the command
  does), and a unit that has dropped is either away from its city or, having
  taken one, out of movement. The helper `0x540f35` (called by the battle
  routine `0x541425` for AI civs) is covered by the next sections' probe,
  §Reinforcement.
- **Engine policy for the built-in AI** (`BuiltInAi`, decision 0003: it sees
  only its own observation). It cannot see treaties, other civs' hidden
  units or an own-unit-adjacency beyond what it observes, so it applies the
  block's rules to the visible world, as it does elsewhere: every foreign
  civ is a target; a visible unit on the city or an own unit on a
  neighbour within range keeps the drop away; a paratrooper in its own city
  with movement left tries once per turn on the first visible foreign city
  within range. The engine refuses what a treaty or a hidden unit forbids,
  as for a human. `engine::airdrop::ai_paradrop_target` is the omniscient
  port, for tests and for a future full-AI port; no policy calls it yet.
  The `airdrop::tests::builtin_ai_paradrops_on_an_empty_visible_city_once_a_turn`
  and `builtin_paratrooper_drops_once_on_a_visible_empty_city_in_range`
  tests pin the policy.

## Incident check (#564)

[`incident.json`](incident.json) and
[`incident-vectors.txt`](incident-vectors.txt) retain 3,000 contexts executed
from unpatched `civ2.bak` under Unicorn by `tools/incident_check.py`
(byte-identical reruns), on the harness of §Sea transport: the routine
`0x53aede(a, b, mask)` runs unchanged with the senate `0x5250c8`, the wonder
helpers `0x444a61/0x444a28/0x4449b0`, the knowledge test `0x49c820` and the
clamp `0x566a30`. Replaced callees (declared in the report): the message box
`0x40cf90` (the key is recorded; the `ANNOY*` questions get the case's
answer), the name helpers `0x47a074/0x40cfc0` and the string slot `0x40cef0`.
The contexts vary the two diplomacy words (war `0x2000`, cease-fire,
peace, alliance, the vassal bit `0x40000`, the `0x1000` bit, others), the mask
(`0xE`, the only value any caller passes, and eight others), the alive mask,
the government of `a` (0..6), `b`'s reputation (0..200), `a`'s roll (the
boundaries of the threshold included), its flags word, the scenario flags
(`0x607640 & 0x80` with `0x5f5e50 & 1`), the United Nations (none, owned by
`a`, by `b` or by a third civ, expired or not) and the answer. Verdicts:
1,122 refused, 1,878 let go on; dialogs shown: `ANNOYALLIED` 356,
`ANNOYPEACE` 961, `ANNOYCEASE` 404, `ANNOYVASSAL` 148, `ANNOY` 10,
`OVERRULE` 275, `ALLOWUN` 113, `ALLOWAGGRESSOR` 263, `ALLOWHAWKS` 59, none in
1,121. `incident::tests::native_incident_vectors` compares each line with
`incident::check`; ten deliberate breakages (each of the senate's constants
25, 50, 15 and 75, the Democracy and Republic tests, the roll comparison,
the United Nations owner test, the reputation test and the mask test) each
fail it, and `the_vectors_pin_every_rule` shows every input moves a result.

- **The check.** Answers 1 to refuse and 0 to let the act go on. `a` at war
  with `b` (byte `+1` of its word of `b` `& 0x20`), no bit of the mask in
  the word or `b` not alive: 0, nothing shown. An alliance (`& 8`): shows
  `ANNOYALLIED` and refuses, whatever the answer. Else the question
  `ANNOYPEACE` (`& 4`), `ANNOYVASSAL` (`& 2` with `0x40000`), `ANNOYCEASE`
  (`& 2`) or `ANNOY` asks; any answer but yes refuses. After a yes the senate
  `0x5250c8(a, b)`: none below Republic (5), none when `0x607640 & 0x80` and
  `0x5f5e50 & 1`; a threshold of 25 when `b`'s word of `a` has `0x1000`, set
  to 50 (not added) when `a` owns the active United Nations (wonder 24),
  plus 15 per point of `b`'s reputation (byte `+38`), clamped to 0..75;
  `a`'s roll (byte `+30`) below it lets the act go on, else a Democracy (6)
  overrules and a Republic overrules when the civ's flags word `& 4`.
  `OVERRULE` is shown and it refuses. Without an overrule a Republic or
  better is shown why: `ALLOWUN` when `b` owns the active United Nations, else
  `ALLOWAGGRESSOR` when `b`'s word of `a` has `0x1000` or its reputation is
  not 0, else `ALLOWHAWKS`; it lets the act go on.
- **It writes nothing.** The treaty is broken afterwards: the capture routine
  `0x53c765` begins, for a mode below 2, with MAKEAGGRESSION `0x53ac50(
  conqueror, old owner)` (§MAKEAGGRESSION); a battle does the same. Every
  caller passes mask `0xE`: the Paradrop executor `0x4a9014` (`0x4a9207`,
  human only; an AI unit spends its movement and refuses), and the move,
  attack and Go To routines (`0x54e8e6`, `0x549094`, `0x4a368c`).
- **The roll.** Civ byte `+30` is `rand() % 100`, written for every civ but 0
  at the start of its turn (`0x5294ca..0x5294e7`, the CRT generator that
  combat also uses). The engine does not hold it and drawing it would move
  every later combat roll, so `WorldState::senate_roll` is engine policy: a
  hash of the turn, the civ and the game's seed word, uniform in 0..100 and
  fixed within a turn.
- **Engine.** `engine::incident` ports the check as a pure function of the
  words it reads (`incident::Parties`). A human `Paradrop` order carries
  `sure`, the answer to the question, as Airlift carries `risk`; without it a
  treaty city is refused, with it the check runs; both clients ask the
  question first (`HumanSession::preview_incident`, a Proceed/Cancel
  confirmation in our words) and show a notice for an alliance or an
  overrule. The capture (`capture_city`) now begins with MAKEAGGRESSION, as
  the native routine does for every mode-0 capture; its treaty-break
  consequences `0x44af04` are still not modelled. The `ALLOW*` explanations
  are not shown. Not ported: the call sites in the move, attack and Go To
  routines (the engine's movement ignores treaties), so only a Paradrop
  can meet the check.

## Reinforcement (#564)

`tools/reinforce_check.py` executes the unpatched `civ2.bak` routine
`0x540f35(civ, x, y)` under Unicorn on synthetic contexts (the 20x20
wrapping map of `tools/airlift_paradrop_check.py`); 2,000 contexts in
`reinforce-vectors.txt`, summary in `reinforce.json`, replayed by
`reinforce::tests::native_reinforcement_vectors` with 23 effective mutations
killed (every comparison, constant and branch of the port).

- **Who calls it.** The battle routine `0x541425` calls `0x540f35` twice,
  both times for an AI attacker's civ, with the tile the attack took or
  cleared. The first name for it, the nuke-aftermath helper, was too narrow:
  every such attack reaches it.
- **First pass, one paratrooper.** The first live unit of the civ (slot order,
  current map) whose type has the paratrooper flag (type byte `+5` bit 0),
  that stands on a tile whose flag byte `+1` has `& 0xC2 == 2` and an owner
  (`0x57042e`: a city tile that is neither an airbase nor polluted), has
  spent no movement (`0x568f99` and its allowance `0x568da2`) or has the
  record flag `0x100`, has not dropped this turn (record flag `0x10`) and is
  within the paradrop range (`@COSMIC` row 19, byte `0x5f5ecb`; the distance
  `0x566c40`) of the tile, is dropped there with the executor `0x4a9014`, and
  the routine ends. The flag `0x100` is set by the unit AI at `0x506c4a` for
  a unit with orders 1 or 2 (the only writer found); the engine does not keep
  it and takes it as an input.
- **Second pass, Go To.** With no paratrooper, every live unit of the civ, or
  of an ally (the civ's diplomacy word for the owner `& 8`; the owner not
  human and not the owner of the tile, `0x570169`), whose type has domain 0
  (type byte `+9`) and an attack strength (`+0x0c`, a signed byte, nonzero),
  that has movement left, is not a role-1 unit (`+0x12`) on a city tile
  (`0x57042e` >= 0), lies at most 6 tiles from the tile and on its landmass
  (`0x5701d1`, tile byte `+3`), asks the pathfinder `0x48c9c5(x, y, budget)`
  with budget twice the movement left (the globals `0x5d5850`, `0x5d5848`,
  `0x628bc0` and `0x628bc4` hold the unit's civ and type and the tile). An
  answer above 0 and not 8 writes orders `0x0c`, destination `+0x14/+0x16`
  and the AI mission byte `+0x0e` = `0x4b`; any other answer leaves the unit.
  The calls are in slot order, and the native vectors record each one's
  arguments and globals: the engine replay answers the same list and
  compares every call.
- **Replaced callees.** The pathfinder `0x48c9c5` (the probe returns a
  per-case answer, including 0, -1 and 8; the search itself is ported in the
  tenth slice, §Pathfinder) and the paradrop executor `0x4a9014` (recorded; its own probe is
  `tools/airlift_paradrop_check.py`).
- **Engine.** `WorldState::reinforcement` is the omniscient port, taking the
  pathfinder as a closure; `reinforcement_search` answers it with the ported
  search (§Pathfinder) and
  `order_reinforcements` writes the Go To orders (the mission byte is not
  kept). Nothing in the engine's battle calls it yet: that waits for the
  full-AI work, with the pathfinder.


## Pathfinder (#562, #564)

`tools/pathfinder_check.py` executes the unpatched `civ2.bak` search
`0x48c9c5(x, y, budget)` under Unicorn on synthetic contexts (the 20x20
wrapping map of `tools/airlift_paradrop_check.py`); 800 contexts and 1,566
searches in `pathfinder-vectors.txt`, summary in `pathfinder.json`, replayed by
`pathfinder::tests::native_pathfinder_vectors`: the answer, whether it
flooded, and the cost map's non-zero cell count and CRC after every call, with
80 of 81 mutations killed (every comparison, constant and branch of the port;
the survivor is the queue-full exit below). Every tile accessor, wrap and distance helper, stack walker and the CRT
`memset` run unchanged; only the debug drawing at the end is off
(`0x5d5858` is 0). The routine's frame is cleared before each call (a local
it can read before it sets it is otherwise a stale value). Two contexts in
eight are stress maps (roads, rails and rivers on every tile and a start the
flood cannot enter, so that it queues tiles again and again; ten searches
wrap the 0x900-entry ring), two in eight crowds (own stacks round the
start, foreign and allied stacks beside them, for the own-tile charge), one in
eight a duel (a six-tile land of two equal routes, so that only the exact
own-tile, resource and treaty charges decide the first step); a query may name
a different destination than the one before it, the cache carried between
calls.

This is the search under the Go To step finder `0x48e615`, the AI's route
tests and the reinforcement `0x540f35`. The caller leaves the unit type
(`0x5d5848`), its civ (`0x5d5850`, -1 for none), the destination
(`0x628bc0`/`c4`) and two flag words (`0x5d584c`, `0x5d5854`) in globals.

- **It floods from the destination.** A 48 x 48 dword cost map
  (`0x66d4b0`; the cell of a tile `(rx, ry)` away from the destination is
  `a = (rx + ry) >> 1`, `b = rx - a`, at `(b + 24) * 48 + a + 24`; tiles
  have even parity, which with the window below keeps every cell inside),
  a first-in first-out ring queue of 0x900 entries (`0x628be8`, `0x62afe8`).
  The destination costs 1; a neighbour costs the popped cell's cost plus the
  step cost, and a cell is queued again whenever its cost improves. An entry
  costlier than the budget is popped and not expanded; popping the start
  shrinks the budget to the start's cost and does not expand it; the flood
  ends when the queue is empty, when the head wraps to 0 (after 2,304 pops)
  or when the tail meets the head. A neighbour is skipped when
  `((|dx| + |dy|) & ~1) >= 0x30` from the destination, when off the map
  (`0x4030f0`), when not landable (`0x57073a`), when its domain is not the
  unit's (ocean against a sea type) unless it is the start or the
  destination, and, for a sea unit that starts on land, when its landmass is
  `& 0x3f == 0x3f` or its word `+4` (`0x61bcac`) is 1.
- **The cost map is cached.** `0x62d3ec`/`0x628bd8` hold the destination of
  the last flood. A call for the same destination whose start cell is already
  non-zero skips the flood, whatever the budget, the unit type or the civ
  of the flood that filled the map, and runs the first-step choice when the
  budget is above 0 (the final budget reads 0). A call for another
  destination, or for a start the map does not reach, floods again.
- **The step cost.** With `0x5d584c` the step costs 1; else 1 when the popped
  tile and the next are rail or cities; else 4 for a type with flag `0x200`
  (type byte `+5` bit 1); else 4 when both are road or cities; else the call
  fails when `0x5d5854` is set; else 4 for a diagonal river step (river on both
  tiles, one tile apart in x, one in y); else `mult << 2` for a slow type (the
  type's move byte `+0x0a`, the rules' move times `mult`, at most `mult`)
  and `terrain cost * mult << 2` for the others, `mult` being the road
  multiplier byte `0x5f5eb8`. A type with flag `0x20` (`+4`) pays another
  `mult << 2` to enter a resource tile. Before the step: a tile held by
  another civ (`0x570599`: the city's owner, else the units') is closed to a
  unit with a civ; a tile held by the unit's own civ, not human, whose flag
  byte `& 0x43 == 1` (units, no city, no fortress) and that has a foreign
  non-allied neighbour (`0x56b0d3`) costs 16 for each unit of the same role
  stacked on it (`0x56b92f`; 8 in the first-step choice); a tile of another
  civ at peace with the unit's civ (`0x5705e9`: site bits `>> 5` of byte `+2`,
  the diplomacy word's peace bit 4 and not its alliance bit 8; never for civ 0
  or -1) costs `mult << 2` to a role under 5.
- **The first step.** When the flood left the budget below the argument, each
  of the start's eight neighbours (the same window, map, landable and domain
  rules) with a cost above 0 and below the start's is a candidate; its total
  is its cost plus the step cost from the start (the facts of the start tile
  stand in for the popped tile's); the least total wins, a tie going to the
  neighbour nearer to the destination (`0x566dad`; the routine compares the
  best with itself, so a tie always reaches the distance test). With the
  `0x5d584c` flag the total is the cost plus 1 and none of the charges apply
  (the routine jumps past them), where the flood adds the resource charge.
  The answer is the direction `0..7` of `0x5d1600`/`0x5d1610` or -1; no
  direction 8 is ever produced, so the reinforcement's test `> 0 && != 8` is
  just `> 0` (direction 0, the north-east step, never sends a unit).
- **Engine.** `WorldState::route_search(rules, &mut PathCache, &Route)`
  answers `RouteAnswer { direction, flooded }`; the cache is the caller's
  (`PathCache::default()` is a fresh map). `WorldState::reinforcement_search`
  asks it for a [`RouteQuery`] of the reinforcement. Policies: ocean is
  landable only for a type with the advanced flag `0x10` (the per-map
  table `0x66f8c6` has only the ocean's `-2` in the probe); a tile outside
  the 48 x 48 map reads 0 (the original reads memory; unreachable at even
  parity); a civ of -1 holds no tile in the first-step choice (the stale
  local, above); the debug drawing is not ported.
- **Not covered.** The queue's full exit (the tail meeting the head) is not
  reached by any search (the most any pops is 2,304: the ring's size). The Go
  To step finder `0x48e615` that wraps this routine is the next section.


## What an ordinary step costs (#803)

`tools/movement_step_check.py` runs the whole move routine `0x54c69b(unit, direction, 3)` of the unpatched `civ2.bak` for 2,000 authored steps
(`movement-step-vectors.txt`, `movement-step.json`; native probe), half of a person's unit and half of a computer civ's.
`movement::tests::native_movement_step_vectors` gives each as an order (`Order::Move`; the entry of `OccupyCity` for a foreign city) and compares
the tile, the movement left, the orders after a stay, the CRT draws and state, the reason and what a refusal shows.

- **Zone of control** (`0x54ccd3`, static and probed). A land unit's step is refused when the unit stands on land, the destination holds **no
  unit at all**, both tiles are in a zone (`0x56b307`) and the type lacks flag `0x02`. A tile is in a zone when it is no city and a neighbour on
  the same kind of ground (ocean or land) holds units of another civ, barbarians included, that the **mover's own** diplomacy word does not call an
  ally (bit 8; the other civ's word does not count). A city without units holds no zone. So the exceptions are: into or out of any city, onto a tile with a
  friendly unit, ashore from a ship, ships and aircraft, and the types with the flag. An airbase is no exception.
- **What the refusal does.** Nothing is spent. The orders become `0xff` (`0x550e90`). For the person at the screen it plays sound `0x69`,
  opens the box `@ZOC` only with the tutorial on (`[0x60763b] & 1`), and shows the units on the neighbours of the refused tile on the same
  kind of ground (`0x54bde1`). For a computer civ none of these three happen; its unit's counter `+0x10` rises, and the twentieth refusal in a row spends its movement
  (`0x550f50`).
- **Cost** (`0x54e93b`). In this order: 0 with a railroad or a city at both ends; a third for a type with flag `0x200`; a third with a road or a city at both ends; a
  third for a diagonal step with a river at both ends; else the entered terrain's cost. An airbase is no city (track P: it is one in MGE). Ships and aircraft pay one point.
- **The partial-move roll** (`0x54eb47`). A land unit that has spent movement this turn and has less left than the cost enters only when
  `rand() % cost` is below what it has. Otherwise it stays, loses the rest, keeps its orders, and the routine answers 1. It is the same for the person at the screen and for a
  computer civ; static: a second person elsewhere on a network is exempt. A cost of a third or nothing takes no draw, nor does a unit's first step of a turn.
- **Not modelled**, recorded by the probe's `computer` contexts: a computer civ's unit is refused, and its movement spent, for a step straight
  back after a move (`0x54ee56`, needs record byte `+0x0d`) and for joining a crowded own tile in the open (`0x54eec4`: four units, or two when the step uses up its movement);
  and the twentieth refusal above. Static only: `0x54ed2a`, a computer Diplomat's or strong attacker's Go To that waits a square away.
- **Not reached:** attacks, villages, caravans' and Diplomats' own branches, ground closed to all units, other maps, a road multiplier other than 3 and a move cost of 0.

The recorded turn-50 and turn-51 witnesses agree independently: where an older staged recipe falls back on an ordinary order of the built-in player, that
order now does what the original did in `import-turn50-civ7-road.json`, `import-turn50-civ7-arrival.json`, `import-turn51-east.json` and
`import-turn51-civ5-exhaustion.json`, down to the random state after a failed roll.

**Engine policy, not native:** a person's refused order changes nothing at all, the shown units included, because rejected human commands are rolled back; and once a
zone has refused one of its steps, a built-in player leaves out the steps its own view shows a zone would refuse (`AiV1::mark_zones`).

Command: `python3 tools/movement_step_check.py --check` (needs both editions for the harness; MGE is never run).

## Go To step finder (#562, #564)

`tools/gotostep_check.py` executes the unpatched `civ2.bak` routine
`0x48e615(unit)` under Unicorn on the same synthetic 20x20 wrapping contexts
(`gotostep-vectors.txt`, summary in `gotostep.json`), replayed by
`step_finder::tests::native_step_finder_vectors`: the answer and the three
changes it makes to the unit, for 800 contexts and 2,355 queries (`-1` and every
direction occur), with 48 of 55 mutations killed (the seven survivors cannot
change an answer, below). Every callee runs unchanged: the route search `0x48c9c5`,
the tile accessors, the wrap and distance helpers, the zone-of-control test
`0x56b307`/`0x56b1d3`, the movement allowance `0x568da2`, spend-all-movement
`0x56cddc` and the coarse-region fallback `0x48dd22`, run on empty region
maps. The probe clears the stack below the routine before each call, because
the search it calls reads a local before setting it when its civ is -1 (the
port treats that as holding no tile, as in §Pathfinder). The contexts are: mixed
worlds (blobs, or dense land with rivers, roads, rails, cities and owners),
island crowds with ocean goals (where a land unit's search finds no route and the
greedy choice decides), coasts (a sea unit beside an own city, the goal
inland), seams (units on the edge columns, the goal one step away across
it), zones of control (an enemy beside the start and the straight step; start
or step a city; every treaty word) and air units among cities. Each query sets
the unit's destination, the civ word, `+0x0d`, the movement spent, the flag
`0x8000` and orders `0x0c`; the answer, the orders, whether the movement spent
changed and the flag afterwards are compared.

This is the routine behind the human's Go To step (`0x4a3369`, which leaves
the civ of the search in `0x5d5850`: the owner, or -1 for orders with bit
`0x10`; the counting-steps and roads-only flags are 0) and the AI's move
planner (`0x50a87f`, which stores each answer in the unit's `+0x0d`).

- **Order of business.** A destination off the map or on the unit's own tile
  answers -1 and changes nothing. The x offset is corrected through the seam
  at the edge columns (`width - 2 <= goal x` with unit x at most 1, and the
  mirror). A destination one step away (`0x566c40`, half the sum of the
  offsets, at most 1) answers the direction whose offset has the signs of
  `(dx, dy)` (`0x48c880`). An air unit skips the search; any other unit asks
  `0x48c9c5` with budget 999 when the destination is under 23 steps away and
  answers a direction of 0 or more. Otherwise, or when the search fails,
  `0x48dd22` looks for a waypoint through coarse 4x4 region maps
  (`0x5deaf0` land, `0x5deaf4` sea, `0x5deaf8` scratch) and then the search is
  asked again with budget `0x3e6` when the waypoint is near; with empty
  region maps it answers 0 and leaves the destination alone. The last step is
  a greedy choice among the eight neighbours.
- **The greedy choice.** The score of a neighbour is
  `((straight << 2) + |rest dx| + |rest dy| + cost) << 2`, plus 1 when it
  holds units and `straight` is not 0; the lowest wins, the first on a tie, and
  the best starts at 9999. `straight` is `2 * long - (half - short + 1)` of
  the offset left after the step (`half` is half the sum of the offsets'
  absolute values, `long` and `short` the larger and smaller of them; the
  offset to the goal is corrected through the seam first), and a human's
  unit skips a neighbour whose `straight` exceeds the current tile's. A
  neighbour is refused when off the map; for an air unit when it is a known
  city (flag byte `& 0x42 == 0x42` with an owner nibble) other than the
  destination; when the units on it belong to another civ; when it is not of
  the unit's kind (ocean for a sea unit, land otherwise: air units take any)
  and not the destination city of the unit's own civ; and when the unit starts
  in a zone of control and the step enters one. A zone of control
  (`0x56b307`) is a tile, not a city, with a neighbour of the same kind of
  terrain holding units of a civ that is not the unit's civ and whose
  diplomacy word lacks the alliance bit `8`; a type with flag `+4 & 2` ignores
  it. The cost of a land unit's step: 1 along rail (the unit's tile and the
  step's), 4 along road, 4 along a river for a diagonal step, else the
  terrain's move cost times the road multiplier times 4 when the unit's
  movement allowance (`0x568da2`) exceeds the multiplier, else the multiplier
  times 4; a sea or air unit pays the multiplier times 4.
- **Giving up.** When the answer is the reverse (`^ 4`) of the unit's `+0x0d` for a
  non-air unit that has spent movement, or no neighbour was found (the answer
  8), the routine returns -1 and clears the orders (`+0x11 = 0xff`); a
  human's unit then also spends its movement (`0x56cddc`) and clears the flag
  `0x8000` only when that flag is set, any other civ's unit always spends.
  A destination reached by the offsets (impossible after the first tests)
  clears the orders and spends the movement unconditionally.
- **Engine.** `WorldState::step_finder(rules, &mut PathCache, unit,
  &StepRequest { civ, last_direction, spent, flag_8000 })` answers a
  `StepAnswer { direction, clear_orders, spend_movement, clear_flag }`. The
  tile facts come from the real world: the original reads the live map for
  its own map index (`0x6762f8`). The record's `+0x0d` and flag `0x8000` are
  request inputs because the engine keeps neither.
- **Wired into Go To.** The human's Go To (`goto::advance_goto`,
  `start_goto`) takes every step from this routine: the request's civ is -1 for
  the `0x1c` variant and the owner otherwise (`0x4a3369`), `spent` is movement
  below the allowance, `last_direction` is the previous step of the same walk
  and flag `0x8000` is never set. Engine policy on top: the cost map lives for
  one walk, a step onto a foreign unit is refused (the search does not treat one
  as a wall and a Go To never attacks), and a refused move clears the orders.
- **Not covered here.** The coarse-region fallback `0x48dd22` (and `0x48e33b`,
  `0x48e297`, `0x48dbe4` under it) runs on empty maps in these 800 contexts (the
  20x20 probe world cannot make a destination 23 steps away); it is ported and
  checked in §Coarse regions and the Go To fallback. Mutations that cannot change an answer are: the
  direction table's sign pairs are unique (so the last match is the only
  match), the cost of a sea or air step is the same for every neighbour, the
  score's scale does not change an order, the `straight != 0` guard of the
  +1 (a neighbour with `straight` 0 is the goal itself, which the adjacent
  case answers first), the river step's y test (a diagonal river step has
  x distance 1 only on a diagonal), and the destination test of an own city
  (the goal is never a neighbour in the greedy choice, so the clause never
  holds).

## Coarse regions and the Go To fallback (#562)

`tools/region_check.py` executes the unpatched `civ2.bak` routines under
Unicorn on synthetic **50 x 34** wrapping worlds (the `gotostep_check.py`
harness, resized: the 20 x 20 world cannot put a destination 23 steps away, and a
size that is a multiple of 4 would hide the rounding of the region maps' size).
`region-vectors.txt` (2.4 MB) and `region.json` hold 300 contexts, replayed by
`region::tests::native_region_vectors`:

- the **builder `0x523e40`** with `0x524143` under it: both coarse region maps
  and the route search's cost cache after it, byte for byte (113,662 set link
  bits);
- the **fallback `0x48dd22`** with `0x48e33b`, `0x48e297` and `0x48dbe4`: 1,670
  queries (879 answer 1, 849 move the target to a waypoint), each compared on
  the answer, the target globals `0x628bc0`/`0x628bc4`, the unit-type global
  `0x5d5848` afterwards, the flood's scratch map `0x5deaf8` (CRC) and the cost
  cache afterwards (destination, filled cells, CRC), run on the native maps;
- the **whole step finder `0x48e615`** on the same worlds, 894 queries (every
  direction and -1, a third of the movers flying: air units skip the fallback, `0x48e7ec`), with the region maps given: this is where the fallback's
  waypoint, the second route search and the greedy choice meet.

Every callee runs unchanged (the route search, the tile accessors, the wrap and
distance helpers, the CRT memset); replaced: the per-map selector `0x56e2c3` and
the UI pump `0x40325c` (the probe has one map) and the debug word `0x5d585c`
is 0. The vectors hold synthetic maps and numbers only. The replay's mutation lists: `mutations/region.json` (31 of 31 breakages killed) and `mutations/region-step-finder.json` (5 of 5); the 5 + 2 that the vectors cannot tell apart are in `region-survivors.json` and `region-step-finder-survivors.json`, all unreachable: an `x == width` tile (every x is wrapped first), a distance of exactly 23 for the stand-in search or a waypoint (the anchors lie a few steps apart), a cost of 5 under a budget of 5 (the answer needs a cost below it), a waypoint search budget of 998 against 999, and the 256-entry flood ring never holding 128 of the 117 blocks.

What the routines do, from the disassembly and confirmed by those runs:

- **The maps.** Two byte maps of `ceil(w/4) x ceil(h/4)` cells (`0x6705aa`,
  `0x6705ac`): `0x5deaf0` for land and `0x5deaf4` for sea, one cell for every
  4 x 4 block of tiles. The loader reads and writes them as the `2 * w' * h'`
  block before the landmass table of a save (the block the SAV reader frames as
  opaque); the builder fills them. For each map, then each kind (land: tiles
  that are not ocean; sea: ocean) the maps are cleared and, for every block
  `(cx, cy)` (x outer, y inner) with an anchor, the block's tile `(4cx+1,
  4cy+1)` or the one below-right of it (x wrapped, first on the map of the
  kind: `0x524143`/`0x48e297`), each of the four directions `d = 0..3` of the
  ordinary neighbours `(0,-1) (1,-1) (1,0) (1,1)` (`0x5d1680`/`0x5d1690`)
  whose anchor is on the same landmass and within 4 steps (`0x48dbe4`, budget
  5, with the counting-steps flag `0x5d584c` set) sets bit `d` of the block and
  bit `(d + 4) & 7` of the neighbour.
- **The distance `0x48dbe4(from, to, kind, budget)`.** Half the sum of the
  offsets (`0x566c40`): 0 is the answer for 0, -1 from 23 steps away. Else it
  sets the unit type global `0x5d5848` to 2 (land) or `0x21` (sea) and the
  civ to -1, runs the route search and answers its direction when negative,
  else the global `0x628be0`: **the start's cost, or 0 when the search's cache
  answered**. It restores the civ and **does not restore the type**: the
  finder's next search runs with the stand-in (`Fallback::search_type`,
  `RouteAnswer::cost`).
- **The block of a tile `0x48e33b`.** A tile's block is used when its byte is
  non-zero, the anchor exists and `0x48dbe4(anchor, tile, kind, 0x12)` is not
  negative; else the neighbouring block with the smallest distance for which
  the same holds. **The neighbour scan uses the offsets of the tile steps**
  (`0x5d1600`/`0x5d1610`, `(1,-1) (2,0) (1,1) (0,2) ...`) as block offsets,
  where everything else uses the ordinary neighbours (kept as is). The answer
  is whether a block was good; the target globals hold the block's
  coordinates either way (the own block when none was).
- **The fallback `0x48dd22(x, y, goal_x, goal_y)`.** The kind follows the
  unit type's domain (2: sea). With the start's block and the destination's, a
  flood from the destination's block over the maps' links, numbering blocks
  1, 2, ... in a ring queue of 256 entries (indices masked with `0xff`) until
  the start's block is popped; then the neighbour of the start's block with the
  smallest number (ties to the one nearer the destination by `0x566dad`)
  gives the waypoint: that block's anchor tile (`0x48e297` kind search). The
  answer is whether the flood reached the start's block; the target globals
  hold the waypoint, or the destination when there is none (or the first block
  failed: then the answer is 0).
- **In the finder** (`0x48e615` at `0x48e86c`): the destination `0x628bc0`/
  `0x628bc4` the greedy choice steers by is the waypoint when the fallback
  answered 1; when that is under 23 steps away the route search is asked once
  more for it with budget `0x3e6`, with the stand-in type the distance routine
  left, and a direction of 0 or more is the answer.
- **Engine.** `engine::region`: `RegionMaps`, `WorldState::build_region_maps`,
  `region_fallback`, `RegionCache` (`absent` for no links as before, `lazy` to
  build on first use, `given`); `WorldState::step_finder_regions`. The human's
  Go To builds the maps on a walk's first need with a search cache of its own
  (engine policy: the original builds them at game start and keeps one cache
  for the whole game). This changes the human's Go To for far destinations
  (stated in the CHANGELOG); `step_finder` itself, with no maps, is as before
  (the 800 contexts of §Go To step finder still pass). `goto::tests` and
  `region::tests::far_go_to_finds_the_gap_in_a_wall` show a unit walking 23
  steps and through a gap in a wall of ocean that the greedy choice alone
  cannot pass.
- **Not ported / not claimed.** Reading the saved block instead of building the
  maps (the builder's two callers `0x4037a5` and `0x405cf6` were not
  identified); more than one map (the original loops over every map of a file);
  the debug word; the cost cache's state across a whole game.

## Automate Settler (#560)

`tools/automate_check.py` executes two small routines of the unpatched `civ2.bak` on the
harness of `pillage_check.py` (`automate-vectors.txt`, summary in `automate.json`): 1,500
contexts replayed by `automate::tests::native_automate_vectors` (11 of 11 breakages killed,
`mutations/automate.json`):

- the **command `0x549c81`** (called from the key handler `0x40f1c4` and the menu `0x4bd377`): for
  the active unit (`0x60764e`), when its type's role byte (`0x5f4712`) is 5 (Settlers) it sets
  **bit `0x8000` of the unit record's word `+6`**; any other role changes nothing. 206 contexts set it;
- the **helper `0x56d0eb(slot)`**: for a slot of 0 or more it writes orders `0xff` (`+0x11`) and clears
  the bit; a negative slot does nothing (551 contexts clear it).

The bit is the "automated" mark. Found by reading, not run: the human's unit loop **`0x473127`**
(224 instructions) tests it (`test ah,0x80` at `0x47342c`) and runs the unit AI dispatcher `0x51b2bf`
for the unit, counting the runs and spending the unit's movement (`0x56cddc`) after the twenty-first
(run natively since: §The human player's unit loop); a unit
without the bit takes the turn-start order pass `0x4a399a`. Before that, with the game flag
`[0x60763b] & 1`, an idle Settlers-role unit (orders `0xff`, role 5) that `0x56c960` calls active
goes to the tutorial's settler advice `0x472ce8`. Other writers of the mark's clearing: the Go To step finder's give-up
(§Go To step finder: the "flag `0x8000`" there **is** this mark), the move routine at `0x550d89`, `0x549139`
(callers `0x40e3b6`, `0x40f592`, `0x4bd377`) and `0x571fa0` at `0x5727c8`, none ported as such.

Engine: `Unit::automated` (loaded from the record, **not in the checksum**), `WorldState::automate_unit`
and `stop_automation`; the units work in `native_ai::automated`.

[`automate-visit.json`](automate-visit.json), [`automate-visit-vectors.txt`](automate-visit-vectors.txt): 2,400 whole turns `0x47355b` of a person with one automated Settlers unit, by `tools/automate_visit_check.py --check` (about a minute on four cores), replayed run by run by `native_ai::tests::visits_automated`. The strategy pass's mark `0x200` keeps a person's
automated Settlers from founding cities. [Row 10 fragment](../tracks/fragments/row10.md).

## Unit AI prologue, part A (#560, #561)

`tools/unit_ai_prologue_check.py` executes the unit AI `0x50ee31` of the unpatched `civ2.bak` **from its
first instruction** under Unicorn on the harness of `pillage_check.py` (`unit-ai-prologue-vectors.txt`,
summary in `unit-ai-prologue.json`): 3,000 contexts, replayed by
`unit_ai::tests::native_unit_ai_prologue_vectors` (28 of 28 breakages of `WorldState::unit_ai_prologue`
killed, `mutations/unit-ai-prologue.json`). The frame is filled with a sentinel first, so the vector lists
**every local the prefix writes** (offset below `ebp` and value); with them the probe compares where it
stopped (`0x50f377`, the start of part B; `0x509a51` for a barbarian unit, 325 contexts;
`0x51b2b5` for orders 4..=9 or `0xb`, 310), the unit's flag word, every treaty word and attitude that
changed, the replaced calls (`0x554aa0`, the original's uniform draw, answered from the case and logged; `0x5692f7`
removal) and the globals `0x6673f4` and `0x5e6f70`. Every other callee runs unchanged. The worlds have
ocean among land, foreign units and ships beside the unit, cities of every civ (some far), random treaty
words, attitudes, ranks, difficulties, human masks, per-type roles and flag dwords. Synthetic numbers only.

What part A does is in the module documentation of `engine::unit_ai`; the frame table is in
`docs/remote-handoff.md` ("The unit AI's prologue"). Found by running it, beyond the first reading: the
attitude block's treaty bit `0x20` needs a human enemy, difficulty above 2, an attitude above 60 after the
+1, a rank above the unit's civ's and a draw of 0 (2365 contexts reach part B; the
probe aims 30% of its contexts at that path); the "far" clearing of the unit's word bit `0x200` applies only to
computer civs; the nearest-city search keeps the **later** slot on a tie and starts from 9999.

Not covered: everything from `0x50f377` on (part B and the type-specific blocks); the callees `0x554aa0`,
`0x509a51`, `0x5692f7` are exits or answers, not run. **Not wired**: the built-in AI has none of this frame;
the engine's `Unit` has no flag word, so the unit's word `+6`, the rank bytes `0x607772` and the counters
`0x5f7270` are inputs (`PrologueEnv`).

## Unit AI prologue, part B (#560, #561)

`tools/unit_ai_prologue_b_check.py` enters the unit AI `0x50ee31` of the unpatched `civ2.bak` **at `0x50f377`** under Unicorn
on the harness of `pillage_check.py` (`unit-ai-prologue-b-vectors.txt`, summary in `unit-ai-prologue-b.json`): 3,000 contexts,
replayed by `unit_ai::tests::native_unit_ai_prologue_b_vectors` (20 of 20 breakages of `WorldState::unit_ai_part_b` killed,
`mutations/unit-ai-prologue-b.json`). The frame is sentinel-filled and the ten locals the part reads are set (`-0x178` the nearest
city's distance, `-0x84` its slot, `-0x3c` the own nearest city, `-0x144` the domain, `-0x168`, `-0x180`, `-0x104`, `-0xd0`,
`-0xe4`, `-0x128`); a **write hook on the frame** lists every local written with its value (so a write of an unchanged value is
seen too). The probe compares where it stopped (`0x50f716` 1,680 contexts, `0x51b2ab` 791, `0x51b2a6` 220, the call of
`0x505b1f` 309), every frame write, the unit's orders, the global `0x6673f4` and the goto call's arguments. `0x568f99` (the moves
left) is read natively at `0x50f567` and is an input of the replay; every other callee (`0x57054f`, `0x57024c`) runs unchanged.
Worlds: random treaty words, reputation bytes `0x5f68c6`, pair counters `0x5f68f0`, tile claims, damage values chosen at the
quarter and half boundaries, per-type role, hit points and hold; half the contexts open every gate of the "next to a foreign city"
block (371 contexts take it).

What part B does is in the module documentation of `engine::unit_ai` and the table in `docs/remote-handoff.md`. Found by
running it: the first generator reached the gate in 82 of 3,000 contexts and five breakages survived (the empty-tile test,
the treaty mask, the clearing of the orders, the half-health class and the hold exit's moves test), so the generator now aims
at the gate and at the class boundaries; the replay also checks the **world's** unit orders, not only the returned ones.
The "tile owner" of `0x57024c` is the tile's claim (byte `+2 >> 5`), not the owner nibble.

Not covered: everything from `0x50f716` on (the type-specific blocks, the healing exit's target `0x512067`, the shared
tails); `0x505b1f` is an exit, not run. **Not wired.** The reputation bytes, pair counters and moves left are inputs
(`PartBInputs`).

## Ferrying port search (#114)

`tools/ferry_search_check.py` enters the unit AI `0x50ee31` at `0x512950` (the probe class of part B with a real `0x505b1f`; stop `0x512dba`) with a
sentinel-filled frame and the locals the loop reads, and lists every local written with a write hook (`ferry-search-vectors.txt`,
`ferry-search.json`): 3,000 contexts, 1,425 of them improving the best city and giving the unit go-to orders, replayed by
`ferry_search::tests::native_ferry_search_vectors` (22 of 22 observable breakages of `WorldState::ferry_port_search` killed,
`mutations/ferry-search.json`; four unreachable or equivalent ones in `ferry-search-survivors.json`: dead city slots and the map word (one map), the
byte `+0xf` of 0 (never `-1 - x`) and the `& 0x3f` mask (needs a city slot of 32 or more, out of the harness's 16)). Every callee runs unchanged:
`0x435ca5`, `0x4358f8`, `0x50cd73`, `0x566dad`, `0x5691ed`, `0x56b92f`, `0x505b1f`.

What it is: the AI **ship's choice of the own port to ferry to**. Over the city table in slot order the own cities of the active map with the port flag
`0x80` (and, with flag `0x200`, the passenger tag `unit.+0xf == -1 - (city & 0x3f)`) that share water with the unit are scored; the **lowest** score wins
(distance, +16 for a tile with more than one role-4 unit (one at distance 0), +16 when the landmass is wanted else minus a quarter of the landmass word) and
each improvement gives the unit `0x505b1f(unit, 0x33, x, y)`. Five tables per civ and landmass and the byte `+0xf` are inputs: `0x5f6a70`, `0x5f6c70`
(words), `0x5f7070`, `0x5f7170`, `0x5f7270`, `0x5f6e70` (bytes). **Not wired.**

## Ferrying helpers (#114)

`tools/ferry_helpers_check.py` runs three small helpers of the original AI's ferrying blocks, `0x435ca5`, `0x50cd73` and `0x5691ed`, with
everything they call, under Unicorn on the harness of `pillage_check.py` (`ferry-helpers-vectors.txt`, `ferry-helpers.json`): 1,500
contexts, 37,792 city pairs, 18,000 weights and 15,360 positive tile heads, replayed by `ferry_helpers::tests::native_ferry_helper_vectors`
(10 of 10 observable breakages of `engine::ferry_helpers` killed, `mutations/ferry-helpers.json`; three equivalent ones are in
`ferry-helpers-survivors.json`). Worlds have several bodies of water (landmass numbers 2..5 and 0xff for ocean), cities of every civ, stacked
units on two tiles and the zeroed unused slots (standing at (0, 0)).

* **`0x435ca5(city, other)`**: whether `other` touches (`0x4358f8`) a body of water that is the landmass number of an ocean neighbour of
  `city` (the relation is symmetric, so the argument order cannot be told apart).
* **`0x50cd73(civ, landmass)`**: from the city count byte `0x5f6e70[civ][landmass]` (the engine has no such table: an input), 3 for each of the
  first five cities, 2 for each of the next five, 1 for each of the next five: 0..30.
* **`0x5691ed(x, y, map)`**: the head of the stack of the first live unit (lowest slot; a dead slot is skipped even at its own (0, 0)) on the tile,
  -1 for none; with the global `0x5de648` set a tile without a unit flag answers -1 first (`0x57054f`).

**Not wired.** The ferrying block they serve (`0x512a00`..`0x512dba`) is the next slice.

## Coast go-to (#560, #561, #114)

`tools/coast_goto_check.py` runs the unpatched `civ2.bak` routine `0x505b6f(unit, arg, x, y)` with everything it calls, `0x505b1f` and
`0x57073a` among them, under Unicorn on the harness of `pillage_check.py` (`coast-goto-vectors.txt`, `coast-goto.json`): 4,000
contexts, about half of which replace the target, replayed by `coast_goto::tests::native_coast_goto_vectors` (16 of 16 observable
breakages of `engine::coast_goto` killed, `mutations/coast-goto.json`; the equivalent survivor is in `coast-goto-survivors.json`). Tiles
get random landmass numbers (land 0, 1 or 3, ocean 2 or 4), cities of every owner (barbarian included) near the target, targets anywhere
on the map, and types with or without `@UNITS_ADVANCED` field G bit `0x10`; the landing table holds -2 for ocean.

What it is: the AI **ship's "go to the coast beside this land target"**. For a target on land the first of the twenty tiles of the table
`0x5d1620`/`0x5d1650` around it (the first twenty of [`go_home::AIRBASE_SEARCH`]) that is on the map, ocean, **landable for the type**
(`0x57073a`: the landing table does not hold -2 for the terrain, or the type's advanced bit `0x10`; so under the engine's ocean-only policy
only types with that bit), on the unit's landmass and with a land neighbour of the target's landmass that is no city and not "-2" replaces the
target; then `0x505b1f` gives the unit orders `0xc`, byte `+0xe` = the argument and the destination words `+0x14`/`+0x16`. The ship
choice of `0x5057b1` (above) and this one are the two halves the AI's ferrying uses. **Found:** the first generator never replaced a
target, because `0x57073a` refuses ocean for a type without the advanced bit. **Not wired.**

## Coast direction (#560, #561, #114)

`tools/explore_dir_check.py` runs the unpatched `civ2.bak` routine `0x5057b1(unit)` and its treaty test `0x45485b` under Unicorn on the
harness of `pillage_check.py` (`explore-dir-vectors.txt`, `explore-dir.json`): 3,000 contexts, replayed by
`explore::tests::native_explore_dir_vectors` (17 of 17 observable breakages of `engine::explore` killed,
`mutations/explore-dir.json`; the four others are in `explore-dir-survivors.json`). Tiles get random terrain, owner nibbles, claim bits
(byte `+2 >> 5`) and fertility; cities of other civs sit beside the unit; treaty words, attitudes (49, 50, 51 among them) and the human mask are
random; the landing table holds -2 for ocean. Every callee runs unchanged.

What it is, which the first reading missed: a **ship's coast-following choice**. Of the nine tiles `0x5d1600`/`0x5d1610` (the eight
neighbours and the unit's own tile) it considers those on the map, **ocean** and (but for the own tile) free of units, scores each by the eight
tiles around it that are on the map, **land**, not "-2" in the landing table, free of units and not claimed (`0x5703be` below 8) by a human civ
whose word with the unit's civ has bit 2 or 4 (one point each; 12 more for a city of another civ the unit's civ is hostile to when the
candidate is the own tile), and answers the direction with the best score (a later one wins a tie) or -1. `0x45485b(who, whom)`:
war (`0x2000`) is hostile, alliance (`8`) never, contact without peace (`word & 5 == 1`) when the attitude `0x4546ae` is **50 or more**
(a first port read it the other way and the vectors caught it). **Survivors:** a candidate or neighbour off the y edge or across the x wrap
is only reached from the map's outermost two rows and columns, where this harness's unit placement crashes (the neighbour tests are killed from
the interior); the landing-table test is equivalent under the engine's ocean-only policy; the bonus 12 cannot be told from 9..13 by the
answer (no candidate scores above 8 without it). **Not wired.**

## Unit AI prologue, part F (#560, #561)

`tools/unit_ai_prologue_f_check.py` enters the unit AI `0x50ee31` at `0x50fc6d` (the probe class of part B; stops `0x50fd77`, `0x51b279`, `0x51b274`) from a
sentinel-filled frame, with the globals `0x607640`, `0x5f5e50`, the turn `0x607648`, the treaty word `[1][3]`, the own city's flags and the unit's word `+6`
set, and lists every local written (`unit-ai-prologue-f-vectors.txt`, `unit-ai-prologue-f.json`): 3,000 contexts (125 rest, 106 mark, 2,769 go on),
replayed by `unit_ai::tests::native_unit_ai_prologue_f_vectors` (15 of 15 breakages of `WorldState::unit_ai_part_f` killed,
`mutations/unit-ai-prologue-f.json`). **Not covered:** the unit's `x < 0x50` test (the harness map is 20 wide).

What it does: in an option game (`0x607640 & 0x80` and `0x5f5e50 & 0x8000`) the unit of civ 1 with no `0x2000` in its treaty word to civ 3, before turn 6 and west of
x = 80, rests (`-0xc4 = 8`, tail `0x51b279`); a land unit in its own city (distance 0) without word bit `0x100`, whose city has flag `0x200` and whose role differs
from the civ's landmass counter, sets `-0x12c = 1` (`0x51b274`); else control passes to the air section at `0x50fd77` (`0x50d562` for air units: a large
unported callee; then `0x50cdf5` for a missile; then the role 6 section). **Not wired.**

## Unit AI prologue, part E (#560, #561, #114)

`tools/unit_ai_prologue_e_check.py` enters the unit AI `0x50ee31` at `0x50fa48` (the probe class of part B; stops `0x50fc6d` and the five shared tails
`0x51b292`, `0x51b28d`, `0x51b288`, `0x51b283`, `0x51b27e`) from a sentinel-filled frame and lists every local written with a write hook
(`unit-ai-prologue-e-vectors.txt`, `unit-ai-prologue-e.json`): 3,000 contexts (1,184 go on to the next block, 513 leave by the go-home tail, 577 rest,
399 and 177 leave the sea unit's go-home), replayed by `unit_ai::tests::native_unit_ai_prologue_e_vectors` (21 of 21 breakages of
`WorldState::unit_ai_part_e` killed, `mutations/unit-ai-prologue-e.json`). The go-home routine `0x4a3a6f` runs **natively** and is replayed by
**`engine::go_home`** (an independent port, `tools/go_home_check.py`), so these vectors also check that port on land and sea units in 3,000 more worlds.
The allowance `0x568da2` and the moves left `0x568f99` are read natively before the run (the engine's inputs).

What it does: a damaged **sea** unit of class 2 with role 2 (or role 4 alone in its stack) goes home (`0x4a3a6f`): no moves left ends the unit
(`0x51b292`), go-to orders end it too (`0x51b28d`, `-0xa0 = 1`). A class 3 unit gets byte `+0xe = 0x44`; a **land** unit of role 0 or 1 on good ground (word
bit `0x100` or terrain defence above 2) rests (`-0xc4 = 8`, `0x51b288`) when its role is 1, its allowance is not above the move unit, there is no zone-of-control
mark or its own city is more than 8 away, and no reputation flag; a land unit on a fortress rests too (`0x51b283`); a role-4 unit that is not alone passes
to the next block; every other class 3 unit goes home and leaves by `0x51b27e` when it has orders `0xc` or no moves, else passes on. **Found:** the
`0x4a3a6f` ported earlier as `engine::go_home` (not a bigger routine to port, as a first census guessed) is exactly what this block calls. **Not wired.**

## Unit AI prologue, part D (#560, #561)

`tools/unit_ai_prologue_d_check.py` enters the unit AI `0x50ee31` at `0x50f88e` (the probe class of part B, stops `0x51b297` and
`0x50fa48`) from a sentinel-filled frame, with the human mask `0x60765b`, the unit's `+0xa`/`+0xb`/`+0xc` and the types' role bytes
set, and lists every local written (`unit-ai-prologue-d-vectors.txt`, `unit-ai-prologue-d.json`): 3,000 contexts, 419 going to heal,
replayed by `unit_ai::tests::native_unit_ai_prologue_d_vectors` (19 of 19 reachable breakages of `WorldState::unit_ai_part_d`
killed, `mutations/unit-ai-prologue-d.json`; one equivalent survivor in `unit-ai-prologue-d-survivors.json`). `0x56b64b` mode 2 and
`0x56b0d3` of `engine::stack_walk` run unchanged.

What it does: a damaged unit (class 1..3) that has not moved and has no reputation flag goes to heal (byte `+0xe` = 100, `-0xc4 = 8`,
exit `0x51b297`) unless: a unit of domain other than land or sea; a sea unit that is not alone in its stack, or (class above 1) whose
damage / 2 exceeds half the own-city distance (the half rounds toward zero: `(x - (x >> 31)) >> 1`); a sea unit whose `+0xb` shares a bit
with the human mask; a unit of class below 3 whose type's role equals the civ's landmass counter `-0xf4` (not for sea). The domain's
own test then decides and is stored in `-0x18c`: a land unit needs no zone-of-control mark (`-0x158 == 0`), the others no foreign unit
beside them. **Found:** negative own-city distances were needed for the rounding breakage to die. **Not wired.**

## Unit AI prologue, part C (#560, #561)

`tools/unit_ai_prologue_c_check.py` enters the unit AI `0x50ee31` at `0x50f716` (the probe of part B with another entry and stops,
`0x51b29c` and `0x50f88e`) from a sentinel-filled frame with the locals the block reads set, and lists every local written with a
write hook (`unit-ai-prologue-c-vectors.txt`, `unit-ai-prologue-c.json`): 3,000 contexts, 664 of them rest (the rest are the fall
through to the next block), replayed by `unit_ai::tests::native_unit_ai_prologue_c_vectors` (15 of 15 reachable breakages of
`WorldState::unit_ai_part_c` killed, `mutations/unit-ai-prologue-c.json`; the equivalent survivor is in
`unit-ai-prologue-c-survivors.json`). `0x56b0d3`, the neighbour test ported in `engine::stack_walk`, runs unchanged.

What it does: a **damaged air unit** (health class 1..3; domain 1; the type's range byte `+0xb` 0; the unit's own `+0xa` and `+0xb`
0; reputation flag 0; no foreign unit beside it; more than 12 from its own city) **rests**: word `+6` gets bit `0x8`, byte `+0xe`
becomes 100, `-0xc4 = 8`, exit `0x51b29c`; it rests when its class is 2, when it already has bit `0x8`, or when its class is 3 with its
own city at least 24 away and the nearest city more than 8. Otherwise bit `0x8` is cleared and the next block follows. The unit's
word `+6`, `+0xa`, `+0xb` and `+0xe` are inputs and outputs (`PartCInputs`/`PartC`): the engine has none of them. **Found:** the
generator reached the rest 37 times in 3,000 contexts until half the contexts were aimed at the gates (the second sample: 664).
**Not wired.**

## Stack walkers and sums (#560, #561, #114)

`tools/stack_walk_check.py` runs the unpatched `civ2.bak` stack routines `0x56909a` (the head of a unit's stack),
`0x568fdf` (the next unit), `0x56b64b(unit, mode)` (twelve sums), `0x56b92f(unit, role)` (a role count) and `0x56b0d3(x, y,
civ, map)` (a foreign unit beside a tile, the global `0x6673f4`) under Unicorn on the harness of `pillage_check.py`
(`stack-walk-vectors.txt`, summary in `stack-walk.json`): 1,500 contexts, 8,508 unit queries (13 sums and 11 role counts
each; 5,852 on units that are not the head), 384 neighbour hits, replayed by `stack_walk::tests::native_stack_walk_vectors`
(19 of 19 reachable breakages of `engine::stack_walk` killed, `mutations/stack-walk.json`; the survivor, the `0x800` limit,
needs a total of exactly 2,048 and is in `mutations/stack-walk-survivors.json`). The units are stacked by the original's own
placement `0x569856`, so the links are the game's; some tiles hold two civs' stacks; the type records have random attack,
defence, range, cost, hold, role and flag bits. Every callee, the integrity check `0x568860` included, runs unchanged.

Decoded (the mode table is in the module documentation): `0x56b64b` sums over a stack from its **head** (mode 11 starts at the
unit and walks without the integrity check) with the type fields by mode; any mode above 11 adds nothing; the loop stops at
a total of `0x800`. `0x56b92f` counts the stack's units whose role byte equals the argument. `0x56b0d3` is the neighbour test
of `0x56b1d3` without its same-kind-of-terrain condition. A negative unit comes back unchanged from the walkers and sums to 0.

**The engine's approximations.** Stacks have no links: a unit's stack is the live units of its owner on its tile, head first
by `Unit::stack_pos` (policy). `pillage`'s `tile_stack(x, y).len() <= 1` for `0x56b64b(unit, 2)` counts every owner's units
on the tile; the original counts the unit's own stack, which differs only on a tile shared by two civs. Not rewired.
**Not wired** into the built-in AI.

## Pillage (#561)

`tools/pillage_check.py` executes the unpatched `civ2.bak` command `0x548c61`
(Shift+P, Orders > Pillage) and the worker `0x4a35da(unit, choice)` under
Unicorn on the synthetic 20x20 wrapping contexts (`pillage-vectors.txt`,
summary in `pillage.json`), replayed by `pillage::tests::native_pillage_vectors`:
2,400 contexts, 1,800 through the command and 600 straight into the worker,
with 25 of 25 mutations of the port killed (the civ 0 mutant by its own test).
Every callee runs unchanged except the ones named below: the tile and city
accessors, the nearest-city search `0x435dd0`, the tile writer `0x570f40`, the
remembered-tile writer `0x571819` (through `0x57027a`), the treaty helper
`0x4545d2` and the movement routine `0x568da2`. The probe replaces the message
boxes (`0x41b190`, recorded at the two call sites of the CANTDO key), the
incident check `0x53aede` (recorded, answers the case's verdict), the treaty
break consequences `0x44af04` and the AI note `0x4796d0` (recorded), the menu
text loader and line reader and the list box `0x409580` (it answers the case's
pick: an entry id, or -1 for a cancel). The contexts vary the unit (Partisans,
a type with attack 0, land units, a ship, an aircraft), the tile's improvement
byte (28 hand-picked states and random bytes), the tile's owner nibble (a city
tile 7% of the time), 0 to 4 cities, the treaty words, the human mask, the
verdict and the pick; 15% of the cases with a city put the first one in city
slot 0.

- **The command.** The unit type's attack strength 0, and then its domain not
  land (`0x5f4709`), end it without a word. The tile bits then give a city
  (`(b & 0xc2) == 2` with a tile owner, `0x57042e`: the CANTDO box, the key at
  `0x5dd080`) or nothing to destroy (no transporter with an owner, `0x5704fa`,
  and `(b & 0x5c) == 0`: the key at `0x5dd088`). The menu is filled from the
  byte, in this order: farmland (`(b & 0xc) == 0xc`, id `0xc`), irrigation (`4`),
  mine (`8`), airbase (`(b & 0x42) == 0x42`, id `0x42`), transporter
  (`(b & 0x82) == 0x82`, id `0x82`), fortress (`(b & 0x42) == 0x40`, id `0x40`),
  railroad (`b & 0x20`, id `0x20`) or else road (`b & 0x10`, id `0x10`). The ids
  are tile masks. With fewer than two entries the choice stays 0 and the worker
  picks; with two or more the list box asks (`0x409580`) and a cancel ends the
  command with nothing changed. The command then asks the incident check
  `0x53aede(civ, owner, 0xe)` when the nearest city (`0x42fffc`) has a slot
  **above 0** and another owner (slot 0 is skipped: the test is `> 0`), ends if it
  refuses, and calls the treaty-break consequences `0x44af04(civ, owner, -1)`
  when the civs are not at war (`word & 0x2000`). Then the worker.
- **The worker.** A civ in the human mask whose nearest city (`>= 0`: slot 0
  counts here) is another civ's asks the incident check again, so a human with a
  nearby foreign city is asked twice; a refusal ends it with nothing spent.
  A choice above 0 clears those bits of the improvement byte (`0x570f40`).
  Without one: Partisans (type 9) with a road clear the railroad, or else the
  road; otherwise `b & 0xc` clears the mine (8), or else irrigation (4);
  `b & 0x40` clears `0x42`; `(b & 0x82) == 0x82` takes the transporter routine
  `0x572e57` (it clears `0x82` here and on the other map, which the engine does
  not have); `b & 0x20` clears the railroad; otherwise the road bit, even when
  there is none. With a city (nearest, slot 0 included) the pillager's civ and
  the city's owner remember the tile as it now is (`0x57027a`: the byte is
  written whole to that civ's remembered buffer, civ 0 has none), the two civs
  get `0x4545d2(civ, owner, 0x2000)` (war, both directions; the same civ does
  too) and, for another owner, the AI note `0x4796d0`. The unit's whole movement
  is spent (`0x56cddc`); orders and every other field are left alone.
- **Engine.** `engine::pillage` (`menu`, `auto_mask`, `pillage_menu`,
  `pillage_incident`, `pillage`) and `Order::Pillage`/`Command::Pillage`. The
  engine asks the incident check once, as it has one answer from the player (the
  original asks twice with the same arguments, so a refusal ends the same way).
  `Pillaged` reports the treaty-break call and the AI note, which are not
  ported. Both clients bind Shift+P and the Orders menu entry; the menu is a
  list dialog ("What should we destroy?", Game.txt `@PILLAGEWHAT`).
- **Harness findings.** The base probe harness clears 8 x 3348 bytes of
  diplomacy words from `0x5f68c8`, which ends 0x18 bytes into city slot 0 (the
  game's tables do not overlap), so the new probe writes slot 0's record again;
  and a unit's placement claims its tile for its civ after the setup wrote the
  tile's owner, so the probe writes the owner nibble last. Before that fix the
  tile owner had no effect on the vectors.

## Improvement overlays (#560/#568)

The original's terrain-improvement pictures are crops of the `Terrain1` sheet
(640 x 480 palette, grid lines every 65 x 33 pixels, cells at offset 1,1, magenta
`255,0,255` the transparent key): rows `y = 364` (Roads) and `y = 397` (RRs) hold
nine 64 x 32 cells at `x = 1 + 65 * piece`, and the right column `x = 456`
holds Irrigation (`y = 100`), Farmland (`133`), Mining (`166`) and Pollution
(`199`), each labelled on the sheet. The clients' Original profile loads the
install's `Original/Terrain1.BMP`, `Terrain2.bmp` and `Cities.bmp`; the root's
`Terrain1.gif`, `Terrain2.gif` and `Cities.gif` are another rendition of the
same grids (every pixel differs, the layout does not), which is where the cells
were first read by eye. Every position below is therefore re-derived from the
atlas built from the BMPs by the installed tests named with it.

Piece order was measured, not assumed: the centroid of each piece's drawn
pixels lies at the hub (piece 0, within 3 px of the cell centre) or toward
piece 1 NE, 2 E, 3 SE, 4 S, 5 SW, 6 W, 7 NW and 8 N (about +/-6 to 16 px on the
signed axes and under 3 px off axis, for both rows). The Rust test
`installed_road_pieces_point_where_the_sheet_order_says` re-derives this from
the shared atlas, and `client-atlas-v3.json` pins every crop's size, opaque
pixel count and RGBA hash (74 new crops; the 153 of `client-atlas-v2.json`
are byte-identical in it; the tests now read its successor `client-atlas-v4.json`,
§City window icons). No pixels are committed.

Rivers are the sixteen cells of `Terrain2` rows 2 and 3 (`x = 1 + 65 * (i % 8)`,
`y = 1 + 33 * (2 + i / 8)`). Rows 0 and 1 of that sheet are the "tile
connections" legend: sixteen diamonds with green lines toward the corners a
river cell connects to, and cell `i` marks exactly the corners of bit pattern
`i` (bit 0 NE, 1 SE, 2 SW, 3 NW); `installed_river_cells_are_indexed_by_the_sheets_connection_diagrams`
re-derives that for all sixteen. Cell 0 is the lake. Which neighbours count
(a river or ocean on that diagonal) is presentation policy, like the roads'.

Coastlines are the lower block of `Terrain2`: an ocean tile is four 32 x 16
diamonds (up at (16,0), down at (16,16), left at (0,8), right at (32,8) of the
tile; they tile the 64 x 32 diamond exactly), each one of eight pictures.
Variant `v` sits at columns `2v` and `2v+1` (pitch 33), the up, down and left
pictures in rows 3, 4 and 5 (`y = 378 + 17 * row`) and right in row 5's second
column; the three legend rows above them carry a dark `l` (land) or green `w`
(water) glyph per neighbour. The glyph positions give the bit order: up reads
NW, N, NE as bits 0, 1, 2, down SE, S, SW, left SW, W, NW, right NE, E, SE, and
`installed_coast_pictures_match_the_sheets_legend_markers` re-derives all 32
cells from the legend glyphs. Treating an unseen neighbour as water, and a
seen non-ocean neighbour as land, is presentation policy; the river-mouth
cells (four, labelled "River Mouths", `Terrain2` row `y = 331`, `x = 1 + 65 * i`)
point toward NE, SE, SW and NW (measured centroids, the same bit order as the
coast; `installed_river_mouths_open_toward_their_corners`) and are drawn on an
ocean tile for each diagonal neighbour that is a river on land; that placement
is presentation policy.

Not established: the original's rule for which neighbours a road connects to.
The clients draw a piece per neighbouring road, railroad or city (a railroad
draws its rail piece toward railroads and cities, the road piece toward other
roads) and the hub for an isolated tile; that is presentation policy
(`totui::client` `road_pieces`, install-free test
`roads_connect_to_neighbouring_roads_and_cities_with_the_original_pieces`).
Draw order is also policy: the land improvement, then roads and railroads,
then the fortress or airbase, then pollution on top.

The fortress and airbase pictures are on `Cities`, not `Terrain1`: its last row
is labelled FORTIFY (a marker for a fortified unit, not used), FORTRESS,
AIRBASE and AIRBASE (the cell with an aircraft on it), 64 x 48 cells at
`x = 143 + 65 * k` (k = 0..3), `y = 423` like the city pictures, the tile's
diamond being their lower 32 rows. They are drawn on tiles whose improvement
byte has `& 0xC2` of `0x40` (fortress) or `0x42` (airbase), the original's own
test (a city is `0x02` with neither `0xC0` bit, `0x57042e`); the occupied
airbase is drawn when an aircraft is in view on the tile. The earlier
provisional marks tested `& 0x02 == 0` and so never drew an airbase.
`installed_fortress_and_airbase_pictures_stand_on_the_tile` pins their size and
that they stand on the diamond.

## Treaties in a step (#564)

`tools/treaty_move_check.py` executes the unpatched `civ2.bak` move routine
`0x54c69b(unit, direction, 3)` on the synthetic 20x20 wrapping contexts of
`air_units_check.py` (`treaty-move-vectors.txt`, summary in `treaty-move.json`):
1,500 steps of a unit of civ 1 (human or, in some contexts, not) onto a tile
holding a city of civ 2 or 3 (empty or defended), a stack in the open, nothing,
or a city of its own civ, with treaty words in both directions, replayed by
`engine::treatymove::tests::native_treaty_move_vectors` (8 of 8 mutations of
the port killed). The incident check `0x53aede` is replaced by a stub that
records `INCIDENT:a:b:mask=verdict` and answers the verdict; the battle
`0x541425` runs natively and the probe records `AGGRESSION:a:b` at its call of
MAKEAGGRESSION `0x53ac50` (`0x5424cc`) and stops there, the dice being other
probes' (`unit_loss_check.py`, `air_units_check.py`). Other replaced callees:
the key-state import (no key down), the per-civ map windows' redraws
(`0x466686`, `0x467850`), a sound (`0x45a815`) and the harness's. The move's
flags are 3 only (the human's); other values run battle animations.

Found: the incident check has five callers, `0x4a368c` (Pillage's worker),
`0x4a9207` (Paradrop), `0x541e86` (the battle), `0x549094` (the Pillage
command) and `0x54e8e6` (the move). The move asks it (mask `0xE`) only for a
human's step onto an undefended foreign city when the mover's word of the
owner has a bit of the mask and the type may take cities; a ship or aircraft
is refused `OCCUPY` first; a non-human unit under a treaty stops there with its
orders cleared (not ported: the engine's AI holds no treaties). The battle asks
it with mask `0xD` (peace, alliance and the contact bit, not the cease-fire)
for every fight a human civ starts, refuses an alliance whatever the answer
(`0x541eb6`), sets the word's `0x200` (`0x4545d2`) and, for every fight (human
or not), calls MAKEAGGRESSION. The engine applies the check and
MAKEAGGRESSION to a human's attacks only. A land unit's step onto a
city of an ally (the mover's word of the city's owner has bit 8; guarded or
not) is not an attack but a rest (`ALLIEDREPAIR`, `0x54d1ca..0x54d2bd`): the
unit heals its type's hit points (the `0x568d14` byte over ten; doubled by
Barracks, `0x43002e(city, 2)`), at most its damage (`0x566a30`), spends all its
movement (`0x56cddc`), loses its "tried to move" flag `0x40` and its orders,
and a human is told. 140 of the 1,500 contexts reach it (damaged and healthy
units, with and without Barracks, orders and the flag set or not),
replayed by the same test through `WorldState::allied_rest` and, for the order,
the `Order::Move` arm (`OrderResult::Rested`). No aircraft or ship rested in any
context: helicopters and ships beside an allied city took the incident check
(mask `0xE` or `0xD`) or `OCCUPY` instead, so the rest's building bonuses for
them (none for aircraft, Port Facility `0x22` for ships) were never reached;
the engine rests land units only and the same vectors check the others get
the incident or refusal. The move's `[0x65b63c]` is its flags argument and `[0x65b640]` is 1
when the mover's civ is the active civ (the human asked only then).

## AI pillage block (#561)

`tools/ai_pillage_check.py` executes the first of the original AI's two calls of
the pillage worker, the block `0x50b3ca..0x50b4d5` of the unit AI's
neighbour-scoring routine `0x509a51`, from a manual frame on the harness of
`pillage_check.py` (`ai-pillage-vectors.txt`, summary in `ai-pillage.json`), 1,500
contexts replayed by `pillage::tests::native_ai_pillage_vectors` (8 of 8
mutations of `WorldState::ai_pillage_block` killed). The block is entered with
the unit, its tile, the nearest city of any civ (`0x42fffc(x, y, -1, -1, -1)`),
its type and the best neighbour's score in the locals it reads, so what precedes
it in `0x509a51` (how the score and direction came about) is not covered.

What it does: a **lone** unit (`0x56b64b(unit, 2)` counts the tile's stack) on a
city tile (`0x57042e`: bits `& 0xC2 == 2` with an owner) and a best score below 99
stays (exit `0x50b6ad`). Every other unit takes the open-ground checks, a city
tile with companions included: a score of 99 or more leaves the block (exit
`0x50b4d5`), as does more than one move left (`0x568f99(unit)`, the allowance
less the spent byte, above the move unit `[0x5f5eb8]` = 3 thirds). Otherwise,
when the nearest city of any civ belongs to a **human** civ (`[0x60765b]`) and the
tile byte 1 has irrigation, a mine or a fortress (`& 0x4C`), or the unit is type 9
(Partisans) and it has a road (`& 0x10`), the unit pillages: the worker
`0x4a35da(unit, 0)` with its own pick (`pillage_work`, whose native end state the
replay compares) and the unit's movement is spent `0x56cddc` (exit `0x50b6a8`). The
worker does nothing on a city tile, so a companion-held city tile only loses
the movement.

The second call, in the unit AI `0x50ee31` (`0x515cf5`), is the next section.
`BuiltInAi` follows the block as far as
its observation shows (`Observation::human_mask`, the visible improvements and
cities): "no strong attack" is approximated by "no enemy unit adjacent" and "the
nearest city" by the nearest known one; engine policy, which never fires in an
all-AI game (no human civ).

## AI pillage block, the second (#561)

`tools/ai_pillage2_check.py` executes the second of the original AI's two calls
of the pillage worker, the block `0x515af3..0x515cfa` of the unit AI `0x50ee31`,
from a manual frame on the harness of `pillage_check.py` (`ai-pillage2-vectors.txt`,
summary in `ai-pillage2.json`): 3,000 contexts (261 take the worker's exit),
replayed by `pillage::tests::native_ai_pillage_block_2_vectors` (25 of 25
breakages of `WorldState::ai_pillage_block_2` killed, list
`mutations/ai-pillage-2.json`). The block reads nine locals of the unit AI's
frame, which the probe sets from the case: the unit's slot (`ebp-0x168`), the AI's
civ (`-0x180`), a city slot (`-0x84`, the one the unit AI found nearest), a tile
(`-0xd0`, `-0xe4`, the unit's own in the unit AI; the probe also uses another
tile in a fifth of the cases), a landmass index (`-0xfc`), the unit's **type id**
(`-0x104`, `0x607c60`; the prologue of the unit AI reads it so: the first note called it a role code), a busy flag (`-0x128`) and a distance (`-0x178`). How the unit AI came by
them (thousands of instructions earlier) is **not** covered, and the engine's
`BuiltInAi` has no such locals: the port is a kernel on `AiPillageFrame`, not wired
into any AI. Original callees run unchanged, the worker with everything it calls;
the replacements are those of `pillage_check.py`. The vectors hold synthetic maps
and numbers only. Units are undamaged (the allowance with damage is its own,
verified slice), the world has one-move ships (46) and flyers (47) beside the
harness's land types so that the block's domain test is reachable, and some city
owners are civ numbers 8 to 15.

What it does, in order; any failed test leaves for `0x515d07` (the rest of the unit AI):

1. The unit's movement allowance (`0x568da2`, not the movement left) must not exceed
   the move unit `[0x5f5eb8]` = 3 (a land unit of one move).
2. The city slot must not be negative. Its owner byte (`+0x0a`; `0x5fd15a`) must be a
   **human** civ: the original shifts 1 by the byte and tests the byte-sized mask
   `[0x60765b]`, so a civ number of 8 or more is never human (a port that wraps the
   shift at 8 passes it: mutation "owner 8 or more aliased"). A freed slot reads as
   owner 0 here (engine policy; the original reads whatever the record holds).
3. The AI civ's treaty word towards that owner (`0x5f68c8`, row of 3,348 bytes per civ)
   must have the war bit `0x2000`.
4. The unit's type must have domain 0 (`0x5f4709`) and an attack (`0x5f470c`) above 0.
5. The decision: the tile's owner (`0x5704fa`: its owner nibble when the tile flags are
   `& 0x82 == 0x82`, else -1; `0x570169` answers -1 for the nibble 15, **an unowned tile
   is not another's**: the first port said it was and the replay caught it) different from
   the AI civ pillages; irrigation, a mine or a fortress (flags `& 0x4c`) with the distance
   under 4 pillages; otherwise any of `& 0x5c` (the road bit counts here) pillages when the
   civ has no city on the landmass (`0x5f6e70[civ][landmass]` = 0) and the distance is under
   8, or whatever the distance when the unit's type is 9 (Partisans).
6. A set busy flag (`ebp-0x128`) stops it: the exit is `0x515d07`. Otherwise the worker
   `0x4a35da(unit, 0)` runs (the auto choice, `pillage_work`, whose end state the replay
   compares, including an incident box answered "refuse", which leaves everything as it was) and
   the unit AI ends for this unit (`0x51b1bb`).

Not covered: everything that precedes the block in the unit AI; the notes to the AI
(`0x4796d0`) the worker makes are reported as in the first block; the first block's score and
direction.

## Caravan arrival (#566)

`tools/caravan_check.py` executes the Caravan Options routine `0x54bf25(unit, city)`
from the unpatched `civ2.bak` (`caravan-vectors.txt`, summary in `caravan.json`), 1,500
contexts replayed by `caravan::tests::native_caravan_arrival_vectors` (12 of 12
mutations of `WorldState::caravan_arrival` and `caravan_help_wonder` killed). The move
routine `0x54c69b` calls it at `0x54cf62` for a unit of role 7 whose step ends on a
city (destination city slot `[ebp-0xdc]` >= 0), before the step, and a non-zero
answer ends the move. The routine builds a flag (initially set) and clears it for a
computer civ's caravan whose home is the city (`0x54bfb9`), for a computer civ's
caravan in an own city whose flag byte `+0x07` has bit 2 (`0x54c009`), and, in an
own city, for orders `0x0c` (Go To) with a destination that is not this city
(`0x54c04a`). A human whose turn is on screen (`[0x67a6e0]` is the unit's civ), with
the flag set, in an own city meets the menu (dialog key `CARAVANMENU`, Labels.txt
"Keep moving." / "Establish trade route." / "Help build WONDER."): item 0 always,
item 1 unless the city is the unit's home, item 2 when the city's production item
(`+0x3b`, signed) is `<= -0x28`; with nothing but item 0 the box is not shown. Without
a menu the flag is the answer: set takes the route routine `0x4338a8(unit, city)` and
returns 1, clear returns 0. A choice of 1 calls the route routine and returns 1; 2 is
Help Wonder (`0x54c3f6`): the city's shield box word `+0x1e` gains the type's cost
(`+0x10`) times `[0x5f5ebc]` (@COSMIC row 4, the figure Disband uses), the message
box `0x5dd24c` gets the added shields and what the wonder still needs (its
improvement cost byte (table `0x5f6680`, stride 8, `+4`) times the same factor minus the
new box, never below 0), the home city (when the unit has one) gets the refresh bit
`0x20000`, and the unit is deleted (`0x56c652`), returning 1; a cancel or choice 0 returns
0. A non-zero battle word `0x6031b8` returns 0 at once (not modelled). Not ported: the
home city's refresh bit (the engine recomputes support). Because the move routine asks
on every step, a Go To meets the menu too: `engine::goto` passes through an own city
that is not the destination (the `0x54c04a` branch, in these vectors) and stops before
the destination city with the orders cleared (`WorldState::goto_caravan_gate`, after the
Go To command both clients open the menu; a gate met at a later turn start only wakes the
unit, engine policy). The automatic route (`Arrival::Route`) is wired to the step: the move
routine reaches the call only for a land unit (`[ebp-0xe4]` = domain 0 at `0x54ccc6`),
after the zone-of-control refusal of a step onto an empty tile (`0x54ccd3`..`0x54cdf4`:
`0x56b307` at both ends, a land origin `[ebp-0x50]`, type flag `0x02` clear) and before
the diplomat call `0x54d0ef`, the allied rest `0x54d1ca` and the attack and capture
branches; for a foreign city whose owner is a human it first animates the step
(`0x54ce29`..`0x54cf54`). `WorldState::caravan_route_on_step` asks it in `Order::Move`
(every civ) and in the Go To walk (`engine::goto`), with the engine's zone test for the
refusal; the clients send that step with no confirmation (`Human::preview_caravan_route`). Both clients show the menu ("Caravan Options": Keep
moving, Establish trade route, Help build wonder) when a caravan steps onto an own city
(`Modal::Caravan`, `Command::HelpWonder`, `Command::EstablishRoute`; the route is
the next section).

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/caravan_check.py --report docs/evidence/caravan.json \
  --vectors docs/evidence/caravan-vectors.txt
```

## Establish trade route (#566)

`tools/trade_route_check.py` executes the route routine `0x4338a8(unit, city)` that the
Caravan Options menu's item 1 (and the no-menu flag) ends in, from the unpatched
`civ2.bak` (`trade-route-delivery-vectors.txt`, summary in `trade-route-delivery.json`),
1,500 contexts replayed by `trade_route::tests::native_trade_route_vectors` (17 of 17
mutations of the formula and the slot logic killed). The two callees `0x433585` (add a
route) and `0x433518` (write a slot) run unchanged, as do the distance `0x566dad`, the
landmass reader `0x5701d1`, the clamp `0x566a30`, the CRT `rand()` `0x5b11d0` and the
tech test `0x49c820`; the connection factor `0x471a13` and the research cost `0x4a1ae0`
answer the case's number (each has its own probe), `0x43002e` answers the case's
Airports and Superhighways and the refreshes, the attitude changer and the unit deletion
are recorded.

*The bonus.* With `h` the home city (the unit's home `+0x12`, else the nearest city of its
civ `0x42fffc`) and `d` the destination: `v` = the distance `0x566dad(d, h)`; with game
word `0x607640 & 4` `v = v * 4 / 5`, with `& 8` `v = (5v + (5v >> 31 & 3)) >> 2`; `v += 10`;
`v = (h.trade + d.trade) * v / 24` (trade is the record word `+0x20`, the cached trade
after the first corruption pass); doubled when the two tiles' landmass bytes differ,
halved (`sar`) when `d` belongs to the unit's civ; type `0x31` (Freight) adds half again.
With `conn` the connection factor, plus 1 (same landmass) or 2 for an Airport in both
cities and 1 for each Superhighways, `v += (conn * v) >> 1`. The commodity `c` the
caravan carries (record byte `+0x0f`, signed): `bonus` from the jump table `0x433c76`
on `c - 3` (3 half, 4 none, 5 half, 6 none, 7 none, 8 half, 9 full, 10 half, 11 full,
12 full, 13 full, 14 three halves, 15 double, anything else none); for each of the
destination's three demands (`+0x40..`) equal to `c`, `v = 2v + bonus`. Before turn 200
a civ with neither advance `0x26` nor `0x39` doubles it; advances `0x43` and `0x1e` each
take a third off. The cap: `clamp(v, 0, clamp(2 * cost / 3, 200 + rand() % 10, 30000))`
with `cost` = `0x4a1ae0(civ)`. A caravan with `c >= 0` pays `v` into the treasury and
the research word (`+8` of the civ block), a food caravan (`c < 0`) adds
`(size + 1) * rows / 2` to the destination's food box (`rows` = `0x6537e0`, the civ's food
rows). Both civs' attitudes towards each other fall by 10 (`0x447160`, clamped 0..100).

*The slots* (`0x433585(a, b, c)`). Record bytes: count `+0x3c`, supply `+0x3d..`, demand
`+0x40..`, slot commodities `+0x43..`, slot partners (i16) `+0x46..`. An existing slot with
the same partner and commodity keeps the route. With fewer than three, the next slot is
filled. Otherwise each slot (a negative slot commodity with a negative new commodity ends
the search) is valued by its partner's trade, raised by `(conn * value) >> 1` (`conn` =
`0x471a13` of the two, at least 1 with an Airport in both) and halved for a same-owner
partner; the lowest is replaced when `b`'s own trade is not below it. The commodity byte is
clamped to -1..15. After the delivery, the destination gets the return route to `h` for the
best of its three supplies: per supply, `rand() & 7` (plus 10 when the byte is not
negative; a negative byte is negated), skipped when it equals the cargo, plus 10 for each of
the home city's demands that match; ties go to the later supply. Always three `rand()`
draws (a food caravan draws none).

Writing a slot sets the city flag `0x20000` and runs the supply/demand refresh
`0x430232` on `a`, then on `b` (both the fill and the replace paths; a kept or refused
route runs none), so the return route picks from the destination's refreshed supplies
(§Supply and demand). The replay checks the recorded refresh calls in order and the
flag. Not ported: the messages and sounds. The unit AI's own caravans (no engine AI builds them) and Enter marketplace
(a Caravan entering a foreign city without the menu) are not wired: the engine answers
`Arrival::Route` for them but no order applies it.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/trade_route_check.py --report docs/evidence/trade-route-delivery.json \
  --vectors docs/evidence/trade-route-delivery-vectors.txt
```

## Supply and demand (#566, task #22)

`tools/supply_demand_check.py` executes the refresh `0x430232(city)` from the unpatched
`civ2.bak` (`supply-demand-vectors.txt`, summary in `supply-demand.json`): 1,500 synthetic
contexts, 1,046 past the gate, replayed by
`supply_demand::tests::native_supply_demand_vectors` (both 16-entry score arrays before
the cancel, the final six bytes and the flag; 11 of 12 mutations killed, the survivor is
equivalent because the advance count is an unsigned byte). A transcription in Python also
matched 20,000 further contexts on another seed (not kept). Callees run unchanged: the
tile readers `0x56fff0`, `0x5700ff`, `0x5701d1`, `0x570f15`, the special-resource test
`0x5707a6`, the bounds test `0x4030f0`, the x wrap `0x566ae2`, the clamp `0x566a30`, the
shift `0x566e7c`, the sort `0x411d62`, the advance test `0x49c820` and the improvement test
`0x43002e`. The wonder test `0x444a61(civ, 10)` answers the case's flag. The vectors keep
only the 21 radius squares and the city's own landmass size.

*Callers.* create_city `0x432810` (at `0x43335a`, after setting `0x20000`, so a founded
city starts with its lists and without the flag), the city-totals pass `0x4c45ff` (at
`0x4c46b7`, every city every turn, gated) and the route adder `0x433585` (`0x433670`/
`0x43367c` and `0x43388a`/`0x433896`, after its slot writer `0x433518` set `0x20000`).

*Gate.* City flag byte `+0x08 & 2` (dword bit `0x20000`), the debug byte `0x607657`, or
`(turn + city slot) & 15 == 0`. When it runs it clears `0x20000`.

*Counts.* Over the 21 radius squares (`0x5d1620`/`0x5d1650`, x wrapped unless the world is
flat, off-map squares skipped): the terrain count (`0x5700ff`, 0..10), plus 3 for a special
resource; rivers (byte +0 bit `0x80`); roads (byte +1 bit `0x10`). Glacier (7) is then added
to tundra (6). The road counter is the stack slot `ebp-0x130`, which the routine never
initialises: the original adds whatever its caller left there; the probe writes a known
value, the engine starts at 0 (engine policy).

*Other inputs.* `q = (size + 2) / 5`; `dy = y - H/2`, `dx = x - W/2` (W the doubled width),
their absolute values and positive parts; the civ's advance count (civ byte `+0x10`, save
`@24`), its leader id (civ word `+6`, save `@14`: leaders 9, 10, 11 and 17 change scores;
the earlier lead called this the government word), the city tile's landmass byte and the
landmass table `0x61bca8` word `+0` (its size), the byte `0x6076e0` (advance 14 known by
anyone), advances `0x05 0x0a 0x10 0x16 0x17 0x25 0x27 0x30 0x3a 0x41 0x46`, improvements
`0x05 0x09 0x0a 0x0b 0x0d 0x0f 0x11 0x12 0x13 0x14 0x15 0x19 0x1d`, and the city slot's bit
1. The formulas are in `engine::supply_demand::scores`, in the routine's order (`/` is C
division, `>>` is `sar`).

*The landmass size.* Where an installed autosave's word `+0` is filled in, it is the
landmass's land-tile count (ocean squares with the same byte are not counted): 6 autosaves,
all their cities. Some landmasses carry 0, including FallRome's 5,688-tile main landmass
with 128 cities (`Va_Auto.SAV`, `ORACLE1.SAV`) and four of Hannibal's; the game keeps
reading those zeros. The engine therefore keeps the saved words
(`MapState::landmass_sizes`) and counts land tiles only on a map without a table (a
generated world, engine policy). `supply_demand::tests::landmass_sizes_match_installed_saves`
checks both.

*Choice.* For each commodity the larger of the two scores survives: when the demand score
is above the supply score a positive supply score becomes 0, otherwise a positive demand
score becomes 0. Both arrays are bubble sorted ascending together with their indices
(`0x411d62`: restart after each strict swap, so stable), and the three highest
non-negative entries become supply `+0x3d..` and demand `+0x40..`. Then a position hash:
with at least 32 advances `s = (5y + 3x) % 9 + 5` and `d = (7y + 13x) % 9 + 5`, otherwise
`% 14`; `d` equal to `s` becomes -2; each of the three picks equal to `s` (or `d`) makes it
-2, and a pick of 14 or more sets a flag. A clashing `s` with no demand of 14+ becomes 15
when the civ has `0x3a`; a non-negative `s` replaces the second demand. A clashing `d` with
no supply of 14+ becomes 14 if the civ has `0x25`, otherwise -1; a non-negative `d`
replaces the second supply. No context ran the pick below the array (it would read past
it natively; the engine stops).

*Carried.* For each of the city's routes with a commodity `c >= 0`, supplies equal to `c`
are negated, and the partner's slot pointing back (the last one) gives a commodity whose
equal demands are negated; so are supplies equal to the commodity of a live unit homed in
the city with role 7 (byte `+0x0f`). Negating 0 leaves 0.

Other readers of the bytes: the city window's Info pane `0x4e5d1e` (drawn as `Supplies: A, B, C` / `Demands: D, E, F` once `0x49c820(owner,
0x54)`, Trade, holds; `0x48f1da`/`0x48f1fb` bracket a negative entry; labels 86 and 87 at `0x4e5f5f`/`0x4e6108`), now shown by both
clients. `0x4c5fc4` picks the commodity of a newly built caravan (unit record `+0x0f`), and `0x4c6208` is the production completion that
calls it (the earlier text called these two the city window). Not yet ported: `0x4e68b4`, the helpers `0x430176`/`0x4301d4`, `0x421f5e`
and `0x40d29f`.

The same routine then lists the city's trade routes (`0x4e628c..0x4e6520`, read, not executed): for each of the `+0x3c`
slots the first three characters of the partner's name, a space, then for a commodity `>= 0` its `@CARAVAN` name, `: +`,
the route's arrows from `0x653810` and the trade icon `0x5ee178`; for a negative one label 192 (`Food Supplies`), `: -1`
and the food icon `0x5ee0f0`. When the owner does not know Trade, `0x4e5f34` jumps to this list: only the goods are gated.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn:tools \
python3 tools/supply_demand_check.py --report docs/evidence/supply-demand.json \
  --vectors docs/evidence/supply-demand-vectors.txt
```

## Diplomat missions (#566)

`tools/diplomat_check.py` executes the mission routine `0x4a53ab(unit, city)` from the
unpatched `civ2.bak` (`diplomat-vectors.txt`, summary in `diplomat.json`): 1,500 contexts
(1,067 with the human's menu, 433 computer choices; 170 embassies, 224 investigations, 8
embassies turned investigations), replayed by `diplomat::tests::native_diplomat_vectors`
(14 of 15 mutations of the menu, the choice and the two missions killed; the survivor,
treaty bit `0x04` widened to `0x0c`, is equivalent because bit `0x08` forces Steal
Technology afterwards). The move routine `0x54c69b` calls it at `0x54d0ef` for a land
unit (`[ebp-0xe4]` = 0) of role 6 whose step ends on a city whose owner `[ebp-0x40]` is
not the mover (`0x54cf7c`), after the Caravan check and before the allied rest and the
attack and capture branches; the move ends after the call (`0x55107d`). Run unchanged:
the treaty setter `0x4545d2`, the improvement test `0x43002e` and `0x4a46c6` (a
Diplomat's branch); replaced: the dialog object, the wonder and advance tests, CRT
`rand()` (answered from the case), the embassy report `0x426f3e`, the city window
`0x4eabed`, the message box `0x40cf90` (key recorded) and the deletions
`0x56a8c2`/`0x56c652` (recorded).

* **Start** (`0x4a543c`): `0x4545d2(civ, owner, 1)`, contact both ways. A Spy is the
  type `0x2f` exactly (`0x4a5453`).
* **Menu** (`0x4a54b2`, a battle word `0x6031b8` of 0, the civ human and on screen
  `[0x67a6e0]`): Game.txt `@SPYOPTIONS`. 0 Establish Embassy unless treaty bit `0x80`
  (word `0x5f68c8 + civ*0xd14 + owner*4`) or wonder 24, the United Nations, for the civ
  on screen (`0x444a61`); 1 Investigate City; 2 Steal Technology unless the city's flag
  `0x08`, always for a Spy; 3 Industrial Sabotage; 4 Poison Water Supply for a Spy at a
  city above size 1; 5 Plant Nuclear Device for a Spy of a civ with advances `0x49`
  (Rocketry) and `0x3a` (Nuclear Fission) once wonder 23, the Manhattan Project, stands
  (`0x444a28`); 6 Incite a Revolt, greyed (`0x558d3b`) at a city with improvement 1 (the
  Palace) or at a barbarian city (owner 0) in a game of family `[0x607782]` != 0 holding
  a live unit whose type word `+0x18` is -1 (`@UNITS_ADVANCED` field C, minimum bribe:
  cannot be bribed); item 7 only in network games. A cancelled box returns.
* **Computer choice** (`0x4a59d8`): 2; 4 when treaty bit `0x10`, then `rand() % 3 == 0`
  (drawn only under that bit), for a Spy; 2 under bit `0x04`; 6 when difficulty
  `[0x607658]` >= 4, or 3 with the target civ's word `+0x1c` (`0x5f68c4`, save `@36`)
  above 5, the choice is 2, bits `0x2010` meet and the target's government (`+0x15`) is
  not 6; 2 under bit `0x08`; for a Diplomat at a city with flag `0x08` and choice 2, 3,
  or 0 under bits `0x0e`. The choice goes through the jump table `0x4a7e5e`.
* **Establish Embassy** (`0x4a5bc7`): with bit `0x80` already set the choice becomes 1;
  else the bit is set in the civ's word only; a human civ (mask `0x60765b`, not the turn
  on screen) sees the report `0x426f3e`, its Spy's spent byte `+0x0a` gains 1 and its
  Diplomat is deleted (`0x56a8c2`); a computer's unit is deleted (`0x56c652`). A human
  owner gets ENEMYEMBASSY.
* **Investigate City** (`0x4a5d7c`): a human civ sees the city window; its Spy gains 1
  spent unless the city's flag `0x400000` is set, its Diplomat goes to `0x4a46c6(unit,
  0, -1)`, which adds the one-move byte `[0x5f5eb8]` and deletes it; the city's flag
  `0x400000` is set. A computer's unit is deleted, the flag left. A human owner gets
  ENEMYINVESTIGATE.

`WorldState::diplomat_target`, `diplomat_menu`, `diplomat_mission` and the computer path
in `Order::Move` use them; the engine keeps movement in thirds, so one spent unit is one
third (the probe's one-move byte is 3). Not ported here: missions 5..6 (handlers
`0x4a67b2`, `0x4a7053`, `0x4a7247`, `0x4a7596`) and the tile routine `0x4a88c9`;
Steal Technology (mission 2) and the Spy escape `0x4a46c6` are §Steal Technology.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
python3 tools/diplomat_check.py --report docs/evidence/diplomat.json \
  --vectors docs/evidence/diplomat-vectors.txt
```

## Steal Technology (#566)

`tools/steal_tech_check.py` runs the whole mission routine `0x4a53ab(unit, city)` of the
unpatched `civ2.bak` from its first instruction under Unicorn, for a human's menu pick of
mission 2 or the computer's choice, in 2,000 synthetic contexts over 24 random worlds
(the 100 advances' existence and leader groups, four leaders' flag strings). Unchanged
native: `0x49c820`, `0x4a2111`, `0x55376f`, `0x4a4c7f`, `0x4a4bda`, `0x4a46c6`, the nearest
city `0x42fffc`/`0x435dd0`/`0x566dad`, the tile's units `0x5691ed`/`0x568fdf`/`0x56909a`,
the contact mark `0x4545d2` and the first two missions. Recorded or answered from the case:
the questions `0x41b190` (INCIDENT), `0x411c20` (STEALHARD) and `0x41f290` (STEALSPECIFIC),
the grant `0x49dedf`, the incident `0x4a411a`, the unit placement `0x569afe`, the
exhaustion `0x56cddc`, the deletions `0x56a8c2`/`0x56c652`, CRT `rand()` `0x5b11d0`, and
the UI. Outcome counts: 2,000 cases, 1,285 human, 642 thefts, 40 with nothing to steal
(23 computer redirects), 113 foiled, 235 Spy escapes, 514 lost thieves ending in the
incident routine.

* **The question** `0x4a4c7f(thief, victim)`: a human civ with a treaty bit `0x0e` is asked
  INCIDENT; anything but yes ends the mission before any draw.
* **The search**: `start = rand() % 100`; rows `(start + i) % 100` for `i` in 0..100. A
  row counts when it exists (not both prerequisite bytes -2), the victim knows it and
  the thief does not (`0x49c820`: barbarians and advances 89 and 100+ are never known)
  and `0x4a2111(thief, i)` is not 2, asked with the **loop counter** `i` (the leader's flag
  of the group of `@CIVILIZE2` row `i`). The last such row is the candidate; while the
  space race is on (`0x55376f`: game word bit `0x80` clear, and wonder 25 built or a human
  civ knowing advance 76) the search stops at the first candidate that is a computer
  thief's on difficulty < 2, one of the prerequisites of `@IMPROVE` rows 36..38
  (`0x5f67a6/ae/b6`) or advance `0x20`. A rejected last candidate **still stands**.
* **Nothing found**: a computer thief goes back to the dispatch (Establish Embassy under
  treaty bits `0x0e`, else Industrial Sabotage); a human spends one move (`[0x5f5eb8]`) and
  is told NOSTEAL.
* **City flag `0x08`**: a human is asked STEALHARD; then the escape pre-check
  `0x4a4bda` = `0x4a46c6(unit, -1, victim)`; a lost unit ends it (NAILED), else the mode
  is 1. At a city not stolen from a human Spy is asked STEALSPECIFIC (negative cancels; 1
  runs the same pre-check and opens the list `0x53b26b`; 0 steals at random).
* **Defenders**: the whole stack on the city tile (a unit found by `0x5691ed`, then
  `0x56909a` walks to the head along the links), each unit of role 6 rolls `rand() % 100`
  below 20, a Spy 40, a veteran Spy 60 (the veteran bonus is the Spy's only). A hit:
  the thief is exhausted (`0x56cddc`), **not deleted**, CURSES, no flag.
* **The theft**: `0x49dedf(thief, advance, victim, 0, 0)`, city flag `0x08`, then
  `0x4a46c6(unit, mode, victim)`: a mode of 0 or more spends one move; a non-Spy is
  deleted; a Spy has n = 3 (mode -1) or 2, doubled when veteran, halved when mode > 0;
  below 2 it becomes 2 on an even `rand()`; it survives when `rand() % n != 0` (n > 1)
  and an own city exists (nearest, ties to the later slot), is placed there with no
  movement left and, for mode >= 0, becomes a veteran. A lost unit with mode >= 0 and a
  real victim calls the incident `0x4a411a` (not ported).

`engine::steal` (`pick_advance`, `accepts_in_race`, `defender_chance`, `escape_survives`,
`WorldState::steal_technology`) replays 1,283 contexts; the other cases choose another
mission or stop at a handler not ported (missions 5..6 and the list `0x53b26b`, 48
replayed up to the stop). Mutations: the list
[`mutations/steal-tech.json`](mutations/steal-tech.json) (44 breakages, all killed by
`native_steal_technology_vectors`: the start modulus, the group test by row and its flag, the
last-candidate quirk, the accepted break, the space-race rule (difficulty, Fusion Power, the
spaceship parts, Apollo, the human's Space Flight), the question skipped or asked of computers,
the redirect, the human's moves, STEALHARD, the pre-check modes, the Spy's question and its
cancel, the defenders (role, 20/40/60, the roll's bound, the lost movement), the city flag, the
escape's mode, victim, base, doubling, halving, parity, draw and nearest-city tie).
[`mutations/steal-tech-survivors.json`](mutations/steal-tech-survivors.json) holds the four
breakages the vectors do not kill: the existence test of a row with exactly one prerequisite `no`
and the barbarian thief (neither occurs in the 2,000 contexts; the pick's `thief == 0` guard is
the one in `native_steal_pick_vectors`), the escape's movement for mode 0 and the incident the
pre-check reports (both equivalent: the unit is exhausted or gone, and the pre-check's incident is
never read). The first list of this section's earlier prose (17 of 18) was not kept; v0.25.0 review
#669.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
python3 tools/steal_tech_check.py --count 2000 --report docs/evidence/steal-tech.json \
  --vectors docs/evidence/steal-tech-vectors.txt
```

## Industrial Sabotage (#566)

`tools/sabotage_check.py` runs the whole mission routine `0x4a53ab` from its first instruction
(as §Steal Technology; its case generator, worlds and stubs are reused, plus the city's
improvement bytes `+0x36` and shield box `+0x1e`), 2,000 contexts, 952 reaching the handler
(six of them redirected from a computer thief's Steal Technology with nothing to steal). Run
unchanged: `0x43002e`, `0x4300af`, `0x566e4f`, `0x4a4c7f`, `0x4a46c6`, the nearest city, the
dispatch and the other missions. Recorded: the tile refresh `0x467d19`, the city window
`0x4ee094`, the notice `0x490851`, the questions, the unit calls of §Steal Technology. The
human Spy's improvement list (`0x40cf20`) stops the run (59 cases).

* **Question** `0x4a4c7f`: as Steal Technology (a human under a treaty bit `0x0e`).
* **Target**: `start = rand() % 40`, `idx = (i + start) % 40` for `i` in 0..40: the first
  improvement the city has by `0x43002e` (ids 1..35 only; the bitmap's bits 36..39 are never
  taken), skipping ids 0, 1 and 17. None leaves 0, the production.
* **A human Spy with a target above 0** (not in a network game, `[0x6031b8] == 0`) is asked
  `0x41f290`: negative ends the mission (nothing else happens), 1 opens the list, 0 goes on.
* **Production roll**: with the shield box above 0, `n = 2`, +1 for a Spy, +1 for a veteran
  (word `+6` bit `0x2000`), `rand() % n == 0` makes the target 0. Drawn even when the target was
  already 0.
* **Effect** (`0x4a6cc8`): **only when the thief's or the victim's civ is a human's** (mask
  `0x60765b`); target 0 zeroes the shield box, else `0x4300af(city, id, 0)` clears the bitmap
  bit. Between computer civs only the escape follows. No defender roll.
* **Escape** `0x4a46c6(unit, 0, victim)`: §Steal Technology.

`engine::sabotage` (`pick_target`, `production_modulus`, `WorldState::industrial_sabotage`) replays
them. Mutations: [`mutations/sabotage.json`](mutations/sabotage.json) (26 breakages, all killed by
`native_industrial_sabotage_vectors` and its walk test: the skipped ids, the target range and walk,
the start modulus and offset, the production count terms, test and gate, the human gate (both
variants and open), the no-damage marker, the Spy question's guard and cancel, the question, the
bitmap bit and byte, the shield box and the escape's mode and victim).
[`mutations/sabotage-survivors.json`](mutations/sabotage-survivors.json) holds two the recorded
contexts cannot kill: a computer civ's Spy question and its INCIDENT question (no computer civ
that reaches Sabotage holds a treaty bit `0xe` or a negative Spy answer; the native routine
tests the human gate first). The walk's last step (the only improvement just before the start) is
killed by `native_industrial_sabotage_vectors_walk_wraps`, since the recorded contexts never hold it.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
python3 tools/sabotage_check.py --count 2000 --report docs/evidence/sabotage.json \
  --vectors docs/evidence/sabotage-vectors.txt
```

## Sabotage improvement list (#566)

[`sabotage-list.json`](sabotage-list.json) and [`sabotage-list-vectors.txt`](sabotage-list-vectors.txt)
retain 2,000 contexts of Industrial Sabotage where the human Spy answers STEALSPECIFIC with 1
(`tools/sabotage_list_check.py`: the sabotage probe with its list stop moved away; 1,567 contexts
open the list). The menu rows are recorded and the case's pick and danger answer are returned.

- The rows are the improvements the city has among ids 2..35 in ascending order (id 1 is skipped,
  ids from 36 up are never present), then the production (0).
- Pick 0x11 (17) shows a notice and ends the mission (declined). Improvement 1 in the city, or a
  pick of 8, asks the yes/no box `0x5d6744`; anything but yes declines.
- The escape pre-check runs once, again when the city has improvement 1 and again for a pick of
  8; a lost one is caught and the unit used up. The pick becomes the target with no production
  roll; the final escape uses mode 1.
- `sabotage::tests::native_sabotage_list_vectors` replays the rows, the pick, both boxes, the
  escapes, the effect and the draws; a pick the list does not offer is refused. 17 deliberate
  breakages are killed.

## Capital relocation (#566)

[`capital.json`](capital.json) and [`capital-vectors.txt`](capital-vectors.txt) retain 2,000
contexts of the capture dispatcher `0x53c765(city, captor, mode)` run from its first instruction to
`0x53d2ee` (`tools/capital_check.py`). Run unchanged: the treaty setter/clearer `0x4545d2`/`0x454500`,
the loot `0x53adc6`, the building test and setter `0x43002e`/`0x4300af` and the distance `0x566dad`.
Answered from the case: MAKEAGGRESSION `0x53ac50` (recorded), the civil-war routines
`0x53b99f`/`0x53b6ba`, the civ flags `0x487ccf`/`0x487cfd`, the stack and landmass of a tile
(`0x5691ed`/`0x56b64b`/`0x5701d1`), the wonder test `0x444a61` and the dialogs.

- With a human on either side (and not, above difficulty 1, a civ flagged `0x487ccf`): `0x10000`
  is set; a human captor under government 6 with power rank 7 gives the victim's word `0x400000`;
  any other human captor does so too when the victim ranks below it and it holds an even number
  (2 or more) of cities whose former owner is the victim. `0x800` is cleared; a computer victim's
  city of size 15 or more, not retaken by its former owner, gives the word `0x10`.
- A computer victim losing its Palace with more than four cities calls the civil-war test when the
  captor outranks it (a computer captor: when the first human does).
- A Palace city makes the search over the victim's other cities (size at least 8 and at least half
  the captured one): `3*size - distance + 4*stack`, `x3/2` with improvement 0x1b, `x2` with
  improvement 8 or the wonder 6, `x3` with 0x11, `/2` across landmasses; the best strictly larger
  score wins and slot 0 never counts. With 1000 gold, a winner and no civil war: a human at the
  screen is asked (CANESCAPE), another human in a network game of mode 3 or more is messaged
  (a reply cancels, no reply decides as a computer does), a computer decides from difficulty 3: yes
  when its civ is flagged `0x487cfd`, has 12 cities or has twice the price. Yes costs 1000 and gives
  the winner the Palace; no tells the owner it lost its capital (`0x487d82`).
- `capital::tests::native_capital_vectors` replays the treaty words, gold, owners and buildings and
  the callees reached; 19 deliberate breakages are killed.

## Technology pick (#566)

[`steal-pick.json`](steal-pick.json) and [`steal-pick-vectors.txt`](steal-pick-vectors.txt) retain
2,000 contexts of `0x53b26b(thief, victim)` run from its first instruction for any thief
(`tools/steal_pick_check.py`, the steal probe's worlds): 960 human and 1,040 computer thieves. The
advance value `0x49c95d` is the case's (the research valuation is verified separately), the menu
rows are recorded, the grant `0x49dedf` and the notices `0x4a2510`/`0x4357ec` are recorded.

- Thief or victim 0 ends at once. The rows are those of the Spy's list (§Spy's technology list); each
  one's value is asked and the best is kept when it is at least -999 (a later row wins a tie).
  Nothing kept ends without a grant, for a human too.
- A computer takes the best row. A human whose turn is on this machine (and no battle) picks from the
  menu; one elsewhere has a menu with no rows and the grant names advance -1.
- A human victim is told (`0x4a2510` when it is the active civ, message `0x63` from network mode 3);
  then `0x49dedf(thief, advance, victim, 0, 0)`; a computer thief gets `0x4357ec(thief, -1)`.
- `steal::tests::native_steal_pick_vectors` replays the steps and, for computer thieves, the tie
  handling; 17 deliberate breakages are killed
  ([`mutations/steal-pick.json`](mutations/steal-pick.json)); four survive
  ([`mutations/steal-pick-survivors.json`](mutations/steal-pick-survivors.json)): the victim-0 guard
  (unreachable through the engine's rows), a menu with no rows (equivalent, the pick ends earlier)
  and two bounds the contexts do not hold (a value of exactly -1000, a network mode of 2).

## Missile strike (#564, #566)

[`missile-strike.json`](missile-strike.json) and [`missile-strike-vectors.txt`](missile-strike-vectors.txt)
retain 600 contexts of the unit move routine `0x54c69b(unit, direction, flags)` stepping a civ 1
unit into an undefended city of civ 2, on the helicopter-capture probe's worlds
(`tools/missile_strike_check.py`). Three types join the air probe's: 46 (air, range 1, attack 99),
47 (ship, attack 120) and 48 (ship, attack 98). The blast `0x540a13` and the kill `0x56c376` are
replaced by recorders (the blast's own answer is the case's; the blast is verified by
`tools/nuclear_check.py`).

- A ship or an air unit of range above 0 (a helicopter and land units capture instead) of attack
  99 or more calls `0x540a13(civ, x, y, 1)` when the move's flags have bit 2 (the execute bit);
  without it the routine returns 1 and does nothing. Attack 98 and below gets `OCCUPY` (the message
  needs flag bit 1) as before.
- Answer 0 (an SDI city): `0x56c376(unit, 1)` ends the missile; any other answer is a detonation,
  after which the original sets the byte `0x5f68f8 + 3348 * civ + victim` to 0 (the vectors list
  civ 1's eight bytes). The move result is 0 either way.
- The routine does not look at the unit's remaining movement before the strike; the engine's order
  layer never moves a unit with none left (10 vectors).
- `air::tests::native_missile_strike_vectors` replays the 600 contexts (68 asked without the bit,
  203 detonations, 63 interceptions, 256 `OCCUPY` and other refusals, 10 spent); 12 deliberate
  breakages are killed.

## Poison Water Supply (#566)

`tools/poison_check.py` runs the whole mission routine `0x4a53ab` from its first instruction
(as §Industrial Sabotage, whose worlds, stubs and case generator it reuses, plus the city's size
byte `+0x0b`, food box `+0x1c`, knowledge mask `+0x0e` and remembered sizes `+0x0f`..`+0x16`),
2,000 contexts, 520 reaching the handler. Run unchanged: `0x42fa90`, `0x4a4c7f`, `0x4a4bda`,
`0x4a46c6`, the nearest city, the menu and dispatch and the other missions. Recorded: the tile
refresh `0x467d19`, the city window `0x4ee094`, the notices and messages (`0x4f0910`, `0x45a4b0`,
`0x40cef0`, `0x40cf90`), the questions and unit calls of §Steal Technology.

* **Question** `0x4a4c7f`: as Steal Technology (a human under a treaty bit `0x0e`).
* **Effect**: the size byte, sign-extended, is decremented when above 1; otherwise (size 1, or a
  byte of 128 and above) the food box word is cleared. There is no other test: no human gate
  (unlike Industrial Sabotage), no defender roll, no check for a Spy. The menu offers the mission
  to a Spy at a city above size 1 only, so size 1 is reached through the computer's choice
  (treaty bit `0x10`, `rand() % 3 == 0`): 40 such cases.
* **The thief's view** `0x42fa90(city, thief)`: sets the thief's bit in the knowledge mask and
  copies the (new) size byte to that civ's remembered size.
* **Escape**: `0x4a46c6(unit, mode, victim)` with `mode = abs(rand()) & 1`, one draw before the
  escape's own, so a Spy's chance to get away depends on that draw's parity
  (`engine::steal::escape_survives`).

`engine::poison` (`WorldState::poison_water`) replays them (`native_poison_water_vectors`).
Mutations: [`mutations/poison.json`](mutations/poison.json) (18 breakages, all killed by
`native_poison_water_vectors`): the size threshold (both directions and signedness), the
decrement (two, none), the food box (kept, or always cleared), the knowledge bit (missing, the
victim's), size and slot, the mode draw (constant 0, no draw, inverted, -1), the question (skipped,
or asked of computers too) and the escape's victim.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
python3 tools/poison_check.py --count 2000 --report docs/evidence/poison.json \
  --vectors docs/evidence/poison-vectors.txt
```

## Incite a Revolt (#566)

`tools/incite_check.py` runs the whole mission routine `0x4a53ab` from its first instruction
(as §Poison Water Supply, reusing the steal probe's worlds and stubs), 1,800 random contexts
plus 269 boundary variants (the thief's gold exactly at, and one short of, the price and its
double), 1,015 reaching the handler. Run unchanged: `0x4a4d03` (palace distance), `0x4a4e19`'s
tile and unit loops, `0x43002e`, `0x566dad`, `0x4030f0`, `0x566ae2`, `0x4a46c6`, `0x4a4c7f`, the
computer's choice `0x4a59d8` and the Steal Technology handler (the fallback). Replaced: the price
dialog and menu (`0x41b080`, `0x42f8d0`, the second `0x409580`: answered from the case), the tile
queries `0x57054f`/`0x57042e`, the show/remember routines `0x5711c9`/`0x57027a` (recorded as a
count and a checksum of the 21 tiles), `0x57145c`, the capture dispatcher `0x53c765` (recorded as
`capture:city:civ:mode`, **not ported**), and the usual notices, questions and `rand()`.

* **Gates** (`0x4a75b2`..`0x4a7673`): the victim's government byte 6 (Democracy) ends the mission
  (a human gets the NOREVOLT box; a computer thief does not fall back). `0x4a4d03(victim, x, y)`
  is the minimum `0x566dad` distance from the thief's tile to a victim city with a Palace, capped
  at 16; at most 1 ends the mission for a human and sends a computer thief to Steal Technology.
* **Price** (`0x4a7673`..`0x4a77e3`): government 3 caps the distance at 10, a Courthouse (id 7)
  halves it; `((gold + 1000) / (distance + 3)) * signed size`, 30000 when negative; `/ 2` for city
  flag `0x01`, for `0x57054f(city tile) < 0` (no unit on the tile, or no owner) and for a city
  whose `+0x0c` is the thief; a Spy then pays `- price / 3` (veteran) or `- price / 6`.
* **Deal** (`0x4a7840`..`0x4a7aaf`): a computer thief needs gold >= 2 x price, no treaty bits
  `0x0e` and a non-negative double, else it steals technology; it pays once. A human with less
  gold than the price is shown nothing to pick; otherwise the menu offers pay (1) and, under
  treaty bits `0x0e` with price <= 15000 and gold >= 2 x price, pay twice (2).
* **Effects** (`0x4a7ada`..`0x4a7bf1`): gold -= price x choice; the thief civ's word `+0x1c` += 2;
  the escape `0x4a46c6(unit, 0, 0)`; choice 1 then calls the incident `0x4a411a(thief, victim)`
  (reported, not ported), choice 2 sets treaty bit `0x10` of the victim toward the thief and the
  city's former owner to the thief; `0x4a4e19(city, thief, choice)` follows.
* **Transfer** `0x4a4e19`: the 21 tiles around the city (the work-area table, x wrapped unless
  the map is flat, then a bounds check) are shown to and remembered by the thief; units of the
  victim at distance 0 from the city, or at distance 1 off a city tile, change owner (home = the
  city, movement restored, orders `0xff` unless 1 or 2, the tile's owner nibble set); then
  `0x53c765(city, thief, choice)`, whose first act (MAKEAGGRESSION) is skipped from mode 2.

`engine::incite` (`WorldState::incite_revolt`, `incite_quote`, `incite_order`) replays them
(`native_incite_vectors`). Engine policy for the unported dispatcher: the city keeps size,
buildings and production and changes owner; the victim's units it supported are disbanded as in
a conquest. Mutations (27 of 27 killed): the Democracy and distance gates, the Communism cap,
the Courthouse, each price term and halving, the Spy discounts, the affordability limits, the
treaty test, the civ word, the escape mode, both choice-2 effects, the tile radius and bounds, the
unit distance, the city-tile exclusion, orders and movement of transferred units.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
python3 tools/incite_check.py --count 1800 --report docs/evidence/incite.json \
  --vectors docs/evidence/incite-vectors.txt
```

## Nuclear detonation (#566)

`tools/nuclear_check.py` executes the blast `0x540a13(attacker, x, y, missile)` from the unpatched
`civ2.bak` on the 20 x 20 wrapping map of `tools/air_units_check.py` (the pillage probe's harness):
2,000 random contexts (target anywhere, including the seam; up to four cities, a third with the
Defense improvement; up to seven units in stacks of one civ; random terrain and improvement bytes
around the target; random treaty words, attitudes and remembered tiles), 1,704 blasting and 296
turned back by SDI. Run unchanged: the tile and city accessors, the stack walkers
`0x5691ed`/`0x56909a`/`0x568fdf`, the unit killer `0x56a8c2`, the tile writer `0x570f40`, the
remembered-tile writer `0x571819`, the attitude helper `0x447160`, the distance `0x566c40` and the
CRT `rand()` seeded from the case (the next draw after the call is compared, so the number of coin
flips is checked). Replaced: the animation `0x540633`, the notices and name lookups, the redraws.

* **SDI** (missile flag only): the first city in slot order, of another civ, on the current map,
  with improvement `0x11`, within distance 3 of the target ends the call with 0.
* **Blast** over the nine tiles (the eight neighbours in table order `0x5d1600`/`0x5d1610`, then
  the target): the stack's head decides; an owner other than the attacker gets treaty bits `0x110`
  toward the attacker, the attacker gets `0x20000` toward it, and `0x447160(owner, attacker, 100)`;
  then the whole stack dies, the attacker's own units too.
* **Tile effects** `0x570b62`, tile after tile after all the deaths: a *city tile* is one whose
  flags `& 0xc2 == 2` with an owner nibble below 15 (`0x57042e`); it loses `size - size/2` (signed
  byte) and nothing else; the ocean is skipped whole; any other tile loses a fortress
  (`& 0x42 == 0x40`), then `rand() & 1` clears the railroad `0x20`; with mine (`0x08`) and irrigation (`0x04`) both present (farmland) one draw clears the mine, else
  one draw clears the mine and one the irrigation; the road `0x10` always stays. Land the rules close to all units (`0x5706e4`, asked at
  `0x570e21`) gets no fallout: `tools/nuclear_impassable_check.py`, 1,000 contexts, `nuclear-impassable-vectors.txt` (#800); the tile is remembered by civs
  1 to 7 and gets fallout (`0x80`, unless `& 0x82 == 0x80`) with the counter `0x607662` raised.

`engine::nuclear` (`WorldState::detonate`, `nuclear_interceptor`) replays them
(`native_nuclear_vectors`). Not ported: the notices, the animation, the redraws, the per-type unit
counts and the counter's use. Mutations (20 of 20 killed): the SDI range, owner and missile gate,
both treaty words and the attitude, the head-only kill, the city halving and tile test, the ocean
skip, the fortress, the three coin flips, the rail/road branch, the fallout test and count, the
memory byte and the tile order.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
python3 tools/nuclear_check.py --cases 2000 --report docs/evidence/nuclear.json \
  --vectors docs/evidence/nuclear-vectors.txt
```

## Plant Nuclear Device (#566)

`tools/plant_nuclear_check.py` runs the whole mission routine `0x4a53ab` (as §Poison Water Supply)
for a human Spy's menu pick of mission 5: 2,500 contexts, 760 reaching the handler `0x4a7247`.
Run unchanged: the escape `0x4a46c6` and its pre-check `0x4a4bda`, the improvement test
`0x43002e`, the attitude helper `0x447160` and the treaty setter `0x4545d2`. Replaced: the blast
`0x540a13` (recorded as `nuke:civ:x:y:flag`), the yes/no box `0x40cf90` (the case's answer), the
notice `0x4a9a60`, the unit placement and deletion, and `rand()` (the case's draws).

* The word `0x6031b8` (a battle in progress) also makes the menu give way to the computer's choice,
  so the handler's own test of it is unreachable; the box must answer 1.
* The pre-check `0x4a4bda(unit, victim)` (= the escape with mode -1) runs three times in a row, a
  fourth when the city has improvement 1 (the Palace); each can catch the Spy (the unit is lost).
  A surviving Spy is moved to its nearest own city by the first, so later checks start there.
* The blast is `0x540a13(thief civ, city x, city y, 0)`: the missile flag is 0, so an SDI city does
  not stop it.
* Unless the thief civ's government byte is 4: `rand() % n` with `n = 2` (4 for a veteran); on 0
  every other civ's attitude towards the thief goes to 100 (`0x447160(civ, thief, 100)`) and
  `0x4545d2(thief, civ, 0x2000)` makes war. The veteran flag is read after the blast, so a thief
  killed by it still counts.

`engine::nuclear::plant_nuclear` replays them (`native_plant_nuclear_vectors`, with the engine's
own blast run on a world stripped of the city's defenders, and
`an_sdi_city_does_not_stop_the_planted_blast`). Mutations (13 of 13 killed): the box, the number of
pre-checks and their mode, the used-up flag, the blast's civ and missile flag, the government test,
the veteran modulus, the roll, the attitude, the war word and the loop over civs.

```sh
CIVTOT_HOME=/path/to/CIVTOT PYTHONPATH=/path/to/unicorn \
python3 tools/plant_nuclear_check.py --count 2500 --report docs/evidence/plant-nuclear.json \
  --vectors docs/evidence/plant-nuclear-vectors.txt
```

## Loss incident (#566)

[`loss-incident.json`](loss-incident.json) and
[`loss-incident-vectors.txt`](loss-incident-vectors.txt) retain 3,000 contexts of the whole routine
`0x4a411a(civ, victim)` executed from unpatched `civ2.bak` under Unicorn by
`tools/loss_incident_check.py` (synthetic numbers; the routine is entered one byte in with
`push ebp` done by hand because the shared stub set hooks its first instruction). `0x447160`,
`0x4545d2`, `0x454500` run natively. Replaced and recorded: the message box `0x40cf90` (answers
the case's yes/no), the name helpers, the network notices `0x490851`/`0x45711a`, the cascade
`0x44af04(civ, victim, -1)`, `0x44729b`, `0x448c78`, the senate `0x52588e` (arguments recorded)
and `rand()` (the case's draws). Each line ends with the word pair, the attitude, the turn stamp
`0x5f7380`, the draws used and the sequence of boxes and unported callees.

- A victim at war with the thief (word bit `0x2000`) does nothing. With none of bits `0x0e` the
  victim's attitude towards the thief rises by 20 (`0x447160`, clamp 100).
- A **human victim** (not under government 4, no battle) is told by network notice when
  `net_mode >= 3` and another machine runs the game; otherwise it gets the box PRETEXTALLIED
  (alliance bit 8: yes clears it, `0x454500`) or PRETEXT (yes makes war, `0x4545d2`); a yes stamps
  the turn at `0x5f7380[victim][civ]`.
- A **human thief** against an AI victim: with alliance bit 8 in the thief's word, option word
  `0x5d6610 == 2` and the victim ahead in advances (`0x5f68b8`), `0x44729b`, `0x448c78`, an attitude
  rise of `5 + rand() % 15` and the box WIMPOUT end the routine; otherwise INCIDENTALLIED and the
  cascade `0x44af04(civ, victim, -1)`. Without the alliance: government 4 sets word bit `0x10`,
  attitude +10 and INCIDENTTERROR; any other government INCIDENTWAR and the cascade.
- A human thief then meets the senate: government 6 always, government 5 on `rand() & 1`, never
  when the scenario switches it off; box SENATESCANDAL and `0x52588e(civ, 0)`.
- `incident::tests::native_loss_incident_vectors` replays every line (words, attitude, stamp,
  draws, and the callee sequence); 22 deliberate breakages are all killed. **Not ported:** the
  callees `0x44af04`, `0x44729b`, `0x448c78`, `0x52588e` (the engine reports them in
  `Loss::steps`), the turn stamp (reported as `stamp:` since the world has no such table), and
  the notices.

## Treaty-break consequences (#566)

[`treaty-break.json`](treaty-break.json) and [`treaty-break-vectors.txt`](treaty-break-vectors.txt)
retain 2,000 contexts of `0x44af04(who, whom, third)` executed from unpatched `civ2.bak` under
Unicorn by `tools/treaty_break_check.py` (synthetic numbers). `0x447160` and `0x4545d2` run
natively; the wonder test `0x444a61` answers the case for wonder `0x14`; the cascades
`0x454cc7(who, whom)` and `0x44ab7d(whom, who)` are recorded with their arguments and not run.

- `third >= 0` raises the counter byte `0x5f68f0[third][who]` by one (a second 8 x 8 byte table
  eight bytes above the attitudes `0x5f68e8`; wraps at 256).
- **Alliance** (word bit 8): reputation (`0x5f68c6`, per civ) +1 when the difficulty `0x607658`
  is above 0 and `who` lacks wonder `0x14`; with no `third`, +1 more and a human `who` lowers
  `counter[who][whom]`; `third`'s attitude of `who` -25; cascade `0x454cc7`; a human `who` gives
  `whom` word bit `0x10`. The routine ends: no war.
- **Peace or cease-fire** (bits `0x6`): with both bits 4 and 2 a penalty block runs once, and
  always once more (power rank `0x607772+who == 7` with more than four cities `0x5f6910` adds +1
  when `third < 0`; difficulty and wonder +1; a human `who` lowers `counter[who][whom]` when
  `third < 0`); `third` -15. Other treaties: `third` -5.
- **War**: a human `who` gives `whom` bit `0x10`; `0x4545d2(who, whom, 0x2000)`; a human `who`
  adds `0x80800` to its word, stamps the turn at `0x5f7380[who][whom]` and runs `0x44ab7d`.
- `treaty_break::tests::native_treaty_break_vectors` replays every line (words, attitude,
  counters, reputation, stamp, the cascades reported); 22 deliberate breakages are killed.
  **Not ported:** the counter table and the stamp table (the
  world holds neither; reported as `count:`/`stamp:` steps).

## War cascade (#566)

[`war-cascade.json`](war-cascade.json) and [`war-cascade-vectors.txt`](war-cascade-vectors.txt)
retain 2,000 contexts of `0x44ab7d(victim, aggressor)` executed from unpatched `civ2.bak` under
Unicorn by `tools/war_cascade_check.py` (synthetic numbers; 1,163 contexts bring an ally in, 426
record a message). The routine, `0x447160` and `0x4545d2` run natively; the civ name `0x47a074`, the
text setter `0x40cef0`, the box `0x40cf90` and the network notice `0x4f0910` are recorded
(`box:ACTIVATEALLY`, `box:ALLYHELPS`, `net:0x38`, `net:0x39`).

- It ends unless the victim's word of the aggressor has contact (bit 1).
- For each civ `i` in 1..=7 other than the two: the victim's word of `i` has the alliance bit 8, and
  `i`'s word of the aggressor has contact and neither the alliance bit nor the war bit
  (`0x2008`).
- Only when the aggressor or the victim is a human's, else the ally stays out (two computer civs'
  war never reaches the allies). A human aggressor against a computer victim shows `ACTIVATEALLY`
  at its own screen, else sends `0x38` from network mode 3; a computer aggressor against a human
  victim shows `ALLYHELPS` at the victim's screen, else `0x39`; two humans show nothing.
- The ally then goes to war with the aggressor (`0x4545d2(i, aggressor, 0x2401)`) and its word of
  the aggressor gains `0x80800`. **Only a human aggressor** also raises the ally's attitude of it by
  100 (`0x447160`, clamped to 100), puts `0x80800` on the victim's word of the aggressor and stamps
  the turn at `0x5f7380[aggressor][i]`.
- `cascade::tests::native_war_cascade_vectors` replays every context (all 64 treaty words and
  attitudes, the stamps and the recorded messages). The 26 breakages in
  [`mutations/cascade.json`](mutations/cascade.json) are killed. **Wired:**
  `WorldState::treaty_break_with_cascade` runs it after the treaty-break consequences for a human
  aggressor (every caller: MAKEAGGRESSION, the loss incident, Pillage); the engine passes no screen,
  so no message is shown. The alliance cascade `0x454cc7` is §Alliance cascade.

## Alliance cascade (#566)

[`alliance-cascade.json`](alliance-cascade.json) and
[`alliance-cascade-vectors.txt`](alliance-cascade-vectors.txt) retain 2,000 contexts of
`0x454cc7(who, whom)` executed whole from unpatched `civ2.bak` under Unicorn by
`tools/alliance_cascade_check.py` (synthetic 20 x 20 wrapping maps with two land masses and two
bodies of water, three civs, 2..6 cities and 2..8 units; 772 contexts move a unit, 323 move units of
both civs). The treaty clear `0x454500`, the nearest-city search `0x42fffc`/`0x435dd0`, the tile
accessors `0x5701d1`/`0x57012c`, the distance `0x566dad` and the water test `0x4358f8` run
natively; the detach `0x56c174` and the placement `0x569f41` are recorded (`detach:unit`,
`place:unit:x:y:map:flag`); the redraw `0x467e21`, the boxes and the text helpers are stubs and the
screen civ is the barbarians, so no box is shown.

- `0x454500(who, whom, 8)` clears the alliance bit from both words.
- `0x454917(who, whom)`, then `0x454917(whom, who)`, for each live unit of the first civ `a` against
  the second `b`: the nearest city among `a`'s and `b`'s (a tie goes to the higher slot) must be
  `b`'s. A unit on **land** must also stand on a landmass where `b` holds a city
  (`0x5f6e70[b][landmass]`, the saved `city_landmasses`) and its type's role byte must not be 7; it
  goes to the nearest city of `a` anywhere (the higher slot on a tie). A unit on the **ocean** goes to
  the nearest city of `a` (the lower slot on a tie) that touches the body of water it floats on.
  The unit is detached, placed there and its orders byte `+0x11` becomes `0xff`. A unit that
  is the selected one (mode `[0x67a6e8] == 1`) also moves the screen cursor words `0x5f46fc`/`0x5f46f8`
  (not modelled).
- `cascade::tests::native_alliance_cascade_vectors` replays every context (the words, the recorded
  calls and each unit's end tile and orders). The 24 breakages in
  [`mutations/alliance-cascade.json`](mutations/alliance-cascade.json) are killed; the one survivor
  ([`mutations/alliance-cascade-survivors.json`](mutations/alliance-cascade-survivors.json), the
  owner test of the chosen home city) is equivalent, since the home is picked among the civ's own
  cities. **Wired:** `WorldState::treaty_break_with_cascade` runs it for the `454cc7` step of
  `0x44af04`'s alliance case (a human breaking an alliance); the original's box is not shown.

## Central city and city transfer (#566)

[`central-city.json`](central-city.json) and [`central-city-vectors.txt`](central-city-vectors.txt)
retain 2,000 contexts of two helpers of the civil war and the capture dispatcher, executed whole from
unpatched `civ2.bak` under Unicorn by `tools/central_city_check.py` (synthetic cities, 40/50-wide maps,
flat and wrapping; 1,000 searches, 687 finding a city, and 1,000 transfers). The distance `0x566dad`
runs natively; the tile claim refresh `0x57145c` is recorded.

- `0x53b6ba(civ)`: for each live city of `civ` on the active map (record word `+0x56` set, map word
  `+4` equal, owner byte `+0x0a`), the sum of its distances to all the civ's cities (itself 0); the
  smallest sum below `0x7fff` wins, the lower slot on a tie; `-1` for none. The dispatcher uses it to
  put the Palace back in the victim's most central city after a civil war.
- `0x53b87a(city, from, to)`: the civs' city-count words (`0x5f6910`, `WorldState::city_counts`) fall
  and rise by one, the population words (`0x5f6914`, `ai_state.population`) move by the city's size
  byte read as **signed**, the city's owner byte becomes `to`, and `0x57145c(x, y, to, 1, map)`
  refreshes the tile claims. Nothing checks that the city belonged to `from`.
- `civil_war::tests::native_central_city_and_transfer_vectors` replays every context; the 15
  breakages in [`mutations/central-city.json`](mutations/central-city.json) are killed and one
  ([`mutations/central-city-survivors.json`](mutations/central-city-survivors.json), the `0x7fff` bound)
  cannot be reached: a sum that large needs about a thousand cities.
  `WorldState::central_city` and `transfer_city_counts` are **not wired yet**: the civil war `0x53b99f`
  that calls them is not ported (the capture dispatcher's first part keeps the answers of its context).

## New civ initializer, slice A (#566)

[`new-civ.json`](new-civ.json) and [`new-civ-vectors.txt`](new-civ-vectors.txt) retain 1,200 contexts of
`0x488499(civ)` from its first instruction to `0x489235` executed from unpatched `civ2.bak` under
Unicorn by `tools/new_civ_check.py` (synthetic numbers; the whole case derives from the line's seed
by the LCG in the probe, which the Rust replay repeats draw for draw). The routine, the clamp
`0x566a30`, the popcount `0x566a96` and the table helpers `0x479d36`/`0x479e8d`/`0x479240` run
natively; the network wait `0x45711a`, the CRT `rand()` (the case's draws), the technology filter
`0x4a2098` (the case's answer per advance), the grant `0x49dedf` and the AI note `0x4796d0` are
recorded (`granted`, `notes`). A Unicorn memory-write hook logs **every byte the routine writes** to the
civ tables (`0x5f5a00..0x5fd150`), the leader table, the mask bytes and a few globals; the vectors
hold the final byte of each. 764 contexts stop at `0x489235`, 436 return earlier (a human civ after
turn 0 returns 0; the barbarians and a computer civ with no leader return 1).

What the part does, for civ `c` (the civ record stride is 3,348 bytes):

- A human civ after turn 0 returns 0 at once, with no write. Otherwise `[0x65be50] = 1`.
- **The record**: gold `0x5f68aa` 0, words `0x5f68b0` 0 and `0x5f68b6` = max(turn, 10), government
  `0x5f68bd` 1, `0x5f68bc`/`bb` 4, `0x5f68b8`/`ba`/`c6`/`c7` 0, word `0x5f68c4` 0, `0x5f7370` 0, ten
  bytes `0x5f7391..` 0 then `+0`, `+1`, `+3`, `+6` set to 1, word `0x5f739c` 0, both counter tables
  `0x5f68f0`/`0x5f68f8` zeroed in row `c` and column `c`, the city, population and related words
  `0x5f690e..0x5f691a` 0, four bytes `0x5f68bf..` 0, the stamps `0x5f7380[j][c] = 0xffff`, 100
  bytes `0x5f691c..` set to `0xff`, the civ's bit cleared from the 100 knowers masks `0x6076d2`, all
  treaty words `0x5f68c8` of row and column `c` zeroed, 13 bytes `0x5f6900..` and three 80-byte
  per-type arrays zeroed, and the 256 bytes `0x5f7270..` set to 5.
- **The attitudes** `0x5f68e8`: `[c][0]` is 100; for each other civ `j` (1..7): the barbarians'
  row is 100; a computer `j` gets `10 + rand() % 80` both ways; a human `j` gets
  `clamp(10 + rand() % 80 + 5 * difficulty, 10, 75)` both ways.
- **The AI slots** `0x479d36`: each of 48 signed slot bytes `0x5f73b9 + 8k` becomes `-|v|` (a negative
  one also sets the byte before it to `0xff`), then each of 16 AI notes `0x5f7532 + 8k` with a
  non-negative type byte calls the AI note `0x4796d0(civ, x, y, type, flag, map)` (not ported); then
  `0x479e8d` sets every note's type byte to `0xff` and its flag byte to 0.
- **After turn 0**: the civ's alive bit `0x60765a` is cleared; each advance below 99 is granted
  (`0x49dedf(civ, advance, civ, 0, 0)`) when: its discoverer is not a human civ or at least three
  civs know it, some human civ knows it, `rand() % (difficulty + 1)` is nonzero (no draw at
  difficulty 0, so none is granted) and `0x4a2098(civ, advance)` allows it; the bit is restored.
- The barbarians (civ 0) return 1 here with `[0x65be50] = 0`.
- **A computer civ's leader**: candidates are the leaders of the 21-leader table (`0x606f4b`, stride
  60) whose owner word is the civ (and not a human), in up to three passes (the first takes unused
  leaders only; the later two are the same); none ends the routine with the alive bit cleared and
  answer 1. `rand() % n` picks one (no draw for one); at turn 0 a preset `0x5d5718[c] >= 0` overrides
  and is cleared; a used leader costs one more draw; the leader id `0x5f68ae`, the use count and
  `+2` are written, a `rand() % 3 == 0` draw flips the alternate-name flag, the name word `+7` follows
  the flag, the byte `0x5f7390` is the leader id (+ `0x15` with the flag) and the flag word `0x5f68a0`
  has bit `0x200` set with the flag only.
- A human civ at turn 0 skips the leader choice. **At `0x489235` the probe stops** before the alive
  test that begins the start-position search.

`new_civ::tests::native_new_civ_vectors` replays every context (the stop or return and its answer, the
draws used, the granted advances, the notes and **every written byte**); the 52 breakages in
[`mutations/new-civ.json`](mutations/new-civ.json) are killed, and the four equivalent ones
([`mutations/new-civ-survivors.json`](mutations/new-civ-survivors.json): the human attitude floor, which
`10 + ...` never goes below; the human-owner skip of the leader list, which a computer civ's own
leaders never meet; and the two later leader passes, which repeat the second) survive. The network
branch (`[0x607652] >= 3`) is not ported and not in the vectors. `WorldState::apply_new_civ_writes`
applies the modelled words (treasury, government, attitudes, treaty words, reputation, civ word
`+0x1c`, leader id, flag word, city count, population, alive mask); the rest (counter tables, leader
table, stamps, per-type arrays, notes) the world does not hold. **Not wired:** the civil war that calls
it is not ported.

## New civ initializer, slice B: the start-position search (#566)

[`start-position.json`](start-position.json) and
[`start-position-vectors.txt`](start-position-vectors.txt) retain 1,200 contexts of `0x488499(civ)`
through slice A (the cases of §New civ initializer, slice A, by the same seeds) and on to the end of the
start-position search at `0x4896e6`, by `tools/start_position_check.py`: 639 contexts accept a
position (20 only after 2,000 attempts), 561 return earlier. Run natively: the routine, slice A and the
distance `0x566dad`. Answered by a pure hash of the position (each is its own later slice; the Rust replay
repeats the hash): the map selector `0x56e2c3` (recorded), the tile quality `0x5703be`, the landmass
`0x5701d1`, the ocean test `0x57012c`, the site tests `0x57093f`, `0x570599`, `0x5706e4` and the
nearest-city search `0x42fffc` (index and the distance it leaves in `0x5e6f70`).

- `0x489235` tests the civ's alive bit: clear ends with `[0x65be50] = 0` and answer 1.
- The map selector `0x56e2c3(byte 0x606f80 of the leader's record, 0, 0)` is called once.
- Each **attempt** draws x, then y: with the flat-world flag (`[0x607638] & 0x8000`), a map wider than 80
  (x) or at least 40 high (y) and fewer than 1,500 attempts, the position is `8 + rand() % (size - 16)`
  (0 when the size is 17 or less), else `rand() % size` (0 when the size is 1 or less); an odd x loses
  one, an odd y adds one to x, so the two coordinates share a parity.
- The distance `d` is the nearest city's (`0x42fffc(x, y, -1, -1, -1)`), 30 when there is none; **at turn
  0** also the nearest live unit's on the active map (`0x566dad`).
- The attempt count is incremented, and past 2,000 attempts the position is **accepted** at once, except
  for a human civ at turn 0, which keeps testing.
- The tests that reject a position, in order: ocean; `12 - (attempts >> 5) > quality`;
  `16 - (attempts >> 7) > d`; `d < 2` while `attempts <= 2000`; `d < 1` (subsumed by the previous one
  for any attempt that gets this far); `32 - (turn >> 4) - (attempts >> 6) >` the landmass word
  `0x61bcaa[landmass * 40]`; after turn 200 a landmass holding any other civ's city
  (`0x5f6e70[civ][landmass]` summed over civs 1..7); `0x57093f` while `attempts <= 2000`;
  `0x570599 >= 0`; `0x5706e4` (low byte) nonzero.
- `new_civ::tests::native_start_position_vectors` runs slice A then B on each seed and compares the end,
  the answer, the `rand()` draws of both, the accepted position, the attempts, the distance, `0x65be50` and the
  map selector's argument; `native_start_position_vectors_boundaries` covers the boundaries the hashed
  helpers cannot reach (the 80/40 map sizes, the 1,500th attempt, the 2,000th, turn 200). The 31 breakages in
  [`mutations/start-position.json`](mutations/start-position.json) are killed; two survive
  ([`mutations/start-position-survivors.json`](mutations/start-position-survivors.json)): `d < 1`, which the
  test before it subsumes, and the human-at-turn-0 clause for a human after turn 0, which slice A already
  returned on. **Not wired and not ported:** slice C (the seven map helpers above are ported since; see §Map helpers of the start-position search).

## New civ initializer, slice C: placing the civ (#566)

[`new-civ-end.json`](new-civ-end.json) and [`new-civ-end-vectors.txt`](new-civ-end-vectors.txt) retain 2,400
contexts of the whole `0x488499(civ)` (slices A and B, then C) by `tools/new_civ_end_check.py`: 1,206 return
before the search ends (a barbarian, a human after turn 0, no free leader, a dead civ), 708 place the civ,
426 remove it and 60 remove it with the game over. Each line holds the handoff at `0x4896e6` (the searched
x, y, attempts, the stack slot `[ebp-0x460]` and `[ebp-0x34]`), the answer, **every byte slice C writes** (final
values; the probe's write log from the handoff on) and the callees it does not run, in order. The cases are
the earlier slices' seeds; a third of them get a different turn (21, 30, 40, 41, 45, 200 and the exact turn
limit and its successor for the case's difficulty), and the vectors of §New civ initializer, slice B keep
their positions for every case whose turn is unchanged (807 of 807 compared). Run natively: the routine, the
distance `0x566dad`, the bounds test `0x4030f0`, the tile accessor `0x56fff0` and the column wrap
`0x566ae2`. Replaced and recorded: `0x56a8c2` (unit deletion, the base stub's `delete:slot`), `0x56a1c0`
(unit creation, `unit:type:civ:x:y:map`), `0x49ed55` (unit-type test, answered), `0x48c7e0`/`0x48c820`
(palette reads, answered), `0x58bc6d` (palette write), `0x571972`/`0x5719c8` (sweep begin and end) and
`0x5711c9` (tile reveal).

- **Preset position.** At turn 0 the leader's preset `(0x5d1508, 0x5d1538)[leader]` replaces the searched
  position when it lies on the map, and the attempt count restarts at 0 (207 vectors).
- **Failure flag.** The stack slot `[ebp-0x460]` is set to 1 when the attempts exceed 2,000 or the row is
  within 3 of either edge, and **starts as the leader pick's roll `rand() % (used + 1)`** that slice A left in
  it (the same slot; a reused leader makes a computer civ fail at once, 37 vectors). A computer civ also gets
  its colour bytes `0x5f68bb = leader byte + 3` and `0x5f68bc = 9 - that` here.
- **Too late.** Outside the flag, a civ is failed when the game flag word `0x607638 & 0x100` is set after
  turn 0, or when the turn exceeds `350 - 35 * difficulty` (inclusive at the limit, checked natively).
- **Removal.** A failed computer civ loses its alive bit, gets its leader word back (the value on entry, not
  the leader slice A picked) and the routine returns 0; with fewer than two civs left it also sets
  `0x5f46f4 = 3` and `0x607640 |= 2` (once) and returns -1. A failed human is placed anyway.
- **Placement.** `0x5f68b8 = 1`; every live unit of civ 0 (owner byte `+9`) on the active map within distance
  8 is deleted, last slot first; the civ on screen `0x67a6e0` gets its start in `0x61fb34`/`0x61fb36`;
  `0x56a1c0(first type, civ, x, y, map)` creates the first starting unit and the capital column `0x5f68b4`
  is x. **After turn 20**, with the flag clear and no human seeing the tile (`0x56fff0` byte `+4` against the
  human mask), a second unit of the same type; **after turn 40** the second type too when `0x49ed55(civ, -1,
  type)` allows it. Then the civ's colour (`0x48c7e0(8, ...)` gives three bytes, the word is
  `(c & 0xf8) >> 3 | (b & 0xf8) << 2 | (a & 0xf8) << 7`, `0x58bc6d` on `0x5ec190 + 68 * civ`), and a sweep of
  the 21 tiles around the start (offsets `0x5d1620`/`0x5d1650`, the column wrapped by `0x566ae2`, skipped
  outside the map) calls `0x5711c9(x, y, 1 << civ, 1, 1, map)`. `0x65be50` is 0 on every return.
- `new_civ::tests::native_new_civ_end_vectors` runs the three slices on each seed and compares the whole line;
  `native_new_civ_end_boundaries` adds the cases the recordings cannot hit exactly (2,000/2,001 attempts,
  rows 2/3 and h-4/h-3, the turn limit, radius 8/9, a preset after a gave-up search, a failed human's extra
  units; the last two are read from the disassembly, not recorded). The 57 breakages in
  [`mutations/new-civ-end.json`](mutations/new-civ-end.json) are killed; one survives
  ([`mutations/new-civ-end-survivors.json`](mutations/new-civ-end-survivors.json)): `& 0xff` for `& 0xf8`
  before a `>> 3`, which is the same number. **Engine policy:** none yet, because nothing calls the routine.
  **Not ported (recorded only):** unit creation `0x56a1c0` and deletion `0x56a8c2`, `0x49ed55`, the palette
  routines `0x48c7e0`/`0x48c820`/`0x58bc6d`, the tile sweep `0x571972`/`0x5711c9`/`0x5719c8`, the map selector
  `0x56e2c3` and the AI note `0x4796d0`; the network branch (`[0x607652] >= 3`).

## Unit creation (#566)

[`unit-create.json`](unit-create.json) and [`unit-create-vectors.txt`](unit-create-vectors.txt) retain 2,000
contexts of the whole routine `0x56a1c0(type, civ, x, y, map)` by `tools/unit_create_check.py`: 766 append a
slot, 1,019 reuse a free one, 215 are refused (a full table), 555 give the unit a home city and 96 show a
first-unit notice. Each line is a seed (the Lcg draws the whole case: the unit table's live flags and count, the
civ's counters, the unit-id counter, the tutorial word, the type's two bytes, the cities, the human mask, the
turn), the answer, **every byte the routine writes** (final values) and the callees it does not run, in order.
Run natively: the routine and the nearest-city search `0x42ffcc` -> `0x435dd0` with `0x566dad`. Recorded, not run
(the vectors hold addresses, never the game's text): the placement `0x569856` (`place:slot:x:y:map:1`), the
refresh `0x41f704` (`refresh:slot:1`), the notice `0x477090` (`notice:text:addr:slot`) and the box `0x40cf90`
(`box:addr`). The network branches (`[0x607652] >= 3`) are not run.

- **Slot.** The first free record (dword `+0x1e` zero) below the count `0x607666`, else a new one at the end,
  refused (answer -1, `0x65be1c` back to 0, a box for a human) when the count is at 0x800, the civ's word
  `0x5f690e` is above 0x79c, or a computer civ's count is at 0x7f8: the decisions `engine::allocation` already
  replays on the engine's own table.
- **Counters.** The civ's word `0x5f690e` (types of role <= 4 only), the per-type byte `0x5f6980 + type` and the
  dword `0x5f5a98 + 4 * civ` each go up by one (wrapping); the unit gets the id in `0x5d1500`, which then goes up.
- **The record** (40 bytes at `0x607c58 + 40 * slot`): type `+8`, owner `+9`, id `+0x1e`; zero at `+6`, `+0xa`,
  `+0xb`, `+0xc`, `+0xf`, `+0x10`, `+0x23`, `+0x25`; `0x58` at `+0xe`; `0xff` at `+0xd`, `+0x11`; `0xffff` at
  `+0`, `+2`, `+0x14`, `+0x16`, `+0x18`, `+0x1a`, `+0x1c` (the placement writes the position and the stack links);
  the map word at `+4`; 2 at `+0x22`, `+0x24`.
- **Home city** (`+0x12`, 0xff first): the nearest city of any owner (`0x42ffcc`, the later slot on a tie, on the
  unit's map) when the civ is not 0 and the city is the civ's own. This is the constructor rule of §Hut mercenaries;
  the hut's AI path clears it afterwards (`54bd93`) and nomads do too, so the engine applies it to a human's hut
  mercenary only (`WorldState::hut_mercenary_home`) and leaves `spawn_unit` unchanged.
- **Notices.** For a human's unit after turn 0 (network mode 0): a type whose byte `0x5f4709` is 2 or 1, or whose
  role is 7, sets bit 4, 2 or 0x10 of the word `0x607644` once (with a notice when the help byte `0x60763b` has bit
  0); any other type of role <= 4 shows one notice when the civ's word reaches 1 and one when it reaches 2.
- `unit_create::tests::native_unit_creation_vectors` replays the 2,000 contexts, comparing every line;
  `a_new_units_home_is_the_originals` checks the engine's home city against the kernel on every tile of a world for
  every civ (a civ-0 city included), and the mercenary rule. The 47 breakages in
  [`mutations/unit-create.json`](mutations/unit-create.json) and the 3 in
  [`mutations/unit-create-wiring.json`](mutations/unit-create-wiring.json) are killed; three survive
  ([`unit-create-survivors.json`](mutations/unit-create-survivors.json): the slot loop's two bounds, equivalent
  because `live` always covers the slots below the count; [`unit-create-wiring-survivors.json`](mutations/unit-create-wiring-survivors.json):
  the argument order at the hut's call site, which needs a seeded hut entry the fixtures lack).
- **Not ported (recorded only):** the placement `0x569856` (stack links and the tile's unit flag) and `0x41f704`
  (the refresh), the notices, the network branches and `0x568da2`. **Found on the way:** an attempt to give every
  civ's `spawn_unit` the constructor's home city shifted the AI campaign goldens materially (the Original-Rules
  100-round run ended with 11 cities instead of 16); the evidence for the hut's AI path clearing the home showed the
  change was wrong, and it was reverted before it reached main.

## Unit placement (#566)

[`unit-place.json`](unit-place.json) and [`unit-place-vectors.txt`](unit-place-vectors.txt) retain 2,000 contexts
of the whole routine `0x569856(slot, x, y, map, notify)` with its stack search `0x569113` and head walk
`0x56909a` by `tools/unit_place_check.py`: 1,087 link the unit into a stack, 817 give an empty tile to the unit's
owner and 96 find nothing and are outside the map. Each line is a seed (the Lcg draws the whole case: the map
size, the unit table with consistent stacks, the unit to place, the target tile and the two maps' tile records),
every byte the routine writes (final values) and its recorded callee. Run natively: the routine, `0x569113`,
`0x56909a`, the bounds test `0x4030f0` and the tile accessor `0x56fff0`. Recorded, not run: the stack integrity
check `0x568860` (`check:slot`; it only repairs broken lists, so it answers 1). The network branches
(`[0x607652] >= 3`) are not run.

- **The stack search** `0x569113(owner, x, y, map)`: the lowest live slot whose map word, column, row and owner
  byte (signed) all match the new unit's, so a unit joins **a stack of its own owner only**. The new unit's own
  record is in the table with its position still `0xffff`, so it can find itself only at (-1, -1).
- **The head walk** `0x56909a(slot)`: for a slot below 0, the slot; otherwise it calls `0x568860(slot)` **once**,
  then follows the previous-link word `+0x1a` until it is negative or names the unit itself (the loop returns past
  the call, so the depth shows only in the writes).
- **The link.** The unit's words `+0`, `+2`, `+4` are x, y and the map, `+0x1a` is 0xffff (no previous) and `+0x1c`
  the head (0xffff when none); a head's `+0x1a` becomes the new unit.
- **The tile claim.** With no head, a tile inside the map gets bit 1 of byte `+1` and the unit's owner in the high
  nibble of byte `+5` (the low nibble stays); an owner byte outside 0..8 gives 0xf.
- `unit_place::tests::native_unit_placement_vectors` replays the 2,000 contexts, comparing every line (more than
  100 walk past the first unit found); `the_head_walk_follows_links_blindly_and_stops_at_a_self_link` pins a link
  to slot 0 and a self-link, which consistent stacks never contain (read from the disassembly, not recorded). The
  27 breakages in [`mutations/unit-place.json`](mutations/unit-place.json) are killed; one survives
  ([`unit-place-survivors.json`](mutations/unit-place-survivors.json)): removing the self-link guard is detected
  only as an endless loop, so the tool does not run it.
- **Wired into `allocate_unit`** (every engine creation path): a new unit gives its tile to its owner (the
  nibble in `map.owner`) when no unit of that owner stands there, as the placement does; the engine's
  `stack_pos` already put a new unit at the head. `a_created_units_tile_is_claimed_as_the_original_does` checks it
  against this kernel for several owners with and without a same-owner and a foreign unit on the tile. **Native
  confirmation from a recording:** the witnessed Turn-48 barbarian landing at (0, 40) that
  `scenario::opponent_stack::stage_naval_arrival` replays has, in the observed save, the tile's byte `+1` = 1 and
  byte `+5` = 0 (the unit flag and owner 0), which is exactly what this placement writes on an empty tile.
- **Why the first wiring failed.** 23 install-backed `human::staged_round` tests expect the saved human view to
  survive the quiet end-turn rounds, and `close_staged_turn` keeps it only when the whole map is unchanged over the
  round (`self.world.map == before.map`) before the staged arrival applies the recorded claim itself. The engine's
  creation claim changed `map.owner` at the arrival tile first, so the view was refreshed and a city's radius showed
  one more known tile (59 became 60). The comparison now sets the arrival tiles' owner nibbles back for the check
  and restores them after (`player.rs`); nothing in the native evidence disagreed. The tile's unit flag (byte `+1`)
  is still not maintained by the engine when units move. 3 + 2 breakages
  ([`unit-place-wiring.json`](mutations/unit-place-wiring.json), [`staged-arrival-claim.json`](mutations/staged-arrival-claim.json))
  are killed; the restore after the check survives
  ([`staged-arrival-claim-survivors.json`](mutations/staged-arrival-claim-survivors.json)): it matters only for a
  barbarian arrival in a staged round whose view is not kept, which no fixture has. The campaign goldens do not
  change.
- **Not ported:** the integrity check `0x568860` (332 instructions), the network branches and the refresh
  `0x41f704`.

## Civil war (#566)

[`civil-war.json`](civil-war.json) and [`civil-war-vectors.txt`](civil-war-vectors.txt) retain 2,000 contexts of the
whole routine `0x53b99f(victim)` by `tools/civil_war_check.py`: 248 are refused by the gate, 273 find no free civ
slot, 67 have no Palace city, 225 abort when the civ creation answers 0 and 1,187 are wars (99 split by landmass,
1,076 by distance from the capital, and 987 visit units). Each line is a seed (the Lcg draws the whole case: the
civ words, the victim's treasury and record bytes, the cities, two maps' tile records and the unit table with
consistent stacks), every byte the routine writes (final values) and the callees not run, in order. Run natively:
the routine, the central-city search `0x53b6ba`, the city transfer `0x53b87a`, the stack walks `0x56909a` and
`0x568fdf`, the city-at-tile search `0x42fe9b`, the tile accessors `0x4030f0`/`0x56fff0`/`0x57042e`/`0x5701d1`, the
Palace test `0x43002e` and the distance `0x566dad`. Recorded, not run: the gate `0x4d38ef` (`gate:victim`, answered
by the case), the civ creation `0x488499` (`newciv:civ`, answered by the case), the name and text calls
(`name:civ`, `text:slot:civ`), the message box (`box:5dc9ec`), the knowledge mark `0x42fa90` (`known:city:civ`), the
tile claim `0x57145c` (`claim:x:y:civ:1:map`), the tile sweep (`sweep-start`, `reveal:x:y:mask:1:1:map`,
`sweep-end`), the Palace placement `0x4300af` (`palace:city:1:1`) and the redraw `0x467e21` (`refresh:civ:1`). The
network branches (`[0x607652] >= 3`) are not run.

- **The new civ** is the **highest** slot 1..7 whose unit word `0x5f690e` and city word `0x5f6910` are both 0; none
  ends the routine with 0 and no write. The victim needs a live city on the active map with a Palace
  (improvement 1): the first one, or the one whose column equals the capital word `0x5f68b4`; the tally of signed
  city sizes per landmass (`0x5701d1`) is kept for the whole routine. With no Palace city the routine ends with
  0 and no write.
- **Creation.** The new civ's alive bit `0x60765a` is cleared, `0x488499(new)` runs (answer 0 ends the routine with
  the bit still clear: `60765a` is the one write) and the bit is set again. The names and the message `0x5dc9ec`
  follow.
- **The split of the civ's records.** The new civ's treasury `0x5f68aa` is the victim's halved toward zero and the
  victim keeps the rest; its word `0x5f6916` is the victim's shifted right (the victim's stays); the government
  byte `0x5f68bd`, rates word `0x5f68b0`, byte `0x5f68b8` and the 13 bytes from `0x5f6900` are copied. The turn
  stamp words `0x5f7380 + k * 3348 + new * 2` (k = 1..7) are the turn - 8. The treaty words are `0x2001` (the new
  civ's row, the victim's column) and `0x82801` (the victim's row).
- **The tile sweep** shows the new civ every tile with the victim's bit in byte `+4`, walking the rows two columns
  at a time from `y & 1` over `[0x6705a4]` tiles.
- **The landmasses.** Walking landmass numbers 0..255 that hold a non-zero tally: the Palace landmass stays; the
  others stay while the rebels' total `other` exceeds the stayers' total `best`, else they rebel. When
  `2 * other > best` and `other <= best` the war is **by landmass**: the stayers' cities get `known:city:new`, a
  rebel's city `known:city:victim` and the transfer. Otherwise **by distance**: the population word `0x5f6914` is
  read **once** (not per round, as the first reading of the disassembly said), and while three times the size
  already handed over is below it, each round marks every victim city (both `known` calls, new civ first) and hands
  over the one farthest from the capital (strictly farther than 1, the first on a tie), counting its signed size.
- **The transfer** `0x53b87a` moves the counts `0x5f6910` and populations `0x5f6914` (wrapping words), writes the
  city's owner byte and claims the tiles.
- **The units.** Each live unit of the victim on the active map goes to the owner of its city (the city on its tile,
  else its home city when the home byte is not 0xff) when that owner is the victim or the new civ; the tile claim
  is made and the **whole stack** (head found by the previous links, then the next links) takes the owner; a unit
  whose home city belongs to another civ than the new owner gets the city as home.
- **Palaces.** The new civ's most central city gets a Palace (`palace:city:1:1`) and its capital word; the war's
  Palace city is marked `0xff` while the victim's most central city is searched (so it cannot be chosen again), gets
  the Palace and the capital word, and ends as the victim's city.
- `civil_war::tests::native_civil_war_vectors` replays the 2,000 contexts comparing every line. The 42 breakages in
  [`mutations/civil-war.json`](mutations/civil-war.json) are killed.
- **Not wired.** The engine's capture dispatcher (`capture_city`) still reports the civil-war test and runs no war: the
  rest of the dispatcher after `0x53d2ee` is not ported, and the gate `0x4d38ef` and the recorded callees (creation
  slices A to C exist in `engine::new_civ`) need the engine's world to host a new civ first.

**Wired** (`WorldState::run_civil_war`, called from the capture dispatcher's first part): the kernel runs on the world's own
cities, units (stacks rebuilt from `stack_pos`), tiles and civ tables, and its write list is applied to the modelled state: city
owners and unit owner/home bytes, treasury, government, counts and populations, the treaty words, the technology block
(`0x5f6900`, the civ record's advances `@96`), the research word `0x5f68b0` (`@16`, the progress) and byte `0x5f68b8` (`@24`, the
acquired count), the alive mask, and from the calls the knowledge marks, the shown tiles, the claims and the Palaces. The war's
"answer" is 1 when it happened and 0 when it aborted (the dispatcher then marks the city and takes `0x53b6ba(victim)`).

### After a civil war: the loot and the Palace (row 12)

[`civil-war-capture.json`](civil-war-capture.json) and [`civil-war-capture-vectors.txt`](civil-war-capture-vectors.txt) retain 2,600 captures `0x53c765` up to `0x53d8c5` with the war
`0x53b99f` run inside: 1,121 wars, 1,036 without a free civ, 443 without the question. The loot `0x53adc6` is worked out after the war (`0x53cc52`), from what it leaves, and cut to
the victim's gold after a new Palace is paid. `0x4300af` only sets the bit, so the captured city keeps its Palace and the search for a new one goes on (291 bought). Without a free civ the
central city (the captured one left out) starts a Palace and none is bought. Replayed by `native_civil_war_capture_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/civil_war_capture_check.py --report docs/evidence/civil-war-capture.json --vectors docs/evidence/civil-war-capture-vectors.txt
```

### ChangeMoney (row 12)

[`event-money.json`](event-money.json) and [`event-money-vectors.txt`](event-money-vectors.txt) retain 3,000 runs of `0x4d1a81` through the original's parser and dispatcher. The amount is a
signed word; a sum outside 0..30,000 becomes 0 for a negative amount, else 30,000; civ 0 and dead civs are left out. Replayed by `native_event_money_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_money_check.py --report docs/evidence/event-money.json --vectors docs/evidence/event-money-vectors.txt
```

## Capture effects (#566)

[`capture-effects.json`](capture-effects.json) and [`capture-effects-vectors.txt`](capture-effects-vectors.txt) retain 2,000
contexts of the second part of the capture dispatcher `0x53c765(city, captor, mode)`, from `0x53d2ee` to `0x53dee9`, by
`tools/capture_effects_check.py`: 127 destroy the city, 1873 hand it over, 1221 lose a size point,
1501 lose improvements, 1711 pay a loot to a non-barbarian captor, 777 announce a wonder in
production, 1160 meet a wonder of the city, 155 run wonder 20's hook, 289 have the barbarians as captor and
191 reach the size chain's `rand()`. Each line is a seed (the Lcg draws the whole case: map, civs, cities, per-type
unit counts, the landmass table, the wonder table, the sweep's offsets and the tile records; the same generator then answers
`rand()`), every byte written (final values) and the callees not run, in order.

**The probe enters mid-routine.** Everything the second part reads from the first part lives in the frame (the three arguments
and the locals victim `[ebp-0x80]`, recapture flag `[ebp-0x78]` (the captor is the city's original owner; the older `tools/capture_check.py` writes it as `recapture`), loot `[ebp-0x70]`, column `[ebp-0x720]` and row
`[ebp-0x72c]`; a scan of the disassembly shows no other local is read before it is written), so the probe fabricates the frame
and starts at `0x53d2ee`. Run natively: the part itself, `0x566a30` (clamp), `0x4300af` (set/clear an improvement bit), `0x5701d1`,
`0x566ae2`, `0x4030f0`, `0x56fff0`. Recorded, not run: the text/picture/dialog calls (`ui:ADDR`), the network messages (`net:`,
`msg:`, `net490851:`, `sleep:`), wonder 20's `0x4c6121` (`wonder20:captor`), the AI hooks `0x4792e5` (`ai:`) and `0x4d399d`
(`aihook:`), the tile calls `0x5716d5` (`see:`), `0x5711c9` (`reveal:`), `0x57145c` (`claim:`) and `0x57027a` (`tile:`), the
knowledge mark `0x42fa90` (`known:`), the redraw note `0x45a4b0` (`note:`), the city destruction `0x43456d` (`destroy:`) and the
sweep markers. The wonder table `0x444a28` and `rand()` come from the case; the sweep's offset tables are overwritten with
synthetic offsets (inputs, as in the new-civ initializer).

- **A wonder in production** (production byte `<= -0x28`, signed, no battle) counts the victim's other live cities on the map
  building the same wonder and announces it (network `0x14` for none, `0x4b`/`0x4c` for exactly one, by the network mode).
- **The city's wonders**: each wonder whose `0x444a28` is this city is announced to a human captor or victim; wonder 20 also
  calls `0x4c6121(captor)`. The notice list depends on the screen's civ and the battle word.
- **The loot** is `clamp(loot, 0, victim's treasury)`: the victim pays, a captor other than civ 0 receives it.
- **The reset**: the city's word `+0x1e` becomes 0, flag bits `0x3b` are cleared, and the victim's per-type unit count of the
  city's production (a unit, production `>= 0`) falls by one.
- **Improvements**: without a recapture improvements 1, 4, 11 and 7 are cleared (four byte writes, each of which writes the byte
  even when it did not change); at mode 0 without a recapture every improvement byte also loses half its bits (`& 0xaa` or
  `& 0x55` by one `rand()`).
- **Size**: the part is entered at mode 0 without a recapture, or above size 1. Above size 1 a point is always lost. At size
  1 or less the chain is: when a human is the captor or the victim, a captor other than the barbarians takes the point and the
  barbarians take it unless the victim is human; otherwise (nobody human, or the barbarians against a human victim) the
  barbarians take it when no human civ has a city on that landmass; then it is taken when a human sees the city or the
  captor ranks 7, or, when the first human ranks below the captor, by a `rand()` (odd). A size of 0 destroys the city and
  the slot becomes -1 (the later tile claims still run).
- **A surviving city** stamps the captor's word `0x5f68b6` with the turn, calls the AI hook, shows the 21 tiles around it to the
  captor (a barbarian captor also reveals them), takes the new owner byte, marks what the victim knew and, with the AI hook flag
  `0x5d0a0c`, calls `0x4d399d`. Every case then claims the tile for the captor and asks for a redraw of both owners' tiles.
- `capture_effects::tests::native_capture_effects_vectors` replays the 2,000 contexts comparing every line. The 50 breakages
  in [`mutations/capture-effects.json`](mutations/capture-effects.json) are killed.
- **Not wired.** `capture_city` keeps its own policy (the loot, building-loss and population kernels it uses were checked by
  `tools/capture_check.py`). The rest of the dispatcher after `0x53dee9` (the second part's notices, the allies' reactions, the
  technology, the units, the production, the civ elimination, `0x53f522`..`0x53f5eb`) is still to port.

## Capture notices (#566)

[`capture-notices.json`](capture-notices.json) and [`capture-notices-vectors.txt`](capture-notices-vectors.txt) retain 2,000
contexts of the third part of the capture dispatcher `0x53c765`, from `0x53dee9` to `0x53e6db`, by
`tools/capture_notices_check.py`: 829 announce the capture to a human captor or victim, 384 send the
network messages `0x93`/`0x94`/`0x7b`/`0x7c`/`0x1b`, 635 tell an allied or informed human civ, 245 do it by
network message, 358 centre the map, 196 are silent because a battle is on and 512 announce
nothing. The probe enters at `0x53dee9` with a fabricated frame (the arguments city and captor, the locals victim, loot,
column and row; the city argument may be -1 after a destruction) and **writes nothing**: the replay asserts the write
log empty and compares the order of the callees it reaches, none of which is ported (`ui:ADDR`, `msg:`, `net:`). The
wonder tests `0x444a61(civ, 0x18)` and `(civ, 9)` are answered by the case.

- **Humans involved, no battle:** the captor's name and the loot are announced; for the screen's civ the map is centred and a
  box shown; for each of the victim and the captor that is human, not on the screen, in a network game, five messages go out.
  Nothing else follows (the allies are not told).
- **Otherwise, no battle:** for every living human civ 1..7, the screen's civ gets its map centred and another the message
  `0x7c`; then, by the treaty words `0x5f68c8 + 3348 * a + 4 * b`, in this order: the civ is allied with the captor (bit
  `0x8`) or the captor holds `0x100000` towards it and `0x800` towards the victim (notice `0x1c`); the same with the victim
  in place of the captor (`0x1d`); or the civ has an embassy (`0x80`) with either, or owns wonder 24 or 9 (`0x1e`). The box
  goes to the screen's civ, the network message to another civ in a network game.
- `capture_notices::tests::native_capture_notice_vectors` replays the 2,000 contexts. The 30 breakages in
  [`mutations/capture-notices.json`](mutations/capture-notices.json) are killed; one survives ([`capture-notices-survivors.json`](mutations/capture-notices-survivors.json)): the order of the
  two network blocks, which send identical messages.
- **Not wired:** nothing calls it; `capture_city` announces nothing.

## Capture units (#566)

[`capture-units.json`](capture-units.json) and [`capture-units-vectors.txt`](capture-units-vectors.txt) retain 2,000 contexts of the
fourth part of the capture dispatcher `0x53c765`, from `0x53e6db` to `0x53e8b5` (`0x53ed5f` when the city was destroyed), by
`tools/capture_units_check.py`: 1501 call the technology pick, 279 skip the units because the city was
destroyed, 2532 units are deleted in all (725 contexts delete two or more, so the walk restarts), 528 clear a home,
85 rehome a ship and 142 flag a city. The probe enters at `0x53e6db` with a fabricated frame (arguments city and
captor, local victim). Run natively: the part, `0x42fe9b`, `0x57042e` and the tile accessors, `0x56b92f`, `0x56909a`, `0x568fdf`.
Recorded: the technology pick `0x53b26b` (`steal:captor:victim`; the base harness's stop at that address is disabled for this
probe) and the deletion `0x56c652` (`delete:slot:1`). **The probe's deletion only marks the slot dead** (the unit's live dword
becomes 0, logged as a write): the original's also unlinks the unit from its stack and may shift the table, so the model's
stack counts after a deletion are the probe's and the kernel's own, not native.

- **Technology:** `0x53b26b(captor, victim)` unless both option words `0x607640 & 0x80` and `0x5f5e50 & 0x20` are set (the pick is
  [`engine::steal`](../../crates/engine/src/steal.rs)'s `steal_pick`).
- **Units**, from the last slot down, for each live unit of the victim whose home byte is the captured city: type 9 loses its home
  (0xff); under a human victim, a unit whose tile holds no other city of the active map or only the captured one, is deleted; under
  a computer victim a ship (type table byte `+0x12` equal to 1) alone in its stack is rehomed to the city on its tile, any other unit
  is deleted and that city's flag `0x20` set. A deletion restarts the walk from the top.
- `capture_units::tests::native_capture_units_vectors` replays the 2,000 contexts. The 22 breakages in
  [`mutations/capture-units.json`](mutations/capture-units.json) are killed; three survive
  ([`capture-units-survivors.json`](mutations/capture-units-survivors.json)), all equivalent: the early return for a destroyed city
  (no unit has home -1), the in-memory home of a rehomed ship (reprocessing it rewrites the same byte) and the restart after a
  deletion (the model's deletion changes nothing a revisited slot reads).
- **Not wired.**

## Capture production (#566)

[`capture-production.json`](capture-production.json) and [`capture-production-vectors.txt`](capture-production-vectors.txt) retain 2,000
contexts of the fifth part of the capture dispatcher `0x53c765`, from `0x53e8b5` to `0x53ed5f`, by
`tools/capture_production_check.py`: 995 have a human captor (497 keep the production, 498 replace it, 389
set the city's flag `0x1`, 921 show tiles to the captor) and 1005 a computer captor (284 of them the barbarians, 194 with a unit
on the tile). The probe enters at `0x53e8b5` with a fabricated frame (arguments city and captor; locals victim, column, row; the city
is never -1 here, a destroyed city jumped past this part). Run natively: the part, `0x4030f0`, `0x566ae2`, `0x56fff0`. Recorded or
answered by the case: the can-build tests `0x49ed55`/`0x49f381`, `0x467d9d`, `0x467d19`, `0x4f004f`, `0x4eabed` (`window:city`), `0x4f00ab`,
`0x5691ed` (`unit_at:x:y:map`), the sweep helpers and the computer's rebuild `0x434d81` (`rebuild:city:99`). The global `0x5d75a8` that the
window bracket sets and clears is not modelled.

- **Human captor:** with a government byte `0x5f68bd` of 5 or more for the captor or the victim and a non-zero difficulty `0x607658`, the city
  gets flag `0x1`. The production is kept when the captor can build it (a unit by `0x49ed55`, an improvement or wonder by `0x49f381`);
  otherwise it is set to 0 and **the scan for the best unit stops at the first buildable type** from 0x50 down (types whose byte `+0x12`
  is not 1 are skipped when the option byte `0x607782` is 0), which is taken when its value `(byte +0x0d << 3) / byte +0x10`, plus one
  for flag `0x4` of byte `+5`, is above 0 (the first reading of the disassembly missed the `shl 3` and the loop's exit). Then the 8 tiles
  around the city (offsets `0x5d1600`/`0x5d1610`) the captor does not see are shown to it and the city window is opened.
- **Other captors:** the production becomes 0 (5 for the barbarians, or the type of the first unit on the tile when `0x5691ed` finds one),
  the captor's per-type count `0x5f6a20` of it rises by one and `0x434d81(city, 99)` is called.
- `capture_production::tests::native_capture_production_vectors` replays the 2,000 contexts. The 29 breakages in
  [`mutations/capture-production.json`](mutations/capture-production.json) are killed.
- **Not wired.**

**Wired** (`WorldState::captured_production`, called by `capture_city` after the owner change): for a human captor the flag,
the kept or replaced production (`can_set_production` for `0x49ed55`/`0x49f381`, role 1 for the table's byte `+0x12`, the Rules
defence and cost for `+0x0d` and `+0x10`); other captors are unchanged. Not modelled: the `+5 & 4` point, the sweep, the
per-type count and the window.

**Incite's transfer wired** (`WorldState::capture_for_incite`): the dispatcher runs with the choice as its mode, so the
mode rules of `capture_effects` apply to the incited city: the size point only above size 1 (a draw-free test), no improvement
half-mask, improvements 1/4/7/11 lost unless the original owner is the thief, the flags and shield box reset, the loot, and
the mark `+0x0c` = victim (the pay-twice choice writes the thief there before the call at `0x4a7b8c`..`0x4a7bf1`, which makes the
dispatcher read a recapture, and the dispatcher's own mark then overwrites it). `tools/incite_check.py` still replaces the
dispatcher by a stub, so its vectors check the mission around it.

## Capture partisans (#566)

[`capture-partisans.json`](capture-partisans.json) and [`capture-partisans-vectors.txt`](capture-partisans-vectors.txt) retain 2,000
contexts of the last part of the capture dispatcher `0x53c765`, from `0x53ed5f` to `0x53f5db`, by `tools/capture_partisans_check.py`:
338 raise partisans (3547 `0x56a1c0` calls in all, 364 of them answered -1 by the case), 191 contexts give a partisan flag `0x2000`,
1667 mark a surviving city, 555 reach wonder 14's hook, 333 have a destroyed city, 401 a recapture and 39 send the network
notices. The probe enters at `0x53ed5f` with a fabricated frame (arguments city, captor, mode; locals victim, recapture flag, column, row)
and stops at `0x53f5db`, after the routine's cleanup call. Run natively: the part, `0x566ae2`, `0x4030f0`, `0x57012c`, `0x5706e4`, `0x570599`,
`0x5700ff`, `0x570f15`, `0x56fff0`. Recorded or answered by the case: the advance tests `0x49c820`, `0x48bb52`, unit creation `0x56a1c0`
(`create:type:civ:x:y:map`; the case's slots), `0x56ae5b` (`assign:unit:captor`), `0x45a815`, `0x436000` (`partisan_box:unit`), `0x49d4f9`
(`wonder14:captor`), `0x444a28` and the notices. The terrain table `0x5d11f1`, the landing table `0x66f8c6` and the offsets `0x5d1620`/`0x5d1650`
are synthetic. **Unit creation is not run**, so every partisan of a case stands on the same tile (the model's, not native).

**Wired** (`WorldState::raise_partisans`, called by `capture_city` after the technology): the kernel's count and tile rules are
the functions `partisan_count` and `partisan_tile`, which the replay still checks through the whole kernel (51 breakages killed
again after the split). The engine places each partisan before choosing the next tile, as the original's creation marks the tile
(the probe's stub does not, so its cases may reuse a tile). Inputs from the world: governments, power ranks, human mask, the
victim's treaty word towards the captor, advances `0xf/0x11/0x22/0x23`, the Rules defence column as the terrain table `+1`
(the Rules loader writes the move and defence columns into `0x5d11f0`, §Transport), the first 20 of the city radius offsets and the
tile unit flags rebuilt from the live units. Engine policy: `0x48bb52` is "the victim holds no other city", reputation 0, option 0.

- **Condition:** `0x48bb52(victim, captor)` false, the city not -1, the capture not a recapture, and the victim under government 3 or 6, or the option byte
  `0x607690` set, or advance `0xf`.
- **Number:** `n = (t * (|gov diff| + |rank diff| + 1)) / 2` with `t = (signed size + 5) / 8` (a truncating division), halved at a non-zero mode,
  minus one without advance `0x11`; with advance `0x22` doubled when the captor lacks it and plus one when it has it, without it zero unless the
  victim has both advances `0xf` and `0x23`.
- **Placement:** each partisan goes on the best of the 20 tiles around (the table's offsets): inside the map, not ocean, not `0x5706e4`, no city
  or unit (`0x570599 < 0`); value `2 * terrain table byte` plus one for each of flags `0x10` and `0x20`, doubled for a fortress (`& 0x42 == 0x40`);
  the first best wins and a value of 0 or less places nothing.
- **Effects:** byte `+0x11` of the unit is 2 and, when `p = (2 under treaty bit 0x10) + reputation - 4` is above 0, a `rand() % (p + 1)` that is not 0
  sets `0x2000` in its word `+6` (a read of the unit table's word, sign-extended). The notices go to the humans.
- **Marks:** a surviving city gets byte `+0x0c` (original owner) = victim and `+0x0d` = the turn byte; wonder 14's hook `0x49d4f9(captor)` runs
  when `0x444a28(0xe)` is this city.
- `capture_partisans::tests::native_capture_partisan_vectors` replays the 2,000 contexts. The 51 breakages in
  [`mutations/capture-partisans.json`](mutations/capture-partisans.json) are killed.
- **The dispatcher is now ported in full** (`0x53c765`: `capital_phase`, `capture_effects`, `capture_notices`, `capture_units`,
  `capture_production`, `capture_partisans`). **Not wired.**

## Map helpers of the start-position search (#566)

[`site-helpers.json`](site-helpers.json) and [`site-helpers-vectors.txt`](site-helpers-vectors.txt) retain
2,000 native contexts of the helpers slice B answered by a hash, by `tools/site_helpers_check.py`: each
line is a seed, one query and the original's answer; the seed draws the whole world (map size words
`0x6705a0`/`0x6705a2`, the active map `0x6762f8`, five tile buffers of 6-byte records for `0x5deaa8` and
the four `0x6762e8` entries, the outside tile `0x672860`, the per-map terrain table `0x66f8c6`, the hut byte
`0x5f5ed6`, the seed words `0x6705a8`/`0x670518 + 36 * map`, and for `nearest` the cities and the flat flag)
with the `Lcg` the Rust replay draws draw for draw. Nothing is replaced: the helpers and the distance
`0x566dad` run as the original has them. By kind: 501 `hut` (114 accepted), 252 `siteb`, 168 `nearest`, 168
`unitowner`, 164 `cityowner` and 80 to 90 each of the rest.

- **The accessor `0x56fff0(x, y, map)`** answers the outside tile `0x672860` when `0x4030f0` fails (`0 <= x <
  width`, `0 <= y < height`, the words `0x6705a0`/`0x6705a2` signed); otherwise the record at
  `(width & ~1) / 2 * y + (x >> 1)` of the buffer: `0x5deaa8` when `map` is the active map `0x6762f8`, else
  the `0x6762e8` table's. Record bytes: `+0` terrain (low nibble), `+1` flags (`0x01` unit, `0x02` city),
  `+2` quality bits (`>> 5`), `+3` landmass, `+5` fertility (low nibble) and owner (high nibble, `0xf`
  none). The one-byte readers `0x5700ff` (terrain), `0x57012c` (terrain == 10, ocean), `0x5701d1`
  (landmass), `0x57024c` (quality bits), `0x570390` (fertility) read straight through it.
- **`0x5703be(x, y)`** (active map): the quality bits, else the fertility raised to at least 8 when it is
  not 0.
- **`0x570169`** is the tile owner, -1 for `0xf` or outside the map; **`0x57042e`** that owner for a city
  tile only (`flags & 0xc2 == 2`), else -1; **`0x57054f`** for a unit tile (`flags & 1`), else -1 (no bounds
  test of its own: an outside tile reads the outside record's flags, but the owner is then -1 anyway);
  **`0x570599`** is the first of the city and unit owners that is not negative.
- **`0x5706e4`** (low byte): the signed byte `0x66f8c6 + 792 * map + 24 * terrain` is -2.
- **`0x57093f`**, the goody-hut tile test, is the engine's `MapState::hut_at` with its missing conditions
  found: inside the map, not ocean, **unowned**, **not -2 in the landing table**, the map's bit in the
  signed byte `0x5f5ed6` (`1 << map`), and the seed pattern of `placement::hut_hash` with the active map's
  word `0x6705a8` or the map's word at `0x670518 + 36 * map`.
- **`0x42fffc(x, y, -1, -1, -1)`** is `0x435dd0(x, y, active map, ...)` with every filter off: the live city
  (dword `+0x56` not 0) of the active map nearest by `0x566dad`, **the later slot on a tie** (it keeps a city
  whose distance is not above the best), and the distance in `0x5e6f70` (9,999 to start; no city leaves
  it).
- `engine::site::{SiteMap, SiteCity}` ports all of it (`SiteMap` implements `new_civ::StartHelpers`, so the
  search can run on a world's own tiles; `SiteMap::from_world` builds it from a `WorldState`).
  `site::tests::native_site_helper_vectors` replays the 2,000 contexts and checks the search's view of each
  one; `a_worlds_helpers_agree_with_the_engine` checks that a world's `hut` is `hut_at` on every tile of a
  varied map for 66 seeds and that the records, landing table, cities and flags carry over. The 54
  breakages in [`mutations/site-helpers.json`](mutations/site-helpers.json) are killed; four survive
  ([`mutations/site-helpers-survivors.json`](mutations/site-helpers-survivors.json)): a record read beyond
  the model's buffer (the original reads whatever follows), two bounds tests whose absence `owner()` makes
  invisible, and the 9,999 starting distance (no city that far on maps this small).
- **Engine policy:** `from_world` takes the landing table as "ocean only" (as `engine::airdrop`) and the
  hut byte as `huts_enabled` (the save location of `0x5f5ed6` is still not found); the map selector
  `0x56e2c3` stays unported (the engine has the surface map only). Not yet wired into a caller: the civil
  war that runs the search is not ported.

## Spy's technology list (#566)

[`steal-list.json`](steal-list.json) and [`steal-list-vectors.txt`](steal-list-vectors.txt) retain
2,000 contexts of the Steal Technology mission with the human Spy's list `0x53b26b(thief, victim)`
left running (`tools/steal_list_check.py`: the steal probe's harness and worlds, its stop at the list
moved away). 554 contexts open the list. The menu object (`0x557b4b`/`0x559254`/`0x409580`/`0x42f8d0`)
records the rows offered and answers the case's pick (an index into the list); the advance value
`0x49c95d` is 0 (only a row's existence matters for a human), the notices `0x4a2510`/`0x4357ec`/
`0x49fd08` are stubs and the grant `0x49dedf` is recorded.

- A candidate row `t` (0..99, in order) must not be known by the thief, must be known by the victim
  (`0x49c820`: barbarians know nothing, nobody knows 89), must not be 0x1f, 0x36, 0xf, 0x47 or 0x15
  when `0x607640 & 0x80` and `0x5f5e50 & 0x10`, must exist (its prerequisite bytes are not both
  -2) and must pass `0x4a2111(civ, t)` for the thief and the victim.
- A human thief picks (`0x409580`) whatever the menu returns; with no candidate at all the routine
  returns without a grant. The mission then runs the escape `0x4a46c6` with mode 1 and marks the city
  (flag `0x08`); there is no defender check on this path.
- `steal::tests::native_steal_list_vectors` replays every context where the human is at the screen:
  the rows offered, the grant, the treaty words, the city flag, the escape and the unit's fate, the
  incident and the draws used; a technology the list does not offer is refused. 19 deliberate
  breakages are killed. A human whose turn is not on this machine gets a menu with no rows and the
  original grants "advance -1" (not modelled). **Not ported:** the computer's best-value choice.

## Unit refresh (#566)

[`refresh.json`](refresh.json) and [`refresh-vectors.txt`](refresh-vectors.txt) retain 4,000 contexts of the whole
routine `0x41f704(slot, notify)` (the refresh a unit gets after it moves, is created or changes owner, called at
the end of the move routine `0x5500e2` and from unit creation) by `tools/refresh_check.py`, from its first
instruction to its return. Each line is a seed (the Lcg draws the whole case: the map size, wrap, network mode,
human mask, screen civ, the type table, the treaty words, the tile records, the civs' remembered-improvement
caches, the unit table with consistent stacks and the city table), every byte written in the data and map regions
(final values) and the callees recorded, in order. Run natively: the routine and the map, stack and city helpers
`0x4030f0`, `0x56fff0`, `0x57008f`, `0x57012c`, `0x57042e`, `0x570599`, `0x5702cd`, `0x566ae2`, `0x5691ed` with
`0x56909a`/`0x568fdf`, `0x42fe9b`, `0x56b64b`, `0x42fa90`, `0x56aebe` with `0x56ae5b`, the wakes `0x41f5e4`/`0x41f63d`,
`0x5711c9` and `0x571819`. Recorded, not run: the conversation `0x526aca`, the AI sighting note `0x4796d0`, the
messages `0x467c89`, `0x467d19`, `0x467d9d`, `0x490851`, `0x45711a` and the redraw bracket `0x571972`/`0x5719c8`.
The stack integrity check `0x568860` (slice 2) is answered 1 and **not logged**: both stack walkers call it at every
step. One map (`[0x5de648] == 0`); the network globals `0x65b857`/`0x65bbf9`/`0x65bbfa` and the per-civ network
table behind the `0x45711a` messages `0x80`/`0x7f` stay 0. The calls recorded: `0x490851` 2,164 contexts,
`0x467d19` 1,185, `0x4796d0` 743, `0x45711a` 596, `0x526aca` 432, `0x467c89` 1,022 and `0x467d9d` 43.

- **Shape.** After the civ-0 prologue (the tile's explored byte `+4` ORed into the unit's visibility byte `+0x0b`)
  and the redraw bracket opening `0x571972`, three loops run: the **25 sight tiles** (`0x5d1620`/`0x5d1650`), the
  **8 neighbours** (`0x5d1600`/`0x5d1610`) and the **16 outer tiles** again. Positions go through `0x566ae2` (wrap)
  and `0x4030f0` (bounds). The outer ring and the own tile are indexes 8..24 (own tile 20); a tile of the outer ring
  counts only for extended sight (type flags `& 1`) that fits the domain (air always, else ocean for a sea unit and
  land for a land unit).
- **Sight.** Every reachable tile is marked explored for the civ (`0x5711c9`: byte `+4 |= 1 << civ`); for a civ
  other than 0 the civ's remembered improvement byte is replaced by the tile's byte `+1` (`0x571819`, replace mode).
  When the civ is on screen and no cheat is set (`[0x607657]` or `[0x607640] & 0x80` with `[0x5f5e50] & 8`), a tile
  not yet known (cache differs from byte `+1`, or not explored) sets the "newly seen" flags **5** (inner) or **0xa**
  (outer, own tile included).
- **Neighbours.** A foreign city on the tile learns the civ (`0x42fa90`: knowledge bit, remembered size), sees the
  scout's stack (`0x56aebe`, unless the scout is a submarine) and, for a land scout without a treaty bit 4 of
  **[city owner][civ]** (the row is the city's owner: `0x41fb76`; every other treaty test has the civ as row),
  produces two AI notes. A submarine skips land tiles. An empty tile with a city (no unit) is a first sight and
  contact (`0x467d19` once, `0x526aca` when `notify`) unless treaty bit 1 is set; a tile with a foreign stack makes
  the scout visible to it (unless the scout stands in a city), wakes its sentries (treaty bit 8 not set) and its
  goto orders (domain tests), makes the stack visible to the civ (unless a lone submarine the scout cannot detect,
  type flag `0x4000`), wakes the scout, notes sightings and, for land meeting land, the contact (`0x467d19` once
  unless `[0x607657]`, `0x526aca` for a unit that is not type 9) and the AI notes (kind 1 for role <= 5, kind 0 with
  value 1 or 3: 3 unless the other is a fortified role-1 unit, its civ is 0 or its role is 6).
- **Outer ring.** City and stack knowledge as above with flags **0xa** and **2**; the stack becomes visible to the
  civ unless the tile also holds a city, and a sea tile with a foreign civ makes a note. A foreign extended-sight
  stack sees the scout back (both wakes, the scout visible unless it stands in a city) when its domain fits the
  scout's own tile. A city on the tile that sees the scout's tile (`0x5702cd`) and an armed non-submarine scout
  makes the scout visible to the city's owner.
- **The tail.** A zero turn word `[0x607648]` ends with `0x5719c8`. Otherwise `0x490851(0xff, 2, 0, 0, 0)`; for the
  human or the civ on screen the message value is 1 or 2 from flags 4 (3 from flag 8 under flag 2 with extended
  sight), 0 for no flag (ending early when contact was shown); the screen civ gets `0x467c89(x, y, value, civ, 1)`,
  a human elsewhere the network message `0x80` (net >= 3). Otherwise every human civ that already sees the unit
  (or is the civ, or `[0x607657]`) gets `0x467d9d` (on screen) or message `0x7f`, and the contact `0x467d19` if
  not yet shown.
- **Quirks kept.** The treaty row is reversed at two sites (above). The "newly seen" flag of a neighbouring stack
  tests the **other unit's** visibility byte, that of the outer ring the **scout's own**. A tile's owner nibble can
  say 8, which shifts `1 << 8` out of the byte (no bit, no write change) and reads past the 8-word treaty row (0 in
  the probe's world).
- `refresh::tests::native_unit_refresh_vectors` replays the 4,000 contexts, comparing the writes and the calls of
  every line; `a_self_link_ends_the_head_walk` pins a self link the generator never builds. The 46 breakages in
  [`mutations/refresh.json`](mutations/refresh.json) are killed; two survive
  ([`refresh-survivors.json`](mutations/refresh-survivors.json)): removing the self-link guard is detected only as
  an endless loop, and the internal remembered-size update of a city is never read again in one run (an
  equivalent). The generator was biased twice because breakages survived: the screen civ is the scout's half of the
  time, caches equal the tile's byte half of the time, tiles are explored by all civs a third of the time, and the
  orders and roles of the other units include the fortified role-1 case.
- **Not ported / not wired.** Nothing calls `refresh_unit`; the engine's world is not the input. The integrity check
  `0x568860`, the AI note `0x4796d0`, the messages and the conversation are recorded only, and the network
  branches of the tile writers are not run.

## Stack integrity check (#566)

[`stack-check.json`](stack-check.json) and [`stack-check-vectors.txt`](stack-check-vectors.txt) retain 2,000 contexts of
the whole routine `0x568860(slot)` by `tools/stack_check_check.py`: 1,314 clean stacks, 484 that need a cut or a
cycle repair and 202 with the busy flag `[0x65be78]` set. Each line is a seed (the Lcg draws the map size, the tile
records, the unit table with consistent stacks and then 1..4 damages: a dead unit left in a chain, a unit moved off its
stack's tile, a link pointed at a random slot, a next-link cycle), the answer, every byte written (final values) and the
logs recorded. Seeds whose previous links form a cycle never finish natively and are left out. Run natively: the
routine, `0x56b64b`, the unlink `0x569547`, the placement `0x569856` with `0x569113`/`0x56909a` (so a repair runs the
check again inside it), `0x4030f0` and `0x56fff0`. Recorded: the log `0x58fa59(text, unit)` and the fatal box `0x59769b`
(a slot outside `0..0x802`; the cases never ask). The network branches (`[0x607652] >= 3`) are not run; one map.

- **The cycle test.** `0x56b64b(slot, 0xb)` counts nodes along the next links (`+0x1c`) up to 0x800 **without**
  calling the check (the other kinds step with `0x568fdf`, which does). 0x800 or more logs `cycle` and repairs: from
  the slot, each unit is unlinked and placed again at the position it had (`0x569547`, `0x569856`), continuing with the
  next unit read **before** the unlink, until it is back at the slot or the chain ends.
- **The four walks**, in this order, from the slot: previous links to a **dead far unit** (id dword `+0x1e` is 0),
  next links **from a dead unit** (`0x568a77` tests the unit the walk stands on, not the far end: an asymmetry of the
  original), previous links and next links to a unit on **another tile** (words `+0`, `+2`, `+4`). A cut logs
  (`log:prev-dead:unit`, `log:next-dead`, `log:prev-tile`, `log:next-tile`; the texts are at `0x5de6b8`, `0x5de6e8`,
  `0x5de718`, `0x5de750`, the cycle's at `0x5de68c`), clears the unit's link word, clears the far end's back link
  when it points at the unit, and the walk moves on to the far end. Any cut or cycle makes the answer 0.
- **The unlink `0x569547(slot, 0)`:** joins the neighbours (the previous unit's next becomes the unit's next, the next
  unit's previous the unit's previous), clears both links, clears the unit flag (`& 0xfe`) of its tile when it was
  alone and the tile is inside the map, and **parks** the unit at x = y = map = `-(25 * (4 * owner + 4))` (a word);
  the busy word `0x65be38` is set and cleared (final 0). **The placement** is the one of `engine::unit_place`
  (it runs `0x569113`, the check on the stack it found, the head walk, the links and the tile claim; `0x65be3c` is
  cleared).
- `stack_integrity::tests::native_stack_integrity_vectors` replays the 2,000 contexts (answer, every byte, every log
  in order). 17 breakages in [`mutations/stack-integrity.json`](mutations/stack-integrity.json) are killed. Seven more
  are in [`stack-integrity-survivors.json`](mutations/stack-integrity-survivors.json): five (the cycle threshold and
  the cap, the unlink's two joins, the placement's inner check) are detected only as an endless loop, which
  the tool does not run (each was run with a timeout and hung); two survive (the map-word comparison, since the model
  has one map, and the parking coordinates, which the placement overwrites before anything reads them).
- **Not wired.** Nothing calls `check_stack`; `engine::refresh` and `engine::unit_place` record the check instead of
  running it.

## Palette routines and map selector (#566)

[`palette-selector.json`](palette-selector.json) and [`palette-selector-vectors.txt`](palette-selector-vectors.txt)
retain 2,500 contexts by `tools/palette_selector_check.py`, each routine run whole from the unpatched `civ2.bak`:
1,000 civ colours `0x48c820(civ)`, 1,000 recolours `0x58bc6d(old, new)` and 500 map selections `0x56e2c3(map,
redraw, force)`. Each line is a seed (the Lcg draws the case; the selector's data region `0x5c0000..0x680000` is a
hash of the seed and the address, compared by the hash of the bytes written, and the globals that steer it are set).
The wrapper `0x48c7e0` only forwards its four arguments and `this` to `0x59bccb` (a drawing call): nothing to port.

- **Colour** (`engine::palette::civ_colour`): the palette dword `[0x606da4 + 16 * idx]`, `idx` the word
  `[0x606f4e + 60 * leader]`, `leader` the civ's leader word `[0x5f68ae + 3348 * civ]`. **Civ 0 takes palette entry 0
  directly**, not its leader's index (`0x48c861`).
- **Recolour** (`engine::palette::recolour`, thiscall on a sprite object; rows are `bottom - top`, words `+0x1c` and
  `+0x14` through `0x402a30`): it locks the buffer when `+0x38` is 0 (`0x59a009(+0x34)` stores `+0x38`, then the log
  `0x58fa3b`), skips a dword per row, reads the row's byte length, divides it by the unit size `+0x3c` into a pixel
  count and replaces each 16-bit pixel equal to `old` by `new`; a buffer it locked is released
  (`0x59a039(+0x34)`, whose answer becomes `+0x38`; 0 in the probe).
- **Selector** (`engine::map_select::select_map`): a map below 0 is the last index `[0x6705ae]`, above it map 0; the
  current map again without `force` only redraws. Otherwise the globals `0x60765e`, `0x60765f`, `0x607660`, `0x607662`
  are saved into the per-map arrays at the current map and **then** loaded from the new map's (so `force` on the same
  map reloads what it just saved), the pointers and the `0x670518..0x670530` block are loaded, 18 blocks are copied
  from the new map's record into the working areas (`COPIES`), `[0x6762f8]` becomes the new map and 22 windows are
  redrawn: each asked (`0x40d166`) until the answer has a bit of `0x1004000` (a `0x40d1d7` between), then drawn by
  `0x58af9c(side, table[answer & 0x3ff])` when the side flag `[0x5cecf4]` is set and bit 24 of the answer is clear,
  else `0x58a338`, at `0x672278 + 136 * (i % 11) + 68 * (i / 11)`; `[0x5deb00]` is 0 around the work and 1 after, and
  `0x577774` follows with `redraw`. The windows' calls are recorded.
- `palette::tests::{native_civ_colour_vectors, native_recolour_vectors}` and
  `map_select::tests::native_map_selector_vectors` replay every line (the answer, every byte written or its hash,
  every recorded call). 10 + 18 breakages ([`mutations/palette.json`](mutations/palette.json),
  [`mutations/map-select.json`](mutations/map-select.json)) are killed. The generators were widened until all were:
  a row beyond the counted ones, window answers with low bits.
- **Not wired.** Nothing calls these yet; the engine has no palette and one map. With the refresh `0x41f704` and the
  stack check `0x568860` they are the recorded callees of the new-civ initializer `0x488499` (the colour
  `0x48c820`/`0x48c7e0` and the recolour `0x58bc6d` are its palette step); `0x49ed55` and hosting a new civ remain.

## Hosting the civil war's new civ (#566)

The civil war `0x53b99f` creates the rebel civ by calling `0x488499(new)` **with the new civ's alive bit clear**
(the kernel clears it, `tools/civil_war_check.py`, evidence §Civil war). The routine's test at `0x489235`
(`alive & (1 << civ) == 0` returns 1 with `[0x65be50] = 0`) then ends it right after slice A: **the start-position
search (slice B) and the starting units, refresh and palette (slice C) never run in a civil war**, so a rebel civ
creates no unit of its own; the war hands over the victim's. That decides the scope of hosting: only slice A
(`engine::new_civ::new_civ_setup`) is applied.

- `WorldState::host_new_civ(civ)` (in `engine::civil_war`, called by `run_civil_war` before the war's own writes
  are applied) runs slice A on the world with the engine's `combat_rng` (the CRT `rand()`), and applies its modelled
  words through `apply_new_civ_writes`: the civ's treasury (0), government (1), reputation, the word `+0x1c`, the
  flag word, the city count and population words (0), the **attitudes of and by every other civ** (a computer civ's
  `rand() % 80 + 10`, a human's `rand() % 80 + 5 * difficulty + 10` clamped to 10..75, mirrored), the cleared
  **treaty row and column**, and, for a computer civ, a **leader of the civ's own slot** (a `rand()` pick among the
  unused ones, a second `rand() % 3` for the alternate name). The war then copies the victim's technology block,
  rates and treasury share and sets the victim/new treaty words, as before, over these.
- **Engine policy for the inputs the world lacks:** the leaders' slots are `index % 7 + 1` (column 3 of `@LEADERS`
  in every shipped rules file but Roman Civil Wars', checked on the install); a leader is "used" when a civ holds it
  now; the advances' discoverers are civ 0 and their knowers come from the civs' technology blocks (they decide how
  many grant rolls are drawn); the civ's 48 slot bytes and 16 note records are empty. The advances the routine would
  grant are not applied (the war's block copy covers them). The old policy (the first leader no civ holds) remains as
  the fallback when slice A picks no leader.
- **Behaviour change** (in CHANGELOG): after a civil war the new civ has attitudes and no leftover treaty words, a
  leader of its slot, and the world's CRT stream has advanced by slice A's draws. Without a civil war nothing changes.
- `civil_war::tests::hosting_runs_slice_a_for_the_new_civ` (mirrored attitudes in range, the leader's slot and
  use, the cleared row and column, the flag word and the exact number of grant draws by what a human knows) and
  `builtin_campaign::losing_the_palace_city_splits_a_large_civ_in_a_civil_war` (the whole war on a world) check it.
  10 breakages ([`mutations/host-new-civ.json`](mutations/host-new-civ.json)) are killed; one is equivalent
  ([`host-new-civ-survivors.json`](mutations/host-new-civ-survivors.json): the "leader picked" test, whose
  fallback only applies when the slot has no leader, which no leader table produces).
- **Not done:** `0x49ed55` (the buildable-unit test of slice C, which a civil war never reaches); the names, box,
  redraw and stamps. (The human session adopts the new civ's player since #698, `HumanSession::adopt_new_civ`.)

## Capture dispatcher follow-ups: the unmodelled words and the unit pass (#566)

- **The captor word `0x5f68b6` needs no world state.** Its only readers are two advice routines, `0x472ce8` and
  `0x473bbe` (`0x472e8c`, `0x473dd2`): they compare it with the turn word `[0x607648]` (25 turns) and the civ's city
  count `0x5f6910` (below 6), and show a hint box (`0x477090`/`0x477030`) before stamping the turn back. It is the
  advice timer, a UI stamp; the writers are the new-civ initializer (`0x48868d`, the turn or 10), the dispatcher
  (`0x53dc71`, the captor's stamp) and those two routines. No ported or engine rule reads it, so it stays out of
  `WorldState`.
- **The per-type counts `0x5f6980` and `0x5f6a20`** (civ * 3348 + type): `0x5f6980` counts a civ's units of a type
  (created by `0x56a1c0`, deleted by `0x56a8c2`, moved by capture and Incite), `0x5f6a20` the cities building the type
  (production change `0x432810`, rebuild `0x434d81`, the dispatcher's `0x53d95b`/`0x53ed4a`). Their readers are the
  production and unit lists' UI (`0x424aa1`, `0x4ebbb2`, `0x4c6208`), the **original AI** (`0x47e26b`, `0x505df1`,
  `0x50cdf5`) and the limited-unit tests of the builders. The engine's own rules (the built-in AI included) never
  read them, so adding them would change nothing the engine does; they belong to the gated original-AI port
  (#117) and are skipped here. The creation and deletion kernels already report the byte they would write.
- **The dispatcher's unit pass is wired** (`displace_city_units`, called by `capture_city` and the city's
  destruction). `removal::dispatcher_tests::the_engines_unit_pass_follows_the_dispatchers` runs it against the
  native-verified `capture_units` kernel on 600 random worlds (stacks of one owner on three city tiles and three
  plain ones, humans and computers, type 9, defenders, other civs' units): the units that live, their homes and
  the cities' `0x20` flags agree. It found one difference, now fixed (a behaviour change, in CHANGELOG): **a
  computer civ's lone defender is rehomed when it is the only role-1 unit of its own stack**; the engine counted the
  role-1 units of every owner on the tile. (The kernel's "domain" byte `+0x12` of the type table is the **role** byte,
  and the "lone ship" is a lone defender; the module comments and probe doc are corrected.) 8 breakages
  ([`mutations/displace-units.json`](mutations/displace-units.json)) are killed. The kernel's model leaves a deleted
  unit linked (the probe's deletion only marks the slot), so the test gives a stack at most one defender homed to the
  captured city.
- **`0x49ed55` is not ported.** It is the buildable-unit test of slice C of the new-civ initializer (the second
  and third starting unit), and slice C runs only for a civ that is alive when `0x488499` is called: the initial
  setup, never a civil war (alive bit clear, `0x489235`). No engine path starts a game through `0x488499` (the
  engine builds games with `newgame`), so there is no caller; it waits for a faithful new-game path.
- **The capture notices** (`capture_notices`) write nothing, so there is nothing to wire.

## The AI's missile launch (#114 groundwork)

The unit AI's dispatch (`0x50ee31`, after prologue part F at `0x50fd77`) calls **`0x50cdf5(unit)`** for a unit whose
type's attack byte `0x5f470c` is 0x63 or more — the missile and nuclear types — and keeps the answer as the unit's
direction. Executed whole from its first instruction to the `ret` at `0x50d561` by
[`tools/ai_missile_check.py`](../ai_missile_check.py) on the pillage probe's 20x20 wrapping world, everything it calls
runs natively except the movement allowance `0x568da2`, answered per case (2,000 contexts,
[`ai-missile.json`](ai-missile.json), [`ai-missile-vectors.txt`](ai-missile-vectors.txt)). Ported as
`engine::ai_missile::missile_launch` with a replay test (`native_missile_launch_vectors`); **not wired** (the built-in
AI has none of the unit AI's frame). Findings:

- **The stride-92 table at `0x5fd150` is the city table** (`sea.CITIES`), not an AI record: the word `+4` is the city's
  map id against the active map `0x6762f8`, the byte `+0xa` its owner, `+0xb` its size (signed, must exceed 4), the
  dword `+0x56` the live marker. `0x43002e(slot, 0x11)` reads the improvement bits at record byte `+0x36 + imp>>3`:
  improvement 0x11 is **SDI Defense**, and a city holding it is never targeted (step 30's blast rule has its
  targeting counterpart here).
- **The gate has a second chance.** A city of another civ is a target when `2 * word[0x5f6916 + 3348*c] > 3 *
  word[..me]` or the holder is at peace (treaty bit `0x10`); a city that fails both is still scored when the byte
  `0x5f69ad + 3348*c` is clear and the **re-test `2 * word[c] > word[me]`** passes — the re-test's `xor edx, edx`
  drops the factor 3, so it compares the plain word (a register-reuse trap; the first port read it as dead code and
  the vectors caught it). The treaty test is a dword `& 0x104 == 0x100`: an embassy (`0x100`) without the alliance
  bit (`0x4`).
- **The score counts the city's own tile.** The scoring loop runs the offset tables `0x5d1600`/`0x5d1610` with their
  ninth entry `(0, 0)` (`cmp 9; jge`), so a garrison **inside** the city counts: my holder −2, an embassy holder's
  stack +1 a unit (`0x5691ed`/`0x568fdf`), any other holder −99; the signed size byte is halved towards zero on top.
  A candidate scoring above the best must also lie within `0x568da2(unit) / byte[0x5f5eb8]` of my first live city —
  `0x566c40`, the wrapped Manhattan distance halved; the second candidate scan restarts from slot 0 for every
  improving candidate.
- **The launch.** The threshold is `10 - max(0, 5 - word[0x5f6910 + 3348*me])` against the best score, then the
  per-type count `0x5f6980 + 3348*me + type` must exceed 1 (a held-back second missile of the type). The launch scan
  runs the same tables over **eight** offsets (`cmp 8; jge`, no centre): the first tile that is no city tile
  (`0x57042e < 0`) and holds no units (`0x57054f < 0`: the unit flag with an owner nibble other than 0xf) takes the
  missile — `0x569afe`, the unlink `0x569547` plus the placement `0x569856` (both ported; the wiring slice owns them,
  as it owns the clear of the record byte `+0xb`, which the engine does not model) — and the answer is the direction
  `j ^ 4` of the tile, so the missile stands ready to step into the city (the move routine's nuclear path, step 37).
- **The treaty writes only target humans.** When the victim is a human civ (byte `0x60765b`, the human mask), an
  unmarked holder takes treaty `0x20000`, loses peace `0x10` and gains `0x4545d2(me, c, 0x10000)` (both directions);
  a holder already carrying the `0x20000` mark (the branch tests byte `+2` of the treaty word — bit `0x20000`, not
  `0x200`) only drops the stamp word `0x5f7380[c][me]` by 2. A computer victim gets no diplomatic writes. The stamp
  table is not world state: the engine reports the write (`MissileLaunch::stamp`).
- **The missile never launches from its own stats**: the block reads no type table beyond the owner byte and the
  per-type count — the "second missile" rule is the only type-dependent gate. The two self-launch vectors (the launch
  tile == the unit's tile, possible because `0x57054f` also demands an owner nibble other than 0xf and the harness
  leaves the mover's tile unowned) are faithful.
- **21 breakages** ([`mutations/ai-missile.json`](mutations/ai-missile.json)) are killed, 2 documented survivors
  ([`mutations/ai-missile-survivors.json`](mutations/ai-missile-survivors.json)): the hostile-holder penalty (any
  value at or above the greatest possible stack-and-size bonus is unobservable — a candidate that pays it can never
  be adopted, and 16 unit slots cap the ring's bonus far below 99) and the stack walk's `fast` argument (the global
  `0x5de648` the harness never sets; both paths read the same data).

## The AI's diplomat targets (the role-6 section)

The unit AI's dispatch, after prologue part F and the missile branch, reaches **the role-6 section** (`0x50fe86`..`0x51073e`) for a unit whose effective role `-0xe0` is 6 — the Diplomat family, Spies included. Executed by
[`tools/ai_diplomat_check.py`](../ai_diplomat_check.py) from a sentinel frame (the role, the unit, the owner, the tile
and its landmass), stopping at the six shared tails `0x51b242`..`0x51b25b`, with `0x5537c9` (a compound AI-mode test,
answered per case) and the disband `0x56c652` stubbed and everything else native — 2,000 contexts
([`ai-diplomat.json`](ai-diplomat.json), [`ai-diplomat-vectors.txt`](ai-diplomat-vectors.txt)). Ported as
`engine::ai_diplomat::diplomat_city_choice` with the replay test `native_diplomat_target_vectors`; **not wired**.
Findings:

- **Block A**: a unit with go-to orders (`+0x11 == 0xc`) whose destination city (`0x42fe9b`: on map, the tile a city
  tile with an owner (`0x57042e`), then the live city's slot — **the scan bounded by the city count word**) is
  foreign and untreatied (`& 0xe == 0`) keeps its mission (`-0xa0 = 1`, tail `51b25b`).
- The unit's tile is ocean (`0x57012c`): exit `51b256`. The in-loop repeat of that test never branches (the pre-loop
  check already exited), so the section's **ocean ring scan is unreachable** and not ported.
- **The selection loop** over live city slots within the count word: on land a city must share the unit's tile's
  landmass. Own cities score `99 - distance` (`0x566dad`, the doubled-x diamond). Foreign cities start at 100 and run
  the adjustments **only against a treaty holder** (`& 0xe`): the human gate, the city flag `+6 & 8`, the `0x5537c9`
  answer **halving the score and jumping straight to the peace block** (past every rank and goodwill gate), the rank
  gate, and — for non-Spies (type `0x2f`) without a wide rates gap over the civ bytes `0x5f68b8` — the goodwill
  tests (my government below 5, the holder at rank 7 or more, alliances at least even on those bytes). Then the
  strategic tables: a treaty holder is halved, or dropped, unless an alliance, a weak holder government, satisfied
  wants (`0x5f6a70` vs `0x5f6c70`) or an empty land count (`0x5f6e70`) says otherwise.
- **The peace block**: the peace word `0x2000` pays 100, else the holder's attitude (`0x4546ae`); the score divides
  by the distance plus one (parity-class mismatches between the record byte `+0x12` and the slot pay 8 distance
  unless the tile's road forgives a close city). A holder city with the record flag `+6 & 8` — which only no-treaty
  cities can carry past the adjustments — is halved again over its flag and civ byte **with the `0x5537c9` answer
  forcing its score to 1**. Finally the score gains 100; the best city wins (strictly greater).
- **The mission**: `0x505b1f(unit, 0x53, x, y)` to the best city (the engine applies the go-to orders; the byte
  `+0xe` the routine also writes is not modelled); no candidate and no orders: the diplomat is disbanded
  (`0x56c652(unit, 1)` — reported, the deletion kernel stays out of the block); no candidate with orders standing:
  keep them.
- The vectors' crafted duels (two competing candidates whose halve/drop fates flip the adoption) pin every gate; the
  Block A tile-flag test is pinned by cases whose go-to tile's city flag is stripped while the city stays in the
  table. **30 breakages** ([`mutations/ai-diplomat.json`](mutations/ai-diplomat.json)) are killed; no survivors.

## The AI's caravan destination choice (the role-7 land logic)

The unit AI's dispatch continues past the role-6 section into **the role-7 land logic** (`0x51073e`..`0x510ee4`, the
tails `0x51b229`..`0x51b23d`) for a unit whose effective role `-0xe0` is 7 — the Caravan family. Executed by
[`tools/ai_caravan_check.py`](../../tools/ai_caravan_check.py) from a sentinel frame (the role, the unit, the owner,
the tile, the landmass `-0xfc`, the own nearest city `-0x3c`, the nearest city `-0x84` and its landmass `-0x100`),
stopping at the five exits, with the disband `0x56c652` stubbed and reported and `0x505b1f` running natively (it
writes the unit's go-to orders) — 2,000 contexts over the pillage probe's 20 × 20 maps
([`ai-caravan.json`](ai-caravan.json), [`ai-caravan-vectors.txt`](ai-caravan-vectors.txt)). Ported as
`engine::ai_caravan::caravan_city_choice` with the replay test `native_caravan_city_choice_vectors`; **not wired**.
Findings:

- A unit whose orders byte `+0x11` is already `0xc` keeps them (tail `51b23d`; 678 contexts).
- The home city is the record byte `+0x12` (`Unit::home`); 255 none → the own nearest city `-0x3c`; still none → the
  caravan is disbanded (`0x56c652(unit, 1)` — reported; 94 contexts, tail `51b233`). A slot past the city table reads
  the native table's zeroed record.
- **The score loop** over live cities of the active map within the count word: on land a city must share the unit's
  tile's landmass. Each city is scored as a **value** (strictly greatest wins, init 0, so a zero-value city never
  wins): the diamond distance to the home city (`0x566dad`) times the two cities' cached trade (`route_trade`
  `+0x20`, the delivery formula's trade term) over 24; an own city halves; a foreign city scales by
  `(200 − attitude)/100` (the attitude `0x4546ae(me, c)` clamped by `0x566a30` to 0..100, the clamp kept in the
  frame `-0xc8`); a city **in** the home city's established trade routes (`route_count` `+0x3c`, the partner slots
  `+0x46`) halves — the caravan prefers new destinations; the value multiplies by `(5 − route_count[i])/5`; and the
  near-city term: when the nearest city on the unit's landmass (`-0x84`, not the own nearest `-0x3c`) has an owner
  **different** from the candidate's (`0x510d3d` jumps past the division on equal owners), the value divides by 3,
  and by 2 again when that owner is human (the `1 << owner` bit of `0x60765b`).
- **The mission**: `0x505b1f(unit, 0x63, x, y)` — the establish-trade-route mission — to the best city (tail
  `51b22e`, 797 contexts; the engine applies the go-to orders; the byte `+0xe = 0x63` the routine also writes is not
  modelled). Without a winner the record byte `+0x12` names the assigned mission city: its landmass equal to the
  unit's → the same mission heads there (tail `51b229`, 342 contexts); 255 none or a landmass mismatch → the rest of
  the unit AI (tail `510ee4`, 89 contexts).
- The section's **ocean branch** (the disembark ring `0x510793`..`0x51099c`: the best of the eight neighbours that
  are on-map land the type may stand on (`0x57073a`) whose landmass holds own cities
  (`0x5f7170 + 3348*me + lm`), scored by the per-civ city counts `0x5f6f70 + 3348*civ + lm` — own civ `(c+1)>>1`,
  others double — mission byte `+0xe = 0x74`, answer `-0xc4 = j`, tail `51b238`) is decoded and **not ported**: the
  probe's mover never sits on ocean (0 ring entries in the 2,000 contexts) and its per-civ tables stay zero, so the
  branch never fires and falls through to the land path, which the port runs unconditionally.
- Two candidate mutations proved equivalent and are not in the list: the diamond distance is symmetric in its
  arguments, and a partner-bound off-by-one only ever reads the slot-0/dead partner. **39 breakages**
  ([`mutations/ai-caravan.json`](mutations/ai-caravan.json)) are killed; no survivors.

## The rest block's head and the role-5 founder (the first sub-slice)

The unit AI's dispatch continues past the role-7 section into **the rest block** (`0x510ee4`..`0x512067`, a
multi-role dispatch with role gates 5/2/1/0 and the tail pads `0x51b20b`..`0x51b224`/`0x51b2ba`). Its first
sub-slice — the head and the role-5 turn-1 founder branch (`0x510ee4`..`0x5110ce`) — is executed by
[`tools/ai_rest_check.py`](../../tools/ai_rest_check.py) from a sentinel frame (the role, the unit, the owner, the
tile, the landmass `-0xfc`, the nearest city's distance `-0x178` and its landmass-like `-0x100`), stopping at the
founder's exit `0x51b224` and the shared continuation `0x5110d3`, with the founding `0x4a3201` stubbed and reported
and the plan-slot consumer `0x4792e5` native — 2,000 contexts over the pillage probe's maps
([`ai-rest.json`](ai-rest.json), [`ai-rest-vectors.txt`](ai-rest-vectors.txt)). Ported as
`engine::ai_rest::rest_head` with the replay test `native_rest_head_vectors`; **not wired**. Findings:

- **The head** (runs for every role): `-0x150` = (role == 5), `-0x154` = (the type's role byte
  `0x5f4712 + 40*type` == 5), and the tile value `-0x34` — the quality `0x5703be` (the claim bits `0x57024c`, else
  the fertility `0x570390` **when it is not 0** raised to at least 8; a zero fertility answers 0), clamped to 8
  when the nearest city is within 3 on the unit's landmass, zeroed by an ocean tile (`0x57012c`) or a polluted
  flag byte (`0x570f15 & 0x82 == 0x80`, the engine's `polluted()`).
- **The role-5 founder**: after the plan-slot consumer `0x4792e5(me, 5, x, y, 0)` — the civ's 16 AI plan slots
  (role byte `0x5f7538 + 3348*civ + 8*i`, words `0x5f7532`/`0x5f7534` its x/y), a role-5 slot within the distance
  bound has its role byte cleared to `0xff`; **not modelled** (planner state, zeroed in the harness, the answer
  discarded) — the unit founds `0x4a3201(unit, -1, 0)` (the founding helper `0x432810`; reported) only when the
  civ's city-count word `0x5f6910` is 0, the turn `0x607648` is 1, the unit stands exactly on its leader's preset
  (`0x5d1508`/`0x5d1538` at the leader id `0x5f68ae`, read as a **signed word**) and the tile value is at least 8
  (tail `51b224`; 103 contexts). Every other path — including the dead pad `0x51b0bb` — falls to the shared
  continuation `0x5110d3` (1,897 contexts).
- The harness's tile byte `+2` (the claim bits) and the fertility nibble are zero except where the probe seeds
  them; the vectors carry the mover's fertility as a unit field, so the replay rebuilds the quality exactly.
- **20 breakages** ([`mutations/ai-rest.json`](mutations/ai-rest.json)) are killed; no survivors. The next
  sub-slice is the shared path from `0x5110d3` (the `-0x5c` search loop), then the role-2/1/0 gates.

## The rest block's shared site-search path (the second sub-slice)

The shared path from `0x5110d3` to the exits `0x51b21f`/`0x51b215`/`0x51b21a`/`0x511491` is executed by
[`tools/ai_rest_site_check.py`](../../tools/ai_rest_site_check.py) from a sentinel frame (the role `-0xe0`, the
role-5 flag `-0x150`, the type-role-5 flag `-0x154`, the busy flag `-0x128`, the head's tile value `-0x34`, the
nearest city `-0x84`, its distance `-0x178`, the busy-city flag `-0x158`, the tile, the landmass `-0xfc`), stopping
at the four exits, with the founding `0x4a3201` and the plan-slot writer `0x479afc` stubbed and reported, the hut
test `0x57093f` stubbed with a per-case answer, and `0x505b1f` native — 2,000 contexts over the pillage probe's
maps ([`ai-rest-site.json`](ai-rest-site.json), [`ai-rest-site-vectors.txt`](ai-rest-site-vectors.txt)). Ported as
`engine::ai_rest::rest_site_search` with the replay test `native_rest_site_vectors`; **not wired**. Findings:

- The gates: a zero head value, or role ≥ 2 without a Settlers-role type (`-0x154`), or the busy flag, all fall
  through (`511491`); the nearest city is recorded into `-0x134` first.
- **The ring search** over the static offset tables `0x5d1620` (dx) / `0x5d1650` (dy) — 20 entries for role 5, 8
  otherwise (the first eight are the standard directions; the twelve more reach distance 3) — keeps land neighbours
  the type may stand on (`0x57073a`) on the frame's landmass (`-0xfc`, not the tile's own — the probes seed it
  independently), scores each by `0x5703be` and **replaces the head's tile value with the highest quality**
  (`-0x34`/`-0xc4`, strictly greater). The counter `-0x5c` ends at the bound (the exit test runs after the
  increment).
- **A hut neighbour** (`0x57093f`) takes a role < 2 unit at once when the direction is under 8: the record orders
  byte `+0xe` becomes `0x55`, tail `51b21f` (86 contexts).
- After the loop a value under 8 or the busy-city flag `-0x158` falls through; then, when `15 − nearest distance`
  exceeds the value: a role-5 unit with **no** direction skips the wait when the land-count byte
  `0x5f6e70 + 3348*me + landmass` is 0, otherwise increments the record's wait counter `+0x10` and keeps waiting
  while it stays at most 4.
- **The end block**: role 5 with no direction founds `0x4a3201(unit, -1, 0)` (tail `51b21a`, 190 contexts); role 5
  with a direction writes orders `0x32` and takes the short hop under direction 8 (tail `51b215`, 13 contexts) or
  issues `0x505b1f(unit, 0x32, x, y)` (the fall-through; the engine applies the go-to orders); a non-role-5 unit
  with a direction under 8 writes a role-5 plan slot at the site (`0x479afc(me, x, y, ..., 5, 2)` — the writer
  counterpart of the consumer `0x4792e5`, find-or-write in the civ's 16-slot table — reported, 9 contexts).
- The vectors carry `improvements, owner, fertility` per tile (the ring's quality reads the fertility nibble), the
  mover's wait counter, the land-count byte and a stubbed hut answer; the world wraps east-west (`game_flags` 0),
  so the ring's x wrap is exercised by edge-column units. **24 breakages**
  ([`mutations/ai-rest-site.json`](mutations/ai-rest-site.json)) are killed; no survivors. The next sub-slice is
  the role-5 section from `0x511491` (the `[0x607658]` mode byte and the nearest city's owner), then the
  role-2/1/0 gates.

## The rest block's role-5 city-founder branch (the third sub-slice)

The role-5 branch from `0x511491` to the exits `0x51b210`/`0x5115e7` is executed by
[`tools/ai_rest_founder_check.py`](../../tools/ai_rest_founder_check.py) from a sentinel frame (the role-5 flag
`-0x150`, the nearest city `-0x84`, its distance `-0x178`, the busy-city flag `-0x158`), stopping at the founding
exit and the fall-through, with the founding `0x4a3201` stubbed and reported — 2,000 contexts over the pillage
probe's maps ([`ai-rest-founder.json`](ai-rest-founder.json),
[`ai-rest-founder-vectors.txt`](ai-rest-founder-vectors.txt)). Ported as `engine::ai_rest::rest_city_founder` with
the replay test `native_rest_founder_vectors`; **not wired**. Findings:

- A role-5 unit on difficulty above 0 (`0x607658`) whose nearest city is **human-owned** (the `1 << owner` bit of
  `0x60765b`), more than one tile away and clear of the busy-city flag `-0x158`, whose owner's rates byte
  `0x5f68b8 + 3348*owner` exceeds the unit's own civ's, and standing on ground worth at least 9 (`0x570390`,
  zeroed by a polluted flag byte) with `14 - distance <= value`, founds a city (`0x4a3201(unit, -1, 0)` —
  reported, tail `51b210`, 22 contexts); everything else falls through (`5115e7`, 1,978 contexts).
- The harness's unwritten city slots read as zeroed records (owner 0) — the vectors carry the **effective** owner
  byte read from the record, not the case's city list. **19 breakages**
  ([`mutations/ai-rest-founder.json`](mutations/ai-rest-founder.json)) are killed; no survivors (a candidate rates
  mutation proved equivalent: adding one to every rates byte cannot change which is higher). The next sub-slice is
  the non-role-5 continuation from `0x5115e7` (the type flag `0x5f4705 & 1` test), then the role-2/1/0 gates.




## The rest block's paradrop continuation (a second verification; no new kernel)

The non-role-5 continuation from `0x5115e7` is executed by
[`tools/ai_rest_drop_check.py`](../../tools/ai_rest_drop_check.py) from a sentinel frame (the unit `-0x168`,
the owner `-0x180`, the tile `-0xd0`/`-0xe4`, the own nearest city's distance `-0x38`), stopping at the five
exits `51b2ba` (the drop, a bare `ret` that ends the unit AI; 119 contexts, the drop `0x4a9014` stubbed and
reported), `511ab1` (the city list exhausted or a standing mission; 255), `511ae4` (the own-city distance
`!= 0`; 1,130) and `511bc6` (the type-flag dword bit 8 clear; 496) — 2,000 contexts
([`ai-rest-drop.json`](ai-rest-drop.json), [`ai-rest-drop-vectors.txt`](ai-rest-drop-vectors.txt)).

**This block is the one [`tools/ai_paradrop_check.py`](../../tools/ai_paradrop_check.py) already probes (the
seventh slice of #564) and `engine::airdrop::ai_landing` already ports and verifies — no second kernel is
built.** This probe is an independent second verification from the rest path's frame; its decode was
corrected four times by its own vectors (the own-city distance gate is `!= 0`, so the paradrop runs for
units *in* their own city; the city loop targets **foreign, at-war** cities; the ring tables' runtime
entries 8/9 are `(0, 0)` — the city tile itself, with the `j == 8` +500 dropping onto the emptied city; the
tile owner is the unit-based `0x57054f`) and then matched the shipped decode throughout, including the
score: +500 for `j == 8`, +50 for a fortress-alone flag byte (`& 0x42 == 0x40`), three times the terrain
defence byte `0x5d11f1 + terrain*24` (the runtime table `[2,2,2,3,4,6,2,2,3,3,2,0,0,0,0,0]`), plus the
distance `0x566c40` from the unit — strictly greater wins. Harness note: this probe's base setup leaves the
landing table `0x66f8c6` zeroed, so `0x57073a` refuses nothing here and ocean-terrain ring tiles are
scored — unlike a real game, where the table holds `-2` at ocean; the real-game landing semantics live in
ai_paradrop_check's vectors. A first Rust kernel draft replayed most frames but diverged on the ring's
score bookkeeping and was **dropped, not committed** (the evidence rule). The unit-AI wiring stays behind
the complete playable clients. Process lesson relearned (the step-73 rule): grep the engine and `tools/`
for a routine's address before sizing a slice.

## The rest block's Partisan rest gate

The gate from `0x511bc6` to the join `0x511e58` is executed by
[`tools/ai_rest_partisan_check.py`](../../tools/ai_rest_partisan_check.py) from a sentinel frame (the unit's
type `-0x104`, the unit `-0x168`, the owner `-0x180`, the busy-city flag `-0x158`, the fortress mark `-0xb8`,
the nearest city `-0x84`, the own nearest city `-0x3c`, the tile `-0xd0`/`-0xe4`, the landmass `-0xfc`),
stopping at the join — every path of the block reaches it — with nothing stubbed; the landmass `0x5701d1` and
the diamond distance `0x566dad` run native. 2,000 contexts over the pillage probe's map
([`ai-rest-partisan.json`](ai-rest-partisan.json),
[`ai-rest-partisan-vectors.txt`](ai-rest-partisan-vectors.txt)). Ported as
`engine::ai_rest::rest_partisan_gate` with the replay test `native_rest_partisan_vectors`; **not wired**.
Findings:

- Only a Partisan (the type local `-0x104` = 9) with the record byte `+0xa` clear enters; every other unit
  joins at `0x511e58` unwritten (the vectors caught the first draft running the city scan for all types).
- The record's wait counter `+0xf` (`0x607c67`): busy decrements it when nonzero, an unbusy unit increments
  it below 15; once it reaches 10 the fortress mark `-0xb8` (the prologue's `0x570f15(tile) & 0x42 == 0x40`)
  is cleared — the Partisan stops waiting.
- While the mark stands the scan runs: the nearest live city of the active map on the tile's landmass
  except the nearest city (`-0x84`), the smallest diamond distance `0x566dad` to the unit's tile wins
  (9999 init; on a tie the unit's own civ's city wins), tracked in `-0x34`/`-0x160` (9999/-1 init, the loop
  counter `-0x134` increment-before-test). At the tail, when the own nearest city `-0x3c` differs from the
  nearest city: a found city of ANOTHER civ — or no city at all — clears `-0xb8` (the Partisan leaves the
  rest block to act); a found own city keeps the mark. The rest block continues at `0x511e58` with the
  claim block (the next uncovered stretch).
- The harness's landmass labeling is one land landmass (1) and ocean (2) — the replay build derives it from
  the terrain exactly as the founder build does; the vectors seed `-0xfc` = 2 in 403 contexts to exercise
  the landmass refusal. **25 breakages**
  ([`mutations/ai-rest-partisan.json`](mutations/ai-rest-partisan.json)) are killed; no survivors (the
  loop's counter init write is always overwritten by the first iteration — the bound `max(1, ..)` never
  yields 0 — so an init mutation would be unobservable and is not in the list).

## The rest block's foreign-claim rest exception

The block from `0x511e58` to the fall-through `0x511f4c` is executed by
[`tools/ai_rest_claim_check.py`](../../tools/ai_rest_claim_check.py) from a sentinel frame (the fortress mark
`-0xb8`, the tile `-0xd0`/`-0xe4`, the owner `-0x180`, the own nearest city's distance `-0x38`), stopping at
the rest block's leave `0x512067` (1,274 contexts) or the gates `0x511f4c` (726) — nothing stubbed, the
claim accessor `0x57024c` runs native; 2,000 contexts
([`ai-rest-claim.json`](ai-rest-claim.json), [`ai-rest-claim-vectors.txt`](ai-rest-claim-vectors.txt)).
Ported as `engine::ai_rest::rest_claim_exception` with the replay test `native_rest_claim_vectors`; **not
wired**. Findings:

- While the fortress mark stands, the tile's claim (`0x57024c`, byte +2 >> 5) is read into `-0xc8`; an
  unclaimed tile or the unit's own claim leaves the rest block.
- A foreign claim with the treaty word's `0x4` bit set toward the claimant stops the resting only when the
  claimant's reputation byte `0x5f68c6 + 3348*claim` minus the signed pair-counter byte is at most 6, and
  even then an alliance (`0x8`) or being 3+ tiles from the own nearest city keeps the unit resting; the
  vectors caught the counter read's layout (`0x5f68f0 + 3348*me + claim`, a byte-stride row of one counter
  per pair civ — a first write used `claim*4` and diverged). The counter table is not world state in the
  engine; the kernel takes the byte as an input (`ClaimInputs::pair_counter`), the reputation comes from
  `ai_state.reputation`. **18 breakages** ([`mutations/ai-rest-claim.json`](mutations/ai-rest-claim.json))
  are killed; no survivors. The rest block's next uncovered stretch is the gates from `0x511f4c`.

## The rest block's settle/gates tail

The stretch from `0x511f4c` to the rest block's end `0x512067` is executed by
[`tools/ai_rest_gates_check.py`](../../tools/ai_rest_gates_check.py) from a sentinel frame (the settle flag
`-0xe0`, the busy-city flag `-0x158`, the unit `-0x168`, the flag `-0x8c` seeded 0 as the unit AI's first
instruction `0x50ee80` initializes it), stopping at the settle exit `0x51b1fc` (648 contexts), the wake
exit `0x51b1f7` (386) and the rest block's leave `0x512067` (966) — the stack walkers `0x56b92f` (role-1
units of the stack) and `0x56b64b(unit, 2)` (the stack size) run native over placement-linked stacks;
2,000 contexts ([`ai-rest-gates.json`](ai-rest-gates.json),
[`ai-rest-gates-vectors.txt`](ai-rest-gates-vectors.txt)). Ported as `engine::ai_rest::rest_block_gates`
with the replay test `native_rest_gates_vectors`; **not wired**. Findings:

- `-0xe0 == 1` settles the unit: when the stack holds more than one role-1 unit AND the orders byte is a
  running go-to (`0xc`) the rest block just ends; otherwise the record's mission byte `+0xe` becomes
  `0x46`, `-0x8c` is set and the unit AI ends at `0x51b1fc`. The engine does not host the mission byte —
  the write is reported (`RestGates::hold_write`), like the partisan gate's counter.
- `-0xe0` other than 0/1 ends the rest block unwritten.
- With `-0xe0 == 0`: a busy unit sets `-0x8c`; a LONE unit (stack size == 1) whose type's until-advance
  byte (`0x5f4708 + 40*type`, signed, `nil`/`no` negative) names an advance that anyone knows (the
  knowers mask `0x6076d2 + advance`, modeled from the engine's per-civ tech bits) also sets `-0x8c`;
  `-0x8c != 0` ends the unit AI at `0x51b1f7`, else the rest block ends at `0x512067`. The vectors caught
  the sentinel leak: an unseeded `-0x8c` (sentinel, nonzero) routes to the wake exit — the probe seeds
  the real initial 0. The until advance maps through `Rules::unit_until_raw`/`advance_slot` (`nil` -1,
  `no` -2, a three-row `@CIVILIZE` fixture's comments name advances 0..2). **19 breakages**
  ([`mutations/ai-rest-gates.json`](mutations/ai-rest-gates.json)) are killed; one documented survivor
  ([`mutations/ai-rest-gates-survivors.json`](mutations/ai-rest-gates-survivors.json)): the stack-walk
  mode (2, the count) read as mode 3 (the attack sum) is equivalent while the rules give every type
  attack 1. **The rest block `0x510ee4..0x512067` is now covered end to end** (head, site search, role-5
  founder, paradrop via `ai_landing`, Partisan gate, claim exception, gates tail); the unit AI continues
  at the healing block `0x512067`.

## The healing/defence block

The stretch from `0x512067` to the next block's entry `0x5125a8` is executed by
[`tools/ai_rest_heal_check.py`](../../tools/ai_rest_heal_check.py) from a sentinel frame (the own-nearest
city distance `-0x38`, the effective role `-0xe0`, the own nearest city `-0x3c`, the landmass counter
`-0xf4`, the type-role-5 flag `-0x154`, the leftover flags `-0x44`/`-0x8c`/`-0x12c`, the unit
`-0x168`/owner `-0x180` and its tile `-0xd0`/`-0xe4`), stopping at the shared tails `0x51b1de` (874
contexts), `0x51b1e3` (198), `0x51b1d9` (529) or the next block `0x5125a8` (399) — the AI note
`0x4796d0` is stubbed and recorded; every other callee runs natively (`0x56b92f`, `0x56b64b`, `0x56b1d3`,
`0x43002e`, `0x53fa30` with its `0x53f67a`/`0x568d3e`/`0x568d14`/`0x444a61` helpers, the stack walkers).
The world holds the probe's types, cities, stacks placed with the original `0x569856` (their positions
read from the original links), tile flags/terrain/river bits, the mover's diplomacy row, wonder 6 and the
rules' terrain defence column; game flag `0x10` (persistent damage) is set as in every real game. 2,000
contexts ([`ai-rest-heal.json`](ai-rest-heal.json), [`ai-rest-heal-vectors.txt`](ai-rest-heal-vectors.txt)).
Ported as `engine::ai_rest::rest_heal_defence` with the replay test `native_rest_heal_vectors`; **not
wired**. Findings:

- The handoff's first reading of `-0x38` was reversed: a unit **away** from its own nearest city
  (`-0x38 != 0`) jumps straight to the action block `0x512478`; the unit **in** its own nearest city
  (`-0x38 == 0`) counts the role-1 units of its stack (`-0xac = 0x56b92f(unit, 1)`). A role-1 unit with
  more than one such unit, or the role-4 unit (`-0xe0 == 4`, a third settle value), enters the garrison
  computation; other roles branch at `0x51221f`/`0x5123f8`.
- `0x56b1d3` was already ported as `unit_ai::adjacent_enemy` (the grep rule again): it clears `0x6673f4`
  then returns a neighbour owner on the same terrain kind that is not allied (`diplomacy & 8 == 0`); the
  original returns a boolean while the global keeps the owner. Nonzero picks divisor 3, zero picks 4; a
  Palace (`0x43002e(own, 1)`) decrements it, otherwise `-0xf4 == 5` increments it. The requested garrison
  `-0x11c` is the signed city size byte over the divisor plus 1. A Palace then raises `-0xc8` through
  1/2/3/4 by size >= 4, civ city count (`0x5f6910`) >= 8 and >= 12, and takes `max(-0xc8, -0x11c)`. The
  0x43002e record reads hit zeroed slots in the harness; the engine's `has_building` matches.
- A role-1 stack with one role-1 unit flags `-0x44`. With more, the first defender choice
  `0x53fa30(unit, -1)` writes `-0x98`; equality with the unit, a request above the count (with the AI
  note `0x4796d0(me, x, y, 1, 3, map)`) or a request at/above it flags `-0x44`. Below it, the unit's
  orders are temporarily 2, the choice runs again, and **the second answer stays in `eax` only — `-0x98`
  keeps the first answer** (the vectors caught the first draft overwriting the frame local). The
  defender choice rates each same-owner stack unit by `0x53f67a(unit, 0, -1)` (terrain factor, fortified
  orders, fortress, City Walls improvement 8 or wonder 6, veteran bit `0x2000`), scales by persistent
  damage (`0x568d3e` remaining over `0x568d14` max when game flag `0x10` is set), adds +1 for the
  pikemen and AEGIS flags, halves a sea unit in a city for the `-1` argument and lets the last tie win;
  land units on ocean are skipped. If the re-chosen unit is the mover, the mode-4 non-head role-1 count
  versus the request flags `-0x44`; otherwise (or when mode 4 exceeds the request) orders are restored
  and `(turn + slot) & 7 == 0` clears old orders 1/2/3 to `0xff`.
- The non-role-1 branch notes the AI (`...:1:5:0`) for a lone unit and flags `-0x44` unless the
  type-role-5 flag is set with no adjacent foreign unit. The action block (`-0x44 != 0`) takes the
  type's defence byte, doubles it for City Walls in the own nearest city or else raises it by 3/2 when
  unit word `+6` bit `0x100` is set; attack below defence writes the mission byte `0x46` (reported, not
  hosted), sets home to the own city slot, clears `-0x12c` and sets `-0xc4 = 8` (tail `0x51b1de`);
  attack at/above defence sets `-0x8c = 1` (tail `0x51b1e3`). With `-0x44` clear, `-0x12c != 0` sets
  `-0x8c = 1`; a nonzero `-0x8c` leaves at `0x51b1d9`, else `0x5125a8`.
- The original city lookup behind `0x53fa30` (`0x42fe9b`) needs the tile byte `+1` city flag
  (`& 0xc2 == 2`) and an owner nibble other than `0xf` (`0x57042e`/`0x570169`), which the engine's
  `city_at` does not check; the kernel adds `original_city_at` for the defence rating and the
  sea-in-city halving. The vectors include targeted contexts for that halving, the fortify rematch and
  the mode-4 request boundary, and the periodic orders-3 clear. **45 breakages**
  ([`mutations/ai-rest-heal.json`](mutations/ai-rest-heal.json)) are killed; no survivors. **Not
  wired.** Open: the unit AI continues at `0x5125a8` (the domain-2 branch; the ferrying entries
  `0x513464`/`0x514344`), then the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying
  (#114).

## The sea-domain stack pass

The stretch from `0x5125a8` to the role dispatch `0x5127c8` is executed by
[`tools/ai_ferry_stack_check.py`](../../tools/ai_ferry_stack_check.py) from a sentinel frame (the domain
`-0x144`, the unit `-0x168`, owner `-0x180`, tile `-0xd0`/`-0xe4`, own nearest city `-0x3c`, requested
garrison `-0x11c`, own-city distance `-0x38`, landmass counter `-0xf4` and effective role `-0xe0`),
stopping at `0x515af3` (not a sea unit, 697 contexts), `0x5127d5` (role 4, 316) or `0x514344` (other
roles, 987) — the plan-slot consumer `0x4792e5` is stubbed and its calls recorded; the stack walkers
`0x56909a`/`0x568fdf` run natively. The worlds hold placement-linked stacks, foreign units on the same
tile and the vector's type domains/roles. 2,000 contexts ([`ai-ferry-stack.json`](ai-ferry-stack.json),
[`ai-ferry-stack-vectors.txt`](ai-ferry-stack-vectors.txt)). Ported as `engine::ai_ferry::sea_stack_pass`
with the replay test `native_ferry_stack_vectors`; **not wired**. Findings:

- A domain-2 unit walks its same-owner stack from the head; only land types (`+9 == 0`) are processed.
  A land mate with orders `2` counts as assigned when the unit stands in its own city (`-0x38 == 0`);
  once the assigned count passes the request `-0x11c` and the counter `-0xf4 == 4` or nothing has been
  cleared yet (`-0x30 == 0`), its orders become `0xff`, its type role joins the mask `-8` and the cleared
  count rises.
- Every other land mate of role 1 while the assigned count is below the request takes orders `1`; every
  other land mate (or a role-1 mate at/above the request) is cleared to `0xff`, with the same role
  bit/count update. The unit slot is restored (`-0x168 = -0x94`).
- A role-2 unit calls `0x4792e5(me, 2, x, y, 0)` and `0x4792e5(me, 0x12, x, y, 0)` (reported, not
  modelled); role 4 leaves at `0x5127d5`, every other role at `0x514344`. **33 breakages**
  ([`mutations/ai-ferry-stack.json`](mutations/ai-ferry-stack.json)) are killed; no survivors. **Not
  wired.** Open: the role-4 prelude `0x5127d5`..`0x512950`, the port-search continuation
  `0x512dba`..`0x513464`, the entries `0x513464`/`0x514344`, the settler section `0x516a4b`.., the air
  section `0x50d562`, AI ferrying (#114).

## The role-4 prelude

The stretch from `0x5127d5` to the port-search entry `0x512950` or its skip exit `0x513464` is executed
by [`tools/ai_ferry_role4_check.py`](../../tools/ai_ferry_role4_check.py) from a sentinel frame (nearest
city distance `-0x178`, unit `-0x168`, stack-pass mask `-8` and cleared count `-0x30`, part-B hold flag
`-0x1c`, tile `-0xd0`/`-0xe4`, owner `-0x180`), stopping at `0x513464` (1,450 contexts) or `0x512950`
(550). Nothing is stubbed; the type hold byte and the unit record bytes `+0xf`/`+0x11` are read
directly. 2,000 contexts ([`ai-ferry-role4.json`](ai-ferry-role4.json),
[`ai-ferry-role4-vectors.txt`](ai-ferry-role4-vectors.txt)). Ported as
`engine::ai_ferry::role4_prelude` with the replay test `native_ferry_role4_vectors`; **not wired**.
Findings:

- At nearest-city distance 0 a negative unit byte `+0xf` (`Unit::work`) becomes `turn & 7`. `-0xa4` is
  1 when the mask `-8` with bit `0x80` cleared equals `0x20` and the type's signed hold byte exceeds the
  cleared count; `-0xc8` is 1 when the exact mask is `0x20` and the unit's orders byte is not `0x0c`;
  `-0xc0` starts at `-0x1c == 0`. A nonzero `-0x1c` leaves at `0x513464`.
- Otherwise `-0x190` is 1 when the nearest city is not at distance 0 and `-0xc8` is clear, else
  `min(hold, 3)`; when `-0x190` exceeds the cleared count or `-0xa4` is set, `-0xc0 = -0xa4` and the
  block continues at `0x512950`, else it leaves at `0x513464`. **25 breakages**
  ([`mutations/ai-ferry-role4.json`](mutations/ai-ferry-role4.json)) are killed; no survivors. **Not
  wired.** Open: the port-search continuation `0x512dba`..`0x513464`, the entries
  `0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying
  (#114).

## The role-4 ferry continuation

The stretch from `0x512dba` to `0x513464` (the successor of the port search) is executed by
[`tools/ai_ferry_role4b_check.py`](../../tools/ai_ferry_role4b_check.py) from a sentinel frame with the
port-search locals (best `-0x34`, selected city `-0x160`, its counter `-0x28`, allow flag `-0x140`,
candidate flag `-0xd8`), the stack-pass mask `-8` and cleared count `-0x30`, nearest city distance
`-0x178`, unit `-0x168`, own city `-0x3c`, own distance `-0x38`, landmass `-0xfc`, civ counter `-0xf4`,
owner `-0x180` and destination words `+0x14`/`+0x16`; the AI note `0x4796d0` and uniform draw
`0x554aa0(0, 3)` are stubbed and recorded; `0x5691ed`, `0x56b92f` and `0x50cd73` run natively over the
unit stacks and the per-civ/landmass tables (`0x5f6a70` want, `0x5f7070` allow, `0x5f7170` boost,
`0x5f6e70` cities). Stops: `0x513464` (1,791 contexts) or `0x51b1d4` (209); 3,284 notes. 2,000 contexts
([`ai-ferry-role4b.json`](ai-ferry-role4b.json), [`ai-ferry-role4b-vectors.txt`](ai-ferry-role4b-vectors.txt)).
Ported as `engine::ai_ferry::role4_continuation` with the replay test `native_ferry_role4b_vectors`; **not
wired**. Findings:

- At nearest-city distance 0 a parity test of unit byte `+0xf` against `(turn - 1) & 3` raises the best
  score to 1000 unless the mask has bit `0x20` set, is not exactly `0x20`, and the type's signed hold
  byte is at most the cleared count (the vectors caught the first draft inverting the hold comparison).
- The score multiplier `-0x6c` is 4 when the selected city's counter `-0x28` is 4, else 2. When
  `3 * mult > best`, the unit's byte `+0xf` becomes `0xff - (selected & 0x3f)`, the selected city's flags
  gain `0x600`, and notes fire at the unit's destination words by the counter and destination role-5
  count (the count-0 pair kinds 5 and 0x15 with `mult`/`mult-1`, kinds 1/0 unless the counter is 1/0,
  kind 6 for counter 4 or 5, and always kind 7 with value 2); the stub leaves at `0x513464`.
- Otherwise the own distance must be 0, the unit's stack must hold fewer than two role-4 units, the draw
  must be nonzero or the best score 1000, and the boost table's `0x10` bit must be clear. `-0xd8` is
  written to 1 when the want word is at least the landmass city weight (`0x50cd73`) or the civ counter is
  4; the allow table's nonzero value overwrites `-0x140` to 1; both zero exits at `0x513464`. The own
  city slot goes to `-0x134`, its flags gain `0x600`, and when `-0xd8` is nonzero notes fire for the own
  city's tile (head role-5 count, counter checks 5/0x15/1/0, and kind 6 at the destination words for
  counter 4/5); kind 7 with value 2 always fires at the own city, then `-0xc4 = 8` leaves at `0x51b1d4`.
  **54 breakages** ([`mutations/ai-ferry-role4b.json`](mutations/ai-ferry-role4b.json)) are killed; no
  survivors. A few contexts use 33–36 live cities so the selected slot has bit 5 set (`& 0x3f` vs
  `& 0x1f` is observable). **Not wired.** Open: the entries `0x513464`/`0x514344`, the settler section
  `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

## The ferry entry prelude

The stretch from `0x513464` to the ring search entry `0x5135f7` (or the next entry `0x514344`) is
executed by [`tools/ai_ferry_entry_check.py`](../../tools/ai_ferry_entry_check.py) from a sentinel frame
(own-city distance `-0x38`, unit `-0x168`, flag `-0xc0`, nearest city distance `-0x178`, flag `-0x90`,
hold flag `-0x1c`, landmass `-0xfc`), stopping at `0x5135f7` (1,561 contexts) or `0x514344` (439).
Nothing is stubbed: the stack walkers, `0x569c88` (stack-head reorder), `0x42fe9b` and the `0x4358f8`
water test run natively. The worlds hold placement-linked stacks, original map tiles (improvements,
owner, terrain, landmass), cities with flags, type roles and the mover's mission/orders/destination
words. 2,000 contexts ([`ai-ferry-entry.json`](ai-ferry-entry.json),
[`ai-ferry-entry-vectors.txt`](ai-ferry-entry-vectors.txt)). Ported as `engine::ai_ferry::ferry_entry`
with the replay test `native_ferry_entry_vectors`; **not wired**. Findings:

- A unit in its own nearest city (`-0x38 == 0`) walks its stack; the first role-5 unit calls
  `0x569c88(unit, 1)` — the unlink-and-place at the same tile, modelled as moving it to the head of its
  same-owner stack — and the walk stops with that slot left in `-0xc8`; with no role-5 unit the walk
  ends with `-0xc8 = -1`.
- A nonzero `-0xc0` is cleared (`-0xc0 = 0`, written to the frame) when the mover's mission byte `+0xe`
  is `0x41`, its orders byte `+0x11` is `0x0c`, nearest-city distance `-0x178 != 0`, the city at its
  destination words `+0x14`/`+0x16` (`0x42fe9b`, whose slot is written to `-0x134` even when `-1`) has
  flags `0x80`, `0x4358f8(city, -0xfc)` says the city touches the unit's water body, and `turn & 0xf !=
  0`. The block continues at `0x5135f7` when the final `-0xc0`, `-0x90` or `-0x1c` is nonzero, else
  leaves at `0x514344`. **27 breakages** ([`mutations/ai-ferry-entry.json`](mutations/ai-ferry-entry.json))
  are killed; no survivors. **Not wired.** Open: the ring search and actions `0x5135f7`..`0x514287`, the
  entry `0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

## The ferry city picker

The stretch from `0x514344` to `0x51469d` is executed by
[`tools/ai_ferry_city_check.py`](../../tools/ai_ferry_city_check.py) from a sentinel frame (hold flag
`-0x1c`, role `-0xe0`, busy flag `-0x158`, unit `-0x168`, mask `-8`, owner `-0x180`, own distance
`-0x38`, own city `-0x3c`, landmass `-0xfc`, tile x/y `-0xd0`/`-0xe4`), stopping at `0x51b1c0` (249
contexts), `0x515af3` (94) or `0x51469d` (1,657). Nothing is stubbed: the city/water/distance/owner
accessors, `0x505b1f` and the AI-slot lookup `0x479509` run natively over the vector's map, cities,
units, counters table (`0x5f7270`) and 48-entry AI slot table (`0x5f73b2` + 8 k); 360 `0x505b1f` calls.
2,000 contexts ([`ai-ferry-city.json`](ai-ferry-city.json),
[`ai-ferry-city-vectors.txt`](ai-ferry-city-vectors.txt)). Ported as
`engine::ai_ferry::ferry_city_pick` with the replay test `native_ferry_city_vectors`; **not wired**.
Findings:

- A nonzero hold flag leaves at `0x51b1c0`; a non-role-4 unit with a nonzero busy flag leaves at
  `0x515af3`. Running go-to orders (`0x0c`), a mask without bits 0/1, or a zero type hold byte leaves at
  `0x51469d` without writes.
- The city table is walked over `0x607668` slots: live cities of map 0 of the owner pass the counter
  `0x5f7270[me][landmass] == 1` (`0x5701d1`), then share water with the own city at own distance 0
  (`0x435ca5`) or touch the unit's water body otherwise (`0x4358f8`). The score is the diamond distance
  `0x566dad`; a tile without a unit (`0x57054f < 0`) halves it, otherwise the AI-slot lookup
  `0x479509(me, x, y, map, 1)` subtracts a third when nonzero. Each strictly lower score gives the unit
  `0x505b1f(unit, 0x41, x, y)` (orders `0x0c`, destination, mission byte `0x41` reported). The AI-slot
  lookup matches x/y/map/kind over 48 entries and returns the maximum magnitude of the signed value
  bytes, including the byte-width comparison quirk. **36 breakages**
  ([`mutations/ai-ferry-city.json`](mutations/ai-ferry-city.json)) are killed; two documented
  equivalents ([`mutations/ai-ferry-city-survivors.json`](mutations/ai-ferry-city-survivors.json)):
  swapping `cities_share_water`'s arguments (symmetric) and `>` vs `>=` in the AI-slot maximum. **Not
  wired.** Open: the ring search and actions `0x5135f7`..`0x514287`, the rest of `0x514344`..,
  the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

## The war-target city picker

The stretch from `0x51469d` to `0x514a0f` is executed by
[`tools/ai_ferry_war_city_check.py`](../../tools/ai_ferry_war_city_check.py) from a sentinel frame (unit
`-0x168`, mask `-8`, owner `-0x180`, own distance `-0x38`, own city `-0x3c`, landmass `-0xfc`, tile
`-0xd0`/`-0xe4`), stopping at `0x514a0f` (both early gates and the loop end; 2,000 contexts, 762
`0x505b1f` calls). Nothing is stubbed: the city/water/distance/owner accessors and `0x505b1f` run natively
over the vector's map, cities, units, human mask (`0x60765b`) and full 64-word treaty table (`0x5f68c8`).
2,000 contexts ([`ai-ferry-war-city.json`](ai-ferry-war-city.json),
[`ai-ferry-war-city-vectors.txt`](ai-ferry-war-city-vectors.txt)). Ported as
`engine::ai_ferry::ferry_war_city_pick` with the replay test `native_ferry_war_city_vectors`; **not
wired**. Findings:

- Running go-to orders (`0x0c`) or a mask without bits 0/1 exits at `0x514a0f` unwritten. The city loop
  keeps live map-0 cities of ANOTHER owner (`-0x74`) whose `me -> owner` treaty word has war bit `0x2000`,
  whose tile holds no unit (`0x57054f < 0`), and which share water (`0x435ca5` at own distance 0, else
  `0x4358f8`), scoring by the diamond distance `0x566dad`.
- A human civ (`0x60765b` bit, loop 1..7) allied to me (`me -> ally` bit 8) and at war with the city's
  owner (`ally -> owner` bit `0x2000`) halves the score and stops the ally scan (`-0x14c` ends at that
  ally, or 8); a city flag byte `+9` bit `0x08` (dword bit `0x08000000`) doubles it. Each strict
  improvement sets the unit byte `+0xf` to `city slot & 7` and issues `0x505b1f(unit, 0x49, x, y)` (orders
  `0x0c`, destination, reported mission `0x49`). **34 breakages**
  ([`mutations/ai-ferry-war-city.json`](mutations/ai-ferry-war-city.json)) are killed; no survivors. **Not
  wired.** Open: the ring search and actions `0x5135f7`..`0x514287`, the rest of `0x514344`.., the
  settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

## The ferry ring search

The unit AI's ring search, `0x50ee31` from `0x5135f7` to `0x514344` (the tile scan of the transport
section: the eight neighbours of the unit's tile through the offset tables `0x5d1600`/`0x5d1610`, index
`-0x5c`), is executed in five blocks by probes that share
[`tools/ai_ring_common.py`](../../tools/ai_ring_common.py): the 20x20 wrapping world of the earlier AI probes
(a mover with a stack, cities with sizes, flags and trade routes, units of the mover's and other civs in
placement-linked stacks, terrain, landmass and owner nibbles per tile, the landing table `0x66f8c6`, per-type
advanced bytes and roles, treaty words, the human mask), entered at a mid-routine address from a
sentinel-filled frame as part B's probe does. Nothing is stubbed: every callee runs natively; the AI note
`0x4796d0` is the harness's recorded stub, and the spend-all-movement `0x56cddc`, the order issuer `0x505a80`,
the coast direction `0x5057b1` and `0x505b1f` run natively and are logged. The engine port is
[`engine::ai_ferry::ring`](../../crates/engine/src/ai_ferry/ring.rs) (one replay test per block); **not wired**.
The same frame locals are the engine inputs (`-0x84`, `-0x178`, `-0x100`, `-0xd8`, `-0x140`, ...), as in the
earlier blocks; the tables the engine does not model (`0x5f6a70`, `0x5f6e70`, `0x5f7270`, `0x5f7170`,
`0x61bca8`) and three answers of unmodelled routines (`0x45485b` for no holder, `0x568f99`, mission byte
`+0xe`) are inputs read from the vector.

**Low unit slots.** `ai_ring_common.base_case(rng, ..., slot0_rate=r)` puts one unit of a share `r` of the cases in unit slot 0 or 1 (the mover, or the first unit added on an
empty tile); `move_to_low_slot(case, unit, low)` does it for a unit of the probe's choice. The default 0.0 draws no random number, so the committed vectors of every probe
regenerate bit-identically. A probe's vectors hold a unit in a low slot only if the probe turns the option on (or, like `tools/ai_loop_check.py`, places one itself).
Since track B1 every ring and ferry probe turns this on (shares in each report json's `slot0` field). The shared helpers `low_unit`, `stack_mates` and `tally` live in `tools/ai_ring_gate_check.py`. Since track B6 the rest, diplomat, caravan and missile probes do so too (shares in the same field), drawing the slot from a separate random
stream, so their other cases are unchanged.

**Tile gate** `0x513629`..`0x5137ff` ([`tools/ai_ring_gate_check.py`](../../tools/ai_ring_gate_check.py);
[`ai-ring-gate.json`](ai-ring-gate.json), [`ai-ring-gate-vectors.txt`](ai-ring-gate-vectors.txt); stops `5137ff`
1,498 / `514287` 502; replay `native_ring_gate_vectors`; **32 breakages**
([`mutations/ai-ring-gate.json`](mutations/ai-ring-gate.json)) killed): from the loop index `-0x5c` a tile passes
when the wrapped column (`0x566ae2`) and the row are on the map (`0x4030f0`), it is not ocean (`0x57012c`), the
unit's type may stand on it (`0x57073a`: advanced byte bit `0x10`, else the landing table's byte for the
terrain is not -2), no foreign unit holds it (`0x57054f`) and an own stack there is under two units
(`0x5691ed`, `0x56b64b(head, 2)`); `-0x130` is 1 when the nearest city `-0x84` is another civ's with treaty
bit 4 towards the unit's civ and `-0x178 <= 3`. The probe puts the mover at the map's edge in a third of the
contexts (the column wraps, the row does not); `sea.DX[0]/DY[0]` are zeroed so the base harness's destination
marker stays on the map.

**Stack scan** `0x5137ff`..`0x513b77` ([`tools/ai_ring_scan_check.py`](../../tools/ai_ring_scan_check.py);
[`ai-ring-scan.json`](ai-ring-scan.json), [`ai-ring-scan-vectors.txt`](ai-ring-scan-vectors.txt); stops
`513b77` 1,763 / `513629` 237; `native_ring_scan_vectors`; **42 breakages**
([`mutations/ai-ring-scan.json`](mutations/ai-ring-scan.json))): the tile's landmass `-0x174` is read and
`-0xd8`, `-0x140`, `-0xbc` start at 0. With role-mask bit `0x80` and the tile on the nearest city's landmass
`-0x100`, the mover's stack is walked from its head: a role-7 member sets `-0x40` to its home city (byte
`+0x12`, 255 none), the last one winning; else `-0x40` is the civ's own nearest city to the tile (`0x42fffc`),
at least 0. `-0x140` is 1 unless the mission byte is `0x33`, and drops to 0 for a `-0x40` city on that landmass
within 16 steps of the nearest city, for an own nearest city below size 8 or within 16 steps, and for a trade
partner (`+0x3c` count, `+0x46` words). A slot past the city table reads the native table's zeroed record.
Without bit `0x80` a set `-0x130` goes to the next tile. The probe has a boundary scenario (cities 15..17 steps
apart, own nearest city of size 7/8) because only those contexts reach the `16`/`8` comparisons.

**Tile flag** `0x513b77`..`0x513fef` ([`tools/ai_ring_flag_check.py`](../../tools/ai_ring_flag_check.py);
[`ai-ring-flag.json`](ai-ring-flag.json), [`ai-ring-flag-vectors.txt`](ai-ring-flag-vectors.txt); stop `513fef`
2,000, 697 hostile-test calls, 16 mark writes, 225 work-byte writes; `native_ring_flag_vectors`; **56
breakages** ([`mutations/ai-ring-flag.json`](mutations/ai-ring-flag.json))): `-0xd8` (land here) is raised when
the word `0x5f6a70[me][lm]` is below the landmass city weight `0x50cd73` of `0x5f6e70` and the counter
`0x5f7270` is not 4; when there are no cities and the word is below 8; when the counter's bit meets mask bits
0/1 (the shift count is the counter's low five bits); when the nearest city (mask bit 0, another city than the
own, own distance over 10, nearest distance under 4, same landmass) belongs to a human civ at war with this one;
when go-to orders `0x0c` aim at this landmass with a mission other than `0x33` (`-0x16c = 1`); when the health
class `-0xd4` is above 1; and when the tile is a city tile (`0x57042e >= 0`) whose holder is not the unit's civ
and hostile (`0x45485b`; for no holder the routine reads the bytes before the treaty row, so the answer is an
input, logged from the original). Without mask bit `0x20`, with the mark byte `0x5f7170` clear, a landmass
with words or under 50 tiles (`0x61bca8`) clears `-0xd8`, any other is marked (`|= 0x80`, `-0xbc = 1`); with
`-0xa4` set a mark byte with bit 1/4 clears it; `-0x13c` clears it. The unit's byte `+0xf` takes the turn's low
three bits when `-0x16c` is set and (`-0x13c` clear and `-0xd8` clear, else `-0x140` clear). The probe has three
focus scenarios (the war gate, the first three raises, a barbarian city tile) because the survivors of its first
generator sat on those boundaries.

**Actions** `0x513fef`..`0x514287` ([`tools/ai_ring_act_check.py`](../../tools/ai_ring_act_check.py);
[`ai-ring-act.json`](ai-ring-act.json), [`ai-ring-act-vectors.txt`](ai-ring-act-vectors.txt); stops `51b1c5` 926 /
`513629` 686 / `51b1cf` 193 / `51b1ca` 195; `native_ring_act_vectors`; **49 breakages**
([`mutations/ai-ring-act.json`](mutations/ai-ring-act.json))): a wanted tile on a landmass with `0x61bcaa >= 5`
and a row with `1 < y < height - 2` lets a unit with a full move (`0x568f99 >= 0x5f5eb8`, not at distance 0
with `-0xf4 == 1`) take the coast direction `0x5057b1` (`-0xc4`; any but none/8 sets mission `0x62` and leaves
at `0x51b1cf`), else it lands: the AI note `0x4796d0(me, x, y, 2, 5, map)` when the civ's counter is 0, mission
`0x55`, spent movement, orders `0xff`, mask `&= ~0x80` when `-0x140` is clear, `0x505a80(unit, mask, -0xbc)`
clearing the sentried stack mates (orders 3) whose role bit is in the mask, only the first when `-0xbc` is set
(`0x51b1ca`). With `-0x140` set on such a row and no `-0xd8` the same happens with mission `0x75`, mask `0x80`
(`| 2` when `-0x130` is clear), the stack clear before the orders (`0x51b1c5`). Else a turn with the low two
bits clear drops the orders to `0xff` and the scan goes on. The map height `0x6705a2` is the world's (20): the
first probe varied it and so changed what `0x4030f0` accepts, which the engine's coast-direction port does not
share. The landing table is the engine's policy (-2 for ocean only) in this probe.

**Tail** `0x514287`..`0x514344` ([`tools/ai_ring_tail_check.py`](../../tools/ai_ring_tail_check.py);
[`ai-ring-tail.json`](ai-ring-tail.json), [`ai-ring-tail-vectors.txt`](ai-ring-tail-vectors.txt); stop `514344`
2,000, 540 notes; `native_ring_tail_vectors`; **17 breakages**
([`mutations/ai-ring-tail.json`](mutations/ai-ring-tail.json)) killed, plus one documented equivalent):
a unit with moves left at most the move unit and go-to orders tells the AI the midpoint of its tile and
destination (`0x4796d0(me, x, y, 2, 3, map)`), the column reduced by one when odd and increased by one when
the row is odd. The equivalent: masking the note's civ with `0x07` instead of `0x0f` (no civ above 7 exists).

**The whole ring search** `0x5135f7`..`0x514344` ([`tools/ai_ring_check.py`](../../tools/ai_ring_check.py);
[`ai-ring.json`](ai-ring.json), [`ai-ring-vectors.txt`](ai-ring-vectors.txt); stops `514344` 1,275 / `51b1ca` 453 /
`51b1cf` 217 / `51b1c5` 55, 375 notes, 619 contexts that change a mark byte; `native_ring_search_vectors`; **31
breakages** ([`mutations/ai-ring-search.json`](mutations/ai-ring-search.json)) killed, plus one documented
equivalent): the original is entered at `0x5135f7` and run to its exits, with the per-landmass tables given for
landmasses 0..7, and compared with `engine::ai_ferry::ring::ring_search`, which runs the five blocks in order over
the ring and carries the locals that persist across tiles (`-0x16c`, the mark bytes, the unit's orders, byte
`+0xf`, `-0x13c = (mask == 0x80)`). The composition found one bug the block probes had missed: a nearest-city
slot past the city table reads the native table's zeroed record (owner 0), so it can be a hostile city with
treaty bit 4 (the gate used to ignore it; its probe now draws such slots). The probe has a row-1 scenario (the
first ring tiles outside the landing rows, the third inside: the mark and `-0xbc` the first tiles leave meet the
landing) and a hostile-city scenario for the second action block's `mask | 2`. The equivalent: the holder default
`-1` of `-0x74` (always written before a tile is accepted).

**Not wired.** Open: the rest of `0x514a0f`.., the settler section `0x516a4b`.., the air section
`0x50d562`, AI ferrying (#114).

## The ferry city pickers after the war-target picker

The continuation of `0x50ee31` after the war-target picker, `0x514a0f`..`0x515af3`, is four blocks (a city
loop each, one of them random), executed from sentinel frames by probes on
[`tools/ai_ring_common.py`](../../tools/ai_ring_common.py) and ported in
[`engine::ai_ferry::pickers`](../../crates/engine/src/ai_ferry/pickers.rs) (**not wired**). Nothing is stubbed
but the AI's `rand(lo, hi)` `0x554aa0`, which the explore probe answers from the case's draws (logged). New
shared pieces ported with them: `0x570e6e(landmass, body)` (bit `body & 7` of byte `body >> 3` in the landmass
record's water-body set `0x61bcaf + 40 * landmass`, an input table) and `0x435b65(city, landmass)` (the city's
tile is on the landmass, or an ocean tile of its ring touches a body the landmass touches; **the scan steps `k`
by 1 past a skipped tile and by `(2 - (k & 1)) + 1` past a tested one**, visiting 0, 3, 5, 7 after a miss, a
step the first port read wrong and the native vectors caught). A city slot past the table reads the native
table's zeroed record (a city at (0, 0), owner 0). Landmass numbers up to 17, 254 and 255 are drawn so the
byte index `body >> 3` and the `< 255` bound vary.

- **Foreign-city picker** `0x514a0f`..`0x514eaa` ([`tools/ai_ferry_foreign_check.py`](../../tools/ai_ferry_foreign_check.py);
  [`ai-ferry-foreign.json`](ai-ferry-foreign.json), [`ai-ferry-foreign-vectors.txt`](ai-ferry-foreign-vectors.txt);
  stop `514eaa` 2,000, 263 `0x505b1f` calls; `native_ferry_foreign_vectors`; **55 breakages**
  ([`mutations/ai-ferry-foreign.json`](mutations/ai-ferry-foreign.json))). Go-to orders skip it. `-0x110` is the
  ally scan (the last human ally, else the first ally). It runs for mask bit 0 or no bit `0x20`, over the slots
  `byte +0xf & 7`, +8, +16, ... below the city count: live active-map cities of a civ the unit's civ is not
  allied to (`& 8`) nor at peace with without bit `0x20` (`& 4`) (unless the civ `0x607781` is a human other
  than the unit's), on another landmass than the unit's, reachable (`0x435b65` at own distance 0 else
  `0x570e6e` with `-0xfc`); the diamond distance, halved when the ally (above 0) is at war with the city's civ,
  halved for treaty bit `0x800`, halved for a unit-free city of a civ at war, doubled by the city flag `0x08`;
  the strict best (below 999) issues `0x505b1f(unit, 0x34, x, y)`. Equivalents: the active civ's shift count
  `& 31` vs `& 7` (a civ byte is at most 7), and the redundant `inside` test of the ring (an off-map tile is
  not ocean).
- **Trade-city picker** `0x514eaa`..`0x51544e` ([`tools/ai_ferry_trade_check.py`](../../tools/ai_ferry_trade_check.py);
  [`ai-ferry-trade.json`](ai-ferry-trade.json); stop `51544e` 2,000, 1,008 calls; `native_ferry_trade_vectors`;
  **47 breakages** ([`mutations/ai-ferry-trade.json`](mutations/ai-ferry-trade.json))). Go-to orders, a mask
  without bit `0x80` and a type with no hold byte skip it. The stack is walked with the frame's unit slot
  reused (and restored): the last role-7 member with a home (`+0x12` not 255) sets `-0x40`, else the civ's
  nearest city (`0x42fffc`), at least 0. Live cities not on the unit's landmass and reachable (own cities:
  `0x435ca5` at own distance 0, `0x4358f8` with `-0xfc`; others: `0x435b65`/`0x570e6e`) get a trade **value**:
  the distance from the `-0x40` city, halved for an own city, less a third at war, plus a third allied, halved
  for a human civ of power rank 7 whose city-count word `0x5f6910[-0x74]` is above 4, times the city's route
  trade (`+0x20`), over the unit's distance / 8 + 1; the strict greatest (from -999) issues
  `0x505b1f(unit, 0x54, x, y)`. **`-0x74` is the prologue's stale local**: 8 reads `0x5f6910 + 3348 * 8`, which
  is city slot 1's map word (`+4`), modelled. Equivalents: the initial `-0x40 = -1` write (every path writes it
  again) and the clamp assigning 0 over 0.
- **Own-city picker** `0x51544e`..`0x5156f5` ([`tools/ai_ferry_own_check.py`](../../tools/ai_ferry_own_check.py);
  [`ai-ferry-own.json`](ai-ferry-own.json); stop `5156f5` 2,000, 440 calls; `native_ferry_own_vectors`; **25
  breakages** ([`mutations/ai-ferry-own.json`](mutations/ai-ferry-own.json))): live own cities at least 8 steps
  away, off the unit's landmass, with the landmass counter `0x5f7270` not 4 and reachable are scored by the
  distance, doubled when the mask lacks the counter's bit; the strict lowest issues `0x505b1f(unit, 0x35, x, y)`.
- **Exploration targets** `0x5156f5`..`0x515af3` ([`tools/ai_ferry_explore_check.py`](../../tools/ai_ferry_explore_check.py);
  [`ai-ferry-explore.json`](ai-ferry-explore.json); stop `515af3` 2,000, 793 coast go-tos;
  `native_ferry_explore_vectors`; **47 breakages** ([`mutations/ai-ferry-explore.json`](mutations/ai-ferry-explore.json))):
  a unit with a hold byte and no go-to aims at its destination (mission `0x56`) or a drawn tile (row, column, parity),
  needing a landmass above 0 and below 255 with a record word `0x61bcaa` above 16, not its own, with no cities of
  the civ and reachable, then the coast go-to `0x505b6f(unit, 0x56, x, y)` (ported, `engine::coast_goto`); unless
  the orders are go-to afterwards a random walk tries `r` = 2..23 steps along a drawn ring direction (rows
  2..height-3, land, no cities of the civ, reachable) with `0x505b6f(unit, 0x36, x, y)`. `0x5701fc` of an
  off-map tile is 0 (the outside record is not ocean); the first port returned -1. The probe uses the engine's
  landing policy (`engine::coast_goto` ports `0x57073a` under it), so the walk's `0x57073a` test is always true
  there (an equivalent), and the column draw's upper bound `width - 1` vs `width - 2` normalises to the same
  parity-adjusted column.

- **Type-9 hunt** `0x515d07`..`0x515f49` ([`tools/ai_ferry_partisan_check.py`](../../tools/ai_ferry_partisan_check.py);
  [`ai-ferry-partisan.json`](ai-ferry-partisan.json); stops `515f49` 1,550 / `51b1b6` 450, 56 `0x505b1f` calls;
  `native_ferry_partisan_vectors`; **25 breakages** ([`mutations/ai-ferry-partisan.json`](mutations/ai-ferry-partisan.json))).
  Only for unit type id 9 (Partisans). The unit table is walked over the word `0x607666` (the frame's unit slot reused and
  restored, the unit saved in `-0x94`): live units of the active map with a type role of at least 5, owned by another
  civ without the treaty bits `6` towards it, within 3 of the unit (`0x566c40`), seen by its civ (record byte `+0xb`)
  and on the landmass `-0xfc` give the unit `0x505b1f(unit, 0x50, x, y)` and set `-0xa0`, which leaves at `0x51b1b6`
  (else `0x515f49`). Equivalents: the loop bound `>=` (the extra slot reads a dead record), the loop variable's frame
  write (restored after), and the default of an unlisted unit's seen-by byte (every live unit is listed).

- **Type-9 step** `0x515f49`..`0x5161da` ([`tools/ai_ferry_hunt_check.py`](../../tools/ai_ferry_hunt_check.py);
  [`ai-ferry-hunt.json`](ai-ferry-hunt.json); stops `5161da` 1,551 / `51b1b1` 449; `native_ferry_hunt_vectors`; **29
  breakages** ([`mutations/ai-ferry-hunt.json`](mutations/ai-ferry-hunt.json)), one documented equivalent). For type id 9
  with a nearest city (`-0x134 >= 0`; a slot past the table reads the zeroed record) of a human civ the unit's civ has
  no treaty bits `6` with: of the eight ring tiles the last that holds no unit, is landable (`0x57073a`, the probe's
  landing table), is no city tile (a city tile ends the scan with no answer), is no further from the city than the unit and
  whose flag byte (`0x570f15`) has a bit of `0x5c` becomes the answer `-0xc4` (mission byte `0x70`, exit `0x51b1b1`).
  Equivalent: the `inside` test (an off-map tile reads the outside record, whose flag byte has no `0x5c` bit).

**Not wired.** `0x515af3`..`0x515cfa` is the second pillage block (step 59, ported). Open: `0x5161da`.., the
settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

## The settler section (`0x5161da`..)

The settler section of `0x50ee31` starts right after the type-9 step. It is the frame logic of the Automate Settler
command plus a family of job-planner helpers (`0x57xxxx`); the helper routines are the bulk of the remaining work (see
`docs/remote-handoff.md` for the list). Its first blocks are ported in
[`engine::ai_ferry::settler`](../../crates/engine/src/ai_ferry/settler.rs) (**not wired**), executed from sentinel frames
as the ring-search and picker probes are:

- **Site look** `0x5161da`..`0x51696c` ([`tools/ai_settler_site_check.py`](../../tools/ai_settler_site_check.py);
  [`ai-settler-site.json`](ai-settler-site.json), [`ai-settler-site-vectors.txt`](ai-settler-site-vectors.txt); stop `51696c`
  2,000 (every early exit `0x51b17a`..`0x51b1ac` is a `jmp` to it), 360 plan notes `0x479afc`; `native_settler_site_vectors`;
  **50 breakages** ([`mutations/ai-settler-site.json`](mutations/ai-settler-site.json)), 5 documented equivalents). A settler
  (`-0x154` set, or role 1) of a civ that knows advance `0x12` (`0x49c820`, the civ's technology bytes at `0x5f6900`), at an own-city
  distance above 0 whose own city is the nearest one, with `-0xb8` clear, on a tile that is no owned fortress-and-city
  (`0x5704a5`) and no ocean, looks at its eight neighbours: a fortress without a city (flag byte `& 0x42 == 0x40`) or a
  city ends it; ocean or landing-table "-2" tiles are counted (more than 3 ends it) and mark their side
  (`-0xb4` north, `-0x114` south, `-0x24` west, `-0x48` east); a tile the AI-slot table holds (`0x479509`) ends it.
  `-0xf0` is 1 for a flag bit `0x10` at own distance 2..3, the five tiles two rows and columns away raise a free side
  to 2, two opposite sides with a free third set `-0xf0 = 2`, and the plan note `0x479afc(me, x, y, map, 0x15,
  (-0x80 <= 3) + -0xf0)` (or `(.., 1, 2)` with `-0x154`) follows. Equivalents: the dead `-0x5c = 8` write, and `!= 1` for `== 0` on
  the four side marks (a side already at 2 is set to 2 again).
- **Found-aboard orders** `0x51696c`..`0x516a6e` ([`tools/ai_settler_found_check.py`](../../tools/ai_settler_found_check.py);
  [`ai-settler-found.json`](ai-settler-found.json); stops `516a6e` 1,688 / `51b175` 312; `native_settler_found_vectors`; **13
  breakages** ([`mutations/ai-settler-found.json`](mutations/ai-settler-found.json))): a unit on a landing-table "-2" tile
  (a land unit aboard a ship) whose flag byte has a bit of `0x34`, of a type with advanced bit `0x10` that is type id 1 or
  has role 5 and advanced bit `0x20`, gets orders `0x08` and mission byte `0x2a`.

- **Multi-map transit** `0x516a6e`..`0x516d97` ([`tools/ai_settler_maps_check.py`](../../tools/ai_settler_maps_check.py);
  [`ai-settler-maps.json`](ai-settler-maps.json); stop `516d97` 2,000; `native_settler_maps_vectors`; **6 breakages**
  ([`mutations/ai-settler-maps.json`](mutations/ai-settler-maps.json))) and **job-search gate** `0x516d97`..`0x517000`
  ([`tools/ai_settler_maps2_check.py`](../../tools/ai_settler_maps2_check.py); [`ai-settler-maps2.json`](ai-settler-maps2.json); stop
  `517000` 2,000, 61 planner asks; `native_settler_job_vectors`; **15 breakages**
  ([`mutations/ai-settler-maps2.json`](mutations/ai-settler-maps2.json))). The native routines `0x57393c`, `0x573c1f`, `0x573e89`,
  `0x574505`, `0x5743e3`, `0x5704fa`, `0x572f47` and `0x573090` run natively over the harness's world, whose **map-link table
  (`0x5f5380`, count `0x5f5a94`) is empty, as the engine has one map**; the port is the behaviour over an empty table (a
  world with map links is outside it). The first block then only stores `-0x34 = -1` (the answer of `0x5743e3(unit, 6)`) for a
  unit of a type whose map word (`+0x20`) is not 0 and whose orders are not go-to, and falls through to `0x516d97`. The second
  reads the tile's flag byte into `-0x10` for a type whose map mask word `0x5f471c` allows the unit's map nibble, and (off a
  "-2" landing tile, at own distance 2..5 of the nearest city, no flag bit `0x82`) asks the job planner, which answers 0 without
  links (`-0xc8 = 0`); it ends at `0x517000` with the unit untouched in every vector.

- **Go-to destination and ferry request** `0x517000`..`0x517352` ([`tools/ai_settler_job_check.py`](../../tools/ai_settler_job_check.py);
  [`ai-settler-job.json`](ai-settler-job.json); stops `517352` 844 / `517c24` 727 / `51b15c` 290 / `51b157` 139, 1,273 plan-slot
  requests `0x4792e5(me, 0x15, x, y, 0)`, 188 AI notes `0x4796d0`; `native_settler_ask_vectors`; **58 breakages**
  ([`mutations/ai-settler-job.json`](mutations/ai-settler-job.json)), 3 documented equivalents). A role-5 unit with go-to orders
  (`0x0c`) whose destination holds a city sets `-0xb0`. A unit with `-0x154` set, `-0x128` and `-0xb0` clear, on a tile that is
  neither ocean nor a city, asks whether its own stack counts above 1 (`0x56b64b(unit, 2)`); if not it looks round the eight ring tiles
  for one on the map, landable for its type (`0x57073a`) and held by a unit (`0x57054f`), and without one notes the AI
  (`0x4796d0(me, x, y, 1, 2, map)`). Then the plan-slot request, and a polluted tile (`0x570f15 & 0x82 == 0x80`) gives orders 9 and
  mission `0x70` (exit `0x51b15c`); a human civ's go-to onto a polluted tile exits at `0x51b157`. The probe writes the owner nibble of
  every city tile (the city lookup `0x57042e` needs it), puts units on ring tiles that wrap through the seam and a civ-0 city on the
  unit's tile.
- **Terrain-work value** `0x56cf7a(civ, x, y, map)` ([`tools/ai_settler_work_check.py`](../../tools/ai_settler_work_check.py);
  [`ai-settler-work.json`](ai-settler-work.json); answers 0 / 1 / 2 = 15,863 / 9,945 / 4,158 over 2,000 contexts of 14 queries each;
  `native_settler_work_vectors`; **38 breakages** ([`mutations/ai-settler-work.json`](mutations/ai-settler-work.json))): 0 on a
  city tile or a flag byte with bit `0x08`, or `0x04` for a civ that does not know advance `0x46`; then two passes (`0x547f75`
  water source on the pass 0, flag bit `0x04` clear on pass 1): the terrain table's result byte (`0x5d11f6 + pass`) not -1, its turns byte
  (`0x5d11fc + pass`) nonzero and at most the civ's byte `0x5f68bd` give pass + 1. The terrain table rows, the civ bytes, the advance
  bits, the flag bytes, rivers and the owner nibbles are random; off-map tiles are queried too. The kernel takes the table as an input
  (`TerrainBytes`: bytes `+3`, `+6`, `+7`, `+0xa`, `+0xc`, `+0xd`).
- **Terrain-work orders** `0x517352`..`0x5177f4` ([`tools/ai_settler_dest_check.py`](../../tools/ai_settler_dest_check.py);
  [`ai-settler-dest.json`](ai-settler-dest.json); stops `5177f4` 960 and exits `51b152` 504, `51b139` 200, `51b13e` 200, `51b143` 61,
  `51b148` 31, `51b14d` 44; `native_settler_dest_vectors`; **78 breakages**
  ([`mutations/ai-settler-dest.json`](mutations/ai-settler-dest.json)), 1 documented equivalent): with `-0xf0 == 2` and a computer civ, no foreign unit next
  to the unit (`0x56b0d3`) or a stack above 1 gives orders 4 / mission `0x58`. The wanted-work word `-0x170` is 1 for the unit flag
  `0x80` (with `-0x150`) or a `0x15` plan note on the tile, and gets 2 near an own city (distance 1..2) when the terrain table's
  `+0xa / 5 * 3 - 3` fits the city's size or the tile has a special resource (`0x5707a6`) and the work value is nonzero (or `-0xf4 == 4`).
  Work value 1 / 2 gives orders 6 / 7 (mission `0x49` / `0x4d`); a road without rail (flag bits `0x10`, not `0x20`) for a civ with
  advance `0x43` gives orders 5 / mission `0x52`; a tile without road (and, with a river, advance 7) with flag bits `0xc` or a river
  or terrain at most 2 gives orders 5 / mission `0x72`. An own city with flag `0x40` at distance at most 2 and go-to orders exits at
  `0x51b14d`. The kernel takes the terrain table, the civ byte, the resource seed word and the AI-slot table as inputs.
- **Work-site search** `0x5177f4`..`0x517c24` ([`tools/ai_settler_site2_check.py`](../../tools/ai_settler_site2_check.py);
  [`ai-settler-site2.json`](ai-settler-site2.json); stops `517c24` 547 and exits `51b12f` 380, `51b134` 462, `51b12a` 541, `51b125` 70;
  `native_settler_site2_vectors`; **82 breakages** ([`mutations/ai-settler-site2.json`](mutations/ai-settler-site2.json)), documented
  equivalents below): a computer civ with `-0xf0 != 0` and no foreign neighbour (or a stack above 1) gets orders 4 / mission `0x58`
  (`0x51b134`). A unit with go-to orders and flag `0x200` clear leaves at `0x51b12f` when `(table byte + 1) * landmass word >
  city count << 4` (the civ's word `0x5f68ae` indexes the 60-byte table at `0x606f49`, the landmass words are at `0x61bcaa`, the counts at
  `0x5f6e70`). At own-city distance at most 1 it walks the ring from the rotation word `0x607648` for a landable, city-free tile
  with no foreign unit or role-5 stack and a nonzero work value within the city's size (or a special resource): mission `0x73`
  with the direction in `-0xc4` (`0x51b12a`); else a tile without road, with a river needing advance 7, at distance at most 2 with terrain
  at most 2 gets orders 5 / mission `0x72` (`0x51b125`). The distance is `0x566dad` (the diamond metric,
  `placement::diamond_distance`).
- **Role-0x15 block** `0x517c24`..`0x518349` ([`tools/ai_settler_city_check.py`](../../tools/ai_settler_city_check.py);
  [`ai-settler-city.json`](ai-settler-city.json); stops `518349` 616 and exits `51b120` 201, `51b116` 221, `51b11b` 441, `51b111` 38,
  `51b10c` 78, `51b107` 69, `51b102` 61, `51b0fd` 73, `51b0f8` 96, `51b0f3` 48, `51b0ee` 58; `native_settler_city_vectors`;
  **119 breakages** ([`mutations/ai-settler-city.json`](mutations/ai-settler-city.json)), documented equivalents below): a role-0x15 unit
  (without go-to orders, `-0x128` and `-0xb0` clear, own-city distance above 0, on land) picks its home city (the `+0x12` byte, or
  its own city when -1 or on another landmass, `0x5701d1`); more than 4 away (`0x566dad`) it goes there (`0x505b1f(unit, 0x63, x, y)`, exit
  `0x51b120`, the go-to is logged: the probe runs it natively); a tile without road (or a river with advance 7) gets orders 5 /
  mission `0x72`; with `-0x158` it goes to its own city (`0x51b116`); at own distance 3 and more a tile without rail for a civ with
  advance `0x43` gets orders 5 (`0x51b0ee`); nearer, work on the tile (orders 7 / 6 from the terrain table's `+0xd`/`+0xc` bytes, 9 for
  pollution, 5 for rail) or a scan of the city's 20 radius tiles for a go-to (`0x6d`, `0x69`, `0x72`).

Each settler probe puts a live unit in slot 0 in 11-23% of its cases (track B2; `job`, `dest`, `site2` and `city` also a stack mate; shares in each report json's `slot0` field).

**The settler section is ported whole** (`0x5161da`..`0x518349`), as kernels over inputs the engine does not model; the multi-map
routines are modelled over an empty link table. **Not wired.** Open: the rest of the air section `0x50d562` (one function, 1,705 instructions:
`0x50d562(unit, type, &x, &y, role, &mission, own distance, landmass, -0x158)`; every block ported, below), AI ferrying (#114).

## The air-unit routine (`0x50d562`)

`0x50d562(unit, type, &x, &y, role, &mission, own distance, landmass, -0x158)` is one function of 1,705 instructions that the unit AI
`0x50ee31` calls from `0x50fdc0` for air units (`-0x144 == 1`). It answers -2 (the unit is done), -1 (it went home or has nothing to
do) or a direction 0..7, and writes the tile it moves to through `&x`/`&y`. The probes enter it after its prologue (or at a block entry)
from a frame of their own (`tools/ai_air_common.py`: `EBP = 0x10EFFC`, the nine arguments at `[EBP + 8 + 4k]`, the pointer targets at
`0x10F200`), stop at the next block or at the epilogue `0x50ee2c` (`eax` is the answer) and run everything natively except the
go-home `0x4a3a6f` (logged `home:unit`) and the mover `0x569afe` (logged `move:unit:x:y:map:flag`). The kernels are in
[`engine::ai_ferry::air`](../../crates/engine/src/ai_ferry/air.rs) (**not wired**); the type-table bytes, the allowance `0x568da2`, the moves
left `0x568f99`, the move unit and the unit flag words are explicit inputs.

- **Flight budget** `0x50d568`..`0x50d834` ([`tools/ai_air_budget_check.py`](../../tools/ai_air_budget_check.py);
  [`ai-air-budget.json`](ai-air-budget.json); stops `50d834` 1,662 / `50ee2c` 338, 338 go-home exits; `native_air_budget_vectors`;
  **36 breakages**, 2 documented equivalents ([`mutations/ai-air-budget.json`](mutations/ai-air-budget.json))). The budget `-0x10` is twice the allowance for a type without
  fuel (`0x5f470b`), else `(fuel - (unit byte +0xf + 1)) * allowance + moves left`, divided by the move unit `0x5f5eb8`; the nearest own
  city (live, on the active map, owner byte equal to the unit's) by `0x566c40` is `-0x30` (-1 for none) at `-0x48` (9999 to start). With fuel 1 a
  unit without go-to orders whose allowance halved is at least its moves left, with the city exactly as far as the budget, gets mission byte
  `0x48` and goes home (answer -1); with another fuel the same for `fuel / 2 <= unit byte +0xf` and a city within the budget. A third of the
  cases are drawn again until the distance equals the budget (the probe's redraw).
- **Target search** `0x50d834`..`0x50dbca` ([`tools/ai_air_target_check.py`](../../tools/ai_air_target_check.py);
  [`ai-air-target.json`](ai-air-target.json); stops `50dbca` 974 / `50dec5` 1,026, 239 targets found, 21 on an airbase of civ 0;
  `native_air_target_vectors`; **53 breakages** ([`mutations/ai-air-target.json`](mutations/ai-air-target.json))). A unit whose type has flag `0x1000` (type
  byte `+5` bit `0x10`) and whose type argument's attack byte (`+0xc`) is below `0x63` walks the unit table for the best enemy to strike: a
  live unit of another civ at war with it (treaty word bit `0x2000`), whose type's domain byte (`+9`) is not 1, on the map and within the
  allowance of `(*x, *y)`. Its worth `-4` is the type's cost byte (`+0x10`); `0x5704a5` (the owner of a fortress-and-city tile, else -1) is "not
  0" on every tile but an airbase of civ 0, which takes the stack's cost sum (`0x56b64b(u, 0)`). **The original's branch for a city tile
  (`0x50da94`..`0x50db4a`) is unreachable**: it needs `0x5704a5 == 0` (flag bits `0x42 == 0x42`) and a city (`0xc2 == 2`) on one tile. The worth
  doubles on an ocean tile and on a fortress tile (`0x42 == 0x40`), the type's hold byte (`+0x11`) is added, and the best (the last on a tie) is
  `-0x54` with its worth in `-0xc` (which starts at the unit's own cost byte times 4).
- **Strike and landing** `0x50dbca`..`0x50dec5` ([`tools/ai_air_land_check.py`](../../tools/ai_air_land_check.py);
  [`ai-air-land.json`](ai-air-land.json); answers 8 / 4 / 3 / 5 / 2 / 0 / 6 / 1 / 7 = 1,145 / 463 / 218 / 80 / 29 / 22 / 16 / 14 / 13, 855 strikes and 273 landings logged as
  `move:`; `native_air_land_vectors`; **43 breakages**, 1 documented equivalent ([`mutations/ai-air-land.json`](mutations/ai-air-land.json))). With a target (`-0x54 >= 0`) the unit takes
  the first of the target's eight neighbours that is on the map and holds neither a city nor a unit (`0x570599 < 0`): the move
  `0x569afe(unit, x, y, 0, 1)`, the unit's byte `+0xb` cleared, `*x`/`*y` set, answer `k ^ 4`. Otherwise a unit whose stack counts above 1 in
  mode 8 (`0x56b64b(unit, 8)`, the types with flag `0x1000`) takes the first own live city on the active map whose stack counts fewer and that
  is within the allowance; both end with answer 8 (also when there is no city).
- **Role-3 target loop** `0x50dec5`..`0x50e288` ([`tools/ai_air_bomb_check.py`](../../tools/ai_air_bomb_check.py);
  [`ai-air-bomb.json`](ai-air-bomb.json); stops `50e288` 1,667 / `50e989` 333, 715 targets chosen; `native_air_bomb_vectors`; **68 breakages**, 1 documented equivalent ([`mutations/ai-air-bomb.json`](mutations/ai-air-bomb.json))). Argument 5 (the role) other than 3 leaves at `0x50e989`. Else every live unit of another civ with no
  treaty bits `6` towards it and seen by the civ (its byte `+0xb` has the civ's bit) is a candidate: a land or sea target (domain not 1) with a stack above 1
  (`0x56b64b` mode 5 for a carrier, mode 2 otherwise) is skipped, and the attacker's strength (the type argument's attack * hit points * firepower, times 2
  or 3 by the unit's flag `0x2000`) must reach 1.5 times the target's defence (defence * hit points * firepower, times 2 or 3 by the target's flag
  `0x2000`, doubled for a carrier alone, times the terrain defence byte `0x5d11f1`, halved); the score is twice the distance (`0x566c40`), halved for a
  human civ's unit, less 1 for a type with fuel and less 1 for a lone unit, and the best (the last on a tie) is `-0x54` with `-0xc` the distance and `-0x4c` the score.
- **Approach** `0x50e288`..`0x50e58b` ([`tools/ai_air_approach_check.py`](../../tools/ai_air_approach_check.py);
  [`ai-air-approach.json`](ai-air-approach.json); stops `50e58b` 526 / `50e969` 336 / `50ee2c` 1,138 (all with the go-to `0x505b1f(unit, 0x41, x, y)` logged),
  418 ring searches; `native_air_approach_vectors`; **57 breakages**, 2 documented equivalents ([`mutations/ai-air-approach.json`](mutations/ai-air-approach.json))). Without a target (`-0x54 < 0`) it leaves at
  `0x50e969`; with a target farther than the budget and a city within it, at `0x50e58b`; it attacks (the go-to, answer -1) when the budget less the distance
  covers the city distance and the target is 1 away, or when no city is within the budget; otherwise it looks at the target's eight neighbours that hold no city and no
  unit of another civ and are within the target's distance less 1 of `(*x, *y)`, finds each one's nearest own city (the global `0x5e6f70`, 0 for none), keeps the nearest
  (`-0x4c`, with that city in `-0x14`) and attacks if the target's distance and that city's fit the budget, else leaves at `0x50e58b`.
- **Flight to a city near the target** `0x50e58b`/`0x50e969`..`0x50e989` ([`tools/ai_air_fly_check.py`](../../tools/ai_air_fly_check.py);
  [`ai-air-fly.json`](ai-air-fly.json); stops `50ee2c` 1,761 (824 go-to `0x61`, 612 go-home, the rest answer 8 with mission byte `0x68`) / `50e989` 239;
  `native_air_fly_vectors`; **57 breakages**, 3 documented equivalents ([`mutations/ai-air-fly.json`](mutations/ai-air-fly.json))). With a target it looks for the city of a human civ (with city flag byte `+8` bit 1) nearest the
  target by `0x566c40` (the point moves to each better city; doubled for a civ without treaty bit `0x2000`, skipped with bit 4, taken as is with bit `0x10`), then for the
  own city within the budget of the unit nearest to that point and flies there (go-to `0x61`, answer -1, `-0x40` the city); with none it goes home when the own distance (`[ebp + 0x20]`) is not 0,
  else keeps mission byte `0x68` and answers 8. Without a target it goes home when the own distance is not 0, else carries on at `0x50e989`.
- **Role-0 raid and the epilogue** `0x50e989`..`0x50ee2c` ([`tools/ai_air_raid_check.py`](../../tools/ai_air_raid_check.py);
  [`ai-air-raid.json`](ai-air-raid.json); answers -99 / -2 / -1 = 1,235 / 397 / 368, 752 go-tos `0x505b1f(unit, 0x42, x, y)` logged; `native_air_raid_vectors`;
  **62 breakages** killed, 11 not reachable or equivalent ([`mutations/ai-air-raid.json`](mutations/ai-air-raid.json))). This is the end of the function: only a role-0 unit whose type uses fuel, with a type
  argument of attack below `0x63`, goes on (anything else answers -99); with go-to orders (`0x0c`) it writes `*mission = 1` and answers -2 when its byte `+0xf`
  is 0 and `-0x158` is set, else -99. Otherwise, in a scenario (flag `0x80` of `0x607640`, bit 15 of `0x5f5e50`, `0x607648 == 1`, `0x5f5eaa` the civ's) with a unit
  on the tile (45, 53) it goes there; else every live city of another civ without treaty bits `6`, within the moves left of `(*x, *y)` and holding a unit
  stack scores ten times its size less 25 for each unit of the stack, 40 more on the unit's landmass, 60 more for each neighbour tile held by the civ;
  the best (`>=`, the last on a tie) gets the go-to `0x42` and the answer -2 when `*mission` is nonzero (set to 1 with `-0x158`), else -1; no city is -99.
  **The (45, 53) case cannot be shown by the probe**: the harness map is 20x20 and `0x57054f` of an off-map tile is -1 (the owner of an outside tile), so
  the mutations of that gate are documented as not reachable by the harness; the kernel reads the tile through `SiteMap::unit_owner`.
- **The whole routine** ([`tools/ai_air_check.py`](../../tools/ai_air_check.py); [`ai-air.json`](ai-air.json); 2,000 native calls of `0x50d562` from `0x50d568`;
  answers -99 / -1 / 8 / -2 / 4 / 5 = 635 / 487 / 670 / 169 / 38 / 1; paths: 262 go-home exits, 387 go-tos (151 approaches `0x41`, 220 raids `0x42`, 16 flights `0x61`), 46 strikes and landings (`move:`),
  `native_air_routine_vectors`; **41 glue mutations killed**, 4 documented equivalents ([`mutations/ai-air.json`](mutations/ai-air.json))). [`WorldState::air_routine`] strings the blocks together as the function does:
  the budget may end the call (go home, -1); a type with flag `0x1000` and a type argument of small attack runs the target search and ends in the strike or
  landing (it never reaches the later blocks); otherwise role 3 runs the role-3 loop, the approach and the flight (which ends the call unless it has no
  target and no own-city distance), and every other role, or that fall-through, ends in the raid. The locals one block leaves for the next (the budget, the
  nearest city's distance, the target and its distance) are read from the earlier kernel's frame. The probe stubs the go-home, the go-to and the mover
  (answered 0, logged) and compares the answer, the tile, the mission dword, the unit's mission byte and byte `+0xb`, and the calls in order.

The air and note probes put a live unit in slot 0 in 11-40% of their cases (track B3). The chosen target sits there in only 1 case of the target search and 8 of
the role-3 loop: enough to kill the breakage, thin as evidence.

## The AI note tables (`0x4792e5`, `0x479afc`, `0x4796d0`)

The unit AI and the ported kernels report "AI notes" and "plan notes" (`0x4796d0`, `0x479afc`, `0x4792e5`) instead of writing them; these three routines
are the writers. A civ keeps two tables of 8-byte entries (x, y, map, kind, value; an empty entry has kind -1): the 48 AI notes at `0x5f73b2` (the
table the kernels read through `0x479509`) and, right after them, the 16 plan notes at `0x5f7532`, 3,348 bytes a civ.
[`tools/ai_notes_check.py`](../../tools/ai_notes_check.py) ([`ai-notes.json`](ai-notes.json), [`ai-notes-vectors.txt`](ai-notes-vectors.txt)) calls the
unpatched civ2.bak routines natively (the base harness stubs the note writer; the probe's subclass lets it run) on the 20x20 harness map with random tables, civs, kinds and
values, 2,000 contexts (1,195 AI notes, 383 plan notes, 422 clears; 1,376 change a table; 76 AI notes send units),
[`engine::ai_ferry::notes`](../../crates/engine/src/ai_ferry/notes.rs) (**not wired**; `native_notes_vectors`; **67 breakages**, 3 documented equivalents
([`mutations/ai-notes.json`](mutations/ai-notes.json))):

- `0x4792e5(civ, kind, x, y, radius)` (`plan_clear`) empties the plan notes of the kind within `radius` (`0x566dad`) of the tile: kind -1, value 0.
- `0x479afc(civ, x, y, map, kind, value)` (`plan_note`) writes a plan note unless the same x, y, map and kind is held with a value at least as large; the
  table stays in descending value order: the note goes where the first entry with a smaller value or kind -1 is, the entries from there moved down one by `0x479483` (the last falls off).
- `0x4796d0(civ, x, y, kind, value, map)` (`WorldState::ai_note`) does the same on the 48 AI notes, with the move `0x4793d9` **recursive**: only the run of held entries that
  starts at the place moves, into the first empty entry after it (an empty entry stops it; the last entry is overwritten), and before the insertion, for the civ the byte `0x607655`
  names, when it is not human and the kind is 2 or 3, every live unit of the civ that `0x56ca80` accepts (on the map, orders not 3, moves left) whose type's role byte
  (`+0x12`) is the kind, on the landmass of the tile (`0x5701d1`) and with moves left at least twice its distance (`0x566dad`), gets go-to orders (`0x0c`) to the tile.

Track E6 verifies the city work request `0x4cad56` through its AI-note writer `0x4796d0` on 2,000 synthetic surface cases. [`ai-work-notes.json`](ai-work-notes.json) records the executable identity, search boundaries and regeneration command. The replay compares the work flag, scratch site and weight, ordered requests, and all 48 owning AI slots. The [live-call slice](../tracks/fragments/E6-live-notes.md) connects pollution, pillage, capture and battle. The [work-site slice](../tracks/fragments/E6-work-site.md) runs 2,000 native land searches and 2,000 worked-tile groups and connects the city-phase scratch and unit refresh notes.

## The unit AI's finishing and apply blocks (`0x51aca2`, `0x51add9`)

Every role block of the unit AI ends in one of two shared tails: **apply the chosen direction** (`0x51aca2`, the walkers' end; `-0xc4` is the direction, 8 = none) and
**finish the unit's turn** (`0x51add9`, which every closed gate's `jmp 0x51add9` reaches and the apply block runs into).
[`tools/ai_tail_check.py`](../../tools/ai_tail_check.py) ([`ai-tail.json`](ai-tail.json), [`ai-tail-vectors.txt`](ai-tail-vectors.txt)) and
[`tools/ai_apply_check.py`](../../tools/ai_apply_check.py) ([`ai-apply.json`](ai-apply.json), [`ai-apply-vectors.txt`](ai-apply-vectors.txt)) enter the unpatched civ2.bak routine
at those addresses from sentinel frames and stop at the epilogue `0x51b2ba`, 2,000 contexts each (the spend-all-movement `0x56cddc` is recorded and the vector holds the
allowance `0x568da2` it writes to `+0xa`; the stack counter `0x56b92f` runs natively and the vector holds the stack's roles). The kernels are
[`engine::ai_ferry::tail`](../../crates/engine/src/ai_ferry/tail.rs) (**not wired**; `native_tail_vectors`, **46 breakages**, and `native_apply_vectors`, **27 breakages**, 1 documented
equivalent ([`mutations/ai-tail.json`](mutations/ai-tail.json), [`mutations/ai-apply.json`](mutations/ai-apply.json))):

- **Finish** (`finish`): a unit with orders none (`0xff`), `0x10`, 1 or 2 ends its turn: orders `0x10` set the mission byte (`+0xe`) to `0x30`; a unit whose type domain (`+9`) is 1 gets orders
  `0xff` and its spent byte (`+0xa`) raised by the move unit `0x5f5eb8`, and the routine returns at once (no write of the answer `-0xe8`); any other unit spends its movement
  (`+0xa` becomes the allowance) and then, without `-0x144` and with a type role other than 5, takes orders 1 (2 when the flag word `+6` has bit `0x100`, `0xff` when `-0x12c` is set);
  a role 5 unit or one with `-0x144` set takes orders `0xff`. Then, for orders `0x0c` with the go-to (`+0x14`/`+0x16`) at the unit's own tile: flag `0x80`, orders `0xff`, and a unit
  with `+0xa` nonzero spends its movement again unless it is a role 2 unit whose stack holds no role 4 unit (`0x56b92f(unit, 4)`). The answer `-0xe8` is 0.
- **Apply** (`WorldState::apply_dir`): direction 8 clears the step byte (`+0xd` = `0xff`) and the orders and finishes. Any other direction adds the tables `0x5d1600`/`0x5d1610` (the ring offsets)
  to the unit's tile (column wrapped by `0x566ae2`, the frame's `-0xd0`/`-0xe4` take the new tile); a tile on the map (`0x4030f0`) that the unit's type may stand on (`0x57073a`: the
  advanced-flag bit `0x10`, else the landing table's byte of the terrain is not -2) gives go-to orders `0x1c` with that destination, else orders `0xff` and the movement is spent; the
  finishing block follows either way.

A live unit is in slot 0 in 29% of the finishing contexts and 31% of the apply contexts (track B4). The finishing vectors carry no slots (`finish` reads the record and the stack's
roles only), so slot 0 is exercised there on the native side only.

## The unit AI's role blocks after the settler section (`0x518349`..`0x518c2a`)

The generic role code after the settler section starts with four blocks, each checked by its own probe from a sentinel frame
([`tools/ai_goto_check.py`](../../tools/ai_goto_check.py), [`tools/ai_role1_check.py`](../../tools/ai_role1_check.py),
[`tools/ai_join_check.py`](../../tools/ai_join_check.py), [`tools/ai_walk_check.py`](../../tools/ai_walk_check.py); `ai-goto`, `ai-role1`, `ai-join`, `ai-walk` `.json` and
`-vectors.txt` in this directory), 2,000 native contexts each, with the kernels in
[`engine::ai_ferry::goto_block`](../../crates/engine/src/ai_ferry/goto_block.rs), [`role1`](../../crates/engine/src/ai_ferry/role1.rs),
[`join`](../../crates/engine/src/ai_ferry/join.rs) and [`walk`](../../crates/engine/src/ai_ferry/walk.rs) (**not wired**; `native_goto_vectors` (**49 breakages**, 2 documented
equivalents), `native_role1_vectors` (**74 breakages**), `native_join_vectors` (**32 breakages**), `native_walk_vectors` (**42 breakages**);
[`mutations/ai-goto.json`](mutations/ai-goto.json), [`ai-role1.json`](mutations/ai-role1.json), [`ai-join.json`](mutations/ai-join.json), [`ai-walk.json`](mutations/ai-walk.json)). A live unit is in slot 0 in 24% (go-to), 25% (role-1), 12% (join) and 21% (walk) of the contexts (track B4):

- **Go-to block** (`0x518349..0x518588`; stops `518588`, `5125a8` the sea-domain pass, `51b0e9` the finishing block): a unit on go-to orders (`0x0c`), not a role 2 unit with a foreign
  neighbour (`0x56b0d3`) and with `-0x128` clear, sets `-0xc0` to 1. A destination within distance 1 (`0x566c40`, the wrapped Manhattan distance halved; the vectors include flat
  worlds and destinations across the seam) held by another civ (`0x570599`): a role 4 unit in a stack above 1 with `-0x90` clear clears its orders and goes back to the sea pass
  (`-0x90 = 1`); a treaty bit `0xe` with the holder clears `-0xc0` and the orders, unless it is a role 7 unit and the destination is a city. A farther destination, for a role below 5
  with a foreign neighbour, sets `-0xa0` and clears `-0xc0`. A set `-0xc0` finishes the turn.
- **Role-1 block** (`0x518588..0x51890d`; stops `51890d`, `51b0e4` the walk set-up, `51b0df` the direction apply): a role 1 unit builds a want mask `-0xc0` (bit 1 lone and near a city, bit 2
  its nearest city is unusable: invalid, the home city, far, the treaty bit `0x2000`, or a reputation above the pair counter by more than 6, bit 4/8 from `-0xf0`/`-0xb8`), the best type's
  attack against its defense clears bits, and a tile claimed (`0x57024c`) by a civ at treaty bit 4 within 6 of the reputation empties the mask. A set mask clears the plan notes
  (`0x4792e5(me, 1, x, y, 1)`, reported), sets the mission byte `0x46` and either takes the walk (type attack at least defense, `-0x8c = 1`) or applies direction 8. The reputation
  `0x5f68c6`, pair counters `0x5f68f0` and the best type's attack and defense are vector inputs.
- **Join-city block** (`0x51890d..0x518a71`; stops `518a71`, `51b0da` the return, `51b0d5` the finishing block): a unit with a home city on a landmass where the civ's city count
  (`0x5f6e70`) is above the landmass record's word (`0x61bcaa`) shifted right by 3 joins a city smaller than 10 (size + 1, `0x56c652(unit, 1)`, `0x4ee094(city)`, a message)
  and returns, or goes to a city on its landmass with go-to orders `0x42` (`0x505b1f`). The message `0x467c89` is stubbed by the harness and not modelled.
- **Walk set-up** (`0x518a71..0x518c2a`): resets `-0x34`, `-0xf8` to -999, `-0xc4` to 8, `-0x64`, `-0x4c` to 0; a role 4 unit on go-to orders in a stack above 1 away from its city sets `-0xa0`; a
  foreign neighbour on the same terrain kind (`0x56b1d3`) clears the step byte (`+0xd`) else `-0x64` = 1 unless `-0xa0`; a scenario (`0x607640` bit `0x80`, `0x5f5e50` bit 8) zeroes
  `-0x64`; a role 1 unit becomes role 0 by the best type's attack/defense and the landmass mark byte (`0x5f7170`, bit `0x10`) or `-0xf4`. The loop index `-0x5c` starts at 0.

## The unit AI's direction loop (`0x518c2f`..`0x519e19`, `0x51aade`..`0x51aca2`)

The eight-neighbour loop of the generic role code (`-0x5c` the direction index, `-0x34` the best score, `-0xc4` the best direction) is checked block by block from sentinel
frames, 2,000 native contexts each, over the 20x20 harness map ([`tools/ai_tile_check.py`](../../tools/ai_tile_check.py), `ai_score_check.py`, `ai_dir_check.py`, `ai_terr_check.py`,
`ai_foe_check.py`, `ai_hold_check.py`, `ai_seize_check.py`, `ai_strike_check.py`, `ai_empty_check.py`, `ai_shore_check.py`, `ai_ahead_check.py`, `ai_pick_check.py`; `ai-tile`, `ai-score`, `ai-dir`, `ai-terr`, `ai-foe`, `ai-hold`, `ai-seize`, `ai-strike`, `ai-empty`, `ai-shore`, `ai-ahead`, `ai-pick` `.json` and `-vectors.txt` here), with
the kernels in [`engine::ai_ferry::{tile, score, penalty, terr, foe, hold, seize, strike, empty, shore, ahead, pick}`](../../crates/engine/src/ai_ferry/) (**not wired**; every block's replay test and its breakages are in the
table below). With them the whole generic role code `0x518349`..`0x51aca2` is ported; what is left of the unit AI is the dispatcher `0x51b2bf` and its caller loops `0x51b414`, `0x473127`.

| Block | Range | Replay test | Breakages (+ documented equivalents) |
|---|---|---|---|
| Tile gate | `0x518c32..0x518e9b` | `native_tile_vectors` | 57 (+2 equivalents) |
| Tile score | `0x518e9b`/`0x518ff4`..`0x519484` | `native_score_vectors` | 103 (+1 equivalents) |
| Direction penalty | `0x519484..0x519547` | `native_dir_vectors` | 21 (+2 equivalents) |
| Territory score | `0x519547..0x519949` | `native_terr_vectors` | 70 (+1 equivalents) |
| Foreign-stack pre-checks | `0x519949..0x519b27` | `native_foe_vectors` | 38 (+1 equivalents) |
| Foreign-stack standing | `0x519b27..0x519cc9` | `native_hold_vectors` | 43 (+1 equivalents) |
| Stack capture | `0x519cc9..0x518c2f` | `native_seize_vectors` | 60 (+2 equivalents) |
| Attack evaluation | `0x51a01d..0x51a62f`, `0x51a634..0x51a65a` | `native_strike_vectors` | 104 (+1 equivalents) |
| Empty-tile scoring | `0x51a65f..0x51a76d` | `native_empty_vectors` | 29 (+1 equivalents) |
| Landing and airbase terms | `0x51a76d..0x51a820` | `native_shore_vectors` | 22 |
| Lookahead terms | `0x51a820..0x51aade` | `native_ahead_vectors` | 44 (+1 equivalents) |
| Best-direction update and the pick | `0x51aade..0x518c2f`, `0x51abec..0x51aca2` | `native_pick_vectors` | 48 |

What the blocks do: the **tile gate** takes the neighbour tile (the table offsets, the column wrapped), skips it when off the map, not landable (`0x57073a`), ocean for a land unit or
(for a sea unit) land without a foreign stack, and finds the tile's stack unit `-0x50` and owner `-0x74`; the **tile score** draws `rand(0, 4)` (or the terrain-based `rand(0, 2)` terms
for a unit with a clear step byte) and adds the role's stack terms (own stack, threatened tile) or the terrain and city-distance terms (empty or foreign tile); the **direction
penalty** takes twice the squared turn from the unit's last step off the score (an air unit draws instead); the **territory score** weighs the tile's claimant and a nearby foreign
city by treaty, attitude (`0x4546ae`) and reputation; the **foreign-stack pre-checks** send an empty tile to the empty-tile scoring, an own stack to the defense term and skip the
tiles a transport or a land unit cannot take; the **standing** block keys on the treaty with the owner (attitude, reputation and `rand(0, 19)`) and values a lone role-6 stack next to an
own city at 60; the **stack capture** seizes a lone fortified stack of a civ at peace (`0x4a7eb3`, reported); the **attack evaluation** chooses the stack's defender (`0x53fa30`, reported), reads the combat odds probe (`0x541425(unit, dir, 0)`, reported), scales it by the stacks' costs, roles, hit points and notes and adds four times it to the score, or takes a lone fortified stack with a draw; the **empty-tile scoring** values a city of another civ (999 when it may be seized) and a goody hut (+20), the **landing and airbase terms** add 10 for the home water body and skip a foreign airbase, the **lookahead terms** score the tile four steps ahead and its neighbours (unseen land 8, ocean 2, units, terrain); the **update** keeps the best scaled score and direction and the **pick** after the
loop turns a move that would leave too few moves, or a best score that is not the best raw one, into direction 8.

The direction-loop and dispatcher probes put a live unit in slot 0 in 8-32% of their cases (track B5; shares in each report json's `slot0` field). The `dir` and `dispatch` kernels take no
unit list, so slot 0 there exercises the original's record addressing only.

## The unit AI's settler block and generic role code in sequence (`0x517c24` to the return)

Each block above is replayed from its own sentinel frame. [`tools/ai_whole_check.py`](../../tools/ai_whole_check.py) checks the hand-over between them:
it enters the unpatched civ2.bak routine `0x50ee31` once, at `0x517c24`, from a sentinel frame holding only the locals the preceding section writes, and
lets it run on by itself to the epilogue `0x51b2ba` or to the exit `0x5125a8` ([`ai-whole.json`](ai-whole.json),
[`ai-whole-vectors.txt`](ai-whole-vectors.txt), 2,000 native contexts). [`engine::ai_ferry::compose`](../../crates/engine/src/ai_ferry/compose.rs)
(**not wired**; `native_whole_vectors`, **267 breakages**, 2 documented equivalents, [`mutations/ai-whole.json`](mutations/ai-whole.json)) chains the
block kernels by their stop addresses over one carried frame and compares, per context: the block entries in order (every loop iteration), every frame
local written, the unit record (orders, mission, flags, spent movement, step byte, go-to), the city sizes, the answer in `eax` and the calls with their
arguments, in order. A local read before any write fails the run. All 2,000 contexts replay; **no mismatch in a block kernel** was found.

Sequence coverage: `0x517c24..0x51b2ba`, that is the role-`0x15` settler block, the go-to, role-1 and join-city blocks, the walk set-up, the whole direction loop `0x518c2a..0x51abec`, the
pick, the apply block `0x51aca2` and the finishing block `0x51add9`. Cases reaching each block entry (of 2,000): `0x5125a8` 44, `0x517c24` 2000, `0x518349` 1617, `0x518588` 1403, `0x51890d` 1275, `0x518a71` 1299, `0x518c32` 1299, `0x518e9b` 1130, `0x519484` 1114, `0x519547` 1114, `0x519949` 1112, `0x519b27` 556, `0x519cc9` 421, `0x51a01d` 293, `0x51a634` 302, `0x51a65f` 863, `0x51a76d` 961, `0x51a820` 960, `0x51aade` 960, `0x51abec` 1299, `0x51aca2` 1116, `0x51add9` 1941, `0x51b2ba` 1956. `0x518349` is covered as reached from `0x517c24`, not entered on its own: for a role other than `0x15` the settler block reads that role, writes nothing and jumps there. 488 cases have role `0x15`; 383 end inside the settler block. The go-to
`0x505b1f` runs natively and the driver models its record writes (orders `0x0c`, mission, destination), which the finishing block then reads. A live unit
is in slot 0 in 582 of the 2,000 cases.

What the composed replay does **not** check: `0x50ee31..0x517c24` (the prologue and every section before the role-`0x15` block), and the sea-domain pass
behind `0x5125a8`. The entry locals are drawn independently, so combinations the preceding code could not produce are included, and relations it enforces
between them are not checked. Part of the draws are focused
(the sea-pass exit, the role-1 want mask, empty foreign cities, the two captures, the arrival, a go-to unit at the walk, the settler block with its gates open), added where a driver mutation
survived for lack of cases. The world does not change during the loop: the capture `0x4a7eb3`, the remover `0x56c652` and the city refresh are
recorded stubs.

One branch of the `strike` kernel has no counterpart in the original: `if def < 0 { return }` after the defender choice. The original does not test the
answer of `0x53fa30` and reads the record before the unit table. The chooser answers -1 only for an ocean tile whose stack holds no sea or air unit (a
state the game does not produce), so the probe's chooser stub answers a member of the asked stack, as the block probe's does.

## The unit AI's dispatcher (`0x51b2bf`)

The routine that runs the unit AI for one unit: [`tools/ai_dispatch_check.py`](../../tools/ai_dispatch_check.py) ([`ai-dispatch.json`](ai-dispatch.json), [`ai-dispatch-vectors.txt`](ai-dispatch-vectors.txt))
calls the unpatched civ2.bak routine whole (`Original.call`) over 2,000 random units with the view refresh `0x46d7ed`, the unit AI `0x50ee31`, the role-2 site test `0x56af1f` and the job test
`0x4a399a` recorded and answering as the case says, and the moves left `0x568f99` and the spend-all-movement `0x56cddc` native,
[`engine::ai_ferry::dispatch`](../../crates/engine/src/ai_ferry/dispatch.rs) (**not wired**; `native_dispatch_vectors`, **22 breakages**
([`mutations/ai-dispatch.json`](mutations/ai-dispatch.json))): a unit with movement spent on go-to orders (`0x0c`) whose type holds nothing skips the AI unless it is a role 2 unit whose tile the
site test accepts; a unit the AI answered 0 for with moves left, or one that did not run the AI, is finished: with no job (`0x4a399a`) its movement is spent.

## The computer civ's unit loop (`0x51b414`)

The loop that runs the dispatcher for every unit of the current civ: [`tools/ai_loop_check.py`](../../tools/ai_loop_check.py) ([`ai-loop.json`](ai-loop.json),
[`ai-loop-vectors.txt`](ai-loop-vectors.txt)) calls the unpatched civ2.bak routine whole (`Original.call`) over 2,000 random worlds of up to 16 unit slots with the dispatcher `0x51b2bf` replaced by a
script of effects (nothing, movement spent, new orders, a changed unit count), the site test `0x56af1f` and the view calls `0x5b0a5c`/`0x468ade` recorded, the map selection `0x56e2c3` recorded, and the
unit test `0x56ca80`, the stack counter, the ocean test and the spend `0x56cddc` native (the idle `0x40d510` and the sound `0x490851` are the harness's no-op stubs),
[`engine::ai_ferry::units_loop`](../../crates/engine/src/ai_ferry/units_loop.rs) (**not wired**; `native_loop_vectors`, **53 breakages**, 3 documented equivalents
([`mutations/ai-loop.json`](mutations/ai-loop.json))). Two passes run over the slots from the highest down (a network game ends the loop when `0x65bbf8`/`0x65bbe5` is set): a live unit of the civ is run
(`0x51b2bf`) while the unit test holds, until the dispatcher changes the unit count or the run count passes twenty (the twenty-first run, or the eleventh of a unit that counts two a run) and its movement is spent; the scenario case skips non-air units in the first pass; in the first pass only, a
transport at sea with a stack and no moves left is run once more when its cargo flags meet the civs present or the site test accepts (#744). A unit on another map is unlinked from its stack by the stack walkers
(`0x568860`), so the probe puts only lone units on another map. About a quarter of the cases put a lone unit of the civ in slot 0, which the native allocator can hand out (#741).

**Where the unit AI stands.** `0x50ee31`..`0x51b2be` and the dispatcher and computer loop are ported block by block and replayed against native vectors; the human player's
unit loop `0x473127` is ported below; the code from `0x517c24` to the return is also replayed in sequence (above); what is not:
a composed replay of `0x50ee31..0x517c24`, and the wiring into the engine (the owner's call).

## The human player's unit loop (`0x473127`), wait loop (`0x4734b9`) and turn (`0x47355b`)

The loop that runs the dispatcher for the human player's automated units, and the two routines around it. [`tools/ai_human_loop_check.py`](../../tools/ai_human_loop_check.py)
([`ai-human-loop.json`](ai-human-loop.json), [`ai-human-loop-vectors.txt`](ai-human-loop-vectors.txt)) calls `0x473127` and `0x4734b9` whole (`Original.call`) over 2,000 random unit tables;
[`tools/ai_human_turn_check.py`](../../tools/ai_human_turn_check.py) ([`ai-human-turn.json`](ai-human-turn.json), [`ai-human-turn-vectors.txt`](ai-human-turn-vectors.txt)) calls their caller `0x47355b`
whole over 2,000 more, with both loops native inside it. The world is a bare table of 16 units (slot 0 live in most cases) and 8 unit types. The dispatcher `0x51b2bf`, the order pass `0x4a399a`, the message
pump `0x40bf70`, the tutorial's `0x472ce8` and `0x477090`, and in the turn the next-unit choice `0x4728c3` and the cursor modes `0x472ada`/`0x472864` are recorded stubs that take the case's script: an answer and
one effect on the state (movement spent, orders, the automated mark, another active unit or none, a changed unit count, a gate). An exhausted script ends the turn. All other callees are recorded with their arguments; the unit
test `0x56c960`, the moves left `0x568f99` and the spend-all-movement `0x56cddc` run natively. Port: [`engine::ai_ferry::human_loop`](../../crates/engine/src/ai_ferry/human_loop.rs) (**wired for automated units by `native_ai::automated`**;
`native_human_loop_vectors`, `native_human_turn_vectors`; **183 breakages**, all killed, and 4 documented equivalents, [`mutations/ai-human-loop.json`](mutations/ai-human-loop.json)).

- **Unit loop.** It serves the active unit `0x60764e` while the unit test holds (alive, on the map, of the civ `0x607655`, orders not 2 or 3, movement left, flag `2` of `+6` clear), the waiting flag `0x5d1574` is set or the resume byte
  `0x5dd1c4` is 2, the turn and the game run (`0x5f5a6c`, `0x5d156c`), the unit count `0x607666` is unchanged and the player's civ `0x67a6e0` is present (`0x60765b`). An automated unit (bit `0x8000` of `+6`) runs the dispatcher; after the
  **twenty-first** run (`inc`, `cmp 0x14`, `jle`; every spend in the vectors follows 21 dispatcher calls) its movement is spent. Another unit runs `0x4a399a`, and when that answers 0 the pump `0x40bf70` gives the player the keyboard. The answer is 1 when that
  happened. With no round run, no unit is active afterwards (`0x60764e` = -1).
- **Resume.** The move routine sets `0x5dd1c4` to 2 (`0x54f402`, read only). The loop then sets the waiting flag again and clears it in the same round unless the active unit is on go-to orders (`0x0c`).
- **Native quirk.** The automated test, the order pass and the spending use the slot that was active when the loop began (`[ebp-0x1c]`, not updated in the loop); the unit test and the go-to test read `0x60764e` each round.
- **Tutorial, not debugging.** The block behind `0x60763b & 1` is the tutorial: the boxes come from the file named at `0x5d0a14` ("TUTORIAL"), and `0x5d5180` is "DAMAGE". For an idle unit that is not automated, a role-5 unit that can move gets the settler advice
  `0x472ce8` (read, **not ported**: keys FERTILE, TAXES, BUILDCITY, EXPAND1, MINING, IRRIGATE, ROAD in the data beside it); any other attacker with 5 or more damage gets the box once below a third of its hit points (`0x607644` bit `0x80`) and once from a third
  (`0x40`, which sets both bits), when `0x6031b8` is 0 and its type has no range. The bits are set even when the box is held back.
- **Wait loop.** `0x4734b9` pumps messages while there is no active unit, until the waiting flag, the turn, the game, the cursor mode `0x67a6e8` (must be 0) or the unit count changes.
- **Turn.** `0x47355b` starts with no active unit, then per round: chooses the next unit (`0x4728c3`) unless the active one can go on, is on the current map and the unit count is unchanged, else shows it; runs the unit loop or, with no active unit, the wait loop; and stops when
  the turn or the game ends or the player's civ is gone. With no unit left, the player given the keyboard earlier, `0x60763b & 0x40` clear and mask `2` of `0x60763e` clear, the turn ends at once. At the end, when `0x607652` is not 0, every live unit of the civ has its
  movement spent. A game that has ended (`0x5d156c` = 0) skips the whole end.
- **Native quirk.** The turn's postponed network calls (`0x5d4f80`, 8 marks) are meant to test the marked civ, but the mark is cleared before it is read (`0x4735e2`, then `0x4735f5`), so civ 0 is always tested; ported as is.

Not established: what the callees recorded by address do (`0x450421`, `0x5b0a5c`, `0x5346be`, `0x4bf9b6`, `0x524466`, `0x45a4b0`, `0x41af00`). `0x4a399a` is ported elsewhere (`engine::unit_orders`) and is a scripted answer here.

## Ending a game (#97)

`victory.json` and `victory-vectors.txt`: the original's final score `0x486a80`, date limit `0x473e70`,
destroyed-civ test `0x48bb52`, rating `0x42c848` and the keep-playing dispatcher `0x4740f9`, run under Unicorn on synthetic worlds
(`tools/victory_check.py`), replayed by `native_victory_*`.

The restart of a destroyed computer tribe (`engine::restart`) composes the probe-checked new-civ kernels; its wiring
is covered by `restart::tests` and by `mutations/tribe-restart.json` and `tribe-restart-endings.json`, not by a probe.
The inputs the world does not hold and the policy for each are in `docs/tracks/fragments/M.md`.

## City population figure (#463)

`tools/population_text_check.py` executes unpatched `civ2.bak` `0x42fb9b` (a city's count: the sum 1..size, at least 1), `0x42fc04` (a civilization's total,
1..32000), `0x42fd7d` and `0x42fcc9` (the text: the count, with a thousands comma from 100 on, followed by `0,000`) on synthetic city records, for sizes 0..127
and four civilizations: `population-text.json`, `population-text-vectors.txt`. So the figure is 10,000 × n(n+1)/2 at every size (10,000 at size 0, which no live
city has). `city_population_matches_the_native_text_at_every_size` holds the client to it. The client does not clamp the civilization total at 32000.

## Scenario source recovery through both clients (#371)

`tools/check_scenario_recovery.py` (with `check_scenario_recovery.cjs`) copies the install to a private folder, saves an `Original/Ph_Auto2.SAV` checkpoint in
Chromium, overwrites the save and restores in Chromium, removes it and restores in SDL on a private Xvfb; both re-saved checkpoints equal the first byte for byte,
and without the private `.scenario-inputs` copy the restore fails. `scenario-source-recovery.json` records lengths and SHA-256 values of one run; the checkpoint
hash differs between runs because scenario entry draws a random seed.

## City window icons (#568)

`client-atlas-v4.json` adds 71 `Icons.bmp` crops to v3: the yield icons 10x10 at (49, 334) food, (60, 334) shield, (71, 334) trade and (82,
334) "no output" (sprite arrays `0x5ee0f0`, `0x5efac8`, loaded at `0x43c3c7`), and `improvement-1..67`, 36x20 cells at `(343 + 37 * (id %
8), 1 + 21 * (id / 8))`. The radius map's layout is read from `0x4de52e..0x4de8c7`: worked squares only (`0x4c135f`), counts food
`0x653838`, shields `0x65383c`, trade `0x653840`, step `0x51b770(n, icon + 1, width - 2 * margin)`, centred, one row. The 15x15 size at the
reference window matches `docs/manual/screenshots/original/city.png` (nearest-neighbour 150% of the 10x10 cells).

## City rename, unit popup and Game Options (#561, #610)

Read statically from `civ2.bak`, not executed. Rename: the city window's key (`0x4edd41`) calls `0x4ecf8a`, which for the human's own city
opens `@RENAMECITY` through `0x41b1f0(name, 15, current, out)` and copies the result into the record name (`0x5fd150 + 0x22`); the dialog
`0x4f68bb` rewrites leading spaces and tabs to `_` (`0x4f695b`). Unit popup: `0x4e5643` builds `Unit Information` with, among others,
Disband and "Activate and Close". Ours accepts 1 to 15 printable Latin-1 characters and refuses an empty name, which the original's caller
does not check. Game Options: two of `@GAMEOPTIONS`'s rows are offered; the original's defaults are not established.

### City pictures by style and era (#567)

`client-atlas-v5.json` adds to v4 the 28 crops `city-<row>-<column>` of the `Cities` sheet: rows 0..5 at y = 39 + 49 row and row 6 at y = 347, columns at x = 1 + 65 column, each 64 x 48. The 301 sprites of `client-atlas-v4.json` are byte-identical in it, and row 1's first two columns equal the two pictures `city-0` and `city-1` used until now. The tests read v5.

## Installation identity: Test of Time and Multiplayer Gold Edition (#789, #776)

Read from the files, nothing executed. `tools/install_inventory.py` identifies an installation by content;
[installations.json](editions/installations.json) holds the hashes and build facts of the four roots found on
2026-12-24, without paths. A build is "recognized" only when its whole-file SHA-256 is in the tool's table.

- **Test of Time 1.1, unpatched** (`civ2.bak`, 2,119,680 B, SHA-256 `f9d20fc0…1fd14`): the embedded string
  `1.1.0  Test of Time  07-Sep-99` at `0x5d1594`, PE linked 1999-09-21, seven sections, the import list
  `docs/environment.md` records.
- **ToTPP-patched ToT** (`civ2.exe`, 2,120,192 B, `dbbd24d8…1c00b4`): the same code byte for byte. It differs
  from `civ2.bak` in 21 header bytes (one more section, the entry point) and 512 appended bytes of a `totpp`
  section; zero bytes differ inside `.text`. `TOTPP.dll` carries version resource 0.18.4.0 and imports the
  Visual C++ 2015-2022 runtime (`MSVCP140.dll`, `VCRUNTIME140.dll`). So an analysis of `civ2.bak` describes the
  code the oracle rig runs; the patch adds hooks at run time.
- **MGE, patched** (`civ2.exe` of the installation, 2,489,344 B, `fc8af192…f40c6b`): `5.4.0f Multiplayer
  26-March-99` at `0x62806c` and `Patch 3` at `0x62808c`; PE linked 1999-04-08. The shipped `Readmev13.txt`
  calls this "Patch Version 1.3, Internal Version 5.4.0f Multiplayer 26-March-99". `Civ2Map.exe` beside it says
  `5.3.0f Multiplayer 1-February-99`.
- **MGE, as shipped on the disc** (`civ2.exe` of the installer payload, 1,970,688 B, `f5196e31…b04c40`):
  `5.2.5f Multiplayer 16-November-98` at `0x5b2dac`, PE linked 1998-11-16, no patch string. Its `Game.txt` and
  `Labels.txt` differ from the patched installation's; its `RULES.TXT` is the same file.

**Is the installed MGE the build OpenCiv2 Cleanroom targets?** By version, patch level and every companion
file the Cleanroom hashes, yes; by the executable's own hash, no.
[mge-cleanroom-correspondence.json](editions/mge-cleanroom-correspondence.json), from
`tools/openciv2_reference.py --check-mge` against `PeterJohnson/openciv2-cleanroom` `b7b57c01`:

- Of the nine files its documents cite by SHA-256, eight are byte-identical to the installation
  (`RULES.TXT`, `Game.txt`, `Labels.txt`, `ADVICE.TXT`, `CITY.GIF`, `cv.dll`, `mk.dll`, `ss.dll`).
- Its `civ2.exe` is cited as `edd3cead…120c5c`; ours is `fc8af192…`. The Cleanroom says only that it was "the
  supplied Linux installation" and publishes no size or link time for it, so the cause is **unknown**.
- The specifications cite 1,360 addresses; 1,116 lie inside this build's `.text`, and 1,109 of those begin an
  instruction in a linear disassembly of our file (99.4%; the seven others are listed in the record). The
  unpatched disc build as a control: 272 of 976 (27.9%). The openciv2 reconstruction's committed data image
  (`data/image/data.bin` at `8b446f5`) equals this build's `.data` byte for byte.
- Reading: the two executables are the same program build, and whatever differs does not move code or data
  (another package of the same patch, a byte-patched copy, or header and resource bytes are all still open).
  The Cleanroom's addresses can be read in our build. This says nothing about whether either implementation
  behaves like the original.

```sh
python3 tools/install_inventory.py --edition tot --root "$CIVTOT_HOME" --out /tmp/tot.json
python3 tools/install_inventory.py --edition mge --root "$CIVMGE_HOME" --out /tmp/mge.json
python3 tools/openciv2_reference.py --check-mge "$CIVMGE_HOME"   # needs the Cleanroom checkout
```

## The production switch in both originals (#792, #778)

`tools/edition_switch_check.py` runs, under Unicorn, the three native routines behind the shields left after a
production change in two executables: ToT 1.1 (`civ2.bak`, `f9d20fc0…`) and MGE 5.4.0f Patch 3 (`civ2.exe`,
`fc8af192…`). Nothing is launched. Every operand address is read from each executable's own bytes; only the three
entry points are typed in (ToT's from `tools/city_production_check.py`, MGE's from the Cleanroom's C06). The
Cleanroom's formula (C06) and the engine's expression (`city_production.rs` `retained_shields`) are evaluated as
formulas, not run. Record: [production-switch.json](editions/production-switch.json).

- **Category of an item** (58 bytes in each build, one byte different, the comparison value): units are items
  0 and up; ordinary improvements are items −35…−1 in ToT and −34…−1 in MGE; everything below is the third
  category.
  Number −35 is an ordinary improvement to ToT and not to MGE, because it is another item: ToT's list has one more
  improvement at 35, the Transporter, and its later numbers are one higher. Matched by name, no item changes category
  ([item-numbering.json](editions/item-numbering.json), `tools/edition_items_check.py`).
- **Snapshot** (81 bytes): `savedCategory = category(city.item)` and `savedStock = (signed) city.shields`, the
  same logic over a city record of 92 bytes in ToT (`0x5fd18b`, `0x5fd16e`) and 88 in MGE (`0x64f379`, `0x64f35c`).
- **Switch** (106 bytes, 21 bytes different, all addresses): with difficulty 0 or an unchanged category the saved
  stock is returned; otherwise `savedStock − (unsignedLow16(savedStock) × penaltyPercent) / 100` with a signed
  truncating division. Fourteen cases run in both builds and equal the reading of the instructions: 101 at 50 %
  gives 51; a stock of −1 gives −32768; 40000 gives 20000; 65535 gives 32768; a penalty of 150 is not suppressed.
- **Four sources:** both originals, C06's formula and the engine's expression agree on every case inside the
  engine's 16-bit stock. The one difference between the editions is the boundary: item −35 after an ordinary
  improvement keeps 101 in ToT and drops to 51 in MGE; C06 (written for MGE) says 51 and the engine (ported from
  ToT) says 101.

Not shown: the city window's own path in play, the ToTPP runtime, any other rule.

```sh
CIVTOT_HOME=... CIVMGE_HOME=... python3 tools/edition_switch_check.py
python3 tools/edition_switch_check.py --check docs/evidence/editions/production-switch.json
```

## Eight rules run in both originals (#778, #779, track P)

Each case runs the same native routine of ToT 1.1 (`civ2.bak`) and MGE 5.4.0f (`civ2.exe`) under Unicorn on one authored
state. `tools/edition_pair_check.py` aligns the two programs' instructions and learns which operand and which record
stride stand for which; `tools/edition_world_check.py` writes the state through that. Every context runs twice in each
program. The specification and the engine are readings of their text, transcribed into the probe: no C# or Rust runs.

| Case | Routine, ToT / MGE | Contexts | MGE against ToT | Record |
| --- | --- | --- | --- | --- |
| S02, an event consumed once | `0x4d3ae8` / `0x4fc3ae` and six checkers | 3,416 | divergent | `editions/case-S02-event-once.json` |
| A02, a computer city's build choice | `0x47e26b` / `0x498e8b` | 2,860 | divergent in one recommendation, by a stray stack byte | `editions/case-A02-ai-build.json` |
| C05, food and growth | `0x4cb01d` / `0x4f0a9c` up to production, `0x4c19e0` / `0x4e7eb1` | 1,750 | shared | `editions/case-C05-growth.json` |
| C03, corruption and waste | `0x4c35a2` / `0x4e989a`, `0x4c5268` / `0x4eb4ed` | 2,465 | shared | `editions/case-C03-corruption.json` |
| C04, moods | `0x4c5268` / `0x4eb4ed`, `0x4c998e` / `0x4ef578` | 1,967 | shared | `editions/case-C04-mood.json` |
| U06, a battle with fixed draws | `0x541425` / `0x580341` | 1,600 | shared | `editions/case-U06-combat.json` |
| U02, one step's cost | `0x54c69b` / `0x59062c` | 2,400 | divergent: an airbase and the road discount | `editions/case-U02-step.json` |
| F04, turn order and calendar | `0x47433c` / `0x48b340`, `0x4725c8` / `0x489553`, `0x4709d1` / `0x487a41`, `0x46da89` / `0x484fec` | 2,150 | divergent: ToT's own event phases | `editions/case-F04-turn-order.json` |

What each case leaves open is in its record (`bounds`, `unknown`). No game window was opened and nothing ran under Wine.
The matrix of all families is `editions/editions-matrix.json`, shown in `docs/comparison-method.md`; its "likely shared"
rows are static reading (`tools/edition_static_check.py`: 2,176 routine pairs found through the call graph, 1,901 of them
at least 90 % alike).

A trap for any Unicorn probe that runs a routine more than once: a block translated before a hook was added runs without
that hook. The first run of the S02 case silently observed nothing for that reason; `Native.run` now flushes the
translation cache after it adds its hooks.

## Pollution and global warming (W05, #23)

`tools/pollution_check.py` executes six routines of the unpatched `civ2.bak` on synthetic maps, 2,000 contexts in all:

| Contexts | Routine | What it settles |
| --- | --- | --- |
| 300 `shield` | `0x4c3919(city)` | the pollution intensity `0x653804` |
| 800 `city` | `0x4ca17c(city)`, with `0x570aba` and `0x570b62` | risk, candidate tile, placement, meltdown and its blast |
| 150 `tally` | `0x4c109f(city)` | the polluted tiles a computer civ's city adds to `0x607660` |
| 350 `update` | `0x46fa3e()`, with the map switch `0x56e2c3` | the warming pressure on one to four maps |
| 100 `warm` | `0x46fa3e()` with `0x46f6a7` | the same on one map, terrain included |
| 300 `terrain` | `0x46f6a7(severity, map)` | the terrain pass |

Run unchanged: the tile and city accessors and setters, the improvement, advance and wonder tests, the clamps and the CRT `rand()`
(seeded; its state after the call is compared). Replaced: notices, view and window calls, redraws, the blast's animation, the picture
loop of the map switch and, in `shield`, the waste stage after the intensity is stored.

* **Intensity**: the shields before waste over 1, 2 (Hydro or Nuclear Plant, Hoover Dam) or 3 (Recycling Center), less 20, or 0 with a
  Solar Plant; plus size x factor / 4. The factor counts Industrialization, Automobile, Mass Production and Plastics; when not 0, one more
  without Sanitation, one less with Environmentalism, one less with a Solar Plant; 0 with Mass Transit. It can be negative.
* **City** (human civs only): `rand() % (256 - advances * difficulty / 2)` must be below twice the intensity; then one of the twenty
  tiles around the city is drawn, and nothing happens when it is off the map, ocean, impassable, a city or airbase, or polluted. A scenario with
  its no-pollution flag sets both numbers to 0 but still draws. Then, in disorder, with a Nuclear Plant and without Fusion Power,
  `rand() % (6 - difficulty) == 0` (always from difficulty 5) melts the plant: tile effects as for a nuclear weapon, no unit dies.
* **Pressure**, per map: `p = polluted - tally + tally / 2`, shared by the human civs (rounded up); the target is
  `2p - 4 x times warmed - Solar Plants on the map`; the pressure moves one step towards it, stays in 0..99, warns at 12 when `p > 6`
  and warms the map above 16, back to 0.
* **A native quirk with several maps**: the map switch before a notice writes the old live counters over the step just made on the map
  that was current, so that map loses the step (and, if it had just warmed, the count of it).
* **Terrain**: a desert, plains, grassland or forest tile whose sea neighbours count at least `7 - severity` (four of the eight
  directions count twice) becomes swamp, forest jungle, and loses irrigation and mine; otherwise tiles with
  `(3x - 3y) & 7 == severity` dry to desert or plains. An unowned tile it changes gets owner 0.

*Static*: the arguments of the drying branch's setters, which are passed in another order than
the coast's (the current map where the map belongs). The only caller switches to the map first, so both are the same map there.

`engine::pollution` replays all contexts (`native_*` tests). Mutations: 81 of 81 killed.

**In the turn** (`tools/pollution_turn_check.py`, *native probe*, 1,600 contexts, `pollution-turn.json`): whole city phases `0x4cb01d` (800), round closes `0x4702fc` up to the new turn number
(300), clean-up jobs (200), loads (200) and scores (100). A person's city pollutes between research and upkeep, with the intensity of the last totals pass (after a forced anarchy the last own city's); a computer
civ's city tallies once, at the second totals pass; the round close runs barbarians, warming, power, history, and on turn 0 nothing but the number. The loader drops the file's live counters for map 0's row, and
the score reads that row. `engine::pollution` replays all of them through `run_city_phase`, `finish_round`, `work_terrain_job`, `Warming::load` and `score_inputs` (`native_turn_*`).
Replaced: notices, views, sound, the blast's animation, the file reads and map memory of the loader, and in contexts with a computer civ's discovery what the advance grants and which item a city picks.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/pollution_turn_check.py --report docs/evidence/pollution-turn.json \
  --vectors docs/evidence/pollution-turn-vectors.txt
```

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/pollution_check.py --report docs/evidence/pollution.json \
  --vectors docs/evidence/pollution-vectors.txt
```

**Both originals** (`tools/pollution_editions_check.py`; *native probe*): the same contexts in MGE 5.4.0f, Patch 3, stored in track P's
case format as `pollution-editions-<case>.json`. Verified shared: `intensity` (300), `pressure` (149, one map), `pressure-and-terrain`
(100), `terrain` (300). Divergent: `blast-fallout` (ToT pollutes every land tile of a blast, MGE spares each on `rand() % 3 == 0`; 98
of 100 blasts differ), `tally` (25 of 150: ToT takes flags `& 0x82 == 0x80` for pollution, MGE the bit `0x80` alone) and `city` (173 of
800: 158 contain a blast, 15 agree once impassable terrain and flags `0x82` are taken out). ToT counts per map, MGE has one set.

## Computer purchase phase (C06, #792)

Track E7 calls this kernel after ordinary production and before support in generated `original-units-1` city turns. Track X answers the purchase's emergency chooser call. The [purchase gate probe](ai-purchase-gate.json) records five original continuations around the funded size-one Settler at difficulty zero. The [E7 fragment](../tracks/fragments/E7.md) records the scope and campaign observations.

`tools/ai_purchase_check.py` executes the block `0x4c821f..0x4c8b58` of the city production routine `0x4c6208` with the routine's frame
supplied: 2,000 contexts. Run unchanged: the landmass `0x5701fc`, the occupant `0x57054f`, the clamp `0x566a30`. Answered by the case and
recorded: the production chooser `0x434d81(city, 99)`, asked when the city is empty or lost a defender (flag `0x20`), the spaceship test
`0x487cfd` and the space-race test `0x5537c9`.

* The budget is a share of the civ's gold; later rules replace earlier ones: 1/64 for a unit whose role is the landmass policy (0, 1 or 4)
  when shields came in; for a wonder 1/64 behind the humans in its group of seven, 1/128 level, 1/256 ahead, doubled from 2,500 gold;
  1/128 for a spaceship part or Capitalization when a human has a ship, doubled in a space race; 1/8 for a started improvement in disorder, a
  started unit in an undefended city or a started Palace; 1/16 for a started Nuclear Missile when the civ has none. Above 2,000 gold, 1/512 more.
* It is cut to what the item still needs. **An overfull box is cut back and paid for**: the clamp's lower bound is the budget.
* One gold per shield, less `difficulty x shields / 10 / (8 - rank)`; when richer than the civ in `0x607771`, half of that
  from 1,000 gold and none from 2,000.

`engine::ai_purchase` replays them (`native_ai_purchase_vectors`). Mutations: 43 of 44 killed, one equivalent. The block in MGE
(`0x4ee5eb..0x4eeecf`, `tools/ai_purchase_editions_check.py`, `ai-purchase-editions.json`, track P's format) gave the same result in all 1,841 shared
contexts, with the improvement numbers from ToT's 36th on one lower. Left out: 159 contexts with an item MGE lacks.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/ai_purchase_check.py --report docs/evidence/ai-purchase.json \
  --vectors docs/evidence/ai-purchase-vectors.txt
```

## NOSCHISM and the civil war's gate (#799, #16)

`tools/no_schism_check.py` gives 1,535 event texts, written by the probe, to the original's own parser `0x4d3e44`, then calls the gate `0x4d38ef(victim)` up to
five times on the records it made (4,522 calls: 3,259 prevented, 1,263 allowed). The gate has one caller, the civil war `0x53b99f`, which asks it first.

* An event prevents the war when its `defender` is the victim or `ANYBODY`. SOMEBODY, EVERYBODY, ANYONE, the Trigger words and unknown names are
  accepted by the parser and match nobody.
* **A spent one-shot event still prevents the war**; only its actions do not run again (567 calls had spent matches only).
* Every matching event runs, in file order. DELAY defers the actions, not the refusal.
* `@AND` is not asked: a NOSCHISM half acts alone, runs the event's actions and does not activate the event. NOSCHISM in both halves runs them twice, or once
  with JUSTONCE.
* With `defender=ANYBODY`, `TriggerDefender` stays the wildcard and names nobody: money to it goes to no civ. UNITKILLED (track P's S02) and CITYTAKEN (static) put the
  real party there. `TriggerAttacker` is 0, the barbarians.

Run unchanged: parser, civ lookup, gate, dispatcher, ChangeMoney, C library. Replaced: file opening, closing and `fgets`, the allocator, the civ-name
reader (made-up names), message boxes, the debug log; DELAY's queue is recorded. Not tested: actions other than ChangeMoney, network games, a running game.

`engine::no_schism` replays all of it from the same texts through `tot_kit::parse_events` (`native_no_schism_vectors`); 26 of 26 mutations killed. 

Wired since #799: `WorldState::capital_phase_with_events`. `tools/no_schism_capture_check.py` runs the capture routine `0x53c765` up to `0x53d2ee` with an
events file read by the original's parser (1,500 captures, 590 ask the gate, 353 prevented). Order: treaty bits, the gate and the events' actions
(`0x53cc00`), the loot (`0x53cc52`). After a prevented war no Palace is bought and the victim's central city `0x53b6ba` starts one (`0x53d2e6`). A capital
cannot be incited (`0x4a4d03`), so only a step and a paradrop reach the gate. Replaced: the war after its gate, MAKEAGGRESSION, notices, the player flags.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/no_schism_capture_check.py --report docs/evidence/no-schism-capture.json --vectors docs/evidence/no-schism-capture-vectors.txt
```


```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/no_schism_check.py --report docs/evidence/no-schism.json --vectors docs/evidence/no-schism-vectors.txt
```

## Map-link transit (#22, #183)

`tools/map_transit_check.py` executes `0x57393c(unit, x, y, map)` whole, with nothing replaced, on four small maps: 2,000 contexts, 592 allowed. The probe supplies
the link table `0x5f5380` (count `0x5f5a94`), the tiles, the impassable terrain of each map, four unit types and one stack.

* No with field F of `@UNITS_ADVANCED` 0, or on a tile with a city that anybody owns.
* For each link whose bit field F has, in order: the other map must not be barred by field B of the type, nor, when the type has a hold and the stack more than
  one unit, by that of any unit of the stack; no foreign unit and no owned city may stand there; the terrain must not be impassable (unless field G has
  `0x10`); and both tiles must be sea or both land, unless the unit flies. The first link that passes answers yes.
* **Native quirk**: the "barred" mark is never cleared, so one usable link to a barred map refuses all links after it.

Not reached: link entries outside -1..3 and more than 16 links (the loader `0x413f3d` makes neither, *static*), a broken stack list.

`engine::map_transit` replays all contexts (`native_map_transit_vectors`); 37 of 37 mutations killed, two equivalents. **Not wired**: the engine has one map.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/map_transit_check.py --report docs/evidence/map-transit.json --vectors docs/evidence/map-transit-vectors.txt
```

## Choice of map (#22, #183)

`tools/map_choice_check.py` executes `0x573e89(unit, x, y, map)` whole: 2,000 contexts, 824 with a map, 212 with a menu. The arguments x, y and map are not read.

* Reachable are the other ends of the links field F allows; open are those without an owned city, without a foreign unit and with sea or
  land as here (aircraft: either) at the unit's x, y.
* A human gets a menu of the reachable maps, closed ones greyed and the first open one chosen, when there are two or more; a single one is
  taken without a question, or is no map when closed.
* A computer civ takes the only open map, or the first open one from `(turn + unit number) mod maps` on.
* Field B (barred) and impassable terrain are not asked.

`engine::map_choice` replays it (`native_map_choice_vectors`; 43 contexts without the menu's text are checked for the original's answer only); 26 of 26
mutations killed. **Not wired.**

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/map_choice_check.py --report docs/evidence/map-choice.json --vectors docs/evidence/map-choice-vectors.txt
```

## Crossing to another map (#22, #183)

`tools/map_crossing_check.py` executes `0x571fa0(unit, map, mode)` whole on up to about fifteen units and four maps: 2,000 contexts, 913 crossings, 236 of them
with company. Recorded or answered: the refresh, the hut's outcome, the question, texts and redraws.

* Refused, in order: impassable terrain for land and sea units (unless field G has `0x10`), a unit on a tile of another civ, land unit to
  sea, ship to land. A city refuses nobody.
* A crossing costs no movement. A ship takes its cargo (own sentries first, up to the hold; 20 for barbarians; carriers and
  submarines air units and missiles); the group heads the stack there, an unarmed unit goes to the bottom.
* The group's seen-by byte is cleared, then the tile's owner sees it. The current map changes; the refresh explores the new map only (400 contexts).
* Byte `+0xd` keeps the map number. For a unit on automatic orders each crossing counts 1, and 16 when that byte with bit 2 flipped is the
  new map; at 48 the player is asked whether it shall stop.
* A refusal cancels the order; a computer civ's unit loses its movement at the twentieth, one on automatic orders at once.
* Map -1 spends the movement and answers yes.

`engine::map_crossing` replays all contexts with tiles, units, calls and their order (`native_map_crossing_vectors`); 111 of 111 mutations killed. **Not wired.** The report
also lists what the change of map `0x56e2c3` copies.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/map_crossing_check.py --sight 400 --switch --report docs/evidence/map-crossing.json --vectors docs/evidence/map-crossing-vectors.txt
```

## Transporters between maps (#22, #183)

`tools/map_transporter_check.py` executes `0x573c1f(unit, x, y, map)` (1,498 contexts, 500 allowed) and `0x572cbd(1, x, y, map)` (2,000 contexts, 1,421 with a far end) whole, with nothing replaced.
A unit may use a transporter when a link that field E allows joins its two maps, no foreign unit stands at the unit's x, y on the other map, and the terrain
there is not impassable for it. City, sea or land, field B and byte `+11` (except -1, removed) are not asked.

`engine::map_transporter` replays it (`native_map_transporter_vectors`); 18 of 18 mutations killed. **Not wired.**

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/map_transporter_check.py --report docs/evidence/map-transporter.json --vectors docs/evidence/map-transporter-vectors.txt
```

## The strategy pass's tables (#117, track E3)

[`strategy-tables.md`](strategy-tables.md): `0x5063c6..0x50841e` of `0x505df1` and `0x473ac9`, 7,000 native contexts compared on every byte changed in the program's
image. `engine::strategy_tables` replays all of them (`strategy_tables::`); 212 of 212 breakages killed. Called for the policy `original-units-1` (`engine::native_ai`, track E1b).

## The strategy pass's missions (#117, track E5)

[`strategy-missions.md`](strategy-missions.md): the rest of `0x505df1`, before and after the tables: 5,000 native contexts of four parts and 1,000 of the whole routine, compared on every byte changed
in the program's image and the map. `engine::strategy_missions` replays all of them (`strategy_missions::`); 271 of 271 breakages killed. Called for the policy `original-units-1` (`engine::native_ai`, track E1b).

## The odds mode of the battle routine (#117, track E1)

`tools/ai_odds_check.py` ([`ai-odds.json`](ai-odds.json), [`ai-odds-vectors.txt`](ai-odds-vectors.txt)): `0x541425(unit, direction, 0)` of the unpatched `civ2.bak`, 2,000 authored attacks with stacks of up to
three, the defender choice `0x53fa30` with them; every rule callee runs natively, the plan-note routines `0x4792e5` and `0x479afc` are recorded. `WorldState::attack_odds` answers all of them
(`native_attack_odds_vectors`), **53 of 53 breakages killed**. Two equivalents, not in the list: rounding a helicopter's halved defence (it is always even) and a unit
with more damage than hit points on the defending side (it does not exist). Not reached: a stack that cannot defend, the word `0x6031be`, obsolete wonders.

## Real battles with every modifier (#815, track W)

`tools/battle_modifiers_check.py` ([`battle-modifiers.json`](battle-modifiers.json), [`battle-modifiers-vectors.txt`](battle-modifiers-vectors.txt)): `0x541425(unit, direction, 1)` of the unpatched `civ2.bak`,
3,680 battles up to the removal of the loser, 15 kinds with one modifier alone (half of them near misses) and 7 kinds with whatever comes together, attackers of all three domains. Every rule callee runs natively; `rand` is
its own recurrence from the context's seed. `native_battle_modifier_vectors` compares both strengths, both firepowers, the second roll, the defender, the loser, whether its stack dies, the rounds, the draws and the
state of `rand`, both units' damage and veteran bits. **64 of 64 breakages killed** (and 53 of 53 of the odds). Before the change 926 of the 3,160 battles that compare (no treaty short of war, some firepower) came out
differently. Improvement `0x11` is SDI Defense and `0x1b` SAM Missile Battery. In the city of record 0 the three buildings do nothing. Not reached: what follows the removal, an attack of 99 or more (a blast), game flag
`0x10` clear, the word `0x6031be`, obsolete wonders, a person who attacks under a treaty, the messages.

## Population loss after city defense (#824)

The [battle population probe](../tracks/fragments/824.md) records 584 native
contexts of population loss and city destruction after a defeated defender.
Run `python3 tools/battle_city_loss_check.py --check` using unpatched ToT.

## Missile attacks on defended tiles (#823)

The [battle missile report](../tracks/fragments/823.md) records the signed
attack threshold, SDI and the actual losses and fallout of defended-tile
strikes. Reproduce the 121 contexts with
`python3 tools/battle_missile_check.py --check` using unpatched ToT.

## The policy `original-units-1` (#117, track E1)

`engine::native_ai`; an *engine run*, not evidence about the original. [`original-units-campaign-v1.ctc`](original-units-campaign-v1.ctc) is its golden
([`original-units-campaign-v1.json`](original-units-campaign-v1.json)): **a version bump must change its `engine` line too**, as it does for `generated-campaign-v1.ctc`.

Track E1b calls the strategy pass (`native_ai::strategy`); the golden was made again. The 1,000 native contexts of the whole pass run through the engine's own call. [Numbers](../tracks/fragments/E1b.md).

Track E4 admits generated land Settlers to the native unit loop. The [dispatcher probe](ai-settler-dispatch.json) runs the original `0x51b2bf` through `0x4a399a` and `0x4a2560`, with a directed unit-AI answer. It advances 504 standing and 502 newly issued jobs once and advances none on a repeat visit in the same turn. Another 994 cases check an exhausted or refusing unit. The [founding callback probe](ai-settler-founding.json) creates a city in each of the eight positions beside an existing city. The engine replays all 2,000 dispatcher contexts and exercises founding, joining, site selection and job issuance through the live driver. [E4 driver fragment](../tracks/fragments/E4-driver.md)

Track E9 connects naval decisions to the generated campaign. The [ship support probe](ai-ship-support.json) executes the rival-site test and coastal lookup in 2,000 contexts. The [ship prelude probe](ai-ship-prelude.json) runs the stack pass through the transport prelude in 2,000 contexts. The [computer cargo probe](ai-ship-cargo.json) executes 2,400 original computer movements across departures, water-to-water steps and arrivals. The replays and generated comparisons are in the [E9 fragment](../tracks/fragments/E9.md).

Track E10 uses the original's [aircraft](ai-air.json) and [missile](ai-missile.json) routines during an experimental computer turn. The [dispatch probe](ai-flight-dispatch.json) records the original's calls, writes and five exits over 2,000 contexts. The [E10 fragment](../tracks/fragments/E10.md) describes the live path and research limits of the generated games.

Row 6 gives the policy the original's governments, rates and research. The [city pass probe](civ-pass.json) runs 6,000 contexts of `0x4cb01d`, `0x4709d1`, `0x5292d6`, `0x52588e` and `0x4a1ebf`: how a civ likes each government, the rates of a computer civ, its change of government
without Anarchy, and the advance it takes up. `python3 tools/civ_pass_check.py --report ... --vectors ...` repeats it. The findings are in the [row 6 fragment](../tracks/fragments/row6.md).

Row 21 lets the civs of the policy talk. The [talks probe](civ-talks.json) runs 9,000 contexts: whether a civ wants war (`0x525db4`), the exchange of advances (`0x5263ac`), a joint war (`0x52687e`), a talk (`0x526aca`), the ageing of treaties and the whole of `0x5292d6`. The [step probe](civ-talks-step.json) runs 1,500 steps of
computer units onto others under every treaty (`0x54c69b`). `python3 tools/civ_talks_check.py --report ... --vectors ...` and `python3 tools/civ_talks_step_check.py --report ... --vectors ...` repeat them. The findings are in the [row 21 fragment](../tracks/fragments/row21.md).

Row 9 lets a computer civ speak to a person. The [person talks probe](person-talks.json) runs 6,000 contexts: the whole talk `0x450421` with every box recorded and answered, the change of a civ's attitude in its turn `0x529fbd`, and how the civs turn against a person who leads `0x46e354`. `python3 tools/person_talks_check.py --report docs/evidence/person-talks.json --vectors docs/evidence/person-talks-vectors.txt` repeats it.
What is left out is in the [row 9 fragment](../tracks/fragments/row9.md).

The [scenario visits](ai-visit-scenario.json) have the original's unit loop repeat 1,066 and more visits of five installed scenarios, begun with the plans in their files: `python3 tools/ai_visit_scenario_check.py` (`--check` regenerates it).

[`original-units-wide-v1.json`](original-units-wide-v1.json): 192 long games, seeds 1 to 32 at Chieftain, King and Deity, `original-units-1` and `builtin-1`, one row each, and 18 timed pairs, by `tools/original_ai_wide.py` (engine runs). [Row 8 fragment](../tracks/fragments/row8.md).

Track E8 composes the land caravan role-7 decision inside the original unit AI from `0x50ee31` through its return. [`ai-caravan-whole.json`](ai-caravan-whole.json) records seven directed surface inputs that reach all five land exits. The Rust replay compares the role boundary. The original Go To mission and later generic-tail effects are native observations.

Track E8 composes the land diplomat role-6 decision inside the original unit AI. [The probe report](ai-diplomat-whole.json) records 12 directed surface inputs, live advisor results and five land exits. The Rust kernel replays the role boundary. The mission byte and full-function return are native observations.

## The original's site values (row 3, #117)

[`site-fertility.json`](site-fertility.json), [`site-fertility-vectors.txt`](site-fertility-vectors.txt) and [`site-claims-vectors.txt`](site-claims-vectors.txt): the pass `0x40328f` over 60 whole maps and 4,500 contexts of the writes of a founding (`0x4326d7`), a worked tile (`0x4c2b1f`) and a capture (`0x53dc97`), by `tools/site_fertility_check.py`; replayed by `engine::fertility`.
[`ai-settler-live.json`](ai-settler-live.json): 1,501 whole Settler decisions of `original-units-1` games, native against the driver, all equal, by `tools/ai_settler_live_check.py`. [Row 3 fragment](../tracks/fragments/row3.md).

## What a civ starts a game with

[`start-balance.json`](start-balance.json) and [`start-balance-vectors.txt`](start-balance-vectors.txt): 1,200 contexts of the new game's `0x487ea9` and 200 of its end `0x48c668..0x48c7da`, by `tools/start_balance_check.py`; replayed by `engine::start_balance`. The starts are scored; a civ knows one advance for each point it is behind the best, and has a second unit when it is more than three behind.
`Original/Ca_Auto2.SAV` agrees in all five civs. [Fragment](../tracks/fragments/row16.md).

## One Palace, and the first Philosophy of a person

[`palace-philosophy.json`](palace-philosophy.json) and [`palace-philosophy-vectors.txt`](palace-philosophy-vectors.txt): 1,000 contexts each of `0x4c8bae(civ, 1, city)`, of whole city passes `0x4709d1` that finish a Palace, and of `0x4a1ebf` for a person, by `tools/palace_philosophy_check.py`; replayed by `engine::native_ai::civ_pass::tests`. One pass differs by one gold in the road to the capital. [Fragment](../tracks/fragments/row16.md).

### The barbarians' unit AI and the ransom (#876)

[`barbarian-unit.json`](barbarian-unit.json) and [`barbarian-unit-vectors.txt`](barbarian-unit-vectors.txt) retain 3,300 runs of the whole `0x509a51`: removal at the map's edge and far from cities, garrisons, leaders, the weighing of the eight neighbours, pillage, ships that land, attack or sail, and 297 ransoms with both answers.
Aircraft (`0x50b725`) and submarines (`0x50c6d0`) are not run. The unit loop `0x51b414` is static. Replayed by `native_barbarian_unit_vectors`.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/barbarian_unit_check.py --report docs/evidence/barbarian-unit.json --vectors docs/evidence/barbarian-unit-vectors.txt
```

[`barbarian-ransom-pairs.json`](barbarian-ransom-pairs.json) and [`barbarian-ransom-pairs.txt`](barbarian-ransom-pairs.txt) run each of the 297 positions with both answers (`tools/barbarian_ransom_pairs_check.py`): refused, nothing is paid and no stack goes; paid, the gold is exactly the amount asked and 313 stacks go.
`native_barbarian_unit_ransom_pairs` compares treasury and units after `pay_ransom`.

In Fall of Rome (engine run, `429dec.sav`, 12 seeds) the first question is always for Eburacum, for 9,300 to 9,600 gold; the lab's original asked 9,900. The rule is the same, the treasury is not: computer civs of `builtin-1` first take one to three West Roman cities, and the engine
runs every civ's city pass at the round close, before the barbarians, where the original runs a civ's pass (`0x4725c8`) at the start of its own turn, after them. `an_open_ransom_is_answered_in_a_fresh_process` leaves the question open and lets a second process give each answer and play on to the same checkpoint.

### Which pixels of a picture the original leaves out (#878)

[`sprite-key-probe.json`](sprite-key-probe.json) and [`sprite-key-vectors.txt`](sprite-key-vectors.txt) retain 3,000 synthetic pictures and 1,000 colours from `tools/sprite_key_check.py`: the cut `0x58c632`, magenta `0x58bad1`, the unit recolour
`0x58bc6d(0x4150, key)` and `0x5a5970`, run from the unpatched `civ2.bak` with `SetRect`, `IntersectRect`, the allocator, locks and copies replaced. `engine::palette::{hidden_pixels, rgb555}` replay them. That the blitter skips the key anywhere
(`0x58d6b8`) and the loaders' rectangles are static readings. [`client-atlas-v6.json`](client-atlas-v6.json) is the Original atlas under this rule.

### What the installed event files ask for (row 23)

[`event-inventory.json`](event-inventory.json) counts triggers, actions and options of each installed `Events.txt` and lists what the engine lacks.

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_inventory.py --report docs/evidence/event-inventory.json
```

### Whole unit visits (goal row 7)

[`ai-visit-live.json`](ai-visit-live.json): 12,546 whole unit visits of eight `original-units-1` games, every one the loop cut off among them, made again by the original's loop `0x51b414` and compared run by run, by `tools/ai_visit_live_check.py`.
[`ai-visit-staged.json`](ai-visit-staged.json), [`ai-visit-staged-vectors.txt`](ai-visit-staged-vectors.txt): 2,800 staged visits, bribes among them, by `tools/ai_visit_staged_check.py`, replayed by `native_ai::tests::visits_staged`, and the tile byte of a founding. [Row 7 fragment](../tracks/fragments/row7.md). The original keeps its own byte `+0x0b` (who has noticed a unit) in these visits, and it is compared for every unit; see the [fragment](../tracks/fragments/noticed-byte.md).

**Closed terrain** (row 29): who may step onto terrain the rules close, 1,700 contexts of the move routine, and that a paradrop never asks. `python3 tools/closed_terrain_check.py --check`. Needs both editions' files (`bash tools/cloud_setup.sh mge`), runs ToT only.

**City names** (row 30): [`city-names.json`](city-names.json), [`city-names-vectors.txt`](city-names-vectors.txt), by `tools/city_names_check.py`: the original's routine `0x4323af` on authored lists, 1,500 contexts, replayed by `native_city_names_vectors`. A tribe's list, then `@EXTRA`, then from the start again; names are not checked for use.

**Spent attackers** (row 31): [`spent-attacker.json`](spent-attacker.json), [`spent-attacker-vectors.txt`](spent-attacker-vectors.txt), by `tools/spent_attacker_check.py`: who is left after an attack, 900 battles through the whole move routine, replayed by `native_spent_attacker_vectors`. A unit whose type is destroyed after attacking is gone after a victory too.

**Road steps**: [`road-steps.json`](road-steps.json), [`road-steps-vectors.txt`](road-steps-vectors.txt), by `tools/road_steps_check.py`: movement with 1, 2, 4 and 5 road steps to a move, replayed by `native_road_steps_allowances` and `native_movement_step_vectors`.

**Late first cities** (#884): [`late-first-city.json`](late-first-city.json), [`late-first-city-vectors.txt`](late-first-city-vectors.txt), by `tools/late_first_city_check.py`: what a computer civ gets with a first city founded late, 800 foundings, replayed by `native_late_first_city_vectors`. The client's atlas manifest is [`client-atlas-v7.json`](client-atlas-v7.json), with the overlays, coasts and mouths of sheets with sixteen terrains (#886) and the later wonders' pictures (#885).

**Caravans ashore**: [`caravan-ashore.json`](caravan-ashore.json), [`caravan-ashore-vectors.txt`](caravan-ashore-vectors.txt), by `tools/caravan_ashore_check.py`: which neighbour a caravan on the sea steps to, 1,200 contexts, replayed by `native_caravan_ashore_vectors`. **Hungry cities**: [`hungry-city-tile.json`](hungry-city-tile.json), [`hungry-city-tile-vectors.txt`](hungry-city-tile-vectors.txt), by `tools/hungry_city_tile_check.py`: the irrigated tile a computer's city without food to spare is given, 1,500 cities. **What cities build in play**: [`production-live.json`](production-live.json), by `tools/production_live_check.py`: the original's production routine on whole positions of three scenarios, 397 of 397 answers equal.

**Soft edges between kinds of ground**: [`ground-edges.json`](ground-edges.json), [`ground-edges-vectors.txt`](ground-edges-vectors.txt), by `tools/ground_edges_check.py`: 600 tiles cut, composed and painted by civ2.bak, equal in every pixel of 15-bit colour (the 120 of sixteen-terrain sheets at ToTPP's places as read statically). The client's atlas manifest is [`client-atlas-v8.json`](client-atlas-v8.json).

**Older editions' files**: [`old-saves.json`](old-saves.json), [`old-saves-vectors.txt`](old-saves-vectors.txt), by `tools/old_save_check.py`: civ2.bak's own loader refuses the versions 0x27 and 0x28, and reads all 48 of ToTEngine's conversions to the last byte, without a difference to the old files in units, cities, tiles and 45 kinds of comparison. The conversion itself is client policy: no original does this step.

**Talks with friends and foes given** (scenario option 0x8000): [`staged-talks.json`](staged-talks.json), [`staged-talks-vectors.txt`](staged-talks-vectors.txt), by `tools/staged_talks_check.py`: 1,000 whole talks and 304 weighings, half of them of allies, replayed by `native_staged_talks`.

**City pictures**: [`city-look-vectors.txt`](city-look-vectors.txt), by `tools/city_look_check.py`: which picture of the `Cities` sheet a city has (`0x53805c`), 1,500 cities and all 56 pictures, replayed by `native_city_look_vectors`. The client's atlas manifest is [`client-atlas-v9.json`](client-atlas-v9.json).

**Every installed scenario by age**: [`scenarios-by-age.txt`](scenarios-by-age.txt), engine runs by `crates/totui/examples/scenario_table.rs`: each scenario of both editions played to its end with each AI in every seat, seed 1.

**The report windows**: [`report-windows.json`](report-windows.json), by `tools/report_windows_check.py`: which of the dark pictures of `Tiles.dll` (50 to 59) each of the ten windows is opened with, and its drawing routine; the ten openers executed. Replayed by `native_report_pictures`. [`top-five-vectors.txt`](top-five-vectors.txt): which five cities F8 lists, 600 worlds; [`demographics-vectors.txt`](demographics-vectors.txt): the thirteen lines of F11 with rank and best, 400 whole windows. Replayed by `native_top_five_vectors` and `native_demographics_vectors` of `engine::demographics`. The client's atlas manifest is [`client-atlas-v12.json`](client-atlas-v12.json), with the advances' icons and all faces. Fragment: [report-windows.md](../tracks/fragments/report-windows.md).

**An event sends units** (the action MOVEUNIT): [`move-unit.json`](move-unit.json), [`move-unit-vectors.txt`](move-unit-vectors.txt), by `tools/move_unit_check.py`: 3,000 event files through the original's own parser and handler, replayed by `native_move_unit_vectors`. The original compares a named unit type with a unit's slot; ToTPP mends it, and so does the engine.

**Scenarios of Multiplayer Gold's last version** (0x2c): [`old-saves-league.json`](old-saves-league.json), by `tools/old_save_check.py --folder`: the original's loader reads our conversion of 27 downloaded files (15 of 0x2c, 12 of 0x28) to the last byte, and its memory agrees with the old files. The files are not installed, so the run needs the reader's own copies.

**Whole talks with a person**, allies included: [`whole-talks.json`](whole-talks.json), [`whole-talks-vectors.txt`](whole-talks-vectors.txt), by `tools/whole_talks_check.py`: 5,000 talks `0x450421`, 1,500 demands `0x52b2a4` and 750 calls for help `0x44b355` of the unpatched program, with advances, third civs and alliances. The format is that of `person-talks-vectors.txt` with the civ and the advance each box names.

**Ground a scenario bars to units**, as the original's unit AI looks at it: [`barred-ground.json`](barred-ground.json), [`barred-ground-vectors.txt`](barred-ground-vectors.txt), by `tools/barred_ground_check.py`: the search for a village or city site `0x5110d3`, the coast direction `0x5057b1`, a ship's exploration target `0x5156f5`, 3,500 contexts.

**An event wipes a civilization out** (DESTROYACIVILIZATION): [`destroy-civ.json`](destroy-civ.json), [`destroy-civ-vectors.txt`](destroy-civ-vectors.txt), by `tools/destroy_civ_check.py`: 30 living civs of five installed worlds, each wiped out by the original's `0x4bc2d3`, equal in cities, units, counts, routes, wonders and the marks on every tile.

**Building in a space race**: [`original-production-race-vectors.txt`](original-production-race-vectors.txt) (600 contexts of the improvements, `tools/original_production_home_check.py`) and [`original-production-race-composed-vectors.txt`](original-production-race-composed-vectors.txt) (193 worlds through the whole chooser `0x47e26b`, `tools/original_production_composed_check.py`), with the Apollo Program standing and no part of a ship to be had.

**Words in an event file the original does not know**: [`event-misspelt.json`](event-misspelt.json) (`tools/event_misspelt_check.py`): what it makes of them, of a block without `@ENDIF` and of MOVEUNIT's rectangle on several lines.

**Two rules of events**: [`event-rules.json`](event-rules.json), [`event-rules-vectors.txt`](event-rules-vectors.txt) (`tools/event_rules_check.py`): CHECKFLAG with an advance (1,500 files), DELAY with Randomize (400 delays).

**What a person is told of the computer's deeds**: [`told.json`](told.json) (`tools/told_check.py`): which boxes the original opens for what others do to a person, where, and how often a computer's envoy opened each in the probes of the missions. [Fragment](../tracks/fragments/told-deeds.md).

[`filed-groups.json`](filed-groups.json) (`tools/filed_groups_check.py`): the original's loader puts the groups of advances of a scenario's file over those of `@LEADERS2`. [Fragment](../tracks/fragments/filed-groups.md).

[`totpp-battle.json`](totpp-battle.json), [`totpp-battle-vectors.txt`](totpp-battle-vectors.txt) (`tools/totpp_battle_check.py`, `tools/totpp_library.py`): battles, attacked cities and captures played by the original with the installed ToTPP library's own patches in it, for thirteen rows of `@COSMIC2`. Replayed by `totpp::tests::native_battles_under_the_rows`. [Fragment](../tracks/fragments/totpp-rules.md).

[`totpp-movement.json`](totpp-movement.json), [`totpp-movement-vectors.txt`](totpp-movement-vectors.txt) (`tools/totpp_movement_check.py`): 3,520 steps of the original under the library's movement rows. Replayed by `movement::tests::native_movement_steps_under_totpps_rows`.

[`totpp-production.json`](totpp-production.json), [`totpp-production-vectors.txt`](totpp-production-vectors.txt) (`tools/totpp_production_check.py`): caravans, shields left over and veterans under the library's rows. Replayed by `totpp::tests::native_production_and_trade_under_the_rows`.

[`totpp-limits.json`](totpp-limits.json) (`tools/totpp_limits_check.py`): when a computer's civ stops building units, and whether closed ground is asked about for an aeroplane, under the library's rows.

[`totpp-work.json`](totpp-work.json), [`totpp-work-vectors.txt`](totpp-work-vectors.txt) (`tools/totpp_work_check.py`): Settlers' and Engineers' work on ToTPP's sixteen grounds, with the library's own patch, 1,680 contexts. [Fragment](../tracks/fragments/lua-scenarios.md).

`builtin-2` (`crates/engine/src/ai/second.rs`) is engine policy, not the original's AI: guards by the distance of the enemy, a map of steps to the nearest foreign city, attacks by the exact odds of the engine's battle, purchases at a person's price and conditions (`WorldState::hurry_price`). It is told only what its civ's player would see (`player::Closer`: damage bars, walls, objectives, prices of its own cities). Judged by engine runs; the original game was not run.

[`ai-visit-land-roles.json`](ai-visit-land-roles.json) (`tools/ai_visit_staged_check.py`): 2,100 staged visits of land units with the roles 2, 3 and 4. [`totpp-limits.json`](totpp-limits.json) has the barbarians' limit of 16 units a landmass too. [Fragment](../tracks/fragments/land-roles.md).

[`ship-disband.json`](ship-disband.json) (`tools/ship_disband_check.py`): what goes down with a unit that a person disbands, 400 contexts. [Fragment](../tracks/fragments/ship-disband.md).

[`totpp-unasked.json`](totpp-unasked.json) (`tools/totpp_unasked_check.py`): what ToTPP mends without being asked, in the original with its patches. [Fragment](../tracks/fragments/totpp-unasked.md).

[`airbase-yield.json`](airbase-yield.json) (`tools/airbase_yield_check.py`): what a square with an airbase yields in Test of Time and in MGE, 30 squares; they differ on every one with an airbase. [Note for the lab](../lab/openciv2-airbase-yield.md).

[`ai-visit-land-carriers.json`](ai-visit-land-carriers.json) (`tools/ai_visit_staged_check.py`): 2,100 staged visits of land units that carry others. [Fragment](../tracks/fragments/land-carriers.md).

[`file-change.json`](file-change.json), [`file-change-vectors.txt`](file-change-vectors.txt) (`tools/file_change_check.py`): what the original keeps when a saved game is loaded with another events file, 600 contexts. [Fragment](../tracks/fragments/file-changes.md).

[`event-slips.json`](event-slips.json) (`tools/event_slips_check.py`): how the original's parser reads event files with their authors' slips. [Fragment](../tracks/fragments/event-slips.md).

[`sounds.json`](sounds.json) (`tools/sounds_check.py`): the names of the original's 133 sounds, where it looks for a file, the attack sounds of the unit types and the sounds of finished improvements. [Table](../sounds.md).

[`ai-map-way.json`](ai-map-way.json) and [`ai-map-way-vectors.txt`](ai-map-way-vectors.txt) (`tools/ai_map_way_check.py`): how the original's AI sends a unit to another map, 3,000 contexts; replayed by `native_ai_map_way_vectors`.

[`ai-visit-maps.json`](ai-visit-maps.json) and [`ai-visit-maps-vectors.txt`](ai-visit-maps-vectors.txt) (`tools/ai_visit_maps_check.py`): whole visits of the original's AI on Midgard's four maps, 1,249 of 1,249 equal, and 1,328 of 1,328 where the ground of the file's units is theirs; replayed by `native_visits_on_every_map`.

[`event-ways.json`](event-ways.json) and [`event-ways-vectors.txt`](event-ways-vectors.txt) (`tools/event_ways_check.py`): the event actions TRANSPORT and DELAYPERFLAG, 1,600 contexts; replayed by `native_event_ways_vectors`.

[`ai-visit-ship-roles.json`](ai-visit-ship-roles.json) and [`ai-visit-ship-roles-vectors.txt`](ai-visit-ship-roles-vectors.txt) (`tools/ai_visit_staged_check.py`): 2,800 staged visits of ships of the roles 0, 1, 3, 5, 6 and 7. [Fragment](../tracks/fragments/ship-roles.md).

[`submarine-step.json`](submarine-step.json) and [`submarine-step-vectors.txt`](submarine-step-vectors.txt) (`tools/submarine_step_check.py`): 1,200 attacks with and without the submarine's flag. [Fragment](../tracks/fragments/ship-roles.md).

[`crowded-city.json`](crowded-city.json) and [`crowded-city-vectors.txt`](crowded-city-vectors.txt) (`tools/crowded_city_check.py`): money and mood of 800 crowded and barbarian cities. [Fragment](../tracks/fragments/stored-values.md).

[`map-building.json`](map-building.json) and [`map-building-vectors.txt`](map-building-vectors.txt) (`tools/map_building_check.py`): building transporters between maps, 1,500 contexts; replayed by `native_map_building_vectors`. [`client-atlas-v10.json`](client-atlas-v10.json) takes the place of v9: the same sprites and the three pictures of a transporter. [`client-atlas-v11.json`](client-atlas-v11.json) takes the place of v10: the same sprites, two resources for each ground, the shield, the village and the palisade ([map pictures](../map-pictures.md)).

[`join-city.json`](join-city.json) and [`join-city-vectors.txt`](join-city-vectors.txt) (`tools/join_city_check.py`): a person's Settlers join the city they stand in (`0x547631`), 1,500 contexts; replayed by `native_join_city_vectors`.
[`city-transporter.json`](city-transporter.json) and [`city-transporter-vectors.txt`](city-transporter-vectors.txt) (`tools/city_transporter_check.py`): out of a city by its Transporter, 800 contexts; replayed by `native_city_transporter_vectors`.

[`barbarian-way.json`](barbarian-way.json) and [`barbarian-way-vectors.txt`](barbarian-way-vectors.txt) (`tools/barbarian_way_check.py`): barbarians who go to another map, 1,000 contexts; replayed by `native_ai_map_way_vectors`.

[`city-fetch.json`](city-fetch.json) and [`city-fetch-vectors.txt`](city-fetch-vectors.txt) (`tools/city_fetch_check.py`): what a computer's city fetches when it chooses production, on several maps, 1,200 contexts; replayed by `native_city_fetch_vectors`.

[`casualties.json`](casualties.json) and [`casualties-vectors.txt`](casualties-vectors.txt) (`tools/casualties_check.py`): whom the original counts as lost in battle, 1,300 moves; replayed by `native_casualties`.

[`spaceship.json`](spaceship.json) and [`spaceship-vectors.txt`](spaceship-vectors.txt) (`tools/spaceship_check.py`): the original's spaceship, routine by routine, 3,020 contexts.

[`ai-space.json`](ai-space.json) and [`ai-space-vectors.txt`](ai-space-vectors.txt) (`tools/ai_space_check.py`): which part of the spaceship a civ builds next; replayed by `native_ai_space_vectors`.

[`original-production-ships-composed-vectors.txt`](original-production-ships-composed-vectors.txt) (`tools/original_production_composed_check.py --ships`): the whole production chooser with ships; replayed by `native_ai_space_chooser`.

[`ship-talks-vectors.txt`](ship-talks-vectors.txt) (`tools/person_talks_check.py --ships`): talks and the round's close with ships; replayed by `native_ship_talks_vectors`.

[`audience.json`](audience.json) and [`audience-vectors.txt`](audience-vectors.txt) (`tools/audience_check.py`): a person's audience, 4,000 whole talks; replayed by `native_audience_vectors`.

[`totpp-techs.json`](totpp-techs.json) (`tools/totpp_techs_check.py`): ToTPP's further advances, and the original's answer to an unknown one. `crates/engine/tests/fixtures/totpp-research-value.txt` (`tools/totpp_research_check.py`): the worth of an advance with up to 253 of them.

[`odd-rules.json`](odd-rules.json) and [`odd-rules-vectors.txt`](odd-rules-vectors.txt) (`tools/odd_rules_check.py`): the reader of `@COSMIC` with its bounds, and a unit's moves in the price of the production chooser, with and without ToTPP's patches; replayed by the tests of `odd_rules`.

[`ai-porter-whole.json`](ai-porter-whole.json) and [`ai-porter-whole-vectors.txt`](ai-porter-whole-vectors.txt) (`tools/ai_porter_whole_check.py`): 258 whole turns of land units with the role of a transport; replayed by `native_porter_whole`.

[`new-game-size.json`](new-game-size.json) and [`new-game-size-vectors.txt`](new-game-size-vectors.txt) (`tools/new_game_size_check.py`): what the size of a new world sets, and the options of the standard and the customized rules; replayed by `native_size_flags`.

## Simplified Combat

[`simple-combat.json`](simple-combat.json) and [`simple-combat-vectors.txt`](simple-combat-vectors.txt) (`tools/simple_combat_check.py`): 550 whole battles with game flag `0x10` clear (Simplified Combat), native; replayed by `native_battles_of_simplified_combat`.

## What a unit sees

[`sight.json`](sight.json) and [`sight-vectors.txt`](sight-vectors.txt) (`tools/sight_check.py`): the tiles that 600 units see, native; replayed by `native_sight_vectors`.

## The city's window: icons, citizens and the box of food

[`client-atlas-v14.json`](client-atlas-v14.json) adds nine 14 x 14 crops of `Icons` to v13, whose sprites are byte-identical in it: hunger, shortage and corruption at (1, 290), (16, 290) and (31, 290), food, shield and trade below them at y = 305, luxury, tax and science at y = 320. The tests read v14.
What was read in `civ2.bak` of that window (*static*, nothing executed): the rows of icons `0x4df300..0x4e0d20`, the citizens' faces `0x4dd28b..0x4dd573`, the box of food `0x4e281d..0x4e2a2b`, and "OBJECTIVE" in its title `0x4ea91e..0x4ea98e` counted by `0x42fe1c`. The boxes with a picture: `0x4c558f` with its eleven callers, pictures 70 to 77 of `Tiles.dll`. The list of production `0x4ec213..0x4ec639` and the new city's window `0x547be4..0x547c04`. Tables: [`city-window.md`](../tracks/fragments/city-window.md).

## Barbarian aircraft, missiles and warships

[`barbarian-prowl.json`](barbarian-prowl.json) and [`barbarian-prowl-vectors.txt`](barbarian-prowl-vectors.txt) (`tools/barbarian_prowl_check.py`): 4,000 whole visits, native, every draw included; replayed by `native_barbarian_prowl_vectors`.

## A person's troops near a civ's cities, and envoys sent home

[`troops.json`](troops.json) and [`troops-vectors.txt`](troops-vectors.txt) (`tools/troops_check.py`): 4,000 contexts and 400 of how a mark wears off, native; replayed by `native_troops_vectors` and `native_marks_wear_off`.

## Accelerated Startup

[`accelerated-start.json`](accelerated-start.json) and [`accelerated-start-vectors.txt`](accelerated-start-vectors.txt) (`tools/accelerated_start_check.py`): 675 starts of `0x48a428` after `0x487ea9`, native; 648 compared (27 have two cities on one square, which ours does not allow), in `crates/engine/src/accelerated/tests.rs`.

## The further maps of a new game

[`further-maps.json`](further-maps.json) and [`further-maps-vectors.txt`](further-maps-vectors.txt) (`tools/further_maps_check.py`): the further maps of a new game, native, 240 worlds of up to four maps (484 further maps); replayed by `native_further_maps`.
