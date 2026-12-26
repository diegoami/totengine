# Row 25: Fall of Rome as West Rome (#875, #874, #876)

Row 25 of `docs/codex-goal.md`. Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) under Unicorn; *static* = read in its disassembly; *file* = read in the installed files; *engine run* = our Rust;
*lab report* = seen by the lab in the running original with ToTPP; *engine policy* = our choice. No original game was run here, and the lab's private saves were not at hand.

## #875: which word ends a scenario

The original has two words that we took for one (*native probe*, `tools/scenario_deadline_check.py`: 1,500 contexts and all 46 installed files, each through the loader's fragments, the briefing and the date test for the turns 0..700):

| Word | In the file | Meaning | Written by (*static*) |
| --- | --- | --- | --- |
| `0x60764c` | @672, every file | the turn the first spaceship was launched, -1 before; from then on a turn is one year | a new game (-1), the launch `0x551eb9` |
| `0x5f5ea8` | @88 of the scenario parameters, files with flag 0x40 or 0x80 | Maximum Turns; 0 for none | the scenario editor `0x522964`; every other file clears it (`0x46d730`) |

- **The briefing's end** is the date of turn `0x5f5ea8`, or the number 2000 without a limit.
- **A scenario ends when the turn counter reaches the limit**, right after the round close: the last turn played is the one before. Five turns earlier comes `SCENARIOENDS`. A limit already passed never ends anything.
- **An ordinary game, and a scenario without a limit**, warn in the year 2000 and end in 2020.
- Every installed file has -1 at @672. The limits: Fall of Rome 111 ("Mar 476", as the *lab report* says), Hannibal 204, Roman Civil Wars 164, Constantine 189, AE 1200 BC 150, Midgard 600, Warring States 605.

**What changed.** `tot_kit::CalendarSettings::turn_limit` is now `launch_turn` (the calendar always used it rightly) and there is `maximum_turns`. `WorldState::scenario_limit()` gives the limit, `WorldState::briefing_end()` the date.
Both clients show the span before a scenario starts: "Dec 429 to Mar 476".

**For #856 (lab stream), `victory.rs` is unchanged.** `Game::after_round` returns before the date test whenever flag 0x80 is set, and gives `date_step` a limit of 0. To end scenarios as the original does: drop `|| flags & 0x80 != 0` from that early return and pass
`self.world.scenario_limit().unwrap_or(0)` as the third argument of `date_step`. `ScenarioWarning` and `ScenarioEnd` are then reached. A file whose parameters are not located gives 0 and goes by the years.

## #874: a save of a scenario is not a scenario file

*Native probe*, `tools/scenario_resume_check.py`, 2,000 contexts through the writer, the loader and the round:

- "Save as scenario" sets flag 0x40, every other save clears it. So a scenario file says 0x50 or 0xd0, a save of the game 0x80. All 46 installed files agree with their suffix (*file*).
- The loader treats both alike (0x40 or 0x80 leaves 0x80; 0x40 also clears 0x10 and never stays) and resumes at the player's civ. What differs is that beginning a scenario sets the restart word `0x5d4fa0`: the player's turn-start step and the round's events then run.
  After loading a save neither does.
- The loader goes on with the events in the save, their marks included; it reads the file beside it only if the save has none (*static*). `SCENARIOLOADED` is asked after every load (*static*).

**What the engine does now.** `resume_blocker` refuses scenario files (0x40) and lets saves of the game (0x80) pass; the client's entry `scenario_initialized_current` then uses the saved view. Tiles, units, cities and movement are the save's: for `Scenario/FallRome/429dec.sav` 3,515 tiles, 321 units and 124 cities.
321 is the number the lab decoded from its own save, where the engine had shown 194. One-time events that have happened stay happened.

| Installed save | Now |
| --- | --- |
| Fall of Rome: `429dec`, `810001`, `EDITEST`, `EDITEST2`, `T4PAIR_A`, `T4PAIR_B`, `Va_Auto`; `Hannibal/Hannibal1.sav` | resume, with the saved view |
| `ORACLE1.SAV` (in the root, apart from its event file) | refused: the save carries 64 events, the file beside it none |
| `Hannibal/Ha_Auto*.SAV`, `Midgard/Oc_Auto*.SAV` | refused: event flags (`@INITFLAG`) in the save are not read |
| `ToT_AE-1200BC/Ag_Auto.SAV` | refused: a road multiplier other than 3 |
| Warring States (0x33) | refused: ToTPP's sections and script state are not read |

Also refused by name: `@AND`, `DELAY`, and events that differ in number or kind from the event file.

**Movement.** `civ2.bak` counts a spent byte in thirds. ToTPP counts in the parts its multipliers in `@COSMIC2` need: 15 a move in Fall of Rome (*file*: its autosave holds 15, 30, 45, 60 and road steps of 5). A scenario's save is read in those parts.
*Engine policy*: rounded down to thirds, but a unit that can still move keeps one. The 123 West Roman garrisons that the scenario file left at 3 of 15 so have two thirds of a move.

**Limits.** Only the kind and number of the saved events are compared, not their texts. Ordinary saves keep the older rule for events: a one-time event that has happened can happen again (`Fantasy/Ya_Auto.SAV` has three). After the first order the engine's own sight takes over, as for every save.
The lab's save itself could not be tried; what it alone can show is that its first playable turn opens as the installed `429dec.sav` does.

## #876: the ransom

(See below; its own slice.)

