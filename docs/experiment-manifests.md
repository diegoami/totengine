# Headless experiment manifests — format 1

Status: **generated-world slice of [#203](https://github.com/diegoami/totengine/issues/203);
not released, not owner-accepted.** Program: [#184](https://github.com/diegoami/totengine/issues/184).
Scenario starts wait for admitted scenario entry
([#197](https://github.com/diegoami/totengine/issues/197)). Batches with
interrupt/resume, first-divergence comparison and outcome reports are
[#204](https://github.com/diegoami/totengine/issues/204); their generated-world
part is described under [Batches](#batches-resume-compare-report).

An experiment manifest says exactly what to run headlessly and how runs differ.
Running it produces one verifiable [recording](recording-bundles.md) per run and
deterministic summaries. The same manifest always reproduces byte-identical
output.

## Manifest

```json
{
  "format": "totengine-experiment 1",
  "name": "difficulty-sweep",
  "engine": "0.18.0",
  "start": {
    "kind": "generated",
    "rules": "Rules.txt",
    "rules_identity": "9535 1ccad4603a4ff062",
    "width": 40, "height": 30, "land_percent": 47,
    "civilizations": 5, "difficulty": 2
  },
  "policies": {"default": "builtin-1"},
  "rounds": 100,
  "seeds": [3, 5, 7],
  "variants": [
    {"name": "easy", "difficulty": 0},
    {"name": "hard", "difficulty": 4, "policy": "ai-v1"}
  ]
}
```

- **`start`** is the base setup. `rules` is relative to the manifest's folder.
  Omitted world fields use the engine defaults (80×50, 47% land, 5
  civilizations, difficulty 2). An optional `choices` object holds the new-game
  choices (#567): `barbarians`, `tribes`, `tribe`, `female`, `city_style`,
  `leader_name`, `land_form`, `climate`, `temperature`, `age`, with the values of
  the [`totctl campaign` options](generated-campaign.md). The optional `rules_identity` (`<len> <fnv>` of
  the canonical Rules, as `totctl record info` prints it) pins the exact Rules.
- **`seeds`** are random variation: each seed sets both the world and the
  gameplay seed.
- **`variants`** are deliberate changes from the base: `width`, `height`,
  `land_percent`, `civilizations`, `difficulty`, `choices` (what it leaves out keeps
  the base's) or `policy`. Each run records
  which parameters its variant changed. Without variants there is one `base`
  variant.
- Runs are *variants × seeds*, named `<variant>-s<seed>`, at most 256.
- **`engine`** is optional; when given, it must equal this build.
- Unknown fields are rejected everywhere.

### Rejected rather than approximated

- `"kind": "scenario"` starts: they need admitted scenario entry (#197).
- **Mixed per-civilization policies** (`policies.per_civ` differing from
  `default`): campaigns run one policy for every civilization. The manifest is
  refused instead of silently running something else.
- Repeated seeds, duplicate or invalid variant names, 0 rounds or more than
  30,000, unknown policies, a Rules-identity mismatch and an engine pin
  mismatch.
- **Invalid worlds:** `check` builds every run's start once, so for example a
  width below the generator's minimum fails validation instead of mid-batch.

## Commands

```sh
totctl experiment check difficulty.json             # validate and list the runs
totctl experiment run difficulty.json --out results # execute into a new folder
totctl record verify results/hard-s3.totrec Rules.txt
```

`check` prints the manifest and Rules identities, the engine, and each run's id,
seed, policy, setup descriptor and changed parameters.

`run` requires that `--out` **does not exist yet**. It never overwrites results
or author files. It writes:

- `batch.json` (`totengine-experiment-batch 1`), before the first run: what the
  folder was made for, so it can be resumed (see [Version notes](#version-notes));
- `<run>.totrec`: a reproducible campaign recording per run (`stop` is the
  replayed outcome; producer `totctl experiment <name>: run <id>`);
- `summary.json` (`totengine-experiment-summary 1`): the manifest and Rules
  identities, the engine, and per run its variant, seed, changed parameters,
  policy, setup, rounds, stop reason, fingerprint, living civilizations,
  cities, units, recording file and recording identity;
- `summary.txt`: the same as a table, also printed to stdout.

A run that fails at runtime is listed as `failed` with its error, never as a
result. The summaries contain no timestamps or paths, so rerunning a manifest
gives byte-identical files.

Each run is exactly the corresponding `totctl campaign` invocation. For example,
`hard-s3` above equals
`totctl campaign Rules.txt --policy ai-v1 --seed 3 --difficulty 4 --width 40 --height 30 --turns 100`,
which the tests check.

Use `"policies": {"default": "settler-1"}` to test the settlement planner,
or run `totctl campaign Rules.txt --policy settler-1 --seed 3 --turns 120`.
The planner scores reachable, explored land using the site's food, shields,
nearby tiles and travel distance. It can found a city, join a small own city
with room to grow, or improve nearby land with roads, irrigation, mines and
pollution cleanup. It issues ordinary replayable orders and delegates
production, research and other units to the built-in opponent.

## Batches: resume, compare, report

```sh
totctl experiment resume difficulty.json --out results    # finish an interrupted run
totctl experiment compare results/easy-s3.totrec other/easy-s3.totrec
totctl experiment report results [--json] [--stall-rounds N]
```

### Resume

`resume` finishes the batch in a folder that `run` made. A resumed folder is
byte-identical to one from an uninterrupted `run`.

- **The batch must be the same.** `batch.json` records the manifest identity
  (length and fingerprint of the file's bytes, so reformatting counts as a
  change), the engine, the Rules identity, the rounds and the run ids. If any
  differs, `resume` names the fields and changes nothing.
- **A finished recording is kept only if it verifies:** it must replay, and be
  exactly the file this run writes from that replay. One that does not
  (truncated, edited, from another run) is listed as `REJECTED` and left
  untouched. The other runs still complete, but no summary is written and the
  exit status is 1. Move the rejected file elsewhere and resume to rerun it.
- **An interrupted run is run again from the start.** While a run computes, the
  folder holds `<run>.running`; a recording is written only when the run is
  complete, through a temporary `.totrec-partial-*` file. `resume` says which
  runs were interrupted, and names each partial write it removes.
- An existing `summary.json` or `summary.txt` that matches the results is kept;
  one that differs is an error and is not replaced. That includes a summary
  that lists a run as `failed` which now completes.
- An empty folder is resumed from the start. A folder with files but no
  `batch.json` is refused.
- Do not resume a folder while another `totctl` is still writing it: its
  temporary file looks like a partial write.

Output is one line per run (`kept (recording verified)`, `run (no recording)`,
`rerun (was interrupted while running)` or `REJECTED`), then the summary table.

### Compare

`compare` reads the order logs of two campaign recordings and names the first
place they differ:

```text
compare     : recorded order logs, not replayed
a           : setup 1 2 40 30 47 3 3 5 0, policy builtin-1, rounds 100, stop turn-limit
b           : setup 1 2 40 30 47 3 3 5 4, policy ai-v1, rounds 100, stop turn-limit
declared    : differ in setup, policy
initial     : worlds differ (a 6198b5941ff7d1d9, b 6b9f768fdb84ed1d)
divergence  : round 1, order 4 of the round, civ 2
  a         : T 1 C 2 research 1 = research-set
  b         : T 1 C 2 research 8 = research-set
```

`divergence` is one of: an order (round, its number within the round, civ, both
log lines); `state at the end of the round` (same orders, different world
checksum); `has no more orders` (one log is shorter); `same orders; ...`
(initial worlds or round counts differ only); or `none`. A round is counted from
1; `T` in a log line is the game turn. The `initial` line appears only when the
starting worlds differ.

Exit status: 0 no divergence, 1 diverged, 2 could not compare. `compare` does not
replay; use `totctl record verify` to check that a recording is genuine.

### Report

`report` reads a run's folder, writes nothing and does not replay (`resume`
verifies). Per run it prints, or with `--json`
(`totengine-experiment-report 1`) emits:

| Field | Meaning |
| --- | --- |
| `status` | `completed`, `failed` (with the error from the summary), `unfinished` (no recording) or `unreadable` |
| `stop` | the recording's stop reason: `turn-limit`, `date-limit` (the year 2020 ended the game first), `one-civilization <c>` or `no-civilizations` |
| `rounds`, `rounds_played` | rounds the campaign counted, and rounds the engine logged; `halted` is true when the game ended inside the engine and later rounds played nothing |
| `last_action_round`, `idle_rounds` | the last round with an accepted order other than ending a turn, and the rounds played after it |
| `stalled` | `idle_rounds` is at least `--stall-rounds` (default 10) |
| `rejected_orders` | orders the engine refused |
| `objective` | always `unknown`: a generated world declares no objective |

A stall here means only that no civilization did anything but end its turn.
Units moving to and fro count as action, so a game can be going nowhere and not
be reported as stalled. `turn-limit` and `one-civilization` are observed states,
not victory results.

## Version notes

`totengine-experiment 1` manifests, `check` and `run` are unchanged: the same
manifest gives the same recordings and summaries, byte for byte, as before
batches. Added with #204 (generated worlds):

- `run` also writes `batch.json` (`totengine-experiment-batch 1`), and holds a
  transient `<run>.running` marker while each run computes.
- Folders made earlier have no `batch.json`: they can be reported and their
  recordings compared, but not resumed.

## Not in this slice

- Scenario starts (#197), and with them scenario objective and event outcomes.
- Per-civilization policies: they need a campaign format with one policy per
  civ.
- Resuming inside a run: an interrupted run is computed again.
- An MCP tool for experiments. The server never writes, so it would return
  summaries inline.
- Agent (#256) seats in experiments.
