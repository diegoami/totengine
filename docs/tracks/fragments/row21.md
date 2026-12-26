# Row 21 fragment: treaties and talks of computer civs (`original-units-1`)

Branch `claude/row21-talks`. No save, checkpoint or version change. `builtin-1` and `ai-v1` games are byte for byte the same (`the_other_policies_play_as_before` and their goldens). Labels: *native* = `civ2.bak` run under Unicorn, *static* = read in its disassembly, *engine run*, *engine policy*. No original game was run.

## Map of the original

| Part | What it does | Draws | Kind |
| --- | --- | --- | --- |
| Meeting: `0x41f704` calls `0x526aca` | a unit that moves, is made or changes hands meets its eight neighbours: a land unit on land any foreign stack on land (no lone aircraft; type 9 meets nobody), and any unit not at sea an empty foreign city of a stranger. **Between computers only this, a Diplomat's mission and a civil war set the contact bit** | none | native (existing probe) |
| Talk `0x526aca(a, b)` | sets contact and "met"; two strangers talk at once, others when `(turn + a + b) & 3 == 0`. War if one of the two wants it (`0x525db4`) and the other has neither Great Wall nor United Nations; a Republic or Democracy starts one only for revenge. Else they exchange advances and make peace; at peace, they ally against a third civ, or end the alliance | through the two below | native |
| Wants war `0x525db4(a, b)` | yes for revenge or a wrong; no if a stronger person threatens, if `b` has more nuclear missiles, or if `a` is weaker on a landmass where it has cities. Else four times its strength over the other's, on landmasses where both stand, against 4 and what speaks against it (other foes, common allies, its temper); **and yes when it has no city on any such landmass** | none | native |
| Advances `0x5263ac(a, b)` | each gives the other the advance that one values most (`0x49c95d` plus 0 to 2); an ally far behind gets one for nothing, once between two of its turns | one for each advance only one of them knows | native |
| Joint war `0x52687e` | for a new alliance: `a` declares war on its target. **Between computers alone never reached:** the original asks for it only in the branch that shows a message to a person who hears of the two | one, when the target is a person | native |
| The turn `0x5294bb..0x529db8` | a treaty marked as ending (`0x20`) ends or becomes an ally's goodwill; revenge fades every 32nd turn; every 16th turn a civ **forgets those it has not met since, and the war with them**, while peace stays; allies exchange advances every eighth turn | two, and one for a treaty that ends | native |
| Units for an ally `0x5289a4` | **never gives any**: it passes over each unit on the map (`0x528c98`) and then over each one off it (`0x57042e` answers -1). 1,000 contexts made for it changed nothing. Not ported | none | native, the reason static |
| Movement `0x54c69b`, battle `0x541425` | see "Units keep to treaties" | none | native up to the battle's MAKEAGGRESSION |

**No gold changes hands between computer civs, and there are no demands between them**: both belong to the talks with a person.

**The border to a person's talks.** The same routines decide *that* a person is addressed. The four places are worked out and kept as `Person` (window of a meeting `0x450421`, address `0x529fbd`, demand `0x52b2a4`, an ally's call for help `0x44b355`); nothing is opened. The marks a meeting with a person leaves are set as after the window.

## In the engine

* `native_ai/relations.rs` (new): all of the above as one sequence; called in the civ's turn between its government and the strategy pass, as `0x4725c8` does (`relations_step`), and from the unit refresh (`meet_natively`).
* `refresh.rs`, `native_ai/refresh.rs`: the ported refresh now reports meetings among its notes, in the original's order; a peace made in a meeting changes the notes after it, as natively.
* `native_ai/step.rs`, `treaty_on_step`: **units keep to treaties**. An ally's city is a rest; an ally's units are not fought (a move is spent); an empty city under any treaty stops the unit; a lone Diplomat of a civ under treaty, in the mover's own country, is sent to its largest city; every other battle ends the treaties and, with contact, is war.
* Zones of control already spare allies (`zone_of_control`); the decision kernels already read the treaty words.
* State: treaty words and attitudes were in the world; the turn stamps `0x5f7380` were in the policy's block and in its fingerprint.

**Engine policy** (small, reversible): the draws come from the policy's own stream; attitudes are drawn when the first civ of the policy moves, because `newgame.rs` makes worlds for every policy.

## Inputs checked against the original's values

| Input | In our generated worlds |
| --- | --- |
| **Attitudes** `0x5f68e8` | **were 0 everywhere; the original draws 10 to 89 for each pair (`0x488499`), 100 towards the barbarians. Repaired for this policy.** With 0 no civ ever counted as hostile (50 or more) |
| **War after a battle** | computer attacks never touched the treaty words. Repaired for this policy |
| Treaty words, stamps | 0 and -1 at the start, cleared when a tribe restarts, as natively |
| Ranks `0x607772`, reputation, governments, wonders, advances, cities per landmass | live |
| Strength, military units, missiles per civ | from each civ's own strategy pass, as natively |
| Leader's temper `0x606f48` | the leader of the civ's colour (row 3) |
| `0x607640` bit 1, "all against the leading person" | 0 without a person. Its writer, the tail of the ranking `0x46e354..0x46e6c8`, is not ported |

## Evidence

| Kind | Contexts | Original code run | Replay |
| --- | --- | --- | --- |
| `hates` | 2,000 | `0x525db4`, all 437 instructions reached | `native_talks_hates_vectors` |
| `trade` | 1,000 | `0x5263ac` with the grant `0x49dedf`, 359 of 362 | `native_talks_trade_vectors` |
| `join` | 1,000 | `0x52687e`, all 175 | `native_talks_join_vectors` |
| `talk` | 1,500 | `0x526aca`, 1,397 of 2,018; the rest is network and windows | `native_talks_talk_vectors` |
| `age` | 1,500 | `0x5294bb..0x529db8` with the talks it calls | `native_talks_age_vectors` |
| `turn` | 1,000 | **the whole of `0x5292d6`** | `native_talks_turn_vectors` |
| `gift` | 1,000 | `0x5289a4`: nothing changes | none |
| `step` | 1,500 | `0x54c69b` for a computer's unit; 888 battles, 52 expelled Diplomats | `native_talks_step_vectors` |
| meetings | 4,000 and more | `0x41f704` (existing vectors) | `native_unit_refresh_vectors`, now with the meetings |

[`civ-talks.json`](../../evidence/civ-talks.json) compares the program's whole image after each context: a byte changed outside the named fields fails the run.
**Not covered:** network games, several maps, launched spaceships, scenario events that forbid a talk (`0x4d3450`, row 23).

**Mutations: 100 of 100 killed**, in three lists. Equivalent, in no list: marking the person of a joint war only when nobody declared one (whoever declares, the first civ is then at war with that person).

## The eight games (seeds 1 to 8, Original Rules)

Engine runs, `main` at `7fb5f6f` / **this branch**, sums. Games won before round 520 count as they stood: seeds 2, 4 and 8 before, **seed 5** now. With `tribes` the games are the same ones, before and after.

| Sum of the games at round | 100 | 200 | 300 | 400 | 500 | 520 |
| --- | --- | --- | --- | --- | --- | --- |
| Civilizations alive, of 40 | 40 / **36** | 39 / **32** | 37 / **30** | 30 / **29** | 20 / **27** | 20 / **27** |
| Cities | 133 / **133** | 197 / **203** | 227 / **242** | 238 / **264** | 241 / **284** | 243 / **285** |
| Population | 314 / **323** | 802 / **897** | 1,453 / **1,631** | 2,025 / **2,153** | 2,422 / **2,826** | 2,458 / **3,011** |
| Buildings | 84 / **59** | 327 / **279** | 850 / **850** | 1,539 / **1,789** | 2,306 / **2,975** | 2,406 / **3,276** |
| Wonders | 1 / **1** | 52 / **44** | 104 / **93** | 153 / **161** | 185 / **200** | 189 / **203** |
| Fighters and defenders | 268 / **346** | 454 / **609** | 712 / **766** | 921 / **1,082** | 1,226 / **1,775** | 1,330 / **2,026** |
| Ships | 2 / **9** | 21 / **34** | 44 / **61** | 148 / **217** | 320 / **423** | 387 / **490** |
| Diplomats and caravans | 0 / **2** | 12 / **22** | 52 / **40** | 79 / **57** | 66 / **54** | 67 / **54** |
| Settlers | 60 / **67** | 149 / **117** | 193 / **174** | 202 / **289** | 287 / **448** | 281 / **462** |
| Cities that changed hands | 4 / **12** | 29 / **29** | 46 / **39** | 91 / **55** | 142 / **72** | 142 / **77** |
| Advances | 267 / **278** | 535 / **572** | 829 / **889** | 1,066 / **1,268** | 1,046 / **1,554** | 1,076 / **1,621** |

Pairs of living civs, summed over the rounds since the line before (before / **now**):

| Up to round | Strangers | Contact only | Peace | Alliance | War |
| --- | --- | --- | --- | --- | --- |
| 100 | 8,000 / **6,131** | 0 / **0** | 0 / **728** | 0 / **0** | 0 / **541** |
| 200 | 7,858 / **2,333** | 89 / **0** | 0 / **1,402** | 0 / **62** | 41 / **1,632** |
| 300 | 6,318 / **1,451** | 393 / **0** | 0 / **2,480** | 0 / **124** | 301 / **917** |
| 400 | 4,412 / **492** | 686 / **0** | 0 / **3,528** | 0 / **140** | 693 / **217** |
| 500 | 1,635 / **12** | 304 / **0** | 0 / **3,526** | 0 / **100** | 880 / **262** |
| 520 | 240 / **0** | 40 / **0** | 0 / **647** | 0 / **20** | 180 / **113** |

In the eight games now: 39,122 meetings; 143 contacts made and 77 lost; 110 wars begun and 74 ended; 83 times peace; 4 alliances, 1 ended; 515 advances exchanged; no gold (the original exchanges none). No unit broke a treaty.

**Is the missing peace why only 20 of 40 civs live?** Partly. With treaties 27 live, and cities change hands 77 times instead of 142. The deaths also move: before, 1 civ was gone by round 200 and 19 more by the end; now 8 are gone by round 200 and 5 more by the end.
Civs that meet early with few units go to war at once, which is the original's rule for a civ without a city on the common landmass. Later they are at peace: from round 401 to 500, 93% of the pair-rounds are under peace or an alliance. The other 13 civs still die, so peace is not the whole cause.
What else is behind them was not examined here.

## Changed goldens and tests

* `original-units-campaign-v1.ctc`: the 70 rounds of seed 7 made again. It differs from the first order on (the attitudes' draws), has 1 fighting visit instead of 4, fingerprint `ad834c8bc3299b0b` to `dc361e788334f113`.
* The replays of whole land, caravan and Diplomat decisions stage worlds whose records are older than the talks: `begin_untalked` puts the talks' draws, attitudes and words back there. Their expected values are unchanged.
* `live_units_answer_for_the_tile_bit`: in the new campaign a unit ends during the turn, and its removal clears the tile's bit as it should; the test allows that and nothing else.

## What remains

* The talks with a person: the four places above, and what makes computers turn against a leading person (`0x46e354..0x46e6c8`). Belongs with row 9, where a person can play against this policy.
* Bytes only those talks use are not kept: `0x5f68c7`, `0x65a360`, `0x5f68be`.
* Scenario events that forbid a talk: row 23.

## Texts for the shared files

### `docs/evidence/README.md`, after the paragraph on row 6

Row 21 lets the civs of the policy talk. The [talks probe](civ-talks.json) runs 9,000 contexts: whether a civ wants war (`0x525db4`), the exchange of advances (`0x5263ac`), a joint war (`0x52687e`), a talk (`0x526aca`), the ageing of treaties and the whole of `0x5292d6`. The [step probe](civ-talks-step.json) runs 1,500 steps of
computer units onto others under every treaty (`0x54c69b`). `python3 tools/civ_talks_check.py --report ... --vectors ...` and `python3 tools/civ_talks_step_check.py --report ... --vectors ...` repeat them. The findings are in the [row 21 fragment](../tracks/fragments/row21.md).

### `docs/evidence/mutations/README.md`

| `civ-talks.json` | `crates/engine/src/native_ai/relations.rs` | `native_talks` | 83 |
| `civ-talks-step.json` | `crates/engine/src/native_ai/step.rs` | `native_talks_step` | 13 |
| `civ-talks-meeting.json` | `crates/engine/src/refresh.rs` | `native_unit_refresh` | 4 |

### `Makefile`

Add `tools/civ_talks_check.py tools/civ_talks_step_check.py` to the `py_compile` list.

### `CHANGELOG.md`, `[Unreleased]`, Added

- Computer civs of the experimental `original-units-1` meet, make war, peace and alliances and exchange advances by the original's rules, and their units keep to treaties (#117). Older checkpoints of this policy no longer replay.

### `docs/codex-goal.md` and `docs/tracks/STATUS.md`

Row 21 state: `done (<merge commit>)`. Log line:

- 2026-12-26: row 21 done at `<merge commit>`. Computer civs of `original-units-1` settle war and peace when their units meet, exchange advances, and forget a war with those they do not meet for sixteen turns; their units rest in allied cities and stop at cities under treaty. In the eight games 27 of 40 civs live at round 520 instead of 20, with 285 cities instead of 243 and 77 cities changing hands instead of 142. Engine policies: the draws come from the policy's own stream, and attitudes are drawn at its first move. Gate: `<counts>`.

### `AGENTS.md`

> **Treaties and talks of computer civs** (row 21, #117): `engine::native_ai::relations` and `treaty_on_step` give the policy `original-units-1` the original's meetings, wars, peace and alliances, 10,500 native contexts of `tools/civ_talks_check.py` and `tools/civ_talks_step_check.py`. What is said to a person is not ported. [Fragment](docs/tracks/fragments/row21.md).

### `docs/scenario-engine-baseline.json`

No pinned file changed.
