# Classic snapshot record and normalization check

Milestone 17 / #197, next bounded part of slices 1–2. This check does not
admit `classic-surface-032-v1` or change experimental checkpoint recipes.
The [entry contract](scenario-entry-contract.md) remains authoritative.

Before booting a prospective classic snapshot, check its exact record extent,
single-map shape, live identities/owners/coordinates, unit types, homes,
reciprocal same-tile stack links, city occupancy, active route references and
wonder references. Subject to the existing parser's framing/name checks, dead
slots and unused route fields may retain stale bytes; they do not become live
references. Each rejected context identifies its
record/field. Bounds are deliberately conservative engine preparation policy,
not a claim that the original rejects every excluded save.

The preparation check uses the existing parser and proven record accessors.
Retained native framing/stack/knowledge evidence establishes those accessors;
a pinned installed-input check and authored corruptions establish this new
validation policy. No original assets or save bytes enter public evidence.

Separately measure the current schema-2 constructor against raw decoded
snapshot fields and a booted world. Compare all city records, civ finances,
research/government, map exploration/memory and unit identities/health/orders/
homes/stack positions. The complete world may differ from boot only in movement
allowances minus saved spent thirds (saturating at zero); both seeded RNGs
must retain zero draws. Record movement rows and initial state assertions in
derived evidence, including whether a required research choice is synthesized.
This is an engine normalization measurement, not native prompt timing.

Acceptance requires rejection tests for invalid extents, duplicate identities,
bad map/owner/type/coordinates, orphan occupancy, stale homes/routes/wonders,
broken/cross-tile/cyclic stacks and negative sentinel values. Valid deleted
slots and inactive route fields must remain tolerated. The pinned Original
candidate must pass these record checks and the field-preservation measurement;
experimental schema-1/schema-2 and generated checkpoint regressions must pass.

Knowledge continuation, pending-choice admission, complete stock dependency
closure, an admitted initializer and #198's private snapshot lifecycle/atomic
both-client entry remain separate work. Passing this check grants no runtime
admission, fresh-turn normalization or native AI/RNG continuation permission.

The tail-byte count is an extent observation, not a requirement to reproduce
every native UI/AI cache. Follow-up work must identify the bytes/loader paths
relevant to the contract's required phase and pending-choice predicates;
unrelated opaque bytes do not automatically add new milestone prerequisites.

## Checked temporary world

`CheckedSnapshot::prepare_human_world` binds record and phase validation to
the same save and Rules used to prepare a temporary engine world. It installs
live stack positions from checked links and calculates the remaining movement
directly from the saved spent thirds. Overdrawn movement clamps to zero.
Deleted slots keep their indices and have zero movement and stack position.
Their stale links cannot participate in construction. This path does not run
a new turn, evaluate events, refresh sight or pick an opponent policy.

The [pinned comparison](evidence/import-checked-human-world.json) uses the
earlier field-by-field measurement as its baseline. The entire prepared
world equals the previously measured world after normalizing dead records.
Slot 34 was deleted and carried nine engine movement thirds in the legacy
constructor. All live records, city caches, map memory and modeled civ state
match. Both configured RNGs have seed 7 and zero draws. The Original
inspector reports the preparation policy and checksum. The existing
experimental replay continues to use its original constructor.

```sh
CIVTOT_HOME=... python3 tools/import_snapshot_check.py --prepared --out /tmp/import-checked-human-world.json
cmp docs/evidence/import-checked-human-world.json /tmp/import-checked-human-world.json
```

This measurement covers the normalized world. Binding events, pending choice,
saved-human knowledge and the temporary world into an admitted initializer
remains separate from this inspection path.

## Saved-human entry projection

The checked preparation now builds the world and the saved-human
projection from one set of validated records. It rejects a projection
that omits a live unit or city owned by the saved human. The first-move
comparison starts from that same normalization. The pinned Original
still projects 59 tiles, slots 6, 9, 18 and 26, and one city. The
inspector reports that eager engine sight would add stored tile 507
at (54,12). The prepared entry leaves that tile unexplored. The native
northwest first order instead adds stored tile 111 at (62,2). The
normalized first-move comparison checks both tiles.

## Prepared human input boundary

The Original inspector now checks the witnessed pending-choice boundary
against a temporary session constructed from the normalized world and
stored projection. It uses the engine's declared opponent policy and seed
and reaches human input before any turn or event executes. The pinned
snapshot enters with no required decision, matching the native input poll.
The older experimental recipe that derives an initial Research choice
remains checkpoint-compatible.

The northwest first-order check submits the move through the temporary
human session's ordinary request path. It compares the accepted result,
movement budget, packed surface and all seven memory arrays with the
prepared native callback. A move whose saved projection is lost fails
this comparison. The inspection discards its temporary session.

## Prepared Classic checkpoint and bounded continuation

Schema 49 binds the measured stock candidate to the checked world,
stored projection, quiet human input, pristine event state, and
`builtin-1` with seed 7. The engine requires the measured save and the
normalized Rules and Events identities. The Original inspector uses
its immutable dependency capture and verifies that the prepared
checkpoint reconstructs the same normalized world and player view.

The installed engine regression accepts the witnessed northwest first
move, completes the following round under that engine opponent policy,
and compares replayed checkpoints and observations at both boundaries.
It checks that the saved projection remains in use at each step of the
tested round. The checkpoint uses the separate
`prepared-classic-original-v1` profile. The checked Original entry on
both clients uses this checkpoint identity and the immutable capture.
The profile's verified replay covers the first engine-policy round.

Schema 51 keeps the normalized entry state and selects the measured
schema-50 runtime kernels for its continuation. Its separate
`prepared-classic-original-v2` identity leaves schema-49 checkpoint
reconstruction available. The installed route reaches the turn-53
civ-7 arrival on the normalized save and restores the same view at
that boundary. The open flow in both clients selects schema 51.

The interactive preview runs the same capture, saved viewport,
pending-choice, event, first-order and checkpoint predicates used
for opening. The CLI inspector runs the additional historical replay
comparisons for diagnosable evidence.

## Checked entry rejection and return

The checked route inspects the selected scenario's map header and
sidecars when the path falls outside the stock Original SAV profile.
The report identifies Warring States' ToTPP/Lua inputs, Midgard's four
declared maps, and Roman Civil Wars' event gaps. The map count describes
the header declaration. Checked entry remains unavailable on these
reports.

In Chromium and standalone SDL on Linux, open the pinned Original
save, press Wait on turn 43, and save a checkpoint. Use the Game menu's
**Open ToT save / scenario** command to inspect each of the three
scenarios above and a copy of the stock SAV truncated after 64 bytes.
Back returns to the list and a second Escape returns to the running
game. Cancel a valid preview, then reopen it and append a byte to
`Original/Rules.txt` **in a private copy of the installation** before
confirming. The confirmation reports the Rules mismatch. Restore the
private Rules file, return to the game, and save again.

Both clients reported the expected diagnostics. All four before and
after checkpoint payloads were byte-identical with SHA-256
`4af67d04b4f16ab84d004e8ff27359bd1138325daaf869a3cb8c268c84f0d20e`.
The shared-client regression also compares the active unit selection
after returning from each unsupported scenario report.
