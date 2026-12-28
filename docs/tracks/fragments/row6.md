# Row 6 fragment: governments, rates and research of `original-units-1`

Branch `claude/row6-government-research`. No save, checkpoint or version change; `builtin-1` and `ai-v1` games are byte for byte the same (test `the_other_policies_play_as_before` and every golden of theirs unchanged).

## What the original does

| Question | Answer | Kind |
| --- | --- | --- |
| Who writes how a civ likes each government (`0x5f7372`, seven words)? | The civ's city pass `0x4709d1`: words to 0, then every city's turn `0x4cb01d` adds to them from its second totals pass on, then the end of the pass weighs Republic and Democracy | native |
| What counts in a city | each look of the worker allocation at a tile with more than 2 of something (against Despotism) or with trade (for Republic and Democracy), so a tile looked at ten times counts ten times; waste and corruption as they would be under each government; luxuries, science and tithes under Fundamentalism; unit support; units abroad against Democracy (twice) and Republic | native |
| What counts at the end | the leading person's civ (its Diplomats and Spies, cities it incited, its gold, its advances), the leader's temper, the civ's rank | native |
| Who chooses | the strategy pass every eighth turn, `0x528781` (ported in track E5) | native |
| **Anarchy of a computer civ** | **there is none.** `0x52588e` gives a computer civ the chosen government at once; a person's goes through Anarchy and the chooser. The Statue of Liberty only widens a computer civ's choice, and ends an Anarchy it has for another reason a little earlier. The two steps a person takes are for a computer civ two *messages* to a viewer who has an embassy, Marco Polo or the United Nations; each message also sets its tax rate | native |
| **Who sets a computer civ's rates** | the same city pass, `0x470d03..0x471173`: luxuries go up by one with disorder, down by one every fourth calm turn, at most 4; science from the leader's temper, the gold and the state of its landmasses, capped by the government (6, 7, 8 or 10); tax is the rest | native |
| **When an advance is chosen** | with the first science after a discovery, inside the city pass (`0x4a1ebf`), not in an order phase; the first civ with Philosophy gets a second advance at once | native |

So all three parts of the row are ported; nothing of them stays `builtin-1`'s.

## In the engine

* `native_ai/civ_pass.rs` (new): a city's part (`like_governments`), the end of the pass (`finish_civ_pass`: rates, then `weigh_freedom`), the computer civ's change of government and its step of `0x5292d6`.
* `city_phase.rs`, `workers.rs`, `yields.rs`: the allocation reports how often it looked at each tile, a tile's yield says what `0x4c22a7` tallies. No result of either changes.
* `native_ai/strategy.rs`: `MissionCall::Government` is carried out where the original does it, before the missions read the government.
* `ai_research/adapter.rs`, `research.rs`: `WorldState::add_research` for a civ of this policy runs `0x4a1ebf`: discovery, free advance, next choice, with the strategy pass's own count of ships.
* `native_ai/production/inputs.rs`: the wonder scoring reads how a civ likes the Republic (`0x5f737c`), until now a fixed 0.

**Engine policy** (chosen, small, reversible):

* the city passes of a round run at its close, as before, so the choice falls in the civ's next turn;
* the draws of the research choice come from the policy's own stream;
* the free advance of Philosophy is given only to civs of this policy (#863 for the others).

## Found wrong on the way, and repaired

| Where | What | Who sees it |
| --- | --- | --- |
| `finance.rs` | under Fundamentalism a Cathedral brings 3, one *less* with Communism (`0x4c4306`); the engine had 2, one more | every Fundamentalist city, a person's too |
| `support.rs` | in the unrest of a Republic or Democracy a computer civ gives up only a land unit (`0x4c97f8`); the engine also took ships and aircraft | computer civs under those governments |
| `original_production/state/world.rs` | the shelter of a fortress reaches 3 by half the sum of the offsets (`0x566c40`), not by the placement distance | the production choice of this policy |

Filed: **#862** (a finished Palace leaves the old one standing), **#863** (Philosophy's free advance for a person, `builtin-1` and `ai-v1`).

## Inputs checked against the original's values

| Input | In our generated worlds |
| --- | --- |
| Treasury, rates, governments, advances, ranks, landmass marks and policies, cities per landmass, unit counts, incited cities (`+0x24`) | live, the same words the strategy pass and the production choice use |
| The leading person's civ (`0x607770`) | without a person the original's byte is 0, the barbarians: no gold, no advances. Native code run with that value |
| **Leaders** | **the eight games give all civs leader 0** (Rome: aggression 0, civilization 1), because a generated game has no tribes unless asked (`--tribes on`). The original never plays so. Not changed here: it is the default of every generated game and checkpoint. The example takes `tribes` as a fifth argument; second table below |
| A launched spaceship (`0x5f739e` bit 2) | does not exist; the halving above difficulty 3 is left out |
| Option bit 1 of `0x607640` | never set without a person far ahead; with it `0x4c97a5` writes -999 for Republic and Democracy. Not ported |

## Evidence

`tools/civ_pass_check.py` ([report](../../evidence/civ-pass.json), [vectors](../../evidence/civ-pass-vectors.txt), authored [rules](../../evidence/civ-pass-rules.txt)), about a minute on four cores:

| Kind | Contexts | Original code run | Replay |
| --- | --- | --- | --- |
| `city` | 1,000 | `0x4cb01d`, whole city turns on authored maps with units, wonders, persons and computers | `native_civ_pass_city_vectors` |
| `whole` | 1,000 | `0x4709d1`, a civ's pass over all its cities, with rates | `native_civ_pass_whole_vectors` |
| `close` | 2,000 | `0x470c9f..0x471900` | `native_civ_pass_close_vectors` |
| `government` | 1,000 | `0x5292d6..0x5294bb`, `0x52588e` with `0x52522f` | `native_computer_government_vectors` |
| `research` | 1,000 | `0x4a1ebf` with cost, valuation, choice, grant and Great Library | `native_computer_research_vectors` |

The choice among the liked governments itself has its 1,000 contexts in track E5.

**Mutations: 117 of 117 killed**, in nine lists (`docs/evidence/mutations/`, rows below). Equivalent, in no list: choosing an advance with nothing stored (science above 0 has just been stored); leaving the learnt advance as the target (its grant clears it); a floor of 1 for science (it is never below 2); the allocation's
trade look at a tile without shields when the city has none (the city's own tile always brings one).

## The eight games (seeds 1 to 8, Original Rules)

Before is `a120d7b`, after this branch; both by the example `original_ai_games`, which now also prints governments held, rates and advances per civ. Each cell: before / **after**. Seed 2 ended after round 466, because one civ had conquered the others, and is in no sum after that.

| Sum of the games | Round 200 | Round 300 | Round 400 | Round 500 | Round 520 |
| --- | --- | --- | --- | --- | --- |
| Games still running | 8 / **8** | 8 / **8** | 8 / **8** | 8 / **7** | 8 / **7** |
| Civilizations alive | 42 / **38** | 41 / **37** | 37 / **34** | 32 / **26** | 31 / **26** |
| Cities | 142 / **139** | 165 / **160** | 178 / **173** | 183 / **161** | 185 / **165** |
| Population | 416 / **489** | 588 / **795** | 669 / **1,108** | 743 / **1,208** | 742 / **1,284** |
| Buildings | 184 / **200** | 381 / **464** | 626 / **781** | 852 / **897** | 912 / **957** |
| Wonders | 34 / **40** | 62 / **69** | 78 / **106** | 102 / **124** | 110 / **130** |
| Fighters and defenders | 359 / **353** | 484 / **438** | 647 / **542** | 649 / **577** | 673 / **606** |
| Ships | 11 / **8** | 19 / **20** | 23 / **45** | 39 / **68** | 39 / **77** |
| Diplomats and caravans | 4 / **5** | 33 / **30** | 57 / **34** | 69 / **31** | 63 / **33** |
| Settlers | 127 / **136** | 168 / **148** | 187 / **168** | 198 / **133** | 205 / **146** |
| Cities that changed hands | 33 / **22** | 42 / **35** | 54 / **47** | 73 / **70** | 78 / **73** |
| Advances | 457 / **462** | 617 / **651** | 725 / **855** | 778 / **858** | 784 / **899** |
| Advances per civ alive, mean | 10.9 / **12.2** | 15.0 / **17.6** | 19.6 / **25.1** | 24.3 / **33.0** | 25.3 / **34.6** |
| Advances of the leading civ, mean of the games | 14.5 / **16.4** | 19.9 / **25.1** | 26.2 / **35.6** | 32.5 / **45.7** | 33.8 / **48.7** |

Civ-rounds under each government since the line before:

| Up to round | Despotism | Monarchy | Communism | Fundamentalism | Republic | Democracy |
| --- | --- | --- | --- | --- | --- | --- |
| 100 | 3,798 | 57 | 0 | 0 | 0 | 0 |
| 200 | 3,055 | 588 | 0 | 0 | 157 | 0 |
| 300 | 1,858 | 532 | 0 | 0 | 1,375 | 0 |
| 400 | 980 | 282 | 0 | 0 | 2,235 | 0 |
| 500 | 524 | 262 | 0 | 0 | 2,014 | 97 |
| 520 | 80 | 2 | 0 | 0 | 410 | 28 |

(Before: Despotism in every civ-round, and rates of 40% tax and 60% science that nobody ever changed.)

**Reading.** No collapse: in the games still running cities are as many as before, population is 73% higher and advances 15%. Armies are 10% smaller (support costs shields in a Republic). Fewer civs live to the end, with as many cities changing hands as before (73 to 78): the leading civ now has 49 advances on average instead of 34, and
finishes rivals that have four or five cities each. That few cities is the known defect of row 3. The Republic is liked best because its word counts every look at a tile with trade, while corruption, unit support and units abroad count against it.

The same games with a leader for each civ (`tribes`, as the original plays), seed 1 ended by conquest before round 500:

| Sum of the games | Round 200 | Round 300 | Round 400 | Round 500 | Round 520 |
| --- | --- | --- | --- | --- | --- |
| Games still running | 8 / **8** | 8 / **8** | 8 / **8** | 8 / **7** | 8 / **7** |
| Civilizations alive | 40 / **37** | 39 / **36** | 34 / **28** | 32 / **24** | 32 / **23** |
| Cities | 139 / **149** | 159 / **165** | 170 / **176** | 175 / **164** | 174 / **166** |
| Population | 430 / **537** | 594 / **824** | 667 / **1,084** | 741 / **1,313** | 753 / **1,316** |
| Buildings | 189 / **217** | 364 / **493** | 650 / **795** | 876 / **1,156** | 912 / **1,260** |
| Wonders | 33 / **38** | 63 / **72** | 97 / **112** | 120 / **134** | 126 / **135** |
| Fighters and defenders | 361 / **413** | 507 / **536** | 623 / **598** | 710 / **715** | 699 / **712** |
| Ships | 13 / **15** | 21 / **17** | 28 / **44** | 58 / **88** | 69 / **92** |
| Diplomats and caravans | 3 / **4** | 16 / **17** | 47 / **42** | 62 / **56** | 71 / **63** |
| Settlers | 139 / **144** | 155 / **178** | 187 / **183** | 199 / **185** | 205 / **236** |
| Cities that changed hands | 16 / **10** | 29 / **23** | 43 / **50** | 65 / **66** | 67 / **66** |
| Advances | 429 / **430** | 575 / **636** | 692 / **759** | 798 / **883** | 826 / **901** |
| Advances per civ alive, mean | 10.7 / **11.6** | 14.7 / **17.7** | 20.4 / **27.1** | 24.9 / **36.8** | 25.8 / **39.2** |
| Advances of the leading civ, mean of the games | 14.5 / **16.2** | 22.0 / **25.0** | 28.9 / **36.2** | 35.2 / **48.9** | 36.6 / **51.1** |

Civ-rounds under each government since the line before:

| Up to round | Despotism | Monarchy | Communism | Fundamentalism | Republic | Democracy |
| --- | --- | --- | --- | --- | --- | --- |
| 100 | 3,856 | 47 | 0 | 0 | 0 | 0 |
| 200 | 2,917 | 553 | 0 | 0 | 319 | 0 |
| 300 | 1,783 | 989 | 0 | 0 | 860 | 0 |
| 400 | 801 | 873 | 0 | 0 | 1,585 | 23 |
| 500 | 222 | 399 | 0 | 88 | 1,452 | 278 |
| 520 | 2 | 61 | 0 | 31 | 286 | 83 |

## Changed goldens and assertions

* `original-units-campaign-v1.ctc`: the 70 rounds of seed 7 of this policy were made again. Research orders are gone from the log (`0x4a1ebf` chooses), and the rates are set. Three fighting visits stay; fingerprint `ec1e63a3b3ac4006` to `563986c2165bef37`.
* `strategy::tests::the_pass_changes_the_government_and_defers_production_without_a_city_cache` (was `the_pass_defers_...`): expected Despotism to stay because the choice was only counted; it now expects the choice (`0x52588e`), Democracy among equals and Monarchy when it is liked best.
* `campaigns_play_and_replay` also requires that no research order is in the log, and that rates and advances were chosen.

## What a turn of this policy still has from `builtin-1`

* **Under the Rules of the game: nothing.** Every unit type is run natively, and research, production, purchases, governments and rates are the original's. `builtin-1` is still asked and always ends its turn.
* **Under other Rules:** the orders of types of role 8 (and 0, 1, 3, 5 to 7 at sea), see `WorldState::native_kind`. Land types of the roles 2 to 4 are the original's in new games (`EVERY_LAND_ROLE`, [land-roles.md](land-roles.md)), and so are land units that carry others (`LAND_CARRIERS`, [land-carriers.md](land-carriers.md)); older games go on without.

Not `builtin-1`'s, but **missing for everybody**, so an original turn has it and ours has not (sizes in instructions, static reading):

| Missing | Where | Size |
| --- | --- | --- |
| treaties that age, talks and demands between computer civs, the draws of the civ bytes `+0x1e` and bit 4 | `0x5294bb..0x529fb8`, `0x5263ac`, `0x526aca` | about 785 + 537 + 950 |
| the doubled science of a computer civ that lacks a spaceship part, above difficulty 1 (needs the space race) | `0x4ca0b8..0x4ca13f` | about 40 |
| gold for Barracks when Gunpowder or its successors end them | `0x49e742..0x49e951` | about 130 |
| spaceships | `0x5519b3`, `0x5521e1` and others | not measured |

## Texts for the shared files

### `docs/evidence/README.md`, after "Track E10 uses ..."

Row 6 gives the policy the original's governments, rates and research. The [city pass probe](civ-pass.json) runs 6,000 contexts of `0x4cb01d`, `0x4709d1`, `0x5292d6`, `0x52588e` and `0x4a1ebf`: how a civ likes each government, the rates of a computer civ, its change of government
without Anarchy, and the advance it takes up. `python3 tools/civ_pass_check.py --report ... --vectors ...` repeats it. The findings are in the [row 6 fragment](../tracks/fragments/row6.md).

### `docs/evidence/mutations/README.md`

| `civ-pass-city.json` | `crates/engine/src/native_ai/civ_pass.rs` | `native_c` | 37 |
| `civ-pass-close.json` | `crates/engine/src/native_ai/civ_pass.rs` | `native_c` | 45 |
| `civ-pass-government.json` | `crates/engine/src/native_ai/civ_pass.rs` | `native_c` | 13 |
| `civ-pass-research.json` | `crates/engine/src/ai_research/adapter.rs` | `native_c` | 9 |
| `civ-pass-tithes.json` | `crates/engine/src/finance.rs` | `native_c` | 4 |
| `civ-pass-looks.json` | `crates/engine/src/workers.rs` | `native_c` | 4 |
| `civ-pass-tile.json` | `crates/engine/src/yields.rs` | `native_c` | 2 |
| `support-unrest-land.json` | `crates/engine/src/support.rs` | `native_c` | 1 |
| `production-shelter.json` | `crates/engine/src/original_production/state/world.rs` | `native_c` | 2 |

### `Makefile`

Add `tools/civ_pass_check.py` to the `py_compile` list.

### `CHANGELOG.md`, `[Unreleased]`

Added:

- Computer civs of the experimental `original-units-1` choose governments, tax, luxuries and science, and what to research, by the original's rules (#117, #121). They change government without Anarchy, as in the original. Older checkpoints of this policy no longer replay.

Fixed:

- Under Fundamentalism a Cathedral brings 3 gold in tithes, 2 with Communism, 1 more with Theology; it brought 1 too little without Communism and 1 too much with it.
- A computer civ in unrest under a Republic or Democracy gives up a land unit abroad, never a ship or an aircraft.

### `docs/tracks/STATUS.md` and `docs/codex-goal.md`

Row 6 state: `done (<merge commit>)`. Log line:

- 2026-12-26: row 6 done at `<merge commit>`. Computer civs of `original-units-1` leave Despotism for Monarchy and mostly the Republic, set their rates each turn and take up advances by the original's rules; a computer civ knows no Anarchy.
  In the eight games population at round 520 grew from 742 to 1,284 and advances from 784 to 899, with 185 and 165 cities (one game of eight ended by conquest at round 466). The tithes of a Cathedral were wrong for everybody and are repaired. Filed #862 and #863. Engine policies: the research draws come from the policy's own stream; Philosophy's free advance only for this policy. Gate: `<counts>`.

### `AGENTS.md`

> **Governments, rates and research** (row 6, #117): `engine::native_ai::civ_pass` and `WorldState::add_research` give the policy `original-units-1` the original's choices, 6,000 native contexts of `tools/civ_pass_check.py`. A computer civ has no Anarchy. [Fragment](docs/tracks/fragments/row6.md).

### `docs/scenario-engine-baseline.json`

One pinned file changed: `crates/engine/src/turn.rs` (one line, the call of `finish_civ_pass` after a civ's cities). Refresh it with `tools/refresh_scenario_baseline.py` and regenerate the inventory; until then `tools/test_scenario_inventory.py` fails for that alone.
