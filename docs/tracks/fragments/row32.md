# Row 32: bots by civ and scenario

Row 32 of `docs/codex-goal.md`, branch `claude/row32-bots-by-civ`. Labels: *static* = read in the disassembly of the unpatched `civ2.bak`; *file* = read in the installed files; *engine run* = our Rust; *engine policy* = our choice. No original game was run here.

## Part 1: each civ's own version

**What the files are** (*file*). `FallRome/SCN` (and its twin in `Scenario/FallRome`) holds seven files, one for each civ. They are the same world: 146 cities, 710 or 711 units (one more Byzantine unit in five of them). They differ in who the person is, the protagonist, the four thresholds, and the ids of the units.

| File | Protagonist | Decisive victory | Marginal victory | Marginal defeat | Decisive defeat |
| --- | --- | ---: | ---: | ---: | ---: |
| WRE (the same bytes as `ROMFALL.scn`) | West Romans | 42 | 37 | 31 | 26 |
| SAX | Anglo-Saxons | 19 | 12 | 9 | 6 |
| FRA | Francs | 21 | 16 | 11 | 9 |
| VAN | Vandals | 21 | 14 | 11 | 8 |
| VIS | Visigoths | 18 | 13 | 9 | 7 |
| ERE | Byzantines | 55 | 46 | 35 | 26 |
| HUN | Huns | 66 | 49 | 36 | 23 |

- Their author's `FallRome.bat` copies the chosen file up over `ROMFALL.scn`, and `Rules\Rules_<civ>.txt` over `Rules.txt`. The seven Rules differ from each other in one line, `PlayableTribes`, which only ToTPP reads (and one comment). So the `Rules.txt` that lies there plays the same game for each.
- `Hannibal/Part1/Hannibal.scn` has the same bytes as `Hannibal.scn`. The five parts are event files that a person puts in place on the way; "base" and "advanced" differ in Rules and events. `Hannibal.txt`, `Rules.txt` and `events.txt` that lie there now are those of part 1, base. The other choices still need the author's batch files.

**What the original does** (*static*). It keeps two folders: the family's, `0x606a30` (`Original` for these files), and the scenario's, `0x5f5cf8`. The loader takes the second from the path of the opened file, cut at its last backslash (`0x4611de..0x46120a`). Then:

| What | Where | If it is not beside the file |
| --- | --- | --- |
| `RULES.TXT` | `0x418b3c..0x418ba6` | that of `Original` |
| `EVENTS.TXT` | `0x46390b..0x463966` | no events |
| `GAME.TXT` | `0x46120f..0x461296` | the ordinary one |
| pictures (terrain read, others by the same two folders) | `0x43ac74..0x43acf7` | those of `Original` |

Nothing goes one folder up. Opened from `SCN`, such a file plays by the ordinary Rules, without events.

**What the clients did before.** They were not refused, as the row's text says: they opened, with the installation root's `Rules.txt`, the ordinary pictures and no events, and said nothing. Only `examples/watch_scenario` refused.

**What they do now** (*engine policy*). A file whose folder has no `Rules.txt`, below a folder that has one, takes from there what is missing beside it: Rules, events, pictures, texts and city names. The preflight's first line says so and names the folder. The installation's root never lends this way.
Watching begins with the civ the file is for, and the verdict is that civ's.

**Older checkpoints.** One saved from such a file when it still played by the ordinary Rules is bound to those inputs. Loading tries the new inputs, then the old ones, so it goes on as it was (tested).

| Seed 7, `original-units-1` in every seat (*engine run*) | At turn 111, ToTPP's count | Verdict |
| --- | ---: | --- |
| West Romans | 16 of 94 | decisive defeat |
| Anglo-Saxons | 3 of 88 | decisive defeat |
| Francs | 3 of 93 | decisive defeat |
| Vandals | 9 of 91 | marginal defeat |
| Visigoths | 4 of 91 | decisive defeat |
| Byzantines | 25 of 95 | decisive defeat |
| Huns | 23 of 91 | decisive defeat |

The Hun, Vandal and Visigoth files play the same game step for step with the same seed.

**Changed expectation.** `installed_art_shows_no_background_colour` knows the purple paint of `FallRome`'s own sheets, 1,053 pixels. The files in `SCN` are now shown with those sheets, so the same number holds for them.

**To try by hand.** **Open scenario**, `FallRome/SCN/ROMFALL_HUN.scn`: the first line names `FallRome`, the Huns are chosen. **Watch**, then 4 for the fastest speed, to turn 111: the result is the Huns'.

## Part 2: a bot for each seat of a watched game

**What one sees.** The start box has **Who plays whom…** beside the chosen civ, where the original's AI can play the file. Its page lists the civs, each with its bot; a click changes it, two buttons set all. Enter watches, Esc goes back and keeps the choice. By default it is the original's AI for all.
In a game of several bots the head line reads "● the original's AI · ○ ToTEngine's own AI", and the legend shows each civ's sign. With one bot for all there are no signs.
A person who plays still has one kind of opponents. The setup screen has the same page for a new world (**Who plays whom when watched…**), whose civs are still numbers there. It begins with the opponents chosen on that screen and holds for one game.

**In the engine.** `engine::lineup::LineUp` is one `AiPolicy` a seat. It reads and prints as `original-units-1,3=builtin-1`; `watch_scenario` and the arena take that text. A plain `AiPolicy` still works wherever a line-up is asked for.

### What `original-units-1` assumed about the other civs

The original knows two kinds of civ, a computer's and a person's, and so did the port. Before, a civ under another bot would have been taken for one of its own.

| Place | What it took for granted | In a mixed game (*engine policy*, `native_ai::mixed`) |
| --- | --- | --- |
| `NativeAi::civs` | after `take_over_plans`, every living civ | the others' bits are taken out before the first turn. Production, purchases, research, rates, notes and the unit loop ask this mask, so those stay with the civ's own bot |
| Tables of strength, attack and defence, kinds of units, wonders under way | each computer civ's own strategy pass leaves them; only a person's and the barbarians' are worked out for it | worked out once a turn for the others too, on a copy, as a person's are. Without it they would stay for ever as in the file |
| Meetings, war, peace, alliance, exchange of advances | both sides are computers under the same rules | unchanged: the original's rules settle it for both, by the tables |
| Ageing of treaties, grudges and contacts | each computer civ does it for its own side at its turn | done for the others as well, once a turn |
| A peace is kept by both, or broken by the original's step | the unit AI does not attack under a treaty without ending it | `builtin-1` sees no treaties. Its battle now ends them and there is war, by the original's rule for a battle (`0x541ef8`, `0x53ac50`). A capture ended them already |
| A new tribe in a slot | its tables are cleared at its first turn | the same for the others |

The others' treaties and tables are done before the first of the original's own civs in each turn. A civ that moves earlier in the round than that one is met with last turn's tables, as a person's civ is.

A civ born of a civil war or a new tribe takes the bot of its seat.

**Games of one bot are unchanged.** Nothing above runs without such a civ, and the fingerprint has a new byte only with one. `watch_scenario` on the Fall of Rome, seed 7, prints for both bots what it printed before.

| Fall of Rome, seed 7, turn 111 (*engine run*) | West Rome's objectives | Cities that changed hands |
| --- | ---: | ---: |
| the original's AI for all | 16 of 94 | 179 |
| the same, West Rome `builtin-1` | 4 of 85 | 190 |
| `builtin-1` for all, the Huns the original's AI | 3 of 89 | 262 |
| `builtin-1` for all | 13 of 86 | 431 |

### Left as it is

- `builtin-1` makes no use of a peace or an alliance and never offers one. Civs of the original's AI may exchange advances with it and ally with it, until it attacks.
- `builtin-1` steps onto an ally's city as a rest, not an attack, as every unit does here.
- Whether the original would treat such a neighbour this way cannot be asked: it has none.

### What a mixed game with a person would need (for the owner)

Not done, because it changes a format.

1. **The save.** Its line `policy` names one policy, and `restore` builds every opponent from it. A line-up would need a new version of the checkpoint for those games only, for example with the text above. Older saves and games of one bot would keep theirs.
2. **Talks.** In such a game a meeting of the person with any civ opens the original's talk, also with a civ of `builtin-1`, which keeps no peace. Either those civs get no talks (as with `builtin-1` alone), or the talk is held and the next attack breaks it. The first is the honest one.
3. **News** of the computer civs' moves is told for the whole game or not at all; it would have to hold for both kinds.
4. **The start box** would use the page for playing as well, without the person's own seat, and scenario experiments and the MCP entry would take a line-up.

Size: about 300 lines, half of them tests of saving and loading (*estimate*).

**To try by hand.** **Open scenario**, `FallRome/ROMFALL.scn`, **Who plays whom…**, click the Huns' bot, Enter. The legend shows ○ for the Huns.

**Mutations**: `mutations/mixed-bots.json` 12 of 12 killed, and the one line of `strategy.rs` that works out the others' tables. A first run left one alive (the others' own counts); the test now asks for it.


## Part 3: the arena

`examples/arena.rs` plays a scenario to its deadline for many seeds side by side and prints a line of JSON a game: line-up, seed, objectives and cities of every civ at the start, every tenth round and at the deadline, each verdict, and `gaps`, the count of reads of anything unwritten (`HumanSession::unported_reads`, 0 in a sound game). Civs are numbers and no file is named, so nothing of an installation is in it.
`tools/arena.py` keeps the lines (`run`), counts them up (`table`), holds two line-ups against each other seed by seed (`compare`: exact permutation test up to 16 pairs, bootstrap interval) and names close games and upsets (`watch`). `bench` and `report` are the whole of [the bench](../../lab/scenario-bench.md): 50 line-ups, 600 games. It plays the Fall of Rome and the all-alike Bronze Age first, with half the seeds, so that `report` can be read after 180 games.

- The arena and `watch_scenario` give the same result for the same seed and line-up (Fall of Rome, seed 7).
- `tools/test_arena.py`: 13 tests of the counting, on games made up there.
- **Played** on `main` `6089c79f`, 600 games, no gaps. The original's AI alone among ToTEngine's own does surely better in all 14 seats asked; the other way round none does surely better and 8 surely worse. Tables, limits and seeds to watch: [the bench](../../lab/scenario-bench.md).

## Part 4: characters

Steps A and B of [the plan](../../lab/characters-plan.md), as the orchestrator passed on the owner's yes. For watching only.

### Step A: the policy `character-1`

- **What it is.** The ported AI of `original-units-1` with a few settings of ours for a civ. It is never called the original's AI: its own name, its own sign ◊ and a line on the page that says so. (The plan's half-filled circle is not among the signs every desktop font has.)
- **A sheet** (`crates/engine/src/character/*.txt`) names the scenario by a fingerprint of its map size, city places, owners and objective flags, and the civs by number. All versions of the Fall of Rome have one fingerprint. Numbers and remarks only, nothing of an installation. `engine::character` describes the lines.
- **Setting 1, temper**: attack, expand and civilize, in place of the leader's. Read wherever the port reads a leader's traits: government, rates, liking, war, talks, worth of an advance, production, Settlers.
- **Where it is taken**: a watched seat (`LineUp`), the arena and `watch_scenario`. `AiPolicy::parse`, which reads saves and options, does not know it; campaigns and a person's game refuse it. No format changed.
- **In the start box**: *Who plays whom…* offers it for the civs that have settings, and *All characters* chooses it for all of them. Scenarios without a sheet and new worlds do not show it. Nothing chooses it by itself.
- **A new tribe** in the slot does not inherit the settings.

**An empty character is `original-units-1`** (*engine run*): the same order log and the same checksum after every round, to the deadline, in the Fall of Rome, AE 1200 BC, Hannibal and Constantine, for all seats and for one seat (seed 3; `CHARACTER_ROUNDS=204`, five minutes). The suite plays the first four rounds of each. The Visigoths' twelve bench games of `original-units-1` came out as in the bench.

**The temper moves little.** Visigoths 1, 1, 0 instead of 0, 0, 0, their own version, seeds 1 to 12: 0.2 objectives more on average (-0.8 to +1.0), no difference shown.

`tools/arena.py run ... --characters SHEET` and the examples' last argument take another sheet.

### Step B: holding objective cities

**It does not help, and is taken out again.** The setting is built, tested (32 of 32 mutations) and measured in commit `b8875820`; the code after it does not have it. This is its record.

`CIV hold M N MEANS`: an objective city that counts one is to have M defenders, one that counts three N. Means, one or more: `stay` (the best defenders inside are left out of the unit loop), `build` (a city short of them builds one), `send` (soldiers within six steps come); with `near` only while an enemy's soldier is within three steps. All of it happens between the ported strategy pass and the unit loop (`native_ai/hold.rs`); no ported function changed.

**Tuning**, seeds 1 to 12, objectives of the civ against `original-units-1` on the same seeds (*engine runs*). The 30 trials are all listed. The last two lines pinned units of the defending role only; that was a trial state and is not in the code.

| Means | West Rome, mean difference (M N) | Byzantium |
| --- | --- | --- |
| `stay build` | -5.4 (1 2), -7.9 (2 3), -3.4 (3 6) | -0.5 (2 3) |
| `stay` | -4.2 (1 2), -2.5 (3 6) | |
| `build` | -1.1 (1 2), -2.2 (3 6) | -5.2 (2 3) |
| `near stay build` | -5.7 (2 3), -5.1 (3 6) | |
| `near stay` | -4.5 (2 3), -2.7 (3 6) | |
| `near build` | -1.5 (2 3), -4.6 (3 6) | **+1.4** (2 3) |
| `near stay build send` | -6.8 (2 3) | -1.4 (2 3) |
| `near stay send` | -7.7 (2 3) | -2.4 (2 3) |
| `near build send` | **+0.5** (2 3), -2.7 (3 6) | -0.3 (2 3), -4.4 (3 6) |
| `near send` | -0.8 (2 3) | -2.4 (2 3) |
| `stay build`, defending role only | -3.2 (1 2), -6.6 (3 6) | |
| `stay`, defending role only | -4.4 (1 2), -5.2 (3 6) | |

**Judged** on seeds 101 to 124, which the tuning had not touched, on engine code `0c75a80f`: the best form of the tuning, and the plan's own form (`stay build`), each civ in its own version.

| Civ and form | Median | Mean difference | 95 in 100 | Better, worse | Chance alone | Won, stalemate, lost |
| --- | --- | ---: | :---: | :---: | ---: | --- |
| West Rome, `2 3 near build send` | 23.5 to 31 | +5.4 | +1.3 to +9.7 | 14, 7 | 0.021 | 3, 7, 14 (before: 1, 3, 20) |
| West Rome, `3 6 stay build` | 23.5 to 26 | +2.0 | -1.5 to +5.7 | 12, 10 | 0.309 | 0, 2, 22 |
| Byzantium, `2 3 near build` | 30 to 30 | -0.1 | -2.9 to +2.9 | 11, 12 | 0.960 | 0, 6, 18 (before: 0, 7, 17) |
| Byzantium, `2 3 stay build` | 30 to 32.5 | +0.7 | -2.4 to +3.8 | 13, 9 | 0.704 | 0, 5, 19 |

The first line is one "likely" among four questions, and `original-units-1` did badly on just these seeds: a mean of 23.0 against 29.5 on seeds 1 to 12. So one more comparison was fixed before it was played, that form alone on 60 fresh seeds:

| | Median | Mean difference | 95 in 100 | Better, worse | Chance alone | Won, stalemate, lost |
| --- | --- | ---: | :---: | :---: | ---: | --- |
| West Rome, `2 3 near build send`, seeds 201 to 260 | 28 to 28.5 | +0.6 | -2.4 to +3.6 | 28, 30 | 0.730 | 5, 16, 39 (before: 6, 14, 40) |

The gain did not come again. Over all 84 unseen pairs it is +2.0 with a standard error of 1.3.

**Why.** Looked at afterwards, turn by turn, in seeds 1 to 12 and in the 84 unseen games (*engine runs*):

- **West Rome's game is decided by the Huns.** Its objectives go with theirs at a correlation of -0.82. Where the Huns end with 20 or more (35 of 84 games) West Rome has 16.9 on average, in the other 49 games 31.1. With the best form of holding the Huns get there in 32 of 84 and the two averages are 19.4 and 31.9: nearly the same two kinds of game, nearly as often.
- **They come by one door.** In the two bad games of seeds 1 to 12 (6 and 10) the Huns take Narona by turn 13, later Ravenna, Mediolanum and Genua, and West Rome's soldiers fall from about 100 to 21 and 41. In the others they stay out of Italy, though Narona falls in four of them too, and the army grows to between 101 and 142.
- **Garrisons are thin everywhere**: of 120 objectives lost in those twelve games 105 had one soldier or none at the round's start. But most of those are the same outlying places in every game, and two or three guards more in each of two dozen cities do not close the one door. Where the Huns did attack in strength, cities with four defenders fell as well (seed 12 with holding, Ravenna and Genua).

A single game spreads by about seven objectives, so an effect of less than about three would not have been seen here.

### Instead: targets for the Huns (step C), within two rounds of tuning

As the Huns decide the Fall of Rome, the next trial was theirs. **It does not help either, and is taken out again**; it is commit `e8bea618`, with its tests.

`7 target K V`: after the civ's strategy pass a note to attack, worth V, for the K objective cities of its enemies nearest to its own. The original's pass writes such notes for foreign cities with a worth of 2 to 4 and sends idle attackers by them; so nothing ported changes.

Tuning on seeds 1 to 12, the Huns' version, mean difference to `original-units-1`: +5.9 (3 4), +1.8 (3 12), +5.3 (8 12), +7.6 (1 30); then +2.9 (2 30), +3.8 (1 99), **+11.2** (3 30), +7.0 (1 12). All eight were better, most likely because of the seeds: the Huns of `original-units-1` have 8.6 on average there, and 13.6 to 14.2 on those below.

Judged with `3 30`, both rows fixed before they were played:

| Seeds | Median | Mean | Mean difference | 95 in 100 | Better, worse | Chance alone | Won, stalemate, lost |
| --- | --- | --- | ---: | :---: | :---: | ---: | --- |
| 101 to 124 | 17 to 11.5 | 14.2 to 14.2 | +0.0 | -5.5 to +5.2 | 10, 12 | 1.000 | 0, 2, 22 (before: 0, 0, 24) |
| 201 to 260 | 10.5 to 4.5 | 13.6 to 13.4 | -0.2 | -4.4 to +4.2 | 29, 30 | 0.938 | 1, 3, 56 (before: 0, 1, 59) |

### What is left, and what was learned

- `character-1`, its sheets, its seat and sign stand (step A). The one setting is the temper, which shows nothing in twelve seeds; the only character is the Visigoths'.
- **Twelve seeds are too few to tune on here.** Twice the best form of the tuning, and once even 24 unseen seeds, promised a gain that 60 more did not have. A next trial should tune on 60 or more seeds, about four minutes for each form on four cores.
- Not tried: retaking a lost objective soon, and guarding the one door into Italy instead of every objective.

## Texts for the shared files

**`CHANGELOG.md`** (Unreleased): **A bot for each civilization** when a scenario is watched, in both clients: the original's AI, ToTEngine's own or, where one is written, a ToTEngine character, with signs in the legend (row 32).

**`AGENTS.md`**:

> **Bots by seat** (row 32): `engine::lineup::LineUp` is a policy for each seat of a watched game; `native_ai::mixed` keeps the tables and treaties of civs that another policy plays beside `original-units-1`. `tools/arena.py bench` and `report` measure line-ups ([bench](docs/lab/scenario-bench.md)). `character-1` is that AI with settings of ours from a sheet (`engine::character`), for watched seats only; `original-units-1` stays the faithful policy and never has one ([plan](docs/lab/characters-plan.md)). [Fragment](docs/tracks/fragments/row32.md).

**`docs/evidence/mutations/README.md`**: | `character.json` | `crates/engine/src/character.rs` | `character::` | 9/9 |

| `mixed-bots.json` | `crates/engine/src/native_ai/mixed.rs` | `mixed::` | 12/12 |

**`Makefile`** (`test`): `python3 -m unittest discover -s tools -p 'test_arena.py'` and `tools/arena.py` in a `py_compile` line.

**`docs/scenario-engine-baseline.json`**: characters change `crates/engine/src/human.rs`, `lib.rs`, `movement.rs`, `newgame.rs` and `crates/totui/src/client/scenario.rs`.

## Two points of the picture

- **`^` at the start of a line** of the game's texts is a mark for the layout and is never drawn. *Static*: the box's text routine `0x5585f7` takes one or two of them off (`0x55869e..0x5586cb`); `^` gives the line a line of its own, `^^` centres it as well (`0x559bd3`, `0x559c3e`).
  The watched game's card, the log and the ordinary event box all drew it; none does now. Centring is not done: our boxes set every line at the left.
- **"The Tribe Gallic Warriors"** reads "Tribe Gallic Warriors": an adjective of a scenario's name table loses its article before a unit. The result box keeps the table's words.
