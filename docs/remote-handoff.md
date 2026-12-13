# Handoff for remote (cloud) sessions: fixtures, workflow and open tasks

Written 2026-12-13 at the end of the Diplomat-family sessions (steps 26-28 in `AGENTS.md`).
The checkout can hold the restore instructions and archive checksum. The install,
archive parts and credentials belong outside the checkout.

## 1. The private fixture drive (Cloudflare R2)

- Bucket `totengine-cloud`, prefix `fixtures/puma/435aa32bb936a00a/`, objects
  `puma.tar.gz.part00` and `puma.tar.gz.part01` (concatenate, then `sha256sum` must give
  `435aa32bb936a00ade2236c8f865b5d4571f9ab0f5edd08ee0098fb748ef28a7`). Cloudflare
  listed the parts at 251,658,240 and 186,968,092 bytes, respectively. Allow 3 GiB
  of free disk for downloads and staging.
- The archive holds `CIVTOT/` (the install: `civ2.bak` unpatched, `civ2.exe` ToTPP-patched,
  `TOTPP.ini`, `Original/`, `Scenario/`, saves) and `t14/bak.asm` (a 27 MB saved full listing of
  `civ2.bak`, greppable; `tools/disasm.py` does the same on demand).

### Restore with rclone

Use the `[totengine-r2]` Cloudflare S3 remote in the local rclone config, or inject
the config text through the environment secret `TOTENGINE_RCLONE_CONFIG`. It
needs the R2 S3 endpoint and S3 keys scoped to this bucket. Use Object Read for
a restore and Object Read & Write for a fixture refresh. See
[the rclone setup in the environment guide](environment.md#restoring-the-private-fixture-snapshot-in-codex-cloud).

```bash
export CIVTOT_HOME="$HOME/totengine-data/CIVTOT"
bash tools/restore-private-fixtures.sh "${CIVTOT_HOME%/CIVTOT}"
```

### Restore with the cloud credential proxy

The cloud environment described in this handoff injects a bearer credential
for `api.cloudflare.com`. Use the Cloudflare REST API through that proxy with
`curl`. This route needs neither rclone nor Wrangler. The rclone S3 remote
uses a different endpoint and separate access keys.
[Cloudflare R2 Get Object](https://developers.cloudflare.com/api/r2/objects/methods/get/)

Run from the checkout. The destination must be new. With more than one visible
Cloudflare account, supply the bucket's account ID through the private
environment as `CLOUDFLARE_ACCOUNT_ID`.

```bash
export CIVTOT_HOME="$HOME/totengine-data/CIVTOT"
(
    set -euo pipefail
    umask 077
    api=https://api.cloudflare.com/client/v4
    account=${CLOUDFLARE_ACCOUNT_ID:-}
    if [[ -z "$account" ]]; then
        account=$(curl -fsS "$api/accounts" | python3 -c '
import json, sys
response = json.load(sys.stdin)
accounts = response.get("result") or []
if not response.get("success") or len(accounts) != 1 or response.get("result_info", {}).get("total_count", 1) != 1:
    sys.exit("Set CLOUDFLARE_ACCOUNT_ID privately to the account that owns totengine-cloud.")
print(accounts[0]["id"])
')
    fi
    parts=$(mktemp -d)
    trap 'rm -rf -- "$parts"' EXIT
    object_root="$api/accounts/$account/r2/buckets/totengine-cloud/objects"
    for part in puma.tar.gz.part00 puma.tar.gz.part01; do
        curl -fsS --retry 3 "$object_root/fixtures/puma/435aa32bb936a00a/$part" \
            -o "$parts/$part"
    done
    bash tools/restore-private-fixtures.sh "${CIVTOT_HOME%/CIVTOT}" "$parts"
)
```

Mounting or transferring the two parts privately also works. Pass their containing
directory as the helper's second argument. Every route verifies the joined SHA-256
before extraction. For fixture smoke tests, run these after a successful restore.

```bash
bash tools/golden.sh check
python3 -m venv "$HOME/totengine-probes"
"$HOME/totengine-probes/bin/python" -m pip install unicorn capstone
"$HOME/totengine-probes/bin/python" tools/sabotage_check.py --count 50
```

The Python dependencies are for regenerating native evidence. To check SDL code
in a cloud box without the SDL2 library, use `cargo check -p totui --features desktop`.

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

### Owner-machine validation (2026-12-13)

- The local install has both executables, `TOTPP.ini`, both required content
  directories and 24 SAV files. A separate local snapshot was restored with
  rclone using a filesystem-backed test remote and again with local parts.
  The restored rclone tree and `t14/bak.asm` matched the local inputs byte for
  byte. All 27 goldens and the 50-case Sabotage smoke passed with the restored
  `CIVTOT_HOME`. See section 4 for the published R2 snapshot check.
- `make fmt clippy`, the full install-backed `make test` (637 Rust passed,
  14 ignored, 98 Python passed, 27 goldens), and
  `cargo test -p totui --features desktop` (141 passed, 12 ignored) passed.
  Test runs used loopback access and an optimized test profile after the
  restricted run refused the two browser test sockets. `cargo build --features desktop`
  and the Windows SDL cross-build linked successfully.
- The stock Linux Xvfb route passed with 227 trace entries and seven checkpoints.
  Additional XTest routes on private fixture copies opened Spy Options and completed
  Steal Technology, Industrial Sabotage and Poison Water Supply. The Caravan actions
  added 50 wonder shields or delivered a foreign trade route for 28 gold. The
  Pillage picker removed the selected Road from a tile with both Road and Irrigation.
  The G route founded Athena on seed 7, advanced ten turns, opened the city list,
  toggled All Players and issued a Shift-drag Go To that saved to `mapdrag.cth`.
  These targeted Linux runs used scratch drivers extending
  `tools/check_client_linux.py`.
- The Windows PowerShell route reached city inspection and saved the research
  and founding checkpoints. Its wait for the city window compared the new revision
  to a shadowed variable. The script now waits for the production label. Two
  reruns stopped at the initial foreground guard before input, so Windows work
  still needs a foreground session for the complete route and the newer orders.
- Both human Spy missions were exercised in the ToTPP-patched original on
  separate isolated Wine loads. The table compares the observed live changes
  with `WorldState::diplomat_mission` on the same initial input. It measures
  city fields only. The RNG streams and Spy escapes were outside this comparison.
  See [Sabotage probe](evidence/sabotage.json) and [Poison Water probe](evidence/poison.json)
  for broader unpatched-x86 coverage.

  | Mission | Before (size, food, shields) | Live ToTPP after | Engine after |
  | --- | --- | --- | --- |
  | Industrial Sabotage | 3, 4, 22 | 3, 4, 0 | 3, 4, 0 |
  | Poison Water Supply | 3, 4, 22 | 2, 4, 22 | 2, 4, 22 |

  Reproduce with a private copy of `Original/Ph_Auto2.SAV`. Change unstacked
  human unit slot 9 to type 47 (Spy) at (62,42), keeping civ 4. Clear the five
  improvement bytes of Babylon (city slot 3, civ 2) so Sabotage selects the
  shield box. The edited save had SHA-256
  `80a6d8481524ab966a41f387af365a9e92307aca17c6d56df7b3d3784b8af927`.
  Load the copy under Wine as described in [the oracle README](../tools/oracle/README.md)
  and [the rig lessons](lessons.md). Select slot 9, step west into Babylon,
  decline the emissary, then step west again to reach Spy Options. Pick one
  mission and reload the fixture before the other. The patched build's city
  table base is the little-endian address at `0x4a7707` minus 11. Read Babylon
  at base + 3 × 92, with size at +11 and food and shields at +28/+30.
  The owner install and captured images stay outside Git.

### Owner acceptance still open

Try the following by hand on both the desktop and browser clients using scratch
saves. Automated results above cover individual routes and city effects.

- Open the Diplomat and Spy menus from a step onto a foreign city. Try
  Establish Embassy, Investigate City, Steal Technology, Industrial Sabotage
  and Poison Water Supply. Exercise confirm and cancel in a treaty situation.
- Move a Caravan to an own city producing a wonder and choose Help Wonder.
  Move another to a foreign city to establish a trade route.
- Pillage an improvement, including confirming and cancelling a treaty prompt.
- Press G with a movable unit, toggle All Players and choose a destination.
  Test Shift-drag and hold-drag in Moving Units and ordinary clicks in Viewing.
- Try treaty confirms on attacks, air-unit orders and sea transport (#563).

Doable in a cloud session once section 1 is restored (in this order of value):
1. **Incite a Revolt** `0x4a7596` (`engine::diplomat` mission 6): palace distance `0x4a4d03`,
   the price and city/unit transfer; leads in `AGENTS.md` step 28.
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

## 4. Fixture maintenance and remaining setup checks

- The restore helper and environment instructions are on this handoff branch.
  The helper uses rclone for direct bucket downloads and also accepts local parts,
  including parts fetched with the credential proxy from section 1.
- The owner-machine rclone config has a `totengine-r2` Cloudflare S3 remote
  configured for the bucket's default jurisdiction. It was added with
  `env_auth = true` and needs bucket-scoped S3 credentials. To store keys in
  rclone locally, edit that remote with `rclone config`, set `env_auth` to
  false and enter the Access Key ID and Secret Access Key from the Cloudflare
  dashboard. The connected Cloudflare API listed both parts but lacked
  account-token management access.
- The published archive still needs a download, full hash check and byte
  comparison of its `CIVTOT/` tree against the owner install. The proxy commands
  in section 1 still need a run in the target cloud environment with its own
  injected credential.
- Only if the install differs, make a private archive containing `CIVTOT/` and
  `t14/bak.asm`. Split into the same two numbered parts, use the first 16 hex
  characters of the new archive's SHA-256 for its prefix, and upload with
  `rclone copy --immutable` to that new prefix. Download both uploaded parts
  again and verify the full SHA-256 before switching the script and section 1
  to the new digest and prefix. Keep every existing object.
