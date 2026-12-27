# ToTEngine — Civilization II: Test of Time, recreated

An open, native recreation of **Civilization II: Test of Time** for desktop and
browser play, headless all-AI experiments, observation and scenario work.
**ToT scenario compatibility is the project's distinguishing purpose.**

The main game experience reads the user's original ToT resources, including
scenario overrides. The original executable is not needed to run our engine;
no proprietary artwork, maps, saves, sounds or scenarios are distributed.

## Mission

- Play standard games and scenarios in both an ordinary desktop application and
  a playable browser client, backed by the same native Rust simulation.
- Test scenarios headlessly with all civilizations under AI, varying declared
  parameters and comparing reproducible outcomes.
- Observe live games and replays, including scenario events, objectives and maps.
- Recreate ToT's complete UI and controls, with optional QoL and alternative
  settings such as city production queues and rally points.
- Support different, pluggable AIs and evaluate C-evo/Freeciv AI/client/workflow
  reuse without replacing ToT mechanics or scenario semantics.
- Help open, diagnose, test and eventually create/edit scenarios.
- Help record playing and observation sessions, with replay, annotations and
  later audiovisual capture.

These are product targets, not a statement that all are implemented.
[Mission and boundaries](docs/mission.md) · [Delivery plan](docs/plan.md) ·
[Live backlog](BACKLOG.md) · [Planned milestones](docs/milestones.md).

## Play it

There are two routes. They show different versions of the game.

| | Download | Current source |
| --- | --- | --- |
| What you get | [v0.16.0](https://github.com/diegoami/totengine/releases/tag/v0.16.0), the newest release with packaged `totplay` and `totdesktop` (Windows and Linux x86-64) | What is on `main`. [Releases](https://github.com/diegoami/totengine/releases/latest) after v0.16.0 are source only |
| Interface | The earlier toolbar layout | The original's top band, circular overview, menu bar and floating city window |
| Scenarios and saves | Not offered | **Open scenario (experimental)** and the read-only **Inspect ToT save / scenario**; faithful import is not done |
| Demo without a ToT install | Works as unpacked: the artwork pack is included | Needs the Isotrident artwork pack (below) |

With your own Test of Time installation, both routes need only its directory:
enter it on the setup screen or set `CIVTOT_HOME`. No original resources are
included in either. A checkpoint loads only in the version that wrote it.

**Download.** Unpack the archive and run `totplay` (opens your browser) or
`totdesktop` (own window; on Linux it needs the system SDL2 runtime). Leave the
directory blank and press **Start open demo** to try it without ToT.

**Current source.** You need a Rust toolchain; the desktop client also needs
the SDL2 development files (`libsdl2-dev` on Debian/Ubuntu).

```bash
git clone https://github.com/diegoami/totengine && cd totengine
cargo run --release -p totui --bin totplay                          # browser
cargo run --release -p totui --features desktop --bin totdesktop    # window
```

**Watch a scenario play itself**, without a click, in the browser or in the window:

```bash
export CIVTOT_HOME=/path/to/CIVTOT
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1
```

The [user guide](docs/manual.md#watching-from-the-command-line) has the commands for Windows and the other choices.

Scenarios won to a plan, by hand and by a program: [played to win](docs/play/README.md). How to run a scenario step by step, to watch it or to play it: [issue 905](https://github.com/diegoami/totengine/issues/905). Every scenario we use, by age, with its source and its file: [the list](docs/scenarios.md). Who wins which, with which computer players, and the command to watch it: [the guide](docs/scenario-guide.md). The experiments with the computer players, their raw games and what came out: [totengine-lab](https://github.com/diegoami/totengine-lab).

For the demo without ToT, the simplest pack is the `isotrident/` folder of the
v0.16.0 download: point `TOTENGINE_ISOTRIDENT` at it, or copy it beside the
built programs (`target/release/isotrident/`). `tools/prepare_isotrident.py`
builds the same kind of pack from a Freeciv 3.2.7 source tree. The pack is
GPL-2.0-or-later, separate from the MIT engine.

[Launch and controls](docs/playable-clients.md) · [User guide](docs/manual.md) ·
[Changelog](CHANGELOG.md).

## Status

| Available foundation | Current boundary |
| --- | --- |
| Both playable clients: generated single-map games, unit input, founding/research, city management, reports, government and checkpoints; experimental scenario entry in current source | Complete original UI, faithful original-save/scenario import, diplomacy depth and sustained scenario campaigns remain unfinished |
| Headless save/scenario boot and modeled turns/events, deterministic order replay, generated campaigns | A successful parse/boot is not full scenario compatibility; general scenario parameter sweeps and objective-aware reports remain planned |
| Browser observer: live turns, cached replay, full/per-civ views, turn controls and archives | Scenario-specific presentation, complete event/objective inspection and recording integration need further work |
| Versioned built-in opponent and legacy policies | Original-derived research and supported land campaigns are partial; full native AI and external plugins are not shipped |
| Format inspection/diff, order logs, observer archives and replay checkpoints | Full scenario authoring and unified play/observation recording are future programs |

Which release added what is in the [changelog](CHANGELOG.md) and the
`docs/v*-readiness.md` records. The Open demo is a small authored
demonstration, not full redistributable ToT rules; public hosting and a
complete independent rules profile remain separate scope.

Freeciv and C-evo are concrete sources for AI, client and UI-workflow assessment,
not ToT rules oracles. Their playing strength and adaptation cost have not been
benchmarked here. [Source assessment](docs/ai-client-reuse-assessment.md) ·
[Artwork assessment](docs/ui/freeciv-assessment.md) ·
[Reuse policy](docs/prior-art.md).

Scenario inspection has a read-only CLI:
`CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_inventory.py --compact`.
It pins five reference inputs and reports actual capability gaps; it executes
no scripts/game and admits no runtime continuation. See
[inspection](docs/scenario-inspection.md) and the
[conditional entry contract](docs/scenario-entry-contract.md).

## Documentation

| Document | Purpose |
| --- | --- |
| [Mission](docs/mission.md) | Product targets, compatibility, resources and reuse boundaries |
| [Delivery plan](docs/plan.md) | Workstreams, dependencies, sequencing and acceptance |
| [Backlog](BACKLOG.md) | Map to live GitHub programs and story/release conventions |
| [Client design direction](docs/decisions/0009-client-design-direction.md) | **Start here for any client UI work:** the original game is the design target; what is binding and what was provisional |
| [Client packages](docs/ui/client-milestones.md) | Both-client delivery packages and human acceptance (historical v0.11 planning) |
| [User guide](docs/manual.md) | Player guide, with the original game's screens as the look-and-feel reference |
| [Headless campaigns](docs/generated-campaign.md) | Seeded fresh games, AI autoplay and deterministic checkpoints |
| [Browser observer](docs/browser-observer.md) | Live/replay usage, fog modes and stream semantics |
| [Evidence](docs/evidence/README.md) | Measured format/mechanics findings and reproducible checks |
| [Milestone review](docs/milestone-review.md) | Owner-launched independent review and exact-reviewed-SHA releases |
| [Environment](docs/environment.md) | Local toolchain, installation and reference/oracle setup |
| [Initial feasibility study](docs/feasibility.md) | Historical reconnaissance; the current plan supersedes its schedule |

## Development

```bash
# Rust CLI (successor of the Python format probe)
cargo run -- mp /mnt/d/games/CIVTOT/World.mp

# Full local suite; install-backed checks self-skip without CIVTOT_HOME
export CIVTOT_HOME=/mnt/d/games/CIVTOT
make test
make fmt clippy
make evidence-regen  # after an intentional format change

# Python format inspection
python3 tools/totctl.py rules "$CIVTOT_HOME/Rules.txt" -o /tmp/rules.json
python3 tools/totctl.py map "$CIVTOT_HOME/World.mp" -o /tmp/world.png --json /tmp/world.json
python3 tools/totctl.py save "$CIVTOT_HOME/FallRome/ROMFALL.scn" -o /tmp/walk.json
```

The Rust workspace contains `tot-kit`, `engine`, `lua-host`, `totctl` and `totui`.
Original behavior is measured using the owner's installation and an isolated
Wine oracle. Read [its README](tools/oracle/README.md) and
[lessons](docs/lessons.md) before running it. The engine and clients run natively;
Wine is a development reference, not their runtime architecture.
