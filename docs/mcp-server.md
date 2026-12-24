# MCP server — headless read-only slice (#250, stage 1)

Status: **implemented as a tooling slice; not released, not owner-accepted.**
This is stage 1 of the [MCP agent interface](https://github.com/diegoami/totengine/issues/250)
as staged in [decision 0008](decisions/0008-scenario-platform.md): read-only
inspection and existing-policy runs over a local transport. Client-attached
advisory access (stage 2, #255) and acting agents (stage 3: headless agent play
#256, relaxed by the owner on 2026-11-12; delegated actions #257, still behind
the complete-client gate) are not part of this slice.

## Running

```sh
totctl mcp [--root PATH]...
```

Speaks MCP over the stdio transport (newline-delimited JSON-RPC 2.0; protocol
versions 2024-11-05, 2025-03-26 and 2025-06-18 are negotiated at `initialize`).
stdout carries protocol messages only; diagnostics go to stderr. The transport
is local by construction, per the issue's constraint.

**Filesystem reads are bounded to roots**: each `--root` is canonicalized at
startup; when no `--root` is given, `CIVTOT_HOME` is used if it names a
directory. Every requested path is canonicalized and must resolve inside a
root; with no roots at all, file tools reject every request. The server
**never writes** to the filesystem — campaign checkpoints and order logs come
back inline (see `campaign_run`), so attaching a client cannot touch owner
previews, games or saves.

## Quickstart: let Claude play or watch a game (#259)

1. **Build `totctl`.**

   ```sh
   cargo build --release -p totctl
   # Linux/macOS: target/release/totctl    Windows: target\release\totctl.exe
   ```

2. **Choose a root folder.** The server reads files only inside its roots.
   Use your Test of Time installation, for example `D:\games\CIVTOT`, or any
   folder holding a `Rules.txt`. The Original profile's `Rules.txt` gives real
   unit and advance names. Without `--root`, `CIVTOT_HOME` is used if set.

3. **Register the server.**
   - **Claude Code:** run once in a terminal:

     ```sh
     claude mcp add totengine -- /path/to/totctl mcp --root /path/to/CIVTOT
     ```

   - **Claude Desktop:** add this to `claude_desktop_config.json` (Settings →
     Developer → Edit config), then restart the app:

     ```json
     {
       "mcpServers": {
         "totengine": {
           "command": "D:\\totengine\\target\\release\\totctl.exe",
           "args": ["mcp", "--root", "D:\\games\\CIVTOT"]
         }
       }
     }
     ```

4. **Ask.** Example prompts:
   - *"Start an agent game with my Original Rules.txt, seed 7, and play 10
     turns. Explain each decision, then show me the agent report."*
   - *"Run a builtin-1 campaign for 50 rounds with seed 3, then show what civ 2
     could see at round 50."*
   - *"Export the agent game as a recording."*

   Claude receives text; to keep a recording, save its `.totrec` text to a file
   yourself, since the server never writes files. Then check it outside Claude
   with `totctl record verify game.totrec Rules.txt`.

Agent play is **experimental** (#256): one civilization against built-in
opponents on generated maps. Claude sees only that civilization's view, and the
engine checks every order. Nothing here claims how strong the agent plays.

## Tools

| Tool | Arguments | Equivalent CLI |
| --- | --- | --- |
| `rules_summary` | `path` | `totctl rules <Rules.txt>` |
| `map_summary` | `path` | `totctl mp <file.mp>` |
| `events_summary` | `path` | `totctl events <Events.txt>` |
| `save_summary` | `path`, `rules?`, `turns=0`, `seed=1` | `totctl boot <file.sav\|scn>` |
| `run_turns` | `path`, `turns=50`, `seed=1`, `rules?`, `no_rules=false` | `totctl run <file.sav\|scn> --turns N` |
| `save_observe` *(install-backed)* | `path`, `turns=100`, `seed=1`, `ai="builtin"`, `view="all"`, `from?`, `count=1` (max 8) | `totctl observe <save> --stream` (frame blocks are its lines; header is ours) |
| `save_replay_verify` *(install-backed)* | `path`, `log` (inline text) | `totctl replay <save> <log>` |
| `campaign_run` | `rules`, `policy?`, `turns=100`, setup options (`seed`, `width`, `height`, `land_percent`, `civs`, `difficulty`, `choices`: the [new-game choices](generated-campaign.md)), `resume_checkpoint?`, `include_checkpoint?`, `include_log?` | `totctl campaign <Rules.txt> ...` |
| `campaign_observe` | as `campaign_run` (no `include_*`), plus `view="all"`, `from?`, `count=1` (max 8) | `totctl campaign <Rules.txt> ... --stream OUT` |
| `recording_info` | `path` | `totctl record info <bundle.totrec>` |
| `recording_verify` | `path`, `rules` | `totctl record verify <bundle.totrec> <Rules.txt>` |
| `recording_log` | `path`, `from_turn?`, `to_turn?`, `civ?` | lines of the run's `totctl campaign --log` file |
| `session_start` | as `campaign_run` setup, or `resume_checkpoint` | `totctl campaign` report of the starting state |
| `session_advance` | `session`, `rounds` (1..1000) | `totctl campaign --turns k` report after k rounds in total |
| `session_observe` | `session`, `view="all"` | one observer v1 frame (events since the previous call) |
| `session_checkpoint` | `session`, `format="checkpoint"\|"recording"` | `--checkpoint` text, or a `.totrec` recording |
| `session_close` | `session` | — |
| `agent_start` *(experimental)* | `rules`, `agent`, `civ=1` (a chosen tribe's own slot), setup options, or `resume_checkpoint` | — (#256) |
| `agent_view` *(experimental)* | `game` | — |
| `agent_map` *(experimental)* | `game`, `x`, `y`, `radius=3` (max 10) | — |
| `agent_submit` *(experimental)* | `game`, `revision`, `request_id`, `command` | — |
| `agent_quote` *(experimental)* | `game`, `city`, `item` | — (read-only production-switch preview) |
| `agent_report` *(experimental)* | `game` or `path` | — (turn summaries and command statistics) |
| `agent_checkpoint` *(experimental)* | `game`, `format="checkpoint"\|"recording"` | — |
| `agent_close` *(experimental)* | `game` | — |
| `worldgen_summary` | `seed?`, `width?`, `height?`, `land_percent?` (no path; nothing written) | `totctl worldgen <out.mp> ...` minus its final `map` line |

Every tool's first result block is byte-identical to the equivalent CLI stdout:
the tools and the CLI commands share the same report functions
(`crates/totctl/src/main.rs`). `campaign_run` adds the checkpoint text as a
second block when `include_checkpoint` is set (what `--checkpoint` would write)
and the order log as a final block when `include_log` is set (what `--log`
would write); `resume_checkpoint` takes a checkpoint text from a previous run
and rejects setup options, mirroring the CLI's `--resume`. Sibling `Rules.txt`/
`Events.txt` discovery next to a save behaves exactly like the CLI (the parent
directory is inside a root whenever the save path is).

### Recordings (`recording_*`)

`recording_info` and `recording_verify` return exactly what `totctl record
info|verify` print for a [recording bundle](recording-bundles.md). `recording_log`
returns the canonical order log of a recorded campaign without replaying it,
sliced by turn and optionally by civ: `T <turn> C <civ> …` lines plus the
`R <n> <checksum>` lines closing turn n−1, always with the 3 header lines. The
unfiltered result is byte-identical to the run's `--log` file. It is full-state
content: every civilization's orders. Recovery writes a file, so it stays
CLI-only (`totctl record recover`).

### Live sessions (`session_*`)

Each `campaign_*` call re-simulates from setup or from a checkpoint. Sessions keep
a campaign in memory instead, so an assistant can explore step by step: start,
advance a few rounds, observe, advance again. Determinism is unchanged: after k
rounds in total, in any split, `session_advance` returns the report
`totctl campaign --turns k` prints, and `session_checkpoint` returns the same
checkpoint text. A session resumed from that checkpoint continues identically.
`session_observe` uses one recorder per session, so a frame's events are those
since the session's previous observation. `session_checkpoint` with
`format: "recording"` returns a `.totrec` bundle (stop reason `stopped`) that
`recording_verify` and `totctl record verify` accept. At most 4 sessions are
open; they live only in the server process and end with it or with
`session_close`. Nothing is written to disk.

### Agent play (`agent_*`, experimental, #256)

An MCP client can **play one civilization** of a headless generated campaign
against AI opponents — `builtin-1` (default) or `ai-v1` (#261), chosen with
`agent_start`'s `opponents` and recorded in checkpoints. The owner allowed this
on 2026-11-12
for headless, generated-campaign, experimental play only (decision 0008 §MCP
follow-up decisions). It does not cover client games, scenarios or delegated
actions in a human game (#257).

- **Same driver as the playable clients.** An agent game is an
  `engine::human::HumanSession`. The agent occupies the human seat, so it gets
  the same filtered view and the same validated commands, and no engine change
  was needed.
- **What the agent sees.** `agent_view` returns:
  - revision, phase, turn, treasury, research and rates;
  - the pending decision, with an `answer_with` template;
  - own units and cities as `{slot, id}` entities, with legal production
    choices, shields remaining, turns to complete, the current **buy** price
    (or why buying is unavailable) and each improvement's **sale** income (or
    why it can't be sold);
  - visible foreign units, known foreign cities, notices and the remaining
    action budget.

  `agent_map` returns only tiles this civilization has seen.
- **What the agent does.** `agent_submit` takes one JSON command with a `type`:
  - units: `move`, `occupy`, `skip`, `found` (then `name_city` or `cancel_found`);
  - cities: `production` (applies the engine's switch quote; preview it with
    `agent_quote`), `worker`, `specialist`, `close_production`, `buy {city,
    price}`, `sell {city, improvement, income}`;
  - civilization: `research`, `goal`, `rates`, `revolution`, `government`,
    `review_rates`;
  - `end_turn`.

  Unknown fields and types are rejected.
- **Checks on every command.**
  - `revision` must be current, or the command is rejected as stale.
  - `request_id` must be new: repeating one with the identical request returns
    the recorded response without executing again, and reusing it for anything
    else is rejected.
  - Ownership and legality are checked by the engine, and illegal orders come
    back as `accepted: false` with a reason.
  - `buy` and `sell` carry the price or income the agent saw in `agent_view`.
    They execute only if that still equals the current engine quote; otherwise
    they are refused with "quote changed" and nothing is spent. These are the
    clients' immutable-quote rules (#260).
- **Turns.** `end_turn` runs the opponents and returns when it is the agent's
  turn again. Each turn allows 200 commands, the built-in players' per-turn
  bound (`ACTION_CAP`); after that only `end_turn` is accepted.
- **Recording.** `agent_checkpoint` returns the session checkpoint, which
  `agent_start` can resume, or a `.totrec` recording whose producer names the
  agent (`totctl mcp agent (experimental, #256): <agent>`). Verification replays
  the recorded commands without the agent.
- **Identity binding.** Checkpoints bind the Rules and a fixed headless
  resource identity, `totengine-headless-agent 1`.
- **Reports (#263).** `agent_report` gives one summary of the agent's
  civilization per turn reached: cities, population, units, treasury, number of
  advances, research target and government, plus the outcome so far — the
  living civilizations and the phase (`your-turn`, `opponents`, `eliminated`,
  `turn-limit`). It also gives command statistics:
  submitted, accepted, engine-rejected by reason, refused before the game by
  message, and turns where the budget ran out.
  - A recording stores the summaries and statistics as notes in its inert
    presentation stream, so `agent_report {path}` on the `.totrec` gives the
    same report as the live game.
  - These notes are labelled agent-reported and are not verified by replay.
    The gameplay section is.
  - A resumed game's history starts at the resume turn.
- **Not offered yet:**
  - more than one agent civilization per game, since the human driver has one seat (the #262 design note covers it);
  - scenarios.
- **Original-save tools (#254):** `save_observe` runs an original `.SAV`/`.SCN`
  with the selected AI line-up and returns observer v1 frames; with
  `view: "all"` each frame block is byte-identical to a line of
  `totctl observe <save> --stream`. Defaults match the CLI (100 turns, seed 1,
  builtin); rules and events come from the save's folder. `save_replay_verify`
  re-drives the save from an inline canonical order log and returns exactly
  `totctl replay`'s line. The scenario
  inspector/entry-contract diagnostics (#192/#193) stay CLI-only Python tools
  (`tools/scenario_inventory.py`) — running them needs the repository
  checkout, which an MCP root over the install does not imply; use the CLI.

  No playing-strength claim is made; #187 measures strength separately.
  At most 4 agent games are open per server.

### Observation (`campaign_observe`)

`campaign_observe` runs or resumes a generated campaign like `campaign_run`
and returns [observer stream v1](browser-observer.md#stream-v1) frames: frame 0
is the state the call starts from, frame *k* the state after round *k*. The
first block is the campaign report (identical to `campaign_run`), then one
block per frame in the window `from`..`from+count` (default: the last frame).

- `view: "all"`: each frame block is byte-identical to the corresponding line
  of `totctl campaign ... --stream OUT`. An all-views frame of the default
  80×50 world is about 130 KB, hence the 8-frame window.
- `view: "spectator"`: only the full-state view. This is a spectator archive
  product, explicitly full state, not a player observation.
- `view: "1"`..`"7"`: only that civilization's fogged view, which is the
  observation the engine gives that civ's player. Every other frame field
  (turn, year, checksum, events) is unchanged.

Observation never alters the run: the report, checkpoint and log match a run
without it, and a resumed observation reproduces the uninterrupted run's frame
checksums. Like `campaign_run`, each call re-simulates from setup or from the
supplied checkpoint; there is no server-side session state.

Errors are reported as tool errors (`isError: true`) with the CLI's message
text; malformed requests are JSON-RPC errors. Unknown arguments are rejected
(`deny_unknown_fields`).

An install-backed stdio test (#254, `crates/totctl/tests/mcp_save_install.rs`,
self-skips without `CIVTOT_HOME`) runs the corpus save `Original/Ph_Auto2.SAV`
both ways: `save_observe`'s frame blocks equal the `--stream` file's lines in
any window (first eight, default last-eight, out-of-range refused), a filtered
view keeps only the requested civilization, `save_replay_verify` returns the
CLI replay's stdout line, and a path outside the configured roots never runs.

## Tests and acceptance

`crates/totctl/src/mcp.rs` unit tests cover the handshake and version
negotiation, notification handling, the tool list, path bounding (escape and
no-roots rejection), argument validation, the NDJSON serve loop, and campaign
byte-identity: a 3-turn run resumed for 5 turns from the inline checkpoint
reaches the same fingerprint as a single 8-turn run, and the tool text equals
the shared report the CLI prints. The CLI refactor behind this slice was
verified byte-identical against the pre-refactor binary (rules, mp, campaign,
resume, error paths, checkpoint/log writes). The observation follow-up was
checked the same way for `worldgen` (stdout and map bytes) and `campaign`
(builtin-1 and ai-v1, checkpoint/log/resume, round-limit and overwrite errors)
over three seeds.

Agent tests play a scripted agent to turn 6 entirely through `agent_submit`:
it answers research prompts, founds and names a city, and ends turns. They
check that:
- a second identical run gives a byte-identical checkpoint;
- a resumed game has the same view;
- the exported recording names the agent and verifies by replay;
- a repeated request ID returns the recorded response without executing;
- reused IDs, stale revisions, unknown units and invalid or extra-field
  commands are rejected;
- the 200-command budget allows only `end_turn` once spent, and resets on the
  next turn.

A stdio test answers a decision and ends a turn in a real `totctl mcp` process.

Quote and report tests (#260, #263):
- An agent raises taxes, switches to an improvement and buys it once
  affordable. A price it did not see is refused as "quote changed", and the
  treasury drops by exactly the quoted price.
- When the improvement is built, it is sold at the listed income. A wrong
  income or a missing improvement is refused.
- `agent_quote` is read-only: the revision is unchanged.
- The recording, with purchase and sale, still replays exactly.
- `agent_report` has one summary per turn and counts accepted and refused
  submissions. It is identical live and read from the recording, whose notes
  leave replay verification intact. Campaign recordings and ambiguous
  arguments are refused.

Session tests check that 3 + 4 rounds equal one 7-round run byte for byte
(report and checkpoint), that a resumed session continues identically,
per-view observation and events-since-last-call, exported recordings verifying
through the recording tools, the 4-session limit, and argument errors. A stdio
test drives a session across messages in a real `totctl mcp` process.
`recording_log` tests check the unfiltered slice against the `--log` file and a
turn/civ window.

Further unit tests cover `campaign_observe` windows, the default last frame,
per-civ and spectator filtering, resumed-frame checksums and argument errors;
`builtin-1` runs and resumes through the tool using the authored
`builtin-settings.txt` fixture; and `worldgen_summary` matches the shared
report, also with no roots configured. `crates/totctl/tests/mcp_stdio.rs`
spawns `totctl mcp` over real stdio and checks that its frames equal a
`totctl campaign --stream` file and its worldgen summary equals `totctl
worldgen` stdout.

The issue's headless acceptance — *an MCP client inspects a corpus entry and
runs/resumes a seeded campaign byte-identically to `totctl`* — is met for the
generated-campaign corpus by the tests above; **inspection of install corpus
entries (`.SCN`/`.SAV` walks) through the MCP transport is not yet evidenced
here** (no `CIVTOT_HOME` in the authoring environment) and follows the usual
install-backed check.

## Not in this slice

Client attach (loopback advisory access to `totplay`/`totdesktop`, #255; design
proposal in [mcp-client-attach.md](mcp-client-attach.md)), observer
queries over `.SAV`/`.SCN` games and the scenario inspector (#254, which needs
install-backed tests), an agent playing a civilization (#256) or delegated
actions in a human game (#257), recording bundles (#186), author-assistance lint tools (#208), acting/delegated
orders, and any original-asset responses. No milestone, version or release is
assigned; owner acceptance and the independent review process are unchanged.
