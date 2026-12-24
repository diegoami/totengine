# OpenCiv2: pins, provenance and what it can be used for

Issue [#776](https://github.com/diegoami/totengine/issues/776) (C0), part of the
[plan #775](https://github.com/diegoami/totengine/issues/775). Owner direction,
2026-12-24: use OpenCiv2 systematically to avoid repeating research, keep ToT the
default edition, never substitute MGE mechanics for ToT's, and introduce no
second engine. Follows [docs/prior-art.md](prior-art.md); one conflict with it is
recorded below for the owner.

## Two projects with one name

| | openciv2 reconstruction | OpenCiv2 Cleanroom |
| --- | --- | --- |
| Repository | `openciv2/openciv2` (formerly `richardpenman/civ2`); the owner's fork is `diegoami/openciv2` | `PeterJohnson/openciv2-cleanroom` |
| Variable | `OPENCIV2_REFERENCE` | `OPENCIV2_CLEANROOM_REFERENCE` |
| Pin | `8b446f50abdfa7b9e2ec13af3c3176021e896b97` | `b7b57c01760528cb86d5df0bd1068bd4d31333c6` |
| What it is | The original MGE program decompiled once and turned by hand into portable C++ that builds and runs on Linux, macOS, Windows, browsers and Android | A C#/.NET 11 implementation written from 65 behavioural specifications, with Avalonia desktop UI |
| Origin of its game logic | Derived from the original executable | Authored from specifications; its own rule forbids consulting or deriving from reconstruction source |
| Licence | MIT, Copyright (c) 2026 Richard Penman | MIT, Copyright (c) 2026 Peter Johnson |
| Edition | MGE; its data layout is our build's (`data/image/data.bin` equals the `.data` of `civ2.exe` `fc8af192…` byte for byte) | MGE 5.4.0f patch 3; cites `civ2.exe` `edd3cead…`, which is our version but not our hash |

`tools/openciv2_reference.py` locates each, identifies it by remote and layout,
and reports a revision other than the pin without correcting it.

## Do they build and run? (2026-12-24, isolated copies, this machine)

**Reconstruction at `8b446f5`.** `make HD_ART= OWN_ASSETS=` builds in 59 s
(`build/OpenCiv2`, 6.3 MB) with gcc, make, Python and SDL2 only; it downloads
wasi-sdk 25.0 and wabt 1.0.41 and needs no game files. The recorded unit tests
need a 32-bit build: with a private 32-bit sysroot, **11,095 cases of 875
functions passed, 0 failed, 24 skipped** (4.8 s), and 24 of 24 source probes
passed. Not run: every Docker target, anything opening a window, the HD art, the
web, Windows and Android builds. The 32-bit build fails with this machine's gcc
15 (upstream builds on gcc 12).

**Cleanroom at `b7b57c01`.** With the pinned .NET SDK 11.0.101 installed
privately: restore 8.5 s, build 87 s with 0 warnings and 0 errors;
`OpenCiv2.Base.Tests` **4,060 tests: 4,049 succeeded, 0 failed, 11 skipped**
(9 min 40 s; the skips need native audio/video or Windows); the CLI runs. At
this pin the upstream's own `check_conformance.py` is red (a stale registry hash
for N01) and `test_m0.RegistryTests` has 5 failures and 2 errors. Not run: Lua,
SQLite, browser, desktop and Wine drivers.

**Both need nothing from ToT**, and ToTEngine builds and tests without either.

**On the fixture Drive** (owner, 2026-12-24), so a cloud machine need not
download them: the two binaries built above, the toolchain the reconstruction's
first `make` would download (wasi-sdk, wabt, four library sources) and the .NET
SDK 11.0.101. `bash tools/cloud_setup.sh tools` restores them and sets
`DOTNET_ROOT`; `all` includes them. `OpenCiv2` is 64-bit and needs SDL2 and
glibc 2.38 or later; `civ2-unittest` is 32-bit and needs a 32-bit SDL2. On an
older machine build them from the fork. Manifest:
[`private-artifacts.json`](private-artifacts.json).

## What each is good for

| Role | Reconstruction | Cleanroom |
| --- | --- | --- |
| 1. Behavioural specifications | No documents to speak of; the code is the specification, and it is MGE | **Strong.** 65 documents with production-contract scope, formulas and explicit gaps |
| 2. Readable reference implementation | Readable, but it *is* the original program's logic in C++ | Independent, typed, organized by specification |
| 3. Executable comparison target | **Strong.** Runs the original's logic natively, headless with a bot protocol | **Strong for headless mechanics.** CLI with JSON inspect/validate/diff |
| 4. Test vectors and methodology | A differential harness against the original under Wine (recorded scenarios, pixel and call-log comparison, a proxy DLL that pins seed and clock) | Conformance registry (57 fixtures, "authored contract/policy vectors"), first-difference conformance tooling, original-game probes |
| 5. Algorithmic research | An index into the original: names for functions, globals and fields, struct layouts | Independent derivations and stated uncertainties |
| 6. Eligible implementation material | Non-game parts only (see below) | Project-authored parts, with notices |

The crosswalk of the 65 specifications is
[openciv2-crosswalk.json](evidence/openciv2-crosswalk.json) (issue
[#777](https://github.com/diegoami/totengine/issues/777)): one row per specification with its subject,
the upstream paths, the ToTEngine modules, probes, evidence and owning issues, how a player can
reach it, and three classifications kept apart: what exists, how well it is checked, and whether
it is ToT-specific. Of the 65 rows, 8 are verified, 42 partial, 5 ported but unwired, 5 missing and
5 out of scope (networking). `tools/openciv2_crosswalk_check.py` checks every cited path and the ID
set. The mapping also found texts that lag behind the code: #793.

## Which ToT research stays applicable

Everything verified against `civ2.bak`. The first paired experiment
([comparison-method.md](comparison-method.md)) found the production-switch
routines identical in both originals apart from addresses, one record layout and
one boundary. That is evidence for those routines, not for the whole program:
every Cleanroom rule is an MGE rule until a ToT probe says otherwise. ToT-only
ground (multiple maps, 0x33 saves, Lua, the extended units and advances) is not
covered by either reference.

## Provenance and rights

"MIT at the top of the repository" does not mean every file carries the same
rights. Each file belongs to one class:

| Class | Examples | May ToTEngine read it? | Adapt (copy or translate) it? |
| --- | --- | --- | --- |
| Project-authored code and tools | Cleanroom `src/`, `tools/`, `tests/`; reconstruction `harness/`, `hook/`, `tools/`, `tests/` | Yes | Yes, with the MIT notice and the attribution record |
| Behavioural description of the original | Cleanroom `docs/algorithms/*.md`, including appendices that restate original procedures and instruction evidence | Yes, as a reference to verify against the original | Do not paste; re-derive from our own native evidence and cite the document |
| Reconstruction of the original program | Reconstruction `src/auto/`, `src/game/`, `src/data/`, `src/include/`, `re/` | Yes, as an index (names, addresses, layouts: facts) and as something to run | **No**: it is the game's code expression, and the MIT grant is not the rights holder's (owner, 2026-12-24) |
| Test vectors | Cleanroom `docs/conformance` (declared authored); reconstruction `harness/scripts` (recorded from the original) | Yes | Authored vectors, with notice. Recorded captures are the owner's copy of the original's output: keep them private and derive numbers only |
| Third-party code and fonts | `THIRD-PARTY.txt`, `THIRD_PARTY_NOTICES.txt` | Yes | Only under each upstream licence and notice: never the GPL Freeciv maps; LGPL parts stay out |
| Assets | `PeterJohnson/openciv2-assets`, `openciv2/openciv2-assets` (separate repositories) | No need | Not assessed; ToTEngine ships no assets |

## Decision procedure, per file

1. **Classify** the file into the table above from its path and header, not from the repository licence alone.
2. **Name the use**: reference (read, compare, run), re-derive, adapt, vendor, or exclude.
3. **Reference and re-derive need no notice**, only a citation with repository, revision and path; and no behavioural claim enters `docs/evidence/` until a ToT probe or observation supports it.
4. **Adapt** only project-authored material: keep the upstream notice in the file header, add an attribution record (below), and have the adaptation checked against the original as any other port would be.
5. **Vendor** third-party material only with its own notice and a compatible licence; record version and origin.
6. **Missing or doubtful rights make the file "unresolved"**: it is not used until the owner settles it. Nothing is imported on the strength of the repository licence alone.

Worked examples:

- **Eligible:** the reconstruction's `harness/compare.py` and `hook/` show how to make the original deterministic under Wine and compare runs. They are the authors' own work; a ToT harness may adapt them with the MIT notice and an attribution record.
- **Excluded by default:** the reconstruction's `src/auto/ai.cpp`. It is the original AI's logic in C++; ToTEngine's unit-AI kernels were ported from `civ2.bak` through native probes and stay that way.
- **Unresolved:** the Cleanroom's specification appendices that restate original procedures. They are prose under MIT describing MicroProse's program; read and verify, do not transcribe.

## Attribution record

Every adapted file adds one entry to the evidence that names it:

| Field | Content |
| --- | --- |
| Origin | Repository URL, revision, path |
| Licence and notice | The licence ID and the notice text kept in the header |
| Modifications | What changed, in one line |
| Validation source | The ToT probe, observation or test that checks the adapted behaviour |
| Class | From the table above |

## Conflicts with docs/prior-art.md, settled by the owner

**Decided (owner, 2026-12-24):** the project-authored, non-game parts of the reconstruction (`harness/`, `hook/`, `tools/`, `tests/`) may be adapted with the MIT
notice and the attribution record above. Its game code (`src/auto/`, `src/game/`, `src/data/`, `src/include/`, `re/`) stays a reference and an index only:
never copied or translated. The decision procedure still applies file by file; recorded captures and third-party parts are not covered by this.

1. The prior-art table lists `richardpenman/civ2` as "MIT: may we copy code? Yes,
   with attribution". That repository is now `openciv2/openciv2`, a
   reconstruction of the original program. Its MIT licence is the authors', not
   the game rights holder's. This document proposes: non-game parts may be
   adapted with notice; game code is a reference and an index only. The owner
   accepted this on 2026-12-24.
2. The Cleanroom is not in the prior-art table. Proposed row: MIT; behavioural
   reference, test methodology and project-authored tools adaptable with notice.

## Not done, and an incident

- Not settled: why the Cleanroom's `civ2.exe` hash differs from ours
  ([evidence](evidence/README.md#installation-identity-test-of-time-and-multiplayer-gold-edition-789-776)).
- Not run: either project's graphical, Wine, Docker or original-game routes.
- The helper session that ran the reconstruction's tests let two runs append
  124 bytes each to `smeds.log` inside the MGE installation (620 to 868 bytes):
  the game's own logger writes into the folder it is pointed at. The
  installation's executables, rules and data files were verified unchanged
  afterwards. To avoid it, run those tests with `--rules` pointing at a working
  copy, as `tools/edition_workspace.py copy-runtime` makes.
