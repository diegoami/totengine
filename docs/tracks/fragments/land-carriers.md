# Land units that carry others (correction 4194304)

**What was wrong.** Some scenarios give a land type a hold: the Edikon of the Fall of Rome, the cavalry and infantry of the Boer War, the Reconquista's horsemen. `original-units-1` left these to `builtin-1`.

**What the original does.** Its unit AI orders them like any other land unit. A computer's carrier takes nobody along on land, whoever stands on its square. When it falls in an attack of its own, the units asleep for it wake up, as a sunk ship's do; ours did that for ships alone.

**Rules.** `native_ai::LAND_CARRIERS`, in new games whose rules have such a type. Older games go on as they did. How a *person's* land carriers take passengers along is not looked at here.

**Evidence, native.**

* `tools/ai_visit_staged_check.py`, `ai-visit-land-carriers-vectors.txt`: 2,100 staged visits on three worlds in which every plain land type carries 1, 2 or 3 others, most of them with friends on their square, asleep for the carrier or for nobody, dug in or free. 2,099 are equal in the engine; one is left out, where the original read a stack word it had never written.
* Forty turns of five scenarios with such units, visit by visit against the original, from a private collection and so not a check of the repository: Boer War 252 of 253 equal, Reconquista 103 of 106, Viking Age 148 of 149, First World War 286 of 293, Six Days 142 of 147. None of those that differ is a carrier's.
* Mutations: `land-carriers.json` 4, `land-carriers-wake.json` 1.

**The probes' road steps.** They told the original how many road steps make a move by the row's English comment, so for the German rules of the Reconquista it was 3 and not 2. They go by the row's place now. In play `Rules::road_multiplier` still reads the comment in some places; with the numbers our files have (2, 3 and 4) every use comes out right.

**What it changes.** The original's AI in every seat, 24 seeds, mean at the end before and after (chance), from a trial build with the same rules:

| Scenario | Civ | Objectives | Cities |
| --- | --- | --- | --- |
| Boer War | Zulu | 0.1, 1.0 (<0.001) | 2, 15 (<0.001) |
| | Matabele | 0.2, 0 (0.26) | 12, 27 (<0.001) |
| | Portuguese | 0.8, 0 (0.001) | 12.5, 6.6 (<0.001) |
| | Boers | 19.2, 19.4 (0.86) | 50, 49 (0.32) |
| | British | 10.5, 10.8 (0.72) | 15, 14 (0.89) |
| Reconquista | Almohads | none counted | 95, 91 (0.02) |
| Fall of Rome | West Romans | 28.9, 30.2 (0.20) | 32, 33 (0.57) |
| | Byzantines | 37.7, 38.0 (0.71) | 62, 62 (0.83) |
| | Huns | 8.2, 5.5 (0.02) | 11, 9 (0.20) |

The Viking Age shows no clear shift. With so many civs compared a single value near 0.02 may be chance.

## Texts for the shared registries

**docs/evidence/README.md**

> [`ai-visit-land-carriers.json`](ai-visit-land-carriers.json) (`tools/ai_visit_staged_check.py`): 2,100 staged visits of land units that carry others. [Fragment](../tracks/fragments/land-carriers.md).

**docs/evidence/mutations/README.md**

> `land-carriers.json` (`crates/engine/src/native_ai.rs`, test filter `land_carrier`): 4; `land-carriers-wake.json` (`crates/engine/src/combat.rs`, same filter): 1. All noticed.

**CHANGELOG.md**, Fixed

> In new games of scenarios whose land units carry others, the Boer War and the Fall of Rome among them, the computer orders these as the original does, and those asleep on one that falls wake up.

**AGENTS.md**, bits of `corrections`: 4194304 is `native_ai::LAND_CARRIERS`.
