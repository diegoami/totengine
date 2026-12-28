# Standing goal: work through this list without the owner

> **Since 2026-12-26 this queue belongs to the engine stream (Claude and its sessions).** An agent of the lab stream does not take rows from it: [parallel-work.md](parallel-work.md). Before each new row, look at open issues whose title begins with "Lab:".

For Codex or any other agent that takes over. The owner pastes the prompt at the end, once or many times; everything else is here. The owner wants the work **taken over**, not one task done and reported.

**Goal.** The original's computer players run whole in the policy `original-units-1`: every kind of unit moves by the original's rules, and the policy can be chosen, marked experimental, in both clients. After that, the small client defects.
**Finished** when every row below is `done` or `parked`.

## How a turn goes

1. `git fetch`, read this file on `origin/main`, [STATUS.md](tracks/STATUS.md) and the open pull requests. Setup if needed: `bash tools/cloud_setup.sh`, then `source "$HOME/.config/totengine-cloud.env"` in each shell.
2. A row `in progress`: go on with its branch or pull request. Otherwise take the first row that is `todo`. Set it to `in progress` with the branch name and push that at once, so that a second session takes another row.
3. Finish it as **one result**: probe, port, call it in the game, tests, registries, gate. **A probe alone is not a result**; do not split it off as an item of its own. Several pull requests for one row are fine, the row stays `in progress` until the game uses it.
4. Merge it yourself when the gate below is green. Set the row to `done` with the merge commit, and add one line to the log.
5. Go straight on to the next row. Do not stop to report, ask or wait. Stop only when the list is finished, the session's own limits end it, or a rule under "Never" would be broken.

After every fifth `done` row, first make a check of the whole: full gate on `main`, the eight games, no forgotten branch or pull request, this file and `STATUS.md` true. Repair what is wrong before going on.

## The list

**The goal** (owner, 2026-12-27 and 28): the scenarios of Test of Time play as they are meant to, and they are won, first by hand and then by a program or a character that follows the plan. Our own AIs (`builtin-2`, `character-1`) are for watched games; making them opponents in a person's game is *not* the purpose, and nobody works on it.

| # | Item | Done when | State |
| --- | --- | --- | --- |
| 1 | **E8: Diplomats and caravans in the game** (roles 6 and 7, [probe #848](https://github.com/diegoami/totengine/pull/848), [runtime #849](https://github.com/diegoami/totengine/pull/849)) | their native decisions run in generated games: routes, wonders helped, missions; `builtin-1` no longer moves them | done (`dd969526`) |
| 2 | **E6: notes written outside the unit AI**, called at their places | the city work request and the notes after battles, captures and pillage reach the AI's notes in the game | done (`55feca2c`) |
| 3 | **E4: Settlers in the game** | sites, founding, joining and terrain jobs are native in the game; one owner of standing work ([E4 driver](tracks/fragments/E4-driver.md)) | done (`8fa2e896`) |
| 4 | **E9: ships and ferrying** (`0x5125a8..0x515af3`) | ships carry units over water in generated games ([E9](tracks/fragments/E9.md)) | done (`e433c321`) |
| 5 | **E10: aircraft and missiles** | fighters and missiles fly by the native rules in staged worlds, and the eight games' prerequisites are measured ([E10](tracks/fragments/E10.md)) | done (`40121b04`) |
| 6 | **Governments and research** of the policy: the strategy pass's choice (counted, not done), `0x5f7372` from `0x4709d1`; the original's research choice | both are the original's; whatever stays `builtin-1`'s is named | done (`3552729d`) |
| 7 | **The visits cut off** at the 21st run: 58 in the eight games before production, 485 after | each kind of cause named; ours are fixed, the original's own are shown to be native | done |
| 8 | **The bar of decision 0010**: matched decisions, and 32 seeds at three difficulties ([0010](decisions/0010-unit-ai-wiring.md), the list before "Owner choices") | share of equal decisions and every class of difference are reported; no panic, no missing local; at most twice `builtin-1`'s time | done: 192 games without a panic, speed 0.46 of `builtin-1`'s, no missing local after a repair (`fragments/row8.md`); the default stays `builtin-1` until the owner decides |
| 9 | **E11: scenario starts, and both clients offer the policy**, marked experimental, never preselected | a person can play against it in a new game and a scenario on desktop and in the browser; manual updated; after the lab stream's #855, whose scenario entry it uses if it is there | done; for the Fall of Rome, Hannibal, Roman Civil Wars and Constantine among the scenarios |
| 10 | **E12: Automate Settler for people** (#560) | the native loop works a person's automated Settlers in both clients | done |
| 11 | **Small setup defects**: #784, #785, #787, #788 | each issue's own text; both clients | done (`73233aef`) |
| 12 | **Small rule gaps** from `fragments/S.md`, slice 3: loot after a real civil war, a Palace started when no civ is free, money events stop at 30,000 | probed natively first, then as the original | done (`6c18b4bc`) |
| 13 | **#803**, what is left of it: stale unit bits in the Go To search, the three refusals for computer units | the issue's text; then close it | done |
| 14 | **The box "Continue moving unit?"** in both clients (`fragments/V.md`) | the person is asked, as in the original, instead of our automatic answer | done (`65bf298a`) |
| 15 | **#610**: Show Map Grid, Show Hidden Terrain, zoom presets, Find City | rows of the coverage matrix done in both clients; what needs a capture of the original is named and left | done (`65bf298a`) |
| 16 | **#863**: the first civ to learn Philosophy gets a free advance | the issue's text, probed natively | done (`bf5e8288`) |
| 17 | **#862**: a finished Palace removes the old one | the issue's text, probed natively | done (`bf5e8288`) |
| 18 | **#864 (Lab)**: the Warring States scenario opens with no cities | the issue's text; answered there; **next free session** | done (`47d2ba59`) |
| 19 | **#866**: scenario events with `unit=ANYUNIT` never fire | the issue's text, probed natively | done (`47d2ba59`) |
| 20 | **#865**: a treasury above 30,000 is cut at the start of a turn | the issue's text, probed natively | done (`47d2ba59`) |
| 21 | **Treaties and talks of computer civs**: `0x5294bb..0x529fb8`, `0x5263ac`, `0x526aca` (about 2,270 instructions, static) | treaties age, and computer civs make peace, alliances and war among themselves by the original's rules, in games of the policy | done (`5778a8be`) |
| 22 | **What a civ starts a game with**: in `Original/Ca_Auto2.SAV` most computer civs know an advance at turn 1, ours none | the original's rule for starting advances (and units, gold) by difficulty and seat, probed natively, in new games | done (`bf5e8288`) |
| 23 | **Scenario triggers and actions that the engine lacks**: NEGOTIATION, CITYPRODUCTION, BRIBEUNIT, CITYDESTROYED; MOVEUNIT, Negotiator and others the installed files use | an inventory by installed scenario, then each as the original does it, probed natively; what needs several maps or a spaceship is named and left | done; left by name: TRANSPORT (several maps), ALPHACENTAURIARRIVAL (spaceship) |
| 24 | **#878**: Constantine's own pictures show a purple background | the issue's text, both clients | done |
| 25 | **#875, #874, #876 (Lab)**: the deadline of a scenario, resuming a scenario save, the barbarians' ransom | the issues' texts; answered there | done |
| 26 | **#888 (Lab)**: a scenario's protagonist and its four objective thresholds, read from its parameters and carried to the world | the issue's text; answered there | done |
| 27 | **#890 (Lab)**: the deadline is scored after the turn counter and before the new turn's events | the issue's text; the lab fills the hook | done |
| 28 | **Watch a scenario** (owner, 2026-12-26, first priority): ToTEngine plays a scenario, Fall of Rome first, with computer players in every seat while a person looks on in a client; recording is left to other programs | the game runs from the opening to the deadline of turn 111 and beyond without a touch, suited to be filmed, with the scenario's result | done; the picture goes on being improved |
| 29 | **Terrain the rules close** (`0x54cc29`): the original lets only aircraft and types with flag `0x10` onto it; here a person's and `builtin-1`'s units still walk on. Matters in the Fall of Rome, Hannibal, Roman Civil Wars | a new game asks for it and its journal says so, as with `live-units`; older saves replay | done |
| 30 | **Names of new cities**: the original takes them from `City.txt` by tribe; here a computer civ's city is "Huns 23" | the native rule, in new games that ask for it | done |
| 31 | **What looks foolish in the watched Fall of Rome**: units that should be used up by their attack (the Assassin), the Emperor who stops, armies that walk to and fro | each held against the original's own unit AI; ours repaired, for other policies only in new games that ask | done; the Emperor who stops is the derived noticed byte of decision 0010 and stays |
| 32 | **Bots by civ and scenario** (owner, 2026-12-27): each civ's own version of the Fall of Rome; a bot for each seat of a watched game; an arena that measures line-ups; a plan for "characters" on top of the original's AI | `original-units-1` stays the faithful one; characters only after the owner's word | in progress (`claude/row32-bots-by-civ`) |
| 33 | **Several maps in play** (Warring States: all 120 cities stand on the second map; Midgard: 4 maps) | plan: `tracks/fragments/plan-several-maps.md` | both clients show several maps (#925); next the original's AI on all of them |
| 34 | **Characters**, our own settings for a civ on top of the original's AI (`character-1`): the first settings (temper, holding cities) gained nothing. Now a character follows a plan that was won by playing (`docs/play`): first the West Romans of the Fall of Rome; watched seats first | plan: `lab/characters-plan.md`; owner agreed 2026-12-27 and again 2026-12-28 | West Rome done (#930): 23 of 24 in its final test; next the Falklands, then Hannibal |
| 35 | **Scenarios of all ages** (owner, 2026-12-27): the older scenario files (save versions 39 and 40) of Civ II, Fantastic Worlds and Multiplayer Gold, "Ancient Empires 3500 BC" among them | a table by age, what each needs | in progress |
| 36 | **A scenario guide** (owner, 2026-12-27): every scenario that plays, by age; who wins with which AI, settings and seed; one command to start each win in the browser and on the desktop | `docs/scenario-guide.md` | in progress |
| 37 | **Scenarios play as their authors meant them** (owner, 2026-12-27, FIRST PRIORITY): where a scenario asks for ToTPP's rules (`@COSMIC2`), ToTEngine follows `civ2.exe`, the program with ToTPP, and no longer `civ2.bak` alone; then what ToTPP changes unasked and authors take for granted | #916; a choice at the start, "as the scenario asks" by default, correction bit 2048; games without such rows stay as they are | rows, limits and what ToTPP mends unasked are on `main` (#920, #924, #928, #931); land types that carry others are coming |
| 38 | **Lua scripts of scenarios** (owner, 2026-12-27): Warring States and some of the Scenario League | the API's description in `refs/totpp-api-zerobrane.lua`; scripts shut in, same seed same game | on `main` (#929, #933), experimental; pictures in their boxes are coming |
| 39 | **Won by playing** (owner, 2026-12-27): a scenario is first won by hand against the original's AI, then by a program that follows the plan | `docs/play/README.md` | programs: the Falklands 47 of 48, the Fall of Rome 21 of 24, Hannibal 24 of 24; the American Revolution by hand; Alexander not won |
| - | [PR 845](https://github.com/diegoami/totengine/pull/845), a new policy `settler-1` | *owner decides*: it is an invention, not the original's Settlers; do not merge, do not extend | parked |
| - | Scenario deadlines and objective victories (#856), headless scenario play (#855), walkthroughs (#857), engine comparison (#859, #860) | the **lab stream's**, see [parallel-work.md](parallel-work.md) | not ours |
| - | Spaceship (#97), several maps in play, hotseat, a new version number, making the original AI the default | *owner decides* | parked |

New defects found on the way: file an issue. If it blocks a row, fix it as part of that row; otherwise add a row at the end. Do not add other work.

## When something is in the way

| Situation | Do this |
| --- | --- |
| A choice the documents leave open | Follow the original. If it does not say, take the smallest change that can be undone, label it *engine policy* and write it in the log |
| A document says "deferred" or "wait for the owner" about a row above | This list is newer and decides: do it |
| The gate is red | Repair it. Never push a red `main`. If red after two different attempts, leave the branch pushed, set the row to `parked` with the reason, take the next |
| The original cannot be probed at a place | Static reading, labelled so, and a test of ours; name the gap |
| A row is much bigger than it looked | Cut it into parts inside its row, merge part by part, keep going |
| `main` moved | Merge `origin/main`, repeat the affected tests, and the full gate if play changed |
| Fixtures, network or secret are missing | Rows 11 and 15 can partly go on without them; say in the log what is missing. If nothing can go on, say so and stop |
| CI is queued or slow | Work on; look again before the merge |
| A row needs a person's eyes on the game | Automated client run, list the steps under "To try by hand" in the handoff, mark the row `done` with that note |

## Gate and rules

The method and commands are in [the handoff](handoff-2026-12-25.md), section 5. In short: expected values from the unpatched `civ2.bak`, 1,000 or more native contexts for a decision that has that many (seven chosen cases are not enough), a mutation list that is killed, `make fmt clippy`, the whole `make test`,
the desktop suite and `make check-browser` on the exact commit, CI green. `builtin-1` and `ai-v1` games stay byte for byte unless a row changes a rule for everybody.

**Every row that changes the original AI is also measured** over eight long games (four at a time, some minutes), before and after, and the sums go into its fragment. Do not use shorter games or smaller maps: the weaknesses show after round 400. With `520 tribes` after the policy every civ has its own leader, as in the original; without it all are Romans. Report both.

```bash
cargo build --release -p engine --example original_ai_games
```

```bash
seq 1 8 | xargs -P4 -I{} sh -c 'target/release/examples/original_ai_games "$CIVTOT_HOME/Original/Rules.txt" {} original-units-1 > /tmp/game-{}.txt'
```

Being faithful comes before being strong: a native rule stays even if the numbers fall. But a collapse (civilizations dying out, cities or armies down by a third) has a cause; find it before the merge. "The native Settlers found fewer cities" is a description, not a cause: check first that
**every input the native code reads holds the original's value** in our generated worlds, tile bytes and map tables included.

| Sum of seeds 1 to 8, round 520 | Before production (`f877813a`) | With production and purchases (`6cf3a30b`) | With #824 (`68d4e913`) | **With rows 3 and 6** (`02111c3d`) | **With rows 16, 17, 21 and 22** (`19d04e63`) | **With row 7** (`dd2e6fc6`) | **With the bribe** (`81267ed2`) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Fighters and defenders | 2,073 | 1,283 | 1,172 | 1,330 | 1,870 | 1,914 | 1,956 |
| Ships / Diplomats and caravans | 0 / 0 | 296 / 405 | 375 / 391 | 387 / 67 | 426 / 55 | 447 / 84 | 469 / 72 |
| Settlers | 102 | 465 | 461 | 281 | 444 | 528 | 505 |
| Civilizations alive, of 40 | 33 | 40 | 36 | 20 | 26 | 26 | 26 |
| Cities / population | 418 / 1,575 | 576 / 2,402 | 547 / 2,263 | 243 / 2,458 | 273 / 2,775 | 277 / 2,896 | 281 / 2,901 |
| Buildings / wonders | 827 / 0 | 4,294 / 169 | 3,980 / 168 | 2,406 / 189 | 2,889 / 196 | 3,237 / 201 | 3,095 / 197 |
| Advances | 847 | 1,322 | 1,225 | 1,076 | 1,420 | 1,530 | 1,381 |
| Cities that changed hands | 388 | 242 | 140 | 142 | 107 | 83 | 91 |

550 cities were `builtin-1`'s Settlers; under the original's founding rule these maps hold about 275 (`fragments/row3.md`). Games won before round 520 (three with rows 3 and 6, one each with rows 16, 17, 21 and 22 and with the bribe) count as they stood. The last three columns also have 224, 100 and 68 aircraft; 34,633 of the 37,457 aircraft decisions of the first of them were one game's.

**Never:** print the rclone secret; commit restored files or anything of an installation; tag, release or launch a milestone review; change a save or checkpoint format or the version; make the original AI the default; weaken or skip a test; translate game code of the OpenCiv2 reconstruction; claim to have seen the
original game run; rewrite pushed history; delete branches or close pull requests of others.

## Log

One line per finished or parked row, newest last: date, row, merge commit, what a player or experimenter notices, engine policies chosen, gate counts.

- 2026-12-25: list written after a check of `6cf3a30b`: 1,104 Rust tests passed, 0 failed, 18 ignored; 187 desktop tests; browser, Python and golden steps green.

- 2026-12-25: row 1 done at `dd969526`. The eight 520-round games counted 209 missions and 185 trade deliveries. The generated land driver projects the original advisor as zero and stops short of ocean disembark. The admitted computer caravan arrival delivers a route or passes through. Gate at `9d5d80a9`: 1,110 workspace Rust tests passed, 0 failed, 19 ignored, 186 Python tests and 27 goldens passed, 187 desktop tests passed, 0 failed, 12 ignored, 23 browser paint cases and 25,000 seeded inputs passed, all four CI checks green.

- 2026-12-26: row 2 done at `55feca2c`. City work requests and movement, creation, pillage, capture and battle notes reach the assigned experimental tables. The pathfinder cache starts empty for each road-work search and live refresh uses the surface neighbourhood. The 520-round games grew from 525 to 550 cities and kept 30 civilizations, with zero missing locals. Gate at `50bc6c1b`: 1118 workspace Rust tests passed, 0 failed and 19 ignored, 186 Python tests and 27 goldens passed, 187 desktop tests passed, 0 failed and 12 ignored, 23 paint cases and 25000 seeded browser inputs passed.

- 2026-12-26: row 3 done at `9bacaec7`. The eight 520-round games counted 228 native foundings, seven joins, and 2,957 completed jobs. The driver counts fertile land live and gives standing work to the native dispatcher. Cities fell from 550 to 168 as Settlers founded fewer cities. Civilizations increased from 30 to 33, with zero missing locals. Gate at `97c02963` had 1,122 Rust passes, 0 failures and 19 ignored, 186 Python passes, 27 goldens, 187 desktop passes, 23 browser paint cases and 25,000 seeded browser inputs. All four CI checks were green.

- 2026-12-26: row 4 done at `e433c321`. All eight 520-round games carried passengers under native orders, with 2,346 loaded water steps and 4,107 passenger water steps, no missing locals, and nine extra transport runs. The driver projects water connections from the surface coastline. Gate at `4309ee62` counted 1,126 Rust passes, 0 failures and 19 ignored, 186 Python passes, 27 goldens, 187 desktop passes, 23 browser paint cases and 25,000 seeded browser inputs. All 34 mutations and four CI checks passed.

- 2026-12-26: row 5 done at `40121b04`. Staged worlds exercise fighter recovery, cruise missile attacks and nuclear launches. The generated driver leaves the scenario-only designated civ empty. All eight games stayed below the prerequisites for aircraft and matched the E9 gameplay counts through round 520. Gate at `9f194ae3` counted 1,130 Rust passes, 0 failures and 19 ignored, 186 Python passes, 27 goldens, 187 desktop passes, 23 browser paint cases and 25,000 seeded browser inputs. All 14 mutations and four CI checks passed.

- 2026-12-26: Claude takes over as orchestrator. Rows 1 to 5 read and measured at `3e1fca0f`. Row 3 reopened: the original's Settlers choose sites by the tile's fertility nibble and site bits; `newgame.rs` fills the first with an estimate from food, and `founding.rs` never
  writes either, while the original's founding claims the tiles and clears bit 8 around the city (`removal.rs` undoes it, `scenario/opponent_founding.rs` has measured cases). Rows 4 and 5 stand; their numbers are measured again after the repair.

- 2026-12-26: row 11 done at `73233aef`. "New game…" keeps the remembered world settings, Random land form follows the land mass, the setup screen says "Villages Only", a version 2 setup line has one spelling. Two other differences of the Random buttons are in [the fragment](tracks/fragments/row11.md). Gate at `ed9ec0e3`: 1,136 Rust tests passed, 0 failed, 19 ignored; 190 desktop tests; browser and goldens green.

- 2026-12-26: row 12 done at `6c18b4bc`. After a civil war the loot comes from the half the war leaves; without a free civ the central city starts a Palace; the captured city keeps its Palace through the war; event money stays within 0 and 30,000. New issues #865, #866. Gate at `81415cc9`: 1,140 Rust tests passed, 0 failed, 19 ignored; 190 desktop tests; browser and goldens green; CI green.

- 2026-12-26: row 6 done at `3552729d`. Computer civs of `original-units-1` leave Despotism for Monarchy and mostly the Republic, set their rates each turn and take up advances by the original's rules; a computer civ knows no Anarchy. In the eight games population at round 520 grew from 742 to 1,284 and advances from 784 to 899, with 185 and 165 cities (one game of eight ended by conquest at round 466). The tithes of a Cathedral were wrong for everybody and are repaired. Filed #862 and #863. Engine policies: the research draws come from the policy's own stream; Philosophy's free advance only for this policy. Gate: see STATUS.md.

- 2026-12-26: rows 3, 14, 15, 18, 19 and 20 merged together. **Row 3**: new maps carry the original's site values and foundings claim their land; 1,501 Settler decisions equal the original's; every civ has a leader. Start positions change and saves of generated games of earlier builds are refused. **Rows 14 and 15**: "Continue moving
  unit?" is asked in both clients; zoom levels and Hidden Terrain as in the original. **Rows 18 to 20**: `boot` counts every map (Warring States' cities stand on the second); ANYUNIT and ANYCITY fire; treasuries stop at 30,000. Gate: see STATUS.md.

- 2026-12-26: rows 21, 22, 16 and 17 merged together (`bf5e8288`). **Row 21**: computer civs of the policy meet, make war, peace and alliances and trade advances by the original's rules; with row 22 26 of 40 civs live at the end instead of 20. **Row 22**: worse starts know one to three advances, much worse ones have a second Settlers, as `Original/Ca_Auto2.SAV` shows for all five
  civs. **Row 16**: the first civ with Philosophy gets an advance at once, a person chooses it. **Row 17**: a new Palace removes the old one. Saves of generated games of earlier builds are refused. Open: one road search in 1,000 differs by one gold (`fragments/row16.md`, context 848); 4,849 visits cut off (row 7). Gate at `19d04e63`: 1,194 Rust and 198 desktop tests, 0 failed.

- 2026-12-26: row 25, first part (#882). A scenario's end is its Maximum Turns (+88 of its parameters), shown before it starts; a save of a scenario being played resumes with its own map view, movement and events, and one West Roman order on it replays in a second process
  (`crates/engine/tests/scenario_save_replay.rs`). The lab's native run with a shortened limit agrees with the probe. The ransom (#876) follows on `claude/row25-ransom`. Gate at `0a4dbe4e`: 1,205 Rust and 198 desktop tests, 0 failed.

- 2026-12-26: rows 24 and 25 done. **Row 24**: scenario pictures lose their background by the original's rule, the colour of the corner; found on the way: #885, #886. **Row 25**: the barbarians have their turn as in the original and ask a person for a ransom (#876); both answers equal the original's in 297 positions, and a question left open
  is answered by a second process. Both clients wake them with the first End Turn. Open: the engine runs every civ's city pass before the barbarians' turn, the original each civ's own after it, so a treasury differs by a year's costs when the question comes; barbarian aircraft and submarines rest. Gate at `6453fb55`: 1,215 Rust and 200 desktop tests, 0 failed.

- 2026-12-26: row 7 done, and row 23 as far as #870, #873, `InCapital` and the inventory. **Row 7**: the 21-run limit is the original's own way out of free railroad steps and refusals; of 7,136 visits cut off now, 7,087 equal the original's run by run and 49 differ by the noticed byte alone; 16 faults of ours repaired, four of them for everybody.
  **Row 23**: CREATEUNIT passes over closed terrain; NEGOTIATION forbids talks. The eight games were replayed on the merge and equal the row's own to the last figure. Gate: see STATUS.md.

- 2026-12-26: row 23, third part: Negotiator lifts and renews bans on talks; `Defender Only` and `Map=` are heeded; a new scenario runs the events of its opening turn when its session asks (`opening-events`), as both clients do. The check of the production witness keeps its sessions on the heap. Gate at `7339506b`: 1,234 Rust and 200 desktop tests, 0 failed.

- 2026-12-26: rows 13 and 27 done, row 23 further. **Row 13**: a person's Go To goes round the units that stand there now (1,000 walks equal the original's), when the game asks (`live-units`), as both clients do; #803 closed. **Row 27** (#890): the board of a scenario's deadline is kept before that turn's events, for the lab to score.
  **Row 23**: CITYPRODUCTION, CITYDESTROYED, ModifyReputation. Gate at `49bf843a`: 1,244 Rust and 201 desktop tests, 0 failed.

- 2026-12-26: row 23 done. Scenario events give improvements and open advance groups; a Diplomat or Spy bribes a lone unit in the open, and so do the computer civs of `original-units-1` (#883), 26 times in the eight games: 7,718 of 528,588 visits cut off, 0 missing. Gate at `81267ed2`: 1,250 Rust and 202 desktop tests, 0 failed.

- 2026-12-26: row 10 and the first part of row 9 done. **Row 9**: a person can play a new game against `original-units-1` in both clients, marked experimental, never preselected; its civs send emissaries (demand for gold, cease-fire, peace, war) and the news tells what they did. **Row 10**: Automate Settler (K) works a person's Settlers as the original's unit AI does.
  Merging them showed that an automated unit's meeting would have waited for a talk nobody holds in `builtin-1` games; repaired. Gate at `ae3c91ca`: 1,276 Rust and 211 desktop tests, 0 failed. The owner's priority is now row 28.

- 2026-12-26: rows 8 and 9 done. **Row 8**: 192 long games (32 seeds, three difficulties, two policies) without a panic, `original-units-1` in 0.46 of `builtin-1`'s time; 14 games had a transport that stuck on a missing local, repaired and played again. **Row 9**: the original's AI can be chosen for the Fall of Rome, Hannibal, Roman Civil Wars and Constantine, begun with the plans in their files; 782 of 810 visits equal the original's.

- 2026-12-26: row 28, first version. A scenario or a new world plays itself in both clients ("Watch"), with the original's AI proposed; Fall of Rome runs to its deadline and shows the result as the original does. With the original's AI in all seats West Rome got 36, 16 and 13 objectives with seeds 1, 7 and 23, with the built-in one 16, 13 and 8; 37 are a victory. Gate at `266bf6c2`: 1,305 Rust and 221 desktop tests, 0 failed.

- 2026-12-27: first look at other scenarios, `original-units-1` in every seat, seeds 1 to 6 at `34897477`, objectives at the start and the median at the deadline: Fall of Rome, West Romans 35 to 18, Byzantines 31 to 32, Huns 8 to 24, Vandals 6 to 8.5; Hannibal, Romans 31 to 27.5, Carthage 12 to 18; Roman Civil Wars, Senate 13 to 14, Parthians 7 to 10; Constantine, Eastern Dyarchy 23 to 23, Western 21 to 15, Germans 5 to 10.5. The AI is the same for all; the civs differ by what the scenario gives them.

## The prompt

> Continue with docs/codex-goal.md on origin/main. If work from the last turn is still running, let it finish and carry on from there. Otherwise take the next item that is not "done" or "parked", finish it, merge it yourself, update the table, and go straight on to the next item. Do not ask me anything and do not
> wait for me: when something is in the way, do what that file says. If every item is "done" or "parked", say so and do nothing.
