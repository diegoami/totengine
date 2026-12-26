# Row 7 — unit visits held whole against the original's loop

Row 7 of [the goal list](../../codex-goal.md), with the first half of row 8 and the computer units' half of row 13 (#803). Branch `claude/row7-cut-off-visits`. No save, checkpoint or version change. No original game was run. Labels: **native** = `civ2.bak` under
Unicorn, **static** = read in its disassembly, **engine run**, **policy**.

## The question

The loop `0x51b414` lets a unit run up to 21 times a visit (a go-to and an aircraft count one, everything else two) and then spends its movement. In the eight long games that ended 1,510 of 414,437 visits. Are they the original's?

**Answer: the limit is the original's own way out of three things it does all the time**, and 1,351 of the 1,510 were equal to it run by run. The other 159 were ours, from the faults below, which are repaired. On today's engine **every cut-off visit of the eight games is the original's**
(@CUTEQ@), and there are more of them, because the repaired units get further and live longer.

## How it was measured

`tools/ai_visit_live_check.py` (**native** against an **engine run**). A Rust test plays `original_ai_games`' eight games (Original Rules, seeds 1 to 8, 520 rounds) and keeps the world before every cut-off visit, and before one other visit for each game, role and span of ten turns. The unpatched loop then makes the same visit on the
same bytes: its unit AI, order work, step finder, route search, region maps, move routine, battles, captures' beginnings and refreshes all run.
Compared after **every** run: place, flags, movement spent, damage, last direction, mission, work byte, refusals, orders, destination, the AI's generator and `rand()`. Compared after the visit: every unit's place, orders and damage, the civ's plans, notes and landmass marks, the tiles it has seen, all treaty words.
A run that founds, joins, captures, enters a village, trades, carries out a mission, disbands or drops ends the comparison: both must do it in the same run; its results have probes of their own. When two civs meet, both sides must meet at the same place of the run; the talk's result is the driver's (`civ_talks_check.py` holds the talks).

`tools/ai_visit_staged_check.py` (**native**, replayed by `native_staged_visits` in every test run): 2,000 staged visits of twelve kinds on small worlds, for what the long games rarely show: attacks with friends and paratroopers near by, transports that arrive or are refused, every ground role before an empty city, land units alone at sea.

## The classes

What most runs of a cut-off visit come to. **Free steps**: a step along a railroad costs nothing, so nothing but the limit ends the walk. **Refusals**: a refused step costs no movement until the twentieth of a turn (`0x550f3b`), and the loop asks again at once. "Before" is `c3bc6e6`; "now" is this branch.

@CLASSES@

Who repeats what: a Settler without a site walks a railroad by the walk's own choice (mission `9`), or asks for a job or site on a tile that a zone of control or a rival's land keeps it from (`c`, `r`, `s`, `D`); a Settler, fighter, Diplomat or caravan with a far go-to runs **to and fro between two waypoints of the coarse region map**
(`0x48dd22` answers the next region from each side of a border differently; ours answers the same); a fighter or defender in a full railroad net looks for a better post; a ship beside a target it may not attack is refused on the spot (mission `4`).

**Why the count rose** from 58 to 1,510 when production was wired and rises again now: more units and, above all, railroads (three quarters of today's cut-offs are free steps). A game that ends early has few; seed @SEEDS@.

## Equal visits per role

| Role | Cut off, before | Cut off, now | Ordinary, before | Ordinary, now |
| --- | ---: | ---: | ---: | ---: |
@ROLES@

**What still differs, each with its cause:**

* **Stack garbage** (@STALE@ ordinary visits, transports and warships). The unit AI reads two locals, `-0x11c` (`0x512688`, `0x512705`) and `-0x16c` (`0x513f84`), that nothing of that run wrote. The original finds there what an earlier run or a deeper call left; the engine takes 0. Nothing to repair: the value depends on the whole call history.
* **Byte `+0x0b`, who has noticed a unit** (@NOTICED@ visits; @STNOTICED@ of the 2,000 staged). Standing policy of decision 0010: derived from sight now, while the original keeps it from its refreshes. Given the derived byte, the original makes our visit every time, so nothing else differs. A kept byte would be new state in every fingerprint; left as it is.
* **A bribe** (`0x4a88c9`): a Diplomat's step onto units in the open. Not in the engine: #883. One of the 2,000 staged visits; none of the long games' now.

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
| 16 | From row 21: a unit without an attack ended treaties by trying; a fight with barbarians left no mark; the refusal check's trial step talked to those it met | `0x541ef8`: only a battle, and any battle | the policy |

`builtin-1` and `ai-v1`: @OTHERS@

## #803, the computer units' half

* **The refusals only computer units get** (`0x54eca7..0x54ef5d`) are there, in the original's order after zone, cost and roll: straight back (`0x54ee56`), an own tile with four units or two (`0x54eec4`), the twentieth refusal (`0x550f3b`), and a fourth, the cautious go-to (`0x54ed2a`). Staged kinds 5, 6 and 10 and every cut-off by refusal replay them.
* **The stale unit bits** do not reach a computer unit's search: the step finder, the regions, the reinforcement and the refusals ask with the bits of the live units (`asking_live_units`), and all visits above agree with that.
* Left for #803: the same bits in **a person's** Go To.

## The eight games

**Engine run**, `original_ai_games`, Original Rules, seeds 1 to 8, 520 rounds; with `tribes` they are the same.

@GAMES@

## Changed tests and goldens

| File or test | Why |
| --- | --- |
| `original-units-campaign-v1.ctc`, `.json` | the cost map is in the policy's fingerprint, and refusals and won attacks leave other marks. **The order log is the same line for line**; the fingerprints change from turn 11 on: `4d9c9e90f1d7d5c7` (was `7d7fea81aa446b1f`) |
| `an_attack_is_the_ordinary_one_and_told_by_its_victim` | a won attack keeps its orders and writes its direction (repair 5) |
| `battle_missile_keeps_the_defender_eligibility_check`, now `battle_missile_strikes_land_units_alone_at_sea` | it asserted our old gap (repair 3) |
| rules of the replays of `pathfinder`, `coast_goto`, `step_finder`, `region`, `ai_ferry::ring` | they now say themselves that the probes had closed the ocean; the vectors are untouched |
@MORETESTS@

## For the registries

**`docs/scenario-engine-baseline.json`**: @PINNED@ `test_scenario_inventory.py` fails for it until it is refreshed.

**`Makefile`** (`test`): `python3 -m py_compile tools/ai_visit_live_check.py tools/ai_visit_staged_check.py`

**`docs/evidence/README.md`**, a new section "Whole unit visits":

> [`ai-visit-live.json`](ai-visit-live.json): @VISITS@ whole unit visits of eight `original-units-1` games, every one the loop cut off among them, made again by the original's loop `0x51b414` and compared run by run, by `tools/ai_visit_live_check.py`.
> [`ai-visit-staged.json`](ai-visit-staged.json), [`ai-visit-staged-vectors.txt`](ai-visit-staged-vectors.txt): 2,000 staged visits by `tools/ai_visit_staged_check.py`, replayed by `native_ai::tests::visits_staged`, and the tile byte of a founding. [Row 7 fragment](../tracks/fragments/row7.md).

**`docs/evidence/mutations/README.md`**:

@MUTATIONS@

**`CHANGELOG.md`**, Unreleased, Rules:

> - Ships find their way over the sea in Go To and along the coast; any ground unit, Settlers too, may walk into an empty enemy city; land units that lost their ship can be attacked; founding a city removes a fortress. All four as in the original (#803).
> - The experimental `original-units-1` moves units as the original's loop does: whole visits were compared with it, and the 21-run limit is the original's own.

**`AGENTS.md`**:

> **Whole unit visits** (goal row 7): `tools/ai_visit_live_check.py` holds visits of long games against the original's loop, run by run; `native_staged_visits` replays 2,000 staged ones in every test run. A cut-off at the 21st run is the original's own behaviour: free railroad steps and refusals. Change `native_ai` only with both green. [Row 7 fragment](docs/tracks/fragments/row7.md).

**`docs/codex-goal.md`**: row 7 done; row 8: the share of equal decisions is measured above, 32 seeds and speed are left; row 13: the computer units' half is done, a person's Go To is left. **`STATUS.md`**: the answer above in one line.

**Issues filed**: #883 (bribe), #884 (a restarted tribe's first city irrigates its surroundings, `0x432fc1`, static).
