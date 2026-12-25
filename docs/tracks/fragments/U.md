# Track U fragment: pollution and global warming come into play (#23)

Slice 1, the engine (merged, PR 812), and slice 2, the clients' notices and the manual (last section). Labels: *native probe* = the unpatched `civ2.bak`
(Test of Time 1.1) run under Unicorn; *static* = read in its disassembly; *engine run* = our Rust run. No original game was run in a window.

## What the original's turn does

*Native probe*, `tools/pollution_turn_check.py`, 1,600 contexts, no order assumed: the calls are logged as they happen.

* **City phase** `0x4cb01d`, person's city (432 contexts): growth, totals, production, support, totals, mood, research, **pollution**, upkeep, repairs. The pollution
  uses the intensity of the last totals pass, so not the size or the advances that mood and research have just changed. It draws in 431; in
  the last one difficulty and advances leave no choice and nothing is polluted.
* **Forced anarchy** (45 contexts) refreshes every own city in slot order, so **the last city's intensity** decides the pollution of the city in unrest.
* **Computer civ's city** (368 contexts): the same without pollution and upkeep; it never draws for pollution. The tally is taken **once**, at the second totals pass.
  After a discovery the civ looks at the production of all its cities (`0x4357ec`), but no totals pass runs: `0x4c5289` compares the last city `0x5d75b8` with itself, so an
  unforced call of `0x4c5268` always returns the totals it has. This answers track O's open question.
* **Round close** `0x4702fc` (300 contexts): **barbarians `0x46e6cd`, warming `0x46fa3e`, power `0x46de84`**, history `0x46fdbd`, then the turn number. On turn 0
  only the number changes. Track O's text calls `0x46e6cd` the power ranking; it is the arrivals. The warming
  draws nothing (*native probe*) and the power ranking reads no terrain (*static*), so the order decides no draw; the engine has the original's all the same.
* **Loading** (200 contexts: `0x45f132`, `0x56fcb1`). **The file's live counters are dropped.** The map reader leaves the current map one past the last, so its closing switch to
  map 0 stores the live copy there and takes map 0's row. The row is written at round closes and map switches only, and the writer `0x45f89e` stores the block as it is (*static*):
  what a turn polluted or cleaned before saving is lost on reload. With **four maps** the dropped copy lands in the next tables' first places, which are map 0's: times warmed
  becomes the old pressure, and so on. The engine does the same.
* **Score** `0x486a80` (100 contexts): it reads the rows, not the live copy, so it shows the last round close.
* **Clean-up** (200 contexts): job 9 lowers the live counter by one when the tile is `& 0x82 == 0x80`.

*Static only:* the writer; the editor's own changes of the counter (`0x51eede`, `0x51efc6`); a computer civ that changes its government on a discovery (`0x49d905`) forces a pass, and so
a second tally, for each of its cities, which the engine leaves out because its computer civs change government elsewhere; the globe icon at `0x533298` reads the pressure (`/4`, at most 3).

## What the engine does now

* `WorldState::warming` (`pollution::Warming`) holds map 0's counters, the only map played. It enters the checksum only when a counter is not 0.
* `run_city_phase` and `run_turn` call the rules in the order above; `TurnSummary::pollution` and `TurnSummary::warming` report them. `detonate` and the clean-up job move the counter.
* **The staged scenario rounds keep the older pass** (`run_civ_city_phases`, no pollution, no tally, no draw). With the draws, 23 of the 29 tests in `human/staged_round.rs` fail, because
  every person's city takes one draw a turn; without them all 29 pass and no staged file changed. So **a session played on a staged saved-round recipe has no pollution of cities**; warming, blasts and
  clean-ups do count there. Everything else that plays a round has it.

## Games without a person replay unchanged

*Engine run.* Twelve games of 520 rounds between computers, played by `origin/main` at `c92293c` and by this track, gave the same order log byte for byte (orders, results and every round's checksum) and
the same final checksum: `Original/Rules.txt` with ai-v1 and builtin-1, and the test fixture's rules with builtin-1, seeds 1 to 4 each. No Rust test's expectation changed.

## The one golden that changed

`docs/evidence/fallrome-50turn.txt` (`totctl run` on `ROMFALL.scn`, 50 rounds). The file marks civ 1 as a person's (`human_mask` 2), and nobody plays it there. *Native reason:* `0x4ca17c` runs for every city of a
person's civ and draws `rand()` for the risk before it compares (*native probe*). *Engine run:* round 1 now takes 50 draws where it took 7, one more for each of 43 cities, and all 50 rounds 2,703 where they took 725; no tile is polluted.
With the mask set to 0, `origin/main` and this track give the same 50 fingerprints and 385 draws. No other golden changed.

## What changes for a person's game

* Each living city takes one draw a turn from `combat_rng` (none when the difficulty and the advances leave no choice, `256 - cover <= 1`), one more when it pollutes, one for a reactor in
  disorder below difficulty 5, and those of the blast. Everything later that draws goes differently: battles, huts, barbarians, partial moves.
* **An older save.** Checkpoints replay orders. Six games of a person with one city, saved by `origin/main` at `c92293c`, were opened by this build (*engine run*): the one at turn 20 reopens, those
  at turns 42, 60, 60, 60 and 120 are refused ("checkpoint opponent progression differs", "not awaiting human input"). None reopened differently. No format changed.
* **An old scenario file.** The counters come from the file as the original's loader leaves them, never from counting tiles. The reading of bytes 690 to 1007 is proven by running the loader on 200 authored
  blocks; all 46 readable files of the installation hold only zeros, so no real file confirms it. A file with polluted tiles and a counter of 0 (`Scenario/china`) starts from 0, and its score no longer
  counts those tiles.

## Long games (*engine runs*, `Original/Rules.txt`, builtin-1 for every civ, civ 1 marked as a person's)

*Unaided*, 520 rounds, seeds 1 to 6 with builtin-1 and with ai-v1 (in builtin-1's seed 2 the game ended at round 274): **nothing is ever polluted**. The person's civ ends with 6 to 37 advances and never
becomes industrial at the computer players' pace. So the ordinary path runs, but shows nothing.

*Assisted*, one world (seed 1): at round 150 the person's civ gets all advances but Environmentalism, Fusion Power and the last few, its cities size 12, factories and worked land, renewed with gold every tenth round. "Reactors" also gets a
Nuclear Plant in every second city. The computer player never cleans up.

| Round | No reactors: polluted tiles, pressure, warmings so far | Reactors: the same, and plants gone |
| --- | --- | --- |
| 160 | 26, 11, 0 | 54, 11, 0; 5 |
| 200 | 59, 0, 3 | 68, 0, 3; 6 |
| 280 | 82, 12, 7 | 86, 12, 7; 6 |
| 360 | 83, 7, 12 | 86, 7, 12; 6 |
| 440 | 83, 2, 17 | 86, 2, 17; 6 |
| 520 | 83, 14, 21 | 86, 14, 21; 6 |

The counter equalled the polluted tiles at every row. "Plants gone" counts reactors that vanished from cities the civ kept; the runner did not tell a meltdown from a sale, though the gold was topped up.
Left alone, a badly polluted world warms about every 17 rounds. The runners were scratch programs, not kept.

## Integration levels (supplementary rules, 1), W05

| Level | |
| --- | --- |
| A specification identified | yes (track O) |
| B original behaviour established | yes, native probe, now with the order of the calls |
| C independent Rust kernel | yes, `engine::pollution` |
| D checked against original execution | yes, 2,000 contexts of the rules and 1,600 of the turn |
| E called by the engine | yes, except in the staged scenario rounds |
| F exercised in an ordinary turn or game | yes, engine runs; an unaided computer-paced game of 520 rounds never becomes industrial |
| G exposed in the client | partly: polluted tiles are drawn and can be cleaned; no notice yet (slice 2) |

The references contributed nothing new here; neither was opened.

## Findings, not fixed (outside this track)

1. **An airbase's tile cannot be worked.** *Native probe* and *engine reading*: `worker_availability` (`crates/engine/src/workers.rs`, `improvements & 2`) takes an airbase or a transporter for a city; the
   original asks for `& 0xC2 == 0x02` (`0x57042e`) and lets citizens work it. In worlds with airbases near the city, shields, moods and taxes differed. The `phase` contexts have none. Worth an issue.
2. Files not in the brief: `crates/tot-kit/src/lib.rs` re-exports `SavedWarming`, one word. The brief's `crates/engine/src/sav.rs` is `crates/tot-kit/src/sav.rs`.

## Pinned files changed

`crates/engine/src/lib.rs`, `crates/engine/src/turn.rs`, `crates/tot-kit/src/sav.rs`.

## `docs/evidence/README.md`

In "Pollution and global warming (W05, #23)", replace "the order of these calls in the turn, and" in the *Static* sentence with nothing, and after the paragraph on mutations add:

> **In the turn** (`tools/pollution_turn_check.py`, *native probe*, 1,600 contexts, `pollution-turn.json`): whole city phases `0x4cb01d` (800), round closes `0x4702fc` up to the new turn number
> (300), clean-up jobs (200), loads (200) and scores (100). A person's city pollutes between research and upkeep, with the intensity of the last totals pass (after a forced anarchy the last own city's); a computer
> civ's city tallies once, at the second totals pass; the round close runs barbarians, warming, power, history, and on turn 0 nothing but the number. The loader drops the file's live counters for map 0's row, and
> the score reads that row. `engine::pollution` replays all of them through `run_city_phase`, `finish_round`, `work_terrain_job`, `Warming::load` and `score_inputs` (`native_turn_*`).
> Replaced: notices, views, sound, the blast's animation, the file reads and map memory of the loader, and in contexts with a computer civ's discovery what the advance grants and which item a city picks.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/pollution_turn_check.py --report docs/evidence/pollution-turn.json \
>   --vectors docs/evidence/pollution-turn-vectors.txt
> ```

## `docs/evidence/mutations/README.md`

| `pollution-turn.json` | `crates/engine/src/pollution.rs` | `pollution` | 15 |
| `pollution-turn-phase.json` | `crates/engine/src/city_phase.rs` | `pollution` | 10 |
| `pollution-turn-round.json` | `crates/engine/src/turn.rs` | `pollution` | 7 |
| `pollution-turn-nuclear.json` | `crates/engine/src/nuclear.rs` | `nuclear` | 1 |
| `pollution-turn-clean.json` | `crates/engine/src/terrain_work.rs` | `pollution` | 4 |
| `pollution-turn-score.json` | `crates/engine/src/victory.rs` | `pollution` | 3 |
| `pollution-turn-world.json` | `crates/engine/src/lib.rs` | `pollution` | 5 |

All 45 are killed. `pollution.json` was run again on the changed file: 81 of 81 killed.

## `Makefile` (`py_compile` list)

`tools/pollution_turn_check.py`

## `CHANGELOG.md` (Unreleased, Rules)

- **Pollution and global warming** (#23): a person's industrial cities pollute the squares around them, a Nuclear Plant in a city in disorder can melt down, and a polluted world warms: coasts turn to swamp and
  jungle and some land dries out. Computer civilizations' cities never pollute, as in the original, and games between computers alone are unchanged. The original's messages about it are not shown yet.
  **Games saved by an earlier build may not reopen:** a save replays its orders, and the random numbers now go differently.

## `docs/evidence/openciv2-crosswalk.json`

Row W05, `totengine`: `implementation` "complete" for the engine, clients' notices open; `basis`: "pollution, meltdown, tally, warming and terrain run in the turn, native-checked with the order of the calls"; `evidence`: add
"docs/evidence/pollution-turn.json"; `probes_and_tests`: add "tools/pollution_turn_check.py"; `required_verification`: "none for the rules; the notices in the clients".

## `docs/ui/coverage-matrix.md`, row `MECH/Pollution and global warming`

partial | generation, meltdown, warming and clean-up run in the engine (`engine::pollution`), native-checked; no notice in the clients | evidence §Pollution and global warming | — | [#23](https://github.com/diegoami/totengine/issues/23)

## `AGENTS.md`

`engine::pollution` (W05) is **wired** (track U): `run_city_phase` and `run_turn` call it, the counters are `WorldState::warming`. The staged scenario rounds keep a pass without it (`run_civ_city_phases`). Remove it
from "Kernels of the OpenCiv2 wave that nothing calls".

# Slice 2: the notices in both clients

No rule, default, checkpoint or save format changed. Labels as above; *client run* = our client in Chromium.

## What the person is told

* `human::Notice` gains `Pollution(city)`, `Meltdown(city)`, `WarmingFeared` and `Warmed`, after the turn's discoveries and before the events' gifts: the city phases in their order, then the round close.
* **Nothing unseen is told.** Only the person's own cities; pollution only on a tile that civ has seen; the warming of the played map. Test `pollution_notices_tell_only_what_the_person_can_see`.
* The words are those of the player's `Game.txt` (`@POLLUTION`, `@CHERNOBYL`, `@FEARWARMING`, `@GLOBALWARMING`), ours in the open demo. The box's title is always "Newspaper": the clients' plain box takes a fixed title.
* **Every notice is one line of World > Messages**, like growth and production. **Meltdowns and warming also open one box a turn**, naming at most three meltdowns and counting the rest, before the scenario's event boxes.
* **Different from the original**, which opens a box for each notice, pollution included, and moves the view there. The option that silences `POLLUTION` (bit `0x100` of `0x607642`) is not modelled: the lines are always written.

## How many in a badly polluted game (*engine run*)

A person's Rome with 43 polluting cities (the file below), 12 turns of ending the turn only:

| | Pollution lines a turn | Meltdowns | Warnings and warmings | Boxes a turn | All log lines a turn |
| --- | --- | --- | --- | --- | --- |
| No reactors | 6, 5, 1, 2, 2, 0, 0, 1, 1, 0, 1, 0 | none | warning on turn 3, warming on turn 8 | at most 1 | 6 to 41 |
| Eleven reactors | 4, 3, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1 | 6 on turn 1, 1 on turn 2 | the same turns | at most 1 | 10 to 40 |

So pollution is a small share of the log; growth and production fill it.

## Acceptance: open, the owner's

*Client run:* the route below was driven in Chromium for its first three turns: six meltdowns in one box, one more, then the warning, in the original's words, no page error. The desktop client has the same test through SDL's keys, not a window.
Not tried: a real desktop window, sound (there is none).

**A quick route by hand.** No file of the installation becomes industrial by itself, and `ROMFALL.scn` switches pollution off (scenario flag `0x40`). This writes an assisted copy beside it, from the owner's own file:
`python3 smoky.py "$CIVTOT_HOME" reactors`, with `smoky.py`:

```python
import struct, sys
from pathlib import Path
home = Path(sys.argv[1]); reactors = "reactors" in sys.argv
data = bytearray((home / "FallRome/ROMFALL.scn").read_bytes())
civ = 2944 + 3348 * 1                                   # the West Romans
for advance in (5, 37, 48, 62):                         # Automobile, Industrialization, Mass Production, Plastics
    data[civ + 96 + advance // 8] |= 1 << advance % 8
data[984] = 10                                          # map 0: warming pressure
struct.pack_into("<h", data, 1000, 60)                  # map 0: polluted tiles on the counter
at, count = data.index(b"Roma\0") - 34, struct.unpack_from("<H", data, 700)[0]
for k in range(count):
    city = at + 92 * k
    if data[city + 10] == 1 and struct.unpack_from("<I", data, city + 86)[0]:
        data[city + 11] = max(data[city + 11], 16)      # people
        if reactors and k % 4 == 0:
            data[city + 54 + 2] |= 1 << 5               # Nuclear Plant
flags = at + 92 * count + 1453 + 60                     # the scenario's flags; 0x40 is "no pollution"
print("scenario flags", hex(struct.unpack_from("<H", data, flags)[0]))
data[flags] &= 0xff ^ 0x40
(home / "FallRome/SMOKY.scn").write_bytes(data)
```

1. Setup screen, **Open scenario (experimental)**, `FallRome/SMOKY.scn`, start as the West Romans.
2. **Ctrl+N** ends the turn. Turn 1: the Newspaper box with three meltdowns and "3 more". **World > Messages** has all six and the pollution lines.
3. Two more turns: "Global warming feared!". Turn 8: the warming; coasts of the map change.
4. Move a Settlers unit onto a polluted square, **P**: the square is clean some turns later.
5. The same in the other client. Delete `SMOKY.scn` afterwards. Without `reactors` there are no meltdowns.

## Findings, not fixed

1. **A Go To can hang the game.** *Engine run:* `Scenario/ToT_Constantine/Const.scn` played as civ 5 never gets past turn 4: `WorldState::advance_goto` keeps walking a unit (seen in a debugger). The same run at `c92293c`, before this
   track, stops at the same turn. The cause was not looked for. Worth an issue.
2. `crates/engine/src/pollution.rs` still says in its head comment that the notices are not ported; it was not this slice's file.

## Pinned files changed by slice 2

`crates/engine/src/human.rs`, `crates/totui/src/client/mod.rs`.

## `docs/evidence/mutations/README.md` (slice 2)

| `pollution-notices.json` | `crates/engine/src/human.rs` | `pollution_notices` | 8 |
| `pollution-news.json` | `crates/totui/src/client/news.rs` | `pollut`, with `-p totui` in place of `-p engine` | 12 |

All 20 are killed. `mutation_check.py` runs the engine's tests only; the second list was run with a copy that names `totui`.

## `CHANGELOG.md` (slice 2, Clients)

In slice 1's entry, drop "The original's messages about it are not shown yet." and add under Clients:

- Both clients tell of pollution near your cities, meltdowns and global warming in the original's words (#23): each is a line of World > Messages, and meltdowns and warming also open one Newspaper box a turn. The player guide has a section on
  what pollutes, how to prevent it and how to clean it.

## `docs/evidence/openciv2-crosswalk.json` (slice 2)

Row W05: the clients' notices exist; `required_verification`: "owner acceptance on both clients".

## `AGENTS.md` (slice 2)

`client::news` words and gathers the pollution, meltdown and warming notices (`human::Notice`), one box a turn.
