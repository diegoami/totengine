# Track Q fragment: what only Test of Time has

Design note, two native-checked kernels that **nothing calls**, and a corrected preflight gap. No rule, save, checkpoint or client code changed,
no scenario is admitted. Labels: *native probe* = `civ2.bak` (Test of Time 1.1, unpatched) run under Unicorn; *static* = read in its
disassembly; *data* = measured in the installation's files; *engine reading* / *engine run* = our Rust read / run. No original game was run.

* `docs/evidence/tot-extensions.md`: the note.
* `crates/engine/src/map_transit.rs`, `tools/map_transit_check.py`: `0x57393c(unit, x, y, map)`.
* `crates/engine/src/no_schism.rs`, `tools/no_schism_check.py`: `0x4d38ef(victim)`.
* `crates/engine/src/scenario.rs`: the preflight looked for NOSCHISM among the actions, where no scenario has it, so the shipped files got the
  generic "trigger not supported" line. It now recognises the trigger and says that a civil war can still happen.

**The premise of #799 needs a correction.** NOSCHISM is a trigger (`@IF NOSCHISM defender=...`), as `Macro.txt` lists it, and not an action with
`whom`. The evidence README, the preflight and the issue all had it as an action. The original's parser passes over the word among actions.

**Why this piece of #16.** #16 names no open branch; the preflight does. NOSCHISM stands in eight event files of the installation, always as
`defender=ANYBODY`, and ignoring it does something wrong (a civil war the author excluded), not merely nothing. BRIBEUNIT and NEGOTIATION wait for game
features. Next best: `CHECKFLAG technology=` (Midgard, Fantasy). Track P's S02 result was used, not repeated.

## Integration levels (owner's supplementary rules, 1)

| | Map-link transit | NOSCHISM gate |
| --- | --- | --- |
| A specification identified | no (neither reference covers it; the source is `Rules.txt`'s own comments) | partly: `Macro.txt` describes it; no OpenCiv2 text was consulted |
| B original behaviour established | yes, native probe | yes, native probe; the order against CITYTAKEN is static |
| C independent Rust kernel | yes, `engine::map_transit` | yes, `engine::no_schism` |
| D kernel checked against original execution | yes, 2,000 contexts | yes, 1,535 texts, 4,522 gate calls |
| E called by the engine | **no** | **no** |
| F exercised in an ordinary turn or game | **no** | **no** |
| G exposed in the client | **no** | **no** (the preflight names the gap) |
| Production caller | the human's command `0x549ce7`; the unit AI's settler block | `WorldState::run_civil_war` |
| Missing | a second map in `WorldState`, the choice of map `0x573e89`, the crossing `0x571fa0` | the event engine at the capture |
| Would wiring change default behaviour | no in generated games (no links); it changes the checkpoint | no in generated games (no events); yes in scenarios with NOSCHISM |
| Smallest wiring task | port `0x573e89` and `0x571fa0` as kernels first | below |
| Issue | #22, #183 | #799 |

## Wiring NOSCHISM (files this track does not own)

1. `events.rs`: `pub fn no_schism(&mut self, victim: u8) -> (bool, Vec<Effect>)`: call `no_schism::schism_gate(&self.file, &self.fired, &self.civ_names, victim)`,
   then `run_actions(event, .., delayed = false)` for each firing, with `Ctx { defender: name of firing.defender, .. }`. Do **not** go through `activate`: the
   original does not ask `@AND` here. `run_actions` already sets the one-shot latch and queues DELAY. With `defender` unset, `TriggerDefender` resolves
   to no civ, as in the original.
2. `capital.rs`, `capital_part`: ask before `self.run_civil_war(victim)`, only on that path (computer victim with its Palace city taken, more than four
   cities, the rank test). Prevented means the same as an answer of 0: take `central_city(victim)`. `civil_war::civil_war` already has the input `gate`.
3. The event engine is not in reach there: `occupy_city`, `paradrop` and `capture_for_incite` get no `events`. Either pass `Option<&mut EventEngine>` down to
   `capital_phase`, or put the set of protected victims into `CaptureContext` before the capture and run the actions right after it. The set can be worked
   out early, because the answer does not depend on the spent marks. The second is smaller, but the actions then run after the loot and
   the new Palace, where the original runs them before both.
4. Order, *static*: the war is asked at `0x53cc00`, CITYTAKEN fires at `0x53ddb6`, so NOSCHISM's actions come first.
5. Then: drop the preflight line, add NOSCHISM to `FIRED_TRIGGERS`, and update the inventory's "No audited handler".

**What a player would see:** in Midgard, Fantasy, Fall of Rome, AE 1200 BC, Constantine and Hannibal part 2, taking a computer civ's capital
no longer splits it.

## Wiring the transit test

Nothing to wire while the engine has one map. How `WorldState` holds several maps changes the checkpoint: an owner's decision. Inputs already
available: `Rules::transport_relationships()` gives the links (cut at 16 and clamp to 0..3 as `0x413f3d` does). Fields B and F of `@UNITS_ADVANCED`
need a reader in `tot-kit`.

## Findings outside this track's files

* **`ANYONE` is no wildcard for a civ in the original** (*native probe*, `defender=anyone`; *static*, the civ lookup `0x4d1240` knows only ANYBODY,
  SOMEBODY, EVERYBODY and the three Trigger words). `events.rs` `matches` accepts `ANYONE` for every parameter. *Data*: no event file of the installation uses it.
* **A blank after `=` is part of the value** (*native probe*): `defender= Reds` names nobody; blanks at the end are cut. `tot-kit` trims both. No installed
  file has it.
* **A second `defender=` line is ignored** (*native probe*); `tot-kit` keeps the last one.
* **An `@AND` event directly followed by another `@` line loses its first half's actions** (*native probe*): the parser copies them to that half's record
  only when it reads a line after `@ENDIF` that does not start with `@` (`0x4db25e`). `tot-kit` has no such effect. All 123 `@AND` events of the installation
  have that line, so nothing changes for them.
* **A NOSCHISM without `defender=` makes the parser refuse the file** (*native probe*); what the game does then was not looked at. `tot-kit` reads on.
* ToTPP's report names a fix "Native transport": the patched game may answer differently from `0x57393c` here.

## What the references contributed (supplementary rules, 6)

Cleanroom: nothing, reconstruction: nothing; neither covers ToT's additions, and neither was opened or restored. Existing Rust confirmed: the event parser's
reading of 1,535 texts and the one-shot latch. Found wrong: NOSCHISM as an action (`scenario.rs`, fixed); `ANYONE` (`events.rs`, above).

## What the engine now knows about ToT's extensions, and what it does not

Knows: which units may cross to another map at their own tile, and how links and masks decide it; when a scenario prevents a civil war and which
of its events run then; where the link table and the seven `@UNITS_ADVANCED` fields live (*static*).

Does not know: the crossing itself and the choice among maps; transporters' building, capture and use; what a turn does on other maps; the extra tile byte and the
block after the cities in `0x33` files; `@SECONDARY_MAPS` and the per-map terrain sections; ToTPP's storage beyond 80 unit types; BRIBEUNIT and NEGOTIATION;
anything about Lua's callbacks.

## `docs/evidence/README.md`

Replace the paragraph that starts "**NOSCHISM** sets its action bit and `whom`" with:

> **NOSCHISM** is a trigger, not an action: §NOSCHISM.

and in the list above it, drop NOSCHISM from "NOSCHISM, PLAYWAVEFILE and the other actions the preflight lists". New sections:

### NOSCHISM and the civil war's gate (#799, #16)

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

`engine::no_schism` replays all of it from the same texts through `tot_kit::parse_events` (`native_no_schism_vectors`); 26 of 26 mutations killed. **Not wired.**

```sh
CIVTOT_HOME=/path/to/CIVTOT python3 tools/no_schism_check.py --report docs/evidence/no-schism.json --vectors docs/evidence/no-schism-vectors.txt
```

### Map-link transit (#22, #183)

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

## `docs/evidence/mutations/README.md`

| `map-transit.json` | `crates/engine/src/map_transit.rs` | `map_transit::` | 37 (+2 equivalents: `map-transit-survivors.json`) |
| `no-schism.json` | `crates/engine/src/no_schism.rs` | `no_schism::` | 26 |

The transit test's equivalents: the early answer for field F = 0 (no link bit is set then, so no link is tried) and the first side of a link from a map
to itself (the second side gives the same map).

## `CHANGELOG.md` (Unreleased)

- **Scenario preflight** (#799): a NOSCHISM event is now recognised as the trigger it is, and the text says that a computer civilization can still split in
  civil war and that the event's actions do not run. Before, such events were listed as an unsupported trigger.
- Research: `engine::no_schism` (when a scenario prevents a civil war) and `engine::map_transit` (who may cross to another map without a transporter), checked
  against the original and not yet used by the game.

## `AGENTS.md` ("Kernels of the OpenCiv2 wave that nothing calls")

(track Q) `engine::no_schism` (the civil war's gate `0x4d38ef`, #799) waits for the event engine at captures; `engine::map_transit` (`0x57393c`) waits for a second map.
Wiring steps: `docs/tracks/fragments/Q.md`; what only ToT has: `docs/evidence/tot-extensions.md`. Two older lines call `0x4d38ef` "not decoded" and "recorded, not
ported": it is ported now.

## `docs/remote-handoff.md`

"Findings after the prologue", first bullet: `0x57393c` is ported as `engine::map_transit`. "Wiring prerequisites", last row: the same. Where `0x4d38ef` is called
the "dialog-queue test", it is the NOSCHISM gate.

## `Makefile`

Add to the `py_compile` list: `tools/map_transit_check.py tools/no_schism_check.py`.

## `docs/evidence/openciv2-crosswalk.json` (orchestrator)

The two rows that mention NOSCHISM: "NOSCHISM does not prevent it" stays true; the gate is ported and uncalled (#799).

## `docs/scenario-engine-baseline.json`

Stale because of `lib.rs` (two `pub mod` lines) and `scenario.rs` (the preflight's NOSCHISM text). Not refreshed. The inventory notes "NOSCHISM: No audited handler";
that stays true until it is wired.

## Issue #799

Acceptance 1 is met by the probe. Acceptance 2 by its second half: the reason it is not honoured yet is recorded above. Acceptance 3 is met once this fragment is applied.
