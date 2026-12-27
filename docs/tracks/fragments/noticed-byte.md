# Who has noticed a unit (byte `+0x0b`)

Branch `claude/lab-fall-of-rome`. Asked for after row 9's finding ([`row9-findings.md`](row9-findings.md)). For `original-units-1`; `builtin-1` does not read it.

## What the original does

*Static* unless marked; all 65 places that touch the byte were read.

| Event | The byte |
| --- | --- |
| A unit is made (`0x56a4f9`) | 0, then what the look-about at its birth marks |
| A step (`0x54fd72`) | 0 for the unit and all it carries |
| The same step, on land (`0x54fd8c`) | the owner of the city there, else of the units there. **Bare ground marks nobody**, whoever holds it (`0x570599`): the finding had said the ground's owner; the first run against the original showed it |
| The look-about `0x41f704` | the mover for the civs beside it, those it sees for the mover's civ. An aircraft that will crash looks about first |
| A person's step refused by a zone of control (`0x54bde1`) | the units beside that tile, on the same kind of ground, for the person's civ; a city shows itself and not its units |
| A city is destroyed (`0x434b48`) | the units that stood in it, for each civ but the barbarians that holds a city or units on land in the city's reach |
| A bribe (`0x4a855f`) | the unit keeps the byte and is noticed by the civ it leaves |
| Partisans rise (`0x53f3c9`) | noticed by the conqueror |
| An envoy sent home, a paratrooper, the strategy pass's own moves, a missile's launch | 0 |
| Airlift, revolt, civil war | unchanged |

Not done, for the engine has no such act for these civs: the exchange of maps in a talk (`0x44f0ed`, `0x4b9268`), units given away in a talk.

## What was wrong

The engine asked who sees the tile now (decision 0010, point 7). So a unit that stood still was forgotten when the others had left, and one on its way was noticed by a city two tiles off. The unit AI reads the byte when it chooses among steps, when a loaded ship waits, for Partisans' prey and for bombers; the strategy pass for hurt rivals and for old units.

## Held against the original

*Native*: the original's own loop `0x51b414` makes the engine's visits again with **its own** byte; before, the probe gave it ours. The byte is compared for the unit after every run and for **every unit** at the visit's end.

| | before | now |
| --- | ---: | ---: |
| eight games of 520 rounds | 9,502 of 9,596 | 12,513 of 12,546 |
| five scenarios and two saved games, 40 turns | 1,104 of 1,144 | 1,174 of 1,182 |
| staged visits that needed our byte | 12 of 2,800 | 0 |

What is left. In the long games all 33 read a stack word nothing had written (`-0x11c`, `-0x16c`; known, not reproducible). In the scenarios 4 do the same; 2 keep an old destination in the record of a unit that has no orders any more; 2 go on after a talk with the person's civ, where our game stops to ask the person (inferred from the last meeting in both, not traced further).

**Found on the way, and repaired:** a unit without an attack is turned back before the original asks whose units stand there (`0x54d644`). The engine let a Settlers unit step up to an ally's units, which costs its move, and send home an envoy. 2 of 12,209 visits.

The staged visits begin with all who see a unit having noticed it in every other situation.

## What changes in games

Every game of `original-units-1` differs from `main`, from the first round in which a unit was noticed and left; `builtin-1` games are the same in every round (69 of 69, compared after each round with `a14130c8`; of 72 others 3 are equal, two of them refusals, and Alexander with `builtin-1,1=original-units-1` differs from round 8).

**Older saves:** the byte is part of the policy's fingerprinted state, so a saved game of `original-units-1` begun before is refused with the usual sentence. Games of `builtin-1` go on, also where a person's automated Settlers borrow the original's unit AI: there no civ is the policy's, and the byte is answered as before (a correction bit could change that; not asked for).

## Made anew

`ai-visit-live.json`, `ai-visit-scenario.json`, `ai-visit-staged*`, `automate-visit*`, `ai-land-whole*`, `ai-settler-live.json`, `ai-settler-whole.json`, `ai-diplomat-whole.json`, `ai-caravan-whole.json`, `production-live.json`, `original-units-campaign-v1.*` (the same orders line for line; fingerprints from round 9 on). `original-units-wide-v1.json` is row 8's dated report and stays.

`person_against_ai`: the game of seed 37 no longer has all eight kinds of talk; the same eight are asked of the games 164 and 316.

## Texts for the shared registries

**docs/evidence/README.md**, "Whole unit visits": 9,961 visits become 12,546; add:

> The original keeps its own byte `+0x0b` (who has noticed a unit) in these visits, and it is compared for every unit; see the [fragment](../tracks/fragments/noticed-byte.md).

**docs/evidence/mutations/README.md**

> `noticed.json` (`crates/engine/src/native_ai/noticed.rs`) and `noticed-ai-refresh.json`, `-ai-run.json`, `-ai-run-flight.json`, `-ai-step.json`, `-ai-strategy.json`, `-ai-saved.json` (`native_ai/…`), `noticed-ai.json` (`native_ai.rs`), `noticed-movement.json`, `-removal.json`, `-bribe.json`, `-airdrop.json`, `-capture.json`: who has noticed a unit. Test filter `native_ai::`. All 42 are noticed.

**CHANGELOG.md**, Changed

> The original's unit AI remembers who has noticed a unit, as in the original, instead of asking who sees it now. Games saved with that AI before are refused.

**docs/tracks/STATUS.md** / **docs/codex-goal.md**: row 7's and row 9's note "but for the noticed byte" is settled.
