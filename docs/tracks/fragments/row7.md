# Row 7 — unit visits held whole against the original's loop

Row 7 of [the goal list](../../codex-goal.md), with the first half of row 8 and the computer units' half of row 13 (#803). Branch `claude/row7-cut-off-visits`. No save, checkpoint or version change. No original game was run. Labels: **native** = `civ2.bak` under
Unicorn, **static** = read in its disassembly, **engine run**, **policy**.

## The question

The loop `0x51b414` lets a unit run up to 21 times a visit (a go-to and an aircraft count one, everything else two) and then spends its movement. In the eight long games that ended 1,510 of 414,437 visits. Are they the original's?

**Answer: the limit is the original's own way out of two things it does all the time**, free railroad steps and refusals, and 1,351 of the 1,510 were equal to it run by run. The other 159 were ours, from the faults below, which are repaired. On today's engine **every cut-off visit of the eight games is the original's**
(7,087 of 7,136 equal in every compared value; the other 49 differ only by a byte that is standing policy: given our byte, the original makes the same visit), and there are more of them, because the repaired units get further and live longer.

## How it was measured

`tools/ai_visit_live_check.py` (**native** against an **engine run**). A Rust test plays `original_ai_games`' eight games (Original Rules, seeds 1 to 8, 520 rounds) and keeps the world before every cut-off visit, and before one other visit for each game, role and span of ten turns. The unpatched loop then makes the same visit on the
same bytes: its unit AI, order work, step finder, route search, region maps, move routine, battles, captures' beginnings and refreshes all run.
Compared after **every** run: place, flags, movement spent, damage, last direction, mission, work byte, refusals, orders, destination, the AI's generator and `rand()`. Compared after the visit: every unit's place, orders and damage, the civ's plans, notes and landmass marks, the tiles it has seen, all treaty words.
A run that founds, joins, captures, enters a village, trades, carries out a mission, disbands or drops ends the comparison: both must do it in the same run; its results have probes of their own. When two civs meet, both sides must meet at the same place of the run; the talk's result is the driver's (`civ_talks_check.py` holds the talks).

`tools/ai_visit_staged_check.py` (**native**, replayed by `native_staged_visits` in every test run): 2,000 staged visits of twelve kinds on small worlds, for what the long games rarely show: attacks with friends and paratroopers near by, transports that arrive or are refused, every ground role before an empty city, land units alone at sea.

## The classes

What most runs of a cut-off visit come to. **Free steps**: a step along a railroad costs nothing, so nothing but the limit ends the walk. **Refusals**: a refused step costs no movement until the twentieth of a turn (`0x550f3b`), and the loop asks again at once. "Before" is `c3bc6e6`; "now" is this branch.

| Role, domain | Repeated | Before: cut off, equal | Now: cut off, equal | Verdict |
| --- | --- | ---: | ---: | --- |
| Settlers, land | refusals on one tile | 308, 292 | 2,848, 2,848 | native; ours repaired |
| attack, land | free steps on a railroad, along a way | 83, 80 | 1,232, 1,206 | native; ours repaired |
| Settlers, land | free steps on a railroad, along a way | 118, 114 | 1,000, 1,000 | native; ours repaired |
| Settlers, land | free steps on a railroad, to and fro | 391, 391 | 708, 708 | native |
| caravan, land | free steps on a railroad, to and fro | 137, 137 | 646, 646 | native |
| defend, land | free steps on a railroad, along a way | 31, 31 | 292, 275 | native, but for the noticed byte |
| attack, land | refusals on one tile | 83, 81 | 96, 96 | native; ours repaired |
| Settlers, land | refusals, moving a little between | 68, 68 | 108, 108 | native |
| warship, sea | refusals on one tile | 130, 40 | 4, 4 | native; ours repaired |
| attack, land | free steps on a railroad, to and fro | 37, 37 | 77, 72 | native, but for the noticed byte |
| Diplomat, land | free steps on a railroad, to and fro | 25, 25 | 48, 48 | native |
| Diplomat, land | free steps on a railroad, along a way | 21, 21 | 22, 22 | native |
| transport, sea | refusals on one tile | 39, 3 | 0 | native; ours repaired |
| Settlers, land | steps that cost | 2, 1 | 21, 21 | native; ours repaired |
| caravan, land | free steps on a railroad, along a way | 8, 8 | 9, 9 | native |
| attack, land | steps that cost | 4, 4 | 12, 12 | native |
| warship, sea | refusals, moving a little between | 11, 10 | 4, 4 | native; ours repaired |
| defend, land | free steps on a railroad, to and fro | 4, 4 | 7, 6 | native, but for the noticed byte |
| transport, sea | refusals, moving a little between | 5, 0 | 0 | native; ours repaired |
| defend, land | refusals on one tile | 2, 2 | 2, 2 | native |
| Diplomat, land | refusals on one tile | 1, 0 | 0 | native; ours repaired |
| aircraft, air | refusals on one tile | 1, 1 | 0 | native |
| attack, land | refusals, moving a little between | 1, 1 | 0 | native |

The original's own visit ended otherwise in 65 of the old 1,510: 39 transports and 7 others by themselves, 18 with a capture, one with a bribe. **Now in 25 of 7,136, all by the noticed byte.**

Who repeats what, as read from missions, goals and refusals (not traced visit by visit): a Settler without a site walks a railroad by the walk's own choice (mission `9`), or asks for a job or site on a tile that a zone of control or a rival's land keeps it from (`c`, `r`, `s`, `D`); a Settler, fighter, Diplomat or caravan with a far go-to runs **to and fro between two waypoints of the coarse region map**
(`0x48dd22` answers the next region from each side of a border differently; ours answers the same); a fighter or defender in a full railroad net looks for a better post; a ship beside a target it may not attack is refused on the spot (mission `4`).

**Why the count rose** from 58 to 1,510 when production was wired and rises again now: more units and, above all, railroads (4,041 of today's 7,136 cut-offs are mostly free steps, 855 of the old 1,510). A game that ends early has few; seeds 3, 2 and 1 have most, seeds 7 and 8 least: 1281, 1596, 1616, 845, 483, 665, 325, 325 for seeds 1 to 8.

## Equal visits per role

| Role | Cut off, before | Cut off, now | Ordinary, before | Ordinary, now |
| --- | ---: | ---: | ---: | ---: |
| attack | 203 of 208 | 1,386 of 1,417 | 364 of 388 | 415 of 417 |
| defend | 37 of 37 | 283 of 301 | 402 of 403 | 424 of 424 |
| warship | 50 of 141 | 8 of 8 | 88 of 143 | 166 of 168 |
| transport | 3 of 44 | 0 of 0 | 171 of 312 | 314 of 345 |
| Settlers | 866 of 887 | 4,685 of 4,685 | 398 of 399 | 421 of 421 |
| Diplomat | 46 of 47 | 70 of 70 | 227 of 227 | 235 of 235 |
| caravan | 145 of 145 | 655 of 655 | 218 of 218 | 234 of 234 |
| aircraft | 1 of 1 | 0 of 0 | 5 of 8 | 43 of 43 |
| **Sum** | **1,351 of 1,510** | **7,087 of 7,136** | **1,873 of 2,098** | **2,252 of 2,287** |

**What still differs, each with its cause:**

* **Stack garbage** (33 ordinary visits, transports and warships). The unit AI reads two locals, `-0x11c` (`0x512688`, `0x512705`) and `-0x16c` (`0x513f84`), that nothing of that run wrote. The original finds there what an earlier run or a deeper call left; the engine takes 0. Nothing to repair: the value depends on the whole call history.
* **Byte `+0x0b`, who has noticed a unit** (51 live visits; 10 of the 2,000 staged). Standing policy of decision 0010: derived from sight now, while the original keeps it from its refreshes. Given the derived byte, the original makes our visit every time, so nothing else differs. A kept byte would be new state in every fingerprint; left as it is.
* **A bribe** (`0x4a88c9`): a Diplomat's step onto units in the open. Two of the 2,000 staged visits; none of the long games'. **Done since** (#883, [row23b.md](row23b.md)): they are compared like the others, with 800 more. The numbers of the long games above are those before it.

## What was repaired

| # | Fault of ours | The original | Whom it concerns |
| --- | --- | --- | --- |
| 1 | The route search kept ships off the ocean, and the coastal go-to too: the replays' own rules had closed the sea | `0x57073a` reads the rules' last terrain column; no installed rules close the ocean | **everybody's ships** |
| 2 | Settlers, defenders without an attack, Diplomats and caravans could not enter an empty city | `0x54d656` asks for an attack only where units stand | **everybody** |
| 3 | Land units that lost their ship had no defender: nobody could attack them, nor a missile hit them | `0x53fa43`: the stack's head defends | **everybody** |
| 4 | Founding a city left a fortress, and both bits together read as an airbase | `0x432a70` clears it (768 native contexts, every tile byte) | **everybody** |
| 5 | A won attack left as a refusal: orders gone, one refusal counted, no direction | `0x54e40a`: it leaves as a step, looks about, wakes and notes; the fortify mark goes before the battle (`0x54e3a5`) | the policy |
| 6 | A won attack that emptied a city called nobody | `0x545088..0x5451c8`: `0x540f35` drops a paratrooper or sends the units near by, and the attack is a refusal; an aircraft at its last turn calls nobody; a missile that burst over a defended city calls too (`0x54394a`) | the policy (`reinforce.rs` was ported and had no caller) |
| 7 | A Diplomat's or strong attacker's go-to never waited a square off | `0x54ed2a..0x54ee4b` | the policy |
| 8 | A transport's work byte stayed as it was | the turn's last three bits when it arrives, is refused or finds no way (`0x4a355a`, `0x550ede`, `0x4a35b0`) | the policy |
| 9 | Each search began with an empty cost map, each step with new region maps | both are globals: a search for the same goal is answered from the last one | the policy (new state in its fingerprint) |
| 10 | Every try to step marks the unit (`0x54cbfe`), refused or not; ours only marked steps | flag `0x4000` | the policy |
| 11 | A visit went on after the count of units had changed | `0x550e5c`: the move routine answers 0, and the loop ends | the policy |
| 12 | Units with type flag `0x01` saw one square | two: aircraft all of it, ships the ocean, ground units the land (`0x41f910`); an aircraft that crashes has looked about first | the policy |
| 13 | Paratroopers of the unit AI asked the command's questions | `0x4a9014` alone; a fortified one may drop with movement spent | the policy |
| 14 | A bomber chose its target as if it were no veteran | `0x50e054` | the policy |
| 15 | Against land units at sea the odds asked for the best of the stack | the unit asked about (`0x53fa43`) | the policy |
| 16 | From row 21: a unit without an attack ended treaties by trying; a fight with barbarians left no mark, a nuclear missile no war; the refusal check's trial step talked to those it met | `0x541ef8`: only a battle, and any battle | the policy |

`builtin-1` and `ai-v1`: **byte for byte the same games** (`the_other_policies_play_as_before`, their goldens, and the eight games of 520 rounds of each, compared with main).

## #803, the computer units' half

* **The refusals only computer units get** (`0x54eca7..0x54ef5d`) are there, in the original's order after zone, cost and roll: straight back (`0x54ee56`), an own tile with four units or two (`0x54eec4`), the twentieth refusal (`0x550f3b`), and a fourth, the cautious go-to (`0x54ed2a`). Staged kinds 5, 6 and 10 and every cut-off by refusal replay them.
* **The stale unit bits** do not reach a computer unit's search: the step finder, the regions, the reinforcement and the refusals ask with the bits of the live units (`asking_live_units`), and all visits above agree with that.
* Left for #803: the same bits in **a person's** Go To.

## The eight games

**Engine run**, `original_ai_games`, Original Rules, seeds 1 to 8, 520 rounds. The variant with `tribes` was not run this time.

| Sum of seeds 1 to 8 | `c3bc6e6` | main with rows 16, 21, 22 (`1546aa3`) | **This branch, merged with it** |
| --- | ---: | ---: | ---: |
| Cities / population | 243 / 2,458 | 273 / 2,775 | 277 / 2,896 |
| Fighters and defenders | 1,330 | 1,870 | 1,914 |
| Ships / aircraft | 387 / 59 | 426 / 224 | 447 / 100 |
| Settlers / Diplomats and caravans | 281 / 67 | 444 / 55 | 528 / 84 |
| Civilizations alive, of 40 | 20 | 26 | 26 |
| Buildings / wonders | 2,406 / 189 | 2,889 / 196 | 3,237 / 201 |
| Advances of the living civs | 1,076 | 1,420 | 1,530 |
| Cities that changed hands | 142 | 107 | 83 |
| Foundings / joins / terrain jobs done | 312 / 42 / 8,299 | 333 / 46 / 10,282 | 326 / 34 / 12,106 |
| Steps / refusals | 272,410 / 18,098 | 412,304 / 36,872 | 515,880 / 49,488 |
| Attacks / captures | 4,974 / 174 | 3,057 / 128 | 2,832 / 110 |
| Ships' steps / with cargo / passengers' steps over water | 83,229 / 10,216 / 23,114 | 121,374 / 17,870 / 43,142 | 164,795 / 28,972 / 74,915 |
| Aircraft / missile decisions | 1,741 / 0 | 37,457 / 6,577 | 7,115 / 320 |
| Diplomats' missions / caravans' routes | 285 / 146 | 40 / 178 | 85 / 202 |
| Unit visits | 414,437 | 497,584 | 530,787 |
| **Cut off** | 1,510 | 4,849 | 7,136 |
| Missing locals | 0 | 0 | 0 |

The first and last column do not differ by this row alone; the middle one shows what the merge brought. Three games of the first column and one of the second (seed 8) were won before round 520; all eight of the last run to the end.
Before the merge this row alone measured 255 cities, 2,597 people, 1,475 fighters, 185 ships, 195 captures, 2,700 cut offs of 426,592 visits and 36,345 passenger steps over water against the first column. The live comparison ran at `5ab30a0`; a later change of the engine (a nuclear strike ends treaties) and the merges after it leave all eight games the same line for line. Seed 3 takes 45 seconds of processor time against 76 on `1546aa3`, one run each: the kept search maps save more than the longer visits cost.
Nothing collapses: ships now cross the sea instead of standing (passengers' steps 43,142 to 74,915 with the same treaties).
The aircraft of the middle column are one game's: seed 1 has 34,633 of the 37,457 decisions there and 54 here, on another course.


## Changed tests and goldens

| File or test | Why |
| --- | --- |
| `original-units-campaign-v1.ctc`, `.json` | the cost map is in the policy's fingerprint, and refusals and won attacks leave other marks. **The order log is the same line for line**; the fingerprints change from turn 11 on: `4d9c9e90f1d7d5c7` (was `7d7fea81aa446b1f`) |
| `ai-settler-live.json` | made again on the games as they are now: 1,522 Settler decisions, all equal |
| `an_attack_is_the_ordinary_one_and_told_by_its_victim` | a won attack keeps its orders and writes its direction (repair 5) |
| `battle_missile_keeps_the_defender_eligibility_check`, now `battle_missile_strikes_land_units_alone_at_sea` | it asserted our old gap (repair 3) |
| rules of the replays of `pathfinder`, `coast_goto`, `step_finder`, `region`, `ai_ferry::ring` | they now say themselves that the probes had closed the ocean; the vectors are untouched |

## For the registries

**`docs/scenario-engine-baseline.json`**: `crates/engine/src/player.rs` (the paradrop executor moved to `airdrop.rs`; `Order::Paradrop` does the same). `test_scenario_inventory.py` fails for it until it is refreshed.

**`Makefile`** (`test`): `python3 -m py_compile tools/ai_visit_live_check.py tools/ai_visit_staged_check.py`

**`docs/evidence/README.md`**, a new section "Whole unit visits":

> [`ai-visit-live.json`](ai-visit-live.json): 9,423 whole unit visits of eight `original-units-1` games, every one the loop cut off among them, made again by the original's loop `0x51b414` and compared run by run, by `tools/ai_visit_live_check.py`.
> [`ai-visit-staged.json`](ai-visit-staged.json), [`ai-visit-staged-vectors.txt`](ai-visit-staged-vectors.txt): 2,000 staged visits by `tools/ai_visit_staged_check.py`, replayed by `native_ai::tests::visits_staged`, and the tile byte of a founding. [Row 7 fragment](../tracks/fragments/row7.md).

**`docs/evidence/mutations/README.md`**:

| List | File | Test | Killed |
| --- | --- | --- | --- |
| `native-ai-step.json` | `crates/engine/src/native_ai/step.rs` | `native_ai::` | 38 (was 40: two entries of the old exit of a won attack are gone, twelve have new texts) |
| `native-ai-step-visits.json` | `crates/engine/src/native_ai/step.rs` | `native_ai::tests::` | 44 |
| `native-ai-run.json` | `crates/engine/src/native_ai/run.rs` | `native_ai::` | 42 (seven texts renewed, six of them stale before) |
| `native-ai-run-visits.json` | `crates/engine/src/native_ai/run.rs` | `native_ai::tests::` | 2 |
| `native-ai-frame.json` | `crates/engine/src/native_ai/frame.rs` | `native_ai::` | 18 (one stale text renewed) |
| `native-ai-frame-visits.json` | `crates/engine/src/native_ai/frame.rs` | `native_ai::tests::` | 3 |
| `native-ai-flight-visits.json` | `crates/engine/src/native_ai/run/flight.rs` | `native_staged_visits` | 3 |
| `native-ai.json` | `crates/engine/src/native_ai.rs` | `native_ai::` | 23 (three stale entries renewed) |
| `visit-rules-combat.json` | `crates/engine/src/combat.rs` | `combat::` | 3 |
| `visit-rules-founding.json` | `crates/engine/src/founding.rs` | `founding::` | 3 |
| `visit-rules-capture.json` | `crates/engine/src/capture.rs` | `capture::` | 3 |
| `visit-rules-pathfinder.json` | `crates/engine/src/pathfinder.rs` | `pathfinder::` | 2 |
| `visit-rules-coast-goto.json` | `crates/engine/src/coast_goto.rs` | `coast_goto` | 2 |

186 of 186. Eight survived at first; the staging and three tests were widened for them. An equivalent, in no list: the cautious go-to of a unit that has not moved (the step of a whole allowance leaves more than a third, or is refused by the comparison before).
Three entries of other rows no longer match their files and were left alone: `ai-refresh-live-dispatch.json` "drop one sighting call", `refresh.json` "empty-tile-notify" (both since row 21), `pollution-news.json` "first-line-only".

**`CHANGELOG.md`**, Unreleased, Rules:

> - Ships find their way over the sea in Go To and along the coast; any ground unit, Settlers too, may walk into an empty enemy city; land units that lost their ship can be attacked; founding a city removes a fortress. All four as in the original (#803).
> - The experimental `original-units-1` moves units as the original's loop does: whole visits were compared with it, and the 21-run limit is the original's own.

**`AGENTS.md`**:

> **Whole unit visits** (goal row 7): `tools/ai_visit_live_check.py` holds visits of long games against the original's loop, run by run; `native_staged_visits` replays 2,000 staged ones in every test run. A cut-off at the 21st run is the original's own behaviour: free railroad steps and refusals. Change `native_ai` only with both green. [Row 7 fragment](docs/tracks/fragments/row7.md).

**`docs/codex-goal.md`**: row 7 done; row 8: the share of equal decisions is measured above, 32 seeds and speed are left; row 13: the computer units' half is done, a person's Go To is left. **`STATUS.md`**: the answer above in one line.

**Issues filed**: #883 (bribe), #884 (a restarted tribe's first city irrigates its surroundings, `0x432fc1`, static).
