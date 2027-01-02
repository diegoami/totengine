# Scenarios played to win

**Stuck with an AI that does not win? [Common fixes, and how to try them](common-fixes.md).**

[Campaign tools and replay diagnostics](campaign-tools/README.md) · [City care for custom players](campaign-tools/city-care.md) · [Alexander and Babylon retry instructions](campaign-tools/validation.md)

One seat of a scenario is played as a person would play it: first by hand, turn by turn, with a diary; then a program
is written that follows the plan by itself, and it is judged on games nobody has looked at. The other seats are played by
the original's AI (`original-units-1`).

**To play with one of them: [playing together](together.md).** The program proposes, you decide, and the game's record makes the program better. [`players.json`](players.json) lists the programs, what they won and what each can be used for.

**To go on with this work: [the handover](handover/player.md)**: how to play, how long it takes, how a program is judged, which seeds are used up, the next step for each scenario.

**The judgements below hold for the old order of a round**, in which all cities were worked at its end. New games since correction 1099511627776 (2^40) work each civilization's cities as its turn begins, as the original does; the records name their corrections and are played again as they were. [What it changes](../tracks/fragments/first-city-turn.md).

| Scenario | Seat | Difficulty / barbarians | By hand | The program | Read |
| --- | --- | --- | --- | --- | --- |
| **Standard games**, a new world each time (no scenario) | any of the five sides, normal map | Prince (2) / Restless Tribes (2) | not played by hand | **35 of 48**, all by spaceship, on fresh seeds 66001 to 66048 with the sides mixed and the engine of 2027-01-02; the version before it 27, the original's AI in the same seat and the idle seat none | [judgements, how a game goes, what practice taught](standard-games.md) |
| Ancient Empires 1200 BC | Egyptians, Sea Peoples, Babylonians, Assyrians, Greeks | 2 Prince / Raging Hordes (3) | not played to the end by hand | Better than the original's AI without winning: 20.2, 17.6, 21.9, 11.9 and 6.2 points on average in 24 fresh games a side, that AI 9.4, 8.0, 6.2, 0.6 and 4.4; 30 are needed, one game of 120 had them. It is that AI with four [common fixes](common-fixes.md) | [plan](ae1200/strategy.md), [how it was judged](ae1200/judged-five-sides.md), [an older version](ae1200/judged.md) |
| Ancient Empires 3500 BC | All seven seats | Prince (2) / Roving Bands (1), staged | Babylon 5/7 at the deadline. Four other seats reached 2/7 in practice. Persia and the Minoans held 1/7. | Advisor-assisted hand practice and replay comparisons | [Prince review reports](ae3500-prince-review/README.md) |
| Ancient Empires 3500 BC, five-year turns | All seven seats | Prince (2) / Roving Bands (1), side-specific events | Greece, Egypt and Persia reached 2/7 in unfinished runs. | Bounded city-care trials on matched checkpoints. | [Walkthrough and saved positions](ae3500-five-year/README.md) |
| Ancient Empires 3500 BC | Six non-Babylonian seats | Prince (2) / Roving Bands (1), staged | Six hand openings to T40, three to six cities | No new automation | [Plans and records](ae-openings/README.md) |
| The American Civil War | Confederates (6) | 2 Prince / Roving Bands (1) | not played by hand | **24 of 24** (15 decisive) on fresh seeds 28601 to 28624; the original's AI in the same seat 7. It is that AI with three [common fixes](common-fixes.md) | [plan](civil-war-south/strategy.md), [how it was judged](civil-war-south/judged.md) |
| The American Revolution | British (6), Americans (5), French (3), Iroquois and Allies (7) | Prince (2) / Roving Bands (1) | British hand win under earlier settings | The standard AI qualified as a partner for the French (**14/24**) and Iroquois (**21/24**). The American judgement missed with 9/24. The British stopped after practice. | [Prince results](american-revolution/README.md) |
| Alexander the Great | Macedonian Greeks (1) | Chieftain to Prince / Restless Tribes (2) | Four Warlord attempts, best 20/29 | Development wins on Chieftain (2) and Warlord (1), none on Prince | [Walkthroughs](campaign-climb/diary.md) · [Readiness checks](campaign-climb/README.md) |
| Ancient Empires 3500 BC | Assyrians | 5 Deity / Raging Hordes | Opening only | 0/24 on seeds 23501–23524. No second capital. | [plan](ae3500/strategy.md), [diary](ae3500/diary.md), [judgement](ae3500/judged.md) |
| Ancient Empires 3500 BC | Babylonians (2) | 2 Prince / Roving Bands (1), separate copy | **Marginal Victory**, seed 20030. Held 5/7 from turn 241 through 352. | ae_babylon 0/24, best 4/7. Both controls 0/24. | [ten points](ae3500-hand/strategy.md), [diary](ae3500-hand/diary.md), [result and replay](ae3500-hand/judged.md) |
| The Rise of Rome | All seven seats | Prince (2) / Restless Tribes (2), difficulty override | Earlier [Deity practice](rise-of-rome/diary.md) | Five civilizations won in Prince practice. The Ptolemaic plan won **14 of 24** fresh games, against 0 of 24 for the standard AI. Another program, the standard AI with three [common fixes](common-fixes.md), won **12 of 24** with the Carthaginians and **15 of 24** with the Romans ([judged](rise-of-rome/judged-romans.md)). By [peace and wonders](rise-of-rome/peace-and-wonders.md) the Seleucids won **24 of 24, all decisively**, and the Macedonians **19 of 24** ([judged](rise-of-rome/judged-peace.md)). That AI alone won none. | [plan](rise-of-rome/carthage-seleucids.md), [judgement](rise-of-rome/judged-carthage-seleucids.md) · [Prince practice and replays](rise-of-rome/prince.md) · [Ptolemaic judgement](rise-of-rome/prince-judged.md) |
| The Great War, Zeus, Hidden, WW79, The Mongol Horde, East Wind, The Fall of Rome (the Byzantines' version) | Ten sides in all | Prince (2) / the author's barbarians | not played by hand | **15 to 24 of 24** by the standard AI as it is; each beside what a seat without orders wins on the same seeds: [the judgement](standard-partners.md) | [how it plays](standard-beside.md) |
| The Falklands War | British | 0 Chieftain / Villages Only | decisive victory (seed 1) | **24 of 24**, all decisive, on fresh seeds 10001 to 10024 and the engine of 2026-12-28; the original's AI in the same seat 12. Before: 24 of 24 on seeds 1001 to 1024, 23 of 24 on 7001 to 7024 (7003 lost). Since then the original's AI plays more like the original: 24 of 24 on 1001 to 1024 again (one of them marginal), 23 of 24 on fresh seeds 8001 to 8024 (8014 lost) | [plan](falklands/strategy.md), [diary](falklands/diary.md), [how it was judged](falklands/judged.md) |
| The Fall of Rome, by the ToTPP rules it asks for | West Romans | 5 Deity / Raging Hordes | not won by hand | **21 of 24** (19 decisive) on fresh seeds 27401 to 27424 and the engine of 2027-01-01, which works cities as each turn begins and where neighbours mind our troops; the program of before in the same games 14. Before: 10 of 12 (5 decisive) on fresh seeds 26101 to 26112 and the engine of 2026-12-31, no controls run. Before: **16 wins in 19 completed games** on fbab9f1d (stopped early, controls not run). Earlier **23 of 24** (19 decisive) on fresh seeds 5001 to 5024 and the engine of 2026-12-28; the original's AI in the same seat 2. Before: 21 of 24 on seeds 4001 to 4024 (12 decisive), and 19 of the same 24 (14 decisive) on the rules of 2026-12-28; the original's AI in the same seat wins 4 of the same 24. Before, without those rules, 23 of 24 | [plan](rome/strategy.md), [how to start and win](rome/how-to-start-and-win.md), [diary](rome/diary.md), [how it was judged](rome/judged.md) |
| Alexander the Great | Macedonians | 0 Chieftain / Villages Only | not won | not won: 7 points on each of four development seeds, 21 needed; Macedonia makes too few shields to take and hold what counts | [plan](alexander/strategy.md), [diary](alexander/diary.md) |
| Alexander the Great | Macedonian Greeks (1) | 5 Deity / Restless Tribes (2) | **0/2**. Seed 20001 reached 17 and finished with 3 on turn 150. Seed 20002 reached 14 and lost on turn 138. Victory required 21. | Hand records only | [Replay guide](alexander-hand/README.md) · 20001 [diary](alexander-hand/diary-20001.md) [orders](alexander-hand/hand-20001.orders) · 20002 [diary](alexander-hand/diary-20002.md) [orders](alexander-hand/hand-20002.orders) |
| Alexander the Great | Macedonian Greeks (1) | 0 Chieftain override / Restless Tribes (2) | **Stalemate**. Seed 20003 reached 21 on turn 65 and finished with 18 of 29 on turn 150. Victory required 21. | Hand record only | [Replay guide](alexander-hand/README.md#chieftain) · [diary](alexander-hand/diary-20003.md) · [orders](alexander-hand/hand-20003.orders) |
| Alexander the Great | Macedonian Greeks (1) | Chieftain (0) override from Deity (5) / Restless Tribes (2) | **Advisor-assisted marginal victory**, 21/30 at T150 on 31001 | Training seed reproduced, two transfer losses, unjudged | [diary](alexander-assisted/diary.md) · [plan](alexander-assisted/strategy.md) · [verification](alexander-assisted/judged.md) · [orders](alexander-assisted/31001.orders) |
| Hannibal, by the ToTPP rules it asks for | Carthaginians | 4 Emperor / Villages Only | decisive victory, 46 of 46 points (seed 31), **first of five parts only**; the record is to be watched at commit `00fc4a2` | with the author's parts as they follow by his events: **23 of 24** on seeds 3401 to 3424 (22 decisive), by points at the deadline, in part 2 or 3 of five; before the parts were built 24 of 24 on 3101 to 3124; the original's AI in the same seat wins none of either | [plan](hannibal/strategy.md), [diary](hannibal/diary.md), [how it was judged](hannibal/judged.md) |
| Hannibal, the author's road through all five parts | Carthaginians | 4 Emperor / Villages Only | **the author's victory** on turn 74, second try on seed 51 | **24 of 24** on fresh seeds 3701 to 3724 and the engine of 2026-12-28; the original's AI and the idle seat none. Before: 22 of 24 on seeds 3601 to 3624 (two lost by Hannibal's death), and 24 of 24 on 3501 to 3524, counted by replaying each game, for the judge's own lines said "crash" after the end ([why](hannibal/road.md)); the original's AI and the idle seat none | [plan in words and diary](hannibal/road-diary.md), [the program and its judgement](hannibal/road.md) |
| Napoléon I, 1805 to 1815 | French | 5 Deity / Villages Only | **not won**: stopped at turn 51 of 120 (seed 2, nothing taken back) with 5 of the 10 cities needed; Prussia and Russia had made peace on turn 35 | none | [notes](napoleon/notes.md), [diary with the mistakes](napoleon/diary.md) |
| Caesar's Gallic Wars, by TheNamelessOne, with its Lua script | Romans | 5 Deity / Villages Only | **not won**: six games, 32 points at best, 50 needed; what is missing is written down | none | [diary and plan](caesar/diary.md), [handover](handover/caesar.md) |
| The American Revolution | British | 0 Chieftain / Villages Only | marginal victory, 28 points (seed 41); the record is to be watched at commit `31b4e9b` | **not judged**; best practice 17 of 48 on seeds 41 to 88 | [plan](independence/strategy.md), [diary](independence/diary.md), [all that was tried](independence/practice.md) |

A seat that only ends its turns loses all 24 decisively, in either scenario.

**To watch a game again on the map**, with the scenario in the folder its file names ([where it comes from](../scenarios.md)):

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/falklands/program-seed1001.orders --film
```

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/rome/program-seed4021.orders --film
```

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/hannibal/program-seed9402.orders --film
```

`--features desktop --bin totdesktop` opens a window of its own. Without `--film` the watching screen has its frame. For the result alone:

```sh
cargo build --release -p totui --example seat
python3 tools/player/seat.py replay docs/play/falklands/program-seed1001.orders
```

It gives the recorded orders to a new game and prints the result. A record belongs to its build: when computer play changes, the same orders
meet another game and are refused. The program's game is recorded anew then; the Falklands by hand (`hand-seed1.orders`) can be seen again at commit `4e8d53db`, Hannibal by hand (`hannibal/hand-seed31.orders`) at `00fc4a2`, the American Revolution (`independence/hand-seed41.orders`) at `31b4e9b`: keep the file, `git checkout` that commit and give `--replay` the file's path. [How a program or a person at a prompt takes a seat](protocol.md).
