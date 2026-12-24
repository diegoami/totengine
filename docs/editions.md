# Editions: Test of Time and Multiplayer Gold Edition

Owner direction, 2026-12-24: Test of Time stays the default edition; Multiplayer
Gold Edition (MGE) is an independently selectable research and compatibility
target. Issues: [D0 #789](https://github.com/diegoami/totengine/issues/789),
[D1 #790](https://github.com/diegoami/totengine/issues/790),
[D2 #791](https://github.com/diegoami/totengine/issues/791),
[D3 #792](https://github.com/diegoami/totengine/issues/792), under the
[OpenCiv2 plan #775](https://github.com/diegoami/totengine/issues/775).

Nothing here changes a rule, a save format or a client. Supporting MGE as a
research target does not by itself authorize MGE gameplay.

## The contract (D1)

| Variable | Means | Required for |
| --- | --- | --- |
| `CIVTOT_HOME` | The ToT installation: `civ2.bak` (original 1.1), `civ2.exe` (with the ToTPP loader), `TOTPP.ini`, the game-type and scenario directories | Every existing ToT tool, test and golden; unchanged |
| `CIVMGE_HOME` | The MGE installation (5.4.0f, Patch 3) | MGE research only |
| `TOTENGINE_DATA_DIR` | Where private material is restored (default `~/totengine-data`); holds `CIVTOT/`, `t14/`, `CIVMGE/`, `CIVMGE-disc/`, `references/`, `work/` | The bootstrap |
| `TOTENGINE_WORK_DIR` | Writable workspaces, one tree per edition (default `work/` under the data directory) | Research runs |
| `OPENCIV2_REFERENCE` | The owner's fork of the C/C++ reconstruction | Reading and running that reference |
| `OPENCIV2_CLEANROOM_REFERENCE` | The C# Cleanroom, at its pin | Reading its specifications and `--check-mge` |

Rules a tool follows, and `tools/install_inventory.py` enforces:

1. **Selection is explicit and per run.** A root comes from `--root`, then the
   edition's variable, then the data directory, then the directory beside the
   other edition's root. A request for MGE never uses ToT, and the reverse.
2. **A root is identified by content**, never by its name: `tools/install_inventory.py`
   reports each executable's size, SHA-256, PE facts and embedded version string,
   and names a build only when its whole-file hash is in the tool's table. A root
   holding the other edition, or both, is a mismatch and the tool exits non-zero.
3. **The absence of MGE changes nothing for ToT.** `make test` and the golden
   corpus read only `CIVTOT_HOME`.
4. **Installations are read-only.** `tools/edition_workspace.py` refuses a path
   inside an installation, a hard link, a link of its own into an installation,
   and a workspace whose Wine prefix a live process is using.
5. **Not interchangeable.** Original ToT (`civ2.bak`) is for analysis and native
   probes and cannot run headless (CD-audio check, `docs/lessons.md`). The
   ToTPP runtime is what the oracle rig runs. MGE is a different program.

## What is installed (D0)

Hashes are of whole files; the full values are in
[installations.json](evidence/editions/installations.json). Machine paths stay
off Git.

| Build | File | Bytes | SHA-256 | Says of itself | PE linked |
| --- | --- | --- | --- | --- | --- |
| ToT 1.1, unpatched | `civ2.bak` | 2,119,680 | `f9d20fc0…1fd14` | `1.1.0  Test of Time  07-Sep-99` at `0x5d1594` | 1999-09-21 |
| ToT 1.1 + ToTPP loader | `civ2.exe` | 2,120,192 | `dbbd24d8…1c00b4` | same string; imports `TOTPP.dll` | 1999-09-21 |
| MGE 5.4.0f, Patch 3 | `civ2.exe` | 2,489,344 | `fc8af192…f40c6b` | `5.4.0f Multiplayer 26-March-99` at `0x62806c`, `Patch 3` | 1999-04-08 |
| MGE editor, with Patch 3 | `Civ2Map.exe` | 2,487,296 | `32b0b137…3d31b` | `5.3.0f Multiplayer 1-February-99` | 1999-01-28 |
| MGE 5.2.5f, as on the disc | `civ2.exe` | 1,970,688 | `f5196e31…b04c40` | `5.2.5f Multiplayer 16-November-98` at `0x5b2dac` | 1998-11-16 |
| MGE editor, as on the disc | `Civ2Map.exe` | 2,449,408 | `ae941b36…c8f8b3` | `5.0.0 Multiplayer 2-November-98` | 1998-11-02 |

- The ToTPP `civ2.exe` differs from `civ2.bak` in 21 header bytes and 512 appended
  bytes; zero bytes differ inside the code. `TOTPP.dll` is version 0.18.4.0 and
  imports the Visual C++ 2015-2022 runtime (`MSVCP140.dll`, `VCRUNTIME140.dll`)
  and `lua.dll`.
- The patched MGE is the official "Patch Version 1.3" (`Readmev13.txt` names its
  internal version 5.4.0f). The patch replaced `civ2.exe`, `Civ2Map.exe`,
  `Game.txt`, `Labels.txt` and added interface sounds; `RULES.TXT` is the same file.
- **Against OpenCiv2 Cleanroom's target** (MGE 5.4.0f, patch 3): same version and
  patch level, eight of nine companion files byte-identical, 1,109 of 1,116 cited
  code addresses on instruction boundaries in our build (the disc build as a
  control: 272 of 976). Its `civ2.exe` hash (`edd3cead…`) is not ours; the cause is
  unknown. Details: [the evidence](evidence/README.md#installation-identity-test-of-time-and-multiplayer-gold-edition-789-776).

```sh
python3 tools/install_inventory.py --edition tot     # CIVTOT_HOME
python3 tools/install_inventory.py --edition mge     # CIVMGE_HOME
python3 tools/install_inventory.py --all --json
python3 tools/install_inventory.py --fingerprint FILE   # a table entry for a new build
```

## Runtime facts and limits

- **Not verified here: running MGE.** This session launched neither game. At the
  time another session owned the Wine and X resources for MGE (an OpenCiv2 build
  with the game), and this host has no `wine` command (only `wine64` and
  `wine32`), no `~/.wine_civ2tot` prefix, and display `:99` belongs to another
  project's rig. `CIVMGE_HOME` being present shows that the files are there,
  not that the game runs.
- Both games are 32-bit PE images: a runtime needs 32-bit Wine (or a WoW64
  build), a display, and for `civ2.bak` the ToT CD's audio tracks.
- The ToT oracle rig keeps its own conventions (`tools/oracle/README.md`). An MGE
  run gets its own prefix under its workspace and its own display number; never `:99`.
- No copy protection is bypassed by anything in this repository. `[NoCD]` in the
  owner's `TOTPP.ini` is the owner's existing configuration.

## Workspaces (D1)

```sh
python3 tools/edition_workspace.py create --edition mge --name smoke
python3 tools/edition_workspace.py copy-runtime --edition mge --name smoke   # a real copy, no links
python3 tools/edition_workspace.py env --edition mge --name smoke            # variables to source
python3 tools/edition_workspace.py guard --path DIR
```

`TOTENGINE_WORK_DIR/<edition>/` holds `config`, `saves`, `runs`, `wine`,
`captures`, `logs`, `tmp`, `evidence` and `cache`; a named run adds
`runs/<name>/`. `copy-runtime` records the installation's fingerprints before and
after in `working-copy.json` and fails if they moved.

## Private fixtures on the Drive (D2)

`docs/private-artifacts.json` is the manifest; `tools/restore_fixtures.py`
restores from it and verifies every part and the joined archive before anything
is extracted. Nothing on the Drive is ever overwritten or deleted.

```sh
bash tools/cloud_setup.sh              # ToT only, as it always did
bash tools/cloud_setup.sh mge          # MGE only
bash tools/cloud_setup.sh references   # both OpenCiv2 checkouts at their pins
bash tools/cloud_setup.sh tools        # OpenCiv2 binaries, their toolchain and the .NET SDK
bash tools/cloud_setup.sh disc         # the MGE disc image (about 600 MB; not in "all")
bash tools/cloud_setup.sh all          # tot, mge, references and tools
source "$HOME/.config/totengine-cloud.env"
```

| Artifact | Drive path | Digest | Restores |
| --- | --- | --- | --- |
| `tot-puma` (existing, untouched) | `fixtures/puma/72a11a0502c16c4b/` | `72a11a05…f263` | `CIVTOT/`, `t14/bak.asm` |
| `civmge` (new, 2026-12-24) | `fixtures/civmge/b2390c6e476f2253/` | `b2390c6e…850e` | `CIVMGE/` (Patch 3), `CIVMGE-disc/` (5.2.5f) |
| `patches` | `fixtures/patches/9baeb5c149c15c6c/` | `9baeb5c1…5c6c` | `patches/`: the official MGE 1.3 and ToT 1.1 patch installers |
| `openciv2-build` | `fixtures/openciv2-build/c6e4e58f59f8cb97/` | `c6e4e58f…cb97` | `openciv2-build/`: `OpenCiv2` and `civ2-unittest` built at the fork's pin |
| `openciv2-toolchain` | `fixtures/openciv2-toolchain/25c0b794515833e4/` | `25c0b794…33e4` | `openciv2-toolchain/`: wasi-sdk, wabt and four library sources |
| `dotnet-sdk` | `fixtures/dotnet-sdk/3cd03f96c95b9714/` | `3cd03f96…9714` | `dotnet/`: the .NET SDK 11.0.101 the Cleanroom pins |
| `mge-disc-image` | `fixtures/mge-disc-image/bdbec43eaf959dfa/` | `bdbec43e…8675` | `disc/`: the MGE disc image as downloaded |

`OpenCiv2` is 64-bit and needs SDL2 and glibc 2.38 or later (Ubuntu 24.04 or
newer); it started again after a restore from the Drive, on a machine where no
window could open. `civ2-unittest` is a 32-bit build and needs a 32-bit SDL2,
which few machines have. On an older machine build them from the fork with
`make HD_ART= OWN_ASSETS=`; the seeded toolchain spares the downloads. The
bootstrap copies the binaries into `build/` of an OpenCiv2 checkout only when it
created that checkout itself under the data directory; the owner's own checkout
is never written to.

The bootstrap is idempotent: a complete tree, a verified part and the probe venv
are reused. A failed download or a wrong digest leaves the data root as it was.
Credentials travel only as the `TOTENGINE_RCLONE_CONFIG` secret (the
`[totengine-drive]` section); the documentation never shows its value.
