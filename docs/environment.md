# Reference environment & provisioning

What a fresh machine needs to continue this work, and the verified quirks of
the box the Tier-0 findings were made on. Operational oracle-rig details live
in [`tools/oracle/README.md`](../tools/oracle/README.md) — this file is about
*setting the machine up*, not driving the rig.

## The original game (required, not in the repo)

The engine is a recreation that reads the user's own ToT install; nothing from
it is ever committed (see `docs/feasibility.md` evidence rules).

- **Install**: Civilization II: Test of Time 1.1 + **ToTPP** at
  `/mnt/d/games/CIVTOT` (a mounted NTFS data drive on the reference box; on the
  WSL box of 2026-12 the install is a private directory named only by
  `CIVTOT_HOME`). **Multiplayer Gold Edition** is a second, separate
  installation named by `CIVMGE_HOME`; which builds exist, how they are told
  apart and what each can be used for is in [`editions.md`](editions.md).
- **Two executables in the install root:**
  - **`civ2.bak` = the original, unpatched ToT 1.1 executable** (no ToTPP;
    2,119,680 B, dated 1999-09-21). Use it for any question about what the
    *original* code does or imports. Its PE import table parses cleanly:
    ADVAPI32, AVIFIL32, COMCTL32, comdlg32, DDRAW, GDI32, KERNEL32,
    MSVFW32, USER32, WINMM, XDaemon.
  - **`civ2.exe` = the ToTPP-patched executable** (2,120,192 B). It is
    what the oracle rig runs: `civ2.bak` cannot run headless (CD-audio
    check, `docs/lessons.md`). Its import table does not parse under
    objdump, and its live `.text` carries ToTPP hooks into `TOTPP.dll`
    (`call 0x76c2xxxx` sites). Every VA in `docs/evidence/` is from this
    exe unless stated otherwise.
- **Wine prefix**: `~/.wine_civ2tot` (Wine 10.0 verified), with drive
  `d:` → `/mnt/d/games/CIVTOT`, i.e. the game sees itself as `D:\`.
- **Materials used by probes/tests** (all under the install):
  `World.mp`, `Battle.mp`, `Rules.txt`, `FallRome/` (classic macro events;
  `ROMFALL.scn`), `Midgard/` (ToTPP Lua; autosave `Oc_Auto.SAV`), and
  `Scenario/china/` (*Warring States*, heavy ToTPP Lua:
  `Warring States.scn`, `AnticChina.MP`, the 0x33 saves `deiQin.sav` /
  `deiYan.sav`).
- Tools take the install root from **`CIVTOT_HOME`** (never hard-coded in
  library code; the golden corpus self-skips when it is unset, so CI works
  without the game).

## Toolchain (reference box: Ubuntu Linux, **no sudo**)

| Piece | Where / how | Notes |
|---|---|---|
| Rust | rustup; `cargo` at `~/.cargo/bin/cargo` | `make` falls back to that path |
| Python | 3.14, **stdlib only** — `tools/totctl.py` has no pip deps | |
| gcc + libX11/libXtst dev headers | system | needed to build `tools/oracle/xtool` |
| **llvm-mingw** | `/home/diego/review-tmp/llvm-mingw` (from the tarball next to it); **not on PATH** — use its `bin/clang` by full path | needed to build `tools/oracle/winject.exe`; any recent llvm-mingw release works |
| Xvfb | system (`Xvfb :99`) | |
| Wine | 10.0 | prefix above |
| `gh` CLI | authed as `diegoami` | issues/milestones/releases |

No sudo is why nothing was `apt install`ed ad hoc: `xtool` exists because
xdotool couldn't be installed, pycdlib was unpacked from a wheel into scratch,
and llvm-mingw was downloaded as a tarball.

## Scratch space: `/home/diego/review-tmp`

### Native instruction probes (Unicorn)

The reference Python 3.14 session's Unicorn package is installed outside Git at
`/home/diego/review-tmp/opencode/unicorn-deps`. Use
`PYTHONPATH=/home/diego/review-tmp/opencode/unicorn-deps:tools` for native
instruction checks such as `tools/import_phase_check.py`. These map the private
unpatched `civ2.bak` into the emulator; they do not launch Wine or game windows.
Each probe declares its controlled inputs, stops and any replaced callees.
On another machine install Unicorn in a private environment and substitute its
package directory; original executables/resources still come from `CIVTOT_HOME`.

### Retained scratch material

Pre-created and approved for external access; **not part of the repo**. Ours:

- `llvm-mingw/` + `llvm-mingw.tar.xz` — the cross toolchain (see table above)
- `pylib/` + `pycdlib.whl` — pip-less install; `build_cd.py` needs
  `PYTHONPATH=/home/diego/review-tmp/pylib`
- `totcd.iso` — the fake-CD image `build_cd.py` produced (dead end for the
  classic exe's cdaudio check; kept as evidence, see oracle README)
- `oracle-runs/` — harvested oracle saves (ephemeral; reproduce with
  `turnloop.sh`)
- `t14/bak.asm` — the full Intel-syntax disassembly of `civ2.bak` that
  the static decodes (yields, corruption, production, `create_city`,
  huts) are read from; regenerate with
  `objdump -d -M intel $CIVTOT_HOME/civ2.bak > bak.asm`. Grep it by
  address (`^  432810:`); city-table fields appear as
  `[eax*4+0x5fd150+off]` after the `·23·4 = ·92` index arithmetic. The
  same directory holds the milestone drafts (`milestone-v0X0.md`) and
  release notes (`v0X0.md`).

The directory is **shared with unrelated projects** (hundreds of `harness-*` /
`guard-*` entries) — never wipe it blindly.

## GitHub access from agent sessions

- **Push:** the SSH agent is often unreachable from the session's shell, and
  plain pushes intermittently fail; push with
  `GIT_SSH_COMMAND="ssh -i $HOME/.ssh/id_ed25519 -o IdentitiesOnly=yes" git push origin main`
  in a short retry loop.
- **Permissions:** on the reference box the owner allowed `gh issue
  comment/create/close` and `gh release create` for agent sessions
  (`.claude/settings.local.json`, untracked via `.git/info/exclude`;
  granted 2026-11-04). Tag pushes are not allowed: tags are made by
  `gh release create … --target <sha>` (see `docs/milestone-review.md`).

## Binaries that are NOT in git (rebuild after cloning)

`.gitignore` excludes `tools/oracle/xtool` and `tools/oracle/winject*.exe`;
only sources are committed. Rebuild (commands also in the oracle README):

```sh
cd tools/oracle
gcc -O2 -o xtool xtool.c -lX11 /usr/lib/x86_64-linux-gnu/libXtst.so.6
/home/diego/review-tmp/llvm-mingw/bin/clang --target=x86_64-pc-windows-gnu \
    -O2 -o winject.exe winject.c -luser32
```

## Verified box quirks

- **Repo name vs checkout dir**: the GitHub repo is `diegoami/totengine`
  (renamed from `civtotre`; old URLs redirect), but the reference checkout is
  still `/home/diego/projects/civtotre`. Any tooling that assumes the checkout
  dir equals the repo name breaks — pass explicit working directories.
- **Git identity is configured** on the box (`Diego Amicabile
  <diego.amicabile@gmail.com>`); plain `git commit` works. Early commits
  carrying explicit `-c user.*` overrides did not need them.
- `pkill -f <pat>` with a literal matching string in the *same command line*
  kills your own shell — use `[p]at` bracket patterns (bit us repeatedly
  during oracle work).
- Oracle-rig behavioral quirks (launcher listbox needs **double-click**,
  X-level keys never reach the game's DirectDraw surface — use winject,
  no-WM focus handling, classic exe unusable headless) are in the oracle
  README, not here.

## Restoring the private fixture snapshot in Codex Cloud

The restore helper verifies the full archive SHA-256 and extracts the game
install and saved disassembly outside the checkout. Allow about 3 GiB and
choose a new destination directory.

If SSH is available on the setup machine, transfer `puma.tar.gz.part00` and
`puma.tar.gz.part01` to a private directory on that machine. From the
checkout, run:

```bash
bash tools/restore-private-fixtures.sh "$HOME/totengine-data" "$HOME/totengine-incoming"
```

`docs/private-artifacts.json` is the manifest of what the Drive holds (the ToT
snapshot and, separately, MGE), and `tools/restore_fixtures.py` restores from it:
`bash tools/cloud_setup.sh` for ToT alone (as before), `mge`, `references`,
`tools` (the OpenCiv2 binaries, their toolchain and the .NET SDK), `disc` (the
MGE disc image) or `all` (everything but `disc`). Every part and the joined
archive are verified before anything is extracted, a complete tree is reused,
and nothing on the Drive is overwritten or deleted.

To download through rclone, configure a Google Drive remote named
`totengine-drive` for the private fixture folder. Use a dedicated Google OAuth
client and the `drive.file` scope. The same OAuth client must be used to see
files originally uploaded with this scope.
[rclone Google Drive OAuth setup](https://rclone.org/drive/#making-your-own-client-id)

On the reference box the dedicated configuration is stored separately from the
regular rclone remotes (on the WSL box of 2026-12 the same `[totengine-drive]`
section sits in the default `~/.config/rclone/rclone.conf`, which works as
well). From the checkout, run:

```bash
RCLONE_CONFIG="$HOME/.config/rclone/totengine-drive.conf" \
    bash tools/restore-private-fixtures.sh "$HOME/totengine-data"
```

In Codex Cloud (or any cloud session), supply the fixture-only rclone
configuration through the setup secret `TOTENGINE_RCLONE_CONFIG` and run
`bash tools/cloud_setup.sh` (or tell the agent this is a cloud environment).
It installs rclone locally if needed, runs the restore helper, prepares the
probe venv and golden check, and writes `~/.config/totengine-cloud.env`. The
restore helper uses a temporary configuration with owner-only permissions. An
existing `totengine-drive` remote in rclone's default config also works. See [the fixture handoff](remote-handoff.md#1-the-private-fixture-drive-google-drive-through-rclone)
for the current archive ID and smoke tests.

Set the environment's persistent `CIVTOT_HOME` to the absolute path printed
by the helper. Run `bash tools/golden.sh check` with that variable set and
verify the adjacent `t14/bak.asm` is present. Remove the transferred archive
parts before publishing. In Codex Cloud, review **Who can use** and select
**Only me** before publishing the prepared filesystem. Start a fresh task
to verify that the fixtures and `CIVTOT_HOME` are available.
