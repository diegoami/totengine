# ToTEngine — agent orientation

Open-source native recreation of Civilization II: Test of Time in Rust, for
both desktop and playable browser clients using the user's original resources.
ToT scenario compatibility is the niche. Main targets: complete faithful UI
with optional QoL, headless all-AI scenario experiments, scenario observation,
different/pluggable AIs, scenario inspection/testing/creation assistance, and
recording of play/observation sessions. Ships no original assets. Current scope
and sequencing: `docs/mission.md`, `docs/plan.md`, `BACKLOG.md` and decision 0008.
Freeciv/C-evo AI/client/workflow reuse is an assessment candidate, not adopted
rules or a license change. Full-AI/plugin implementation stays behind complete
playable clients; source study and existing-policy scenario tools may proceed.
Sole exception (owner, 2026-11-12): headless, generated-campaign, experimental
MCP agent play (#256); decision 0008 §MCP follow-up decisions.
Exact original-AI #117 remains separate, not a prerequisite for every AI option.

## Cloud environment trigger

If the user says this is a cloud environment / cloud session, or
`TOTENGINE_RCLONE_CONFIG` is set while `CIVTOT_HOME` is missing or lacks
`civ2.bak`, run `bash tools/cloud_setup.sh` **before any other work**. It is
idempotent: it restores the private fixtures from the fixture drive (verified
archive), installs a local rclone if missing, creates the probe venv with
`unicorn` and `capstone`, writes `~/.config/totengine-cloud.env`, and runs the
golden smoke check. Then use `CIVTOT_HOME="$HOME/totengine-data/CIVTOT"` and
`"$HOME/totengine-probes/bin/python"` (or `source
"$HOME/.config/totengine-cloud.env"` per shell) for native probes and goldens.
Never print the rclone secret or commit restored assets. See
`docs/remote-handoff.md` §1 for the manual fallback. **Two editions** (owner,
2026-12-24): ToT stays the default; Multiplayer Gold Edition is a separate
research target named by `CIVMGE_HOME`, restored with `bash tools/cloud_setup.sh
mge` (or `all`, which also brings both OpenCiv2 references to their pins). The
absence of MGE changes nothing for ToT; an explicit request for one edition
never uses the other. `all` also restores the OpenCiv2 binaries, their toolchain
and the .NET SDK (`tools`); the MGE disc image is `disc` on its own. Contract, inventory and limits: `docs/editions.md`;
OpenCiv2 pins, provenance and the reuse procedure: `docs/openciv2-reuse.md`
(issues #775–#783, #789–#792).

## Layout

- `crates/` — Rust workspace: `tot-kit` (format decoders), `engine`,
  `lua-host`, `totctl` (CLI, successor of the Python probe), `totui`,
  `tot-record` (session recording bundles, #206)
- `tools/totctl.py` — Python format probe (rules/map/save/diff/scnmap);
  stdlib only
- `tools/install_inventory.py`, `tools/restore_fixtures.py`, `tools/edition_workspace.py`, `tools/openciv2_reference.py` — identify an installation by content, restore the private fixtures from `docs/private-artifacts.json`, give a research run its own writable workspace, and check the OpenCiv2 references against their pins (`docs/editions.md`)
- `tools/oracle/` — headless-Wine rig that drives the original game as a
  behavioral oracle; **read its README before touching or running it**
- `BACKLOG.md` — root live-queue map and working conventions
- `docs/` — `mission.md`, `plan.md` (workstreams/dependencies), historical
  `feasibility.md`, `evidence/` (all proven format findings), `decisions/`,
  `refs/` (vendored ToTPP Lua API), `milestone-review.md` (release process),
  `environment.md` (machine setup/quirks), `lessons.md` (distilled
  process/rig lessons — read before driving the oracle), `manual.md`
  (player-facing user guide; describes shipped behavior; its original-game
  screenshots are the look-and-feel reference)
- `docs/evidence/` + `tools/golden.sh` — golden corpus; `make
  evidence-regen` after *intentional* format changes, then commit

## Commands

```sh
make test            # cargo test + py_compile + golden corpus (self-skips w/o CIVTOT_HOME)
make fmt clippy      # CI runs these with -D warnings
python3 tools/totctl.py save $CIVTOT_HOME/FallRome/ROMFALL.scn -o /tmp/walk.json
```

- `totctl experiment check|run|resume|compare|report` runs headless
  generated-world batches (#203/#204): docs/experiment-manifests.md. Scenario
  starts wait for #197.

`CIVTOT_HOME` points at the original install (reference box:
`/mnt/d/games/CIVTOT` — provisioning on a new machine: `docs/environment.md`).
In its root, **`civ2.bak` is the original unpatched executable** (no ToTPP;
use it for "what does the original do/import") and `civ2.exe` is the
ToTPP-patched one the oracle runs (details: `docs/environment.md`).

## Hard rules

- **Never commit original game assets** (sprites, maps, saves, sounds).
  Evidence artifacts are derived data only (JSON summaries, renders we made),
  small. The one exception is the user guide's five look-and-feel reference
  captures in `docs/manual/screenshots/original/` (owner decision 2026-11-25,
  `docs/lessons.md`); do not add more without the owner saying so.
- **Every format claim needs evidence** — an artifact in `docs/evidence/` or
  a check that re-derives it. No folklore from forums without verification
  against real data.
- The oracle's absolute paths stay in tools behind `CIVTOT_HOME`, never in
  library code.
- Continue autonomously through implementation, validation, fixes, and draft PRs
  for the active milestone. Batch progress across steps. Pause for an actual
  review gate or a blocker that requires the owner.
- **Agent work lands directly on main** (owner, 2026-12-19): commit to main,
  run the local gates, push — CI runs on main pushes. No agent branch or PR
  flow; independent milestone review stays owner-launched as below.
  **Exception: the parallel tracks** (owner, 2026-12-22) land through pull
  requests assigned to the current GitHub milestone; see
  `docs/tracks/README.md`, "Pull requests and the milestone".
- Releases are tags gated by independent review: read
  `docs/milestone-review.md` before proposing a version. **The main session
  never launches the milestone review** — the owner does. At a milestone,
  print the review-prompt template from that doc and stop; agent-launched
  reviews proved unreliable (owner decision, 2026-11-02).
- Prior art was license-audited (`docs/prior-art.md`); GPL projects are
  reference-only (no code copying). MIT vendors keep their notices.
- The checkout dir may be named `civtotre` while the remote is `totengine`;
  pass explicit working directories.
- **Walkthroughs, scenario history and specialized players have saved homes:** canonical judged walkthroughs (`diary.md`, `strategy.md`, `judged.md`, `.orders`, row in `docs/play/README.md`) live in this repository under `docs/play/` on a `play/*` branch merged by PR; the walkthrough index, hand/working records (`records/`) and scenario management/survey history (`scenarios/surveys/<commit>/`) live in the private `diegoami/totengine-walkthroughs` repository (`WORKFLOW.md` is the workflow and `scenarios/README.md` the scenario rules); every specialized `character-1` sheet or player program, winning or failed, is catalogued in `totengine-lab/SPECIALISTS.md` (raw lab games in `totengine-lab`); every walkthrough/result names the scenario file's native difficulty and barbarian levels (`hello.difficulty`/`hello.barbarian_level`). A scenario is learned by hand first through the unmodified seat (no scripts, characters, bots, `w`/`d`/`py` macros or modified seat as the hand player); only a proven hand win is replicated by a program, except that an already-proven winning program may be verified/renewed as the existing solution and never reported as a new hand win. Never leave a walkthrough, report or specialized player only in `/tmp` or a local session folder; game files, saves and secrets stay out of all repositories.
- **Old saved games do not matter** (owner, 2026-12-30): the project is not even alpha. A new version may refuse them, a setup line may change, and nobody is asked about it. A save must load in the build that wrote it, and recorded games (`.orders`) must go on replaying, for they prove the wins in `docs/play`.
- **Playing together** (owner, 2026-12-31): `client/together.rs` holds a program's orders as proposals, `seat::voice` is the one voice of the seat for it and `examples/seat.rs`, `seat::record` writes every scenario game as `*.orders`. A new `Command` needs words in `seat::words`. [How it is used](docs/play/together.md), [fragment](docs/tracks/fragments/play-together.md).
- **Durable state lives in the repo, never in an agent's private memory.**
  Sessions here run different agents (Claude, Codex and others), so
  anything a later session needs — decisions, direction, current work,
  lessons, owner preferences — goes into `AGENTS.md`, `docs/` or GitHub
  issues/PRs, not a tool-specific memory store (owner, 2026-11-27).
- Any review prompt written for the owner to launch (PR or milestone)
  tells the reviewer to **post** the verdict and findings on GitHub
  (`gh pr review --comment` / `gh issue comment`), printing the full text
  if posting fails; findings stranded in a reviewer session are lost
  (owner, 2026-11-09; milestone template: `docs/milestone-review.md`).
- **Client design: the original game is the target** — read
  `docs/decisions/0009-client-design-direction.md` before any UI work. The
  v0.11 prototype/design proposal and the shipped chrome (including Layout
  B's right column) were a provisional client to get started, not the
  design; move screens toward the original's top-band frame and look
  without asking, keep departures opt-in, and do not defend provisional
  layouts (owner, 2026-11-27).

## Status shorthand

**Going on from here (2026-12-25):** current state, next tasks, owner's decisions in force and the way changes get in are in
[`docs/handoff-2026-12-25.md`](docs/handoff-2026-12-25.md). Read it before starting work.
**Two agents work here in parallel (owner, 2026-12-26). Read [`docs/parallel-work.md`](docs/parallel-work.md) first:** it says which
files and issues are yours. The queue in [`docs/codex-goal.md`](docs/codex-goal.md) belongs to the engine stream (Claude) alone;
an agent of the lab stream (experiments, walkthroughs, #855, #856, #857, #859, #860) must not take rows from it.

**Governments, rates and research** (row 6, #117): `engine::native_ai::civ_pass` and `WorldState::add_research` give the policy `original-units-1` the original's choices, 6,000 native contexts of `tools/civ_pass_check.py`. A computer civ has no Anarchy. [Fragment](docs/tracks/fragments/row6.md).

**Report windows** (F1 to F9, F11): `client/ledger.rs` is the window all ten share, `engine::demographics` holds what F8 and F11 show, checked by `tools/report_windows_check.py`; `client/tests/ten_windows.rs` opens all ten in every installed scenario and fails where a text leaves its place. [Fragment](docs/tracks/fragments/report-windows.md).

**Site values** (goal row 3, #117): `engine::fertility` holds the original's fertility pass and every write of the site bits. New maps, foundings, the worker assignment, captures and CHANGETERRAIN call it. Generated maps have room for about 275 cities in the eight measured games under the original's founding rule. [Row 3 fragment](docs/tracks/fragments/row3.md).

**Treaties and talks of computer civs** (row 21, #117): `engine::native_ai::relations` and `treaty_on_step` give the policy `original-units-1` the original's meetings, wars, peace and alliances, 10,500 native contexts of `tools/civ_talks_check.py` and `tools/civ_talks_step_check.py`. What is said to a person is not ported. [Fragment](docs/tracks/fragments/row21.md).

**Starts** (goal row 22): `engine::start_balance` is the original's `0x487ea9`, called by `newgame::generate_for` for every new game. `free_research` holds Philosophy's free advance as well as Darwin's (row 16); `production_step` takes the old Palace (row 17). [Fragment](docs/tracks/fragments/row16.md).

`engine::palette::hidden_pixels` is the original's transparent-colour rule (`tools/sprite_key_check.py`); the clients' atlas cuts keyed pictures with it.

**Barbarians** (#876): `barbarian_unit.rs` is the unit AI `0x509a51` (`tools/barbarian_unit_check.py`), `barbarian_turn.rs` its loop at the head of the round. A session asks for it with `Command::WakeBarbarians`, as both clients do; journals without that word replay without barbarian turns.
A person answers `Decision::Ransom` with `Command::AnswerRansom`.

**NEGOTIATION** (#870): `negotiation.rs` is the evaluator `0x4d3450` (`tools/negotiation_check.py`). A matching clause forbids the talk, with or without actions; the person's peace talks ask it, a replay of older talks does not.

**A scenario's opening events** (row 23): a new game from a scenario file asks for them with `Command::OpeningEvents`, its very first input, as both clients do; journals without the word replay without them.

**Whole unit visits** (goal row 7): `tools/ai_visit_live_check.py` holds visits of long games against the original's loop, run by run; `native_staged_visits` replays 2,800 staged ones in every test run. A cut-off at the 21st run is the original's own behaviour: free railroad steps and refusals. Change `native_ai` only with both green. [Row 7 fragment](docs/tracks/fragments/row7.md).

**Bribing a unit** (#883): `bribe.rs` is the routine `0x4a88c9` with `0x4a7eb3` (`tools/bribe_check.py`). A person sends `Command::BribeUnit`; `original-units-1` bribes from its step and its unit AI; `builtin-1` does not bribe.

**Talks with a person** (row 9): `engine::native_ai::parley` holds the original's talk `0x450421` and the drift of attitudes `0x529fbd`, 6,000 native contexts of `tools/person_talks_check.py`. A question unwinds the talk and the answers run it again: never keep half a talk. The parts left out are listed in the [fragment](docs/tracks/fragments/row9.md).

**Scenarios for `original-units-1`** (row 9): `native_ai::saved` takes the plans over from the file and `scenario_blocker` says why a scenario is refused. Lift a refusal only with `tools/ai_visit_scenario_check.py` on a scenario that needs it.

**Watching** (row 28): `engine::human::watch` is a session with nobody's seat, `client::watch` its controls, `client::result` a scenario's result at the deadline. A watched game has no checkpoint. [Fragment](docs/tracks/fragments/lab-fall-of-rome.md).

**Corrections** (row 31): a rule repaired after games had begun is one bit of `Command::Corrections` (`air::SPENT_ATTACKERS` 1, `movement::ROAD_STEPS` 2, `founding::LATE_FIRST_CITY` 4, `air::UNIT_TABLE` 8, `air::PILLAGERS` 16, `events::EVENTS_APART` 32; 64 is taken for MOVEUNIT); a new game asks for those its rules need, `original-units-1` has them always, older journals replay without. Add a bit, not a new word.

**Lua scripts** (`crates/lua-host`): the scripts of scenarios made for ToTPP. The engine knows them only as `engine::scripts` (`Hook`, `ScriptHost`, correction bit 4096); the crate has the sandbox (`machine.rs`), the objects and functions of `civ.*` (`objects.rs`, `acts.rs`) and our own `civlua` and `functions`. Never a real file, clock or random number there, and no order that hangs on addresses: a checkpoint replays the scripts. What is not in `docs/refs/totpp-api-zerobrane.lua` was read in `TOTPP.dll` and says so. [Fragment](docs/tracks/fragments/lua-scenarios.md).

**Bots by seat** (row 32): `engine::lineup::LineUp` is a policy for each seat of a watched game; `native_ai::mixed` keeps the tables and treaties of civs that another policy plays beside `original-units-1`. `tools/arena.py bench` and `report` measure line-ups ([bench](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenario-bench.md)). `character-1` is that AI with settings of ours from a sheet (`engine::character`), for watched seats only; `original-units-1` stays the faithful policy and never has one ([plan](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md)). [Fragment](docs/tracks/fragments/row32.md).

**Older editions' files** (row 35): `tot_kit::old_save` turns a 0x27 or 0x28 file into the 0x32 form in memory, `modern_rules` completes its Rules from Test of Time's, `resources::old_sheets` moves picture cells; every decision is client policy, listed in the [fragment](docs/tracks/fragments/row35-old-scenarios.md).

**Automated units** (goal row 10): `native_ai/automated.rs` is a person's loop, not the computer's `run.rs`; `native_automated_visits` replays 2,400 native turns. Its unit AI state is lent for a visit in games whose opponents have none: never read `native_ai` outside one. A lent state holds no talks (`NativeAi::lent`): a meeting there leaves its marks at once.

**Population loss after city defense** (#824) follows the native battle rule
in `WorldState::attack`. A city can lose one citizen after a defender falls
to an attack launched from land. The [battle population probe](docs/tracks/fragments/824.md)
records the protections, city removal and 584 replay cases.

**Missile attacks on defended tiles** (#823) now detonate on legal attacks
with a signed attack byte of at least 99 unless SDI Defense intercepts them. The
move and battle probe, 121 native witnesses and replay are recorded in the
[missile strike fragment](docs/tracks/fragments/823.md).

**Production situation kernel** (track X slice 2, #119): `engine::original_production::situation`
replays the initial situation, census, room, early decision and defence against 1,536 native contexts.
The coverage and replay command are in
[`docs/evidence/original-production-situation.json`](docs/evidence/original-production-situation.json).

**Production eligibility kernel** (track X slice 3, #119): `engine::original_production::eligibility`
replays unit, improvement and wonder eligibility against 1,510 native queries.
Coverage and the replay command are in [`docs/evidence/original-production-eligibility.json`](docs/evidence/original-production-eligibility.json).

**Production ring, sales and airlift** (track X slice 4, #119): `engine::original_production::effects`
replays the ring and post-defence effects against 1,536 native contexts.
The coverage and replay command are in [`docs/evidence/original-production-effects.json`](docs/evidence/original-production-effects.json).

**Home improvement scores and weights** (track X slice 5, #119): `engine::original_production::home_improvements`
replays 24,785 candidate scores and both best choices against unpatched ToT.
The coverage and replay command are in [`docs/evidence/original-production-home.json`](docs/evidence/original-production-home.json).

**War and coastal improvement scores** (track X slice 6, #119): `engine::original_production::war_coast_improvements`
replays raw points and the marked flag against 6,385 native candidate scores across 1,544 contexts.
The coverage and replay command are in [`docs/evidence/original-production-war-coast.json`](docs/evidence/original-production-war-coast.json).

**Wonder scoring** (track X slice 7, #119): `engine::original_production::wonders` replays 9,017 native candidate scores and both best slots.
The native replay supplies overlapping rivalry bytes where the original state defines them.
The coverage and replay command are in [`docs/evidence/original-production-wonders.json`](docs/evidence/original-production-wonders.json).

**Envoy and trade-unit scores** (track X slice 8, #119): `engine::original_production::envoys` replays 4,347 native candidate scores, the unit-limit jump and all three best slots.
The coverage and replay command are in [`docs/evidence/original-production-envoys.json`](docs/evidence/original-production-envoys.json).

**Unit scoring** (track X slice 9, #119): `engine::original_production::units` replays 15,807 native scores and both best records across 1,536 contexts.
The coverage and replay command are in [`docs/evidence/original-production-units.json`](docs/evidence/original-production-units.json).

**Composed production chooser and wrapper** (track X slice 10, #119): `engine::original_production::chooser`
runs the scoring and effects kernels in sequence. `engine::original_production::wrapper` plans queue, production, stock and notice updates. `engine::original_production::chooser_wrapper` connects them.
The native commands and replay limits are in the [chooser](docs/evidence/original-production-composed.json), [wrapper](docs/evidence/original-production-wrapper.json), and [combined](docs/evidence/original-production-chooser-wrapper.json) reports.

**Transient production state** (track X slice 11, #119): `engine::original_production::state` tracks the last-city cache, best production, queue counts, founding flags, work requests and support.
The 1,088 native witnesses and replay command are in [`docs/evidence/original-production-state.json`](docs/evidence/original-production-state.json).

**Experimental production calls** (track X slice 12, #119): `native_ai::production` connects those kernels to generated `original-units-1` games. The [runtime boundary](docs/tracks/fragments/X.md#slice-12--experimental-production-calls) describes the call points and source projections. Earlier checkpoints for this experimental policy can differ on replay.

**Settler runtime** (Track E4, #117): generated `original-units-1` games use the native Settler decisions and apply founding or joining with the AI state attached. The native dispatcher owns terrain jobs and spends the unit's movement once per visit. The [E4 fragment](docs/tracks/fragments/E4-driver.md) records the dispatcher replay and the generated surface scope.

**Naval runtime** (Track E9, #117, #114): generated `original-units-1` games call the original's role-2 and role-4 ship decisions. The driver connects stack handling, port search, the landing ring and the city pickers to the ordinary movement action. The [E9 fragment](docs/tracks/fragments/E9.md) records the cargo and dispatch replays, scope and campaign counts.

**Aircraft runtime** (Track E10, #117, #114): the experimental policy connects the original's air routine, shared direction tails and missile launch to the ordinary movement and strike actions. The [E10 fragment](docs/tracks/fragments/E10.md) records native dispatch evidence and why the generated test games never reached air production.

**City work requests and AI notes** (Track E6, #117): the original `0x4cad56` calls the AI-note writer `0x4796d0`. The existing Rust kernels replay both as one sequence. The [E6 fragment](docs/tracks/fragments/E6.md) records the evidence. The [live-call slice](docs/tracks/fragments/E6-live-notes.md) connects pollution, pillage, surviving captures and submarine battles to their respective tables. The [work-site slice](docs/tracks/fragments/E6-work-site.md) adds land-work requests and movement and creation sighting notes.

**Computer purchases** (Track E7, #117): the generated `original-units-1` city loop applies C06's verified shield purchase after ordinary production and before support. Track X answers the purchase's emergency chooser call. See [E7](docs/tracks/fragments/E7.md) for admission and campaign evidence.

**Composed land caravan decisions** (Track E8 evidence, #117): seven directed land role-7 inputs reach the original unit AI return. The Rust kernel replays the caravan role boundary. [E8](docs/tracks/fragments/E8.md) records the effects and the remaining work before runtime admission.

**Composed land diplomat decisions** (Track E8 evidence, #117): the original unit AI reaches all five land role-6 exits on 12 directed surface inputs. The existing Rust diplomat kernel replays the role exit. [Land diplomat evidence](docs/tracks/fragments/E8-diplomat.md) records the cases, inputs and remaining runtime work.

**Land envoy runtime** (Track E8, #117): generated `original-units-1` games call the diplomat and caravan kernels through the native unit loop. The [runtime fragment](docs/tracks/fragments/E8-runtime.md) describes the mission and trade arrivals and the admitted land scope.

### Two editions and the OpenCiv2 references (2026-12-24, merged at `9a5aaea4`)

ToT stays the default edition; Multiplayer Gold Edition is a separate research
target named by `CIVMGE_HOME` (`docs/editions.md`; issues #775, #789–#792). Two
different projects are called OpenCiv2: the owner's fork of the C/C++
reconstruction of the original program (`OPENCIV2_REFERENCE`) and the C#
Cleanroom built from 65 specifications (`OPENCIV2_CLEANROOM_REFERENCE`). How each
may be used (its own test tools may be adapted with notice, its game code never), is in
`docs/openciv2-reuse.md`; the 65 specifications are mapped in
`docs/evidence/openciv2-crosswalk.json`. The Cleanroom's rules are MGE rules
until a ToT probe says otherwise (`docs/comparison-method.md`; paired results for ten
families: `docs/evidence/editions/editions-matrix.json`; corruption, moods, growth, plain
battles and the production switch are shared within stated bounds, while one-shot events, an
airbase's road discount, pollution's blast and tally, and the round's event phases differ).
`bash tools/cloud_setup.sh all` restores both editions and pins both references.

**Kernels of the OpenCiv2 wave that nothing calls** (track O): `engine::ai_purchase` (C06's
computer purchase phase) is slice E7 of decision 0010; its three inputs come from `0x505df1` and `0x473ac9`. The wiring steps are in `docs/tracks/fragments/O.md`.
(track Q) `engine::map_transit` (`0x57393c`) waits for a second map. Wiring steps: `docs/tracks/fragments/Q.md`; what only
ToT has: `docs/evidence/tot-extensions.md`.
(track T) `engine::map_choice` (`0x573e89`), `engine::map_crossing` (`0x571fa0`) and `engine::map_transporter` (`0x573c1f`, `0x572cbd`) join `engine::map_transit`: they wait for
several maps in `WorldState`. What that takes: `docs/evidence/tot-extensions.md`, "What `WorldState` must hold to play several maps".
The wave's result, open owner decisions and the proposed next wave: `docs/tracks/openciv2-wave-report.md`.

**The strategy pass's tables** (`engine::strategy_tables`, `tools/strategy_tables_check.py`): 7,000 native contexts of `0x5063c6..0x50841e` and `0x473ac9`, 212 breakages
killed. Policy, military units and strength per landmass, notes, founder's marks, type counts, wonders per group. Not called by the engine; slice E1 of decision 0010 calls it.

**The strategy pass's missions** (`engine::strategy_missions`, `tools/strategy_missions_check.py`): 6,000 native contexts of `0x505df1..0x5063c6`, `0x50840f..0x509a51` and the whole
routine, 271 breakages killed. Paratroopers brought up, the choice of a government, old units upgraded or disbanded, a note for each unit, the notes' ageing. Not called by the engine; its call follows slice E1 of decision 0010.

**Pollution and warming run in the turn** (track U, #23): `run_city_phase` and `run_turn` call `engine::pollution`; the counters are `WorldState::warming`.
The staged scenario rounds keep a pass without the city pollution (`run_civ_city_phases`): their recordings never covered its draws.
`client::news` words and gathers the notices (`human::Notice`), one box a turn.

**A NOSCHISM event prevents a civil war** (#799): `capital_phase_with_events` asks `engine::no_schism`; captures take the event engine.

**One step for every ordinary order** (track R): `WorldState::step_unit` is the step of every ordinary order (the original's rules, #803); `move_unit` and `move_unit_with_routes` keep the older rules for the staged scenario code only.

**The original unit AI plays** as the experimental policy `original-units-1` (`engine::native_ai`, [decision 0010](docs/decisions/0010-unit-ai-wiring.md), slices E1 to E12): land fighters, defenders, diplomats and caravans in headless generated campaigns,
never a default. `builtin-1` stays unchanged, and a test holds it to that. Before touching it: its turn-start strategy pass (`engine::strategy_tables`, `engine::strategy_missions`) is called from `native_ai::strategy`: for a person's civ and the barbarians it gives tables and touches nothing else, and it
disbands old units that nothing replaces until #119;
its unit AI sees the whole world and nothing of that may reach an observation, an order result or a log line; and the tile's unit bit is not kept by ordinary moves, so the block answers it from the live units
(`asking_live_units`).


### v0.31.0 release (2026-12-30): scenarios play as they are meant to

**v0.31.0 is RELEASED** by the owner's decision after one review round (Codex (GPT-6) BLOCK on #993 at `95cbbc2e`; all eight findings fixed in PR 1010,
not reviewed again; the tag is the merge of the release documents). Rules learned: a script's keys that are tables have no order of their own (`prelude.lua`, `keys`);
whatever a player is told of a foreign city goes through `engine::recall`, never the live city; a test over an installation may be strict only
about files that were looked at here. Readiness: `docs/v0.31.0-readiness.md`; notes: `CHANGELOG.md` `[0.31.0]`.

### v0.29.0 release (2026-12-23): ending a game

**v0.29.0 is RELEASED** at exactly reviewed SHA
`cf869e7328e3b2bcd1750bac1daa02ce988cf447` (Codex (GPT-6) AGREE on #760 round
3, after BLOCKs at `3fbdc54f` on #762 and at `c861345c` on #764, both fixed
before the tag). The release was created by the owner. Theme: conquest, defeat,
the date limit and retirement with the original's final score (`engine::victory`,
#97 without the spaceship), a destroyed tribe restarted by a new one
(`engine::restart`), and city-window work (#561, #566, #568, #610 in part).
Rule learned: every turn starts through `Game::begin_turn`, and any code that can
kill outside an order must be followed by `check_endings`. Release notes:
`CHANGELOG.md` `[0.29.0]`; readiness: `docs/v0.29.0-readiness.md`.

### v0.28.0 release (2026-12-23): browser reliability, experiment batches

**v0.28.0 is RELEASED** at exactly reviewed SHA
`2d8357f736f128d400d740110d14e58caa3aed73` (Codex (GPT-6) AGREE on #748 round
3, after BLOCKs at `68a37308` on #749/#750 and at `0742b36f` on #752/#753, all
fixed before the tag). The release was created by the owner. Theme: a browser
click or key acts only on the screen the player saw (`play.js`, `make
check-browser`), `totctl experiment resume/compare/report`, and the unit AI
replayed in sequence from `0x517c24` to its return, still **not wired**.
Release notes: `CHANGELOG.md` `[0.28.0]`; readiness:
`docs/v0.28.0-readiness.md`. On `main` after the tag: ending a game (#97
without the spaceship, PR 755).

### v0.27.0 release (2026-12-22): the original unit AI, ported block by block

**v0.27.0 is RELEASED** at exactly reviewed SHA
`1ede7aaf73c3db5b730bf17db71b12b2251c0424` (Codex (GPT-6) AGREE on #738 round
2 after round 1's BLOCK at `e8abd30` on #739-#742, fixed by `1ede7aa`).
Follow-ups #743 (keyboard-help rows under the Close buttons) and #744 (the
unit loop's transport retry is in the first pass, prose only) are fixed after
the tag. The release was created by the owner. Theme: the rest of the unit AI
`0x50ee31`, its dispatcher `0x51b2bf` and the computer civ's unit loop
`0x51b414` are ported as native-checked kernels under
`crates/engine/src/ai_ferry/`, **not wired** into the built-in AI (the wiring
is the owner's decision). Release notes: `CHANGELOG.md` `[0.27.0]`;
readiness: `docs/v0.27.0-readiness.md`.

### v0.26.0 release (2026-12-17): conquest, civil war and Go To's fallback

**v0.26.0 is RELEASED** at exactly reviewed SHA
`7e614be29a9d0353fc4b663a5b29c4f7fa08dc53` (Codex GPT-6 AGREE on #719, round
two; round one BLOCKed at `d562d46` on #720-#723, fixed by #724). Follow-up
#727 (aircraft Go To built the region maps before skipping the fallback) is
fixed by #730.
The release was created by the owner (the agent session cannot create
releases). Theme: the capture dispatcher
`0x53c765` is ported whole and wired into captures (partisans, a human
captor's production, Incite a Revolt's transfer), the civil war runs when a
computer civ's Palace city falls and its new civ is hosted with the
original's setup, breaking an alliance sends units home, and a human's Go To
has the coarse-region fallback. The new-civ initializer, unit creation,
placement, refresh, the palette routines, Automate Settler's command and the
unit AI's prologue with the AI's ship routines are ported and native-checked
but **not wired** into the built-in AI (wiring the original unit AI stays
behind the complete playable clients, as above; the state it needs is listed
in `docs/remote-handoff.md`, "Wiring prerequisites of the unit-AI kernels"). Release notes: `CHANGELOG.md` `[0.26.0]`; readiness:
`docs/v0.26.0-readiness.md`. The long step list below (steps 38-74) is the
record of this release.

### v0.25.0 release (2026-12-15): air units, Spy missions, treaties and nuclear weapons

**v0.25.0 is RELEASED** at exactly reviewed SHA
`24828c1232a58b56cf7a2bc0ef98d6721b5669d3` (MiniMax-M4 AGREE on #662, round
two; round one BLOCKed at `cdba438` on #663, fixed by #668). Follow-up #669
(four missing mutation lists) is open. Theme: the air game and the
diplomatic game, from unpatched `civ2.bak`: air units, the Spy Options
missions with their lists, the nuclear blast and the missile's strike, the
loss incident, the treaty-break consequences (wired into Pillage, the move's
and the events' MAKEAGGRESSION, and captures/Paradrop) and the capture
dispatcher's first part. Release notes: `CHANGELOG.md` `[0.25.0]`;
readiness: `docs/v0.25.0-readiness.md`. After the tag, the next steps are in
`docs/remote-handoff.md` (the battle's and `0x5490e9`'s treaty-break calls,
the cascades, the civil war, the dispatcher's notices).

### v0.24.0 release (2026-12-04): ships, and next work

**v0.24.0 is RELEASED** at exactly reviewed SHA
`3ef9fa3a4a073cacb4d61502e3cfa9470c4f9339` (DeepSeek V4.1 Flash AGREE on
#632, round two). Theme: ships, on both clients, from unpatched `civ2.bak`.

- **Sea transport** (#628): boarding, carrying, landfall and Unload.
- **Battles and losses** (#629): naval battles, stack kill, cargo lost
  with its ship, battle firepower, the difficulty adjustment, Trireme loss,
  and UNITKILLED once per reported death.
- **Marines** (#630) attack from ships, and the map draws a stack's head.

Round one BLOCKed on #633 (a Trireme sank in its own city) and #634 (the
landfall dialog came before the attack). #639 fixed both, backed by 300
native coast contexts, and also fixed #635, #636 and #638. This is a source
release. Readiness: `docs/v0.24.0-readiness.md`. Keep the tag at the exact
reviewed SHA.

Evidence: `tools/sea_transport_check.py` (800 contexts) and
`tools/unit_loss_check.py` (1,300), replayed by `engine::transport` and
`engine::losses`.

**Owner-visible change of an old rule.** The engine used to kill only a
beaten defender, from a live FallRome battle. The reference install runs
ToTPP with `[NoStackKills] Enabled=1`, while unpatched `civ2.bak` kills the
stack. The engine now follows `civ2.bak`, and the reviewer accepted this.
`crates/engine/tests/combat_install.rs` asserts the rule and re-reads
`TOTPP.ini`.

Still open:

- AI ferrying (#114);
- #563's both-client acceptance by the owner;
- next work: pathfinder #562, G city list #623, pillage #561, overlay
  sprites #568 and #622.

Review follow-ups #637 and #640 were fixed by #642 (merged at `0e0ac91`).

**Air units #564 are in progress, as the v0.25.0 theme.** The first slice
(#643, merged at `5bfcdd8`) ports flying, turns aloft, refuelling,
crashes, the `FIGHTER`/`OCCUPY` refusals, missiles and Carriers from the
move routine `0x54c69b`: `engine::air`, `tools/air_units_check.py` (1,000
contexts), evidence §Air units. The second slice ports the turn-start
unit pass `0x471cdf`: healing for every unit and helicopter attrition,
with the record's "tried to move" flag `0x40` as `Unit::moved`
(`engine::upkeep`,
`tools/unit_upkeep_check.py`, evidence §Turn-start unit upkeep), merged
by #644 at `3206d98`. The third lets helicopters occupy cities like land
units, refuses ships with `OCCUPY` and wakes refused units, and clears a
capturer's damage (`tools/helicopter_capture_check.py`, evidence §Taking
an undefended city), merged by #645 at `15a5860` (tree == CI-passed head
`c9c9afd`). The fourth slice ports Airlift (`0x54a474`/`0x4a8e2c`) and
Paradrop (`0x549316`/`0x4a9014`) on both clients: `engine::airdrop`,
`tools/airlift_paradrop_check.py` (2,000 contexts), evidence §Airlift and
Paradrop; the unit record's "dropped" flag `0x10` is `Unit::paradropped` and
the city's "airlifted" flag `0x10000` is cleared each city pass. Engine
policy: a human drop onto a treaty city is refused (the incident check
`0x53aede` and its treaty-breaking effects are not ported). Probes chain
`sea_transport_check` → `unit_loss_check.Original` →
`air_units_check.Original`; Unicorn and `civ2.bak` are needed only to
regenerate evidence, never to build or test. Still to do, with their
native leads: none outstanding beyond the coarse-region fallback of the Go To
step finder (below) and the treaty call sites.
The tenth slice ports the route search `0x48c9c5` (`engine::pathfinder`,
`tools/pathfinder_check.py`, 800 contexts and 1,566 searches, evidence
§Pathfinder). It floods from the destination over a 48 x 48 cost map with a
FIFO ring queue, and the cost map is **cached** between calls (a call for the
same destination whose start already has a cost floods nothing, whatever the
budget, type or civ): `WorldState::route_search` takes the caller's
`PathCache`. The first-step answer is the direction 0..7 or -1; the
reinforcement's `> 0 && != 8` is just `> 0` (the search never says 8, and
direction 0 never sends a unit, a native quirk). `reinforcement_search`
replaces the old `goto_step` stand-in.
The eleventh slice ports the Go To step finder `0x48e615` (`engine::step_finder`,
`tools/gotostep_check.py`, 800 contexts and 2,355 queries, evidence §Go To step
finder): the direction by signs for an adjacent destination, the route search
within 23 steps, else a greedy choice among the neighbours (straightness,
zones of control, rails, roads, rivers), giving up by clearing the orders and
spending the movement. The **coarse-region fallback `0x48dd22`** (region maps
`0x5deaf0`/`0x5deaf4` that the engine does not build; `0x48e33b`, `0x48e297`,
`0x48dbe4` under it) is **not ported**; the probe leaves those maps empty. The
record's `+0x0d` (the AI planner's last direction) and flag `0x8000` are
request inputs.
The twelfth step **wires the finder into the human's Go To** (`engine::goto`),
replacing the engine's Dijkstra `goto_step` (a behaviour change, in CHANGELOG):
the route reads the true map, not the explored tiles; kept as engine policy are
the refusal of a step onto a foreign unit (never an attack), the one-walk cost
map and the walk's own last direction. The clients' path preview is a separate
planner and still reads explored tiles.
The thirteenth step ports **G's city list** `0x5493c7` (`engine::goto_list`,
`tools/goto_check.py` `list` contexts, evidence §Go To) and binds it on both
clients (`Modal::GoTo`, "Select Destination for ...", the original's "All
Players" toggle): owner's cities, else known ones, filtered by domain (landmass,
fuel, shared water). G no longer waits for a click; the list's "Pick on map"
button is an opt-in stand-in. The list text's decoration is ported too
(`goto_city_marks`, the twentieth step: a Settlers-role unit sees the count of
polluted tiles around each city, any unit an Airport in an own city; the
clients word it as "Name (3 polluted) [Airport]", the layout is presentation).
The fourteenth step binds the original's **map drag** (cursor mode `0x1fe`,
release `0x40e83b`) on both clients (`Input::Drag`). Decoded from `0x40deb9`
(left press, only in Moving Units mode `[0x67a6e8]==1`: Shift via
`GetKeyState(0x10)` enters at once, else a 400 ms timer `0x40de0d` does) and
the click handler `0x40e3b6`, which runs on the release. The **hold-400 ms
route is bound too** (twenty-second step): `client::map_drag_press` (Shift, or
held >= `MAP_DRAG_HOLD_MS`, never a double click's second press, `0x40e10c`)
decides on the release in both clients; SDL now sends every left click on the
button-up, as the browser's `click` event always did; `play.js` carries the
same constant (a browser test checks it). Since 2026-12-31 (owner) it must begin
on the selected unit, however quick; any other drag moves the map (`client/hand.rs`,
`tools/check_play_input.js`), a press held still is as before. A drag released on
the unit's own tile stays a click (engine policy). Outside Moving Units mode or off the map a
drag is a click.
Entry code is read, not executed; the release writes are the probe's.
The fifteenth step ports **Pillage** #561 (the command `0x548c61`, Shift+P, and
the worker `0x4a35da`: `engine::pillage`, `tools/pillage_check.py`, 2,400
contexts, evidence §Pillage) on both clients: the pick menu "What should we
destroy?" from two things up, the original's auto choice otherwise (Partisans
only road/rail), the remembered-tile refresh and war with the nearest city's
owner, all movement spent. The incident check is asked once where the original
asks it twice (command, then worker); not ported are the treaty-break
consequences `0x44af04`, the AI note `0x4796d0`, the other-map end of a
transporter (`0x572e57`) and the AI's own use. The command skips a city in slot
0 (`> 0`) and the worker does not (`>= 0`), ported as is. Found on the way: the
base probe harness's diplomacy-table clear runs 0x18 bytes into city slot 0, and
unit placement overwrites the tile owner nibble set earlier; the new probe
fixes both. Open candidates after it: overlay sprites #568/#622, the AI's use
of the pillage worker, treaty-aware movement call sites.
The sixteenth step draws the original's **improvement pictures** (#560/#568) on
both clients from `Terrain1` (crops in `atlas.rs`, evidence README §Improvement
overlays, `client-atlas-v3.json`): road/rail pieces by neighbour (hub when
alone; which neighbours connect is a presentation rule, not decoded), and
irrigation, farmland, mine and pollution, and the sixteen `Terrain2` river
cells (picked by diagonal river/ocean neighbours, as the sheet's legend shows),
and the ocean's coastline (four 32 x 16 diamonds per water tile, one of eight
pictures each by the three neighbours beside it, from the legend's glyphs) and
the four river mouths (placement a presentation rule).
The fortress and airbase pictures come from `Cities` (last row, labelled; tile
byte `& 0xC2` = `0x40`/`0x42`). The Open demo keeps provisional marks (selected
by the atlas lacking `road-0`). The clients load `Original/*.BMP`, not the
root's differently drawn `*.gif`: measure on the BMPs.
The seventeenth step (#564) puts **treaties in a human's step**
(`engine::treatymove`, `tools/treaty_move_check.py`, 1,500 native contexts,
evidence §Treaties in a step): the incident check asks before an attack on a
civ under peace/alliance (mask `0xD`, the battle's `0x541e86`) and before
taking an undefended city under any treaty (`0xE`, the move's `0x54e8e6`);
an alliance is refused, a human's every attack ends the treaties
(MAKEAGGRESSION) and marks `0x200`. `Order::MoveSure`/`OccupySure`,
`Command::MoveSure`/`OccupySure`, `Human::preview_step`, both clients' confirm
dialog. AI attacks keep ignoring treaties (engine policy). A land unit's step
onto an ally's city is the original's rest (`allied_rest`, `OrderResult::Rested`,
`ALLIEDREPAIR`; 140 native contexts; aircraft and ships never rested there).
Not ported: the AI's stop under a treaty and the consequences `0x44af04`.
Leads for `0x44af04(who, whom, third)` (read, not run; callers `0x53acd2`
inside MAKEAGGRESSION, `0x5490e9`, `0x4a44e5`, `0x4a45b6` and eight more, `third`
is -1 or `[0x5f4660]`): it bumps the per-pair counter byte `+0x5f68f0` and
`who`'s reputation byte `+0x5f68c6` (the alliance case: +1 if difficulty > 0
and `who` lacks wonder 20; a Fundamentalism-like government byte
`[0x607772+who] == 7` with word `0x5f6910 > 4` adds one more), calls the
attitude changer `0x447160(third, who, -25/-15/-5)` (`0x4546ae`/`0x4546dc`
attitude get/set), sets the treaty word to war (`0x4545d2(who, whom, 0x2000)`)
and, for a human `who`, bits `0x80800` with a turn stamp `[0x607648]`, then
`0x44ab7d(whom, who)` (allies of `whom` join the war, with UI messages) and
`0x454cc7` (clears alliances, with UI). The two cascades `0x44ab7d` and
`0x454cc7` are UI-heavy; port the counters and attitudes first. Found on the way: `engine::incident`'s old claim that
every caller passes `0xE` was wrong (the battle passes `0xD`). Also decoded, not
ported (AI work, gated): the original AI calls the pillage worker `0x4a35da`
from two places, `0x50b4b7` (the neighbour-scoring routine `0x509a51`, when no
good attack exists, standing outside a city near a human civ's city on a tile
with irrigation/mine/fortress, or a road for Partisans) and `0x515cf5` (the
unit AI `0x50ee31`, a richer block). The AI's first call, the block `0x50b3ca`, **is ported**
(`WorldState::ai_pillage_block`, `tools/ai_pillage_check.py`, 1,500 contexts,
evidence §AI pillage block; `BuiltInAi::pillage_order`, `Observation::human_mask`);
the second (`0x515cf5` in `0x50ee31`) is not. Open candidates: the second AI
pillage block, the treaty-break consequences `0x44af04`.
The eighteenth step (#566) ports the **Caravan arrival menu** `0x54bf25` and Help
Wonder (`engine::caravan`, `tools/caravan_check.py`, 1,500 native contexts,
evidence §Caravan arrival): a role-7 unit stepping onto a city meets the menu
(Keep moving / Establish trade route / Help build wonder; item 2 when the city
builds a wonder, `<= -0x28`) before the step, for a human on their own city; a
computer civ or a foreign city takes the routine's flag instead (route or
move on). Help Wonder adds cost x `@COSMIC` row 4 to the shield box (as
Disband's refund) and uses the unit up. `Order::HelpWonder`,
`Command::HelpWonder`, `Modal::Caravan` on both clients. **Not ported:** the home
city's refresh bit. The Go To arrival is wired since (twenty-first step, no new probe:
the `0x54c04a` Go To branch is in the 1,500 vectors): `engine::goto` passes through
cities on the way and stops before its destination city, orders cleared
(`goto_caravan_gate`, `Human::preview_goto_gate`); the clients open the menu after the
Go To command; a gate met at a turn start only wakes the unit (engine policy). The
twenty-fourth step wires `Arrival::Route` (no new probe: the move routine's order read
from `0x54ccc6`..`0x54cf62`): a land caravan's step onto a city whose `0x54bf25` flag says
route (a foreign city, or any city of a computer civ's caravan) establishes it at once in
`Order::Move` (every civ) and in a Go To walk, before the attack, capture and allied-rest
branches (`WorldState::caravan_route_on_step`, `Human::preview_caravan_route`; both
clients send the step without a confirmation). Only the zone-of-control refusal of a step
onto an empty tile (`0x54ccd3`) comes first, asked with the engine's zone test
(`0x56b307` itself not ported). The nineteenth step ports
**Establish trade route** `0x4338a8` (`engine::trade_route`, `tools/trade_route_check.py`,
1,500 contexts, evidence §Establish trade route): the one-time bonus, the slots
(`0x433585`) and the destination's return route; `Order::EstablishRoute`; cities now
read their supply/demand commodities from saves (`City::route_supply`/`route_demand`,
not in the checksum). The twenty-third step ports the **supply/demand refresh**
`0x430232` (`engine::supply_demand`, `tools/supply_demand_check.py`, 1,500 contexts with
both score arrays, evidence §Supply and demand; 11/12 mutations killed, one equivalent):
called at founding (`0x43335a`, so founded cities have lists and no `0x20000`), in the
city-totals pass (`0x4c46b7`, gated by the flag or `(turn + slot) & 15`) and after each
route slot write (`0x433585` refreshes both cities; `set_route_slot` now sets `0x20000`;
`apply_route` takes the refresh as a hook so the trade-route replay checks the recorded
calls). The landmass size is the saved table word `+0`, kept in the new
`MapState::landmass_sizes` because some scenario games carry 0 there and keep it; maps
without a table count land tiles (engine policy). The road counter is an uninitialised
native stack slot; the engine starts at 0 (engine policy). The old lead's "government
word" `0x5f68ae` is the leader id (`ai_state.leader_ids`). Not shown in either client:
the city window's supply/demand lines (`0x4c5fc4`/`0x4c6208`). Other readers, not
ported: `0x4e5d1e`, `0x4e68b4`, helpers `0x430176`/`0x4301d4`, `0x421f5e`, `0x40d29f`.
The twenty-fifth step begins **the Diplomat family** (#566): `engine::diplomat`,
`tools/diplomat_check.py` (1,500 contexts of `0x4a53ab`, evidence §Diplomat missions;
14/15 mutations killed, one equivalent). Ported: the move routine's gate (`0x54cf7c`: a
land unit of role 6 stepping onto a city of another civ, after the Caravan check; the
move ends there), the contact mark `0x4545d2(civ, owner, 1)`, the Spy Options menu
(items 0..6 by Game.txt `@SPYOPTIONS`, item 6 greyed by a Palace or, in a Sci-fi or
Fantasy game, by an unbribable defender of a barbarian city: `@UNITS_ADVANCED` field C,
`Rules::unit_min_bribe`), the computer's choice `0x4a59d8` (CRT `rand() % 3` under treaty
bit `0x10`; reads the target civ's word `+0x1c`, save `@36`, `ai_state.civ_word_1c`,
meaning not decoded), and missions 0 Establish Embassy (`0x4a5bc7`, treaty bit `0x80` one
way; a human's Spy spends one unit of movement, other units are used up) and 1
Investigate City (`0x4a5d7c`, city flag `0x400000`; the handlers test the civ's human bit,
not the turn on screen). `Order::DiplomatMission`, `Command::DiplomatMission`
(checkpoint `diplomat-mission`), MCP `DiplomatMission`, `Human::preview_diplomat`,
`Modal::Diplomat` on both clients. A human's `Order::Move` there is refused (pick a
mission); a computer's runs its choice, and missions 2..6 are refused ("not available
yet") with the contact marked. Not ported: missions 2..6 (`0x4a5f29` Steal Technology,
`0x4a67b2` Industrial Sabotage, `0x4a7053` Poison Water, `0x4a7247` Plant Nuclear,
`0x4a7596` Incite a Revolt; the table at `0x4a7e5e`), the Spy's escape `0x4a46c6`
(rand draws, `0x42fffc` nearest city), the network item 7, the tile routine `0x4a88c9`
(a step onto foreign units outside a city), the embassy report `0x426f3e` and the
read-only city window `0x4eabed` (clients only say what happened), and the owner's
ENEMYEMBASSY/ENEMYINVESTIGATE notices (`Outcome::owner_told`). A cancelled menu sends no
order, so the contact mark the original makes before its menu is not made (engine
policy). A Go To stops before a foreign city for a Diplomat (engine policy).
The twenty-sixth step ports **Steal Technology** `0x4a5f29` with the Spy escape `0x4a46c6`
and its pre-check `0x4a4bda` (`engine::steal`, `tools/steal_tech_check.py`: the whole
routine `0x4a53ab` from its first instruction, 2,000 contexts in 24 random worlds, 1,283
reaching the handler, evidence §Steal Technology; 17/18 mutations killed, one equivalent).
Quirks kept: the group test `0x4a2111` is asked with the loop counter, not the row; a
candidate the space-race rule rejects still stands when nothing better follows; a foiled
thief is exhausted, not deleted. `Detail` and `Answers` in `engine::diplomat`;
`Order::DiplomatMission`/`Command::DiplomatMission` gain `sure` (INCIDENT and STEALHARD,
`Human::preview_steal_questions`), `OrderResult::MissionDone` a `detail`. Engine policy:
one `sure` flag answers both questions up front (the original asks STEALHARD only after a
technology is found); the clients take STEALSPECIFIC's random answer (until step 33). Not ported:
the diplomatic incident `0x4a411a(civ, victim)` after a lost thief (reported in
`Outcome::incident`; the open lead for the treaty-break consequences below), the human
Spy's technology list `0x53b26b` (ported in step 33), the owner's
notices, the network messages.
The twenty-seventh step ports **Industrial Sabotage** `0x4a67b2` (`engine::sabotage`,
`tools/sabotage_check.py`: the whole routine again, 2,000 contexts reusing the steal probe's
worlds and stubs, evidence §Industrial Sabotage; 16/16 mutations killed). The random target
(`rand() % 40`, then the first improvement the city has among ids 2..35 except 17), the human
Spy's STEALSPECIFIC-like question (cancel or random; the list is step 34), the production
roll (`n = 2`, +1 Spy, +1 veteran; only with a shield box above 0), the effect and the
escape `0x4a46c6(unit, 0, victim)` of step 26. Quirks: **the damage is done only when the thief's
or the victim's civ is a human's** (`0x4a6cc8`; computer against computer does nothing but the
escape, reported as `engine::sabotage::NO_DAMAGE`), the production roll is drawn even when the
target was already production, and there is no defender roll. `Detail::Sabotaged`; a human's order
needs `sure` only for the INCIDENT question. Not ported then: the human Spy's improvement list
(step 34), the incident `0x4a411a`, the
notices (`0x490851`, `0x4f0910`). The probe class `sabotage_check.Original` subclasses the steal
probe's (`FIRST_STOP`/`THISCALL` class attributes).
The twenty-eighth step ports **Poison Water Supply** `0x4a7053` (`engine::poison`,
`tools/poison_check.py`: the whole routine again, 2,000 contexts reusing the sabotage probe, 520
in the handler, evidence §Poison Water Supply; 16/16 mutations killed). Effect: the city's size
byte (read signed) shrinks by one when above 1, else its food box is emptied (the menu offers the
mission above size 1 only, so size 1 comes from the computer's choice); `0x42fa90(city, thief)`
sets the thief's bit in the city's knowledge mask and copies the size to that civ's remembered
size; the escape `0x4a46c6(unit, abs(rand()) & 1, victim)` takes **one extra draw as its mode**.
No defender roll and no human gate. `Detail::Poisoned`. Not ported: the incident `0x4a411a`, the
notices (`0x4f0910`, `0x45a4b0`). Next: see step 30 (Plant Nuclear).
Leads (read, not run): **Incite a Revolt** calls `0x4a4d03(victim_civ, spy_x, spy_y)` at
`0x4a7629`. This helper scans live cities (record dword +86), checks the active map
and victim ownership, requires Palace (improvement 1), and returns the minimum
`0x566dad` distance capped at 16. A scratch native execution matched this reading in
1,200 seeded contexts, including 309 results at most 1 and 484 at the cap.
The mission refuses at distance at most 1 (AI falls back to Steal Technology).
At `0x4a7673` the victim's government byte 3 caps the distance at 10, and
improvement 7 halves it. The price begins at
`((victim_gold + 1000) / (distance + 3)) * signed_city_size` at `0x4a76cb`.
The next branches apply signed fallback 30,000, city flag mask `0x01`, a negative
`0x57054f` return, previous-owner discount and Spy/veteran discounts. Probe the
human affordability/choice gates `0x4a7840..0x4a7aaf`, then the deduction
`0x4a7ada`, escape `0x4a7b3e`, choice-1 incident `0x4a7b5e` and transfer
`0x4a7bf1` into `0x4a4e19`. The latter touches the surrounding 21 tiles
(`0x5711c9`, `0x57027a`) before branching on the old and new owners.
The price and transfer are disassembly leads and need native replay with
world mutations captured before admission.

The twenty-ninth step ports **Incite a Revolt** `0x4a7596` (`engine::incite`,
`tools/incite_check.py`: the whole routine `0x4a53ab` again, 1,800 contexts plus 269 gold-boundary
variants, evidence §Incite a Revolt; 27/27 mutations killed). The gates (Democracy ends it; a
Palace within one tile ends it, a computer thief then steals technology), the price, the deal (a
computer needs twice the price and no treaty bits `0xe`; a human's menu pays once or, under a
treaty, twice), the payment, the civ word `+0x1c` += 2, the escape `0x4a46c6(unit, 0, 0)`, the
incident `0x4a411a` for choice 1 (reported, not ported) and the transfer `0x4a4e19` (the 21 tiles
shown and remembered, the victim's units on or beside the city changed over). `Order::InciteRevolt`
/`Command::InciteRevolt` (checkpoint `incite-revolt`, MCP `InciteRevolt`), `Human::preview_incite`,
`Modal::Incite` on both clients; the Spy menu's item 6 opens it. **Not ported, engine policy:** the
capture dispatcher `0x53c765` after `0x53d2ee` (civil war, notices; the first part is step 35); the
engine's city keeps size/buildings/production and changes owner, supported units of the victim are
disbanded (`displace_city_units`), MAKEAGGRESSION runs for choice 1 as the dispatcher's first act.
The per-type unit counts `0x5f6980` are not modelled. Open: the dispatcher's mode 1/2 effects need
their own probe before the policy can be called faithful.

The thirtieth step ports **the nuclear detonation** `0x540a13` with its tile effects `0x570b62`
(`engine::nuclear::detonate`, `tools/nuclear_check.py`: 2,000 native contexts on the pillage
probe's 20 x 20 map, evidence §Nuclear detonation; 20/20 mutations killed) and **Plant Nuclear
Device** `0x4a7247` on top of it (`tools/plant_nuclear_check.py`: the whole routine `0x4a53ab`,
2,500 contexts, 760 in the handler, evidence §Plant Nuclear Device; 13/13 killed). The blast kills
every stack on the nine tiles around the target (the head's owner, when it is not the attacker,
gets treaty bits `0x110`, the attacker `0x20000` and the attitude 100), halves the cities there
(a city tile is `flags & 0xc2 == 2` with an owner nibble below 15), strips fortress/`0x20`/rail/road
by `rand() & 1` flips, leaves fallout on land and remembers every tile for civs 1..7; an SDI city
of another civ within three tiles stops a *missile's* blast only. Plant Nuclear: yes/no box, the
escape pre-check (`spy_escape` mode -1) three times (four at a Palace), the blast as the thief's
civ, then with a government byte other than 4 one draw `% 2` (`% 4` veteran) that makes every other
civ attitude 100 and war. Order: `DiplomatMission` with `sure` (the box); both clients confirm
with their own text. Engine policy: the landing table `0x66f8c6` is "ocean only" (as
`engine::airdrop`), the counter `0x607662` is reported in `Blast::fallout` and not stored,
notices and per-type unit counts are not modelled. **Not ported at the time:** the missile's nuclear path in
the move routine (`0x54e6e8`, attack >= 99; step 37), the incident
`0x4a411a` (step 31) and the treaty-break consequences `0x44af04` (step 32). Next: the cascades
`0x454cc7`/`0x44ab7d`, then the Spy's lists.

The thirty-first step ports **the loss incident** `0x4a411a(civ, victim)` in full
(`engine::incident::loss_incident`, `tools/loss_incident_check.py`: 3,000 native contexts,
evidence §Loss incident; 22/22 mutations killed). The routine is a pure function of the treaty
words, the humans, government 4/5/6, the network mode, the option word `0x5d6610`, the advance
counts and the senate switch; it applies `0x447160`, the treaty clear/set helpers and word bit
`0x10` and **reports** (`Loss::steps`) the boxes and the callees not ported (`0x44af04`,
`0x44729b`, `0x448c78`, `0x52588e`, a `stamp:` for `0x5f7380`). `Order::DiplomatMission` applies it
with the boxes answered no. **Not ported:** those callees except `0x44af04` (step 32).

The thirty-second step ports **the treaty-break consequences** `0x44af04(who, whom, third)`
(`engine::treaty_break`, `tools/treaty_break_check.py`: 2,000 native contexts, evidence §Treaty-break
consequences; 22/22 mutations killed): counters, reputation, the third civ's attitude (-25 alliance,
-15 peace/cease-fire, -5 otherwise), the war word `0x4545d2` and the human's `0x80800` with the turn
stamp. The loss incident's `0x44af04` step runs it (`Order::DiplomatMission`). **Not ported:** the
cascades `0x454cc7` (clears alliances) and `0x44ab7d` (allies join the war), both with UI; the
counter table `0x5f68f0` and stamp table `0x5f7380` are not world state (reported as steps); the
other callers (MAKEAGGRESSION `0x53acd2`, `0x5490e9`, the battle, Pillage, Paradrop) are not wired.

The thirty-third step ports **the human Spy's technology list** `0x53b26b`
(`engine::steal::WorldState::steal_list`, `Answers::pick`, `Order::StealSpecific` /
`Command::StealSpecific`, `HumanSession::preview_steal_list`, `tools/steal_list_check.py`: the steal
probe with the list left running, 2,000 contexts, 554 opening the list, evidence §Spy's technology
list; 19/19 mutations killed). The list offers, in advance order, each row the victim knows and the
thief lacks that exists, is not one of 0x1f/0x36/0xf/0x47/0x15 under `0x607640 & 0x80` with
`0x5f5e50 & 0x10`, and has an allowed group (`0x4a2111`) for both civs; the pick is granted, then the
escape runs with mode 1 and the city is marked (no defender check); an empty list does the same
without a grant (`Detail::ListEmpty`). Both clients show the list (`Modal::StealList`) before the
mission, where the original shows it after the escape pre-check. **Not ported:** the computer's
best-value pick (`0x49c95d`; callers `0x44a6d7`/`0x53e702`), the list's help popups, a human whose turn
is not on the machine, the victim's notices.

The thirty-fourth step ports **the human Spy's improvement list** `0x4a69b4` of Industrial
Sabotage (`engine::sabotage::WorldState::{sabotage_list, sabotage_list_applies, sabotage_from_list}`,
`Order::SabotageSpecific` / `Command::SabotageSpecific`, `HumanSession::preview_sabotage_list`,
`tools/sabotage_list_check.py`, 2,000 contexts, 1,567 listing, evidence §Sabotage improvement
list; 17/17 mutations killed). The list offers the city's improvements among ids 2..35 ascending,
then the production (0). Pick 0x11 only shows a notice and ends the mission; improvement 1 or a
pick of 8 asks the box `0x5d6744` (`Answers::hard`); the escape pre-check runs once, again for
improvement 1 and again for a pick of 8 (a lost one is Caught); the pick becomes the target with no
production roll and the final escape uses mode 1 (`sabotage_effect`'s `mode`). Both clients show the
list (`Modal::SabotageList`) before the mission.

The thirty-fifth step ports **the first part of the capture dispatcher** `0x53c765`
(`engine::capital::WorldState::{capital_phase, capital_part}`, `tools/capital_check.py`: the
routine from its first instruction to `0x53d2ee`, 2,000 contexts, evidence §Capital relocation;
19/19 mutations killed). MAKEAGGRESSION for a mode below 2, the treaty bits (`0x10000`;
`0x400000` for a human captor under government 6 with rank 7 or an even number of recaptured
cities; `0x800` cleared; `0x10` for a size-15 city), the civil-war test (reported), and for a
Palace city the new-capital search and its 1000-gold purchase (`CaptureContext` carries the
answers the world lacks; the engine's defaults accept for a human victim and run no civil war).
`capture_city` and Incite a Revolt's transfer call it; the loot is worked out before the payment.
**Not ported:** the civil war `0x53b6ba`/`0x53b99f`, the notices and boxes, the computer's rebuild
`0x434d81`, and the dispatcher after `0x53d2ee` (technology plunder, civ elimination, the rest).

The thirty-sixth step ports **the pick of `0x53b26b` for every thief**
(`engine::steal::WorldState::steal_pick`, `PickContext`, `tools/steal_pick_check.py`: the routine
from its first instruction, 2,000 contexts, evidence §Technology pick; 12/13 mutations killed, the
survivor is the unreachable `thief == 0` guard). The rows are the Spy's list; a computer takes the
highest `0x49c95d` value (a later row wins a tie, values below -999 never count, none ends without a
grant), a human at the screen picks from the menu and one elsewhere grants "advance -1"; the
victim is told (`0x4a2510` at the screen, message `0x63` in a network game), `0x49dedf` grants and a
computer thief gets its own notice `0x4357ec`. `engine::conquest_tech::conquest_technology` uses it
for a captured city (`0x53e702`; capture and Incite a Revolt): the value comes from the verified
valuation through `ValueContext::from_world` (the composition is not probed as a whole) and a human
captor takes what a computer would. Skipped under `0x607640 & 0x80` with `0x5f5e50 & 0x20`.

The thirty-seventh step ports **the missile's nuclear path** of the move routine (`0x54e6e8`;
`engine::air::{non_capturing, occupy_refused, missile_strike_applies, missile_strike}`,
`MoveOutcome::strike`, `tools/missile_strike_check.py`: 600 contexts on the helicopter-capture
probe with three extra unit types, evidence §Missile strike; 12 deliberate breakages killed). A ship
or an air unit of range above 0 that steps into an undefended foreign city does not stop at `OCCUPY`
when its attack is 99 or more: with the move's execute bit (`flags & 2`) it calls
`0x540a13(civ, x, y, 1)` (`engine::nuclear::WorldState::detonate`), an SDI answer ends the missile
and a blast takes it with it (the target is next to it). Without the bit the routine answers 1 and
does nothing (the engine has no such question). The path skips the treaty incident of the capture
path. Not modelled: the byte `0x5f68f8[civ][victim]` (civ record +0x58) the original clears after a
detonation, the message `0x7c` after an interception, and no client offers the order yet beyond
the ordinary step (`OrderResult::Moved`).

The thirty-eighth step ports **the war cascade** `0x44ab7d(victim, aggressor)`
(`engine::cascade`, `tools/war_cascade_check.py`: the whole routine, 2,000 native contexts, evidence §War
cascade; 26/26 mutations killed): with contact between victim and aggressor, each ally of the victim
(word bit 8) that has met the aggressor (bit 1) and is neither at war with nor allied to it
(`0x2008`) joins the war (`0x4545d2(ally, aggressor, 0x2401)`, `0x80800`), only when the aggressor or
the victim is human; a human aggressor also lifts the ally's attitude by 100, marks the victim's word
and stamps the turn. `WorldState::treaty_break_with_cascade` is the callers' entry (MAKEAGGRESSION,
loss incident, Pillage); the engine passes no screen, so its boxes are not shown. Found on the way: the
handoff's "battle" and `0x5490e9` treaty-break calls were already wired (`0x5490e9` is Pillage's command,
the battle's is its MAKEAGGRESSION `0x5424cc`). Open then: the alliance cascade `0x454cc7` (ported in step 39), the civil war `0x53b6ba`, the
dispatcher after `0x53d2ee`.
The thirty-ninth step ports **the alliance cascade** `0x454cc7(who, whom)` with its unit expulsion
`0x454917` (`engine::cascade::{alliance_cascade, expel_units}`, `tools/alliance_cascade_check.py`: the
whole routine on 2,000 native contexts of synthetic maps, evidence §Alliance cascade; 24/24 mutations
killed, one equivalent survivor): the alliance bit leaves both words (`0x454500`), then for `who` and
for `whom` each live unit whose nearest city among the two civs' is the other's goes home: a land unit
(on a landmass where the other civ holds a city, type role not 7) to the nearest own city, a ship to the
nearest own city touching its water (`0x4358f8`), with orders cleared. Ties differ: `0x435dd0` takes
the higher slot, the port loop the lower. `WorldState::treaty_break_with_cascade` runs it for the
`454cc7` step. Not modelled: the box, the redraw and the selection cursor (words `0x5f46fc`/`0x5f46f8`).
(The step 38 lead had land and ocean swapped: it is ocean that needs the port search.) Open: the civil
war `0x53b6ba`, the dispatcher after `0x53d2ee`, the second AI pillage block `0x515cf5`, Go To's
fallback `0x48dd22`, AI ferrying (#114), Automate Settler.

The fortieth step ports **two helpers of the civil war**, `0x53b6ba(civ)` (the civ's most central city: the
smallest summed `0x566dad` distance to its own cities, `0x7fff` bound, the lower slot on a tie) and
`0x53b87a(city, from, to)` (city counts `0x5f6910`, population words `0x5f6914` by the signed size byte, the
owner byte and the tile claims `0x57145c`) (`engine::civil_war::{central_city, transfer_city_counts}`,
`tools/central_city_check.py`: both routines whole, 2,000 native contexts, evidence §Central city and city
transfer; 15/15 mutations killed, one unreachable survivor). **Not wired**: the war that uses them is not
ported. Decoded leads for **the civil war `0x53b99f(victim)`** (868 instructions, read, not run; the capture
dispatcher calls it at `0x53cc00` and a `0` answer means the war happened, then marks the captured city's
owner byte `0xff`, takes `0x53b6ba(victim)` and `0x4300af(city, 1, 1)` for the new Palace): the precondition
`0x4d38ef` (thiscall on `0x5f53b0`; the NOSCHISM gate, `engine::no_schism`); the free civ `i` in 1..=7 with the words `0x5f690e` and
`0x5f6910` both 0 (needs `i > 0`); a 256-entry landmass tally of the victim's cities (the new civ's
capital comes from the landmass whose total is largest relative to `0x5f68b4`, the victim's capital x);
`0x488499(new)` creates the civ (not decoded; returns 0 to abort); the new civ's alive bit in `0x60765a`;
messages `0x5dc9ec`/network `0x16`; the victim's gold halved to the new civ (`0x5f68aa`), its `0x5f6916`
word halved, government `0x5f68bd`, rates `0x5f68b0`/`0x5f68b8` and the 13 bytes `0x5f6900..0x5f690c`
copied; the turn stamp `0x5f7380[new][0..7] = turn`; the treaty words between victim and new civ set to
`0x2001` and `0x82801`; a sweep of every tile (`0x571972`, `0x5711c9`, `0x5719c8`) that re-claims owned
tiles; then the cities of the chosen landmasses go to the new civ by `0x53b87a` (the rest stay, with
`0x42fa90` marking what each side knows), a second branch picks by `rand` when the landmass test fails,
and the units follow their tiles. Open: that routine, the dispatcher after `0x53d2ee`, the second AI
pillage block `0x515cf5`, Go To's fallback `0x48dd22`, AI ferrying (#114), Automate Settler.

The forty-first step ports **the new-civ initializer, slice A** (`0x488499(civ)` from its first instruction
to `0x489235`; `engine::new_civ::{new_civ_setup, NewCivInit}`, `tools/new_civ_check.py`: 1,200 native contexts,
evidence §New civ initializer, slice A; 52/52 mutations killed, four equivalent survivors). The result is a
**memory-write list** (every byte the original writes, address and value), because the world lacks most of the
words (counter tables, leader table, stamps, per-type arrays); the replay compares it byte for byte with a
Unicorn write log, plus the `rand()` draws, the granted advances (`0x49dedf`) and the AI notes (`0x4796d0`, not
ported). `WorldState::apply_new_civ_writes` applies the modelled words. Quirks kept: no advance is granted at
difficulty 0 (the roll is `rand() % (difficulty + 1)` and a zero roll skips); the AI-slot helper `0x479d36`
turns each of 48 slot bytes into `-|v|`; the part ends **before** the alive test at `0x489235`, which starts
slice B. Not ported: the network branch (`[0x607652] >= 3`). Open: slices B (start-position search) and C (starting
units, refresh), then the civil war `0x53b99f`, the dispatcher after `0x53d2ee`, the second AI pillage block
`0x515cf5`, Go To's fallback `0x48dd22`, AI ferrying (#114), Automate Settler.

The forty-second step ports **the new-civ initializer, slice B, the start-position search**
(`0x489235`..`0x4896e6`; `engine::new_civ::{start_search, StartHelpers, StartInputs}`,
`tools/start_position_check.py`: slice A then B on the same 1,200 seeded cases, evidence §New civ initializer,
slice B; 31/31 mutations killed plus a boundary test, two equivalent survivors). Each attempt draws x then y
(a margin form on flat maps wider than 80 or 40 high, for the first 1,500 attempts), gives both coordinates
the same parity, takes the nearest city's (and at turn 0 the nearest unit's) distance, and accepts after 2,000
attempts or when a ladder of tests relaxing with the attempt number passes (ocean, tile quality, distance, the
landmass word table, other civs' cities after turn 200, three site tests). The seven map helpers
(`0x5703be`, `0x5701d1`, `0x57012c`, `0x57093f`, `0x570599`, `0x5706e4`, the nearest-city search `0x42fffc`)
and the map selector `0x56e2c3` are **answered by a hash of the position** in the probe and the replay, so the
control logic is verified separately; porting the helpers (each small, listed in the handoff) is the next
slice, then C (starting units and the refresh). Open: C, the helpers, the civil war `0x53b99f`, the
dispatcher after `0x53d2ee`, the second AI pillage block, Go To's fallback, AI ferrying (#114), Automate Settler.

The forty-third step ports **the map helpers of the start-position search** whole
(`engine::site::{SiteMap, SiteCity}`, `tools/site_helpers_check.py`: the accessor `0x56fff0` with `0x4030f0`
and `0x5703be`, `0x57024c`, `0x570390`, `0x5701d1`, `0x57012c`, `0x5700ff`, `0x570169`, `0x57042e`, `0x57054f`,
`0x570599`, `0x5706e4`, `0x57093f` and the nearest-city search `0x42fffc` = `0x435dd0` with every filter off,
2,000 native contexts that nothing replaces, evidence §Map helpers of the start-position search; 54 breakages
killed, four documented survivors). `SiteMap` implements `new_civ::StartHelpers` and `SiteMap::from_world`
builds it from a `WorldState`, so the search can run on real tiles; `0x57093f` is `MapState::hut_at` plus the
landing-table condition (`0x5706e4`) it lacked, and the hut byte `0x5f5ed6` is read as a per-map bit. Engine
policy: the landing table is "ocean only" and the hut bit is `huts_enabled`. The map selector `0x56e2c3` is not
ported. Nothing calls the search yet. Open: slice C of `0x488499` (starting units, refresh sweeps), the civil war
`0x53b99f`, the dispatcher after `0x53d2ee`, the second AI pillage block `0x515cf5`, Go To's fallback `0x48dd22`,
AI ferrying (#114), Automate Settler.

The forty-fourth step ports **the new-civ initializer, slice C** (`0x4896e6` to the return;
`engine::new_civ::{finish_civ, FinishInputs, FinishEnv, EndUnit, EndLeader}`, `tools/new_civ_end_check.py`: the
whole `0x488499` on 2,400 native contexts of slices A, B and C with every byte C writes and the callees it does
not run, evidence §New civ initializer, slice C; 57 breakages killed, one equivalent survivor). The turn-0 preset
replaces the searched position; a failed computer civ is removed (alive bit, leader word restored, game over under
two civs: `0x5f46f4 = 3`, `0x607640 |= 2`, answer -1); a placed civ clears civ-0 units within 8 tiles, creates its
first unit (a second after turn 20, a third after turn 40 when `0x49ed55` allows), sets its palette colour and
reveals 21 tiles. Found: slice A's leader roll `rand() % (used + 1)` stays in the stack slot slice C tests as its
failure flag (`NewCivInit::roll`). Unit creation `0x56a1c0`/deletion `0x56a8c2`, `0x49ed55`, the palette routines
and the tile sweep `0x571972`/`0x5711c9`/`0x5719c8` are recorded, not ported; the preset and offset tables
`0x5d1508`/`0x5d1538`/`0x5d1620`/`0x5d1650` are inputs. Open: those callees (`0x56a1c0` first), the civil war
`0x53b99f` that calls the routine, the dispatcher after `0x53d2ee`, the second AI pillage block `0x515cf5`, Go To's
fallback `0x48dd22`, AI ferrying (#114), Automate Settler.

The forty-fifth step ports **unit creation** `0x56a1c0(type, civ, x, y, map)` whole
(`engine::unit_create::{create_unit, CreateInputs, CreateEnv, Create}`, `tools/unit_create_check.py`: 2,000
native contexts with every byte written and the callees not run, evidence §Unit creation; 50 breakages killed,
three documented survivors). The first free slot or an appended one (limits as in `engine::allocation`), the civ's
word `0x5f690e`, per-type byte `0x5f6980` and dword `0x5f5a98`, the id counter `0x5d1500`, the 40-byte record, the
home city (the nearest city of any owner when it is the civ's own; `original_home`) and the human's first-unit
notices (word `0x607644`). The placement `0x569856` and refresh `0x41f704` are recorded, not ported. **Trap:** the
constructor's home rule is not the hut's: the hut's AI path clears the home at `54bd93` and nomads do too, so
`spawn_unit` keeps `0xff` and only a human's hut mercenary uses `hut_mercenary_home`; applying the rule in
`spawn_unit` moved the AI campaign goldens (and the Original-Rules run from 16 cities to 11). Open: `0x569856`
(placement, stack links) and `0x41f704` (refresh), the other recorded callees of the new-civ initializer, the civil
war `0x53b99f`, the dispatcher after `0x53d2ee`, the second AI pillage block `0x515cf5`, Go To's fallback `0x48dd22`,
AI ferrying (#114), Automate Settler.

The forty-sixth step ports **unit placement** `0x569856(slot, x, y, map, notify)` with its stack search `0x569113`
and head walk `0x56909a` (`engine::unit_place::{place_unit, PlaceInputs, PlaceEnv, Place}`,
`tools/unit_place_check.py`: 2,000 native contexts with every byte written, evidence §Unit placement; 33 breakages
killed, three documented survivors). A new unit joins the stack of a live unit of **its own owner** on the tile (the
lowest slot), the walk follows the previous links to the head, the unit is linked in front (`+0x1c` the head, the
head's `+0x1a` the unit) and an empty tile in the map gets the unit flag and the owner nibble (0xf outside 0..8).
**Wired:** `allocate_unit` gives the tile's owner nibble to a created unit when no unit of its owner stands there;
the Turn-48 barbarian landing recording (`stage_naval_arrival`) shows the same bytes natively. **Trap:** the first
try passed the lib tests and the campaign goldens but changed 23 **install-backed** `human::staged_round` tests,
because `close_staged_turn` keeps the saved human view only while `world.map == before.map` and the claim had
changed the map first (the quiet-round check now sets the arrival tiles' owner nibbles back for the comparison);
plain `cargo test -p engine --lib` without `CIVTOT_HOME` skips those tests, so run `make test` with the install
before trusting a wiring. The tile's unit flag (byte `+1`) is not maintained by the engine. The integrity check
`0x568860` is recorded, not ported. Open: the refresh `0x41f704`, `0x568860`, the other recorded callees of the
new-civ initializer (`0x49ed55`, the palette routines, the tile sweep), the civil war `0x53b99f`, the dispatcher
after `0x53d2ee`, the second AI pillage block `0x515cf5`, Go To's fallback `0x48dd22`, AI ferrying (#114),
Automate Settler.

The forty-seventh step ports **the civil war** `0x53b99f(victim)` whole
(`engine::civil_war::{civil_war, WarInputs, WarCity, WarUnit, War}`, `tools/civil_war_check.py`: 2,000 native
contexts with every byte written, evidence §Civil war; 42 breakages killed). The new civ is the **highest** free
slot (unit word `0x5f690e` and city word `0x5f6910` both 0); the victim needs a live Palace city on the active
map; the new civ's alive bit is cleared around `0x488499` (answer 0 leaves it clear); treasury and word `0x5f6916`
are halved to the new civ, the government, rates and 13 bytes copied, stamps and the treaty words `0x2001`/`0x82801`
set; every tile the victim sees is revealed to the new civ; cities go by landmass (when `2 * other > best` and
`other <= best`) or, otherwise, farthest-first from the capital until three times the size handed over reaches the
victim's population word, **read once** (the step-40 lead said it was re-read: wrong); the victim's units on or
homed to a city of the war follow it, a whole stack at a time; each civ's most central city gets a Palace. The
gate `0x4d38ef`, the creation `0x488499`, names/box/redraw, the knowledge mark `0x42fa90`, the tile claims and the
Palace placement `0x4300af` are **recorded, not ported**; the tile map is `engine::site::SiteMap`. **Not wired:**
nothing calls the war (the capture dispatcher after `0x53d2ee` is unported and `capital_phase` only reports the
civil-war test), and the engine's world cannot yet host a new civ. Open: the dispatcher after `0x53d2ee`, the
refresh `0x41f704`, `0x568860`, the other recorded callees of the new-civ initializer, the second AI pillage block
`0x515cf5`, Go To's fallback `0x48dd22`, AI ferrying (#114), Automate Settler.

The forty-eighth step ports **the second part of the capture dispatcher**, `0x53c765` from `0x53d2ee` to `0x53dee9`
(`engine::capture_effects::{capture_effects, EffInputs, EffCity, Effects}`, `tools/capture_effects_check.py`: 2,000 native
contexts, evidence §Capture effects; 50 breakages killed). **The probe enters the routine mid-way with a fabricated frame**:
everything the part reads from the first part is the three arguments and five locals (victim `[ebp-0x80]`, recapture flag
`[ebp-0x78]` (not a civil-war answer), loot `[ebp-0x70]`, column `[ebp-0x720]`, row `[ebp-0x72c]`), so no run from the first instruction is needed; use
this for the rest of the dispatcher (about 2,000 instructions remain: the notices `0x53dee9`..`0x53e267`, the allies' reactions
`0x53e267`..`0x53e6db`, the technology `0x53b26b` and the units `0x53e6db`..`0x53e8b5`, the production and rebuild
`0x53e8b5`..`0x53f522` with `0x56a1c0`, `0x434d81`, `0x49ed55`, and the ownership marks `0x53f522`..`0x53f5eb`). Ported: the
wonder notices, the loot (`0x566a30` clamp), the city's reset, improvements 1/4/11/7 lost without a recapture and the half-mask at
mode 0, the size point (chain of human/rank/landmass tests and `rand()`), size-0 destruction (`0x43456d` recorded), the captor's
word `0x5f68b6`, the 21-tile sweep, the new owner and the claims. `tools/capture_check.py` (earlier, kernels) is unrelated and
unchanged. **Not wired.** Open: the rest of the dispatcher, the refresh `0x41f704`, `0x568860`, the recorded callees of the
new-civ initializer, the second AI pillage block `0x515cf5`, Go To's fallback `0x48dd22`, AI ferrying (#114), Automate Settler.

The forty-ninth step ports **the notices and the allies' reactions of the capture dispatcher**, `0x53c765` from `0x53dee9` to
`0x53e6db` (`engine::capture_notices::{capture_notices, NoticeInputs}`, `tools/capture_notices_check.py`: 2,000 native
contexts, evidence §Capture notices; 30 breakages killed). The probe reuses `capture_effects_check.Original` (class
attributes `ENTRY`/`STOP`, the frame trick). The part **writes nothing**: for a human captor or victim without a battle it
announces the capture (and sends five network messages to a human not on the screen); otherwise each living human civ gets one of
three notices by the treaty words (`0x8` alliance, `0x100000`/`0x800`, `0x80` embassy) and the wonder tests `0x444a61(civ, 0x18)`
and `(civ, 9)`. The kernel returns the callees reached, in order. **Not wired.** Remaining in the dispatcher: the technology
`0x53b26b` and the units `0x53e6db`..`0x53e8b5`, the production and rebuild `0x53e8b5`..`0x53f522` (`0x56a1c0`, `0x434d81`,
`0x49ed55`), the ownership marks `0x53f522`..`0x53f5eb`.

The fiftieth step ports **the technology plunder and the unit pass of the capture dispatcher**, `0x53c765` from `0x53e6db` to
`0x53e8b5` (`engine::capture_units::{capture_units, UnitInputs, CapUnit, CapCity}`, `tools/capture_units_check.py`: 2,000 native
contexts, evidence §Capture units; 22 breakages killed, three equivalent survivors). A destroyed city (-1) jumps to `0x53ed5f`
(the probe stops there too: `ALT_STOPS`). The base harness stops at `0x53b26b`; this probe disables that stop (`_stop`) and records
the call. **Trap:** the probe's unit deletion `0x56c652` only marks the slot dead (the original also unlinks the unit and may shift the
table), so the stack counts after a deletion are the model's. **Not wired.** Remaining in the dispatcher: the production and rebuild
`0x53e8b5`..`0x53f522` (`0x56a1c0`, `0x434d81`, `0x49ed55`) and the ownership marks `0x53f522`..`0x53f5eb`.

The fifty-first step ports **the production part of the capture dispatcher**, `0x53c765` from `0x53e8b5` to `0x53ed5f`
(`engine::capture_production::{capture_production, ProductionInputs, TypeRow}`, `tools/capture_production_check.py`: 2,000 native
contexts, evidence §Capture production; 29 breakages killed). Both the units part and this one stop at `0x53ed5f`, where the computer
captor's part begins (`0x53ed5f`..`0x53f522`, 543 instructions: the ownership marks follow at `0x53f522`..`0x53f5eb`). **Trap:** my
filtered disassembly view dropped a `shl eax,3`; the first Rust port compared `a / b` instead of `(a << 3) / b` and the vectors caught
it, as they did the loop's exit after the first buildable type. Filter only lines you have proven irrelevant, and keep `shl`. **Not
wired.** Remaining in the dispatcher: `0x53ed5f`..`0x53f5eb`.

The fifty-second step ports **the last part of the capture dispatcher**, `0x53c765` from `0x53ed5f` to `0x53f5db`
(`engine::capture_partisans::{capture_partisans, FinalInputs}`, `tools/capture_partisans_check.py`: 2,000 native contexts, evidence
§Capture partisans; 51 breakages killed). The victim's **partisans** (unit type 9 by `0x56a1c0`, recorded) by the governments', ranks',
size and advance rules, placed on the best free tile of the 20 around; byte `+0x11` = 2 and a `rand()` flag `0x2000` in word `+6`;
then the city's original owner `+0x0c` and turn `+0x0d` bytes and wonder 14's hook. Unit records in the unit table use offsets from
`0x607c58`: **`0x607c5e` is word `+6`, not `+0x16`** (my first probe wrote the wrong offset and the metric showed 0 flags). **The whole
dispatcher is now ported and checked**: `capital_phase` (first part, to `0x53d2ee`), then `capture_effects`, `capture_notices`,
`capture_units`, `capture_production` and `capture_partisans`, each by a mid-routine probe. **Nothing calls them**: the next
step is the wiring (`capture_city` and Incite a Revolt's transfer, with the engine's world hosting what the recorded callees need), which
changes behaviour and needs its own care (campaign goldens, install-backed staged rounds: run `make test` with the install). Open:
that wiring, the civil war's caller, the refresh `0x41f704`, `0x568860`, the recorded callees of the new-civ initializer, the second AI
pillage block `0x515cf5`, Go To's fallback `0x48dd22`, AI ferrying (#114), Automate Settler.

The fifty-third step **wires the partisans** of the capture dispatcher into `capture_city`
(`WorldState::raise_partisans`, `engine::capture_partisans::{partisan_count, partisan_tile}` split out of the checked kernel;
a behaviour change, in CHANGELOG): a victim under government 3/6 or with advance `0xf` raises type-9 units on the best free
tiles of the 20 around the city, one to a tile. Engine policy: `0x48bb52` = "no other city", reputation and option bytes 0
(no roll), no screen civ; unit byte `+0x11`, notices and the wonder-14 hook not modelled; Incite a Revolt's transfer does not run
it. Not wired from the dispatcher yet: the human captor's production keep/replace and flag `0x1`, the captor's per-type unit count
and the captor word `0x5f68b6` (the engine has no such words). Parallel sessions were started for the new-civ helpers
(`0x41f704`, `0x568860`, palette) and the AI-side ports (Go To fallback, second pillage block, ferrying, Automate Settler).

The fifty-fourth step **wires the production part** for a human captor (`WorldState::captured_production`, a behaviour
change, in CHANGELOG): flag `0x1` under governments >= 5 at difficulty > 0, the production kept when buildable, else the first
buildable defender from type 0x50 down. Computer captors keep production 0; the barbarian branch is unreachable (the engine's
occupation takes civs 1..7); the per-type count `0x5f6a20`, the eight revealed tiles and the window are not modelled. Still
unwired from the dispatcher: the captor word `0x5f68b6`, the notices, the tile sweep's claims and Incite a Revolt's transfer.

The fifty-fifth step **wires Incite a Revolt's transfer into the dispatcher** (`WorldState::capture_for_incite`,
`capture_city` now takes the mode; a behaviour change, in CHANGELOG): the verified mode rules (a size point only above size 1,
no half-mask, the four improvements lost unless "recaptured", loot, flags and shield box reset, production, half-number partisans)
apply to an incited city, and its original owner reads the victim afterwards. Still unwired from the dispatcher: the captor word
`0x5f68b6`, the notices, the per-type unit counts, the civil war's caller (`capital_phase` only reports the test) and the
engine's hosting of a new civ.

The fifty-sixth step ports **the unit refresh** `0x41f704(slot, notify)` whole (`engine::refresh::{refresh_unit, RefreshInputs,
Refresh}`, `tools/refresh_check.py`: 4,000 native contexts from the first instruction, every byte written and the callees not run
in order, evidence §Unit refresh; 46 breakages killed, two documented survivors). The sight sweep (explored bits, remembered
improvements), the neighbours' city knowledge and stack visibility, sentry/goto wakes, contacts, AI sighting notes, the outer ring
and the "newly seen" message value. Recorded, not run: `0x526aca`, `0x4796d0`, the messages `0x467c89`/`0x467d19`/`0x467d9d`/
`0x490851`/`0x45711a`, the redraw bracket and the integrity check `0x568860` (answered 1, **not logged**, since both stack walkers
call it at every step). **Traps:** two treaty tests use the city owner (or the other civ) as the *row* (`0x41fb76`, `0x4204fc`);
the "newly seen" flag of a neighbouring stack reads the *other* unit's visibility byte and the outer ring's the scout's; a tile
owner nibble of 8 shifts out of a byte and reads past the treaty row. **Not wired.** Open: the integrity check `0x568860` (next
slice), `0x49ed55`, the palette routines and the map selector, hosting a new civ in the engine's world.

The fifty-seventh step **starts the civil war's caller** (`WorldState::run_civil_war` in `engine::civil_war`, called by
`capital_part` through `CaptureContext::run_civil_war`; `Campaign::adopt_new_civs`; a behaviour change, in CHANGELOG): a computer
civ with more than four cities that loses its Palace city to a captor it outranks splits by the verified `0x53b99f`; its writes
are applied to cities, units, civ tables, treaty words, tile views and claims, and Palaces. Engine policy: the gate always passes,
the civ creation `0x488499` is not run (the new civ copies the victim's technologies, research and rates and takes the first free
leader), names/box/redraw/stamps are not modelled; a Campaign and a HumanSession give the new civ the policy player (`adopt_new_civs`/`adopt_new_civ`). Still open: the
captor word `0x5f68b6`, the notices, per-type unit counts, `0x568860` (session B), the palette routines and map selector.

The sixty-first step ports **the stack integrity check** `0x568860(slot)` with the unlink `0x569547` (`engine::stack_integrity::
check_stack`, `tools/stack_check_check.py`: 2,000 native contexts, evidence §Stack integrity check; 17 breakages killed, seven
documented in `mutations/stack-integrity-survivors.json`). The cycle repair runs the unlink and the placement (which runs the check
again); four walks cut links to dead units and units on another tile. **Trap:** the next-link dead walk tests the unit it stands
on, not the far end (`0x568a77`). Mutations that only loop forever must be run with a timeout (`tools/mutation_check.py` has none).
**Not wired:** the refresh and the placement still record the check. Open: `0x49ed55`, the palette routines and the map selector,
hosting a new civ in the engine's world.

The fifty-eighth step ports **Go To's coarse-region fallback** `0x48dd22` with the region builder `0x523e40`
(`engine::region`, `tools/region_check.py`: 300 native contexts on 50 x 34 worlds, both region maps byte for byte, 1,670 fallback
queries and 894 whole-finder queries, evidence §Coarse regions and the Go To fallback; 36 breakages killed, seven unreachable
ones kept apart) and **wires it into the human's Go To** (`RegionCache::lazy`, built on a walk's first need; a behaviour change,
in CHANGELOG): destinations 23 or more steps away, or unreachable by the search, go through a waypoint in the next 4 x 4 block.
The two region maps (`0x5deaf0` land, `0x5deaf4` sea; the saved `2 * ceil(w/4) * ceil(h/4)` block before the landmass table)
are filled by the builder, called at two places at the start of the executable (`0x404c15`, `0x405e60`: not identified as new
game or load). **Traps:** `0x48dbe4` answers the search's budget word `0x628be0` (the start's cost, **0 when the cache
answered**) and leaves its stand-in type (2 land, `0x21` sea) in `0x5d5848` for the finder's next search; `0x48e33b`'s neighbour
scan uses the *tile* step offsets as block offsets; the probe's first world (48 x 36, multiples of 4) hid the size rounding, and
no air mover hid the air skip (`0x48e7ec`). Not ported: reading the saved block, more than one map. Open: the capture
dispatcher's wiring, the new-civ initializer's callees, AI ferrying (#114) and Automate Settler (assessed, not one slice each).

The fifty-ninth step ports **the original AI's second pillage block**, `0x50ee31` from `0x515af3` to `0x515cfa`
(`engine::pillage::WorldState::ai_pillage_block_2`, `AiPillageFrame`, `tools/ai_pillage2_check.py`: 3,000 native contexts, 261
reaching the worker, evidence §AI pillage block, the second; 25 breakages killed): entered at its first instruction with the
nine unit-AI locals it reads (unit, civ, nearest-city slot, tile, landmass, role, busy flag, distance); a one-move land
unit with an attack, a human civ's city nearest and war with it pillages on foreign-owned ground (`0x5704fa`, which answers
-1 for the nibble 15), on `& 0x4c` improvements with the distance under 4, or on `& 0x5c` ones far from the civ's own cities,
or at role 9, unless busy; then the worker `0x4a35da(unit, 0)`. **Traps found:** a civ number of 8 or more is never a human's
(the original shifts by the whole byte), and the first port wrongly counted an unowned tile as another's. **Not wired** (the
built-in AI has no such locals). The assessment of AI ferrying (#114) and Automate Settler is in `docs/remote-handoff.md` §3
item 5: both live in the 12,646-instruction unit AI, not one slice each. Open: the AI's other blocks (ferrying in
`0x512a00`..`0x515af3`), Automate Settler, the capture dispatcher's wiring, the new-civ initializer's callees.

The sixtieth step ports **the palette routines and the map selector**: the civ colour `0x48c820`, the sprite recolour `0x58bc6d` and the
selector `0x56e2c3` (`engine::palette`, `engine::map_select`, `tools/palette_selector_check.py`: 2,500 native contexts, evidence §Palette
routines and map selector; 28 breakages killed). **Found:** civ 0 takes palette entry 0 directly, not its leader's colour index; the
selector saves the working globals into the per-map arrays *before* it loads the new map's (so `force` on the same map reloads what it
just saved), draws a window with `0x58af9c` only when the side flag is set and bit 24 of the answer is clear, and only reads from the
new map's record (it never writes the working areas back). The wrapper `0x48c7e0` is a plain forward to `0x59bccb` (a drawing call).
**Not wired.** With `0x41f704` and `0x568860` done, what is left of the new-civ initializer's callees is `0x49ed55` and hosting a new
civ in the engine's world.

The sixty-second step **hosts the civil war's new civ** (`WorldState::host_new_civ` in `engine::civil_war`, a behaviour change, in
CHANGELOG): the war calls `0x488499` with the new civ's **alive bit clear**, so the routine returns at `0x489235` right after slice A
and **slices B and C (start search, first units, refresh, palette) never run in a civil war**; only slice A is applied, with the CRT
`rand()` (`combat_rng`): mirrored attitudes, cleared treaty row and column, a leader of the civ's own slot (leaders' slots `index % 7 + 1`,
checked on the install; "used" = held by a civ now; discoverers civ 0, knowers from the technology blocks). The war's block copies follow
as before; the old "first free leader" policy is the fallback. Evidence §Hosting the civil war's new civ; 10 breakages killed, one
equivalent. Not done: `0x49ed55` (unreachable from a civil war), names/box/redraw/stamps. (The human session adopts the new civ since #698: `HumanSession::adopt_new_civ`.)

The sixty-third step closes **the capture dispatcher's unmodelled words** (docs plus one fix, evidence §Capture dispatcher follow-ups):
the captor word `0x5f68b6` is only the advice timer (two hint routines read it) and the per-type counts `0x5f6980`/`0x5f6a20` are read by
UI lists and the original AI only, so none enters `WorldState`; **`displace_city_units` is checked against the native `capture_units`
kernel** by a 600-world differential test, which found that the lone-defender rehoming counted every owner's role-1 units on the
tile instead of the unit's own stack (fixed, a behaviour change in CHANGELOG). The kernel's `+0x12` "domain" is the type's **role**
byte. `0x49ed55` stays unported: slice C runs only for a living civ at `0x488499`, and no engine path starts a game through it.

The sixty-third step starts **Automate Settler** (#560): the command `0x549c81` and the helper `0x56d0eb` are ported
(`engine::automate`, `tools/automate_check.py`, 1,500 native contexts, evidence §Automate Settler; 11 breakages killed). **Found:**
automation is bit `0x8000` of the unit record's word `+6` (`Unit::automated`); the human's unit loop `0x473127` tests it and runs
the unit AI dispatcher `0x51b2bf` for the unit (21 runs, then the movement is spent); the "flag `0x8000`" of the Go To step finder
is this mark. The unit AI's settler section (`0x516a4b`..`0x518337`, unread) is what automation really is: not ported, so an
automated unit does nothing and no client offers the command. Open: that section (decode the unit AI's prologue locals first), the
loop `0x473127`, AI ferrying (#114).

The sixty-fourth step ports **the unit AI's prologue, part A**, `0x50ee31` from its first instruction to `0x50f377`
(`engine::unit_ai::WorldState::unit_ai_prologue`, `tools/unit_ai_prologue_check.py`: 3,000 native contexts, **every frame local the
prefix writes** compared, with the stop, the unit's flag word, the treaty words, the attitudes, the replaced calls and the globals
`0x6673f4`/`0x5e6f70`, evidence §Unit AI prologue, part A; 28 breakages killed). It builds the frame the later blocks read: owner 0
goes to `0x509a51`, orders 4..=9 or `0xb` end it, the zone-of-control enemy (`0x56b307` leaves it in `0x6673f4`), the nearest city of
any civ and of the unit's own (`0x42fffc`: the later slot wins a tie, 9999 for none) with their `0x5701fc` landmasses, the tile's
terrain, landmass and fortress mark, the far-city clearing of word bit `0x200` for computer civs, the effective role `0x505756`
(Settlers-role plus `0x200` is `0x15`), and the peace-time attitude raise with treaty bit `0x20`. **Technique:** a sentinel-filled frame
plus "every dword that changed" is a complete oracle for a routine whose locals are its output. **Not wired.** Open: part B
(`0x50f377`..`0x50f716`: busy, health class, healing exit), then the type-specific blocks (ferrying `0x512a00`.., the settler section
`0x516a4b`..).

The sixty-fifth step ports **the unit AI's prologue, part B**, `0x50ee31` from `0x50f377` to `0x50f716`
(`engine::unit_ai::WorldState::unit_ai_part_b`, `PartBInputs`, `tools/unit_ai_prologue_b_check.py`: 3,000 native contexts entered at
`0x50f377` with a sentinel-filled frame and a **write hook on the frame**, so every local written is compared with its value; 20
breakages killed, evidence §Unit AI prologue, part B). It sets the busy block next to a foreign city (orders `0xff`, `-0x158`,
`-0x128`, the global `0x6673f4`), the health class `-0xd4`, the hold exit `0x51b2ab`, the claim/reputation test `-0xec`, the damaged
unit's exit `0x51b2a6` and the call `0x505b1f(unit, 100, x, y)`. **Found:** `0x57024c` is the tile *claim* (byte `+2 >> 5`), and a
generator that reached the gate in 3% of contexts left five breakages alive: aim the generator at the gates and at class boundaries.
**Not wired.** Open: the type-specific blocks from `0x50f716` (settler section `0x516a4b`.., ferrying `0x512a00`..), the healing exit
`0x512067`.

The sixty-sixth step ports **the stack walkers and sums** `0x56909a`, `0x568fdf`, `0x56b64b`, `0x56b92f` and `0x56b0d3`
(`engine::stack_walk`, `tools/stack_walk_check.py`: 1,500 native contexts, 8,508 unit queries, units stacked by the original's own
placement; 19 of 19 reachable breakages killed, evidence §Stack walkers and sums). The unit AI's blocks all count their stack with
these (`0x56b64b` has twelve modes; Pillage's `tile_stack().len()` approximates mode 2 across owners). **Found:** the "multi-map"
helpers `0x57393c`/`0x573c1f`/`0x573e89`/`0x574505` are unreachable in the single-map engine (handoff). **Not wired.** Open: prologue part C
(`0x50f716`..), `0x5057b1`, `0x505b6f`, then a ferrying sub-block.

The sixty-seventh step ports **the unit AI's prologue, part C**, `0x50ee31` from `0x50f716` to `0x50f88e`
(`engine::unit_ai::WorldState::unit_ai_part_c`, `PartCInputs`, `tools/unit_ai_prologue_c_check.py`: 3,000 native contexts entered at
`0x50f716`, every local written compared; 15 breakages killed, one equivalent survivor, evidence §Unit AI prologue, part C): a damaged
air unit far from its cities with nothing beside it rests (word `+6` bit `0x8`, byte `+0xe` = 100, `-0xc4 = 8`, exit `0x51b29c`),
else the bit is cleared. Uses `engine::stack_walk::neighbour_foreign` (`0x56b0d3`). The probe class of part B takes `ENTRY`/`STOPS`
as class attributes, so a later block needs a 30-line probe. **Not wired.** Open: the blocks from `0x50f88e` (the next is another
health-class block `-0xd4` at `0x50f88e`..`0x50fa48`), `0x5057b1`, `0x505b6f`, a ferrying sub-block.

The sixty-eighth step ports **the unit AI's prologue, part D**, `0x50ee31` from `0x50f88e` to `0x50fa48`
(`engine::unit_ai::WorldState::unit_ai_part_d`, `PartDInputs`, `tools/unit_ai_prologue_d_check.py`: 3,000 native contexts, every local
written compared; 19 breakages killed, one equivalent survivor, evidence §Unit AI prologue, part D): a damaged unit that has not moved goes
to heal by its domain's tests (stack count `0x56b64b` mode 2, half the own-city distance, the human mask, the landmass counter, the
zone-of-control mark or `0x56b0d3`). **Not wired.** Open: the blocks from `0x50fa48`, `0x5057b1`, `0x505b6f`, a ferrying sub-block.

The sixty-ninth step ports **the AI's ship coast direction** `0x5057b1` and its hostility test `0x45485b`
(`engine::explore::{coast_direction, ai_hostile}`, `tools/explore_dir_check.py`: 3,000 native contexts, 17 observable breakages killed,
four documented survivors, evidence §Coast direction). It is a ship's choice among nine tiles by the unclaimed, unoccupied land beside them
(a hostile city beside the own tile adds 12) and so belongs to the ferrying/exploration blocks (#114). **Found:** a first port had the
attitude test the wrong way (`>= 50` is hostile), and the harness's unit placement crashes in the map's outermost rows and columns (survivors).
**Not wired.** Open: `0x505b6f`, the blocks from `0x50fa48`, a ferrying sub-block.

The seventieth step ports **the AI ship's go-to-the-coast routine** `0x505b6f` with the go-to orders `0x505b1f`
(`engine::coast_goto::WorldState::coast_goto`, `tools/coast_goto_check.py`: 4,000 native contexts, half replacing the target; 16
breakages killed, one equivalent survivor, evidence §Coast go-to). The first of twenty tiles around a land target that is ocean, landable for
the type (`0x57073a`: advanced bit `0x10` under the ocean-only policy), on the unit's landmass and beside land of the target's landmass
that is no city becomes the destination; the unit gets orders `0xc`. **Not wired.** Open: the blocks from `0x50fa48`, a ferrying sub-block
(`0x512a00`..), the settler blocks that do not use the multi-map helpers.

The seventy-first step ports **three helpers of the ferrying blocks**, `0x435ca5` (two cities share a body of water), `0x50cd73` (a
weight of the civ's city count on a landmass) and `0x5691ed` (the head of the stack on a tile) (`engine::ferry_helpers`,
`tools/ferry_helpers_check.py`: 1,500 native contexts, 10 observable breakages killed, three equivalent survivors, evidence §Ferrying
helpers). **Not wired.** Open: the ferrying block `0x512a00`..`0x512dba` (these helpers are its last unported callees), the blocks from
`0x50fa48`, the settler blocks that avoid the multi-map helpers.

The seventy-second step ports **the AI ship's port search** of the unit AI, `0x50ee31` from `0x512950` to `0x512dba`
(`engine::ferry_search::WorldState::ferry_port_search`, `FerryTables`, `FerryInputs`, `tools/ferry_search_check.py`: 3,000 native contexts, every local
written compared, 22 breakages killed, four unreachable or equivalent survivors, evidence §Ferrying port search): over the own ports (city flag
`0x80`) of the active map that share water with the unit, the lowest score (distance, +16 for a stacked role-4 tile, +16 or minus a quarter of
the landmass word) gets the go-to orders `0x505b1f(unit, 0x33, x, y)`. The block starts at `0x512950`, not at `0x512a00` (the first filter is the
loop head). Tables per civ and landmass are inputs. **Not wired.** Open: the other ferrying blocks (entries `0x513464`, `0x514344`), the blocks from
`0x50fa48`, the settler blocks that avoid the multi-map helpers.

The seventy-third step ports **the unit AI's prologue, part E**, `0x50ee31` from `0x50fa48` to `0x50fc6d`
(`engine::unit_ai::WorldState::unit_ai_part_e`, `PartEInputs`, `tools/unit_ai_prologue_e_check.py`: 3,000 native contexts, every local written compared;
21 breakages killed): a damaged sea unit goes home, a land unit rests or fortifies, a class 3 unit goes home and leaves by `0x51b27e`.
**Correction:** the callee `0x4a3a6f` this block calls is **already ported** (`engine::go_home`, v0.25); my census mistook it for unported
(grep the engine for a routine's address before sizing it). The vectors double as a check of `go_home` on land and sea units. **Not wired.** Open:
the blocks from `0x50fc6d`, the other ferrying entries `0x513464`, `0x514344`.

The seventy-fourth step ports **the unit AI's prologue, part F**, `0x50ee31` from `0x50fc6d` to `0x50fd77`
(`engine::unit_ai::unit_ai_part_f`, `tools/unit_ai_prologue_f_check.py`: 3,000 native contexts, 15 breakages killed, `x < 0x50` unreachable on the harness):
the early-game rest of civ 1 in an option game and the land unit in its own city mark. After it the unit AI branches by domain and role: air units go
to **`0x50d562`** (large, unported), a missile to `0x50cdf5`, role 6 to a section at `0x50fe86`, the rest to `0x51073e`...  **Not wired.**

The seventy-fifth step ports **the AI's missile launch**, the dispatch's branch target `0x50cdf5(unit)` for a type
whose attack byte is 0x63 or more (`engine::ai_missile::missile_launch`, `tools/ai_missile_check.py`: the whole
routine to its `ret` at `0x50d561`, 2,000 native contexts with everything it calls native except the stubbed
allowance `0x568da2`, evidence §The AI's missile launch; 22 breakages killed, 2 documented equivalents). The block
scans the **city table** (stride 92 at `0x5fd150` — live dword `+0x56`, map word `+4`, owner `+0xa`, signed size
`+0xb`) for a target: another civ's city, no SDI (`0x43002e(slot, 0x11)`), size above 4, the gate `2 *
word[0x5f6916+3348*c] > 3 * word[..me]` or peace `0x10`, else — byte `0x5f69ad+3348*c` clear — the re-test
`2 * word[c] > word[me]` (its `xor edx, edx` drops the factor 3: the first port read the branch as dead and the
vectors caught it), and embassy `& 0x104 == 0x100`. The score runs the offset tables **with the ninth, centre
entry** (a garrison inside the city counts: mine −2, embassy stack +size, else −99) plus the signed size `>> 1`; a
candidate above the best needs my first live city within `allowance / byte[0x5f5eb8]` (`0x566c40`). The launch needs
the best to reach `10 - max(0, 5 - word[0x5f6910+3348*me])` and a second unit of the type (`0x5f6980`), then the
first of **eight** offsets that is no city tile (`0x57042e`) and holds no units (`0x57054f`: unit flag with an owner
nibble other than 0xf) takes the missile (`0x569afe` = unlink `0x569547` + placement `0x569856`, reported; the
record byte `+0xb` clear unmodelled) and the answer is `j ^ 4`. A human victim (byte `0x60765b`) gets treaty
`0x20000`, peace `0x10` cleared and `0x4545d2(me, c, 0x10000)`, or — already `0x20000`-marked (the test reads byte
`+2` of the word, so it is bit `0x20000`, not `0x200`) — the stamp `0x5f7380[c][me]` dropped by 2 (reported; the
table is not world state). **Not wired.** Open: the air section `0x50d562`, the rest `0x51073e`, the missile's
interception message, AI ferrying (#114).

The seventy-sixth step ports **the unit AI's role-6 section, the diplomat-target selection**, `0x50ee31` from
`0x50fe86` to the tails `0x51b242`..`0x51b25b` (`engine::ai_diplomat::diplomat_city_choice`,
`tools/ai_diplomat_check.py`: 2,000 native contexts entered from a sentinel frame, `0x5537c9` and the disband
`0x56c652` stubbed, everything else native, evidence §The AI's diplomat targets; 30 breakages killed, no
survivors). Block A: a go-to mission into a foreign, untreatied city stands (`51b25b`). The selection loop scores
every live city within the count word that shares the unit's tile's landmass: own cities `99 - distance`; foreign
cities 100 adjusted — only against treaty holders: the human gate, the city flag `+6 & 8`, the `0x5537c9` halve
**jumping straight to the peace block**, the rank gate, the goodwill tests (Spies skip them), the strategic
halve-or-drop — then the peace bonus, the distance divisor (parity-class mismatches between the record byte `+0x12`
and the slot pay 8 unless the tile's road forgives), the flag-8 halve with the `0x5537c9` force-1 (only no-treaty
cities can carry the flag past the adjustments), and a final +100. The best city takes the unit
(`0x505b1f(unit, 0x53, x, y)`); a useless diplomat is disbanded (`0x56c652(unit, 1)` — reported). The section's
ocean ring scan is unreachable (the pre-loop ocean test already exits). The crafted duels (two competing candidates
whose halve/drop fates flip the adoption) and the flag-stripped go-tos pin every gate. **Not wired.** Open: the air
section `0x50d562`, the rest `0x51073e`, the healing block `0x512067`, the ferrying entries, the settler section,
the missile's interception message, AI ferrying (#114).

The seventy-seventh step ports **the unit AI's role-7 land logic, the caravan destination choice**, `0x50ee31` from
`0x51073e` to the tails `0x51b229`..`0x51b23d` (`engine::ai_caravan::caravan_city_choice`,
`tools/ai_caravan_check.py`: 2,000 native contexts from a sentinel frame, the disband `0x56c652` stubbed, `0x505b1f`
native, evidence §The AI's caravan destination choice; 39 breakages killed, no survivors; two candidate mutations
proved equivalent — the symmetric diamond-distance args and a partner-bound off-by-one that only reads slot-0/dead
partners — and are not in the list). Go-to orders stand (`51b23d`). The home city is the record byte `+0x12`
(`Unit::home`; none → the own nearest city `-0x3c`; still none → the disband, tail `51b233`). The loop scores every
live city within the count word sharing the unit's landmass as a **value** (strictly greatest wins, init 0): the
diamond distance to the home city times the two cities' cached trade over 24, an own city halved, a foreign city
`(200 − attitude)/100` (the clamp kept in `-0xc8`), a city in the home routes halved, `(5 − route_count[i])/5`, and
the near-city ÷3 (÷2 human) when the nearest city's owner **differs** (`0x510d3d` jumps past the division on equal
owners — the first port read it the other way and the vectors caught it). The winner takes
`0x505b1f(unit, 0x63, x, y)` — the establish-trade-route mission (tail `51b22e`); no winner falls to the record
byte's mission city (landmass permitting, tail `51b229`; else `510ee4`). The ocean disembark ring `0x510793`..
`0x51099c` (the neighbour scored by the per-civ city-count tables `0x5f6f70`/`0x5f7170`, mission byte `+0xe = 0x74`,
answer `-0xc4`, tail `51b238`) is decoded and **not ported**: the probe's mover never sits on ocean (0 ring
entries in the 2,000 contexts) and its tables stay zero. A slot past the city table reads the native table's zeroed
record. **Not wired.** Open: the air section `0x50d562`, the rest `0x510ee4`..`0x512067`, the healing block, the
ferrying entries `0x513464`/`0x514344`, the settler section `0x516a4b`.., the missile's interception message, AI
ferrying (#114).

The seventy-eighth step ports **the unit AI's rest head and the role-5 turn-1 founder branch**, the first
sub-slice of the rest block, `0x50ee31` from `0x510ee4` to the exits `0x51b224`/`0x5110d3`
(`engine::ai_rest::rest_head`, `tools/ai_rest_check.py`: 2,000 native contexts from a sentinel frame, the founding
`0x4a3201` stubbed, the plan-slot consumer `0x4792e5` native, evidence §The rest block's head and the role-5
founder; 20 breakages killed, no survivors). The head writes `-0x150` (role 5), `-0x154` (the type's role byte
`0x5f4712 + 40*type` == 5) and the tile value `-0x34`: the quality `0x5703be` — the claim bits `0x57024c`, else the
fertility `0x570390` **when it is not 0** raised to at least 8 (a zero fertility answers 0; the first reading
missed that guard and the vectors caught it) — clamped to 8 within 3 of a same-landmass nearest city, zeroed by
ocean or a polluted flag byte. A role-5 unit then founds its first city (`0x4a3201(unit, -1, 0)` → the founding
helper `0x432810`; reported) when the civ's city-count word `0x5f6910` is 0, the turn is 1, the unit stands exactly
on its leader's preset (`0x5d1508`/`0x5d1538` at the leader id `0x5f68ae`, a signed word) and the value is at least
8 (tail `51b224`); every other path, including the dead pad `51b0bb`, falls to the shared continuation `5110d3`.
The plan-slot consumer (the civ's 16 slots at `0x5f7532`/`0x5f7534`/`0x5f7538`, a role-5 slot within the distance
bound cleared to `0xff`) is **not modelled** — planner state, zeroed in the harness, its answer discarded. The
preset tables are static data (step 44) and enter as inputs. **Not wired.** Open: the shared path from `0x5110d3`
(the `-0x5c` search loop), the role-2/1/0 gates, the healing block `0x512067`, the ferrying entries, the settler
section, the air section `0x50d562`, AI ferrying (#114).

The seventy-ninth step ports **the unit AI's shared site-search path**, the second sub-slice of the rest block,
`0x50ee31` from `0x5110d3` to the exits `0x51b21f`/`0x51b215`/`0x51b21a`/`0x511491`
(`engine::ai_rest::rest_site_search`, `tools/ai_rest_site_check.py`: 2,000 native contexts from a sentinel frame,
the founding `0x4a3201` and the plan-slot writer `0x479afc` stubbed, the hut test `0x57093f` answered per case,
`0x505b1f` native, evidence §The rest block's shared site-search path; 24 breakages killed, no survivors). After
the gates (a zero head value, role >= 2 without a Settlers-role type, or busy), a ring search over the static
offset tables `0x5d1620`/`0x5d1650` — 20 entries for role 5, 8 otherwise — keeps land neighbours the type may
stand on (`0x57073a`) on the frame's landmass `-0xfc` (the prologue's local, not the tile's own — the vectors
caught the difference with an ocean-tile mover), scores each by `0x5703be` and replaces the head's tile value with
the highest quality; the loop counter ends at the bound (the exit test runs after the increment). A hut neighbour
takes a role < 2 unit at once (orders `0x55`, tail `51b21f`). A value under 8 or the busy-city flag `-0x158` falls
through; then, when `15 - nearest distance` exceeds the value, a role-5 unit with no direction skips the wait on
an empty land count (`0x5f6e70 + 3348*me + landmass`) or increments the record's wait counter `+0x10` and keeps
waiting while it stays at most 4. The end block: role 5 with no direction founds (`0x4a3201(unit, -1, 0)`, tail
`51b21a`); with a direction, orders `0x32` and the short hop under direction 8 (tail `51b215`) or the
`0x505b1f(unit, 0x32, x, y)` mission (the fall-through); a non-role-5 unit with a direction under 8 writes a
role-5 plan slot at the site (`0x479afc`, the writer counterpart of the consumer `0x4792e5` — reported). The ring
tables are static data and enter as inputs (`SITE_RING`); the vectors carry the per-tile fertility, the counter,
the land-count byte and a stubbed hut answer. **Not wired.** Open: the role-5 section from `0x511491`, the
role-2/1/0 gates, the healing block `0x512067`, the ferrying entries, the settler section, the air section
`0x50d562`, AI ferrying (#114).

The eightieth step ports **the unit AI's role-5 city-founder branch**, the third sub-slice of the rest block,
`0x50ee31` from `0x511491` to the exits `0x51b210`/`0x5115e7` (`engine::ai_rest::rest_city_founder`,
`tools/ai_rest_founder_check.py`: 2,000 native contexts from a sentinel frame, the founding `0x4a3201` stubbed,
evidence §The rest block's role-5 city-founder branch; 19 breakages killed, no survivors; a candidate rates
mutation proved equivalent — adding one to every rates byte cannot change which is higher — and is not in the
list). A role-5 unit on difficulty above 0 (`0x607658`) whose nearest city is **human-owned** (the `1 << owner`
bit of `0x60765b`), more than one tile away and clear of the busy-city flag `-0x158`, whose owner's rates byte
`0x5f68b8 + 3348*owner` exceeds the unit's own civ's, and standing on ground worth at least 9 (`0x570390`,
zeroed by a polluted flag byte) with `14 - distance <= value`, founds a city (`0x4a3201(unit, -1, 0)` — reported,
tail `51b210`); everything else falls through (`5115e7`). The harness's unwritten city slots read as zeroed
records (owner 0) — the vectors carry the **effective** owner byte read from the record, not the case's city
list. **Not wired.** Open: the non-role-5 continuation from `0x5115e7` (the type flag `0x5f4705 & 1` test), the
role-2/1/0 gates, the healing block `0x512067`, the ferrying entries, the settler section, the air section
`0x50d562`, AI ferrying (#114).

The eighty-first step closes **the rest block's paradrop continuation as a duplicate** (`0x5115e7`..): the
block is the one `tools/ai_paradrop_check.py` already probes (the seventh slice of #564) and
`engine::airdrop::ai_landing` already ports and verifies, so **no second kernel is built** - the unit-AI
wiring stays behind the complete playable clients as ever. `tools/ai_rest_drop_check.py` +
`docs/evidence/ai-rest-drop*` (2,000 contexts, exits `51b2ba` 119, `511ab1` 255, `511ae4` 1,130,
`511bc6` 496, 119 drops) stay as an independent second verification of the unit-AI frame gates (the
type-flag dword bit 8, the own-city distance `!= 0`, record `+0xa`/orders `0xc`) and the exits beyond
ai_paradrop_check's four; its decode corrected a draft misreading four times (the `!= 0` gate, foreign
at-war city targets, the ring tables' runtime entries 8/9 = `(0, 0)` = the city tile with the `j == 8`
+500, the unit-based `0x57054f`, the terrain term's defense table) and then matched the shipped decode
throughout. Its harness leaves the landing table `0x66f8c6` zeroed (everything landable - a unicorn
artifact, not real-game semantics; the docstring records it). A first kernel draft replayed most frames
but diverged on the ring's score bookkeeping and was dropped, not committed. **Lesson (step-73 rule,
relearned): grep the engine and `tools/` for a routine's address before sizing a slice** - `ai_landing`
and `ai_paradrop_check.py` were both in the tree when this slice was sized. Open: the rest block's
continuation after the paradrop block (the role-2/1/0 gates), the healing block `0x512067`, the ferrying
entries `0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying
(#114).

The eighty-second step ports **the unit AI's rest block's Partisan rest gate**, `0x50ee31` from `0x511bc6`
to the join `0x511e58` (`engine::ai_rest::rest_partisan_gate`, `tools/ai_rest_partisan_check.py`: 2,000
native contexts from a sentinel frame, nothing stubbed, evidence §The rest block's Partisan rest gate; 25
breakages killed, no survivors). Only a Partisan (the type local `-0x104` = 9) with the record byte `+0xa`
clear enters — everything else joins unwritten (the vectors caught the first draft running the scan for
all types). The record's wait counter `+0xf` ticks (busy decrements when nonzero, unbusy increments below
15) and at 10 clears the fortress mark `-0xb8` (the prologue's `0x570f15(tile) & 0x42 == 0x40`); while the
mark stands the scan takes the nearest other live city of the active map on the tile's landmass (the
diamond distance `0x566dad`, own civ wins a tie) into `-0x34`/`-0x160`, and the tail — when the own
nearest city `-0x3c` differs from the nearest city `-0x84` — clears the mark for a foreign city or none,
keeping it for an own one. **Not wired.** Open: the claim block from `0x511e58` (`0x57024c`, then the
reputation computation), the role-2/1/0 gates, the healing block `0x512067`, the ferrying entries
`0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

The eighty-third step ports **the rest block's foreign-claim rest exception**, `0x50ee31` from `0x511e58`
to the fall-through `0x511f4c` (`engine::ai_rest::rest_claim_exception`,
`tools/ai_rest_claim_check.py`: 2,000 native contexts from a sentinel frame, nothing stubbed, evidence
§The rest block's foreign-claim rest exception; 18 breakages killed, no survivors). While the fortress
mark `-0xb8` stands, the tile's claim (`0x57024c`) is read into `-0xc8`; an unclaimed tile or the unit's
own claim leaves the rest block (`0x512067`). A foreign claim with the treaty word's `0x4` bit set stops
the resting only when the claimant's reputation byte `0x5f68c6 + 3348*claim` minus the signed pair-counter
byte is at most 6, and even then an alliance (`0x8`) or an own-city distance of 3 or more keeps the unit
resting; the vectors caught the counter read's layout (`0x5f68f0 + 3348*me + claim` — a byte-stride row,
not `claim*4`). The counter table is not world state; the kernel takes the byte as an input. **Not
wired.** Open: the rest block's gates from `0x511f4c` (the settle block `-0xe0 == 1`, the stack walkers
`0x56b92f`/`0x56b64b`, the until-advance wake `0x5f4708`/`0x6076d2`), then the healing block `0x512067`,
the ferrying entries `0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`,
AI ferrying (#114).

The eighty-fourth step ports **the rest block's settle/gates tail**, `0x50ee31` from `0x511f4c` to the
rest block's end `0x512067` (`engine::ai_rest::rest_block_gates`, `tools/ai_rest_gates_check.py`: 2,000
native contexts from a sentinel frame, the stack walkers `0x56b92f`/`0x56b64b` native over
placement-linked stacks, evidence §The rest block's settle/gates tail; 19 breakages killed, one
documented survivor — the stack-walk mode read as the attack sum is equivalent while the rules give
every type attack 1). Settle (`-0xe0 == 1`): more than one role-1 unit in the stack with a running
go-to leaves the rest block; otherwise the mission byte `+0xe` becomes `0x46` (reported — the engine
does not host it) and the unit AI ends at `0x51b1fc`. `-0xe0` other than 0/1 leaves unwritten. The
gates (`-0xe0 == 0`): busy sets `-0x8c`; a lone unit whose type's until-advance
(`0x5f4708 + 40*type`, through `Rules::unit_until_raw`/`advance_slot`) is known by anyone (the knowers
mask `0x6076d2 + advance`, modeled from the per-civ tech bits) sets `-0x8c`; `-0x8c != 0` ends the unit
AI at `0x51b1f7`, else the rest block ends. The vectors caught the sentinel leak (the flag's real
initial 0 comes from `0x50ee80` and must be seeded). **The rest block `0x510ee4..0x512067` is now
covered end to end.** **Not wired.** Open: the healing block `0x512067`, the ferrying entries
`0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

The eighty-fifth step ports **the unit AI's healing/defence block**, `0x50ee31` from `0x512067` to the
next entry `0x5125a8` (`engine::ai_rest::rest_heal_defence`, `tools/ai_rest_heal_check.py`: 2,000 native
contexts from a sentinel frame, stops `51b1de` 874 / `51b1e3` 198 / `51b1d9` 529 / `5125a8` 399,
evidence §The healing/defence block; 45/45 breakages killed, no survivors). **Corrected the head note:**
`-0x38 != 0` (away from the own nearest city) jumps straight to the action block `0x512478`; `-0x38 == 0`
counts the stack's role-1 units (`0x56b92f(unit,1)`) and runs the garrison/role logic. Role 1 with count
> 1 or role 4 (`-0xe0 == 4`) call `0x56b1d3` — **already `unit_ai::adjacent_enemy`**, per the grep rule —
which picks divisor 3/4; a Palace decrements it, else `-0xf4 == 5` increments it; the request `-0x11c`
is the signed city size byte over the divisor + 1, and a Palace raises `-0xc8` through 1/2/3/4 by size
>= 4 and city count >= 8/12 then takes the max. Role 1's path: first `0x53fa30(unit,-1)` into `-0x98`;
equality, request above the count (with AI note `0x4796d0(...,1,3,map)`) or at/above it flags `-0x44`;
below it, orders temporarily 2, the second choice **stays in `eax` and does not overwrite `-0x98`**
(vectors caught that), mode-4 non-head role-1 count <= request flags `-0x44`, else restore and clear old
orders 1/2/3 to `0xff` on `(turn+slot)&7 == 0`. The non-role-1 branch notes the AI (`...:1:5:0`) when
lone and flags `-0x44` unless type-role-5 with no adjacent foreign unit. The action block takes defence
doubled by City Walls or 3/2 on unit word `+6` bit `0x100`; attack < defence writes mission `0x46`
(reported), home = own slot, `-0x12c = 0`, `-0xc4 = 8` (tail `51b1de`), else `-0x8c = 1` (tail `51b1e3`);
with `-0x44` clear `-0x12c != 0` sets `-0x8c = 1`, nonzero leaves at `51b1d9`, else `5125a8`. The
defender rating mirrors `0x53f67a` (terrain, fortify, fortress, walls/wonder 6, persistent-damage scaling,
pikemen/AEGIS +1, sea-in-city /2, tie to last, land on ocean skipped); its city lookup `0x42fe9b` needs
tile byte `+1` `& 0xc2 == 2` and an owner nibble != `0xf`, which `city_at` lacks, so the kernel adds
`original_city_at`. **Not wired.** Open: the unit AI continues at `0x5125a8` (the domain-2 branch and
ferrying entries `0x513464`/`0x514344`), then the settler section `0x516a4b`.., the air section
`0x50d562`, AI ferrying (#114).

The eighty-sixth step ports **the unit AI's sea-domain stack pass**, `0x50ee31` from `0x5125a8` to the
role dispatch `0x5127c8` (`engine::ai_ferry::sea_stack_pass`, `tools/ai_ferry_stack_check.py`: 2,000
native contexts from a sentinel frame, stops `515af3` 668 / `5127d5` 328 / `514344` 1,004, evidence §The
sea-domain stack pass; 31/31 breakages killed, no survivors). `-0x144 != 2` leaves at `0x515af3`
unwritten; otherwise the unit walks its same-owner stack from the head (`-0x168` restored to `-0x94`),
processing only land types (`type +9 == 0`). Orders-2 land mates count as assigned at own distance 0;
once assigned passes `-0x11c` and (`-0xf4 == 4` or `-0x30 == 0`) they clear to `0xff`, add their role bit
to mask `-8` and raise `-0x30`. Other land mates of role 1 while assigned < request take orders `1`;
every other mate clears to `0xff` and updates mask/count. Role 2 calls `0x4792e5(me, 2, x, y, 0)` and
`(me, 0x12, x, y, 0)` (reported); role 4 exits at `0x5127d5`, others at `0x514344`. **Not wired.** Open:
the role-4 prelude `0x5127d5`..`0x512950`, the port-search continuation `0x512dba`..`0x513464`, the
entries `0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying
(#114).

The eighty-seventh step ports **the role-4 prelude**, `0x50ee31` from `0x5127d5` to the port-search
entry `0x512950` or its skip exit `0x513464` (`engine::ai_ferry::role4_prelude`,
`tools/ai_ferry_role4_check.py`: 2,000 native contexts, stops `513464` 1,474 / `512950` 526, evidence §The
role-4 prelude; 24/24 breakages killed, no survivors). At nearest-city distance `-0x178 == 0` a negative
unit byte `+0xf` (`Unit::work`) becomes `turn & 7`. `-0xa4` is `(mask & ~0x80) == 0x20 && hold >
cleared`; `-0xc8` is `mask == 0x20 && orders != 0x0c`; `-0xc0` starts at `hold_flag -0x1c == 0`. A
nonzero `-0x1c` leaves at `0x513464`. Otherwise `-0x190` is 1 when nearest distance != 0 and `-0xc8 == 0`,
else `min(hold, 3)`; if `-0x190 > cleared || -0xa4` then `-0xc0 = -0xa4` and continue at `0x512950`, else
exit `0x513464`. **Not wired.** Open: the continuation `0x512dba`..`0x513464`, the entries
`0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

The eighty-eighth step ports **the role-4 ferry continuation**, `0x50ee31` from `0x512dba` to `0x513464`
(`engine::ai_ferry::role4_continuation`, `tools/ai_ferry_role4b_check.py`: 2,000 native contexts, stops
`513464` 1,750 / `51b1d4` 250, 3,569 notes, evidence §The role-4 ferry continuation; 51/51 breakages
killed, no survivors). At nearest distance 0 a parity test of unit byte `+0xf` against `(turn-1)&3`
raises best to 1000 unless `(mask & 0x20) && mask != 0x20 && hold <= cleared`. Multiplier `-0x6c` is 4
when counter `-0x28 == 4` else 2; when `3*mult > best`, unit `+0xf = 0xff - (selected & 0x3f)`, selected
city flags `|= 0x600`, destination notes fire by role-5 count/counter, exit `513464`. Else own distance 0,
role-4 stack count < 2, draw or best==1000, boost `& 0x10` clear, want/weight (`0x50cd73`) / counter 4
set `-0xd8`, allow sets `-0x140`; then `-0x134 = -0x3c`, own city flags `|= 0x600`, own-city notes and
`-0xc4 = 8`, exit `51b1d4`. The stub records the AI notes (`0x4796d0`) and draw (`0x554aa0(0,3)`); city
and civ/landmass tables are inputs. **Not wired.** Open: the entries `0x513464`/`0x514344`, the settler
section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

The eighty-ninth step ports **the ferry entry prelude**, `0x50ee31` from `0x513464` to the ring search
entry `0x5135f7` or the next entry `0x514344` (`engine::ai_ferry::ferry_entry`,
`tools/ai_ferry_entry_check.py`: 2,000 native contexts, stops `5135f7` 1,579 / `514344` 421, 391 `-0xc0`
clears, 209 reorders, evidence §The ferry entry prelude; 24/24 breakages killed, no survivors). A unit in
its own nearest city walks its stack; the first role-5 unit calls `0x569c88` (modelled as moving it to the
head of its same-owner stack) and stops with its slot left in `-0xc8`, else `-0xc8 = -1`. Nonzero `-0xc0`
clears (`-0xc0 = 0`) when mission `+0xe == 0x41`, orders `+0x11 == 0x0c`, nearest distance `-0x178 != 0`,
the destination city (`0x42fe9b`; slot written to `-0x134` even `-1`) has flags `0x80`, `0x4358f8(city,
-0xfc)` touches the unit's water body and `turn & 0xf != 0`. Continue at `0x5135f7` when final `-0xc0`,
`-0x90` or `-0x1c` is nonzero, else leave at `0x514344`. **Not wired.** Open: the ring search/actions
`0x5135f7`..`0x514287`, the entry `0x514344`, the settler section `0x516a4b`.., the air section
`0x50d562`, AI ferrying (#114).

The ninetieth step ports **the ferry city picker**, `0x50ee31` from `0x514344` to `0x51469d`
(`engine::ai_ferry::ferry_city_pick`, `tools/ai_ferry_city_check.py`: 2,000 native contexts, stops
`51469d` 1,656 / `51b1c0` 233 / `515af3` 111, 357 `0x505b1f` calls, evidence §The ferry city picker;
35/35 breakages killed, two documented equivalents in `mutations/ai-ferry-city-survivors.json`: swapping
the symmetric `cities_share_water` args, and `>`/`>=` on the AI-slot maximum tie). Hold flag `-0x1c`
exits `51b1c0`; non-role-4 busy exits `515af3`; orders `0x0c`/mask bits 0-1 clear/zero hold exit
`51469d`. The city loop keeps live map-0 own cities with counter `0x5f7270 == 1` and water sharing
(`0x435ca5` at own distance 0 else `0x4358f8`), scores by `0x566dad` distance, halves without a unit
(`0x57054f < 0`), or subtracts a third when the 48-entry AI-slot lookup `0x479509` is nonzero; each strict
improvement issues `0x505b1f(unit,0x41,x,y)` (orders/destination set, mission reported). **Not wired.**
Open: the ring search/actions `0x5135f7`..`0x514287`, the rest of `0x514344`.., the settler section
`0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

The ninety-first step ports **the war-target city picker**, `0x50ee31` from `0x51469d` to `0x514a0f`
(`engine::ai_ferry::ferry_war_city_pick`, `tools/ai_ferry_war_city_check.py`: 2,000 native contexts,
stop `514a0f`, 820 `0x505b1f` calls, evidence §The war-target city picker; 33/33 breakages killed, no
survivors). Orders `0x0c` or mask bits 0/1 clear exit unwritten. The city loop keeps live map-0 cities of
another owner whose `me -> owner` word has war bit `0x2000`, tile unit owner < 0, and water sharing
(`0x435ca5` at own distance 0 else `0x4358f8`); the diamond distance `0x566dad` is the score. A human civ
(1..8) allied to me (`me -> ally` bit 8) and at war with the owner (`ally -> owner` bit `0x2000`) halves
the score and stops the ally scan (frame `-0x14c` that ally else 8); city flag byte `+9` bit `0x08`
(dword `0x08000000`) doubles it. Strict improvement sets unit byte `+0xf = city slot & 7`, orders `0x0c`,
destination and reports mission `0x49` from `0x505b1f(unit,0x49,x,y)`. **Not wired.** Open: the ring
search/actions `0x5135f7`..`0x514287`, the rest of `0x514a0f`.., the settler section `0x516a4b`.., the
air section `0x50d562`, AI ferrying (#114).

The ninety-second step ports **the whole ferry ring search**, `0x50ee31` from `0x5135f7` to `0x514344`, in five
blocks (`engine::ai_ferry::ring`, probes sharing `tools/ai_ring_common.py`; evidence §The ferry ring search; each
2,000 native contexts, 177 breakages killed in all, no survivors but documented equivalents): the tile gate
(`0x513629`..`0x5137ff`, `ring_gate`: the eight neighbours through `0x5d1600`/`0x5d1610`, on the map, not ocean,
`0x57073a`, no foreign unit, an own stack under two, `-0x130` from a hostile nearest city), the stack scan
(`0x5137ff`..`0x513b77`, `ring_scan`: the caravan's home city and the 16-step/size-8/trade-route tests of
`-0x140`), the tile flag (`0x513b77`..`0x513fef`, `ring_flag`: `-0xd8` from the per-landmass tables, the mark byte
`0x5f7170`, the hostile city tile, the unit's byte `+0xf`), the actions (`0x513fef`..`0x514287`, `ring_act`: the coast
direction, landing with the note `0x4796d0`, spent movement, mission `0x55`/`0x75`/`0x62`, the stack clear
`0x505a80`) and the tail (`0x514287`..`0x514344`, `ring_tail`: the midpoint note). `ring_search` composes them and is
checked against the whole routine by `tools/ai_ring_check.py` (2,000 contexts; stops `514344` 1,262, `51b1ca` 457,
`51b1cf` 237, `51b1c5` 44); the composition found a bug the block probes missed (a nearest-city slot past the table
reads the zeroed record). Per-block mutation lists are `docs/evidence/mutations/ai-ring-*.json`. **Not wired.**
Open: the rest of `0x514a0f`.., the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

The ninety-third step ports **the four city pickers after the war-target picker**, `0x50ee31` from `0x514a0f` to
`0x515af3` (`engine::ai_ferry::pickers`; `tools/ai_ferry_{foreign,trade,own,explore}_check.py`: 2,000 native
contexts each, 169 breakages killed, equivalents documented; evidence §The ferry city pickers after the war-target
picker): the foreign-city picker (`0x514a0f`..`0x514eaa`, every eighth slot from `byte +0xf & 7`, ally halvings,
`0x435b65`/`0x570e6e` reachability, `0x505b1f(unit, 0x34, ..)`), the trade-city picker (`0x514eaa`..`0x51544e`, a
trade value, mission `0x54`, the prologue's stale `-0x74`), the own-city picker (`0x51544e`..`0x5156f5`, mission
`0x35`) and the exploration targets (`0x5156f5`..`0x515af3`, the AI's `rand(lo, hi)`, the coast go-to `0x505b6f`,
missions `0x56`/`0x36`). New helpers: `0x570e6e` and `0x435b65` (whose loop steps 1 past a skipped tile and 3 or 2
past a tested one). **Not wired.** (`0x515af3`..`0x515cfa` is the second pillage block, step 59.) Open: the role-9 loop `0x515d07`.., the settler
section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

The ninety-fourth step ports **the type-9 (Partisans) hunt**, `0x50ee31` from `0x515d07` to `0x515f49`
(`engine::ai_ferry::pickers::ferry_partisan_scan`, `tools/ai_ferry_partisan_check.py`: 2,000 native contexts, stops
`515f49` 1,552 / `51b1b6` 448, 71 `0x505b1f` calls; 23/23 breakages killed, 3 documented equivalents): for unit type id 9
the unit table is walked over `0x607666`; the first live enemy unit with role at least 5, no treaty bits `6`, within
3 (`0x566c40`), seen by the civ and on the landmass `-0xfc` gets `0x505b1f(unit, 0x50, x, y)` and `-0xa0 = 1`
(exit `0x51b1b6`). **Not wired.** Open: `0x515f49`.., the settler section `0x516a4b`.., the air section `0x50d562`,
AI ferrying (#114).

The ninety-fifth step ports **the type-9 step**, `0x50ee31` from `0x515f49` to `0x5161da`
(`engine::ai_ferry::pickers::ferry_partisan_step`, `tools/ai_ferry_hunt_check.py`: 2,000 native contexts, stops
`5161da` 1,524 / `51b1b1` 476; 28/28 breakages killed, 1 documented equivalent): for type id 9 next to a human civ's
nearest city the last ring tile (no unit, landable, no city, no further from the city, flag byte `& 0x5c`) becomes
the answer `-0xc4` with mission byte `0x70`. **Not wired.** The settler section begins at `0x5161da`. Open: `0x5161da`..
(settler: `-0xe0 == 1`, `0x49c820`, `0x516a4b`..), the air section `0x50d562`, AI ferrying (#114).

The ninety-sixth and ninety-seventh steps start **the settler section**, `0x50ee31` from `0x5161da`
(`engine::ai_ferry::settler`; evidence §The settler section): the site look (`0x5161da`..`0x51696c`, `settler_site`:
`tools/ai_settler_site_check.py`, 2,000 native contexts, 370 plan notes, 50/50 breakages killed) and the found-aboard orders
(`0x51696c`..`0x516a6e`, `settler_found_aboard`: `tools/ai_settler_found_check.py`, 13/13). The rest of the section needs the
job-planner helpers (`0x572f47`, `0x573090`, `0x57427c`, `0x574160`, `0x572cbd`, `0x571fa0`, `0x5707a6`, `0x56cf7a`) and the
multi-map transit routines (`0x57393c`, `0x573c1f`, `0x573e89`, `0x574505`, `0x5743e3`; the engine has one map); see
`docs/remote-handoff.md`. **Not wired.** Open: `0x516a6e`.., the air section `0x50d562`, AI ferrying (#114).

The ninety-eighth step ports **the settler section's multi-map blocks**, `0x516a6e`..`0x517000`
(`settler_maps`, `settler_job_gate`; `tools/ai_settler_maps_check.py` and `tools/ai_settler_maps2_check.py`: 2,000 native contexts each,
6/6 and 15/15 breakages killed): the transit routines and the job planner `0x572f47`/`0x573090` are run natively over an
**empty map-link table** (the engine has one map), where they answer "no": the blocks leave the unit untouched, storing only
`-0x34 = -1` and `-0x10`/`-0xc8` frame locals. The port is that behaviour; a world with map links is outside it. **Not wired.**
Open: `0x517000`.. (the settler job frame logic, `0x4792e5`, `0x5707a6`), the air section `0x50d562`, AI ferrying (#114).

The ninety-ninth to hundred-and-third steps finish **the settler section**, `0x50ee31` from `0x517000` to `0x518349`
(`engine::ai_ferry::settler`; evidence §The settler section): the go-to destination and ferry request (`settler_ask`,
`tools/ai_settler_job_check.py`: 2,000 native contexts, stops `517352` 904 / `517c24` 709 / `51b15c` 254 / `51b157` 133, 58/58
breakages killed + 3 documented equivalents), the terrain-work value `0x56cf7a` (`work_value`, `tools/ai_settler_work_check.py`: 2,000
contexts of 14 queries, 38/38), the terrain-work orders (`settler_dest`, `tools/ai_settler_dest_check.py`: 2,000, 80/80), the work-site
search (`settler_work_site`, `tools/ai_settler_site2_check.py`: 2,000, 87/87 + equivalents) and the role-0x15 block
(`settler_city_work`, `tools/ai_settler_city_check.py`: 2,000, 119/119 + equivalents). The terrain table, the civ bytes, the advance bits,
the resource seed and the AI-slot table are explicit inputs; the distance `0x566dad` is `placement::diamond_distance`. The probes write the
owner nibble of every city tile (the city lookup `0x57042e` needs it) and test civ-0 owners. **Not wired.** The section is ported whole.
Open: the air section `0x50d562` (one function of 1,705 instructions), AI ferrying (#114).

The hundred-and-fourth to hundred-and-tenth steps port **the air-unit routine**, `0x50d562` (one function of 1,705 instructions, called
from `0x50fdc0`; `engine::ai_ferry::air`; evidence §The air-unit routine; `tools/ai_air_common.py` holds the frame harness): the flight budget
and nearest own city (`air_budget`, `0x50d568`..`0x50d834`), the target search (`air_target`, `..0x50dbca`; its city-tile branch is
**unreachable**, proven in the module documentation), the strike and landing (`air_land`, `..0x50dec5`), the role-3 target loop
(`air_bomb`, `..0x50e288`), the approach (`air_approach`, `..0x50e58b`) the flight to a city near the target (`air_fly`, `..0x50e989`) and the role-0 raid with the epilogue (`air_raid`, `..0x50ee2c`):
2,000 native contexts each, 35/35, 51/51, 41/41, 67/67, 56/56, 56/56 and 60/60 breakages killed, 22 documented equivalents in all (six of them the raid's scenario special case, which the 20x20 harness cannot reach). The type-table bytes, the
allowance `0x568da2`, the moves left `0x568f99`, the move unit, the unit flag words and the mover `0x569afe`/go-home `0x4a3a6f`/go-to `0x505b1f`
calls are explicit inputs or reported. **Not wired.** The routine's blocks are all ported and **composed**: `WorldState::air_routine` replays 2,000 native calls of the whole function (`tools/ai_air_check.py`, 40 glue mutations killed, 4 documented equivalents). AI ferrying (#114) and the wiring decision remain.

The hundred-and-eleventh step ports **the AI note tables** (`engine::ai_ferry::notes`, `tools/ai_notes_check.py`: 2,000 native contexts of the plan-note clear `0x4792e5`,
the plan-note writer `0x479afc` and the AI-note writer `0x4796d0` with its recursive move `0x4793d9` and the unit test `0x56ca80`): the tables the kernels read as inputs
(`AiSlot`) have their writers now, including the go-to orders `0x4796d0` gives the active civ's units for a kind-2 or kind-3 note. **Not wired.** **Open, and large:** `0x518349`..`0x51aca2` (about 2,400 instructions: the generic role dispatch
after the settler section, never decoded) and the shared tails it ends in (`0x518a71`, `0x51aca2`, `0x51add9`, `0x51b0bb`; see `docs/remote-handoff.md`), then the dispatcher's
caller loops (`0x51b414`, `0x473127`) and the wiring decision (the owner's call). The unit-AI port is therefore **not complete**.

The hundred-and-twelfth step ports **the unit AI's two shared tails** (`engine::ai_ferry::tail`: `finish` for `0x51add9`..`0x51b2ba`, checked by `tools/ai_tail_check.py`, and `WorldState::apply_dir` for
`0x51aca2`..`0x51add9`, checked by `tools/ai_apply_check.py`; 2,000 native contexts each, 46 and 26 breakages killed): the finish ends an idle unit's turn (orders, the air unit's spent byte,
the arrival mark `0x80`) and the apply block turns the walkers' chosen direction into go-to orders `0x1c` or a spent turn. **Not wired.** **Open:** `0x518349`..`0x51aca2` (the role blocks:
go-to handling `0x518349..0x518588` first, then the walkers from `0x518a71`), the dispatcher's caller loops (`0x51b414`, `0x473127`) and the wiring decision (the owner's call). The unit-AI port is **not complete**.

The hundred-and-thirteenth step ports **the first four blocks of the generic role code** (`engine::ai_ferry::{goto_block, role1, join, walk}`, `tools/ai_{goto,role1,join,walk}_check.py`:
`0x518349..0x518c2a`, 2,000 native contexts each, 48 + 73 + 31 + 41 breakages killed): the go-to block, the role-1 want mask, the join-a-city block and the walk set-up. **Not wired.**
**Open:** the direction loop `0x518c2f..0x51abec` (eight neighbours: the tile gate `0x518c32..0x518e9b`, the per-role scores with the AI's random draws `0x554aa0`, the jump
tables at `0x5191e6`/`0x519316`, the best-direction pick) up to the apply block, the dispatcher's caller loops (`0x51b414`, `0x473127`) and the wiring decision (the owner's call).
The unit-AI port is **not complete**.

The hundred-and-fourteenth step ports **most of the unit AI's direction loop** (`engine::ai_ferry::{tile, score, penalty, terr, foe, hold, seize, strike, empty, shore, ahead, pick}`, `tools/ai_{tile,score,dir,terr,foe,hold,seize,strike,empty,shore,ahead,pick}_check.py`:
`0x518c32..0x51a65a`, `0x51aade..0x51aca2`, 2,000 native contexts each; see the table in the evidence README): the tile gate, the tile score,
the direction penalty, the territory score, the foreign-stack checks, the standing and the capture blocks, the best-direction update and the pick after the loop. **Not wired.**
**The generic role code `0x518349`..`0x51aca2` is now ported whole.** The dispatcher `0x51b2bf` is ported too (`engine::ai_ferry::dispatch`, `tools/ai_dispatch_check.py`). **Open:** the caller loops (`0x51b414`, `0x473127`), a composed replay of the whole generic role code and the wiring
decision (the owner's call). The unit-AI port is **not complete**.

The hundred-and-fifteenth step ports **the dispatcher and the computer civ's unit loop** (`engine::ai_ferry::{dispatch, units_loop}`, `tools/ai_dispatch_check.py`, `tools/ai_loop_check.py`: `0x51b2bf`, `0x51b414`, 2,000 native contexts each),
with the loop's blocks ahead of them (`tile`, `score`, `penalty`, `terr`, `foe`, `hold`, `seize`, `strike`, `empty`, `shore`, `ahead`, `pick`: step 114): the unit AI `0x50ee31`..`0x51b2be`, its dispatcher and the computer loop are ported **block by block**
and every block replays 2,000 native contexts with every reachable mutation killed. **Not wired.** **Open:** a composed replay of the whole `0x50ee31`
and the wiring decision (the owner's call); this is the milestone-review gate for the unit-AI port.
The hundred-and-sixteenth step ports **the human player's unit loop** `0x473127` with the wait loop `0x4734b9` and their caller, the turn `0x47355b` (`engine::ai_ferry::human_loop`, `tools/ai_human_loop_check.py`, `tools/ai_human_turn_check.py`, 2,000 native
contexts each, 183 breakages killed, evidence §The human player's unit loop). An automated unit's movement is spent after its **twenty-first** dispatcher run, and the block behind `0x60763b & 1` is the tutorial. Callees are a trait (`HumanCallees`) that
changes the state. **Not wired.** **Not ported:** the settler advice `0x472ce8`, the next-unit choice `0x4728c3`/`0x56cb3d`. **Open:** a composed replay of the whole `0x50ee31` and the wiring decision (the owner's call).
The hundred-and-seventeenth step replays **the role-`0x15` settler block and the generic role code in sequence**, `0x517c24` to the return (`engine::ai_ferry::compose`, `tools/ai_whole_check.py`, 2,000 native contexts, 267 breakages killed, evidence §The unit AI's generic
role code in sequence); no block kernel needed a fix. Tracks B0-B6 put live units in slot 0 in every unit-AI probe group. **Not wired.** **Open:** the sequence `0x50ee31..0x517c24`, and the wiring decision.

### v0.23.0 release (2026-12-03) and next work

**v0.23.0 is RELEASED** at exactly reviewed SHA
`69057f2fb8d2946829db85b6ca4545cf2a56cde5` (MiniMax-M3 AGREE on #617,
round two). Round one's MUST-FIX #618 was fixed by #624: the Go To claims
now rest on 900 native contexts (`tools/goto_check.py`). That PR also
corrected the old prose, since `0x5493c7` is G's city list and the immediate
step belongs to the map drag. Theme: the core play loop on both clients,
verified against native `civ2.bak` routines. It covers the coverage matrix
(#611), standing orders (#612), Settlers/Engineers terrain work (#613),
east-west map wrap (#614) and Go To (#615). Go To's route choice and
refused-step handling are labelled engine policy. This is a source release.
Readiness: `docs/v0.23.0-readiness.md`. Keep the tag at the exact reviewed
SHA. #560/#565 are closed. #561 stays open for pillage and #562 for the
pathfinder `0x48e615` port.

The owner redirected work from Milestone 17 per-turn staging (paused at Turn
65, #570) to the playable client's missing gameplay. Next: sea transport and
cargo (#563; Unload `0x549b3d` decoded on the issue), then air units (#564),
the Go To pathfinder port (#562), the original's G city list and map drag
(#623), AI use of the new orders, pillage (#561) and the original overlay
sprites (#568). Open review follow-ups: #622, #625 and #626 (the last two are
fixed by the post-release PR). The coverage matrix (`docs/ui/coverage-matrix.md`)
is the live list; update it in every PR that changes a row.

### v0.22.0 release (2026-11-30)

**v0.22.0 is RELEASED** at exactly reviewed SHA
`5740ca46cf5237342ce2a82471057a0e95b4efc2` (MiniMax-M3 AGREE on #459,
round two). Round one's stale checkpoint hashes and atlas count (#460/#461)
were fixed by #464. The reviewer reproduced 498 install-backed Rust tests,
90 Python tests, 24/24 goldens, byte-identical report regeneration, formatting,
strict workspace and desktop Clippy, 105 desktop tests, the scenario inventory
and Chromium and Linux SDL input routes for Original and Open Demo. This is a
source release. Keep the tag at the exact reviewed SHA.

The release theme is the original top-band UI (#439, decision 0009) on both
clients, merged as four stacked PRs, each given two independent review rounds:
#442 frame (`2e0b93a`), #443 city (`a3db8dd`), #445 Moving Units (`fd6ff81`),
#446 stone dialogs (`9f67787`). Fixes #447/#451/#454–#458 are closed with
pointers to #459. Post-head source delta is one duplicated `#[test]` attribute
removed in the candidate's source commit `2b1ae48` (strict Clippy failed on
`main`); everything else after the reviewed heads is docs, version and golden
metadata.

Issues #459 and #439 are closed for delivery. Owner acceptance of the frame and
city window on both clients remains open in `docs/ui/original-frame.md`.
Windows PowerShell input and packaged archive validation remain open, along
with milestones 16–19 acceptance (#194–#196, #197/#198, #201/#202) and turn-50
continuation (#441/#444). Faithful import admission and the AI/plugin gates
remain open. The readiness record is `docs/v0.22.0-readiness.md`.

Trap found in this batch: the guide screenshot script draws a random seed, so
`setup.png` and `scenario-preflight.png` legitimately differ byte-wise on
regeneration; compare content, not hashes, for those two. Stacked rebases also
reintroduced a duplicated `#[test]` attribute that only strict Clippy caught —
run `make fmt clippy` after every rebase, not just `make test`.

### Current work (2026-11-22)

The owner approved merging the milestone 17 integration batch after review
and directed work to milestone 18. #369 merged at `9f80641` with the exact
tree reviewed at `31a386e` by Kimi K3.1 Pro (AGREE, no MUST-FIX). #197/#198
remain open for playable admission. Findings #370–#373 are follow-ups.

Milestone 18 begins with #199 on `m18-diplomacy-contact`. The shared
human view projects known contact identities and recorded relationships from
the viewer's treaty row, exposed by the shared F3 panel. Native
peace evidence covers local offer and final-status branches plus the treaty
and attitude writes before callbacks. Both clients have bounded
checkpointable peace talks backed by the explicit engine-peace-v1 policy.
Native response generation and later side effects remain outside this slice.
See the Diplomacy and intelligence section of `docs/ui/screen-contracts.md`.
The owner launches milestone reviews.

The owner directed work to milestone 19 (#201/#202). The existing reports
and Civilopedia shipped in v0.19.0. Current work on `m19-scenario-reference`
checks scenario-specific reference text and the return to the research chooser.
See `docs/ui/reports-milestone.md` for scope and acceptance.

### Current work (2026-11-21)

Milestone 17, faithful classic import (#197/#198), is the live target.
The owner approved merging #352 and #355–#358; all five are now on main,
ending at `47b1f5bde9ad20c431a20656a0cf122eb9bb4546`. Its tree is identical
to independently reviewed #358 head `4860090` (GLM-5.3 AGREE, no MUST-FIX).
This lands saved-round resume, format-3 experimental initializers, saved-map
readers and bounded unit observation/reset/wake/contact-boundary kernels.
It does not admit a faithful profile or activate those kernels in runtime fog.

#359 (submarine/mixed-stack observation) and #360 (post-city size memory) have
independent GLM-5.3 AGREE verdicts and are merged on main, ending at
`9856d3fb4882afa4d0b4aaf69f0753eae91ae725`. Integration preserves every
reviewed `crates/` file byte for byte, unions complete metadata test methods
and merges the audit per key before regenerating inventory. Its combined
validation passed 426 Rust/53 Python tests, 24 goldens, desktop/fmt/strict
Clippy and CI. Do not repeat the old #352 approval wait. The observation and
city-memory kernels still remain outside legacy runtime scheduling.

The independently reviewed #361 saved initial human-view implementation is
merged at main `09b3088a797674540c48f7e8ff11610d74580c15`. Combined validation
passed 434 Rust/54 Python tests, 24 goldens, 72 desktop tests, fmt/strict Clippy
and CI. Eligible experimental saved rounds use format-3
initializer schema 2 (`experimental-saved-view-v1`): the pinned Original input
starts with 59 tiles, four units and city 5 size 2, with no initial sight
refresh. Schema 1/format 2 remain reconstructible; a reviewed-main synthetic
checkpoint pins schema-1 bytes. Accepted gameplay then uses explicitly
disclosed engine observation (60 tiles after choosing research on this save).
This is not an admitted profile or a native prompt-timing claim. Other contexts,
including startup events, retain schema 1. See `human/saved_view.rs`,
`tools/import_saved_view_check.py` and `docs/evidence/import-saved-view*`.

#362 is merged at `607ea9e`, with the same tree as independently reviewed
`4435cee`. Combined validation passed 458 Rust tests, 57 Python tests,
24 goldens, 82 desktop tests, lint and CI. It adds a read-only
`CheckedSnapshot` record check and measures current
schema-2 normalization against raw fields and complete booted state. The pinned
input has 38 unit slots/37 live units, ten live cities and 3,129 post-city bytes
whose pending-state semantics this check does not establish. Only movement
differs from boot; both seeded RNGs retain zero draws. No profile is admitted.
See `docs/import-snapshot-validation.md`, `scenario/snapshot.rs`,
`tools/import_snapshot_check.py` and `docs/evidence/import-snapshot.json`.

#363 (GLM-5.3 AGREE, no MUST-FIX) is merged at main
`f15092a3523a094aab1e32f6ac5eb4d4bbed3df4`, exactly the reviewed tree. It captures
the first reference Original dependency set in
`totui::resources::original::OriginalCapture`. All twelve required files
are selected directly from Original and checked by SHA-256; raw buffers,
parsed/decoded resources and identity remain immutable. Missing/changed/case-
ambiguous inputs, Lua and path escapes reject; no root/GIF/demo fallback is used
by this API. Revalidation detects source/dependency changes. The installed pack
builds the same 145-sprite shared atlas; existing loaders/routes are unchanged.
See `docs/import-stock-dependencies.md`, `tools/import_dependencies_check.py`
and `docs/evidence/import-dependencies.json`. This predicate admits no session;
phase/pending choice, knowledge continuation and the admitted initializer/#198
private snapshot lifecycle and atomic entry remain.
Validation: 443 install-backed Rust/55 Python tests, 24 goldens, 81 desktop
tests, fmt/strict workspace+desktop Clippy, a Windows desktop-target compile
check and byte-identical dependency evidence reproduction all pass. No Windows
input or owner acceptance is claimed.

#364 is merged at `34cd97d` after independent AGREE. The #197 phase slice
executes native loader/round/science
boundaries and the pinned human-entry prefix, with no replaced callees.
`scenario::phase` has separate pure kernels and a conservative context checker;
current constructors/restore do not call them. The source prefix reaches native
unit setup `0x472ada`, clearing the saved active-unit slot from 0 to -1 while
retaining civ/unit/city records. No research selector occurs in that prefix;
native science 0 returns, science 1 reaches selection for the empty project.
This is bounded entry evidence, not the complete loader/UI/pending-choice gate.
Keep schema 1/2 and format 2 unchanged. See `docs/import-phase-boundaries.md`,
`tools/import_phase_check.py` and `docs/evidence/import-phase*`.
Validation: all 2,395 native cases reproduce byte-identically (report/vectors),
447 install-backed Rust/56 Python tests, 24 goldens, 81 desktop tests,
fmt/strict workspace+desktop Clippy and Windows desktop-target compilation pass.
No live loader/UI, Windows input or owner acceptance is claimed.

#365 is merged at `1bce3a9`. The shared experimental confirmation checks that the save,
resolved resources and Lua presence match preflight before replacing the game.
Asset nonce allocation also completes before session replacement. This covers
the stale-input safeguard for the existing route. The separate #198 entry
still depends on profile admission.

`totctl inspect-original-save "$CIVTOT_HOME" Original/Ph_Auto2.SAV`
reports dependency, snapshot, phase and saved-view checks from one capture.
The schema-2 report includes event trailer framing and counts. It checks the
plain single-player Original prefix, event records, string termination, and EOF.

The owner asked to batch import work for milestone review. The
`m17-import-preparation` branch combines the CLI inspection (#366), the
scenario picker scheduling fix (#367), and the native trailer trace (#368).
It also traces the prefix before the event marker. The pinned save's post-city
reads account for 1,853 prefix bytes and 1,276 event-section bytes through EOF.
Semantic checks for these fields, pending choices, and knowledge continuation
remain part of milestone 17. The owner launches the milestone review.

The first-profile gates follow `docs/scenario-entry-contract.md` and the
six-slice comment on #197; current integration work is tracked in
`docs/m17-import-progress.md`. Next are an admitted saved-human-view recipe,
declared/measured snapshot normalization, full dependency/record/phase checks,
an admitted initializer and #198's atomic entry on both clients with owner
acceptance. Original AI mission/cache/shared-RNG continuation is explicitly
outside this first profile; broader native lifecycle/conversation work must
not silently become an additional milestone prerequisite.
Milestone 16/#194–#196, #283/#284 and follow-ups #347–#350 still await the
owner; this work clears none of those gates. No milestone review or tag is
authorized by these merges; the owner launches milestone reviews.

**v0.21.0 is RELEASED** at exactly reviewed/tagged SHA
`954e63554d73d07e98e5d3e605979d59ac5ba4d8` (GLM-5.3 AGREE on #346, round
one, no MUST-FIX). Theme: Layout B and experimental scenario play on both
clients. Layout B milestone #310–#316 (menu bar, right column, classic city
window and science advisor, optional order strip and message dock), whole
screen and full-screen mode (#321), side column on wide screens (#337); the
owner accepted it on both clients (#316). Experimental scenario entry (#325,
owner 2026-11-18): installed `.scn`/`.sav` behind a preflight listing every
gap, with decoded events (#326–#328), slot-id advances (#329), dates/labels
(#330) and multi-map/`0x33` files on map 0 (#331). This is not faithful import:
milestone 17 (#197/#198) stays the target. Reviewer reproduced 394 Rust
tests, 67 desktop-feature tests, goldens 24/24, strict Clippy and a
byte-identical inventory; the Windows input script was not run. Source release
without client archives. Follow-ups #347–#350 are open. Milestones 30/31
are closed. Keep the tag at the exact reviewed SHA.

**v0.20.0 is RELEASED** at exactly reviewed/tagged SHA
`4d72676c996be1550ab96cff67537e9b36bfc8ca` (GLM-5.3 AGREE on #306, round
two, after round one's BLOCK on #307 — the desktop real-input focus detector
missed the #286 button chrome — fixed in #308 and re-verified by a completed
Linux real-input run). Theme: client polish and opt-in conveniences on both
clients — UI quality U1 (#281/#282 closed; #283 open for the owner's type and
2× legibility review) and U2 (#284 open for owner acceptance): message log,
map tooltips, path preview with turn counts (a preview only, no goto order),
keyboard help, list scrolling/sorting/Load paging and the Settings screen;
conveniences are opt-in and off by default, all presentation-only. Reviewer
reproduced 347 Rust tests, 59 desktop-feature tests, goldens 24/24, strict
Clippy, byte-identical inventory and real browser/Linux input; the Windows
input script was parsed, not run. Source release without client archives.
Next (owner direction): a design phase proposing CIV UI layouts with mocks and
screenshots. Keep the tag at the exact reviewed SHA.

**v0.19.0 is RELEASED** at exactly reviewed/tagged SHA
`3529baaabaefc3776b3e93dd2596f23ebfe7e53c` (Kimi K3.1 Pro AGREE on #274,
round three, after two BLOCK rounds whose findings — #275 symlink boundary,
#276 recording setup/policy verification, #277 F8/F9/F9/F11 adapters, #278
golden metadata — were fixed in #279/#280 and re-verified). Theme: the
experimental MCP agent interface under the owner-relaxed gate (decision 0008),
session recording bundles v1 (#206 slice), the headless MCP server with save
observe/replay CLI parity (#250 stage 1, #254), experiment manifests format 1
(#203 slice), the eight-family reports slice with the Civilopedia on both
clients (#201/#202 slices) and client setup memory. Reviewer reproduced the
full install-backed suite: 337 Rust tests, 45 Python, goldens 24/24,
desktop-feature tests, byte-identical evidence regeneration and the campaign
golden. Source/CLI release without client archives; milestones 16 and 19 stay
open pending the owner's acceptance routes; #259's formal acceptance is not
yet recorded. The oracle in-world input regression (docs/lessons.md,
2026-11-15) is open and blocks only the #194 on-screen chooser observation.
Release record: `docs/evidence/mcp-v019-release.json`. Keep the tag at the
exact reviewed SHA.

**v0.17.0 is RELEASED** at exactly reviewed/tagged SHA
`70dea8d7e61e74125c9faa027bf7a6abb7cbdaff` (Kimi K3.1 Pro AGREE on #224,
round three). Milestone 15 and #192/#193/#224 are closed. The reviewer
reproduced 265 Rust tests with desktop, seven campaigns (32 seeds/policy),
43 Python tests, full make/goldens/fmt/strict Clippy and actual-pack integration.
This is a source/CLI tooling release, without new client archives, GUI input
or native-gameplay acceptance. v0.16 remains the packaged-client baseline.
Release record: `docs/evidence/scenario-v017-release.json`; readiness:
`docs/v0.17.0-readiness.md`. Keep the release tag at the exact approved SHA.

All first/second-round findings #225–#230/#232–#233 were independently verified
fixed. Third-round non-blocking #235 is CLOSED through merged PR #236, after
the tag (merge `e1f6eb63e51cecb8765260bdac81b1d5f5d6aa83`): trailing prose
uses a fixed diagnostic placeholder; its full/compact regression fails on the
released scanner. Current compact corpus metadata is refreshed for the producer
hash only; input identities, counts, diagnostics and support remain unchanged.
The release/candidate evidence retains the reviewed report hash separately.
All 44 Python tests pass after this fix, as do full/compact/blocked report
reproduction, audited source hashes, compilation, links and whitespace checks;
all four GitHub checks passed before merge. No Rust/runtime source changed.

The inspector and conditional classic-surface-032-v1 contract activate no native
importer. Three corpus entries have report-available inspection;
Midgard/location and Roman Civil Wars/trailing-content diagnostics make two
incomplete, not proven invalid in the original game. All five remain unadmitted
for runtime continuation; #197/#198 retain phase/movement/fog/event/dependency/
initializer blockers. #221 CI wiring remains open: OAuth credentials lack
workflow scope; inspector tests run explicitly and via make, not current CI.

**v0.18.0 is RELEASED** at exactly reviewed/tagged SHA
`a43dda0985bcb378bc6182522ed23b6880bd1269` (MiniMax-M3 AGREE on #244, round one).
Milestone 16, science/rates/government on both clients: Shift+T rates, Shift+R
revolution, required government chooser and rate review, F6 science advisor + goal
(`totui/src/client/routes.rs`; design `docs/ui/science-government-milestone.md`), the
native human research list with a checkpointed goal, and the #194 native reference. The
reviewer reproduced 285 Rust tests, 44 Python tests, goldens/fmt/strict Clippy, the native
harnesses and the recorded 69-step route on SDL (Xvfb) and Chromium with byte-identical
checkpoints. Source release: no archives, no Windows run; **#194–#196 and milestone 16 stay
open until the owner accepts the routes on both clients.** Follow-up #245 (stale contract
prose) is fixed by #246. Release record: `docs/evidence/client-v018-release.json`;
readiness `docs/v0.18.0-readiness.md`. Keep the tag at the exact reviewed SHA. Still undecoded:
native prompt timing, recommender RNG, the revolution scenario restriction, AI government
choice. Preserve owner previews/games and old version-bound binaries. No full-client or
full-AI gate is cleared.

Changing `crates/engine/src/{player,human,human/checkpoint,lib}.rs` or
`crates/totui/src/client/mod.rs` stales `docs/scenario-engine-baseline.json`: run the full `make test` with
`CIVTOT_HOME` set (CI does not run `test_scenario_inventory`, #221), audit the diff, refresh the hashes and
`docs/evidence/scenario-inventory-v1.json`.
#194 reference work is in progress: native caps/redistribution/eligibility/anarchy
resolution are executed (`tools/rates_government_check.py`, `docs/evidence/rates-government*`,
evidence README §Rates, revolution and government selection); the proposed contract and
the owner's 2026-11-09 decisions (revolution Escape = Cancel; chooser required, no cancel;
rate Cancel discards the draft) are in `docs/ui/screen-contracts.md`. Research rules are
decoded too (`tools/research_choice_check.py`, evidence §Research selection): no human path changes a
running project; owner decided 2026-11-09 to adopt native list rules and persist the goal in
checkpoints (both for #195). The second-government fixture is authored natively
(`tools/government_fixture.py`, evidence §Second-government fixture); a live original-game load of
it is untested. #194 is not closed until its closure criteria (owner review) are met.
Read `docs/plan.md`, `docs/ui/discovery.md` (U08/U09/U17/U31/U32),
`docs/ui/screen-contracts.md` (Science and goals; Rates and government), then
#194–#196. Existing research Goal is not arbitrary project switching. The
observed rates/lock example does not establish the complete redistribution
algorithm or caps. Revolution Escape began a revolution in the isolated
reference context; the proposed safe-cancel change still needs an explicit
owner decision. Do not turn that proposal into accepted behavior. Native legal
rates/governments/timing need evidence before #195 commands and #196 client
routes. Government choices are authoritative engine decisions with checkpoint
replay; clients must not bypass them. Read oracle README/lessons before any
reference execution; preserve existing sessions. #221 is credential-blocked,
not a reason to defer the independent #194 reference work.

v0.16.0 is RELEASED at exactly reviewed/tagged SHA
`2f37ab49a56dbcb2091977162518604ae3b6ea0b` (Kimi K3.1 Pro AGREE on #216,
round one, no MUST-FIX). Milestone 14 and #210/#211/#216 are closed.
Windows/Linux archives and SHA256SUMS are on the GitHub release; downloaded
archives and every payload hash verify. All reviewed payloads/binaries are
unchanged; additive RELEASE.md records approval/limits with a refreshed package
inventory. Candidate passed 264 install-backed Rust tests, 13 Python,
goldens/fmt/strict Clippy, six fixture authors, 32 seeds/policy and fresh packaged
Chromium/Linux/Windows input with 53 Original + seven demo outputs identical
across all three. Reviewer repeated Chromium/Linux input and verified retained
Windows outputs/guards; do not claim reviewer-rerun Windows or fresh live-Wine.
Records: `docs/v0.16.0-readiness.md`, `docs/evidence/client-v016-release.json`.

Post-v0.16 fixes #217–#219 were merged through #220 and shipped in
v0.17.0. They clarify campaign/AI dependencies and correct three sprite
aliases, with a distinct-pixel regression. Do not move v0.16 or replace its assets.

Preserve owner browser hosts 8816/8820 and all old previews/games. Launchers and
saves remain under `review-tmp/totengine-owner-client-foundation`; running
Quick Start previews use v0.15 metadata in
`review-tmp/tot-client-quick-start-{linux,windows}`. Do not replace these with
version-bound v0.16 binaries. Active demo backup:
`browser-demo-saves/before-ui-update-cb13618e.cth`. Candidate QA apps/displays and
hosts 8817–8819 are stopped; owner desktop was observed closed before candidate
Windows checks. Final release artifacts are under
`review-tmp/totengine-v016-release-artifacts` and verified downloads under
`review-tmp/totengine-v016-release-download`.

Owner mission/roadmap reorganization, 2026-11-08: `docs/mission.md` and decision
0008 define the seven product targets; `docs/plan.md` replaces the stale T0–T4
schedule with workstreams/dependency gates, and root `BACKLOG.md` maps the live
queue. New programs: #183 scenario compatibility/workbench, #184 headless
scenario experiments, #185 scenario observer, #186 session recording, #187
AI adoption/evaluation, #188 optional QoL, #189 city queues, #190 rally points.
Existing engine/client/AI umbrellas are reconciled, not closed by planning.
The source study and roadmap are now on main via #191; artwork and recovery
were integrated through their separate PRs #181/#182.
Original resources remain the main product requirement; approved Isotrident
fallback stays optional. The follow-up backlog-to-milestone request created named packages 14–29 and
bounded stories #192–#209, recorded in `docs/milestones.md`. Milestone 14 is
released as v0.16.0 and milestone 15 as v0.17.0; future packages 16–29
retain unassigned versions/dates.
Original historical milestones are unchanged. Full-AI/plugin gates still depend on complete clients, including
additional original-feature slices beyond this planning list. No implementation,
public hosting or licensing change was launched by this reorganization.

2026-11-08 owner direction: ToT **scenario compatibility is the niche**; evaluate
stronger Freeciv/C-evo AI, whole clients and UI workflows as real adoption
candidates. Do not assume exact original-AI reproduction is the sole acceptable
AI route. Source/adapter assessment: `docs/ai-client-reuse-assessment.md`; pinned
C-evo-x checkout is `/home/diego/review-tmp/c-evo-x-reference`. Its code has
public-domain declarations, but bundled help excludes graphics/sounds. No code
or media was adopted. Full-AI/plugin implementation gates remain; source study
does not launch a port or cancel #117. Owner authorized community scenario
downloads **installed in the real CIVTOT Scenario directory**, in individual
folders, not merely left in temporary reference storage. Roman Civil Wars plus
audio is installed under `Scenario/Roman Civil Wars`; static parse and hashes
passed, no native play acceptance claimed. Preserve existing games/root assets.

Owner approved **Isotrident as fallback artwork** on 2026-11-08 for a future web
application without a ToT installation. Assessment/usage/licensing and remaining
hosting/rules scope: `docs/ui/freeciv-assessment.md`. Freeciv 3.2.7 source and GTK
binary are installed under `~/projects/freeciv`; its Civ2 rules are approximate,
not an oracle for original ToT behavior. This approval permits a separately
licensed GPL-2.0-or-later artwork pack, with PNG/spec source and credits; no
Freeciv game code/rules are copied into our MIT engine. The unreleased candidate
adds one shared fallback adapter for both clients, an external pack preparer and
optional package inclusion. Blank setup runs a clearly labeled, independently
authored **Open demo**, not full original standard rules. Complete ToT resources
still take precedence. Public hosting and a complete redistributable standard
rules profile remain separate work; no new version/tag/milestone is assigned.

v0.1.0 (Tier 0) and **v0.2.0 "headless game loop"** are released (v0.2.0:
2 review rounds, AGREE on #61) and **v0.3.0 "reproducible new game"** are
released (v0.3.0: AGREE on #70, 1 round; RG-2 done: `seeded_start.sh`,
`engine::placement`, goody huts; map tile framing and record counts
fixed) and **v0.4.0 "minimal production"** (AGREE on #72, 1 round: tile
yields, corruption, waste, unit support in `engine::yields`; production
queue in `engine::production`; decoded from `civ2.bak`). **v0.5.0 "player
interface"** is released too (AGREE on #98, 1 round; RG-8, decision 0003:
`engine::player` with Observation, Order, Game + order log + replay,
RandomPlayer; `totctl play/replay`). **v0.6.0 "AI v0"** is released too
(AGREE on #101, 2 rounds; #102 found create_city's `0x20000` is a
transient refresh bit): `engine::ai::AiV0`, `engine::founding` (FoundCity, create_city
partly decoded), obsolete units + veterans, goody-hut outcomes in part
(`engine::huts`; the rest is #79, moved to v0.8.0).
**v0.7.0 "browser observer"** is released too (AGREE on #104, 1 round):
`engine::observer` per-turn snapshots, `totctl observe`,
local browser UI in `totui`; #80/#81, usage in `docs/browser-observer.md`.
**v0.8.0 "AI v1 + economy depth"** is released (AGREE on #108,
GLM-5.3, 1 round; tag dc5427b): #87 science/tax split is
implemented in `engine::finance` (146/146 FallRome + 10/10 standard-city
records exact from stored trade/shields), city finance refreshes in
`run_turn`; civ rates and specialists are decoded and fingerprinted.
Per-civ research is implemented (`engine::research`, `SetResearch`,
`--ai-v1` first research-capable AI increment): 1,014 costs match original
x86 execution; a 50-turn standard-save run gains 14 advances and replays.
Capital road/rail connections now scale waste (`engine::connections`,
#84; 123 saved pairs and all 156 fixed-worker native shield totals match;
Aventicum's saved cache is stale).
Recurring route arrows are implemented (`engine::trade_routes`, #85 slice;
288 arithmetic cases match original x86). Partner trade caches refresh
before finance. Creation/delivery rewards and supply/demand refresh remain
open beyond #85's recurring-income scope. AI v1 now makes own-observation
economic build choices, bounds settler support, keeps stable garrisons and
handles visible threats; two 50-turn runs and replay agree. Archived original
power curves are compared in `docs/evidence/ai-v1-curves.json`. Treasury accounting now credits city
taxes and charges original human-mask upkeep, including exemptions and
bankruptcy sales (1,000 synthetic and 490 saved-input x86 cost checks).
Happiness/disorder stages now refresh after production (#86; 1,000
synthetic x86 cases and 156/156 original recomputations from saved inputs;
15 FallRome stored values differ under original recomputation too).
Wonder lifecycle and Darwin choices are implemented. Leonardo, Eiffel Tower,
Manhattan and surface Apollo one-offs now have native comparisons; ongoing effects now include native-checked Library, expiry, naval movement and
one-shot veteran handling; diplomacy/government/transport contexts are explicit limits. #89's late AI shield-row adjustment is implemented
and default AI row rounding corrected (1,108 original-x86 cases). Original
power score/rank refresh now runs at round close (256 synthetic + 2 saved-input
x86 comparisons); population and city-landmass caches refresh too (128 cases).
64 sustained live arrival phases now match 200 allocated units and all CRT
states. The live check corrected sea admission to use landmass word +4.
The decoded surface city phase now runs in `run_turn` (signed growth/debt,
workers, support/disbands, post-production mood/finance and forced human anarchy).
Actual round processing matches 500 controlled native city transitions over
50 rounds. A controlled live Wine sequence now also passes: 500 economic
transitions and civ treasuries from 50 original-written saves match run_turn. City-slot reuse, classic capacity and deletion extent now match native checks.
Surface hut-facing landmass flags now refresh (512 native contexts); the live
city fixture isolates economics rather than full original-AI round parity.
The owner-run v0.8 review passed all 181 tests and reproduced 85/85 native
artifacts; #109's non-blocking documentation follow-up is fixed after the tag.
`docs/v0.8.0-readiness.md` records acceptance gates and explicit context limits.
Plan: `docs/decisions/0004-economy-and-ai-v1.md`.
**v0.9.0 "generated-world campaigns"** is released (AGREE on #110,
GLM-5.3, one round; tag 17c1d25). `engine::worldgen` and `totctl worldgen`
provide deterministic engine-designed MP export. First measured baseline and
render are in `docs/evidence/worldgen-v1.json`. Algorithm v2 corrects polar
bands/relief and drains inland basins to the sea; 16 calibration and 64 fresh
engine seeds are measured in `worldgen-v2.json`. The expanded ten-original/
64-engine-holdout comparison passes declared land/biome/rivers coverage budgets
in `worldgen-v2-expanded.json`; coasts/biome patches remain smoother and spatial
parity is not claimed. `engine::newgame` now constructs fresh surface
games without a save; `engine::campaign` and `totctl campaign` provide AI v1
autoplay, order replay and versioned replay checkpoints (not native SAV).
The 100-round authored golden and 32-seed continuation/replay suite pass;
Original Rules seed 7 reaches 16 cities/53 units/35 advances and resumes.
The independent reviewer reproduced all retained comparisons/trajectories
byte-identically, passed 194 install-backed Rust tests, five Python evidence
tests, golden/fmt/clippy and the 32-seed nightly suite. No MUST-FIX findings;
#111's stale CLI status is corrected after the tag. `docs/v0.9.0-readiness.md`
records its gates and material geography limits.
**v0.10.0 "built-in opponent: research and land campaigns"** is released
(AGREE on #116, GLM-5.3, one round, no findings; tag 8f6b57f).
`engine::ai_research` implements original research
selection (512 isolated contexts) and full advance valuation (12,800 values
and 128 complete selections, unmodified native callees). Numeric regression
fixtures run without assets. Parsed Rules/world adapters and the native selector
gate now match 1,400 saved-input scores and 84 choices (Original + FallRome,
all seven civs/six difficulties). Leader field loading and 142 reference tokens
are separately native-checked. Context refreshes ownership/naval inputs but
does not claim a full native statistics pass or custom saved-leader overrides.
`BuiltInAi` now uses an observation-only research context and explicit
`builtin-1` identity (`play/observe --builtin`, `campaign --policy builtin-1`);
format-2 checkpoints restore private policy state. CLI campaign/observer defaults use the new policy; explicit legacy options
and the AI v1 golden remain available. Production compares 918 native prepared choices across six
difficulties: standard archived holdout 84/108 exact vs AI v1 12/108, but
FallRome remains 42/750. Known-land settlement/military routing and explicit
`OccupyCity` now support war/ownership transfer. Loot/building/population
kernels match 843 native vectors; capital/diplomacy/technology/cargo capture
handling remains partial. Six authored campaign/strategy tests plus event/replay
checks cover the integration. The reviewed v0.10 candidate passed 209 install-backed Rust tests, full golden/fmt/clippy,
32 seeds per policy in the nightly suite, 64 retained campaign comparisons
with exact replay (36 also continue through checkpoints), and the real-browser
100-round test. Release readiness/limits: `docs/v0.10.0-readiness.md`.
The release tag points exactly to the independently reviewed SHA.
v0.10 is original-derived, not the complete original AI. The owner's subsequent
full-port scope is `docs/original-ai-scope.md`, program #117: A0–A7 standard-game
completion, A8 full vanilla maps/scenarios. **The complete AI program is gated
behind the playable UI/client work** (owner decision, 2026-11-06). First task within original-fidelity program #117
after that gate: #118 (native decision inventory, explicit fidelity boundary
and revised work estimates). The proposed
trusted compatibility driver is not an approved amendment of decision 0003.
**v0.11.0 "UI discovery, reviewed design and client planning"** is released
(AGREE on #132, GLM-5.3, one round; tag ad605ec). The tag points exactly to
`ad605ec1eadd45939c6b3ee80611a559368393be`. Independent review reproduced all
209 install-backed Rust tests, Python/golden/fmt/clippy, checkpoint and UI/art
source evidence, plus the shipped browser check. No MUST-FIX; #133's stale
approval wording is corrected after the tag. This release is planning, not a
playable client. Next work is milestone 10 (both clients, version unassigned).
Second-pass reference inventory (33 route groups) and remaining coverage:
`docs/ui/discovery.md`;
derived capture/source hashes: `docs/evidence/ui-discovery.json` (original
screenshots stay outside Git except the user guide's five scoped reference
captures in `docs/manual/screenshots/original/`). `docs/ui/client-prototype.html` is the local,
simulated nine-screen design for owner feedback, with nine report families,
both movement variants and nested diplomacy, plus own-art previews;
`docs/ui/client-design.md` records proposed interactions, API gaps and unversioned
delivery categories. `docs/ui/screen-contracts.md` specifies proposed decision/view/
command/persistence boundaries; `docs/ui/client-milestones.md` proposes the first
human-controlled standard-game turn and dependent delivery packages, without
assigning versions. Owner accepted revision 02 as a prototype on 2026-11-06
("ok for a prototype is ok") — provisional, to get started; for look and
layout it is superseded by decision 0009 (the original game is the target). The owner then explicitly answered five questions:
“1 yes 2 both 3 yes 4 option 1 5 like the original”. Local browser hosting is
accepted; browser and standalone desktop land together in the first playable
milestone; generated-standard-game scope is accepted, before import/deeper
management; immediate empty-tile moves confirm attacks/capture; city worker/
specialist edits commit immediately like the original, without a global draft.
Production pickers and buy/sell keep explicit decision confirmations. Both clients
remain required. Toolkit adoption follows feasibility; SDL2 is the first
candidate, not an already validated/selected toolkit. Do not
reinterpret this as browser-only, desktop-only or a desktop requirement replacing
the browser target. Live delivery stories: desktop #94, browser #125, shared
design/decomposition #107. The owner then explicitly directed an
installed-art visual pass: `CIVTOT_HOME=/path/to/CIVTOT python3 tools/preview_client.py`
serves the prototype with local profile BMP/GIF sheets (no original art committed).
Usage/recipe limits: `docs/ui/asset-preview.md`; numeric source/crop evidence:
`docs/evidence/client-artwork.json`. The browser renderer covers map/city art,
citizens/icons and interface textures; all game state/actions remain simulated.
Six install-free routing/selection tests and the optional real-browser artwork
check pass. This is not a production renderer or a human game-session driver.
`docs/v0.11.0-readiness.md` records acceptance, checks and explicit limits.
`docs/ui/client-architecture.md` audits the engine/observer/assets and defines
one Rust human-session layer with local-hosted browser and native desktop
adapters. Accepted decomposition is live: milestone 10 “Playable human turn —
browser and desktop” (v0.12.0 released), #126 desktop feasibility, #127 human
driver, #128 resources/filtered views, #129 browser, #130 desktop, #131 checkpoints
and both-client acceptance. Complete-client umbrellas #94/#125 remain open;
full city/government/diplomacy/import/scenarios and sustained campaigns follow.
The owner scope gate under decision 0005 is satisfied for this first slice;
v0.11 is released and its review gate is complete. #126 desktop feasibility and
#127 shared human driver are completed; #128–#131 finish the first slice. Browser #129 and desktop #130 must both pass #131
acceptance before the first playable milestone closes. Reference coverage includes representative city,
map/unit, government, negotiation, report, Fantasy transfer and classic custom
scenario routes are now inspected; remaining branches and delivery impacts are
explicit in the inventory. Lua-disabled and invalid-file rejection are covered.
The isolated installed-reference revolution Escape test starts a revolution;
the prototype deliberately proposes safe cancellation. No vanilla equivalence
or comprehensive native-UI parity is claimed. All owned Wine/Xvfb sessions stopped.
Milestone 10 implementation now supplies both actual clients: `totplay` (loopback
browser host) and `totdesktop` (standalone SDL2 window, optional `desktop` feature).
Shared `totui::client` owns atlas/presentation/input and named checkpoint slots;
`engine::human` owns validated input, bounded builtin-1 scheduling, required
research/founding, notices and last-seen fog memory. Human checkpoints format 2
restore that memory and exact engine/resource/policy/session state through replay.
Windows and Linux packages contain notices/runtime DLLs, never game assets/fonts.
Usage: `docs/playable-clients.md`; validation/current gates:
`docs/v0.12.0-readiness.md`. **v0.12.0 is released** at exactly the reviewed SHA
`4ccf2cd62f4f6022cd045cf0a467dea5f7e46fbd` (AGREE on #134, GLM-5.3,
one round, no findings). The independent reviewer reproduced 233 Rust tests,
11 Python tests, golden/fmt/clippy, the 32-seed-per-policy campaign suite and
real browser/Linux desktop input with all checkpoint hashes matching. The owner
confirmed ten human rounds in both clients with no blockers. Windows/Linux
packages and checksums are attached to the GitHub release; no game assets/fonts.
#126–#131, review #134 and milestone 10 are closed. Full-client #94/#125 and
full-AI gate #117 remain open beyond this narrow slice. Next work is a separately
scoped playable-client package from `docs/ui/client-milestones.md`; deeper city
management and input polish are natural next candidates. No next release version
or fixed remaining milestone count is implied. Full original-AI work remains
gated behind complete playable-client delivery.
**v0.13.0 “city workers and specialists” is released**, exactly at reviewed SHA
`3be920940e87d7b647f9153f21f83b30eca1e495` (Kimi K3.1 Pro, AGREE on #138,
round two). Browser and standalone desktop both ship; owner confirmed both new
city routes pass on 2026-11-07. Milestone 11 and #135–#138 are closed. Windows/
Linux packages and checksums are attached to the GitHub release, with no game
assets/fonts. Native packed citizen edits retain 1,548 original-x86 comparisons.
Shared city workspace supplies immediate worker/role edits, outputs/mood,
explicit current production, navigation and checkpoints; it is not the full
original city UI. Selection follows the reference study (own-unit hits in either
mode, stable stack identities, ready selected unit sprite blinking and hit
handling while hidden, exhaustion/new-turn transitions). Enter visibly defaults
to End turn when exhausted; Viewing keypad moves its visible cursor and scrolls
only to keep it visible. Original control conventions and explicit context
limits remain in docs/ui/original-controls.md and the selection study.
Round-one findings #139–#144 were fixed through #145: excess entertainers enter
finance/mood; SDL batches preserve same-city keys without retargeting; browser
busy blur, visible inspection movement and stale docs were corrected. The
reviewer reproduced 241 Rust tests, eleven Python, goldens/fmt/default+desktop
Clippy, 23 desktop-feature tests, seven 32-seed campaign tests, all 1,548 native
vectors and real browser/Linux input with 27 identical checkpoints. Main also
verified final Windows input and package hashes. Evidence/readiness:
docs/evidence/client-review-r2.json, client-selection-v1.json and
docs/v0.13.0-readiness.md. #146 is a non-blocking asynchronous focus→blur ordering
follow-up discovered in round two; retain the released SHA and fix afterwards.
The owner explicitly directed “after that merge and continue as long as you can”.
Continue with #146, then the next scoped city/production client package from
reviewed screen contracts and docs/ui/client-milestones.md. Both clients remain
required. Buying/selling, shield-switch penalties, deeper panels and remaining
full-client packages are not shipped by v0.13. Complete original-AI and pluggable
AI work remain gated behind full playable-client delivery. New milestone review
is owner-launched only; no automatic review or tag.
**v0.14.0 “city production decisions” is released**, exactly at reviewed SHA
`5e3be851782a5b4b9bc253d127f1b27212dad50a` (Kimi K3.1 Pro AGREE on #155,
one round, no findings). Milestone 12 and #148–#151/#155 are closed. #146's focus
ordering follow-up shipped through #147. #152 implements immutable own-city
quotes, validated buy/sale and authoritative captured switch budgets with replay;
#153/#154 record validation and new owner acceptance. Both clients show production
progress, shield consequences and confirmed transactions. Native corpus: 4,091
comparisons. Owner accepted both-client purchase/sale/switch/reload routes.
The reviewer reproduced 248 Rust, 11 Python, golden/fmt/Clippy, 25 desktop tests,
seven 32-seed campaign tests, all native vectors/fixture authors and actual
Chromium/Linux routes. Retained Windows input also passed before review.
Final reviewed-SHA Windows/Linux packages and checksums are on the release.
Final Chromium/Linux package input passes; Windows SDL opens but two release-time
input reruns were blocked by the owned-window initial focus guard. This is
explicit in release notes and docs/evidence/client-v014-release.json; do not
claim those final Windows input reruns passed. Preserve all owner previews/games:
current accepted browser is port 8797; Windows launcher is under
review-tmp/totengine-owner-v014. Readiness: docs/v0.14.0-readiness.md.
**v0.15.0 “city information panels” is released**, exactly at independently
reviewed SHA `948b0d2b94d22315190c664340d080062629c8ea` (AGREE #162,
Kimi K3.1 Pro, round three). Milestone 13 and #157–#159 are complete. Both
clients have Info/Support/Improvements/Happy with immutable own-city filtered
support/upkeep/wonder views and five native-checked mood snapshots. Original
study retains eleven private capture identities; 1,280 native stage snapshots
reproduce byte-identically, with existing garrison-input limits explicit.
City double click binds first ID/entity/session/pointer/focus; shared, SDL-batch
and browser timing regressions protect selection and stale inputs. City lists
page through explicit sale confirmation; Info alone owns tile keys.
Independent review passed 255 Rust, eleven Python, full goldens/fmt/strict
Clippy, 30 desktop tests, seven campaign tests including 32 seeds per policy,
six fixture authors and actual Chromium/Linux input. Exact-reviewed-SHA final
Linux/Windows archives and checksums are on the GitHub release. Final packaged
Chromium/Linux/Windows input passes 54/47/47 full checkpoint comparisons.
The final Windows run acquired foreground focus; earlier guard-blocked runs
remain historical and were not relabeled. Release record:
docs/evidence/client-v015-release.json; readiness: docs/v0.15.0-readiness.md.
First/second review findings #163–#169/#171–#174 are fixed. Third review
opened non-blocking #176–#179: queued invalid/third browser click, stranded edit
recovery, new-session Info default, and reconnect/second-tab contract/testing.
They remain open for subsequent work; no next version is assigned here.
Owner approved the new panel route in both clients on 2026-11-07. No manual
acceptance of later entry/review fixes is claimed. Preserve owner previews/games:
browser ports 8797/8799 and launchers under review-tmp/totengine-owner-v014 and
review-tmp/totengine-owner-v015. Those previews are older builds; do not overwrite
live saves. Full-client #94/#125 and original-AI gate #117 remain open. Complete
original AI/pluggable AI stay behind complete playable-client delivery.
Read `docs/decisions/0005-playable-client-planning.md` for settled owner choices; read
`tools/oracle/README.md` and `docs/lessons.md` before driving the reference UI.
v0.10 implementation record: `docs/decisions/0007-original-like-ai.md` (#106).
Historical release ladder follows; current future scope/order is decision 0008 and `docs/plan.md`.
Roadmap: small releases, one theme each (GitHub milestones; BACKLOG.md
holds conventions only;
decision 0002; observing and playing are the two main goals): v0.3.0
reproducible new game → v0.4.0 minimal production → v0.5.0 player
interface (headless API) → v0.6.0 AI v0 (all-AI game runs) → v0.7.0
browser observer → v0.8.0 AI v1 + economy depth → v0.9.0 generated-world
campaign → v0.10.0 original-like built-in AI → v0.11.0 UI discovery/design
and client milestone planning → v0.12.0 first playable turn on both clients
→ full playable client across subsequent milestones
→ pluggable AIs after the playable client (version unassigned). The v0.10
target is recognizable original-game AI behavior, supported by oracle
comparisons; AI v1 in v0.8 is only the foundation. Decision 0005 required original UI discovery and owner-reviewed design;
that first design/first-slice gate is complete. Remaining native UI branches
still require reference/contracts; later versions and milestone count are
unassigned. Decision 0008 organizes scenario, recording, QoL and AI-choice work. Story state:
T1-1/2/3/5/8/9 and RG-1 are done; `engine::turn::run_turn` is the loop. T1-6's randomness half is **done**
(the original LCG and its `rand_int` are decoded, runtime-verified and
shipped in `engine::rng`). Its combat-round half is decoded and shipped
in `engine::combat`: rolls come from a *second* generator (the MSVC CRT
`rand()`); attack/defence strength (incl. ToTPP hooks) and the promotion
roll are decoded too, six oracle battles are bit-exact, and combat is
wired into `move_unit` with a UNITKILLED context for T1-7. Open: sea/air
and improvement-dependent special cases.
Units are driven in the oracle through RAM (`tools/oracle/unitram.py`),
not by map navigation. T1-4 (cities) and
T1-7 (events) are partially landed (T1-7 effects now change the world:
treasury, CREATEUNIT). Unit and city records are read in the game's own
framing since 2026-11-03 (evidence §Record framing FIXED). GitHub issues/milestones are the live queue,
`docs/evidence/README.md` carries every proven finding (and, for T1-6,
an explicit list of what has been ruled out), and `docs/lessons.md` the
rig/process traps.
