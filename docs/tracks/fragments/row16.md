# Rows 22, 16 and 17 — what a civ starts with, Philosophy's free advance, one Palace

Three rules of the original that the engine lacked, for everybody: rows 22, 16 ([#863](https://github.com/diegoami/totengine/issues/863)) and 17 ([#862](https://github.com/diegoami/totengine/issues/862)) of [the goal list](../../codex-goal.md). No save, checkpoint or version change.

Kernel of row 22: `engine::start_balance`. Probes: `tools/start_balance_check.py`, `tools/palace_philosophy_check.py`.

## 1. What a civ starts a game with (row 22)

**The rule is about places, not seats.** When every civ has its unit, the new game calls `0x487ea9` once (`0x48c663`). It scores each start and makes up for the worse ones. **Native**: 1,200 whole contexts.

| Part of the score | Worth |
| --- | --- |
| Nearest other civ on the same landmass | nearer than 10: 0; nearer than 20: 1; farther: 2 |
| No other civ there | the landmass's tiles / 50, at least 3 and at most 6 |
| The 21 tiles of a city radius | 4 with more than three rivers; else 2 with four or more grassland |
| Room | the landmass's tiles / 50, at most 3 |

A civ is scored by its unit nearest to the middle of the map (`0x56ce0c`). Then, for civs 1 to 7 in order, with "behind" the distance from the best score:

| Who | What |
| --- | --- |
| **more than 3 behind** | a **second starting unit** on the same tile, which counts for 3 |
| a person on Deity, however good the start | the same, but it counts for 1 |
| **each point still behind** | **one advance**, picked like a research project (`0x49f98b`); a person is not asked |

So the difficulty matters only on Deity, and the seat and the number of civs only through the places. What else a civ has:

| What | Original | Kind |
| --- | --- | --- |
| Advances counted (`0x5f68b8`) | **1 for every placed civ**, though it knows none; those given at the start are not counted (turn 0) | native |
| Gold | 0; 50 for a person on Chieftain (`0x48c72f`) | native |
| Government | Despotism | native (slice A of `0x488499`) |
| Rates | a person 60% science, 40% tax; a computer civ by its leader's trait | native |
| Units | one of the leader's first type, `@INITIAL_SETTINGS` | native (slice C) |

**The count matters**: science costs grow with it. With 0 our second discovery cost as little as the first.

**A tribe that restarts later** is not scored. Its rule was already ported (`new_civ.rs`, `restart.rs`): each advance that a person knows and that three civs know, or that no person discovered, comes with chance `difficulty / (difficulty + 1)`; a second unit after turn 20, one of the second type after turn 40. Wrong was the count: it is 1 whatever was given, and ours counted the gifts.

### Against the installation's saves

| Save | What it shows |
| --- | --- |
| `Original/Ca_Auto2.SAV`, turn 1, difficulty 4, five civs | scores 4 (the person), 5, 6, 7, 4; the best is 7; advances known **3, 2, 1, 0, 3: exactly the rule**. All have gold 0 and count 1. Test `a_saved_first_turn_has_the_advances_of_its_starts` |
| `Original/Ph_Auto.SAV`, turn 45 | advances known less those counted, plus one: 2, 1, 2, 0, 2. Consistent; the starts themselves cannot be seen any more |
| `Fantasy/`, `Midgard/` | other games: they know advances that this rule does not explain ("Goblin city prereq."). Not looked into |

**ToTPP** ran with these games. It did not change this rule: the unpatched routine explains every advance of turn 1. It has a `[Fertility]` patch of its own (row 3), which moves the places and so the scores, not what they bring.

### In our games

`newgame::generate` runs it after the leaders are chosen, for everybody, on the placement's own generator, as the original goes on with the same `rand()`. Map, places, leaders and the other streams stay. In the 48 measured openings a civ has 1.13 advances and 1.18 Settlers at the start (before 0 and 1).

**Different from the original, and left:**

| What | Ours |
| --- | --- |
| Accelerated start (`0x48a428`: cities, units and named advances, static) | not offered by our screens, as before |
| A computer civ's first rates (trait + 3 tenths of science, the rest of 9 tax) | 60% and 40% as before. `original-units-1` sets them in its first city pass; `builtin-1` never touches its rates and would keep them all game |
| Attitudes of 10 to 89 between the civs | 0 as before; the draws are taken. Row 21's subject |
| Rules without the tables of the research choice (68 improvements, 21 leaders) | no advances, the units come (engine policy; only our small authored rules) |

## 2. The first Philosophy (row 16, #863)

`0x49e97b`: the first civ to learn advance 60 has a free advance coming; `0x4a1f85` takes it in the same step of science. **It is the project in hand, or one chosen then.** `original-units-1` had it (row 6). **Native** for a person: 1,000 contexts of `0x4a1ebf`.

| Who | In the engine |
| --- | --- |
| A person | the usual research choice opens; the pick is learnt at once; then it opens again for the next project |
| `builtin-1`, `ai-v1` | the same by their own choice |
| Anybody with a project in hand (Philosophy from a village or an event) | that project, with the next science; nothing is asked |

Before the choice both clients show the original's box `GOLDENAGE` in the installed words, or our own without an installation. The original draws the city it names (larger ones and the capital more often); ours names the likeliest and draws nothing.

It uses the free choices of Darwin's Voyage (`free_research`), so nothing new is saved. One thing changed there: science that arrives between the free advance and the choice is no longer lost (`0x4a154b` empties the box at the discovery, not at the choice). That also holds for Darwin's Voyage.

*Engine policy:* a person and the two policies choose in their order phase, as always, not inside the city pass.

## 3. One Palace (row 17, #862)

`0x4c8c7a..0x4c8d12`: a finished Palace is taken from every other living city of the civ on the same map. **Native**: 1,000 contexts of `0x4c8bae`, and 1,000 whole city passes `0x4709d1` in which a city finishes one: buildings, government likings, rates, gold and science are compared.

The capital is searched afresh everywhere (`capital_search`, `capital_connection`), so distance, corruption, waste and roads follow at once: cities later in the same pass already pay for the way to the new one. Nothing else had to change.

**One of the 1,000 passes differs, by one gold.** In context 848 the original finds a road from a city to the capital (`0x6537f4` = 1) and `connections.rs` none, with the same capital and distance. It is the road search, not the Palace; why was not established. The test names the context and both results.

*Engine policy:* a computer city of `builtin-1` keeps "Palace" as its finished project until its next orders. The original sets the next item (-2) before it chooses. The box `MOVECAPITAL` is not shown; the turn's message "completed Palace" is.

## Evidence

| Probe, kind | Contexts | Run unchanged | Replay |
| --- | --- | --- | --- |
| `start-balance`, `start` | 1,200 (6,841 starts, 10,785 advances, 2,570 second units) | `0x487ea9` with choice, valuation, grant, unit creation, `rand()` | `native_start_balance_vectors`: scores, units, advances, draws |
| `start-balance`, `gold` | 200 | `0x48c668..0x48c7da` | `native_start_gold_vectors` |
| `palace-philosophy`, `palace` | 1,000 (620 lose one) | `0x4c8bae` | `native_palace_vectors` |
| `palace-philosophy`, `pass` | 1,000 (684 lose one) | `0x4709d1`; replaced: the next project, the purchase and the space race | `native_palace_pass_vectors` |
| `palace-philosophy`, `philosophy` | 1,000 (380 with two advances) | `0x4a1ebf` | `native_philosophy_vectors` |

In whole games: `new_games_even_out_their_starts`, `the_first_philosophy_is_followed_by_a_free_choice`, `a_scroll_of_philosophy_frees_the_project_in_hand`, `computers_get_philosophys_advance_and_keep_one_palace` (all three policies), `the_golden_age_of_philosophy_is_told_and_its_advance_chosen` (the client both programs share).

**Mutations: 59 of 59 killed**, in nine lists (rows below). Two survived at first: another improvement that takes the Palace, and a Golden Age told to a second civ. Each has a test now.

**Not run:** the original game itself. No statement here comes from watching it.

## Measured

**Engine runs**, Original Rules, `original-units-1`. Before: `c3bc6e64`, today's `main`.

**The opening** (`cargo run --release -p engine --example opening Rules.txt original-units-1 DIFFICULTY 45 1 24`), means per civ at round 45 over seeds 1 to 24:

| | Difficulty 2: before | after | Difficulty 4: before | after | `Ph_Auto.SAV`, difficulty 4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Cities** | 1.85 | **1.85** | 1.98 | **2.00** | **2.5** |
| Range over the games | 1.2 to 2.2 | 1.4 to 2.2 | 1.4 to 2.6 | 1.4 to 2.4 | one game |
| Population | 3.08 | 3.11 | 3.83 | 3.92 | |
| Advances known | 2.98 | 3.41 | 3.54 | 4.06 | |

**So the start is not why our opening is slower than that save.** The head start in advances is kept, but the second Settlers go to few civs, and the count of 1 makes the second discovery dearer. The save is one game, played with ToTPP's own AI patches.

**Eight long games**, 520 rounds, seeds 1 to 8. A game won by conquest counts as it stood.

| Sum of seeds 1 to 8 | Before | After |
| --- | ---: | ---: |
| Cities / population | 243 / 2,458 | 259 / 2,768 |
| Cities by seed | 36, 34, 24, 30, 35, 29, 28, 27 | 39, 35, 29, 34, 36, 25, 30, 31 |
| Cities at round 100, 200, 300 | 133, 197, 227 | 138, 217, 243 |
| Fighters and defenders | 1,330 | 1,825 |
| Ships / aircraft / Diplomats and caravans | 387 / 59 / 67 | 388 / 94 / 75 |
| Settlers | 281 | 378 |
| Civilizations alive, of 40 | 20 | 18 |
| at round 100, 200, 300 | 40, 39, 37 | 37, 34, 31 |
| Buildings / wonders | 2,406 / 189 | 2,865 / 190 |
| Advances counted, of the living civs | 1,076 | 1,035 |
| Cities that changed hands | 142 | 183 |
| Unit visits / cut off at the 21st run | 414,437 / 1,510 | 487,684 / 2,916 |
| Missing locals | 0 | 0 |
| Won by conquest before round 520 | seeds 2, 4, 8 (466, 423, 479) | seeds 1, 4, 6, 8 (467, 516, 480, 509) |

No collapse: more cities, people, buildings and armies. **More civs die early** (three before round 100, none before): the starts are less alike now, as in the original. The visits cut off nearly doubled; that is row 7's question.

## Saves

**Saves of generated games made by today's `main` are refused**, as after row 3: they rebuild the start of the game, and it is another one now. Tried with six campaign checkpoints (two of each policy, 40 rounds) and three games of a person (12 rounds):

| Kind | Answer |
| --- | --- |
| `.ctc` campaign | "checkpoint Rules, setup or initial state differ" |
| `.cth` of a person's generated game | refused too, with the first difference the replay meets ("required decision does not match" and the like) |

The build that wrote them still loads them. Formats and version are unchanged. **Scenario games**: the rules of Philosophy and the Palace hold there too, so a save in which one of them mattered would be refused; the staged rounds and `fallrome-50turn.txt` give the same results.

## To try by hand

1. **New game…** on Deity: two Settlers on the first turn. On Chieftain: 50 gold.
2. F6 on the first turn, with several seeds: often one to three advances known.
3. Be the first with Philosophy: the box of the Golden Age, a choice learnt at once, then the next project.
4. Build a Palace in a second city: the first loses it, and its corruption (city window, **Info**) rises.

## Changed goldens and expectations

| File or test | Why |
| --- | --- |
| `generated-campaign-v1.ctc`, `.json`, `generated-authored-campaign.tsv` | `ai-v1` on rules without the choice's tables: the count of 1 (`0x5f68b8`) makes the second discovery dearer. `2e0fa3e866680306`, was `c240edd2ef9c3176` |
| `generated-standard-campaign.tsv` | Original Rules: advances and second Settlers too. `e870ec194de83abf`, was `8379344d34720d6c` |
| `original-units-campaign-v1.ctc`, `.json` | the same; six fighting visits (were four). `6cd9efd6185db2d1`, was `ad834c8bc3299b0b` |
| `ai-land-whole-vectors.txt`, `ai-settler-whole-vectors.txt` and reports | native rows, run again on the new worlds. 963 Settlers reach the join gate (957 before), 9 join as before |
| `ai-caravan-whole.json`, `ai-diplomat-whole.json` | only the hash of the exported input; the native rows are the same |
| `settler_whole_*` tests | new witnesses from those rows for the hop, the Go To, the wait and the jobs; the assertions are the same |
| `the_other_policies_play_as_before`, `a_default_game_is_the_same_as_before_the_choices` | fingerprints: a change for everybody |
| `human_research_list_applies_native_thinning...` | the person knows 8, 9 and 11 at this start, and the count of 1 thins out 4 instead of 3, 6 and 9 |
| `demo_research_names_preserve...` (client) | the same world and choices: five instead of nine |
| `a_destroyed_tribe_is_restarted_in_its_slot` | the count is 1, not 0 (native, slice C) |
| `fresh_world_has_only_valid_starting_units...` | five units, then the second ones on their civs' tiles |

## For the registries

**`docs/scenario-engine-baseline.json`**: `crates/engine/src/human.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/player.rs`, `crates/totui/src/client/mod.rs`. `test_scenario_inventory.py` fails for these until they are refreshed.

**`Makefile`** (`test`): `python3 -m py_compile tools/start_balance_check.py tools/palace_philosophy_check.py`

**`docs/evidence/README.md`**, new sections, and in "generated-campaign-v1" the fingerprints above, with 25 cities, 35 population, 24 units and 35 advances (authored), 15, 39, 53 and 29 (Original Rules):

> ## What a civ starts a game with
>
> [`start-balance.json`](start-balance.json) and [`start-balance-vectors.txt`](start-balance-vectors.txt): 1,200 contexts of the new game's `0x487ea9` and 200 of its end `0x48c668..0x48c7da`, by `tools/start_balance_check.py`; replayed by `engine::start_balance`. The starts are scored; a civ knows one advance for each point it is behind the best, and has a second unit when it is more than three behind.
> `Original/Ca_Auto2.SAV` agrees in all five civs. [Fragment](../tracks/fragments/row16.md).
>
> ## One Palace, and the first Philosophy of a person
>
> [`palace-philosophy.json`](palace-philosophy.json) and [`palace-philosophy-vectors.txt`](palace-philosophy-vectors.txt): 1,000 contexts each of `0x4c8bae(civ, 1, city)`, of whole city passes `0x4709d1` that finish a Palace, and of `0x4a1ebf` for a person, by `tools/palace_philosophy_check.py`; replayed by `engine::native_ai::civ_pass::tests`. One pass differs by one gold in the road to the capital. [Fragment](../tracks/fragments/row16.md).

**`docs/evidence/mutations/README.md`**:

| List | File | Test | Killed |
| --- | --- | --- | ---: |
| `start-balance.json` | `crates/engine/src/start_balance.rs` | `start_balance` | 30 |
| `start-balance-newgame.json` | `crates/engine/src/newgame.rs` | `start_balance` | 6 |
| `start-balance-restart.json` | `crates/engine/src/restart.rs` | `restart::` | 1 |
| `palace-moves.json` | `crates/engine/src/production.rs` | `palace` | 7 |
| `philosophy-grant.json` | `crates/engine/src/ai_research/adapter.rs` | `hilosophy` | 3 |
| `philosophy-research.json` | `crates/engine/src/research.rs` | `hilosophy` | 4 |
| `philosophy-order.json` | `crates/engine/src/player.rs` | `hilosophy` | 2 |
| `philosophy-human.json` | `crates/engine/src/human.rs` | `hilosophy` | 1 |
| `philosophy-news.json` | `crates/totui/src/client/news.rs` (`-p totui --lib`) | `golden_age` | 5 |

**`CHANGELOG.md`**, Unreleased, Rules:

> - New games even out the starts as the original does: a civilization in a worse place knows some advances from the first turn, and in a much worse one has a second Settlers. On Deity a person has two Settlers, on Chieftain 50 gold. One advance counts from the start, so early science costs a little more. Saves of generated games from earlier builds are refused.
> - The first civilization to learn Philosophy gets another advance at once; a person chooses it (#863).
> - A finished Palace is the only one of its civilization: the old capital loses it, and corruption follows (#862).

**`AGENTS.md`**:

> **Starts** (goal row 22): `engine::start_balance` is the original's `0x487ea9`, called by `newgame::generate_for` for every new game. `free_research` holds Philosophy's free advance as well as Darwin's (row 16); `production_step` takes the old Palace (row 17). [Fragment](docs/tracks/fragments/row16.md).

**`docs/codex-goal.md`** and **`STATUS.md`**: rows 16, 17 and 22 done; the two tables under "Measured". Row 7 gets a new number to explain: 2,916 visits cut off.
