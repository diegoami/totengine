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
`tools/arena.py` keeps the lines (`run`), counts them up (`table`), holds two line-ups against each other seed by seed (`compare`: exact permutation test up to 16 pairs, bootstrap interval) and names close games and upsets (`watch`). `bench` and `report` are the whole of [the bench](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenario-bench.md): 50 line-ups, 600 games. It plays the Fall of Rome and the all-alike Bronze Age first, with half the seeds, so that `report` can be read after 180 games.

- The arena and `watch_scenario` give the same result for the same seed and line-up (Fall of Rome, seed 7).
- `tools/test_arena.py`: 13 tests of the counting, on games made up there.
- **Played** on `main` `6089c79f`, 600 games, no gaps. The original's AI alone among ToTEngine's own does surely better in all 14 seats asked; the other way round none does surely better and 8 surely worse. Tables, limits and seeds to watch: [the bench](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenario-bench.md).

## Part 4: characters

Steps A and B of [the plan](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md), as the orchestrator passed on the owner's yes. For watching only.

### Step A: the policy `character-1`

- **What it is.** The ported AI of `original-units-1` with a few settings of ours for a civ. It is never called the original's AI: its own name, its own sign ◊ and a line on the page that says so. (The plan's half-filled circle is not among the signs every desktop font has.)
- **A sheet** (`crates/engine/src/character/*.txt`) names the scenario by a fingerprint of its map size, city places, owners and objective flags, and the civs by number. All versions of the Fall of Rome have one fingerprint. Numbers and remarks only, nothing of an installation. `engine::character` describes the lines.
- **Setting 1, temper**: attack, expand and civilize, in place of the leader's. Read wherever the port reads a leader's traits: government, rates, liking, war, talks, worth of an advance, production, Settlers.
- **Where it is taken**: a watched seat (`LineUp`), the arena and `watch_scenario`. `AiPolicy::parse`, which reads saves and options, does not know it; campaigns and a person's game refuse it. No format changed.
- **In the start box**: *Who plays whom…* would offer it for the civs that have settings, and *All characters* chooses it for all of them. Scenarios without a sheet and new worlds do not show it. Nothing chooses it by itself.
- **A new tribe** in the slot does not inherit the settings.

**An empty character is `original-units-1`** (*engine run*): the same order log and the same checksum after every round, to the deadline, in the Fall of Rome, AE 1200 BC, Hannibal and Constantine, for all seats and for one seat (seed 3; `CHARACTER_ROUNDS=204`, five minutes). The suite plays the first four rounds of each. The Visigoths' twelve bench games of `original-units-1` came out as in the bench.

**The temper moves little.** Visigoths 1, 1, 0 instead of 0, 0, 0, their own version, seeds 1 to 12: 0.2 objectives more on average (-0.8 to +1.0), no difference shown.

`tools/arena.py run ... --characters SHEET` and the examples' last argument take another sheet.

### After step A

Two settings were tried and taken out again, holding objective cities and targets for the Huns; then the Visigoths' temper as well, by the orchestrator's decision. No sheet of ours is left, so the clients offer no ◊; the policy, the format of a sheet, the seat and its sign stay. The whole record is in [the plan](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md#6-what-was-tried).

## Part 5: characters made of plans that win

The plan is in [`https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md`](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md#7-characters-made-of-plans-that-win), with the criterion fixed before anything was built.

**Slice 1, the layer.** Two lines more in a sheet, `purse G` and `envoys N`, give a civ a *plan*. A player around the ported AI's (`crates/engine/src/character/layer.rs`) gives the plan's orders at the start of the turn and then hands the turn on. It has no skills yet and gives none. Two questions are asked in the ported code, only of a civ with a plan: the unit loop leaves out its Diplomats if it wants any, and the purchases leave its reserve of gold alone.

*Shown:* a plan of zeros plays the Fall of Rome, the Bronze Age, Hannibal and Constantine to their deadlines with the order log and checksums of `original-units-1` (`CHARACTER_ROUNDS=204`, seed 1; four rounds in the ordinary suite). No sheet is shipped, so no client offers a character. No format of a save, checkpoint or recording has changed.

Rows for `docs/evidence/mutations/README.md` (the first is there with 9):

| List | File | Test filter | Breakages |
| --- | --- | --- | --- |
| `character.json` | `crates/engine/src/character.rs` | `character::` | 17 |
| `character-layer.json` | `crates/engine/src/character/layer.rs` | `character::` | 5 |
| `character-purchases.json` | `crates/engine/src/native_ai/production/purchases.rs` | `native_purchase_leaves` | 2 |
| `character-loop.json` | `crates/engine/src/native_ai.rs` | `character::` | 1 |

**The first character is offered** for watched seats, the West Romans of the Fall of Rome (`crates/engine/src/character/west-rome.txt`), with its own sign ◊ and as "West Romans, our character". *Judged*, engine runs, seeds 6101 to 6160: 54 of 60 won, `original-units-1` in the seat 9 of 60; 16.6 points more on average, *chance alone* under 0.00001. A game a person plays still refuses the policy. For `CHANGELOG.md`: "Watching the Fall of Rome, the West Romans can be played by a character of ours: the original's AI with a plan of ours before it, which sells idle buildings and buys cities with Diplomats."

**Slice 2, the skills.** `crates/engine/src/skills/purse.rs` sells buildings that do not earn their keep, only those a city came with; `skills/envoys.rs` has Diplomats walk to cities, ask and buy, first what was lost. Any policy may call them. Two lines more in a sheet, `pays P` and `sells B...`. `Closer` has three fields more: what each building would sell for, what a city asks a Diplomat of ours beside it, and with whom a treaty forbids harm. A computer's city may now sell by an order as a person's does; no policy but this one gives it.

| List | File | Test filter | Breakages |
| --- | --- | --- | --- |
| `skills-purse.json` | `crates/engine/src/skills/purse.rs` | `skills::` | 9 |
| `skills-envoys.json` | `crates/engine/src/skills/envoys.rs` | `skills::` | 14 |

**The strike from the air, for the British of the Falklands.** `crates/engine/src/skills/strike.rs`: aircraft attack what they can beat and fly home, helicopters take an empty city; a sheet asks for it with `strikes C`. `skills/odds.rs`, `builtin-2`'s, now covers attackers from the air: who rises to meet them, ships that shoot at aircraft, ships caught in port. Battles by land are counted as before. *Judged*, engine runs, seeds 8301 to 8360: 56 of 60 won, `original-units-1` in the seat 33. *Final test*, seeds 8901 to 8924, played once: 23 of 24, that AI 8. Its sheet is `crates/engine/src/character/falklands-british.txt`, for watched seats. For `CHANGELOG.md`: "Watching the Falklands War, the British can be played by a character of ours whose aircraft strike and fly home."

| List | File | Test filter | Breakages |
| --- | --- | --- | --- |
| `skills-strike.json` | `crates/engine/src/skills/strike.rs` | `skills::` | 9 |
| `skills-odds-air.json` | `crates/engine/src/skills/odds.rs` | `skills::` | 5 |

## Texts for the shared files

**`CHANGELOG.md`** (Unreleased): **A bot for each civilization** when a scenario is watched, in both clients: the original's AI or ToTEngine's own, with signs in the legend (row 32).

**`AGENTS.md`**:

> **Bots by seat** (row 32): `engine::lineup::LineUp` is a policy for each seat of a watched game; `native_ai::mixed` keeps the tables and treaties of civs that another policy plays beside `original-units-1`. `tools/arena.py bench` and `report` measure line-ups ([bench](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenario-bench.md)). `character-1` is that AI with settings of ours from a sheet (`engine::character`), for watched seats only; `original-units-1` stays the faithful policy and never has one ([plan](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md)). [Fragment](docs/tracks/fragments/row32.md).

**`docs/evidence/mutations/README.md`**: | `character.json` | `crates/engine/src/character.rs` | `character::` | 9/9 |

| `mixed-bots.json` | `crates/engine/src/native_ai/mixed.rs` | `mixed::` | 12/12 |

**`Makefile`** (`test`): `python3 -m unittest discover -s tools -p 'test_arena.py'` and `tools/arena.py` in a `py_compile` line.

**`docs/scenario-engine-baseline.json`**: characters change `crates/engine/src/human.rs`, `lib.rs`, `movement.rs`, `newgame.rs` and `crates/totui/src/client/scenario.rs`.

## Two points of the picture

- **`^` at the start of a line** of the game's texts is a mark for the layout and is never drawn. *Static*: the box's text routine `0x5585f7` takes one or two of them off (`0x55869e..0x5586cb`); `^` gives the line a line of its own, `^^` centres it as well (`0x559bd3`, `0x559c3e`).
  The watched game's card, the log and the ordinary event box all drew it; none does now. Centring is not done: our boxes set every line at the left.
- **"The Tribe Gallic Warriors"** reads "Tribe Gallic Warriors": an adjective of a scenario's name table loses its article before a unit. The result box keeps the table's words.

### The guide's tables, 2026-12-28

For the changelog: *The scenario guide's tables are played again on the final rules: 30 scenarios that set objectives, 24 games a line-up; The Rise of Rome and World War One are new. Scenarios whose author asks for ToTPP's rules bear a †. A game of Hannibal that the author's own event ends when Hannibal falls counts as lost.*

Counted on `4d5b8244`. Hannibal, Ancient Empires 1200 BC, the Crusades and the Roman Civil Wars were counted on `a3dc3a50`, for a correction changes their games. The other 26: three seeds a line-up on both commits, 270 games, all the same. All 64 games the page names were replayed on `ed19ae1f`. `builtin-2` has no rows yet.

### A road for characters, 2026-12-28

A line `road C...` in a sheet gives cities by slot in the order in which they are to fall; the seat is then played by `builtin-2`'s army and towns, over the sea too, and touches none before its turn (`crates/engine/src/ai/second/road.rs`; `Landing::aim`). Without a road `builtin-2` plays as before. Where enough men stand beside the city whose turn it is to take it on one day, they storm it, though no single attack is worth it. **The Carthaginians of Hannibal** are the first character with a road (`crates/engine/src/character/hannibal.txt`), offered in both clients for watched games: ToTEngine's own army with the author's plan, not the original's AI. *Judged*, engine runs on `bb6ae5a7`, seeds 7101 to 7160: 60 of 60 won by the author's own ending, `original-units-1` in the seat 0; *final test*, seeds 7901 to 7924, played once: 23 of 24 and 0. For `CHANGELOG.md`: "Watching Hannibal, Carthage can be played by a character of ours that follows the author's five parts and wins them." `examples/arena` can add who holds given cities at the end and whether an event ended the game (`ARENA_OWNERS`). No format of a save, checkpoint or recording has changed.

| List | File | Test filter | Breakages |
| --- | --- | --- | --- |
| `builtin-2-road.json` | `crates/engine/src/ai/second/road.rs` | `road` | 12 |

### Handover, 2026-12-29

[`docs/play/handover/characters.md`](../../play/handover/characters.md) for whoever goes on: how a character is made and judged, the seeds that are used up, the guide with one command, the next candidates. New tools, with tests: `tools/character_judge.py` holds a character against `original-units-1` on the same seeds; `tools/guide_again.py` counts the guide, and the lab's experiment 07, on the commit of the checkout. `examples/scenario_facts HOME PART cities` prints the slots a `road` needs. The start box says of Carthage's character that it is ToTEngine's own army.

For the **`Makefile`** (`test`): `python3 -m unittest discover -s tools -p 'test_character_judge.py'`, and both tools in the `py_compile` line.

