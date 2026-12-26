# Rows 26 and 23: a scenario's objectives (#888), CREATEUNIT's ground (#873), NEGOTIATION (#870)

Rows 26 and 23 of `docs/codex-goal.md`. Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) under Unicorn; *static* = read in its disassembly; *file* = read in the installed files; *engine run* = our Rust;
*lab report* = seen by the lab in the running original with ToTPP; *engine policy* = our choice. No original game was run here.

## #888: protagonist and objective thresholds

**What the original does** (*native probe*, `tools/scenario_objectives_check.py`: 1,500 contexts and the 46 installed files, each through the loader's fragments and then the whole score routine `0x486a80` for the civs 0..7):

| Word of the scenario parameters | RAM | Meaning |
| --- | --- | --- |
| +90 | `0x5f5eaa` | the protagonist's civ; 0 for none |
| +92 | `0x5f5eac` | decisive victory at this many objectives or more |
| +94 | `0x5f5eae` | marginal victory at this many or more |
| +96 | `0x5f5eb0` | marginal defeat at this many or fewer |
| +98 | `0x5f5eb2` | decisive defeat at this many or fewer |

- The first that holds is taken, in the order decisive victory, marginal victory, **decisive defeat, marginal defeat**, else a stalemate. The static reading in the issue is confirmed, equality included.
- The protagonist's objectives decide for everybody; every other civ takes the opposite verdict. Without a protagonist each civ is measured by its own objectives, and nothing is mirrored.
- **All this only with flag 0x80 and bit 2 of the option word +0.** Without that bit the score is the ordinary one, whatever the thresholds say.
- The loader reads the words of every file with flag 0x40 or 0x80, saves of a running scenario included, and clears them for any other.

**What the engine has now.** `tot_kit::ScenarioObjectives` (`protagonist_word`, the four thresholds, `protagonist()`), read by the existing parameter decoder into `SaveFile::objectives` and carried to `WorldState::scenario_objectives`.

| Value | Means |
| --- | --- |
| `None` | nothing to read: an ordinary or generated game, or a file cut short before the end of the block |
| `Some` with `protagonist_word` 0, `protagonist()` = `None` | read, and the scenario names no protagonist |
| `Some` with zeros | read, and they are zeros (Midgard; Warring States) |

**Files** (*file*, and the original's loader over them): `ROMFALL.scn`, `Scenario/FallRome/429dec.sav` and every other save of it hold 1, 42, 37, 31, 26. The other seats of Fall of Rome have words of their own, Hannibal 6, 45, 40, 26, 15; the Roman Civil Wars and AE 1200 BC name no protagonist.

**For the lab stream (#856), a trap:** `civ2.bak` counts one point for a city with `0x04` in its flag byte +9 (`CityState::flags & 0x0400_0000`), and wonders only with bit 4 of the option word. The 34 of the *lab report* cannot come from that: West Rome has 10 such cities in the saves after the first round (11 in the scenario file).
It has eight more cities with `0x10` in the same byte (`0x1000_0000`), which the installed `Game.txt` calls "City Major Objective 3 pts." and which only ToTPP counts (its patch "City major objective", on in the installed `TOTPP.ini`). 10 + 3 x 8 = 34 (*file* and arithmetic; ToTPP's code was not run).
The thresholds of Fall of Rome are made for that count: the unpatched original gives West Rome a decisive defeat from the start. Whoever adjudicates has to say which count it uses.

`crates/engine/src/victory.rs` is unchanged. The verdicts of all eight civs stand in every line of the vectors, so that the lab's port can be tested against them.
The words are not in the world's checksum, so that no checksum moves; a scenario session is bound to its file's bytes. No save, checkpoint or recording changes.

## #873: where CREATEUNIT puts a unit

**What the original does** (*native probe*, `tools/create_unit_check.py`: 3,010 runs of the whole handler `0x4d2102`, creation of the unit replaced):

- It goes through the locations in order and takes the first that will do. **Terrain that the rules close to units ("yes" in the last column of `@TERRAIN`) will not do**, whatever the unit: land units, aircraft, and ships where the ocean itself is closed. An own city on such terrain does not help. Only a type with the flag `0x10` of `@UNITS_ADVANCED` may stand anywhere.
- First location closed, second ordinary land: the unit stands on the second. All locations invalid: no unit, and the action ends.
- **A ship on ocean is placed whoever is there**, foreign units included. Every other unit is kept off tiles with units of another civ.
- InCapital needs no valid location: the unit goes to the capital even if all are invalid.

**What changed** in `WorldState::can_place`: the closed terrain; the ships; and units that are dead no longer block a tile. (A killed unit keeps its place in our table; the original asks the tile, which holds none.) The preflight no longer lists the gap.

**What it means for older games.** By its rule this can change how a scenario replays. In what is installed it changes nothing that could be found:

- *File*: of the 1,549 locations on map 0 in the seven scenarios read, 26 lie on closed terrain, all in the Roman Civil Wars and all for Bedouins, whose type has the flag.
- *Engine run*: old and new rule side by side at every placement, one seed each: Fall of Rome to turn 27, Roman Civil Wars to 33, AE 1200 BC to 30, Constantine to 36. 287 locations asked, no difference. Midgard, Hannibal, Fantasy and the Hun seat of Fall of Rome did not get past their first turn in that harness and are not covered.

Ordinary and generated games have no CREATEUNIT.

**Left open:** the engine still wants a valid location for InCapital. The replay counts those 56 cases by name. It lies outside `can_place`, and correcting it could change replays of scenarios that use InCapital (Fantasy, Midgard, Roman Civil Wars).

## #870: what NEGOTIATION governs

**The trigger is a prohibition** (*native probe*, `tools/negotiation_check.py`; that nothing else asks is *static*). The evaluator `0x4d3450(talker, listener)` says whether the two may talk.

- A clause that matches forbids the talk, **with an empty action list just as with actions**, and also when its JUSTONCE is spent. The first match ends the search; its actions run each time the question is put.
- Names, `ANYBODY`, the three types and the masks (bit = leader number in `@LEADERS`) are read as `Macro.txt` says, but `ANYBODY` with type `Human` never matches. The direction counts.
- **Asked at four places, and only there:**

| Place | With a matching clause |
| --- | --- |
| the list of civs a person may talk to, `0x4274c0` | the civ is not in it |
| a civ chosen from it, `0x4279fc` | the box `PEACENOBETRAY` ("Do you take us for fools? ...") |
| the window of a talk, `0x45049b` | does not open |
| two civs meet, `0x526b15` | nothing happens, not even first contact |

- One state three ways, 400 meetings: without events, and with clauses for other pairs only, the outcome is the same to the byte; with a clause for the pair, no word of the state changes. Example pairs: Reds to Blues with that clause is forbidden, Reds to Greens with the same clause goes on.
- **Not asked:** a computer civ's own turn to speak (`0x529fbd`), its demands (`0x52b2a4`), and **an ally's call for help** (`0x44b355`).

**The lab's observation agrees with this.** The Byzantine emissary who invoked the alliance and then offered gold shows the boxes `DEMANDHELP` and `HELPBONUS` of `0x44b355`. It is called when an ally goes to war, here with the Visigoths, and Byzantium and the Visigoths have no clause.
With both clauses between the person and the ally loaded, the probe gets the audience, `DEMANDHELP`, `HELPBONUS` and `DIDNTHELP`, and not one question to the evaluator. (That the running game took this way is concluded from its texts, not observed.) ToTPP puts a hook of its own at the four places; it asks the original first and can only forbid more (*static*).

**In the engine.**

- **The person's peace talks** are the one contact that corresponds. A barred civ stays among the known contacts, but talks are not offered (`KnownContact::peace_talks_available`), and `Command::BeginTalks` is refused. As West Romans in `ROMFALL.scn` four civs could be asked for peace; only the Francs are left (*engine run*).
- **Computer civs among themselves: no such place in a scenario.** `builtin-1` has no diplomacy, and `original-units-1`, which has, refuses scenarios. `WorldState::talk_forbidden` is ready for the day it plays them; its place is the head of `WorldState::talk`.
- **No audiences either:** no computer civ addresses a person in the engine.
- **A clause's own actions do not run.** The original runs them whenever it puts the question, so even on opening the list; no installed scenario gives a clause any. The preflight names NEGOTIATION as a gap only for clauses that have actions.
- The box `PEACENOBETRAY` is not shown, because the choice is not offered.

**Older checkpoints** with talks that a clause now forbids replay as they went, byte for byte; only new talks are refused. No new command, no format change.

| Integration level | #888 | #873 | #870 |
| --- | --- | --- | --- |
| B original behaviour established | native probe | native probe | native probe; who asks is static |
| C independent Rust | yes | yes | yes |
| D checked against original execution | 1,500 contexts, 46 files | 3,010 contexts | 1,009 event files, 3,015 questions |
| E called by the engine | booted world; the verdict is #856's | every CREATEUNIT | the person's peace talks |
| F exercised in an ordinary turn or game | installed files | installed scenarios | Fall of Rome's first turn |
| G exposed in the client | no | no gap line in the preflight | no button for a barred civ |

## Expectations that changed

None of the existing ones. `event_gaps_name_unsupported_triggers_and_actions` gained a case. No golden changed.

A sixteenth mutation of `negotiation.rs`, without the test of the trigger's keyword, survived and is not in the list: no other trigger has a `talker`, so it changes nothing.

## Not tested

A running original game; ToTPP; network games; locations on other maps; the action Negotiator, which changes the masks; the rest of row 23 (inventory, CITYPRODUCTION, BRIBEUNIT, CITYDESTROYED, MOVEUNIT and others).

## To try by hand

Both clients, **Open scenario**, `FallRome/ROMFALL.scn` as West Romans, F3 (Known contacts): only the Francs have a Talk button.

## Registry texts

## `docs/evidence/README.md`

After "The end of a scenario (#875)" add:

> ### A scenario's protagonist and objective thresholds (#888)
>
> [`scenario-objectives.json`](scenario-objectives.json), [`scenario-objectives-vectors.txt`](scenario-objectives-vectors.txt) and [`scenario-objectives-files.txt`](scenario-objectives-files.txt) retain 1,500 contexts and the 46 installed files, each through the loader's fragments and the whole score `0x486a80` for eight civs.
> The scenario parameters hold the protagonist (i16@90, 0 for none) and the thresholds of decisive victory (@92), marginal victory (@94), marginal defeat (@96) and decisive defeat (@98). They decide only with bit 2 of the option word @0. The unpatched original does not count major objectives (city byte +9, `0x10`); ToTPP does.
> Replayed by `native_scenario_objectives_vectors` and, on the installed files, by `installed_files_keep_their_objectives`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_objectives_check.py --report docs/evidence/scenario-objectives.json --vectors docs/evidence/scenario-objectives-vectors.txt --files docs/evidence/scenario-objectives-files.txt
> ```

In "Event actions: ...", under **CREATEUNIT**, replace the item "A location is valid when:" and its three points with:

> - A location is valid when its terrain is open to units (`0x57073a`: the rules' last `@TERRAIN` column, or the type's flag `0x10`), for every kind of unit, and
>   - a ship is on ocean, whoever is there, or in the owner's city with flag 0x80;
>   - any other unit is not on ocean (air excepted), not in another civ's city, and no other civ's units are there.

There also drop "The impassable-terrain test is not modelled.", replace "InCapital then moves the unit" with "InCapital, with or without a valid location, moves the unit", and add at the end:

> [`create-unit.json`](create-unit.json) and [`create-unit-vectors.txt`](create-unit-vectors.txt) retain 3,010 runs of the whole handler (#873). Replayed by `native_create_unit_vectors`, which counts 56 cases where the engine's InCapital still wants a valid location.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/create_unit_check.py --report docs/evidence/create-unit.json --vectors docs/evidence/create-unit-vectors.txt
> ```

Under "**Still unsupported:**" replace the item "Native NEGOTIATION and Negotiator event integration. ..." with "The actions of a NEGOTIATION clause, and the action Negotiator (see §NEGOTIATION)." After §"Words of an event file (#866)" add:

> ### NEGOTIATION (#870)
>
> [`negotiation.json`](negotiation.json) and [`negotiation-vectors.txt`](negotiation-vectors.txt) retain 1,009 event files read by the original's parser and 3,015 questions to its evaluator `0x4d3450`; the report adds the four places that ask it, 400 meetings `0x526aca` three ways each, and an ally's call for help `0x44b355`, which does not ask.
> A matching clause forbids the talk, with or without actions. Replayed by `native_negotiation_vectors`; on the installed files by `fall_of_rome_forbids_the_west_romans_most_talks`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/negotiation_check.py --report docs/evidence/negotiation.json --vectors docs/evidence/negotiation-vectors.txt
> ```

## `docs/evidence/mutations/README.md`

| `scenario-objectives.json` | `crates/tot-kit/src/sav.rs` | `native_scenario_objectives` | 14 |
| `create-unit.json` | `crates/engine/src/effects.rs` | `native_create_unit` | 17 |
| `negotiation.json` | `crates/engine/src/negotiation.rs` | `native_negotiation` | 15 |
| `negotiation-talks.json` | `crates/engine/src/human/diplomacy.rs` | `a_scenario_may_forbid_peace_talks` | 4 |

## `CHANGELOG.md` (Unreleased)

- **Scenarios**: the protagonist and the four objective thresholds are read from the scenario's parameters and kept with the world (#888). Nothing decides by them yet (#856).
- **Scenario reinforcements** no longer appear on terrain the rules close to units; ships appear at sea whoever is there, and units killed earlier no longer block a place (#873).
- **A scenario can forbid talks** (#870): the civs its NEGOTIATION events bar no longer offer peace talks. Talks in older checkpoints replay as they went.

## `Makefile` (`py_compile` list)

`tools/scenario_objectives_check.py tools/create_unit_check.py tools/negotiation_check.py`

## `docs/scenario-engine-baseline.json`

Stale after the first part: `crates/tot-kit/src/sav.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/movement.rs`, `crates/engine/src/scenario.rs`. Stale after the second as well: `crates/engine/src/effects.rs`, `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`, `crates/engine/src/human/diplomacy.rs`.
Not refreshed; `test_scenario_inventory.py` fails for that alone. Its note on CREATEUNIT ("Handler 0x4d2102: ...") should say that closed terrain is tested.

## `docs/codex-goal.md`, `docs/tracks/STATUS.md`

Row 26: done. Row 23: #873 and #870 done, the rest open. Log line: "Rows 26 and 23, first part: a scenario's protagonist and objective thresholds are read and kept with the world; CREATEUNIT passes over terrain the rules close; NEGOTIATION is a prohibition of talks and governs the person's peace talks."
