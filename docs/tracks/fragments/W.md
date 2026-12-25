# Track W fragment: the battle modifiers (#815)

Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) run under Unicorn; *static* = read in its disassembly, not run; *engine run* = our Rust run. No original game was run.

## What the original does, and what changed here

One stretch of code, `0x541425..0x541d82`, computes both strengths for the odds mode and for a real battle; only the movement left (`0x54159a`), the surprise (`0x541f00`) and the difficulty (`0x5424da`)
belong to the battle alone. The engine now has one place too: `WorldState::strengths`, asked by `attack` and `attack_odds`.

| Modifier | Address | In a battle before | Now |
| --- | --- | --- | --- |
| Paradropped attacker: half more | `0x53f654` | no | yes |
| Fighter role against a range-0 aircraft: defence halved, its firepower 1 | `0x54167c` | **no** (not in the issue) | yes |
| Pikemen | `0x5416fa` | yes | yes |
| AEGIS against aircraft: three times, missiles five times | `0x5417bc` | **no**, only in the choice of the defender | yes |
| Coastal Fortress (28) against ships, not for a ship that defends | `0x541836` | no | yes |
| SDI Defense (17) against missiles of attack below 99 | `0x541959` | no | yes |
| SAM Missile Battery (27) against aircraft and missiles; not when a type that attacks aircraft defends against an aircraft | `0x5419d3` | no | yes |
| Partisans against a type without attack: eight times, after the movement scaling | `0x541a03` | no | yes |
| Firepower overrides (ship on land unit, submarine, ship in port) | `0x541a44` | yes | yes |
| Barbarians, Great Wall, second roll | `0x541be8` | yes | yes |
| Neither side has firepower: the defender wins without a round | `0x5439a2` | the engine never came back | yes |
| Surprise attack on a person: twice | `0x541f00..0x54220a` | no | **ported and checked, not applied** (below) |
| Difficulty | `0x5424da` | yes | yes |

* **Two names were exchanged** in `combat.rs`, `ai-odds.json` and issue #815: improvement `0x11` is SDI Defense, `0x1b` is SAM Missile Battery (Rules `@IMPROVE`; `engine::nuclear` had it right). The odds were computed
  correctly; only the names were wrong.
* **The city of record 0 gets nothing** from the three buildings (`cmp [0x65b470],0; jle`, native probe): usually the first city founded, often the person's capital. Kept as the original has it; the city window leaves the
  words out there and the manual says so. **An owner's decision** if a QoL option is wanted.
* **Surprise.** The defender is a person whose word of the attacker holds a cease-fire or a peace, or has met the attacker (or the attacker's word holds `0x40`) without being at war. The original then ends the treaties and
  declares war in the same battle (MAKEAGGRESSION `0x5424cc`), so only the first attack is doubled. The engine's computer players ignore treaties by policy (`engine::treatymove`) and never declare that war: applied alone,
  the rule would double every attack of theirs. It can only matter in imported scenarios and saves: a new game never sets the contact bit. Smallest wiring: in `WorldState::attack`, pass `surprise_attack(..)` and call
  `make_aggression_with` for a computer's attack too; it changes the words the staged rounds compare. Not modelled either: a computer's republic or democracy may fall for it (`0x541fcb`, one or two draws).

## Built-in players, before and after

*Engine run*, Original Rules, `NewGameConfig` defaults: `builtin-1` seeds 1 to 12 to round 300 and to the date limit, `original-units-1` seeds 1 to 4 to the date limit. **All 28 games are identical**, order for order and
in the final fingerprint. Sums over the twelve `builtin-1` games to the date limit, before and after: 2,423 attacks won, 401 lost, 1,034 cities entered, 633 cities and 4,619 units at the end. The reason: these players build
land units only, and none of the three buildings (the most advanced types ordered are Cannon, Musketeers and Riflemen). So the change is felt in a person's own attacks and buildings, and in scenarios.

**Older saves:** none of 64 is refused: the checkpoints the old engine wrote for these games at rounds 50, 100, 200, 300 and the end all load in the new one, as do the two campaign goldens, unchanged. A save is refused only when its orders hold a battle with one of the new modifiers: a person's attack with ships, aircraft, missiles, Partisans or a paratrooper just dropped, or a defence with AEGIS or
one of the three buildings. No format or version change.

## Found on the way, not changed

* **A nuclear missile that attacks units fights an ordinary battle** in the engine (attack 99 times 8). The original detonates (`0x54382c` calls `0x540a13`, *static*); the engine does so only for an undefended city
  (`WorldState::missile_strike`). `movement.rs` is not this track's. Worth an issue; the manual now names the gap.
* **A beaten defender in a city without City Walls costs the city one size** when the attacker is on land (`0x544739..0x5448c9`, *static*; not at the lowest level against a person). The engine has no such rule. Worth an issue.
* **A battle with game flag `0x10` clear stops after one round** (`0x543e0b`, *static*); the engine resets the damage and fights to the death. New games and the fixture scenarios set the flag.

## Integration levels (owner's supplementary rules, 1)

| | The modifiers | The surprise |
| --- | --- | --- |
| A specification identified | yes (U06) | no text consulted |
| B original behaviour established | yes, native probe | yes, native probe |
| C independent Rust kernel | yes | yes |
| D kernel compared with the original | yes, 3,680 battles | yes, 160 of them |
| E called by the engine | yes | no, reason above |
| F exercised in an ordinary game | partly: replays of single battles through `WorldState::attack`; the built-in players never meet them | no |
| G exposed in the client | yes: the improvements list, both clients; the original's battle messages (`0x5dcad4`, `0x5dcae0`, `0x5dcae8`) are not shown | no |

**References:** neither OpenCiv2 reference was needed or consulted; the crosswalk's U06 stays as it is, and its engine column can now name the improvements.

## `docs/evidence/README.md`

In §T1-6, replace the item "**Not implemented** (decoded only as far as their branch conditions): ..." by:

> - **All strength modifiers of the routine are implemented** (#815): §Real battles with every modifier.

In §The odds mode, after "**53 of 53 breakages killed**", replace the mutation list's name: it is now [`battle-modifiers-odds.json`](mutations/battle-modifiers-odds.json).

New section, after §The odds mode:

> ## Real battles with every modifier (#815, track W)
>
> `tools/battle_modifiers_check.py` ([`battle-modifiers.json`](battle-modifiers.json), [`battle-modifiers-vectors.txt`](battle-modifiers-vectors.txt)): `0x541425(unit, direction, 1)` of the unpatched `civ2.bak`,
> 3,680 battles up to the removal of the loser, 15 kinds with one modifier alone (half of them near misses) and 7 kinds with whatever comes together, attackers of all three domains. Every rule callee runs natively; `rand` is
> its own recurrence from the context's seed. `native_battle_modifier_vectors` compares both strengths, both firepowers, the second roll, the defender, the loser, whether its stack dies, the rounds, the draws and the
> state of `rand`, both units' damage and veteran bits. **64 of 64 breakages killed** (and 53 of 53 of the odds). Before the change 926 of the 3,160 battles that compare (no treaty short of war, some firepower) came out
> differently. Improvement `0x11` is SDI Defense and `0x1b` SAM Missile Battery. In the city of record 0 the three buildings do nothing. Not reached: what follows the removal, an attack of 99 or more (a blast), game flag
> `0x10` clear, the word `0x6031be`, obsolete wonders, a person who attacks under a treaty, the messages.

## `docs/evidence/mutations/README.md` (table rows)

Replace the row of `ai-odds.json` (its texts no longer match the shared code, and two of its names were exchanged; the file can be deleted) by:

| `battle-modifiers.json` | `crates/engine/src/combat.rs` | `combat::tests::native_battle` | 64 |
| `battle-modifiers-odds.json` | `crates/engine/src/combat.rs` | `combat::tests::native_attack_odds` | 53 |

No new equivalents.

## `Makefile` (`py_compile` list)

`tools/battle_modifiers_check.py`

## `CHANGELOG.md`

> - **Battles use every strength modifier of the original** (#815): Coastal Fortress doubles the defence against ships, SAM Missile Battery against aircraft and missiles, SDI Defense against missiles; an AEGIS ship defends
>   three times as well against aircraft and five times against missiles; Fighters halve a Helicopter's defence; Partisans attack units without attack with eight times their strength; a paratrooper attacks with half more in
>   the turn of its drop. The improvements list of the city window and the manual say so. A saved game in which such a battle was fought does not load any more; all others do.

## `docs/scenario-engine-baseline.json`

No pinned file changed. No file under `scenario/` changed, and the staged rounds give the same results (`cargo test --workspace` with the installation).
