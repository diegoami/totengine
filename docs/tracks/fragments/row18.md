# Row 18: scenario gaps (cities on the second map, ANYUNIT, the treasury's yearly limit)

Issues #864 (Lab), #866 and #865, rows 18 to 20 of `docs/codex-goal.md`. Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) under Unicorn; *static* = read in its
disassembly; *file* = read in the installed files and checked for consistency; *engine run* = our Rust; *engine policy* = our choice. No original game was run.

## #864: Warring States has its cities on the second map

**Cause.** The `0x33` files are read correctly; the zero was ours. All cities stand on the file's **second** map (map 1). The engine plays map 0 only and keeps the others as dead slots, and
`totctl boot` counted the living without saying so.

**What the reading rests on** (*file*; `civ2.bak` does not read version `0x33`):

| File | Cities (header) | On map 1 | Different tiles | City bit on the tile | Tile's owner is the city's | Live units map 0 / map 1 |
| --- | --- | --- | --- | --- | --- | --- |
| `Warring States.scn` | 120 | 120 | 120 | 116 | 120 | 1,321 / 120 |
| `Hu_Auto.SAV` | 120 | 120 | 120 | 116 | 120 | 1,305 / 120 |
| `deiYan.sav` | 122 | 122 | 122 | 122 | 122 | 1,318 / 122 |
| `deiQin.sav` | 132 | 132 | 132 | 132 | 132 | 1,503 / 132 |

Every name is valid, every coordinate a real tile, every unit type is below 189, every home city exists. Units, civs, maps and calendar were established in #331.

**New: ToTPP's section list** (*file*). Where a classic save has its `EVNT` block (1,953 bytes after the cities with one human leader; Midgard), a `0x33` file has a `u32` count and that many
sections: `u32` length, four capitals, the bytes. Then the file ends or `EVNT` follows. All four files frame to their last byte: `UNIT` 10,585 (one byte 189, then 56 for each of the 189 unit types),
`LAND` 273 (twelve place names with coordinates on map 1), and in `deiYan`/`deiQin` `LUAE`, the saved Lua state (5,472,530 and 5,477,285). The contents are not decoded further.

**What `boot` says now** (also the MCP tool `save_summary`), after `units / cities`, which still counts what is played:

- a file with several maps: a line for each map (live units, cities, cities on a city tile and on their owner's tile), then `not supported : playing more than one map; ...`;
- a `0x33` file: a `not supported` line for each ToTPP section, or that the data does not frame, and one for an `events.lua` beside the file;
- a file with one map and an older version: nothing new.

**What does not work:** a Warring States game with its cities. That needs several maps in play, which the owner has parked; the map `boot` plays holds armies only.
The scenario preflight already said how many units and cities are left out.

`parse_sav` and `engine::boot` are unchanged, so every file is read as before: over the 47 installed saves and scenarios the report of 38 is byte for byte the same, and 9 with several maps (Fantasy 2, Midgard 3, Warring States 4) only gain lines (*engine run*).

## #866: the words that mean "any" in an event file

**What the original does** (*native probe*, `tools/event_words_check.py`: 3,111 event files read by the original's own parser, then its own evaluator or action):

| Word | Meets | In | Elsewhere |
| --- | --- | --- | --- |
| `ANYBODY` | every civ | `attacker`, `defender`, `talker`, `listener`, `receiver` of RECEIVEDTECHNOLOGY (each living civ in turn); NOSCHISM's `defender` (#799) | an ordinary name: a city called Anybody is met by `city=Anybody` |
| `ANYUNIT` | every unit type | `unit` | the same |
| `ANYCITY` | every city | `city` of CITYTAKEN | the same |
| `SOMEBODY`, `EVERYBODY` | any civ 1..7, all together | `who` of CHECKFLAG; `EVERYBODY` in FLAG too | nobody |
| `ANYONE`, `ANYTHING`, any unknown name | nobody | | |

- Capitals do not matter, nor do blanks or a comment after the word.
- **No action takes a wildcard** but FLAG (`EVERYBODY`): `receiver`, `whom`, `who`, `owner` given `ANYBODY` reach nobody. MOVEUNIT takes `ANYUNIT` (*static*, `0x4d2858`); the engine has no
  MOVEUNIT. CREATEUNIT given `ANYUNIT` goes on with type -2, the bytes before the unit table.
- **An unknown unit name makes the parser refuse the whole file**, and the scenario then has no events (the refusal is probed, 189 files; its consequence is *static*, `0x463966`). An unknown civ or city is
  accepted and matches nothing.
- **A unit name means the first type that bears it.** The installed Hannibal has two types called Hannibal; events name the first.
- `FLAG who=EVERYBODY` (or no `who`) sets civs 7 down to 1, **not the barbarians**. The registry said eight civs; the loop at `0x575904` runs seven times.
- NEGOTIATION stops at the first event that acts, and `talker=Anybody` with `talkertype=Human` never acts (12 cases in the report). The engine does not fire NEGOTIATION, so nothing is changed there.

**What was wrong here:** one test for all parameters that knew `ANYBODY` and `ANYONE`. So `unit=ANYUNIT` and `city=ANYCITY` never matched, and `unit=ANYBODY`, `city=ANYBODY` and `ANYONE` always did.

**What changed:** `events.rs` gives each kind of parameter its own word; `combat.rs` names a killed unit only if the name means its type; FLAG leaves the barbarians out (nothing can read their word).

**In ordinary play:** every UNITKILLED and CITYTAKEN goes through `EventEngine::fire`. Tested by orders (`orders_reach_the_events_of_any_unit_and_any_city`: an attack, an occupation).

**The installed scenarios** (*file*, with the engine run `shipped_events_of_any_unit_and_any_city_are_met`):

| Scenario | Events | What happens now |
| --- | --- | --- |
| Midgard | 9 UNITKILLED with `ANYUNIT` | each is met. Seven, one for each civ that kills a barbarian unit and knows advance 44, tell a text once; one tells a text after the first death while flag 25 is off; one makes a barbarian Barrow Wight three turns after **every** death while flag 25 is off |
| Roman Civil Wars | 21 CITYTAKEN with `AnyCity` | each is met. 19 give the captor Slaves for every city taken; two belong to the Gauls' collapse (a text; the Negotiator action is not in the engine) |
| Hannibal, parts 2 and 5 | 4 MOVEUNIT with `ANYUNIT` | nothing: MOVEUNIT is not in the engine. The issue named UNITKILLED; the files say MOVEUNIT |
| Hannibal, all parts | UNITKILLED with `unit=Hannibal` | only the first type of that name is met, no longer the second |

No installed file says `ANYONE`, and none gives `ANYBODY` to a `unit` or `city`.

**Engine policy.** A file with an unknown unit name keeps its other events; only that event never matches. CREATEUNIT with `ANYUNIT` makes nothing. A type beyond the original's 80 is named like the others.

## #865: the limits of a treasury at the turn start

**What the original does** (*native probe*, `tools/treasury_limit_check.py`: 3,000 runs of the whole `0x4725c8`, its callees replaced and recorded): the civ whose turn starts keeps at most 30,000; a debt below -16,384
becomes 30,000 as well; any other debt becomes 0. The barbarians and persons are treated alike, the other civs are not touched. It stands before the unit upkeep `0x471cdf` and the city pass `0x4709d1`, so a year's taxes may stand
above the limit until the next turn start. The round calls it once for each living civ 0..7 (*native*, `editions/case-F04-turn-order.json`), except the one whose turn a loaded game resumes.

**What changed:** `WorldState::limit_treasury` (`treasury.rs`), one call at the head of `civ_city_phases` (`turn.rs`). Every round of play goes through it (`Game::close_turn` calls `run_turn`; the staged scenario rounds by
`run_civ_city_phases`), for people, `builtin-1` and `original-units-1`.

**Engine policy.** The engine's round close runs the starts of all civs together, as it did before; dead civs are limited too, which nobody can see.

**How often it matters** (*engine run*, treasuries after each of 520 rounds):

| Highest treasury of any civ, seed | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `original-units-1` | 2,171 | 3,240 | 2,032 | 2,636 | 2,757 | 2,078 | 2,251 | 2,511 |
| `builtin-1` | 12,304 | 7,232 | 3,603 | 4,194 | 6,468 | 8,327 | 6,513 | 3,309 |

No civ came near the limit: none above 20,000 and none below 0 in any round of either policy; the highest is 12,304, about 41 % of the limit. The eight `original-units-1` games are byte for byte the same with and without
the rule (at `2862041` of `main`), so the sums of the usual table do not move.

| Integration level | #866 | #865 |
| --- | --- | --- |
| A specification identified | `Macro.txt` | none consulted |
| B original behaviour established | yes, native probe | yes, native probe |
| C independent Rust | yes | yes |
| D checked against original execution | yes, 3,111 event files | yes, 3,000 turn starts |
| E called by the engine | yes | yes |
| F exercised in an ordinary turn or game | orders in tests; shipped files in an install test | rounds in tests; no long game reaches the limit |
| G exposed in the client | nothing new to show | nothing new to show |

## Expectations that changed

- `capture.rs`, two test scripts said `city=ANYBODY`; they say `city=ANYCITY` (native: `ANYBODY` is an ordinary name there).
- **No golden changed.**

## Saves

No format and no version changes. A save or checkpoint stores orders and replays them. One comes to another world, and can be refused, if it was played with an event file in which `ANYUNIT` or `ANYCITY` stands in UNITKILLED or CITYTAKEN
(installed: Midgard, Roman Civil Wars) and such an event was met; if a second "Hannibal" fell; if an event said `ANYONE`, or `ANYBODY` for a unit or city; or if a treasury stood above 30,000 or below 0 at a round's end. All others load as before.

## Not tested

A running original game; several maps; NEGOTIATION, CITYPRODUCTION, BRIBEUNIT, ALPHACENTAURIARRIVAL and CITYDESTROYED in play (the engine does not fire them); the contents of ToTPP's sections; `0x33` files of another scenario or
with more than one human leader (`boot` then says that ToTPP's data is not framed).

## `docs/evidence/README.md`

After "ToTPP 0x33 framing (#331)", add:

> ### Warring States: cities on the second map (#864)
>
> All cities of the four Warring States files stand on map 1: 120, 120, 122 and 132, each on a tile of its own whose owner nibble is the city's owner. The engine plays map 0, so a booted world has
> none; `totctl boot` lists the records of each map and names what is left out. 1,953 bytes after the cities (one human leader) stands ToTPP's section list: `u32` count, then `u32` length, a
> four-letter name and the bytes (`UNIT`, `LAND`, `LUAE`), up to the end of the file or the classic `EVNT` block. The `LUAE` lengths of §T0-7 are 4 bytes short.
> Re-derived by `crates/totctl/tests/boot_maps.rs`.
>
> ### Words of an event file (#866)
>
> [`event-words.json`](event-words.json) and [`event-words-vectors.txt`](event-words-vectors.txt) retain 3,111 event files read by the original's parser `0x4d3e44` and asked by its evaluators or run by its dispatcher; 189 more were
> refused for an unknown unit name. `ANYBODY` (`0x4d1240`), `ANYUNIT` (`0x4d139e`) and `ANYCITY` (`0x4d3a12`) are wildcards, each in its own kind of parameter; elsewhere they are names. `ANYONE` names nobody. A unit name means the first
> type that bears it. Replayed by `native_event_words_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_words_check.py --count 300 --report docs/evidence/event-words.json --vectors docs/evidence/event-words-vectors.txt
> ```
>
> ### The limits of a treasury at a turn start (#865)
>
> [`treasury-limit.json`](treasury-limit.json) and [`treasury-limit-vectors.txt`](treasury-limit-vectors.txt) retain 3,000 runs of `0x4725c8`: before the unit upkeep the civ's gold is cut to 30,000, a debt below -16,384 becomes 30,000, any
> other debt 0; civ 0 like the others. Replayed by `native_treasury_limit_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/treasury_limit_check.py --report docs/evidence/treasury-limit.json --vectors docs/evidence/treasury-limit-vectors.txt
> ```

In the section on event flags, replace "no `who=` or Everybody means all eight civs, 7 down to 0, the barbarians included" with "no `who=` or Everybody means civs 7 down to 1, not the barbarians (`0x575904`, native, §Words of an event file)".

## `docs/evidence/mutations/README.md`

| `boot-maps.json` | `crates/tot-kit/src/coverage.rs` | `boot_maps`, with `-p tot-kit -p totctl --lib --test boot_maps` after the list | 17 |

| `event-words.json` | `crates/engine/src/events.rs` | `native_event_words` | 19 |
| `treasury-limit.json` | `crates/engine/src/treasury.rs` | `treasury` | 12 |
| `treasury-limit-turn.json` | `crates/engine/src/turn.rs` | `treasury` | 4 |

`tools/mutation_check.py` takes cargo arguments after the list, in place of `-p engine --lib`.

## `CHANGELOG.md` (Unreleased)

- **`totctl boot`** says how many units and cities a file holds on each of its maps, and names what is not supported: further maps, ToTPP's own sections, Lua events (#864).

- **Scenario events** with `unit=ANYUNIT` or `city=ANYCITY` fire, as in the original (#866): Midgard's and Roman Civil Wars' do now. `ANYONE` is no longer a wildcard; the original never knew it.
- **Every treasury** is cut to 30,000 gold at the start of its civilization's turn, as in the original (#865).
- A saved game in which one of these happened can be refused; all others load.

## `Makefile` (`py_compile` list)

`tools/event_words_check.py tools/treasury_limit_check.py`

## `docs/scenario-engine-baseline.json`

Stale: `crates/engine/src/events.rs` (#866) and `crates/engine/src/turn.rs` (#865). Not refreshed. `crates/totctl/src/main.rs` changed too; the baseline names it but pins no hash. In the note of `actions.FLAG`, "sets all eight civs" should read "sets civs 1 to 7".

## `docs/codex-goal.md`, `docs/tracks/STATUS.md`

Rows 18, 19 and 20: done, with the merge commit. Log line: "Rows 18 to 20: `boot` counts the records on every map and names what is not supported (Warring States' cities stand on the second map); `ANYUNIT` and `ANYCITY` match in scenario events, `ANYONE` does
not; every treasury is cut to 30,000 at its civ's turn start."

