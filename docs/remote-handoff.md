# Handoff for remote (cloud) sessions: fixtures, workflow and open tasks

Written 2026-12-13 at the end of the Diplomat-family sessions (steps 26-28 in `AGENTS.md`).
Everything a cloud session needs but cannot find in the checkout is listed here. Nothing in
this file is secret; the bucket and any credentials are never committed.

## 1. The private fixture drive (Cloudflare R2)

- Bucket `totengine-cloud`, prefix `fixtures/puma/435aa32bb936a00a/`, objects
  `puma.tar.gz.part00` and `puma.tar.gz.part01` (concatenate, then `sha256sum` must give
  `435aa32bb936a00ade2236c8f865b5d4571f9ab0f5edd08ee0098fb748ef28a7`). Roughly 665 MB, about
  2 GiB free disk needed to restore.
- The archive holds `CIVTOT/` (the install: `civ2.bak` unpatched, `civ2.exe` ToTPP-patched,
  `TOTPP.ini`, `Original/`, `Scenario/`, saves) and `t14/bak.asm` (a 27 MB saved full listing of
  `civ2.bak`, greppable; `tools/disasm.py` does the same on demand).
- Restore with `tools/restore-private-fixtures.sh DEST` (it lives on the branch
  `setup/private-r2-restore`, see section 4). A cloud session whose environment has the
  proxy-injected `api.cloudflare.com` credential can also fetch the parts through the Cloudflare
  API (`accounts/<id>/r2/buckets/totengine-cloud/objects/<url-encoded key>`); a session with an
  `rclone` config or Wrangler can use those. Then `export CIVTOT_HOME=DEST/CIVTOT`.
- Probes need `pip install unicorn capstone` (only to regenerate evidence; building and testing
  never need them). The desktop feature does not link SDL2 in the cloud box: use
  `cargo check -p totui --features desktop`, never `cargo build --features desktop`.

## 2. Per-slice workflow (unchanged; see `AGENTS.md` for the rules)

Decode the native routine (`tools/disasm.py START LEN`) -> new probe `tools/<name>_check.py`
(1,000-2,000 contexts, vectors + JSON in `docs/evidence/`, **new file names, never overwrite
vectors**; subclass `steal_tech_check.Original` / `sabotage_check.Original` /
`poison_check.Original` for Diplomat missions) -> port to `crates/engine/src/<module>.rs` with
a replay test -> `tools/mutation_check.py` with >= 10 mutations, all killed -> both clients
(shared `totui::client`) with a client test -> evidence README, CHANGELOG, manual,
`docs/ui/coverage-matrix.md`, `AGENTS.md`, Makefile `py_compile` list. Editing
`crates/engine/src/{player,human,human/checkpoint,lib}.rs` or `crates/totui/src/client/mod.rs`
stales `docs/scenario-engine-baseline.json`: refresh its hashes, regenerate
`docs/evidence/scenario-inventory-v1.json` with `tools/scenario_inventory.py --compact --out
NEWFILE` (the tool refuses to overwrite). Finish with `cargo fmt --all`, `make clippy`,
`cargo check -p totui --features desktop`, and a full `make test` with `CIVTOT_HOME` set
(about 10 minutes; run it in the background and wait on its exit marker, do not edit sources
meanwhile). Commit, push to the session branch, open no PR and launch no review or tag.

## 3. Open tasks

Needs the owner's machine (cannot be done in the cloud box):
1. Desktop SDL2 build and real-input runs: `cargo test -p totui --features desktop`,
   `cargo build --features desktop`, the Linux Xvfb and Windows PowerShell input scripts
   (`docs/playable-clients.md`), for every step since v0.24.0 (Diplomat menus, Steal,
   Sabotage, Poison Water, Caravan, Pillage, Go To list, drag).
2. Live-game checks with the Wine oracle (`tools/oracle/README.md`, `docs/lessons.md` first):
   confirm one human Industrial Sabotage and one Poison Water in the real game against the
   engine's results; the native probes already cover the routine, this is a sanity run.
3. Owner acceptance of the new routes on both clients (no agent can give it): Diplomat family,
   Caravan/Help Wonder/trade route, Pillage, G list, map drag, treaty confirm dialogs, air
   units, sea transport (#563).

Doable in a cloud session once section 1 is restored (in this order of value):
1. **Incite a Revolt** `0x4a7596` (`engine::diplomat` mission 6): cost routine `0x4a4d03`,
   the city/unit transfer; leads in `AGENTS.md` step 28.
2. **Nuclear detonation** `0x540a13` / `0x540633` (also the missile's nuclear path in
   `engine::air`), then **Plant Nuclear** `0x4a7247` on top of it.
3. **Treaty-break consequences** `0x44af04(who, whom, third)` and the incident `0x4a411a`
   after a lost thief (counters and attitudes first; leads in `AGENTS.md` step 17), wired into
   Pillage, Paradrop, the Diplomat missions and the move/attack call sites.
4. The human Spy's lists: technology `0x53b26b`, improvements `0x40cf20`/`0x5590e8`/`0x559254`
   (today the clients take the random answer).
5. Second AI pillage block `0x515cf5`; Go To coarse-region fallback `0x48dd22`; the AI's use
   of the new orders; AI ferrying #114; Automate Settler; the city window's supply/demand
   lines `0x4c5fc4`/`0x4c6208`; the stale overlay follow-up line in `docs/evidence/README.md`
   near the Improvement overlays section.

## 4. Known gaps in the setup itself

- `tools/restore-private-fixtures.sh` and the restore section of `docs/environment.md` exist
  only on `origin/setup/private-r2-restore`, not on `main`; a session on any other branch
  cannot find them. Merge that branch, or cherry-pick `c935aae`, `4e84e66` and `d174d9c`.
- The fixture bundle is a snapshot: if the local install changes (new scenarios, a re-patched
  `civ2.exe`), upload a new archive under a new hash prefix and update the prefix and the
  `sha256` in the script, never overwrite the old objects.
