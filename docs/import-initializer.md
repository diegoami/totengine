# Versioned scenario initializer and checkpoint extension

Milestone 17 / #197, persistence slice. This is engine persistence policy,
not a new claim about ToT bytes. Native phase/movement evidence lives in
the evidence README's Saved round position section; the faithful admission
gate remains [classic-surface-032-v1](scenario-entry-contract.md).

## Boundary

New experimental scenario sessions use human checkpoint **format 3**.
Schema **1** (`experimental-scenario-v1`) preserves the existing engine-sight
recipe. Schema **2** (`experimental-saved-view-v1`) installs the saved initial
human map/entities for eligible saved-round contexts, then uses engine
observation after accepted gameplay begins. Neither profile admits an input
under classic-surface-032-v1. Generated games and legacy scenario checkpoints
keep format 2 and its canonical replay. Both clients retain **Open scenario
(experimental)**; no faithful Open ToT save / scenario route is activated.

The current client factory selects schema 2 only when saved-round eligibility
and the saved projection pass, all own live entities are shown, and no
SCENARIOLOADED trigger/AND half is present. Other contexts keep schema 1;
preflight discloses the chosen initial-view boundary and continued engine
visibility/contact behavior. The explicit `scenario_initialized` constructor
keeps schema 1; restore dispatches by the recorded schema/profile, never by
the current factory's defaults.

The startup guard scans parsed trigger/AND halves; it does not establish
support for unimplemented `@OR` startup branches. Schema-2 eligibility is an
experimental reconstruction choice, not evidence of complete event admission.
Unknown required logic still rejects under the frozen first-profile contract.

The extension binds:

- The install-relative source path, captured byte length and fingerprint;
  the same original snapshot must be supplied again on restore. Original
  bytes stay private and are never embedded in public evidence or recordings.
  Desktop and browser checkpoint saves preserve the captured bytes locally
  under `.scenario-inputs` in the checkpoint folder. Each copy is bound to
  the checkpoint text by its SHA-256 filename and verified on read. Existing
  checkpoints without a private copy still use the exact original at the
  recorded relative path. The installed rules, resources and events must still
  match. Copying the checkpoint alone requires supplying the original input
  again.
- The dependency manifest captured with the session: rules, map/unit/interface
  artwork and Events.txt identities, plus resolved Labels.txt and Describe.txt
  identities. Optional missing text is explicit through manifest absence.
  No later reread may supply an identity for bytes different from those parsed.
- The normalized start mode (saved round or fresh engine turn), saved round
  position, human owner, initial scheduling phase/cursor, policy and seed.
- Versioned movement/knowledge normalization policies, initial world and
  initial knowledge fingerprints, and event input/initial-state fingerprints.
  Both engine RNG states and draw counts are asserted initially and finally;
  their seed policy remains independent of native saved RNG continuation.
  These initial assertions precede replay of the existing ordered journal.

Fingerprints follow existing engine/resource consistency checks; they detect
accidental changes and are not cryptographic authentication. The captured
snapshot plus declared reconstruction policies is the initial-memory source;
the initializer verifies its reconstructed fingerprint instead of duplicating
all private map/city records in the checkpoint.

## Construction and restoration

The adapter first captures resources and snapshot into temporary owned values.
The engine constructs a temporary session and captures its initializer before
any accepted human request or opponent advance. Checkpointing cannot bind that
session to a different dependency manifest later.

Format 3 restore checks the checkpoint/version, snapshot, dependencies, rules,
human/policy/seed and the complete reconstructed initializer before replaying
any journal entry. It then validates the final world, knowledge and transcript
by canonical re-emission, as format 2 does. Missing/changed inputs, unknown
versions or profiles, altered phase/memory assertions and replay divergence
fail without replacing the active session. The same initializer is retained
when a checkpoint is saved after partial opponent work or ENDGAME.

No private copy is written during preflight or play. The client's explicit
Save checkpoint action stages the snapshot first and creates the checkpoint
slot only after the copy is available. Neither operation overwrites an
existing slot or original input. The private folder is outside the checkpoint
list and is not packaged with recordings. It may contain unused copies after
deleting a checkpoint or after an interrupted save. Back up the folder
privately when the original source bytes might no longer be available.
In the controlled ENDGAME route, Chromium restored after replacement of the
private install's source save and Linux SDL restored after removal. Both
restored checkpoints matched each other and the saved checkpoint byte for
byte. A shared adapter test also covers cache corruption, changed Rules and
failure to publish a checkpoint when its snapshot cannot be written.

Schema 2 suppresses construction-time sight refresh and seeds remembered
improvements, unit admission and city masks/sizes from the native-verified
saved projection. Repeated views, zero-work polling, goal edits and production
window closure retain this initial epoch. The first accepted gameplay order
switches to the declared engine continuation; failed orders do not. Its
knowledge fingerprint includes the initial unit projection/epoch, so both the
saved view and the later transition replay canonically. On the pinned Original
save, the initial 59 tiles remain under the existing engine-derived required
research prompt; choosing research starts engine observation with 60 tiles.
This measures the experimental normalization, not native prompt timing or
faithful continuing fog. The original's AI/RNG continuation is not claimed.

Format 2 restore deliberately reconstructs the legacy initialization path;
it must not silently upgrade an existing checkpoint's header or dependencies.
Labels and Civilopedia remain outside generated/legacy format 2 identity, as
before; the new format 3 dependency identity includes their captured bytes.
This preserves format-2 compatibility with the current initialization behavior;
it does not undo earlier semantic fixes such as saved-round resume or ENDGAME.
Historical scenario checkpoints that crossed those fixes may still reject
canonical replay, as documented by those changes.

## Checks and remaining gates

Meaningful regressions cover changed/missing snapshot and dependencies,
changed event input with identical initial world state, initializer mutation,
partial-opponent replay, terminal replay, and byte-identical legacy/generated
checkpoint restoration. Both browser and SDL input must save and reload format
3 scenarios through the existing experimental route.

Faithful admission still needs an admitted saved-human-view/continuation
recipe. Eligible experimental saved rounds now use the stored 59-tile initial
view; schema 1 and later engine play retain the known engine-sight difference.
Snapshot normalization must be declared and measured, and unknown native fog
memory must reject under the frozen contract. Independently admitted SCN
startup context is needed where applicable, along with full dependency checks
and #198's atomic entry/confirmation routes with owner acceptance. Original AI
mission/cache/RNG continuation is explicitly outside the first profile.
The additional native observation/city-memory kernels are implementation
building blocks, not amendments adding unrelated admission prerequisites.
See [the milestone progress map](m17-import-progress.md). This persistence
slice implements no video/ending screens or native SAV export.

The separate [Original dependency capture](import-stock-dependencies.md) is
available for future admission wiring. It retains exact raw/parsed/decoded
inputs and SHA-256 identities of the known first set, with revalidation before
future confirmation. Existing schema-1/schema-2/format-2 constructors and restore
do not call it; it is not an admitted initializer or a private snapshot cache.

The separate [native phase boundaries](import-phase-boundaries.md) reach unit
setup on the pinned source without a research-selector call in that prefix.
An empty saved target is not proof of a saved pending prompt. Existing recipes
retain their engine-derived Research choice; future admission must bind a
measured phase/choice recipe without silently changing historical checkpoints.


## Experimental staged round

Schema 3, `experimental-staged-round-v1`, is an explicit engine recipe
for checking the measured handoff. The installed Original inspector
exercises it with the captured dependencies and engine opponent policy.
Normal client setup continues selecting schema 1 or 2.

The resumed player's saved turn already has its city pass. After End Turn,
the staged recipe runs each subsequent living civilization's city pass and
movement allocation before its first order. The city pass is one replayable
work item. Round close runs the existing engine round effects once and
passes scheduling to the next round. The human's next city pass runs
before the next human order phase. Subsequent observation uses the engine
model.

An empty project with zero saved science enters the human order phase. The
recipe uses the existing chooser when there is banked science, an eligible
post-discovery choice, or a free advance. City passes are atomic, so this
recipe does not interrupt a pass at an individual native dialog.

The checkpoint descriptor binds the scheduling recipe. Replay reconstructs
the pending city pass, food-route accumulator and research bookkeeping from
the operation journal. Tests restore before and after civ 5's city pass
and continue both runs to the next human turn. Full classic admission
still requires verified continuing knowledge, native pending decisions and
the complete round contract.


## Experimental saved movement

Schema 4, `experimental-saved-movement-v1`, adds an explicit saved-view
movement phase to the staged scheduler. An ordinary awake unstacked land
unit can skip its remaining movement or move to a known empty surface tile
outside a city. The engine
stages the movement and validates the native-derived observation before
committing the order. A refused move leaves the world, journal, receipts
and saved view intact.

The phase carries the saved tile visibility, remembered improvements and
entity knowledge into the next supported move. The movement budget still
comes from the authoritative engine unit. An explicit End Turn retains the
projection until the scheduler starts its first city pass or closes the
round. Other accepted gameplay orders and peace agreements end the
saved-view phase and use staged engine continuation. The checkpoint identifies which recipe reconstructs the
movement and rebuilds its private map state from the captured save and
the order journal.

The pinned move from (63, 5) to (62, 4) has zero remaining movement and
reveals exactly the native tile at (62, 2). The existing Original inspector
verifies the move through the human command and checkpoint restore routes.
An install-backed test continues with another supported move and confirms
that an occupied destination fails atomically. It also replays all four
native Skip slots with unchanged map knowledge, and restores the saved-view
handoff before the first opponent city work item. This recipe exercises
ordinary land movement. General action knowledge, opponent and city
knowledge through the round, and native pending decisions remain separate
admission work.


## Experimental saved view during city work

Schema 5, `experimental-saved-city-view-v1`, adds a guarded handoff to
the saved-movement recipe. It retains the projection during an opponent
city pass when the map, treaty inputs and existing observed identities
stay stable. It permits a new unit in an unseen city processed by that
pass. Surviving cities' remembered sizes refresh using the native-derived
city-memory kernel. A changed map or entity context, such as a birth at a
known destination, hands observation back to the staged engine. The
saved view continues through opponent production selection, Skip, End Turn,
and research without a free advance. Other opponent orders switch to
engine observation.

The pinned [native probe](evidence/import-city-view.json) follows four
Skip orders to civ 5's first city. It stops at entry to production
selection after a unit has appeared in an unseen city. The human view
contains 59 tiles throughout, and its remembered improvements and
previous unit knowledge stay intact. The engine recipe preserves the
same human view across the first city work item and replays at its
checkpoint. The native trace stops inside that city phase, while the
engine check completes its atomic pass and the first engine production
order. Pending native decisions and changes during spatial opponent
orders need separate verification. A prepared native movement control
supplies the first engine spatial order after the city probe. It moves
slot 2 into the unseen city, links it after slots 34 and 19, and
retains 59 explored tiles and all remembered improvements. This isolates
one move without running the native production selector or opponent policy.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_city_view_check.py --out /tmp/city-view.json
cmp docs/evidence/import-city-view.json /tmp/city-view.json
```


## Experimental opponent stack movement

Schema 6, `experimental-saved-opponent-stack-v1`, extends the city-view
recipe to guarded opponent land steps between unseen tiles. The mover
can go from a singleton to empty land or a friendly city stack. It can
leave a friendly city stack with clear unit masks for empty land. The step uses ordinary engine
movement, appends the mover to the existing stack, and runs the
native-derived unit observation on a temporary snapshot. The recipe
commits the result when the saved player's projection and remembered
improvements still match. Other movement kinds and an observed change
continue through the staged engine policy.

The private observation snapshot records births already guarded by the
unseen-city pass. The pinned native birth had clear visibility and no
standing orders. The new engine records start unobserved, with stack links
reconstructed from the existing engine allocation order.

The measured [native stack move](evidence/import-city-view.json) joins
slot 2 after slots 34 and 19 at (43, 37). The engine command now produces
the same stack order and the same 59-tile view. The inspector and
install-backed tests verify replay immediately before and after the move.
The following move of slot 10 from (41, 39) to empty land at (41, 37)
also keeps 59 tiles and replays. Slot 19 then leaves the middle of the city
stack for (42, 36), while the two units it leaves behind link 34 → 2.
The three ordered moves retain the same viewer memory. A known
destination declines the guarded path. Broad opponent movement,
changing spatial knowledge and native pending choices still need
admission work.


## Experimental unseen opponent combat

Schema 7, `experimental-saved-opponent-combat-v1`, extends the staged
recipe to the checked class of a winning attack between two unseen
opponent land singletons outside cities. It runs the existing engine
combat and event entry points on temporary state. On a checked outcome
the defender is removed from the private snapshot, the survivor's
observation runs through the native-derived kernel, and the engine
commits the result when the saved human view and remembered improvements
still match. Other outcomes and immediate macro effects use the existing
engine path. The event fallback leaves the initial RNG and event state
intact so the prior path can apply them once. This recipe also permits a
checked unseen move into a friendly stack outside a city.

The [prepared combat trace](evidence/import-opponent-combat-view.json)
runs a native Rules refresh before repeating the three measured opponent
moves and directing slot 20 against slot 22.
The seed-7 control wins in place, removes the defender and keeps all
59 explored tiles and remembered improvements. Seed 1 also wins and
leaves the attacker with five damage. The inspector and install-backed
replay match the seed-7 outcome and final combat CRT state and restore
the checkpoint on either side. The seed-1 engine control also matches the
native survivor damage and final CRT state. The following field-stack
move goes from (11, 45) to (9, 45) and appends slot 4 after slot 7.
It also keeps 59 tiles and replays from its checkpoint. Nine controls
vary the routes on the two tiles. Native movement uses the terrain cost
when either tile lacks a route, charges one third when both have roads,
and charges zero when both have rail. The actual forest destination only
has a road on the arrival tile. The native move spends six thirds against
an allowance of three and refuses the next step. The staged field-stack
recipe uses the tested route rule and exhausts the Settler's movement.
The next checked move leaves that two-unit field stack for a friendly
city with one resident unit. Slot 7 spends one third and links ahead of
slot 24. An attack-zero control places the mover behind the resident.
The entry controls confirm that the city connects to the route on the
origin tile. The staged recipe mirrors this arrival, keeps all 59 tiles
and restores the checkpoint. The subsequent move takes slot 24 out of
the city and back to the field stack. It spends one third, leaves slot 7
alone in the city, and inserts slot 24 before slot 4. Three controls
verify terrain, road and rail costs and the ordering of an unarmed mover
on departure. This step also preserves the 59-tile view and replays.

With two thirds left, slot 24 then attempts to move from the field
stack into an empty forest costing six thirds. In this checked context,
a unit that has spent movement rolls the native CRT against the cost
when the cost exceeds the remaining allowance. A roll below two moves
the unit and the native record adds all six thirds. A roll of two or
more exhausts the unit in place. The pinned sequence draws five,
leaves the stack links intact, and replays the updated combat CRT state.
Four prepared seeds also exercise the cutoff and the two possible
positions without changing the saved view. The engine uses its
checkpointed CRT for this guarded operation. The same rule applies to
the next Warrior's unstacked move from the road at (13, 43) to the
mountain at (15, 43). The cost is nine thirds and the pinned sequence
rolls six with two thirds left, exhausting the Warrior on the road.
A seed-zero control confirms the cutoff. A seed-five control crosses
into the mountain and records ten spent thirds. Both preserve the saved
view and the pinned attempt replays through its RNG advance. The next
Phalanx enters a road from a tile without one. It spends all three
movement thirds, with no CRT draw, and the original refuses its next
attempt. The staged recipe uses the checked unstacked land movement
when a road is present at exactly one end of the step.

The [prepared annual update](evidence/import-round-close.json) runs
the native update at `0x4702fc` after the last checked move. It advances
from round 43 to 44, consumes two CRT draws, and leaves the selected
human's explored bits and remembered improvements byte-identical.
Rectangle and directory calls run in the emulator with controlled
directory failures. The staged engine round retains this saved view
when map, unit, city, wonder and diplomacy state are stable and the
round applies no events or barbarian arrivals. A synthetic round-start
event exercises the fallback and fires once. The inspector restores
and verifies the checkpoint across the checked annual update. The same
probe then runs the turn-44 human turn start with optional autosave
disabled, executes native observation, and reaches the first input poll
and one empty-queue iteration. Native selection reaches slot 18 with 59
tiles and no research choice. The engine retains the same projection
through the checked human city pass, resets its matching private unit
records at the per-civ movement reset, and accepts a Skip for slot 18
with checkpoint replay. An independent northwest move from the same
handoff advances slot 18 to (50, 8) and adds one explored tile. The
private snapshot records native expenditure and direction for the
checked full-budget step. The engine matches the four raw tile changes,
two remembered-improvement changes, and all five changed unit bytes.
The inspector checks that slot 18 is ready and that both orders replay.
A separate native selector control compares every valid anchor with the
engine's guarded initial-focus function. All 2,000 results agree using
the wrapped diamond distance and the first ready slot on ties. Clients
still need to apply the anchor on entry and retain it for later input.
The [saved viewport probe](evidence/import-saved-viewport.json) binds
the initial (61, 5) to signed words at post-city offsets 63 and 65.
Native resume selects slot 9 from those bytes. The original prepared
control supplies (0, 0) and selects slot 6. Both retain 59 tiles.
The inspector checks the captured-byte anchor and both selections.

Native opponent policy, the outer-loop UI, wider macro behavior and
broader combat contexts remain outside these controlled actions.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_opponent_combat_view_check.py --out /tmp/opponent-combat-view.json
cmp docs/evidence/import-opponent-combat-view.json /tmp/opponent-combat-view.json
```

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_round_close_check.py --out /tmp/import-round-close.json
cmp docs/evidence/import-round-close.json /tmp/import-round-close.json
```

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_saved_viewport_check.py --out /tmp/import-saved-viewport.json
cmp docs/evidence/import-saved-viewport.json /tmp/import-saved-viewport.json
```

## Load a checked experimental replay

Create a named checkpoint in the save directory used by either client.

```sh
totctl prepare-original-replay "$CIVTOT_HOME" Original/Ph_Auto2.SAV "$TOTENGINE_SAVES" checked-original
```

Use **Load engine checkpoint** and select `checked-original`. The command
verifies the pinned save and reference dependencies, uses Built-in AI with
seed 7, and preserves a private copy of the SAV beside the checkpoint.
The original install supplies its reference resources at restore. A
pristine checkpoint selects slot 9 at the saved viewport. During play the
shared client uses the last inspected tile when the checked saved-view
session reaches the next human turn. For a checked Skip it selects the
nearest ready unit from the exhausted unit's tile. The native saved-anchor
sequence is 9, 6, 26, 18 and enters the first opponent city phase with
anchor (51, 9). Engine inspection replays that sequence. A later
checkpoint load uses the ordinary client selection policy. This load path is experimental. Faithful
SAV entry remains open under #198.

### Checked Wait

In the checked saved-view context, **W** defers an awake unstacked own land
unit without spending movement. The native selector first searches for
another ready unit that has yet to wait. If every remaining candidate has
already waited, the selector clears those flags and searches again. A
solitary ready unit stays selected. The native annual update clears
deferrals at round close.

The private checkpoint journals Wait, seals outstanding deferrals and
restores focus after Wait or a checked exhausted Skip or Move. The
shared client uses the ordinary presentation behavior outside the checked
context. The inspector replays six native Wait commands and checks the
unchanged movement and view. The witness executes the native writer and
reader boundaries with a virtual unit table and tests a mixed Skip
sequence. In a separate control, slot 9 waits, slot 6 exhausts its
movement going northwest, and the native selector picks slot 26.
The inspector verifies the same move and restores slot 26 from the
checkpoint.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_wait_check.py --out /tmp/import-wait.json
cmp docs/evidence/import-wait.json /tmp/import-wait.json
```

### Rate changes in a checked saved view

The [native rate commit](evidence/import-saved-rates.json) runs the
prepared dialog's commit fragment through city refresh for three legal
rate pairs. All three retain 59 explored tiles and the same remembered
improvements. The checked engine stages the rate order, verifies that
map and observation inputs are stable, and preserves the saved view.
The inspector verifies each case and restores the resulting checkpoint.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_saved_rates_check.py --out /tmp/import-saved-rates.json
cmp docs/evidence/import-saved-rates.json /tmp/import-saved-rates.json
```

### Quoted production in a checked saved view

The [prepared native commit](evidence/import-saved-production.json)
captures the switch budget, executes the build and shield writes, and
stops before further presentation. City 5 keeps 12 shields when its
item stays at 3 and retains 6 when switching to item -42. Both controls
keep the 59-tile saved view and its remembered improvements. The
checked replay uses the validated quote and retains the same view. The
inspector compares the selected item and shields and restores each
checkpoint.

### Worker editing in a checked saved view

The [prepared native worker editor](evidence/import-saved-citizens.json)
uses the city-radius tile and current-city accessor, then runs the native
edit and city totals before redraw. Removing and restoring the worker on
tile 4 and resetting allocation from the center all keep 59 explored
tiles and the complete remembered-improvement array. The checked replay
retains that view and synchronizes the private worked-tile and packed
specialist fields. The inspector compares all three transitions and
restores the checkpoints.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_saved_citizens_check.py --out /tmp/import-saved-citizens.json
cmp docs/evidence/import-saved-citizens.json /tmp/import-saved-citizens.json
```

### Production purchases in a checked saved view

The [prepared native purchase](evidence/import-saved-purchase.json)
runs pricing, affordability and the successful purchase before redraw.
City 5's current item costs 19 gold. The purchase leaves 6 gold in the
treasury and fills the shield box from 12 to 20. A second control starts
with 18 gold and leaves the treasury and shield box unchanged. Both
retain the complete saved map and remembered improvements. The checked
engine accepts the quoted purchase, preserves the saved view, and
rebases the switch budget at 20 shields. The inspector verifies these
values and restores the resulting checkpoint.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_saved_purchase_check.py --out /tmp/import-saved-purchase.json
cmp docs/evidence/import-saved-purchase.json /tmp/import-saved-purchase.json
```

### Turn-44 human production after the worker edit and purchase

The [prepared native turn-44 witness](evidence/import-human-city-birth.json)
uses the same opponent and annual setup as the quiet handoff. It supplies
the measured worker edit, treasury and paid shield box before executing
native human city work and input preparation. The new Phalanx occupies
slot 22 at (53, 9), with zero movement spent and zero shields left in the
city box. The map and remembered improvements remain intact through the
first input poll, with 59 explored tiles and slot 18 active.

Initializer schema 8 (`experimental-saved-human-production-v1`) stages
a single ordinary land unit built in a known human city. It runs the
bounded native observation kernel with the same active-contact argument
as the witnessed production call. The path retains saved knowledge only
when that operation leaves the staged snapshot intact. The checked replay
keeps the original 59 tiles and shows the new Phalanx. Native first
credits two shields, subtracts the unit cost, then clears the surplus
at `0x4c748e`. Starting with five extra shields reaches the same reset.
Schema 8 clears the box when the guarded birth succeeds. Schema 7
replays its original 60-tile engine observation and two-shield surplus
for this sequence.

The checked engine places the Phalanx in slot 38. The native prepared
case uses slot 22. The inspector reports both slots and checks the
map, production result and checkpoint replay. The selector also covers
a coherent pair of own land units in a city. At the five witnessed
inspection anchors, native selection follows slot order for a distance
tie, including when the two stack links are reversed. The checked
engine follows the same rule using its own slots. The live turn handoff
selects slot 18 from (51, 9) even with the new stack in the city.
Faithful import admission remains open.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_human_city_birth_check.py --out /tmp/import-human-city-birth.json
cmp docs/evidence/import-human-city-birth.json /tmp/import-human-city-birth.json
```

### Orders from the new human city stack

The [native input probe](evidence/import-human-city-stack-orders.json)
restarts the paid-production handoff for each of six cases. Wait on
either member sets its deferred bit and selects the other. Unit
observation runs with the active-contact argument and leaves map
knowledge intact. A northwest order on either member detaches it
for (52, 8), spends six thirds from a full three-third allowance,
and leaves the other unit in the city. The move keeps 59 explored
tiles and changes the destination's remembered improvements. Skip
spends the actor's full three-third allowance without changing the
pair's links, positions, or saved map knowledge. The controls supply
each actor's prior direction from the checked engine state and
confirm that Skip resets it to 255.

Checked schema-8 replay accepts these orders in the measured
two-unit surface city context. Wait requires a ready partner and
unchanged staged observation. The northwest step requires a full
three-third budget, an empty known destination, and a six-third
movement cost. It leaves the partner in the city and applies saved
observation after unlinking the pair. Skip keeps the pair linked and
verifies that the staged observation is unchanged before committing
the actor's spent movement. The inspector checks all six cases and
restores their checkpoints.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_human_city_birth_check.py --orders --out /tmp/import-human-city-stack-orders.json
cmp docs/evidence/import-human-city-stack-orders.json /tmp/import-human-city-stack-orders.json
```

### Re-entry into the occupied human city

The [native city return trace](evidence/import-human-city-stack-returns.json)
moves each member northwest to (52, 8), resets its spent movement in the
prepared input, and drives it southeast to (53, 9). The native arrival
spends six thirds, links the returning Phalanx ahead of the resident,
and removes the field unit marker from the saved map and memory. The
view keeps 59 explored tiles. The budget reset is a controlled input.
The checked engine's re-entry path remains open.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_human_city_birth_check.py --returns --out /tmp/import-human-city-stack-returns.json
cmp docs/evidence/import-human-city-stack-returns.json /tmp/import-human-city-stack-returns.json
```


### Opponent first contact before turn 45

The [prepared encounter trace](evidence/import-opponent-contact.json)
runs the native contact entry for civs 5 and 6 at (48, 28). The first
encounter on turn 44 changes both treaty words from zero to `0x4401`.
It reaches advance grant entry with advance 39 going from civ 6 to civ
5. Unit and city records, the human's 59 explored tiles and remembered
improvements all remain intact up to the grant. Two full controls run
the grant and remaining encounter through native return. They supply
an exception-chain page and substitute SetRect with its memory write.
Neither full control changes the prepared human map or memory.

With symmetric known treaty words of 1, the turn-44 control returns
after updating both words to `0x401`. The same pair on turn 45 reaches
the trade grant. Full first contact leaves both treaty words at
`0x4405`. With the prepared loader CRT seed of 1, the exchange grants
39 to civ 5 and 46 to civ 6. With CRT state `0xd766ce46` captured
before the engine encounter, native selects the same advances. Both
cases make nine CRT draws. The probe loads the complete stock
valuation tables. All nine native base scores match the checked engine
context before the encounter. The report records the candidate scores,
grant arguments and changed technology masks. The live checked replay
currently uses engine sight at the first-contact boundary. Applying
these encounter effects during continued play remains open.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_opponent_contact_check.py --out /tmp/import-opponent-contact.json
cmp docs/evidence/import-opponent-contact.json /tmp/import-opponent-contact.json
```


### Checked opponent encounter replay

Initializer schema 9 stages the measured turn-44 encounter between
opponents 5 and 6. It checks the contact site, treaty inputs, stock
context, CRT state, and all nine candidate values before committing.
The staged movement runs the encounter inside observation. It applies
the two checked technology grants, uses nine CRT draws, and records the
reciprocal treaty. The human map projection must survive the whole
movement unchanged. The inspector verifies the encounter and restores
its resulting checkpoint. Schema 8 preserves its original replay.

This path covers the witnessed stock encounter. The next action on the
checked route attacks an occupied city and still triggers engine sight.
Full turn-45 saved observation and faithful entry remain open.


### Opponent attack on the occupied city

The [prepared native attack](evidence/import-opponent-city-combat.json)
uses the post-contact CRT and treaty words. Unit 35 attacks east from
(46, 28) and remains there, with six thirds spent and eight damage.
Unit 36 is deleted. City slot 9 loses its final citizen and becomes
inactive, with its tile occupancy flags cleared. The human view and
remembered improvements stay intact through the first city-panel
font import. Closing the native panel allows the callback to return.
It keeps all 59 explored tiles and clears the city occupancy bit in
viewer-memory byte 1144.

Initializer schema 10 stages the witnessed attack in checked replay.
It verifies the combat result and CRT state, applies the existing
surface-city destruction mechanic, and clears the native occupancy
bits in the remembered tile. The saved view stays at 59 tiles. The
inspector replays a checkpoint from immediately after the attack.
Earlier initializers keep their original combat behavior.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_opponent_city_combat_check.py --out /tmp/import-opponent-city-combat.json
cmp docs/evidence/import-opponent-city-combat.json /tmp/import-opponent-city-combat.json
```


### Checked opponent hut replay

The [prepared native hut entry](evidence/import-opponent-hut.json)
executes the southwest move from (28, 12) into (27, 13) through native
return. The move spends nine thirds, grants advance 1 to civ 6, clears
the project target, and leaves its accumulated science at 12. It keeps
all 59 human explored tiles and remembered improvements.

Initializer schema 11 stages this move and reward when the unit,
research and CRT inputs agree with the witness. It checks the outcome
before committing the update. The inspector checks and restores the
post-hut checkpoint. Earlier recipes keep their fallback behavior.
The next fallback in this route is an armed arrival into a friendly
field stack.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_opponent_hut_check.py --out /tmp/import-opponent-hut.json
cmp docs/evidence/import-opponent-hut.json /tmp/import-opponent-hut.json
```


### Saved observation through turn 45

The [prepared armed arrival](evidence/import-opponent-armed-stack.json)
moves unit 24 from (9, 45) into the friendly stack at (9, 47). It takes
the head, spends three thirds, and leaves the CRT and human knowledge
unchanged.

Initializer schema 12 stages the measured stack arrival. The checked
Original route then continues through the rest of turn 44 and opens
turn 45 with the full original 59-tile view. The returned movement
budget permits the earlier Phalanx to re-enter its city, where it
takes the head of the pair. The inspector checks the actual turn
transition and compares the restored post-return checkpoint. Earlier
recipes retain their original behavior at the relevant boundaries.
This remains an experimental replay profile.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_opponent_armed_stack_check.py --out /tmp/import-opponent-armed-stack.json
cmp docs/evidence/import-opponent-armed-stack.json /tmp/import-opponent-armed-stack.json
```


### Saved observation through turn 46

The second [armed field arrival](evidence/import-opponent-armed-stack.json)
uses the prepared turn-45 move into (9, 49). Native spends six thirds
from a full three-third budget, puts unit 24 at the head, and preserves
human memory and the CRT state. The [known encounter
control](evidence/import-opponent-contact.json) reaches native return for
civs 2 and 5 on turn 46 with treaty words `0x405` in both directions.
It makes no trade call, advance grant, or CRT draw.

Initializer schema 13 stages both boundaries. For known contacts between
opponents in the checked single-player stock context, the between-trade
turn path updates the reciprocal encounter bits. Human contacts, trade
turns, and other first contacts retain their existing guards. The
checked replay reaches turn 46 with all 59 tiles, and the player's
Phalanx can leave its city again on the refreshed budget. The inspector
replays the resulting checkpoint. Schema 12 preserves its earlier
fallback and checkpoint behavior.


### Saved observation through turn 47

The [prepared zone-of-control controls](evidence/import-opponent-zone.json)
cover two opposing approaches to (38, 34). The native callback refuses
both while the rival occupies the adjacent square. Moving that rival
away allows the first movement and charges six thirds. At refusal
native increments opaque byte 16 of the moving unit record. The first
19 attempts leave the movement budget intact. Attempt 20 resets the
byte and spends the six remaining thirds. The unit stays on its
original square, and the CRT, map and human knowledge stay intact.

Initializer schema 14 reproduces the witnessed refusals, mirrors the
private byte, and feeds the rejection into the checked opponent policy.
The witnessed route reaches turn 47 with the original 59 tiles. The
player can re-enter the occupied city on the refreshed budget and
restore the resulting checkpoint. Schema 13 retains the earlier
fallback. Faithful direct entry remains open.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_opponent_zone_check.py --out /tmp/import-opponent-zone.json
cmp docs/evidence/import-opponent-zone.json /tmp/import-opponent-zone.json
```

### Hidden opponent founding on turns 47 and 50

The [prepared founding witness](evidence/import-opponent-founding.json)
executes three prepared calls to the native founding callback through
return. The harness supplies host directory and
rectangle operations and reads the city-name row from the installed
Original pack. Civ 5 consumes unit 2 and reuses city slot 9. Civ 6
consumes unit 37 and appends city slot 10. On turn 50 civ 2 consumes
unit 0 at (66, 36) and appends city slot 11. All three cities start at
size one
and the new occupancy byte reaches all seven civilizations. The human keeps all 59 explored tiles. The report records
the installed city-name file and the selected name by hash.

Schema 15 stages all three foundings in the checked replay. It applies measured
site, fertility and occupancy changes and keeps the human city list and
map intact. The hidden cities use the engine's generated labels, identities,
workers and initial production. Native private civ counter writes and
the prepared loader's transient city identity remain outside this recipe.
Schemas through 14 retain their prior behavior. Faithful direct entry
remains open.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_opponent_founding_check.py --out /tmp/import-opponent-founding.json
cmp docs/evidence/import-opponent-founding.json /tmp/import-opponent-founding.json
```

### Westward opponent stack arrival on turn 47

The [prepared arrival](evidence/import-opponent-armed-stack.json) compares
two movement inputs for civ 7's warrior. With nine spent thirds left in
its record, native refuses the move and writes three private unit bytes.
With refreshed movement, the warrior moves west to (10, 44), spends six
thirds and becomes the stack head. The native callback uses no CRT draw
and preserves all 59 human explored tiles and remembered improvements.

Schema 16 mirrors the movement refresh for civ 7's checked turn-47 city
pass, then stages the arrival and replays across it. Earlier schemas
retain their existing behavior. The saved view still hands off to engine
sight at the next annual update in this route.

### Hidden naval arrival at the turn-48 boundary

The [prepared native arrival](evidence/import-naval-arrival.json) executes
barbarian allocation and orders with the saved landmass table restored.
A veteran ship with two units arrives at (0, 40). Native records the stack
and changes the arrival tile's occupancy and owner. The surrounding
visibility changes affect only the barbarian bit. The human keeps all 59
explored tiles and all remembered improvements.

The engine arrival uses the same twelve CRT draws, then the engine's macro
poll draws once. Schema 17 adds the witnessed hidden stack to its private
snapshot at round close. The slots follow the engine's free table and the
stack order follows the native measurement. The native probe uses different
slots in its prepared table. This establishes the annual handoff and
checkpoint replay. The saved view still falls back during civ 2's request
to move to (64, 36) before the human input poll.

```sh
CIVTOT_HOME=... PYTHONPATH=/path/to/unicorn:tools python3 tools/import_naval_arrival_check.py --out /tmp/import-naval-arrival.json
cmp docs/evidence/import-naval-arrival.json /tmp/import-naval-arrival.json
```

### Turn-48 input with the distant naval stack

The [prepared inland move](evidence/import-naval-arrival.json) retains
the native naval stack offshore while civ 2's settler moves from (62, 36)
to (64, 36). The move charges six thirds and changes neither the remote
stack nor the human's saved map and memory.

Schema 18 keeps the occupancy and stack checks for offshore barbarians
beyond the moving unit's observation neighborhood. Nearby barbarians
still require their own observation and wake evidence. The checked
Original route reaches the turn-48 human input with all 59 tiles and
replays the player's departure from the occupied city. Earlier schemas
keep their original fallback boundaries.

### Turn-48 research on the End Turn route

Ending each turn without the city purchase or unit orders reaches the same
offshore arrival with different free unit slots. Schema 19 validates the
same stack roles, location, ownership and CRT before recording the slots
returned by the engine allocator. It links the ship and its two units in
the measured order, including cases that extend the unit table.

This alternate route reaches turn 48 with the original 59 explored tiles
and a required research choice. The ordinary project selection sets the
target and preserves saved fog. Checkpoints reproduce both the pending
choice and the accepted project. Free-advance choices keep the earlier
fallback. The checked purchase route and previous schemas remain
replayable.

### Turn-50 city entry from the linked pair

Schema 20 (`experimental-saved-naval-allocation-v2`) continues the same
experimental route through the [linked civ-5 departure](evidence/import-turn50-civ5-pair.json).
The first civ-5 order keeps 59 explored tiles. Slot 19 then spends three
thirds entering city 9 while slot 41 stays at the origin. The imported
view survives both orders. The checked move requires the measured stack,
movement, local tile and cache context. Its result retains the entire
player observation and reproduces the recorded unit, tile and cache deltas.
An unexpected context uses the existing fallback.

Checkpoint restore selects the recipe recorded in the initializer,
including schema 19 with its 60-tile fallback on the second order.

### Turn-50 road step and exhaustion in place

Schema 21 (`experimental-saved-naval-allocation-v3`) carries the witnessed
[civ-7 road sequence](evidence/import-turn50-civ7-road.json). The first step
spends one third and records the direction and occupancy changes. The next
order uses the partial-movement kernel and records the remaining two
thirds and one CRT draw. Slot 33 stays at (13,43), with its stack links,
map and saved human view intact.

Schema 20 still moves into the occupied field tile and uses its original
fallback.

### Turn-50 arrival from an unconnected tile

Schema 22 (`experimental-saved-naval-allocation-v4`) adds the
[later slot-42 arrival](evidence/import-turn50-civ7-arrival.json). Slot 42
pays the three-thirds terrain cost and becomes the head of the stack over
slot 33. The origin unit bit clears in the map and civ 7's memory. The
player's saved view and the CRT survive the move and checkpoint restore.

Schema 21 retains its one-third move and observation fallback for this order.

### Turn-51 refresh and first eastward refusal

Schema 23 (`experimental-saved-naval-allocation-v5`) adds the
[turn-51 mover refresh and first order](evidence/import-turn51-east.json).
On rollover it clears the checked slot-3 spent byte and order counter.
Civ 2's turn start clears that mover's done flag. Its first eastward
order is refused in place, restoring the flag and setting the counter
to one. The human view, tile and cache bytes, and CRT survive the order
and checkpoint restore.

Schema 22 retains its original turn-51 fallback. The checked refresh
applies to the witnessed mover.

### Turn-51 retry exhaustion and human entry

Schema 24 (`experimental-saved-naval-allocation-v6`) applies the
[measured counter progression](evidence/import-turn51-retries.json) to
the checked slot-3 retries. Attempts through 19 retain movement.
Attempt 20 resets the counter, spends six thirds and exhausts the unit
in place. The map, remembered bytes and CRT stay intact. The experimental
route then reaches the human's turn-51 phase with 59 explored tiles and
restores it from a checkpoint.

Schema 23 retains the fallback on the second attempt. Coverage ends at the
measured exhaustion for this retry rule.

### First human Wait on turn 51

Schema 25 (`experimental-saved-naval-allocation-v7`) adds the first Wait
for the actors in the [prepared turn-51 input witness](evidence/import-turn51-human.json).
The ready city stack can participate in finding the next unit. The stage
defers the selected unit and requires the existing remote-unit observer
to reproduce the saved state with no additional changes. The focus
returned by checkpoint replay agrees with the observed next unit.

Schema 24 retains its previous Wait eligibility.

### Recurring human Wait sequence on turn 51

Schema 26 (`experimental-saved-naval-allocation-v8`) extends the checked
human input through the [measured Wait cycle](evidence/import-turn51-wait-cycle.json).
The same five units stay ready, and the selector follows the witnessed
deferral states. When only the current actor remains ready, the stage
clears the other four deferrals and preserves the actor's new deferral.
The map, memory and CRT stay intact. Restoring a checkpoint after a reset
preserves the selected unit and continues the same cycle.

Schema 25 retains its earlier behavior after the first Wait.

### Human Skip before and after the first Wait on turn 51

Schema 27 (`experimental-saved-naval-allocation-v9`) adds the two
[measured Skip orders](evidence/import-turn51-skip.json). The selected
unit spends three thirds in place and its last direction becomes 255.
The staged observer verifies the captured knowledge stays intact.
The next focus is slot 6 after a direct Skip or slot 26 after Wait
then Skip, with slot 9 still deferred in the latter case.

Schema 26 retains its earlier Skip rejection at those boundaries.

### Human city departure into the field stack on turn 51

Schema 28 (`experimental-saved-naval-allocation-v10`) extends the checked
turn-51 route through the [measured field-stack arrival](evidence/import-turn51-followon.json).
After the two earlier northwest moves, slot 36 spends six thirds and
joins ahead of slot 26 at (52,8). The unit bit clears at the now-empty
city and in human memory. The 60 explored tiles and CRT remain intact.
The next focus is slot 9, whose deferral clears on the Wait-and-Skip path.

Schema 27 retains the earlier rejection at this field-stack boundary.

### Civ 5's turn-51 exhaustion after human End Turn

Schema 29 (`experimental-saved-naval-allocation-v11`) adds the
[two measured civ-5 orders](evidence/import-turn51-civ5-exhaustion.json)
after the human closes turn 51. The first step spends three thirds and
records direction 0 and the local occupancy and memory writes. The
northward stack attempt uses the remaining three thirds and draws once
from the CRT. Slot 30 stays at (42,40), and the 60-tile human view
survives both orders and checkpoint restore.

Schema 28 retains its original fallback at the stack order.

### Civ 5's first turn-51 field combat

Schema 30 (`experimental-saved-naval-allocation-v12`) stages the
[measured attack](evidence/import-turn51-civ5-combat.json) by slot 41.
Combat removes slot 3 and preserves the 60-tile human view. Seven
damage reduces the attacker's six-third allowance to three, which
the attack exhausts. The raw unit records, reciprocal treaty rows,
target occupancy and civ-5 cache changes are checked against the
witness. The checkpoint restores them with the same CRT.

Schema 29 retains its combat fallback.

### Civ 7's turn-51 founding

Schema 31 (`experimental-saved-naval-allocation-v13`) stages the
[measured founding](evidence/import-turn51-civ7-founding.json) of city
12 at (16,46). It consumes slot 4, updates the site and all seven
memory arrays, and preserves the 60 explored tiles and CRT state.
The hidden city keeps the engine's normalized identity, label,
flags, initial build and worked tiles. The recorded civ count
increases by one. Other changed native civ fields remain evidence only.

Schema 30 retains its founding fallback.

### Civ 7's turn-51 field-stack refusal

Schema 32 (`experimental-saved-naval-allocation-v14`) stages the
[measured refusal](evidence/import-turn51-civ7-stack.json) of slot 33's
southwest step from (13,43) into the friendly stack at (12,44).
The attempt count increases from zero to one and the mover's
order becomes 255. Both stacks, movement expenditure, the 60 explored
tiles and the CRT remain intact across checkpoint restore.

Schema 31 retains its earlier fallback at this move.

### Civ 7's slot-42 follow-up on turn 51

Schema 33 (`experimental-saved-naval-allocation-v15`) stages the
[measured refusal](evidence/import-turn51-civ7-slot42.json) of slot 42's
southwest step from (13,43) to (12,44). The native attempt byte
increases from zero to one. The order stays at 255, movement spent
stays at six, and both stacks, the 60 explored tiles and the CRT
are preserved across checkpoint restore.

Schema 32 retains its earlier fallback at this move.

### Civ 7's slot-33 retries and human turn 52

Schema 34 (`experimental-saved-naval-allocation-v16`) stages the
[measured retries](evidence/import-turn51-civ7-retries.json) after the
two first refusals. Slot 33 stays at (13,43). Its attempt byte increments
and wraps from 19 to zero, and its order, movement spent, both stacks,
map, memories and CRT remain intact on each refusal.

The engine selects 193 retries before its 200-action cap ends civ 7's
pass. Both tested prefixes keep 60 explored tiles through the engine
round close, civ 2's pass and human turn 52. Checkpoint restore is
checked at the first counter reset and at human turn 52. The probe
measures the supplied native callbacks. The cap and subsequent turn
sequence are engine behavior.

Schema 33 retains its earlier fallback at the first retry.

### Turn-51 annual movement refresh

Schema 35 (`experimental-saved-naval-allocation-v17`) applies the
[measured movement refresh](evidence/import-turn52-round-close.json)
at the close into turn 52. The saved spent and attempt bytes clear
for live units. Both tested prefixes preserve all 60 explored tiles
and restore the same checkpoint at the annual boundary and human
turn 52. Schema 34 retains the previous saved movement bytes.

The native annual callback and engine annual mechanics each draw
once from the CRT. The engine's separate turn-start event evaluation
accounts for its second draw. The prepared probe covers the annual
callback and leaves native turn-start event scheduling outside its scope.

### Human turn-52 field-stack focus and first inputs

Schema 36 (`experimental-saved-naval-allocation-v18`) admits the
[measured field stack](evidence/import-turn52-human.json) at (52,8)
to the checked selector. The selection matches the native result at
all 2,000 map anchors. At (53,9) the selector picks slot 26.

In separate first-input branches, Wait defers slot 26 and Skip spends
three thirds and sets its direction to 255. Both select slot 36 and
preserve the 60 explored tiles, memories and CRT. Their checkpoints
restore the same state and focus. Schema 35 retains its earlier
selection boundary. Later turn-52 inputs remain outside this slice.

### Human turn-52 slot-36 follow-up

Schema 37 (`experimental-saved-naval-allocation-v19`) stages
[slot 36's Wait and Skip](evidence/import-turn52-slot36.json) after
either measured slot-26 input. Wait sets only slot 36's deferral
bit. Skip spends three thirds and sets its direction to 255. Both
select slot 18. The two prefixes preserve all 60 explored tiles,
the saved memories and the CRT, and restore the same focus from a
checkpoint. Schema 36 retains its earlier input boundary.

### Human turn-52 slot-18 follow-up

Schema 38 (`experimental-saved-naval-allocation-v20`) stages
[slot 18's Wait and Skip](evidence/import-turn52-slot18.json) after
all four combinations of the measured slot-26 and slot-36 inputs.
Wait changes only slot 18's deferral flag. Skip spends three thirds
and sets its last direction to 255. Both select slot 9 and retain
the 60-tile view, memories and CRT. Their checkpoints restore the
same focus and saved state. Schema 37 retains its earlier input boundary.

### Human turn-52 slot-9 follow-up

Schema 39 (`experimental-saved-naval-allocation-v21`) stages
[slot 9's Wait and Skip](evidence/import-turn52-slot9.json) after all
eight combinations of the three measured prior inputs. Wait sets
the slot's deferral flag. Skip spends three thirds and sets its last
direction to 255. Both select slot 6 and preserve the 60-tile view,
memories and CRT. Their checkpoints restore the same focus and state.
Schema 38 retains its earlier input boundary.

### Human turn-52 slot-6 input and selector reset

Schema 40 (`experimental-saved-naval-allocation-v22`) stages
[slot 6's measured Wait and Skip](evidence/import-turn52-slot6.json)
after the four preceding inputs. With deferred units, Wait marks
slot 6 deferred and reopens the others. Skip spends three thirds,
writes direction 255 and reopens the others for the next focus.
After four Skips, Wait keeps slot 6 selected and leaves its saved
record intact. Skip leaves no unit ready. All these cases preserve
the 60 explored tiles, memories and CRT.

### Civ 5's turn-52 combat after End Turn

Schema 41 (`experimental-saved-naval-allocation-v23`) stages the
[measured attack](evidence/import-turn52-civ5-combat.json) from (44,40)
to (45,41) on the all-Skip path. Both kernels remove slot 15, give the
attacker three damage and consume 27 CRT draws. The stage verifies
that result before applying the witnessed deleted-record coordinates,
treaties and civ-5 memory bit. It preserves all 60 explored tiles
and restores the same checkpoint. Schema 40 falls back at the attack.

### Civ 6's turn-52 founding

Schema 42 (`experimental-saved-naval-allocation-v24`) stages the
[measured founding](evidence/import-turn52-civ6-founding.json) of city
13 at (26,22). It consumes slot 14, updates the city count, site and
fertility fields, and mirrors the city in all seven memories. The
hidden city uses the engine's normalized identity, label, flags,
build and worked tiles. Both tested paths preserve the 60 explored
tiles and CRT and restore the same checkpoint. Schema 41 falls back
at the founding.

### Civ 7's turn-52 field-stack arrival

Schema 43 (`experimental-saved-naval-allocation-v25`) stages
[slot 42's measured move](evidence/import-turn52-civ7-arrival.json)
from (13,43) to (12,44). The mover spends six thirds, records
direction 4 and joins ahead of slot 33. The unit bit clears on
the vacated origin and in civ 7's memory. Both tested paths preserve
60 explored tiles and the CRT and restore the same checkpoint.
Schema 42 falls back at this move.

### Annual refresh and opening focus into turn 53

Schema 44 (`experimental-saved-naval-allocation-v26`) applies the
[measured annual refresh and selector](evidence/import-turn53-opening.json).
The packed annual state changes only nine live spent bytes in the
unit table. The engine's annual update without events matches the
native callback's single CRT draw. Runtime keeps the engine event
evaluation and its additional draw. The checked replay still has
60 explored tiles on the human turn and selects slot 26 from
(52,8). Turn-52 order eligibility retains its turn guard.

### Turn-53 field-stack input

Schema 45 (`experimental-saved-naval-allocation-v27`) applies all four
[witnessed pairs of Wait and Skip](evidence/import-turn53-field-input.json)
on slots 26 and 36 at (52,8). Wait defers the actor. Skip consumes three
thirds and leaves the existing direction byte at 255. The next focus is
36 and then 18. The saved view remains at 60 explored tiles through
the orders and checkpoint replay. Schema 44 retains the opening
focus and its prior input eligibility.

### Turn-53 slot 18 input

Schema 46 (`experimental-saved-naval-allocation-v28`) uses the
[measured Wait and Skip](evidence/import-turn53-slot18.json) for slot 18
after each field-stack prefix. Wait changes status byte 7 from 4 to 68.
Skip sets spent byte 10 to three. Both lead to slot 9 and keep the saved
60-tile view and CRT. The schema-45 generic Wait remains available when
both field-stack actors have skipped.

### Turn-53 slot 9 input

Schema 47 (`experimental-saved-naval-allocation-v29`) applies the
[measured Wait and Skip](evidence/import-turn53-slot9.json) on slot 9
across the eight preceding input sequences. Both select slot 6 and
retain the saved view, CRT, and checkpoint replay.

### Turn-53 slot 6 selector reset

Schema 48 stages the [last ready unit's Wait and Skip](evidence/import-turn53-slot6.json)
across all sixteen preceding input prefixes. Wait resets the deferred
units during its callback. Skip spends three thirds, then the separate
selector resets the deferred units. If every preceding unit skipped,
Wait leaves slot 6 active and Skip exhausts the selection. The tested
paths retain the 60-tile view, memories and CRT.

### Turn-53 civ-7 southwest arrival

Schema 50 stages [the measured slot-42 arrival](evidence/import-turn53-civ7-arrival.json)
from (12,44) to (11,45). Slot 42 spends three thirds, stays on direction
4 and joins ahead of slot 33. The unit bit clears on the vacated tile
and in civ 7's memory. The saved projection retains 60 explored tiles
and the CRT remains steady. Schema 48 falls back at this move.

### Turn-53 civ-7 westward exhaustion

Schema 52 stages the [next westward order](evidence/import-turn53-civ7-west.json).
Native slot 42 spends its remaining three thirds at (11,45). It keeps its
stack links and direction, and the callback draws the CRT once to
`f17f7555`. The human's 60-tile projection and all map memories remain
in place. Schema 50 falls back when the engine moves slot 42 west.

### Turn-54 movement refresh and civ-2 city entry

Schema 53 stages the [turn-54 annual callback and first measured
civ-2 city entry](evidence/import-turn54-round-close.json). The annual
callback clears eight live spent bytes. Its CRT result is `66d1d2c4`.
The engine with events draws once more to `fff93677`. Later, civ 2's
slot 27 enters city 11 at (66,36), clears its fortified bit and spends
three thirds. The native changes are local to the unit, two tiles and
civ 2's memory. The human projection stays at 60 explored tiles.

### Turn-54 civ-2 founding

Schema 54 stages [the measured founding at (58,32)](evidence/import-turn54-civ2-founding.json).
Civ 2 consumes slot 39, founds city 14 and updates the plot's occupancy
and memory along with the observed site and fertility bytes. The engine
continues to normalize the hidden city's identity, name, flags,
production and worked tiles from its city construction. The human
retains 60 explored tiles and the CRT stays at `fff93677`.

### Human turn-54 focus and field stack

Schema 55 stages the [native selector and first two field inputs](evidence/import-turn54-opening.json).
The selector matches the prepared native raster over 2,000 map anchors.
It selects slot 26 at (52,8). Both Wait and Skip select slot 36,
and either of its two measured orders selects slot 18. The four
prefixes retain the 60-tile view, memories and CRT through restore.

### Human turn-54 remaining inputs and selector reset

Schema 56 stages [all 32 turn-54 Wait/Skip chains](evidence/import-turn54-remaining-inputs.json).
Slots 18 and 9 pass focus to slots 9 and 6 respectively. The final
Wait reopens deferred units in the callback. The final Skip spends
three thirds before the selector reopens them. With no deferred
units, Wait keeps slot 6 ready and Skip leaves the ready list empty.
The checked surface, memories and CRT survive all tested chains.

### Turn-54 civ-5 founding

Schema 57 stages [the measured founding at (33,47)](evidence/import-turn54-civ5-founding.json).
After the human skips all five units and ends the turn, civ 5 consumes
slot 32 and founds hidden city 15. The callback changes the city bit in
all seven memories, sets site-owner bits, and clears three fertility bits.
The saved human projection retains 60 explored tiles and the CRT stays
at `fff93677`. The hidden city fields use the same engine normalization
as earlier founding cases.

### Turn-54 civ-7 westward arrival

Schema 58 stages [slot 42’s westward arrival](evidence/import-turn54-civ7-arrival.json)
from (11,45) to (9,45) after the five-Skip route. Slot 42 spends
six thirds, changes direction to west and joins ahead of slot 33.
The vacated plot loses its unit bit in the map record and in civ 7’s
memory. The saved human projection retains 60 explored tiles and the
CRT is steady at `fff93677`.

### Turn-55 annual update and opening orders

Schema 59 stages the [turn-55 annual update and opening](evidence/import-turn55-opening.json).
The annual callback resets nine nonzero spent bytes and preserves the
60 explored tiles. It advances the CRT to `d617975e`. The engine’s
annual callback with event evaluation uses one additional draw and
ends at `882ed0a9`. The opening selector matches the prepared native
raster across 2,000 map anchors and selects slot 26 at (52,8).
Both Wait and Skip pass from slot 26 to slot 36 and from slot 36 to
slot 18. The four prefixes preserve the human view, stored memories,
and checkpoint restore.

### Human turn-55 remaining orders and selector reset

Schema 60 stages the [remaining turn-55 Wait and Skip orders](evidence/import-turn55-remaining-inputs.json).
Focus proceeds through slots 18, 9 and 6. The final selector reopens
deferred units in the witnessed order. With no deferred units, Wait
keeps slot 6 ready and Skip leaves the ready list empty. The human
view, saved memories and CRT remain steady across all 32 prefixes.

### Turn-55 civ-7 southward arrival

Schema 61 stages the [southward arrival](evidence/import-turn55-civ7-arrival.json)
from (9,45) to (9,47). Slot 42 spends three thirds, writes direction 3
and joins ahead of slot 33. At the vacated plot, the map record and
civ 7’s memory clear the unit bit and retain the road bit. The human
projection retains 60 explored tiles and the CRT stays at `882ed0a9`.

### Turn-55 civ-7 second southward move

Schema 62 stages [slot 42’s second southward move](evidence/import-turn55-civ7-second-south.json)
from (9,47) to (9,49). The partial-movement roll admits the six-third
move with three thirds of movement remaining beforehand. The spent
byte rises from 3 to 9, and the CRT advances once to `490210c8`.
Slot 33 remains at the origin and slot 42 joins ahead of slot 7.
Both tiles retain their occupancy bits and the human projection
retains 60 explored tiles.

### Turn-56 annual update and visible naval arrival

Schema 63 stages the eight spent-byte resets and the [visible naval arrival](evidence/import-turn56-annual.json).
The native probe restores the pinned save’s landmass table, and the
arrival occupies (60,6) with type 32 leading types 4 and 46. The three
units become visible on an already explored tile. City records and
map memories stay steady, and the human retains 60 explored tiles.
The engine keeps its deterministic IDs for the three reused unit
slots. The native annual update advances the CRT by four draws to
`27a2f00c`. Engine event evaluation takes one more draw, to `a124fe9f`.

### Human turn-56 opening and naval sighting

Schema 64 stages the [turn-56 focus and Wait/Skip chain](evidence/import-turn56-human-inputs.json)
with the visible naval stack present. The selector matches the prepared
native result across 2,000 map anchors and opens on slot 26 at (52,8).
Every direct observation from slot 9 remembers the occupied naval tile
at (60,6), if it was previously clear. The callback keeps the 60
explored tiles, visible units and CRT intact. All 32 order chains
restore the same packed state and focus.

### Turn-56 civ-7 northward city entry

Schema 65 stages [slot 28’s northward move](evidence/import-turn56-civ7-city-entry.json)
from (16,48) to its own city 12 at (16,46). The native callback spends
three thirds and changes the occupancy bits in both tile records and
civ 7’s memory. The human projection still has 60 explored tiles, and
its memory, visible units and the CRT stay steady.

### Turn-56 civ-7 southward stack arrival

Schema 66 stages [slot 33’s southward move](evidence/import-turn56-civ7-south.json)
from (9,47) to (9,49). At a full starting budget, the unit spends
six thirds and joins ahead of slot 42. The origin occupancy bit
clears in the map and civ 7’s memory. The human projection retains
all 60 explored tiles, and the CRT stays at `ec36dee6`.

### Turn-56 civ-7 eastward stack transfer

Schema 67 stages [slot 42’s eastward move](evidence/import-turn56-civ7-east.json)
from (9,49) to (11,49). It spends six thirds and joins ahead of slot 7.
Slot 33 remains at the origin, preserving both plots’ occupancy and
memory. The human retains 60 explored tiles and the CRT stays steady.

### Turn-57 annual movement refresh

Schema 68 stages the [turn-57 spent-byte resets](evidence/import-turn57-annual.json).
The native annual callback clears eleven nonzero spent bytes and
retains all 60 explored tiles. It takes one CRT draw to `6b691a11`.
The engine’s event evaluation takes one additional draw to
`f70ad490`. The round-close checkpoint restores the same view and
packed records.

### Turn-57 human discovery and research choice

Schema 69 stages the [human city pass to the pending research choice](evidence/import-turn57-human-discovery.json).
City 5 supplies one beaker to complete advance 1. The native chooser
opens with advances 9, 12, 36, 46 and 88 available. Its city record
gains two food, and the worked tile at (55,11) acquires owner 4.
The city pass also sets the measured attribute bit on slots 26 and
36. Unit identities, map memories, the 60 explored tiles and the CRT
stay steady at chooser entry. Each accepted project resumes the
witnessed city tail, which takes one pollution draw. Checkpoints
restore exactly on both sides of the choice.

### Turn-57 opening after research

Schema 70 stages the [opening after choosing project 9](evidence/import-turn57-opening.json).
From (52,8), the selector focuses slot 26. The five ready slots are
26, 36, 18, 9 and 6. Every first-pass Wait/Skip combination retains
the 60 explored tiles, all tile and memory bytes, and CRT `792c6113`.
The last order clears earlier deferrals and selects the next ready
unit when one exists. The shared client uses the checked focus after
research and restores it from the private checkpoint.

### Turn-57 westward field-stack transfer

Schema 71 stages [civ 7’s westward move](evidence/import-turn57-civ7-west.json)
from (11,49) to (9,49) after project 9 and the all-Skip path.
Slot 7 leaves slot 42 at the origin and becomes head over slot 33.
The prepared callback spends six movement thirds at a full starting
budget, retains order 28, and keeps both tiles occupied. The 60 explored
tiles, memory, city records and CRT `792c6113` are unchanged.

### Turn-57 civ-7 founding

Schema 72 stages the [founding at (22,48)](evidence/import-turn57-civ7-founding.json).
Slot 40 is consumed and city slot 16 becomes civ 7’s fourth city.
The prepared callback marks the city in all seven memories, claims
the measured site bits, clears three fertility bits, and preserves
the 60 explored tiles and CRT `792c6113`. The stage stores the engine’s
identity, label, and production for the hidden city.

### Turn-57 civ-7 approach and movement exhaustion

Schema 73 stages [slot 44’s two orders](evidence/import-turn57-civ7-reinforcement.json).
The departure from city 7 to (9,47) spends three movement thirds.
The next southward attempt toward the stack at (9,49) spends the
remaining three and draws once to CRT `81a3878a`. Slot 44 stays at
(9,47), both tiles stay occupied, and the 60 explored tiles remain.

### Turn-58 annual movement refresh

Schema 74 stages the [turn-58 spent-byte resets](evidence/import-turn58-annual.json).
The annual callback clears eight spent bytes without changing the map,
memories, city records, or 45-slot unit extent. The 60 explored tiles
remain. Native takes one CRT draw to `81dab025`. Engine event evaluation
takes one additional draw to `a1cf6254` at the civ-1 checkpoint.

### Turn-58 civ-2 northward stack arrival

Schema 75 stages the [northward join](evidence/import-turn58-civ2-arrival.json).
Slot 32 spends six movement thirds to go from (62,36) to (62,34),
heads the stack above slot 39, and clears the old occupied bit and
civ 2’s memory of it. The prepared callback preserves the 60 explored
tiles and CRT `57d2c7c7`.

### Turn-58 human opening

Schema 76 stages the [human opening](evidence/import-turn58-opening.json)
after project 9 and the preceding engine-policy orders. The native
selector focuses slot 26 from (52,8). The five ready slots are 26, 36,
18, 9 and 6. The first-pass Wait/Skip combinations preserve the 60
explored tiles, map and visibility records, and CRT `57d2c7c7`.

### Turn-58 civ-5 city entry

Schema 77 stages the [entry into city 15](evidence/import-turn58-civ5-city-entry.json).
Slot 20 spends three movement thirds to go from (32,48) to (33,47).
The callback clears the vacated tile’s occupancy mark and sets the
city’s occupied bit in the map and civ 5’s memory. The 60 explored
tiles and CRT `57d2c7c7` remain.

### Turn-58 civ-7 southward stack arrival

Schema 78 stages the [southward join](evidence/import-turn58-civ7-arrival.json).
After the annual refresh, slot 44 spends six thirds to go from
(9,47) to (9,49), where it heads the stack above slot 33. The old
tile’s occupied bit and civ 7’s memory of it clear. The callback
preserves the 60 explored tiles and CRT `57d2c7c7`.

### Turn-59 annual movement refresh

Schema 79 stages the [turn-59 spent-byte resets](evidence/import-turn59-annual.json).
The annual callback clears ten spent bytes without changing the map,
memories, city records, or 45-slot unit extent. The 60 explored tiles
remain. Native takes one CRT draw to `4d14236e`. Engine event evaluation
takes one additional draw to `dc9d6c79` at the civ-1 checkpoint.

### Turn-59 civ-2 founding

Schema 80 stages the [founding at (62,36)](evidence/import-turn59-civ2-founding.json).
Slot 39 is consumed and city slot 17 becomes civ 2’s fifth city.
The callback marks the city in all seven memories, claims the eight
measured site bytes, and preserves the 60 explored tiles and CRT
`dc9d6c79`. The stage stores the engine’s identity, label, and
production for the hidden city.

### Turn-59 human opening

Schema 81 stages the [human opening](evidence/import-turn59-opening.json)
after project 9 and the preceding engine-policy orders. The native
selector focuses slot 26 from (52,8). The five ready slots are 26, 36,
18, 9 and 6. The first-pass Wait/Skip combinations preserve the 60
explored tiles, map and visibility records, and CRT `dc9d6c79`.

### Turn-59 civ-5 approach and movement exhaustion

Schema 82 stages [slot 30’s two orders](evidence/import-turn59-civ5-movement.json).
The step from (37,47) to (37,49) spends three movement thirds.
The westward attempt toward the stack at (35,49) spends the
remaining three and draws once to CRT `80897d58`. Slot 30 stays at
(37,49), both tiles stay occupied, and the 60 explored tiles remain.

### Turn-59 civ-6 founding

Schema 83 stages the [founding at (21,11)](evidence/import-turn59-civ6-founding.json).
Slot 3 is consumed and city slot 18 becomes civ 6’s fifth city.
The callback marks the city in all seven memories, claims the measured
site bytes, and preserves the 60 explored tiles and CRT `80897d58`.
The stage stores the engine’s identity, label, and production for
the hidden city.

### Turn-59 civ-7 eastward stack arrival

Schema 84 stages the [eastward join](evidence/import-turn59-civ7-arrival.json).
Slot 44 spends six thirds to go from (9,49) to (11,49), where it heads
the stack above slot 33. The old tile’s occupied bit and civ 7’s
memory of it clear. The callback preserves the 60 explored tiles
and CRT `80897d58`.

### Turn-60 annual movement refresh

Schema 85 stages the [turn-60 spent-byte resets](evidence/import-turn60-annual.json).
The annual callback clears eight spent bytes without changing the map,
memories, city records, or 45-slot unit extent. The 60 explored tiles
remain. Native takes one CRT draw to `7bdd86bb`. Engine event evaluation
takes one additional draw to `f888b692` at the civ-1 checkpoint.

### Turn-60 civ-2 city entry

Schema 86 stages the [entry into city 14](evidence/import-turn60-civ2-city-entry.json).
Slot 8 spends three movement thirds to go from (58,34) to (58,32).
The callback clears the vacated tile’s occupancy mark and sets the
city’s occupied bit in the map and civ 2’s memory. The 60 explored
tiles and CRT `f888b692` remain.

### Turn-60 human opening

Schema 87 stages the [human opening](evidence/import-turn60-opening.json)
after project 9 and the preceding engine-policy orders. The native
selector focuses slot 26 from (52,8). The five ready slots are 26, 36,
18, 9 and 6. The first-pass Wait/Skip combinations preserve the 60
explored tiles, map and visibility records, and CRT `8ac1430d`.

### Turn-60 civ-5 approach and westward stack join

Schema 88 stages [slot 43’s two orders](evidence/import-turn60-civ5-movement.json).
The step from (37,47) to (37,49) spends three movement thirds.
The westward attempt toward the stack at (35,49) draws once to
CRT `7ed9499c` and charges six more thirds. Slot 43 heads the stack
over slot 30, the vacated tile’s occupancy and memory clear, and
the 60 explored tiles remain.

### Turn-60 civ-6 city entry

Schema 89 stages the [entry into city 13](evidence/import-turn60-civ6-city-entry.json).
Slot 31 spends three movement thirds to go from (26,20) to (26,22).
The callback clears its low attribute bit and the origin’s occupied
bit, and sets the city’s occupied bit in the map and civ 6’s memory.
The 60 explored tiles and CRT `7ed9499c` remain.

### Turn-60 civ-7 city entry

Schema 90 stages the [entry into city 16](evidence/import-turn60-civ7-city-entry.json).
Slot 24 spends three movement thirds to go from (20,48) to (22,48).
The callback clears its low attribute bit and the origin’s occupied
bit, and sets the city’s occupied bit in the map and civ 7’s memory.
The 60 explored tiles and CRT `7ed9499c` remain.

### Turn-60 civ-7 eastward stack arrival

Schema 91 stages the [eastward join](evidence/import-turn60-civ7-arrival.json).
Slot 44 spends six thirds to go from (11,49) to (13,49), where it heads
the stack above slot 33. The old tile’s occupied bit and civ 7’s
memory of it clear. The callback preserves the 60 explored tiles
and CRT `7ed9499c`.

### Turn-61 annual movement refresh

Schema 92 stages the [turn-61 spent-byte resets](evidence/import-turn61-annual.json).
The annual callback clears thirteen spent bytes without changing the map,
memories, city records, or 45-slot unit extent. The 60 explored tiles
remain. Native takes one CRT draw to `17fc31ef`. Engine event evaluation
takes one additional draw to `4b4284f6` at the civ-1 checkpoint.

### Turn-61 civ-2 city entry

Schema 93 stages the [entry into city 17](evidence/import-turn61-civ2-city-entry.json).
Slot 32 spends six movement thirds to go from (62,34) to (62,36).
The callback clears the vacated tile’s occupancy mark and sets the
city’s occupied bit in the map and civ 2’s memory. The 60 explored
tiles and CRT `4b4284f6` remain.

### Turn-61 human opening

Schema 94 stages the [human focus and first-pass orders](evidence/import-turn61-opening.json).
The selector starts at slot 26 from anchor (52,8), with the same results
as turn 60 over all 2,000 surface anchors. The first pass follows slots
26, 36, 18, 9 and 6. The callback and checkpoint tests cover all 32 Wait/Skip
combinations while retaining 60 explored tiles and CRT `4b4284f6`.

### Turn-61 civ-5 founding

Schema 95 stages the [founding at (44,32)](evidence/import-turn61-civ5-founding.json).
Slot 0 is retired and city 19 occupies the site. The callback changes
site marks, fertility, and the city memory byte. The city stays outside
the human view. The 60 explored tiles and CRT `4b4284f6` remain.

### Turn-61 civ-5 eastward stack arrival

Schema 96 stages the [approach and eastward join](evidence/import-turn61-civ5-arrival.json).
Slot 43 spends three thirds moving from (35,49) to (37,49), then six
thirds to head the stack over slot 30 at (39,49). Only the second move
draws CRT, from `4b4284f6` to `589267e1`. Both moves keep all 60 explored
tiles and update only civ 5’s local occupancy memory.

### Turn-61 civ-7 westward refusal

Schema 97 stages the [westward refusal](evidence/import-turn61-civ7-west.json).
Slot 7 stays at (15,49), spends its three remaining thirds, increments
its attempt byte and clears its order. The stack at (13,49), the human’s
60 explored tiles and CRT `589267e1` remain intact.

### Turn-61 civ-7 eastward stack transfer

Schema 98 stages the [eastward transfer](evidence/import-turn61-civ7-east.json).
Slot 33 spends six thirds to leave slot 44 at (13,49) and heads the
stack above slot 7 at (15,49). Both tiles stay occupied. The map,
visibility memories, 60 explored tiles, and CRT `589267e1` remain.

### Turn-61 civ-7 eastward refusal

Schema 99 stages the [eastward refusal](evidence/import-turn61-civ7-followon.json).
Slot 44 stays at (13,49), spends its six remaining thirds and increments
its attempt byte. The stack at (15,49), the human’s 60 explored tiles,
and CRT `589267e1` remain intact.

### Turn-62 annual movement refresh

Schema 100 stages the [annual movement resets](evidence/import-turn62-annual.json).
The callback clears twelve spent bytes and the two attempt counters from
the turn-61 refusals. It preserves the 45-slot extent, map, memories,
city records and 60 explored tiles. Native takes one CRT draw to
`11aa2b20`; engine event evaluation adds another draw to `7ffc9d63`.

### Turn-62 civ-2 southwestward stack arrival

Schema 101 stages the [southwestward arrival](evidence/import-turn62-civ2-arrival.json).
Slot 23 spends nine thirds to head the stack over slot 25 at (60,38).
The vacated tile at (61,37) loses its occupied bit in the map and civ 2’s
memory. The 60 explored tiles and CRT `7ffc9d63` remain intact.

### Turn-62 human opening

Schema 102 stages the [human focus and first-pass orders](evidence/import-turn62-opening.json).
The selector starts at slot 26 from anchor (52,8), with the same results
as turn 61 over all 2,000 surface anchors. The first pass follows slots
26, 36, 18, 9 and 6. The checks cover all 32 Wait/Skip combinations while
retaining 60 explored tiles and CRT `7ffc9d63`.

### Turn-62 civ-5 northeastward stack arrival

Schema 103 stages the [approach and northeastward join](evidence/import-turn62-civ5-arrival.json).
Slot 43 spends three thirds moving from (39,49) to (41,49), then three
more to head the stack over slot 30 at (42,48). The vacated tiles lose
their occupied bits in the map and civ 5’s memory. Both moves preserve
the 60 explored tiles and CRT `7ffc9d63`.

### Turn-62 civ-7 westward stack transfer

Schema 104 stages the [westward transfer](evidence/import-turn62-civ7-west.json).
Slot 7 spends six thirds to leave slot 33 at (15,49) and heads the stack
above slot 44 at (13,49). Both tiles stay occupied. The map, visibility
memories, 60 explored tiles and CRT `7ffc9d63` remain intact.

### Turn-62 civ-7 westward refusal

Schema 105 stages the [follow-on refusal](evidence/import-turn62-civ7-followon.json).
Slot 33 stays at (15,49), spends its three remaining thirds and increments
its attempt byte. The stack at (13,49), the human’s 60 explored tiles,
and CRT `7ffc9d63` remain intact.

### Turn-62 civ-7 eastward stack transfer

Schema 106 stages the [eastward transfer](evidence/import-turn62-civ7-east.json).
Slot 44 spends six thirds to leave slot 7 at (13,49) and heads the
stack above slot 33 at (15,49). Both tiles stay occupied. The map,
visibility memories, 60 explored tiles, and CRT `7ffc9d63` remain.

### Turn-63 annual movement refresh

Schema 107 stages the [annual movement resets](evidence/import-turn63-annual.json).
The callback clears twelve spent bytes and slot 33’s attempt counter.
The 45-slot unit extent, city records, map, visibility memories and
60 explored tiles remain intact. Native takes two CRT draws to
`866d4ef5`. Engine event evaluation adds one draw to `62b6c5e4`.

### Turn-63 civ-2 southward stack arrival

Schema 108 stages the [southward arrival](evidence/import-turn63-civ2-arrival.json).
Slot 23 spends six thirds to head the stack over slot 25 at (60,40).
The vacated tile at (60,38) loses its occupied bit in the map and civ 2’s
memory. The destination keeps its road. The 60 explored tiles and CRT
`62b6c5e4` remain intact.

### Turn-63 human opening

Schema 109 stages the [human focus and first-pass orders](evidence/import-turn63-opening.json).
The selector starts at slot 26 from anchor (52,8), with the same results
as turn 62 over all 2,000 surface anchors. The first pass follows slots
26, 36, 18, 9 and 6. The checks cover all 32 Wait/Skip combinations while
retaining 60 explored tiles and CRT `62b6c5e4`.

### Turn-63 civ-5 northward stack arrival

Schema 110 stages the [approach and northward join](evidence/import-turn63-civ5-arrival.json).
Slot 43 spends three thirds moving from (42,48) to (44,48), then three
more to head the stack over slot 30 at (44,46). The vacated tiles lose
their occupied bits in the map and civ 5’s memory. Both moves preserve
the 60 explored tiles and CRT `62b6c5e4`.

### Turn-63 civ-6 northward city entry

Schema 111 stages the [northward entry](evidence/import-turn63-civ6-entry.json).
Slot 5 spends three thirds going from (21,13) to the empty city at
(21,11). It clears its low attribute bit. The two occupancy changes
reach only civ 6's memory. The 60 explored tiles and CRT `62b6c5e4`
remain intact.

### Turn-63 civ-6 founding

Schema 112 stages the [founding at (38,12)](evidence/import-turn63-civ6-founding.json).
Slot 40 is retired and city 20 occupies the site. The callback changes
site marks, fertility, and the city memory byte. The city stays outside
the human view. The 60 explored tiles and CRT `62b6c5e4` remain.

### Turn-64 annual naval landing

Schema 113 stages the [hidden landing and movement reset](evidence/import-turn64-annual.json).
The annual callback lands three barbarians at (9,9), reuses slot 40
and extends the unit table to 47 slots. It clears eleven spent bytes.
The packed stack runs from slot 46 to slot 45 to slot 40. Native uses
IDs 2–4 in the prepared process, and the engine keeps its deterministic
IDs 74–76. Native and the engine annual phase take four CRT draws to
`6d69450b`. Engine event evaluation adds a draw to `7d62bba2`.
The site stays outside the human view, which retains 60 explored tiles.

### Turn-64 human opening

Schema 114 stages the [human focus and first-pass orders](evidence/import-turn64-opening.json).
The selector starts at slot 26 from anchor (52,8), with the same results
as turn 63 over all 2,000 surface anchors. The first pass follows slots
26, 36, 18, 9 and 6. The checks cover all 32 Wait/Skip combinations while
retaining all 60 explored tiles and CRT `7d62bba2`.

### Turn-64 civ-5 approach and northeastward exhaustion

Schema 115 stages the [approach and exhausted order](evidence/import-turn64-civ5-arrival.json).
Slot 43 spends three thirds going from (44,46) to (44,44). The attempt
to join slot 30 at (45,43) spends the remaining three thirds and leaves
both stacks in place. It takes one CRT draw to `f4bb73dd`. The two
orders preserve all 60 explored tiles.

### Turn-65 annual movement refresh

Schema 116 stages the [annual movement resets](evidence/import-turn65-annual.json).
The callback clears eight spent bytes without changing the 47-slot
unit extent, city records, map, visibility memories or 60 explored
tiles. Native takes one CRT draw to `4851f72c`. Engine event
evaluation adds one draw to `d25c693f`.

### Turn-65 human opening

Schema 117 stages the [human focus and first-pass orders](evidence/import-turn65-opening.json).
The selector starts at slot 26 from anchor (52,8), with the same results
as turn 64 over all 2,000 surface anchors. The first pass follows slots
26, 36, 18, 9 and 6. The checks cover all 32 Wait/Skip combinations while
retaining all 60 explored tiles and CRT `50c31f06`.

### Turn-65 civ-5 northeastward stack arrival

Schema 118 stages the [approach and northeastward join](evidence/import-turn65-civ5-arrival.json).
Slot 30 spends three thirds moving from (45,43) to (46,42), then three
more to head the stack over slot 10 at (47,41). The vacated tiles lose
their occupied bits in the map and civ 5’s memory. Both moves preserve
the 60 explored tiles and CRT `50c31f06`.

`totctl prepare-original-replay` writes schema 118. Both clients
restore it and older supported schemas through the checked
private-snapshot path. Faithful profile admission remains open.
