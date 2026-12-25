# Handoff for remote (cloud) sessions: fixtures, workflow and open tasks

Written 2026-12-13 at the end of the Diplomat-family sessions (steps 26-28 in `AGENTS.md`).
The checkout can hold the restore instructions and archive checksum. The install,
archive parts and credentials belong outside the checkout.

## 0. Continuation on 2026-12-24: two editions, the manifest, the bootstrap, OpenCiv2

Written at the end of the infrastructure session for issues
[#775](https://github.com/diegoami/totengine/issues/775),
[#776](https://github.com/diegoami/totengine/issues/776) and
[#789](https://github.com/diegoami/totengine/issues/789)–[#792](https://github.com/diegoami/totengine/issues/792).
A later session needs nothing from that conversation.

**Where things stand**

- `v0.30.0` is released at `ae28cb8a` (2026-12-24). No candidate is frozen. This
  work is research infrastructure, merged to `main` by
  [PR #794](https://github.com/diegoami/totengine/pull/794) at `9a5aaea4`:
  no rule, save format, checkpoint or client changed, and nothing is tagged.
- **Editions.** ToT stays the default. MGE is a separate research target named by
  `CIVMGE_HOME`. Builds found, their hashes, what each can be used for and the
  runtime limits: [`editions.md`](editions.md). Open: why the Cleanroom's
  `civ2.exe` hash differs from ours.
- **OpenCiv2 is two projects**: the owner's fork of the C/C++ reconstruction
  (`OPENCIV2_REFERENCE`, `diegoami/openciv2` at `8b446f50…`) and the C# Cleanroom
  built from 65 specifications (`OPENCIV2_CLEANROOM_REFERENCE`,
  `PeterJohnson/openciv2-cleanroom` at `b7b57c01…`). Both build and pass their
  tests here. Pins, provenance, a per-file reuse procedure and one owner
  question: [`openciv2-reuse.md`](openciv2-reuse.md). The crosswalk of the 65
  specifications: [`evidence/openciv2-crosswalk.json`](evidence/openciv2-crosswalk.json)
  (#777), checked by `tools/openciv2_crosswalk_check.py`. Of the 65 rows: 8
  verified, 42 partial, 5 ported and unwired, 5 missing, 5 not applicable
  (networking). Ten families rest on a paired
  MGE/ToT observation (`evidence/editions/editions-matrix.json`); every other "shared" label is
  static reading and still needs one.
- **What carries over:** every ToT finding verified against `civ2.bak`. The
  Cleanroom's rules are MGE rules until a ToT probe says otherwise. Paired cases, the matrix and what
  differs: [`comparison-method.md`](comparison-method.md).
- **Drive.** The manifest is [`private-artifacts.json`](private-artifacts.json):
  the ToT snapshot `puma` (unchanged); MGE, separately, at
  `fixtures/civmge/b2390c6e476f2253/`; the official patch installers; the built
  OpenCiv2 binaries, their toolchain and the .NET SDK 11.0.101; and the MGE disc
  image. The directory `f7ce85c94601e9e7` beside the MGE one is a superseded
  first packing; nothing on the Drive is ever deleted. `OpenCiv2` needs SDL2 and
  glibc 2.38 or later; `civ2-unittest` is 32-bit and needs a 32-bit SDL2.

**Setup in a cloud session**

```bash
bash tools/cloud_setup.sh all            # tot, mge, references, tools (OpenCiv2 binaries and the .NET SDK)
bash tools/cloud_setup.sh disc           # only if needed: the MGE disc image, about 600 MB
source "$HOME/.config/totengine-cloud.env"
```

Verified 2026-12-24 in an empty home with only the `TOTENGINE_RCLONE_CONFIG`
secret: both artifacts downloaded, every part and archive digest checked, the
two ToT and three MGE executables identified, the probe venv built, the
Cleanroom cloned at its pin, the ToT golden check passed. A second `all` run
reused everything and took 104 seconds.

**Verify**

```bash
python3 tools/install_inventory.py --all
python3 tools/openciv2_reference.py                         # both at their pins
python3 tools/restore_fixtures.py verify --editions tot,mge,tools
bash tools/golden.sh check
CIVMGE_HOME=... python3 tools/openciv2_reference.py --check-mge "$CIVMGE_HOME"
python3 tools/edition_switch_check.py --check docs/evidence/editions/production-switch.json
python3 -m unittest discover -s tools -p 'test_*.py'
make fmt clippy && make test
```

**Local only, not reproducible from the Drive:** running either original game
(needs a 32-bit Wine, a display, and for `civ2.bak` the ToT CD's audio tracks);
the ToT oracle rig's binaries (`xtool`, `winject.exe`, llvm-mingw); Windows
clients. On the 2026-12 WSL box another session held the Wine and X resources,
so no MGE run was made: files being present shows restoration, not execution.

**Tracks N to Q are finished (2026-12-24).** What they established, how far each kernel is from play, and the proposed next wave:
[`tracks/openciv2-wave-report.md`](tracks/openciv2-wave-report.md). The table below is the plan they started from.

**Recommended parallel tracks.** The briefs are in `docs/tracks/` (letters N to Q, since A to M
are taken), with the orchestrator prompt in `docs/tracks/README.md`.

| Track | Brief | Work |
| --- | --- | --- |
| N. Gameplay and clients | `N-gameplay-clients.md` | #793's text fixes, then one bounded client package |
| O. OpenCiv2 rules verified on ToT, then adapted | `O-openciv2-adaptation.md` | The crosswalk's ranked non-AI, non-scenario rules: W05 first (#780) |
| P. MGE against ToT, rule by rule | `P-edition-differential.md` | The cases of `docs/comparison-method.md` and the compatibility matrix (#778, #779) |
| Q. What only Test of Time has | `Q-tot-specific.md` | A design note, the map-link transit kernel, event semantics (#22, #183, #16) |

**Files more than one track will want** (coordinate; additive conflicts are
merged by the orchestrator, a conflict inside a kernel means the tracks
overlapped): `AGENTS.md`, `CHANGELOG.md`, `Makefile` (its two lists),
`docs/evidence/README.md`, this file, `docs/private-artifacts.json`,
`docs/evidence/openciv2-crosswalk.json`, `docs/scenario-engine-baseline.json`.

**Owner decisions of 2026-12-24**

1. The C/C++ reconstruction's own tools (`harness/`, `hook/`, `tools/`, `tests/`) may be adapted with notice; its game code stays a reference and an
   index only ([`openciv2-reuse.md`](openciv2-reuse.md)).
2. The Cleanroom's author is not asked about the reference `civ2.exe`.
3. Ordinary steps follow the original (#803, track R); the original unit AI is wired in as a policy of its own and may see the whole world
   ([decision 0010](decisions/0010-unit-ai-wiring.md)).

## 1. The private fixture drive (Google Drive through rclone)

- Google Drive folder `ToTEngine-fixtures/fixtures/puma/72a11a0502c16c4b/`.
  The two files are `puma.tar.gz.part00` (262,144,000 bytes) and
  `puma.tar.gz.part01` (188,860,948 bytes). Joined SHA-256
  is `72a11a0502c16c4b49c7f63d6cc6eaa607b5ee88ea778701d39cd359f667f263`.
  Allow 3 GiB of free disk for downloads and staging.
- The archive holds `CIVTOT/` with both executables, `TOTPP.ini`, `Original/`,
  `Scenario/` and saves, plus `t14/bak.asm` with the full unpatched disassembly.
- The dedicated rclone remote is named `totengine-drive` and uses Google Drive
  with the `drive.file` scope. Reuse its dedicated OAuth client and the account
  that owns the folder. [rclone Google Drive setup](https://rclone.org/drive/#making-your-own-client-id)

For Claude Code on the web, edit your personal cloud environment and open
**Environment variables**. Enter one quoted, multiline `.env` value using
the full contents of the fixture-only rclone config. On the owner machine
that file is `~/.config/rclone/totengine-drive.conf`.

```dotenv
TOTENGINE_RCLONE_CONFIG='<entire contents of the rclone config, including newlines>'
```

The value contains the Drive OAuth client and refresh token. Keep it in the
personal environment editor. Claude's **Network secrets** are for proxy-injected
request headers, while rclone reads this value inside the session to manage
OAuth. Start a new session with the edited environment.
[Claude Code environment variables](https://code.claude.com/docs/en/cloud-environments#set-environment-variables)

In a cloud session, just tell the agent **this is a cloud environment** (or
run the one-command bootstrap yourself once the environment variables are
loaded):

```bash
bash tools/cloud_setup.sh
source "$HOME/.config/totengine-cloud.env"
```

`tools/cloud_setup.sh` is idempotent: it restores the private fixtures through
`tools/restore-private-fixtures.sh` (verified SHA-256), installs rclone into
`~/.local/bin` if missing, creates `~/.config/totengine-cloud.env`, prepares
`$HOME/totengine-probes` with `unicorn` and `capstone`, and runs the golden
smoke check. The manual fallback is below.

Install rclone if needed. Run the restore after the cloud session starts, since
its environment variables are loaded after the environment setup script. Start
from `main` and choose a new destination outside the checkout.
[Claude Code setup script timing](https://code.claude.com/docs/en/cloud-environments#script-requirements)

```bash
bash tools/restore-private-fixtures.sh "$HOME/totengine-data" &&
    export CIVTOT_HOME="$HOME/totengine-data/CIVTOT"
bash tools/golden.sh check
python3 -m venv "$HOME/totengine-probes"
"$HOME/totengine-probes/bin/python" -m pip install unicorn capstone
"$HOME/totengine-probes/bin/python" tools/sabotage_check.py --count 50
```

If `totengine-drive` is already configured, the same restore command uses the
local configuration. Set `RCLONE_CONFIG` to the path of a separate fixture-only
configuration when working on the owner machine. Transferred parts can also be
restored offline by passing their containing directory as the second argument.
Every route verifies the
joined SHA-256 before extraction. Python dependencies are for regenerating
native evidence. To check SDL code in a cloud box without SDL2, use
`cargo check -p totui --features desktop`.

- 2026-12-17, WSL box without `/mnt/d` and without the fixture archive: the
  fixture folder was reachable through the `rt3drive` remote of the Windows
  rclone config (`/mnt/c/Users/diego/AppData/Roaming/rclone/rclone.conf`), so a
  `[totengine-drive]` copy of that section now lives at
  `~/.config/rclone/totengine-drive.conf` and the restore ran with
  `RCLONE_CONFIG` pointed at it, into `~/totengine-data`
  (`CIVTOT_HOME=~/totengine-data/CIVTOT`, `~/totengine-data/t14/bak.asm`).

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
  `CIVTOT_HOME`.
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
1. ~~Incite a Revolt~~ ported (`AGENTS.md` step 29); capture dispatcher `0x53c765`: first part
   (to `0x53d2ee`) ported (step 35); next the rest after `0x53d2ee` (from `0x53d2ee` on:
   the city-value test, technology plunder, civ elimination, notices; its parts `0x53d2ee`..`0x53dee9` (step 48) `0x53dee9`..`0x53e6db` (the notices, step 49) and `0x53e6db`..`0x53e8b5` (technology and units, step 50) `0x53e8b5`..`0x53ed5f` (production, step 51) and `0x53ed5f`..`0x53f5db` (partisans and marks, step 52) are ported: the whole dispatcher is checked natively; **partisans (step 53), the human captor's production (step 54) and Incite's transfer (step 55) are wired** (`raise_partisans`, `captured_production`, `capture_for_incite`; engine policy for `0x48bb52`), the rest is **unwired** (per-type counts, captor word, the notices); **the civil war's caller is started** (step 57, `run_civil_war`),
   `engine::capture_effects`, probes can enter mid-routine with a fabricated frame); the civil war
   `0x53b99f` is ported whole (step 47, `engine::civil_war::civil_war`; its helpers `0x53b6ba` and
   `0x53b87a` in step 40) but nothing calls it yet, and the engine needs a way to host a new civ.
2. ~~Nuclear detonation `0x540a13` and Plant Nuclear `0x4a7247`~~ ported (`AGENTS.md` step 30)
   and ~~the missile's nuclear path in the move routine `0x54e6e8`~~ (step 37); open there: the
   byte `0x5f68f8[civ][victim]` and the interception message.
3. ~~Treaty-break consequences `0x44af04`~~ ported (`AGENTS.md` step 32) with the loss incident
   `0x4a411a` (step 31); ~~the cascade `0x44ab7d`~~ ported (step 38); ~~the alliance cascade `0x454cc7`/`0x454917`~~ ported (step 39).
   All callers are wired: `0x5490e9` is Pillage's command (wired with Pillage), the battle's
   treaty break is its MAKEAGGRESSION `0x5424cc` (`treatymove::step_treaty` for a human's attack;
   AI attacks ignore treaties, engine policy), ~~Paradrop and the capture path~~, ~~the move's and the events' MAKEAGGRESSION `0x53acd2`~~.
4. The human Spy's lists: ~~technology `0x53b26b`~~ ported (`AGENTS.md` step 33); ~~Industrial Sabotage's improvement
   list `0x4a69b4`~~ ported (`AGENTS.md` step 34); the computer's pick ported too (step 36, also used by the conquest's technology plunder `0x53e702`).
5. ~~Second AI pillage block `0x515cf5`~~ ported (step 59); ~~Go To coarse-region fallback `0x48dd22`~~ ported (`AGENTS.md` step 58); the AI's use
   of the new orders; AI ferrying #114; Automate Settler; the city window's supply/demand
   lines `0x4c5fc4`/`0x4c6208`; the stale overlay follow-up line in `docs/evidence/README.md`
   near the Improvement overlays section.

### Remaining ports: measured sizes and prerequisites (2026-12-16)

Read from the unpatched `civ2.bak` (instruction counts from `tools/disasm.py`); none of these is a
single-sitting slice. In rising order of cost:

1. ~~**Second AI pillage block**~~ **PORTED (`AGENTS.md` step 59, `WorldState::ai_pillage_block_2`)**: the
   crafted-frame technique worked (nine locals); the earlier note of its conditions misread two of them (the
   gate is the movement *allowance*, and the tile test is the owner then `& 0x4c`/`& 0x5c`; the evidence README
   section has the exact logic).
2. ~~**Go To fallback** `0x48dd22`~~ **PORTED (`AGENTS.md` step 58, `engine::region`)** with the region builder
   `0x523e40` (the writers the earlier note listed, `0x56e46e`/`0x56f5fa`/`0x56f97d`, only set the pointers (allocate, select per map, free);
   the contents come from the builder, which two routines at the start of the executable call,
   `0x4037a5` (at `0x404c15`) and `0x405cf6` (at `0x405e60`), each right after `0x494515` and before
   `0x40328f`; what those routines are (new game, load, scenario start) is not identified; the loader `0x45ffa1`/`0x46168e` reads and writes the maps as the `2 * ceil(w/4) *
   ceil(h/4)` block before the landmass table). Wired into the human's Go To through
   `RegionCache::lazy` (built on a walk's first need). Left open: identifying those two routines, and
   whether the saved block is ever read instead of rebuilt (the engine builds it).
3. **Civil war** `0x53b99f` (868 instructions; leads in `AGENTS.md` step 40) needs the new-civ
   initializer **`0x488499(civ)`** (1,605 instructions) and the NOSCHISM gate `0x4d38ef` (a
   scan of the event list at `[0x5f53b0 + 0x698]`; ported as `engine::no_schism`, not wired, #799). **`0x488499` is the
   game's whole "set a civ up" routine, not only a record reset**; read on 2026-12-16 (not run), it
   has three parts, each its own slice with its own probe:
   - **A. `0x488499`..`0x489235`, state only: PORTED (step 41, `engine::new_civ`).** Kept for the
     record (starting stop for a probe: `0x489235`, which also holds the alive test that begins B). A network game
     (`[0x607652] >= 3`, `[0x65b857] == 0`) sends message `0x67` and waits (UI: stub). Then, for civ
     `c`: gold `0x5f68aa` 0, words `0x5f68b0` 0 and `0x5f68b6` = max(turn, 10), bytes `0x5f68b8`/`ba`
     0, government `0x5f68bd` 1, `0x5f68bc`/`bb` 4, word `0x5f68c4` 0, bytes `0x5f68c6`/`c7` 0, word
     `0x5f7370` 0, ten bytes `0x5f7391..` 0 then the bytes at `+0`, `+1`, `+3`, `+6` set to 1, word
     `0x5f739c` 0; the counter tables `0x5f68f0`/`0x5f68f8` zeroed in both directions; the attitudes
     `0x5f68e8` of `c` (100 for the barbarians; else a computer partner `10 + rand() % 80`, a human
     partner `clamp(10 + rand() % 80 + 5 * difficulty, 10, 75)`, both directions); the 256 landmass
     counters `0x5f7270` set to 5 and the city counts words `0x5f690e..0x5f691a` zeroed; bytes
     `0x5f68bf..c2` 0; the stamps `0x5f7380[c][0..7] = 0xffff`; 100 bytes `0x5f691c`.. set to `0xff` with
     the matching `0x6076d2` bytes masked; the treaty words `0x5f68c8` of `c` zeroed both ways; 13
     bytes `0x5f6900..` 0; **after turn 0** a loop over the 99 advances grants some of them to `c`
     through `0x49dedf(c, i, ...)` (conditions: the discoverer byte `0x60766e + i` against the human
     mask, the knowers mask `0x6076d2 + i` and its count `0x566a96`, a roll `rand() % (difficulty + 1)`
     and the filter `0x4a2098`; the exact reading is in the disassembly, not settled here), with the
     civ's alive bit `0x60765a` cleared around the loop and restored after; three per-type arrays
     `0x5f6980`/`0x5f69d0`/`0x5f6a20` (80 bytes each) zeroed; civ 0 returns here (answer 1). The
     leader choice follows (21 leaders at `0x606f4b`, stride 5, among the unused ones, with
     `rand()` draws; at turn 0 the preset `0x5d5718`), writing `0x5f68ae`, `0x5f7390` and the flag
     bits `0x5f68a0 & ~0x200` / `| 0x200`.
   - **B. `0x489235`..`0x4896e6`, the start-position search: PORTED (step 42,
     `engine::new_civ::start_search`), and its map helpers are ported too (step 43, `engine::site`:
     `0x5703be`, `0x5701d1`, `0x57012c`, `0x57093f`, `0x570599`, `0x5706e4`, `0x42fffc` and the accessor
     under them; `SiteMap` implements `StartHelpers`). Only the map selector `0x56e2c3` (big side effects,
     the engine has one map) is left unported.** Kept for the record: up to 2,000 random positions on the
     map (wrap and `[0x607638] & 0x8000` variants) tested with `0x5703be`, `0x5701d1`, `0x57012c`,
     `0x57093f`, `0x570599`, `0x5706e4`, `0x4030f0` and the nearest-city distance `0x42fffc`/`0x566dad`.
   - **C. `0x4896e6`..end, placing the civ: PORTED (step 44, `engine::new_civ::finish_civ`)** with the
     starting units `0x56a1c0`, the unit deletion `0x56a8c2`, `0x49ed55`, the palette routines
     `0x48c7e0`/`0x48c820`/`0x58bc6d` and the tile sweep `0x571972`/`0x5711c9`/`0x5719c8` recorded, not run.
     Unit creation `0x56a1c0` (step 45) and placement `0x569856` (step 46, `engine::unit_place`) are ported; what is
     left under them is the stack integrity check `0x568860` (ported, step 61, `engine::stack_integrity`, not wired); the refresh `0x41f704` is ported
     (step 56, `engine::refresh`, not wired), then `0x49ed55`, the palette routines and the tile sweep `0x5711c9` (the Incite transfer's
     21-tile reveal is the engine's version of it).
   A, B (with its helpers) and C are done; what is left under `0x488499` are the recorded callees. The war itself (`0x53b99f`) is ported (step 47, `engine::civil_war::civil_war`), with the gate `0x4d38ef`, the knowledge mark `0x42fa90`, the tile claim/reveal and the Palace placement `0x4300af` recorded; nothing calls it until the capture dispatcher (next item) does.
4. **Capture dispatcher after `0x53d2ee`** (about 2,480 instructions up to `0x53f5eb`): technology
   plunder, civ elimination, the city's buildings, the units and the notices; modes 1 and 2 need their
   own probe before the engine's policy can be called faithful.
5. **AI ferrying (#114)** and **Automate Settler**: AI behaviour, behind the owner's AI gate except
   where an existing-policy tool needs them. **Assessment, 2026-12-17 (read from the unpatched
   `civ2.bak`, nothing ported): both live inside the unit AI and neither is one slice.**
   - **Where.** The unit AI `0x50ee31` is 12,646 instructions (`0x50ee31`..`0x51b2be`). It is entered from
     one place, the 97-instruction active-unit dispatcher `0x51b2bf` (the call is at `0x51b3a1`), which
     `0x51b414` (224 instructions; callers `0x47433c`, `0x474f3c`, `0x4759e5`, `0x5633e5`, `0x56464e`) and
     `0x473127` call. It reads about forty frame locals that its first thousands of instructions set (the
     second pillage block needed nine of them), so a port is a series of blocks entered with a crafted
     frame, as steps 48-52 and `tools/ai_pillage2_check.py` do, and each block's first job is to decode
     the locals it reads. `engine::ai::BuiltInAi` is a different AI with none of those locals: every such
     port stays an unwired kernel until the owner opens the AI gate.
   - **Ferrying.** The transport section of the unit AI is `0x512a00`..`0x515af3` (3,264 instructions). It
     holds every use of the port search `0x4358f8` (call sites `0x512b0e`, `0x5135aa`, `0x514512`,
     `0x514867`, `0x51518a`, `0x515652`; the routine is the nearest-city-touching-this-water search the
     alliance cascade uses, step 39), of the city filters `0x435ca5` (`0x512ae6`, `0x5144ea`, `0x51483f`,
     `0x515119`, `0x51562a`) and `0x435b65` (`0x514cb8`, `0x51513e`, `0x51589d`, `0x515a95`); what those
     two filters test was not read. The notes to the AI `0x4796d0` are called 18 times in the whole unit AI. After it come the second pillage block
     (ported: step 59) and a role-9 loop (`0x515d07`..). Outside the unit AI: the production selector
     `0x47e26b` (8,020 instructions) decides when to build transports (two calls to `0x4358f8`), and the
     mission table around `0x5f6a..` is read by `0x505df1` (4,142 instructions, 14 references; it also
     writes orders `0x10` at `0x506dfd`/`0x5096c8`), the unit AI (6) and `0x525db4` (3).
   - **Automate Settler.** The unit AI writes, between `0x516a4b` and `0x518337` (where the settler
     terrain-job section is taken to lie: not read through), the
     orders `0x08` (`0x516a4b`), `0x0b` (`0x516fbe`) and `0x05` six times (`0x5176fc`, `0x5177d1`,
     `0x517c12`, `0x517e60`, `0x518029`, `0x518337`), and calls `0x5707a6` three times (`0x517521`,
     `0x5176a0`, `0x517b1b`). The human command that turns automation on is **`0x549c81`** (ported, step 63: it sets
     bit `0x8000` of the unit record's word `+6`, and the human's unit loop `0x473127` runs the unit AI for such a unit). The dispatcher `0x51b2bf` is the only caller of the unit AI.
   - **Size (an estimate).** Ferrying is about 3,300 instructions plus its helpers; the settler section is about
     1,500 more, and the locals they share are the same. Expect eight to fifteen frame-entered blocks
     for ferrying and four to eight for Automate Settler, each a slice of this repository's usual size
     (2,000 native contexts, a replay, at least ten breakages). Suggested order: decode the unit AI's
     prologue locals once (what `[ebp-0x84]`, `-0xd0`, `-0xe4`, `-0xfc`, `-0x104`, `-0x128`, `-0x134`,
     `-0x168`, `-0x174`, `-0x178` and `-0x180` are), then the blocks at the call sites above, smallest
     first.

### The unit AI's prologue, `0x50ee31`..`0x50f716` (parts A and B ported and probed 2026-12-17)

561 instructions, small callees only (`0x505756`, `0x5701fc`, `0x56b307`, `0x447160`, `0x57054f`, `0x57024c`,
`0x42fffc`, `0x568f99`, `0x505b1f`, all under 75 instructions), and a finite set of exits to the shared tail
`0x51b2xx`; after it the type-specific blocks begin at `0x50f716`. The frame is `ebp-0x1a0` bytes. **What the
locals are** (the names this repository uses for the blocks ported so far are marked):

| local | value | set at |
|---|---|---|
| `-0x168` | the active unit's slot, word `0x60764e` | `0x50eec0` |
| `-0x180` | the unit's owner, byte `+9`; **0 (barbarians) calls `0x509a51` and returns** | `0x50eede` |
| orders | byte `+0x11` in 4..=9 or `0xb` returns at once (a job or an order in progress) | `0x50ef01` |
| `-0xd0`, `-0xe4`, `-0x10c` | the unit's x, y and map (words `+0`, `+2`, `+4`); off the map: `0x5692f7(unit)` and return | `0x50ef53` |
| `-0x104` | the unit's **type id** (byte `+8`); the second pillage block's "role" 9 is Partisans | `0x50ef98` |
| `-0xc4` | the answer direction, initially 8 (none) | `0x50efb0` |
| `-0x158` | `0x56b307(x, y, civ)`, the zone-of-control test; later forced to 1 | `0x50f006` |
| `-0x84`, `-0x178` | the nearest city of **any** civ `0x42fffc(x, y, -1, -1, -1)` and its distance (the global word `0x5e6f70`) | `0x50f028` |
| `-0x100` | `0x5701fc(city x, y, map)` for that city (a landmass-like value), else -1 | `0x50f08e` |
| `-0x3c`, `-0x38`, `-0x54` | the same for the unit's **own** civ: nearest city, its distance, its `0x5701fc` | `0x50f0b2`..`0x50f104` |
| `-0x7c`, `-0xfc`, `-0xb8` | the tile's terrain `0x5700ff`, its landmass `0x5701d1`, and (flags `& 0x42 == 0x40`) a fortress without a city | `0x50f11b`..`0x50f188` |
| unit flag `0x200` | cleared for a non-human civ when the own city is more than 8 away or on another landmass | `0x50f18b` |
| `-0xe0`, `-0x9c`, `-0x144`, `-0xf4` | `0x505756(unit)`, the type's flag dword `0x5f4704`, its domain `0x5f4709`, `0x5f7270[civ][landmass]` | `0x50f1e7`..`0x50f263` |
| `-0x128`, `-0x158`, `[0x6673f4]` | "busy": a land unit of role <= 5 that is next to a foreign city (distance 1, not its own), the tile of that city free of units (`0x57054f < 0`) and no treaty bits `0xe` towards its owner: orders become `0xff`, `-0x158` = 1, the global = that owner | `0x50f377`..`0x50f495` |
| `-0xd4` | the unit's health class: 0 whole, 1 damaged (`+0x0c`), 2 under a quarter of the type's hit points left, 3 under half | `0x50f498`..`0x50f533` |
| `-0x1c` | 1 and exit `0x51b2ab` when a type with a hold has no movement left (`0x568f99`) | `0x50f536` |
| `-0xec`, `-0x74` | for a damaged unit: `0x57024c` (the tile's owner) and whether a peace-treaty owner's reputation margin is under 6 | `0x50f583`..`0x50f65d` |
| exits | a damaged unit in a city (`-0x178 == 0`): `-0x8c = -0x44 = 1`, then `0x512067` (healing); at distance 1 and the own city, `0x505b1f(unit, 100, city x, y)` | `0x50f65d`..`0x50f716` |

So the frame the ported blocks read is built here: the second pillage block's `city`, `distance`, `landmass`,
`busy`, and `unit_type` are `-0x84`, `-0x178`, `-0xfc`, `-0x128` and `-0x104`. **Done:** part A (`0x50ee31`..`0x50f377`, `engine::unit_ai::unit_ai_prologue`) and part B (`0x50f377`..`0x50f716`,
`unit_ai_part_b`), both unwired. Parts C (`0x50f716`..`0x50f88e`), D (`0x50f88e`..`0x50fa48`), E
(`0x50fa48`..`0x50fc6d`) and F (`0x50fc6d`..`0x50fd77`) are ported too (steps 67, 68, 73, 74), and the dispatch's
first branch target, **the missile launch `0x50cdf5`** (step 75, `engine::ai_missile`), and the **role-6 section**
(step 76, `engine::ai_diplomat`) and the **role-7 land logic** (step 77, `engine::ai_caravan`). The rest block
`0x510ee4`..`0x512067` and the healing/defence block `0x512067`..`0x5125a8` are ported too (steps 78-84 and 85;
`engine::ai_rest`). The sea-domain stack pass `0x5125a8`..`0x5127c8` is ported too (step 86,
`engine::ai_ferry::sea_stack_pass`). The role-4 prelude `0x5127d5`..`0x512950` is ported too (step 87,
`engine::ai_ferry::role4_prelude`). The port-search continuation `0x512dba`..`0x513464` is ported too
(step 88, `engine::ai_ferry::role4_continuation`). The ferry entry prelude `0x513464`..`0x5135f7` is
ported too (step 89, `engine::ai_ferry::ferry_entry`). The ferry city picker `0x514344`..`0x51469d` is
ported too (step 90, `engine::ai_ferry::ferry_city_pick`). The war-target picker `0x51469d`..`0x514a0f`
is ported too (step 91, `engine::ai_ferry::ferry_war_city_pick`). The ring search and actions
`0x5135f7`..`0x514344` are ported too (step 92, `engine::ai_ferry::ring`, five blocks plus `ring_search`).
**Next slices:** the rest of `0x514a0f`.., the settler section `0x516a4b`.., the air section `0x50d562`
(nine frame arguments, large), each entered with a sentinel frame like part B.

### The role-6 section `0x50fe86`..`0x51073e` (PORTED 2026-12-18, step 76)

`engine::ai_diplomat::diplomat_city_choice` ports the whole section: 2,000 native contexts replay exactly
(`tools/ai_diplomat_check.py`, committed with the vectors) and **30 breakages are killed**
([`mutations/ai-diplomat.json`](mutations/ai-diplomat.json); no survivors). The vector file's crafted duels (two
competing candidates whose halve/drop fates flip the adoption) and the flag-stripped go-tos pin every gate; the
decode notes below describe the same semantics the port implements.

- **Block A** (`0x50fe93`..`0x50ff61`): a unit with go-to orders (`+0x11 == 0xc`) whose destination city
  (`0x42fe9b`: on map, the tile a city tile with an owner, then the live city's slot) is foreign and untreatied
  (`& 0xe == 0`) keeps its mission (`-0xa0 = 1`, tail `51b25b`).
- The unit's tile is ocean (`0x57012c`): exit `51b256`. The in-loop repeat of that test then never branches, so the
  section's ocean ring scan (`0x5100b1`..`0x5101c1`, neighbour tiles a type may stand on) is **unreachable**.
- **The selection loop** over live city slots: on land a city must share the unit's tile's landmass. Own cities
  score `99 - distance`; foreign cities start at 100 and run the adjustment block **only with treaty bits** (`0xe`):
  the human gate, the city-flag `+6 & 8` gate, the `0x5537c9` halve, the rank gate, the Spy/rates shortcut and the
  alliance/government/rank-7 goodwill tests, then the wants/fears/land-count halve-or-drop — a city that fails the
  strategic halve is **dropped**, one that passes it is halved. Then the peace bonus (`0x2000` pays 100, else the
  attitude `0x4546ae`), the distance divisor (`d + 1`, parity-class mismatches between the record byte `+0x12` and
  the slot pay 8 unless the tile's road forgives a close city), the flag-8 second halve with the `0x5537c9` force-1,
  and a final +100. Best city wins (strictly greater).
- **The mission** (`0x510693`): `0x505b1f(unit, 0x53, x, y)` to the best city; no candidate and no orders: the
  diplomat is disbanded (`0x56c652(unit, 1)`); no candidate with orders standing: keep them.

Pitfalls the debugging surfaced (each caught by a vector): the parity penalty's road read is `(tile flags & 0x10) >>
  4`; `0x5537c9(me)` halves inside the adjustment block and jumps straight to the peace block (past the rank and
  goodwill gates), then forces a flag-8 city's score to 1 later; the wants halve-or-drop applies only to treaty
  holders; Block A's city search `0x42fe9b` requires the **tile** to carry the city flag with an owner (`0x57042e ≥
  0`) before scanning for the slot — the engine's `city_at` alone is not equivalent — and the scan is bounded by the
  city count word. The port (`engine::ai_diplomat`) implements all of this; the mutation list is
  `mutations/ai-diplomat.json`.

### The role-7 land logic `0x51073e`..`0x510ee4` (PORTED 2026-12-18: `engine::ai_caravan::caravan_city_choice`)

**The caravan destination choice** — all tables are city-record fields the engine models (`route_count` +0x3c,
`route_partners` +0x46, `route_trade` +0x20, keyed by **city slot**), so the port reads the world directly.
Verified: 2,000 native contexts, 39 mutations killed (evidence §The AI's caravan destination choice). The decode
below is the corrected reading — the earlier notes here had four errors the vectors caught: the score is a **value**
(the strictly greatest wins, init 0), not a cost; a city **in** the home routes halves; the foreign term scales the
whole score (not an add of distance only); the near-city term fires on **different** owners (`0x510d3d` jumps past
the division on equal owners).

Entry `0x51073e`: orders byte `+0x11 == 0xc` → tail `51b23d`. Ocean tile (`0x57012c`) → the disembark ring
`0x510793`..`0x51099c` (decoded, **not ported**: the neighbour j whose tile is on-map land the type may stand on
(`0x57073a`) and whose landmass holds own cities (`0x5f7170 + 3348*me + lm`) scores the per-civ city counts
`0x5f6f70 + 3348*civ + lm` — own civ `(c+1)>>1`, others double, strictly greatest, init `-0x160 = -1`; a winner
writes the mission byte `+0xe = 0x74` and `-0xc4 = j`, tail `51b238`). The probe's mover never sits on ocean and
its per-civ tables stay zero, so the ring never fires and falls through to the land path.

The land path `0x5109a1`: `-0x34 = 0` (best), `-0x160 = -1` (best slot) run before the home selection, so the
disband path's frame carries them. The home city is the **record byte `+0x12`** (`0x607c6a` = `Unit::home`; 255 →
-1), -1 → the own nearest city `-0x3c`, still negative → the disband `0x56c652(unit, 1)`, tail `51b233`.

For every live city `i` on the active map sharing the unit's tile's landmass:
- Was `i` in the home city's **established trade routes**? (the route count `+0x3c` at `0x5fd18c + 92*home`, the
  partner slots `+0x46` at `0x5fd196 + 92*home + 2*j`; a match clears `-0xc0`; the loop counter `-0x5c` ends at
  max(count, 0)).
- `d = 0x566dad(i → home)`; `score = d × (route_trade[home] + route_trade[i]) / 24` (all x86 signed trunc).
- Own city (owner == me): `score /= 2`. Foreign: `score = (200 − clamp(attitude(me, c), 0, 100)) × score / 100`
  (`0x4546ae` then the `0x566a30` clamp; the clamp is kept in `-0xc8`).
- `i` **in** the home routes: `score /= 2` (new destinations are worth more). Then
  `score ×= (5 − route_count[i]) / 5`.
- The near-city term: if the nearest city (`-0x84`) exists, isn't the own nearest (`-0x3c`), sits on the unit's
  landmass (`-0x100 == -0xfc`), and its owner **differs** from `i`'s: `score /= 3`, and if that owner is human
  (`0x60765b`, the `1 << owner` bit): `score /= 2`.
- Strictly greater wins (`-0x34` the best, `-0x160` the best slot); a zero-value city never wins.

**The mission** (`0x510dae`): a winner → `0x505b1f(unit, 0x63, x, y)` — **arg `0x63` = 99, the
establish-trade-route mission** — tail `51b22e`. No winner (`0x510e19`): the record byte `+0x12` (255 →
`0x510ee4`) names the assigned mission city; its landmass must equal the unit's (`0x5701d1`), then the caravan
heads for that city (`0x505b1f`, tail `51b229`), else `0x510ee4`.

A slot past the city table reads the native table's zeroed record (x 0, y 0, owner 0, no trade, no routes) — the
port models that. **Not wired.**

### The rest block `0x510ee4`..`0x512067` (HEAD + ROLE-5 FOUNDER PORTED 2026-12-18: `engine::ai_rest::rest_head`, step 78; the rest is sized for the next slices)

**Ported (step 78)**: the head (`0x510ee4`..`0x510fed`, runs for every role) and the role-5 turn-1 founder branch
(`0x510ffa`..`0x5110ce`) — 2,000 native contexts, 20 mutations killed (evidence §The rest block's head and the
role-5 founder). The decode below is the corrected reading; the open items at the end are resolved.

The remaining ~900 instructions are a **multi-role dispatch**: the shared path from `0x5110d3` (`-0x134 = -0x84`;
`-0x34 == 0` → `0x511491`; role < 2 or the type-role byte != 5 → `0x511491`; busy (`-0x128`) → `0x511491`; else
`-0xc4 = -1`, `-0xdc = 0x14` (role 5) or 8, and a `-0x5c` search loop from `0x51114f`), then role gates at
`0x5110e9`/`0x51128e` (`== 2`), `0x511f4c` (`== 1`), `0x511fb7` (`== 0`), with the shared tail pads
`0x51b20b`/`0x51b210`/`0x51b215`/`0x51b21a`/`0x51b21f`/`0x51b224`/`0x51b2ba` (plus `0x51b0bb` and `0x51aca2`).
Callee profile: `0x566ae2` (x-wrap) ×5, `0x570f15` ×3, `0x566c40` ×3, `0x4a3201` (the **founding action**:
`0x432810(x, y, owner, map)` when arg2 < 0) ×3, `0x57073a`/`0x57054f`/`0x5703be`/`0x5701d1`/`0x57012c`/`0x56b64b`/
`0x505b1f` ×2 each, and the `0x57093f`/`0x570390`/`0x57024c`/`0x5700ff` site helpers once.

**The head's decoded facts** (all verified against the vectors):
- `-0x150` = (role == 5); `-0x154` = (the type's role byte `0x5f4712 + 40*type` == 5).
- `-0x34` = `0x5703be` quality — the claim bits `0x57024c` (byte `+2 >> 5`) when nonzero, else the fertility
  `0x570390` (byte `+5 & 15`) **when it is not 0** raised to at least 8; a zero fertility answers 0 (the first
  reading missed this guard).
- The nearest city within 3 on the unit's landmass (`-0x178 <= 3`, `-0x100 == -0xfc`) clamps `-0x34` to 8; an
  ocean tile (`0x57012c`) or a polluted flag byte (`0x570f15 & 0x82 == 0x80`, byte `+1`) zeroes it.
- The role-5 founder: the plan-slot consumer `0x4792e5(me, 5, x, y, 0)` (the civ's 16 slots: role byte
  `0x5f7538 + 3348*civ + 8*i`, x/y words `0x5f7532`/`0x5f7534`; a role-5 slot within the distance bound cleared to
  `0xff`; **not modelled** — planner state, zeroed in the harness, its answer discarded), then the founding
  `0x4a3201(unit, -1, 0)` (→ `0x432810(x, y, owner, map)`; reported) when the civ's city-count word
  `0x5f6910 + 3348*me` is 0, the turn `0x607648` (signed word) is 1, the unit stands exactly on its leader's
  preset (`word [0x5d1508 + 2*leader_id]`/`word [0x5d1538 + 2*leader_id]`, leader id `0x5f68ae + 3348*me` read as
  a **signed word** = `ai_state.leader_ids`), and `-0x34 >= 8` → tail `51b224`; every other path, including the
  dead pad `51b0bb`, falls to the shared continuation `5110d3`.
- The preset tables `0x5d1508`/`0x5d1538` are static data (step 44) — port as inputs. The harness's tile byte `+2`
  and the fertility nibble are zero except where the probe seeds them; the vectors carry the mover's fertility as
  a unit field, so the replay rebuilds the quality exactly.

**Ported (step 79)**: the shared path `0x5110d3`..`0x51148e` — the gates, the ring search over `0x5d1620`/
`0x5d1650` (20/8 entries), the hut orders `0x55`, the wait counter `+0x10`, the second founding, the `0x32`
site mission and the plan-slot writer `0x479afc` (evidence §The rest block's shared site-search path).
**Ported (step 80)**: the role-5 city-founder branch `0x511491`..`0x5115e2` — difficulty `0x607658` > 0, the
nearest city human-owned (the `1 << owner` bit of `0x60765b`), more than a tile away, clear of `-0x158`, the
owner's rates byte `0x5f68b8` above mine, ground worth `0x570390` >= 9 (pollution zeroes it) and
`14 - distance <= value` → `0x4a3201(unit, -1, 0)` (reported, tail `51b210` → `51b0bb`); else `5115e7`. The
harness's unwritten city slots read as zeroed records (owner 0) — the vectors carry the effective owner byte
(evidence §The rest block's role-5 city-founder branch).
**Next slices**: the non-role-5 continuation from `0x5115e7` (the type flag `0x5f4705 & 1` test, then a city
loop with `-0x38`/`0x607c62` reads — sized ~0x5e7..`0x511ab1` before the role-2/1/0 gates at `0x511f4c`/
`0x511fb7`), the healing block `0x512067`, the ferrying entries `0x513464`/`0x514344`, the settler section
`0x516a4b`.., the air section `0x50d562`.

### The non-role-5 paradrop block `0x5115e7`..`0x511ab1` (+`0x511ae4`/`0x511bc6` branches) (SIZED 2026-12-18, not decoded — the next slice)

~600 instructions, the **air-paradrop AI block** — a full slice on its own. The branch map, from a first read:

- `0x5115e7`: the unit's type byte (`+8`, `0x607c60`) indexes the type flag dword `0x5f4704`;
  `test byte [type*40 + 0x5f4705], 1` (the dword's bit 8) — clear → `0x511bc6` (the non-paradrop branch, the
  role-2/1/0 territory).
- Flag set: `-0x38` (the OWN nearest city's distance, the prologue's local) == 0 → `0x511ae4` (in the own city —
  undecoded). Record byte `+0xa` (`0x607c62`) != 0 → `0x511ab1`; orders `+0x11 == 0xc` → `0x511ab1` (a running
  mission stands).
- **One loop over the civ's cities with a nested ring, not two phases.** The city loop (`0x511648`.., counter
  `-0x134`, exits `0x511ab1` when the count is exhausted) gates each city — live, active map, owner == me, the
  treaty word `0x5f68c9 + 4*civ` bit `0x20`, the distance `0x566c40(city → unit)` <= the global byte `0x5f5ecb`,
  the city tile free of units (`0x57054f < 0`) — scores it by the size byte `+0xb` + 999 (`-0x34`, strictly
  greater, `-0x160` the ring direction for this city, reset per city), and for each passing city tracks its
  coordinates in `-0x88` (x, wrapped on use) and `-0x108` (y) while an inner `-0x5c` ring over the standard eight
  offsets `0x5d1600`/`0x5d1610` checks: on-map (`0x4030f0`), landable (`0x57073a`), the distance `0x566c40` vs
  the global byte again, the unit count `0x57054f` compared to `-0x74` and required >= 0, a `j == 8` special case,
  the flag byte `0x570f15 == 0x40`, the terrain `0x5700ff`, and the distance vs `-0x34` compare.
- **The drop**: a ring hit (`0x511a46`: `-0x160 >= 0`) paradrops at `(wrap(city.x + dx[j]), city.y + dy[j])` via
  `0x4a9014` — the AI paradrop helper (the engine's `airdrop` family covers its rules) — then tail `51b2ba`,
  which is a bare `ret`: the block **exits the whole unit AI**. No hit: `0x511aac` jumps back into the city loop
  (`0x51165e`), the next city.
- The stub technique that worked for the rest slices carries over; `0x4a9014` is stubbed and reported. Probe
  seeds: `-0x38`, the record's `+0xa`, the treaty war words, `0x5f5ecb`, cities with size bytes, the type's flag
  bit 8 (`0x5f4705 & 1`), and ring-special tiles (an own-claimed abort tile, an ocean tile, a fortress flag).

**The port status (2026-12-19, closed as a duplicate): this block is the one
[`tools/ai_paradrop_check.py`](../tools/ai_paradrop_check.py) already probes — the seventh slice of #564,
ported and merged as `engine::airdrop::ai_landing` (the landing table there is initialized to the real
game's `-2`-at-ocean values, so its vectors carry the real-game landing semantics). No second kernel is
needed; the unit-AI wiring stays behind the complete playable clients as ever.**
[`tools/ai_rest_drop_check.py`](../tools/ai_rest_drop_check.py) + `docs/evidence/ai-rest-drop*` remain as an
independent second verification (the exits: `51b2ba` 119, `511ab1` 255, `511ae4` 1,130, `511bc6` 496;
119 drops; the prologue-locals gates and the `51b2ba` bare-`ret` are the parts ai_paradrop_check's frame
does not cover). Its harness leaves the landing table `0x66f8c6` zeroed, so its ring rows score
ocean-terrain tiles a real game would refuse — the docstring records this; the kernel-side lesson stands:
**grep the engine and `tools/` for an address before sizing a slice** (the step-73 rule, relearned).
A first kernel draft replayed most frames but diverged on the ring's score bookkeeping and was dropped,
not committed. The kernelside notes if ever needed: the encode carries the placed units, the cities
(x, y, owner), the per-tile fertility nibble, the bound byte, the war flag and the stub answers; the
harness's count word is the loop bound; the base world must wrap east-west (`game_flags` 0) and the
unit-based tile owners come from the harness's placed units, so the replay build needs them serialized.

The block's not-paratrooper fallthrough (`0x511bc6`, the Partisan rest gate) **is ported** (2026-12-19,
`engine::ai_rest::rest_partisan_gate`, `tools/ai_rest_partisan_check.py`, evidence §The rest block's
Partisan rest gate; 25/25 mutations): only a Partisan with the record byte `+0xa` clear enters; the wait
counter `+0xf` ticks (busy down, unbusy up to 15) and clears the fortress mark `-0xb8` at 10; while the
mark stands the scan takes the nearest other live city on the landmass (diamond distance, own civ wins a
tie), and a foreign one — or none — clears the mark at the tail. The foreign-claim rest exception from `0x511e58` **is ported** (2026-12-19,
`engine::ai_rest::rest_claim_exception`, `tools/ai_rest_claim_check.py`, evidence §The rest block's
foreign-claim rest exception; 18/18 mutations): a fortress-resting unit leaves the rest block for a
foreign-claimed tile only under a `0x4`-treaty whose claimant's reputation minus the pair counter is at
most 6, and even then only when not allied and within 3 tiles of the own nearest city; the counter byte
(`0x5f68f0 + 3348*me + claim`, byte-stride) is a kernel input — the engine does not host that table. The
settle/gates tail from `0x511f4c` **is ported** (2026-12-19, `engine::ai_rest::rest_block_gates`,
`tools/ai_rest_gates_check.py`, evidence §The rest block's settle/gates tail; 19/19 mutations plus one
documented survivor): settle (`-0xe0 == 1`) writes the mission byte `+0xe = 0x46` (reported) and ends
the unit AI at `0x51b1fc` unless a running go-to stands over a multi-role-1 stack; the gates end it at
`0x51b1f7` when busy or when a lone unit's until advance is known by anyone, else leave at `0x512067`.
**The rest block `0x510ee4..0x512067` is now covered end to end** (head, site search, role-5 founder,
paradrop via `ai_landing`, Partisan gate, claim exception, gates tail). The unit AI continues at the
healing block at `0x512067`.

**The healing/defence block `0x512067`..`0x5125a8` (PORTED 2026-12-19, step 85: `engine::ai_rest::rest_heal_defence`, `tools/ai_rest_heal_check.py`, evidence §The healing/defence block; 2,000 vectors, 45/45 mutations):**
- The old head note had `-0x38` reversed: `-0x38 != 0` (away from the own nearest city) jumps straight to
  `0x512478`; `-0x38 == 0` counts the role-1 units of the stack (`-0xac = 0x56b92f(unit, 1)`) and runs the
  garrison/role branching. Role 1 with `-0xac > 1` or role 4 (`-0xe0 == 4`) enter `0x5120af`.
- `0x56b1d3` is already `unit_ai::adjacent_enemy` (returns owner or -1; original returns boolean and leaves
  the owner in `0x6673f4`). Nonzero gives divisor 3, zero 4; a Palace in `-0x3c` decrements it, otherwise
  `-0xf4 == 5` increments it. `-0x11c = signed city size / divisor + 1`; a Palace then raises `-0xc8` to
  1/2/3/4 on size >= 4, city count >= 8, >= 12 and takes `max(-0xc8, -0x11c)`.
- The role-1 path: first `0x53fa30(unit, -1)` into `-0x98`; equality, a request above `-0xac` (with AI note
  `0x4796d0(me,x,y,1,3,map)`) or at/above it flags `-0x44`; below it, orders are temporarily 2 and the
  second choice's answer stays in `eax` (do **not** overwrite `-0x98`; the vectors caught that). If the
  re-chosen unit is the mover, mode-4 (`0x56b64b(unit,4)`) <= request flags `-0x44`; otherwise restore
  orders and clear old orders 1/2/3 to `0xff` when `(turn + slot) & 7 == 0`. The non-role-1 branch notes
  the AI (`...:1:5:0`) when lone, flags `-0x44` unless type-role-5 with no adjacent enemy. The action block
  (`-0x44 != 0`): defence byte doubled by City Walls (own city improvement 8) or 3/2 when unit word `+6`
  bit `0x100`; attack < defence writes mission `+0xe = 0x46` (reported), home `+0x12 = own slot`, `-0x12c = 0`,
  `-0xc4 = 8` (tail `0x51b1de`), else `-0x8c = 1` (tail `0x51b1e3`). With `-0x44 == 0`, `-0x12c != 0` sets
  `-0x8c = 1`; nonzero `-0x8c` leaves at `0x51b1d9`, else `0x5125a8`.
- **Found:** the original city lookup `0x42fe9b` needs the tile byte `+1` city flag (`& 0xc2 == 2`) and an
  owner nibble != `0xf`; the kernel has `original_city_at` for the defender rating and sea-in-city halving
  (`0x53fa30(unit,-1)` rates stack units by `0x53f67a`, persistent damage, +1 pikemen/AEGIS, sea-in-city
  /2, last tie wins, skips land on ocean). Targeted vectors cover that, the fortify rematch, the mode-4
  boundary and the periodic orders-3 clear.
- **Next:** the unit AI continues at `0x5125a8` (domain 2 vs `0x515af3`; ported in step 86, below), then the
  role-4 prelude `0x5127d5`..`0x512950`, the port-search continuation `0x512dba`..`0x513464`, the entries
  `0x513464`/`0x514344`, the settler section `0x516a4b`.., the air section `0x50d562`, AI ferrying (#114).

**The sea-domain stack pass `0x5125a8`..`0x5127c8` (PORTED 2026-12-19, step 86: `engine::ai_ferry::sea_stack_pass`, `tools/ai_ferry_stack_check.py`, evidence §The sea-domain stack pass; 2,000 vectors, 31/31 mutations):**
- `-0x144 != 2` leaves at `0x515af3` unwritten. Otherwise the unit walks its same-owner stack from the
  head (`-0x168` ends restored to `-0x94`): land types only (`type +9 == 0`). An orders-2 land mate at own
  distance 0 (`-0x38 == 0`) increments the assigned count `-0x98`; once it passes `-0x11c` and
  (`-0xf4 == 4` or cleared count `-0x30 == 0`) its orders become `0xff`, mask `-8 |= 1 << role` and
  `-0x30++`. Every other land mate of role 1 while assigned < request takes orders `1`, incrementing
  assigned; every other mate clears to `0xff` with the same mask/count update. Role 2 calls the plan-slot
  consumer twice (`me, 2, x, y, 0` and `me, 0x12, x, y, 0`), reported; the role dispatch exits role 4 at
  `0x5127d5`, others at `0x514344`. **31/31 mutations killed.** **Not wired.**

**The role-4 prelude `0x5127d5`..`0x512950` (PORTED 2026-12-19, step 87: `engine::ai_ferry::role4_prelude`, `tools/ai_ferry_role4_check.py`, evidence §The role-4 prelude; 2,000 vectors, 24/24 mutations):**
- At nearest-city distance (`-0x178`) 0, a negative unit byte `+0xf` (`Unit::work`) becomes `turn & 7`.
  `-0xa4 = (mask & ~0x80) == 0x20 && hold > cleared`; `-0xc8 = mask == 0x20 && orders != 0x0c`;
  `-0xc0 = (hold_flag -0x1c == 0)`. A nonzero hold flag leaves at `0x513464` (no `-0x190` write).
  Otherwise `-0x190 = 1` when nearest city distance != 0 and `-0xc8 == 0`, else `min(hold, 3)`; if
  `-0x190 > cleared` or `-0xa4 != 0`, `-0xc0 = -0xa4` and the block continues at `0x512950`, else exits
  `0x513464`. **24/24 mutations killed.** **Not wired.**

**The role-4 ferry continuation `0x512dba`..`0x513464` (PORTED 2026-12-19, step 88: `engine::ai_ferry::role4_continuation`, `tools/ai_ferry_role4b_check.py`, evidence §The role-4 ferry continuation; 2,000 vectors, 51/51 mutations):**
- At nearest-city distance `-0x178 == 0`, a parity test of unit byte `+0xf` against `(turn-1)&3` raises
  best `-0x34` to 1000 unless ((mask & 0x20) && mask != 0x20 && hold <= cleared). The multiplier `-0x6c`
  is 4 when the selected city's counter `-0x28` is 4, else 2. When `3 * mult > best`: unit `+0xf` gets
  `0xff - (selected & 0x3f)`, selected city flags `|= 0x600`, and (if `-0x140 == 0`) notes fire at the
  unit's destination words `+0x14`/`+0x16` by the destination role-5 count and `-0x28` (kinds 5/0x15 with
  `mult`/`mult-1` when count 0, 1/0 unless counter 1/0, 6 for 4/5, always 7 value 2), then exit `513464`.
- Else own distance must be 0, stack role-4 count < 2, draw !=0 or best==1000, boost table `& 0x10 == 0`;
  `-0xd8` becomes 1 when want >= landmass weight (`0x50cd73`) or counter `-0xf4 == 4`; nonzero allow sets
  `-0x140 = 1`; both zero exits `513464`. Common tail: `-0x134 = -0x3c`, own city flags `|= 0x600`, when
  `-0xd8 != 0` notes fire for the own city coords (role-5 head count and counter checks 5/0x15/1/0, kind 6
  at destination words for 4/5), always kind 7 value 2 at own coords, then `-0xc4 = 8` exit `51b1d4`.
  **51/51 mutations killed** (vectors include 33–36-city contexts for the `& 0x3f` mask). **Not wired.**

**The ferry entry prelude `0x513464`..`0x5135f7` (PORTED 2026-12-19, step 89: `engine::ai_ferry::ferry_entry`, `tools/ai_ferry_entry_check.py`, evidence §The ferry entry prelude; 2,000 vectors, 24/24 mutations):**
- Own distance `-0x38 == 0`: walk the stack; on the first role-5 unit call `0x569c88(unit, 1)` (unlink +
  place at the same tile -> move it to the head of its same-owner stack) and stop, leaving its slot in
  `-0xc8`; no role-5 unit leaves `-0xc8 = -1`.
- Nonzero `-0xc0` clears to 0 when mission `+0xe == 0x41`, orders `+0x11 == 0x0c`, nearest distance
  `-0x178 != 0`, the city at the destination words `+0x14`/`+0x16` (`0x42fe9b`; its slot goes to `-0x134`
  even when `-1`) has flags `0x80`, `0x4358f8(city, -0xfc)` touches the unit's water body and
  `turn & 0xf != 0`. Continue at `0x5135f7` when final `-0xc0`, `-0x90` or `-0x1c` is nonzero, else
  `0x514344`. **24/24 mutations killed.** **Not wired.**

**The ferry city picker `0x514344`..`0x51469d` (PORTED 2026-12-20, step 90: `engine::ai_ferry::ferry_city_pick`, `tools/ai_ferry_city_check.py`, evidence §The ferry city picker; 2,000 vectors, 35/35 mutations + 2 documented equivalents):**
- Hold flag `-0x1c != 0` exits `51b1c0`; non-role-4 with busy `-0x158 != 0` exits `515af3`; orders `0x0c`,
  mask bits 0/1 clear or zero type hold byte exits `51469d` unwritten.
- The city loop over `city_count` slots keeps live map-0 own cities with counter `0x5f7270[me][lm] == 1`
  and water sharing (`0x435ca5` own city at own distance 0, else `0x4358f8` unit body). Score is
  `0x566dad` distance: halved on a tile without a unit (`0x57054f < 0`), else minus a third when
  `0x479509(me,x,y,map,1)` is nonzero (48-entry AI slot table maximum magnitude; byte-width compare
  quirk). Each strict improvement gives `0x505b1f(unit,0x41,x,y)`: orders `0x0c`, destination, mission
  `0x41` reported. Frame writes `0x34/0x134/0x174/0x6c`. **35/35 killed** (+2 equivalents: water-sharing
  symmetry, `>`/`>=` same-value tie). **Not wired.** **Next:** the ring search/actions
  `0x5135f7`..`0x514287`, the rest of `0x514344`..

**The war-target city picker `0x51469d`..`0x514a0f` (PORTED 2026-12-20, step 91: `engine::ai_ferry::ferry_war_city_pick`, `tools/ai_ferry_war_city_check.py`, evidence §The war-target city picker; 2,000 vectors, 33/33 mutations):**
- Orders `0x0c` or mask bits 0/1 clear exit `514a0f` unwritten. The loop keeps live map-0 cities of
  another owner whose `me -> owner` word has war bit `0x2000`, tile unit owner < 0, and water sharing
  (`0x435ca5` own distance 0 else `0x4358f8`); distance `0x566dad` is the score.
- A human civ (loop 1..8) allied to me (`me -> ally` bit 8) and at war with the owner (`ally -> owner`
  bit `0x2000`) halves the score and breaks (frame `-0x14c` = that ally, else 8); city flag byte `+9`
  bit `0x08` (dword `0x08000000`) doubles it. Strict improvement sets unit byte `+0xf = city slot & 7`,
  orders `0x0c`, destination and `0x505b1f(...,0x49,...)` mission `0x49` reported. **33/33 killed.**
  **Not wired.** **Next:** the ring search/actions `0x5135f7`..`0x514287`, then `0x514a0f`..
**The ferry ring search `0x5135f7`..`0x514344` (PORTED 2026-12-20, step 92: `engine::ai_ferry::ring`, `tools/ai_ring_{gate,scan,flag,act,tail}_check.py` + `tools/ai_ring_check.py`, evidence §The ferry ring search; 2,000 vectors per block, 30+40+55+47+16+27 mutations):**
- Five blocks, each entered from a sentinel frame: the tile gate `0x513629`..`0x5137ff` (`ring_gate`), the stack scan
  `0x5137ff`..`0x513b77` (`ring_scan`), the tile flag `0x513b77`..`0x513fef` (`ring_flag`), the actions
  `0x513fef`..`0x514287` (`ring_act`) and the tail `0x514287`..`0x514344` (`ring_tail`); `ring_search` composes them
  and `tools/ai_ring_check.py` compares it with the whole original routine (the composition caught a nearest-city
  slot past the city table: the original reads a zeroed record, owner 0).
- Inputs the engine does not model (explicit, from the vectors): the per-civ per-landmass tables `0x5f6a70`,
  `0x5f6e70`, `0x5f7270`, `0x5f7170` and the landmass records `0x61bca8`; the answers of `0x45485b(me, -1)` (it reads
  the bytes before the treaty row), `0x568f99` and the unit's mission byte `+0xe`; the move unit `0x5f5eb8` (the
  original divides by it). The map height `0x6705a2` is the world's; the landing table is the engine's policy
  where the coast direction `0x5057b1` runs and a vector input elsewhere.
- Mutation lists: `docs/evidence/mutations/ai-ring-*.json`; the equivalents are in `mutations/README.md`.
- Slot 0 (tracks B0-B6): every unit-AI probe group places live units in slot 0, with no kernel mismatch; current breakage counts are in
  `docs/evidence/mutations/README.md`. A new random stream can lose rare mutation kills: re-run the lists after regenerating vectors.
  **Not wired.** **Next:** the rest of `0x514a0f`.., the settler section `0x516a4b`.., the air section `0x50d562`.

**The ferry city pickers `0x514a0f`..`0x515af3` (PORTED 2026-12-20, step 93: `engine::ai_ferry::pickers`, `tools/ai_ferry_{foreign,trade,own,explore}_check.py`, evidence §The ferry city pickers after the war-target picker; 2,000 vectors each, 54+45+24+46 mutations):**
- Four blocks: foreign-city (`0x514a0f`..`0x514eaa`), trade-city (`..0x51544e`), own-city (`..0x5156f5`) and exploration
  targets (`..0x515af3`). New helpers `0x570e6e(landmass, body)` (water-body bit set of a landmass record, input) and
  `0x435b65(city, landmass)` (its ring scan steps 1 past a skipped tile, 3/2 past a tested one).
- Inputs the engine does not model: the landmass records' water-body bytes (`0x61bcaf + 40 * lm`) and words (`0x61bcaa`),
  `0x5f6e70`/`0x5f7270` per landmass, `0x5f6910` (and its civ-8 read into city slot 1), `0x607781`, the AI's
  `rand(lo, hi)` draws. The probe of the exploration block uses the engine's landing policy (the coast go-to port needs it).
- The type-9 hunt `0x515d07`..`0x515f49` (step 94, `ferry_partisan_scan`, 23 mutations) and the type-9 step
  `0x515f49`..`0x5161da` (step 95, `ferry_partisan_step`, 28 mutations) are ported too.
- **Not wired.** `0x515af3`..`0x515cfa` is the second pillage block (step 59, ported). **Next:** the settler section from `0x5161da` (`-0xe0 == 1`/`-0x154`, `0x49c820(civ, 0x12)`...) `0x516a4b`.., the air section `0x50d562`.

**The settler section `0x5161da`.. (STARTED 2026-12-20, steps 96-97: `engine::ai_ferry::settler`, `tools/ai_settler_{site,found}_check.py`, evidence §The settler section; 2,000 vectors each, 50+13 mutations):**
- Ported: the site look `0x5161da`..`0x51696c` (a coastal settler's ferry request: ring and side marks, the plan note `0x479afc`)
  and the found-aboard orders `0x51696c`..`0x516a6e` (orders `0x08`, mission `0x2a`).
- The multi-map blocks `0x516a6e`..`0x517000` are ported too (step 98): over an empty map-link table the transit routines and the
  planner `0x572f47`/`0x573090` answer "no" and the blocks leave the unit alone. The next work starts at `0x517000` (role 5 go-to
  orders, the ferry request `0x4792e5(me, 0x15, x, y, 0)`, then `0x517c24`..).
- **Decoded, not ported** (size in instructions to the first `push ebp` of the next routine): the multi-map transit family
  `0x57393c` (210), `0x573c1f` (124), `0x573e89` (157), `0x574505` (179), `0x5743e3` (87) and `0x5704fa` (35) - with the
  map-link count `0x5f5a94` at 0 they answer "no" (a probe with a zero table settles it, then the engine's single map may treat
  `0x516a6e`..`0x516d97` as a no-op); the job planner `0x572f47` (82), `0x573090` (115), `0x57427c` (98), `0x574160` (83),
  `0x572cbd` (110), `0x571fa0` (large), `0x5707a6` (130), `0x56cf7a` (114), `0x56b0d3` (72). The blocks that call them:
  `0x516d97`..`0x517000` (a job search: `0x572f47`, `0x573090`, `0x57427c`, `0x574160`, rand `0x5b11d0`, orders `0x0b`, mission
  `0x2b`), `0x517000`.., up to `0x518337` (orders `0x05` six times, `0x5707a6` three times).
- Suggested order: the zero-link multi-map probe first (one slice), then each job-planner helper as its own routine probe
  (`tools/ferry_helpers_check.py` style: call the routine with random state), then the frame blocks that use them.
- **DONE 2026-12-20 (steps 99-103): the whole settler section `0x5161da`..`0x518349` is ported** (`settler_ask`, `work_value`, `settler_dest`,
  `settler_work_site`, `settler_city_work`; 2,000 native contexts each; evidence §The settler section). Helpers that were not ported are
  inputs (terrain-table bytes, civ bytes, resource seed, AI slots) or answered by the existing kernels (`0x5707a6` = `yields::special`,
  `0x56b0d3` = `neighbour_foreign`, `0x566dad` = `placement::diamond_distance`, `0x547f75` = a water-source test over `SiteMap`); the
  job planner `0x57427c`/`0x574160`/`0x572cbd`/`0x571fa0`/`0x56b0d3` family was not needed (over an empty link table the section never
  reaches them). Probes must write the owner nibble of city tiles (`0x57042e` returns -1 for an unowned city tile).
- **Air section progress (2026-12-20, steps 104-110): every block of `0x50d562` is ported (`..0x50ee2c`)** (`engine::ai_ferry::air`: `air_budget`, `air_target`, `air_land`,
  `air_bomb`, `air_approach`, `air_fly`, `air_raid`; probes `tools/ai_air_*_check.py` over the frame harness `tools/ai_air_common.py`: `run_air(args, locals, at)` enters
  the function after its prologue (`0x50d568`) or at any block entry with the nine arguments at `[ebp + 8 + 4k]` (`ac.X`/`ac.Y`/`ac.MISSION` are the pointer
  targets) and stops at `0x50ee2c` (the answer in `eax`) or a block entry; the go-home `0x4a3a6f` is logged, the mover `0x569afe` and the go-to `0x505b1f`
  are stubbed and logged per probe). Seventh argument `[ebp + 0x20]` is the own-city distance, the ninth `[ebp + 0x28]` is `-0x158`. Lessons: write the
  owner nibble of city tiles (`0x57042e`), give dead slots random bytes (the dead-test mutants), and make the probe produce the rare equalities
  (the budget probe's `tune` and redraw).
- **Composed and checked:** `air_routine` against 2,000 native calls of the whole `0x50d562` (`tools/ai_air_check.py`). The AI note tables
  (`0x4792e5`, `0x479afc`, `0x4796d0`; `engine::ai_ferry::notes`, `tools/ai_notes_check.py`) are ported too (step 111). The two shared tails are ported as well (step 112: `engine::ai_ferry::tail`, `tools/ai_tail_check.py` for `0x51add9` and `tools/ai_apply_check.py` for `0x51aca2`; the vectors hold the spend allowance `0x568da2` and the stack's roles). Step 113 ports the first four blocks of the generic role code (`0x518349..0x518c2a`: `goto_block`, `role1`, `join`, `walk`); step 114 ports most of the direction loop `0x518c2f..0x51abec` (tile gate, tile score, direction penalty, territory score, foreign-stack checks/standing/capture, best-direction update, the pick); the empty-tile scoring, the landing/airbase terms and the lookahead terms (`0x51a65f`..`0x51aade`) are ported too, so `0x518349`..`0x51aca2` is complete; left: the dispatcher `0x51b2bf` (calls `0x46d7ed`, the unit AI `0x50ee31`, `0x56af1f`, `0x4a399a`, spend `0x56cddc`), the caller loops `0x51b414` (two passes over the unit slots from the top) and `0x473127`, and a composed replay. The attack evaluation takes the defender `0x53fa30`, the odds `0x541425(unit, dir, 0)`, the note `0x479509` and the hit points as inputs. The score probes' tile/stats vectors carry the types' attack/cost bytes (the stack sums read them); a score local is written only where the original's `add`/`sub` runs.
- **THE UNIT AI IS BLOCK-COMPLETE (2026-12-20, steps 112-115).** `0x518349`..`0x51aca2` (the generic role code), the shared tails `0x51aca2`/`0x51add9`, the dispatcher `0x51b2bf` and the
  computer civ's unit loop `0x51b414` are ported (`engine::ai_ferry::{goto_block, role1, join, walk, tile, score, penalty, terr, foe, hold, seize, strike, empty, shore, ahead, pick, tail, dispatch, units_loop}`;
  probes `tools/ai_{goto,role1,join,walk,tile,score,dir,terr,foe,hold,seize,strike,empty,shore,ahead,pick,tail,apply,dispatch,loop}_check.py`). Each block enters the unpatched `civ2.bak` from a sentinel frame
  and replays 2,000 native contexts; the kernels take what the original reads from tables or calls we do not model as inputs (the combat odds probe `0x541425`, the defender choice `0x53fa30`, the note lookup
  `0x479509`, the attitude `0x4546ae`, the reputation/pair-counter bytes, the movement allowances). Lessons: base harness stubs (`unit_loss_check.EXTRA_STUBS`: `0x40d510`, `0x467c89`, `0x490851`) must not be hooked again
  (a second hook pops a second return address); a unit of another map is unlinked from its stack by the stack walkers (`0x568860`); units of different civs cannot share a tile in a probe world; a native `add`/`sub` writes its local only
  when it runs (compare final frame writes, not the final values); a replay that cannot differ under the harness's rules (every type cost 1, every defense 1, an all-zero terrain byte) needs the probe to write real values.
  The human's unit loop `0x473127`, wait loop `0x4734b9` and turn `0x47355b` are ported too (`engine::ai_ferry::human_loop`, step 116).
  The base harness also stubs `0x5346be` and `0x40d7e7` (`airlift_paradrop_check.STUBS`), `0x58fa3b` (`sea_transport_check.STUBS`) and `0x472ada`; to record such a stub, override the method that makes it
  (`_value`, `_fixed`, `_stub`, `_activate`) instead of hooking the address again.
  `0x517c24` to the return is replayed in sequence (`engine::ai_ferry::compose`, `tools/ai_whole_check.py`, track D).
  Not done: the composed replay of `0x50ee31..0x517c24` and the wiring (the owner's call). Lesson: `0x53fa30`'s answer is not tested by the unit AI, so a probe's defender stub must answer a stack member.
- **Next:** the owner's decision on a milestone review and on wiring the kernels (an opt-in policy driving them); a composed replay of `0x50ee31` from its prologue would add a sequence check. (Old size note: `0x50d562(unit, type, &x, &y, role, &mission, own distance, landmass, -0x158)` (1,705 instructions, one function:
  nearest own city by `0x566c40`, a movement budget from `0x568da2`/`0x568f99`, then per-role air logic) is ported whole as `air_routine`.)

### Findings after the prologue (2026-12-17)

- **Multi-map transit is unreachable in the single-map engine.** `0x57393c(unit, x, y, map)` (ported as `engine::map_transit`, uncalled) asks
  whether a unit may cross to another map at the same x, y: it walks the map-link pair table `0x5f5380` (3 bytes an entry, count
  `0x5f5a94`), the type's map masks `0x5f4722` and `0x5f4715`, the other map's tile (`0x57054f`, `0x57042e`, `0x5700ff`,
  `0x57073a` on that map) and the cargo stack. `0x573c1f`, `0x573e89` and `0x574505` read the same table, so the settler section's
  first block (`0x516a6e`..`0x516b58`), which calls them, is multi-map work. The engine models map 0 only, so none of this has data
  to run on; ferrying (#114) does not use it. Skip them unless the engine grows more than one map.
- **`0x512067` is not a small "healing exit".** It is the head of a large block (garrison/defence counts: `0x56b92f(unit, 1)`, the
  city's `0x43002e`, `0x53fa30`, the AI note `0x4796d0`, with exits `0x51b1f2`, `0x51b1ed`, `0x51b1e8` and the shared jump to
  `0x512478`) that runs on past `0x5122e5`; ported whole as `engine::ai_rest::rest_heal_defence` (step 85, above).
  Part B's `0x51b2a6` exit sets `-0x8c = -0x44 = 1` and leaves through the shared tail `0x51b2a6` (static, decision 0010: that exit is a jump to `0x512067`);
  the tail itself is not yet decoded.

### Wiring prerequisites of the unit-AI kernels (2026-12-17)

**Superseded by [decision 0010](decisions/0010-unit-ai-wiring.md), §State and §Inputs.** The list below predates steps 75 to 117.
City counts `0x5f6e70`, marks `0x5f7170` (the hut-facing bits), reputation `0x5f68c6` and ranks `0x607772` are in `ai_state`; the
note writers and the tails are ported; checkpoints replay and store no state.

The unit-AI kernels ported so far are **unwired**: `engine::unit_ai` (prologue parts A to D), `engine::stack_walk`, `engine::explore`, `engine::coast_goto`,
`engine::ferry_helpers`, `engine::ferry_search`, `engine::pillage::ai_pillage_block_2` and `engine::ai_missile`. Each takes the state the engine lacks as an explicit input. A later wiring
slice has to **model** it first (a `Campaign`/`HumanSession` field, saved in the checkpoint if it changes the run, and checked against a save). What is missing:

| State | Where the original keeps it | Read by | Notes |
|---|---|---|---|
| Unit word `+6` flags (bit `0x8` resting, `0x100` defence bonus in the healing/defence action, `0x200` far-from-city, `0x8000` automated) | unit record | parts A, C, healing/defence | only `0x8000` is modelled (`Unit::automated`); the healing kernel takes the word as `HealInputs::word6` |
| Unit bytes `+0xa` (moves spent), `+0xb`, `+0xe` (go-to/orders state), `+0xf` (passenger tag `-1 - city`) | unit record | parts C, D, ferry search, missile launch | `+0xe` is written by `0x505b1f` (`0x33` for ferrying, `0x64` resting); the missile launch clears `+0xb` (`0x50cdf5` at `0x50d3ea`) |
| Per-civ words `0x5f6916` (the launch gate's count), `0x5f6910` (the threshold's city count), the byte `0x5f69ad` and the per-type counts `0x5f6980` | civ record | missile launch | explicit inputs of `MissileInputs`; the per-type counts are the step-63 tables |
| Per-pair stamp words `0x5f7380[c][me]` | separate table | missile launch, treaty break, cascade | the writes are reported (`MissileLaunch::stamp`); the table is not world state |
| Per-civ rank bytes | `0x607772[civ]` | part A | peace-time attitude block |
| Per-civ, per-landmass counters `0x5f7270` (the "4" counter) | civ record | parts A, D, ferry search | `[civ][landmass]` bytes |
| Per-civ, per-landmass city counts `0x5f6e70`; wants `0x5f6a70`, fears `0x5f6c70` (words); `0x5f7070`, `0x5f7170` (bytes) | civ record | ferry search (`0x50cd73` weights) | written by the AI's strategic pass (not ported) |
| Per-pair counters `0x5f68f0` and reputation bytes `0x5f68c6` | civ records | part B | `engine::treaty_break` reports them as steps |
| Globals `0x6673f4` (zone-of-control enemy), `0x5e6f70` (nearest-city distance), `0x5de648` (fast tile flag of `0x5691ed`) | data segment | parts A, B, ferry helpers | model as per-call outputs |
| The CRT-independent draw `0x554aa0` | data segment | part A | `engine::rng` has the generator, the unit AI uses it per civ |
| AI notes `0x4796d0` (311 instructions, 15 call sites in the ferrying range) | AI tables | most blocks | logged as calls so far, **not ported**; the tables it writes are AI-only |
| Stack links `+0x1a`/`+0x1c` | unit record | `engine::stack_walk` | the engine's `stack_pos` replaces them (policy: a stack is the same-owner units on a tile) |
| The landing table `0x66f8c6` | data segment | `0x57073a` (coast go-to), `0x5706e4` | engine policy: ocean only |
| Multi-map state (`0x5f5380` pairs, `0x5f5a94`) | data segment | settler section's head (`0x57393c` family) | unreachable with one map; `0x57393c` is ported as `engine::map_transit` |

Also not modelled: the shared tails `0x51b2xx` (what each exit does after the block), `0x4a3a6f` (350 instructions: the unit goes to the nearest friendly base, called by the next
prologue block `0x50fa48`.., with `0x566c40`, `0x5704a5`, `0x56cddc` under it) and `0x4796d0`.

### Where the unit-AI chain stands (2026-12-17, owner's call next)

**Superseded by [decision 0010](decisions/0010-unit-ai-wiring.md), §What is ported.**

Ported, probed against native `civ2.bak` and **unwired** (steps 64 to 74): the unit AI's entry and generic prologue `0x50ee31`..`0x50fd77` (parts A to F,
`engine::unit_ai`), the stack walkers and sums (`engine::stack_walk`), the AI ship's coast direction (`engine::explore`), go-to-the-coast
(`engine::coast_goto`), the ferrying helpers and port search (`engine::ferry_helpers`, `engine::ferry_search`), the two AI pillage blocks and Automate Settler's
command. The state they need and the engine lacks is in "Wiring prerequisites" above.

Not ported, and **not small**: the role/domain dispatch from `0x50fd77`: air units call `0x50d562` (1,708 instructions), missiles `0x50cdf5` (533), then the role
sections (diplomats from `0x50fe86`, caravans, settlers from `0x516a4b` whose head is the multi-map family, the ferrying entries `0x513464` and `0x514344`), and
the AI note writer `0x4796d0` (311 instructions, called by most of them). Each is a multi-PR subsystem. **Next steps are the owner's call**: full-AI implementation
stays behind the complete playable clients (AGENTS.md), so wiring the original unit AI into the built-in policy (an opt-in policy driving parts A to F and the port
search for one role, goldens unmoved) is a decision, not a default. Lesson: grep the engine for a routine's address before sizing it (`0x4a3a6f` was `engine::go_home`).

## 4. Fixture maintenance

- On 2026-12-13 both parts were uploaded to an owner-only Google Drive folder and
  restored through rclone with the pinned SHA-256. The extracted `CIVTOT/`
  tree and `t14/bak.asm` matched the local inputs byte for byte. All 27
  goldens and the 50-case Sabotage smoke passed with the Drive-restored
  `CIVTOT_HOME`.
- Use the dedicated Google Drive remote for fixture copies. Its credential
  belongs in the local rclone configuration or the cloud setup secret.
  Use the fixture-only configuration as the cloud setup secret. For unattended
  restores, Google Auth Platform must show `In production` for the external
  OAuth app. Refresh tokens issued in Testing for this Drive scope expire after
  seven days. [Google OAuth token expiration](https://developers.google.com/identity/protocols/oauth2#expiration)
- Compare the restored files against the owner install before refreshing
  the snapshot. If it differs, archive `CIVTOT/` and `t14/bak.asm` privately.
  Split into two numbered parts, use the first 16 hex characters of the
  archive SHA-256 for the directory, and upload with
  `rclone copy --immutable`. Download and verify the full SHA-256 before
  switching the restore helper and section 1 to the new digest and path.
