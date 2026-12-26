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

## `docs/evidence/mutations/README.md`

| `scenario-objectives.json` | `crates/tot-kit/src/sav.rs` | `native_scenario_objectives` | 14 |

## `CHANGELOG.md` (Unreleased)

- **Scenarios**: the protagonist and the four objective thresholds are read from the scenario's parameters and kept with the world (#888). Nothing decides by them yet (#856).

## `Makefile` (`py_compile` list)

`tools/scenario_objectives_check.py`

## `docs/scenario-engine-baseline.json`

Stale after the first part: `crates/tot-kit/src/sav.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/movement.rs`, `crates/engine/src/scenario.rs`. Not refreshed; `test_scenario_inventory.py` fails for that alone.
