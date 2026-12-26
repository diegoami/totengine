# Row 12: three small rule gaps (loot after a civil war, a Palace when no civ is free, event money)

The three findings of [`S.md`](S.md), slice 3. Labels: *native probe* = the unpatched `civ2.bak` (Test of Time 1.1) under Unicorn; *static* = read in its
disassembly; *engine run* = our Rust; *engine policy* = our choice. No original game was run.

## What the original does

1. **The loot is worked out after the war.** *Native probe*, `tools/civil_war_capture_check.py`: the whole capture `0x53c765` from its first instruction to
   `0x53d8c5`, where the loot has been paid, with the civil war `0x53b99f` run inside it. 2,600 captures: 1,121 real wars, 1,036 without a free civ, 443 in
   which nobody asks for a war. After a war the loot comes from the halved treasury and the population left; in 900 of the 1,121 the amount differs from the
   undivided civ's. The reading was right.
2. **Without a free civ the central city starts a Palace.** *Native probe*, the same run: in all 1,036 the victim's most central city, the captured one left out,
   gets the production byte -1, and no Palace is bought. The reading was right.
3. **CHANGEMONEY stays within 0 and 30,000.** *Native probe*, `tools/event_money_check.py`: 3,000 payments, from the event's text through the original's parser and
   dispatcher. Beyond the upper limit it shows four things:
   - The amount is a signed word: 40000 in a file is a charge of 25,536.
   - Outside the limits the sign of the **amount** decides. A charge on a treasury that stays above 30,000 empties it (78 contexts); a payment on a debt it does not
     cover gives 30,000 (58).
   - The barbarians get nothing.
   - Nor does a dead civ.
4. **New: the captured city keeps its Palace through the war.** *Native probe*, all 1,121 wars: `0x4300af` only sets a bit. So the capture goes on to look for a new
   Palace, and in 291 wars the victim pays 1,000 gold for one, in 83 of them for a second one beside the Palace the war gave it. Our war took the bit away and
   stopped there. It is the same routine and changes what is left for the loot (in 3 wars the Palace leaves less than the loot), so it is repaired too.

**Other ways gold changes** (*static*, every write to `0x5f68aa`): ChangeMoney `0x4d1a81` is the only one in the event executor. The treaty and tribute code
(`0x449..0x453`, `0x4b9756`, `0x52b7a5`) adds and subtracts without a limit at the write; the engine has no treaty that moves gold, so nothing changes there. The per-civ turn start
cuts every treasury to 30,000 (`0x472663..0x472714`): neither an event nor a treaty, and a change for everybody, so it is issue #865.

## What changed

| File | Change |
| --- | --- |
| `capital.rs` | the loot is worked out once, where `0x53cc52` stands; a war without a free civ marks the central city, searched without the captured one |
| `capture.rs` | takes that loot; no earlier copy of the sum |
| `civil_war.rs` | a Palace given by the war takes no other Palace away |
| `effects.rs` | `changed_money`; barbarians and dead civs are left out |

**In ordinary play.** Every capture of a surface city goes through `capture_city`: a step (people, `builtin-1`, `original-units-1`) and a paradrop. Tests go through
`apply_order`. CHANGEMONEY goes through `apply_effects`, which every event uses.

**Engine policy.** A civ lives when it has a unit or a city (`civ_alive`, as for CREATEUNIT); the original reads the byte `0x60765a`, which the engine does not clear when
a civ dies. The civ creation inside the war stays the one of #566.

| Integration level | loot and Palace | event money |
| --- | --- | --- |
| A specification identified | no OpenCiv2 text was consulted | `Macro.txt` (lower limit only) |
| B original behaviour established | yes, native probe | yes, native probe |
| C independent Rust | yes | yes |
| D checked against original execution | yes, 2,600 captures | yes, 3,000 payments |
| E called by the engine | yes | yes |
| F exercised in an ordinary turn or game | yes: orders in tests; seeds 2 and 5 of the eight games change | partly: events fired in tests; no played scenario reaches the limit |
| G exposed in the client | nothing new to show | nothing new to show |

## Expectations that changed

- `a_war_without_room_does_not_mark_the_city_as_a_no_schism_event_does` is now `a_war_without_room_marks_the_city_as_a_no_schism_event_does`: the central city builds -1 in both
  cases (native, 1,036 contexts).
- `native_no_schism_capture_vectors`: the vectors are untouched. The test's world now gives each civ a unit, because the probe ran with all civs alive and
  dead ones are no longer paid.
- Mutation lists: eight entries of `no-schism-capture.json` and three of `no-schism-routes.json` name the new code (five of them matched nothing on `main` already).
  "mark-after-any-war" was the old rule's guard; it is now "mark-only-after-a-prevented-war".
- **No golden changed.**

## Eight long games

`original_ai_games`, `original-units-1`, seeds 1 to 8, round 520, before (`a120d7b5`) and after. Seeds 1, 3, 4, 6, 7 and 8 are byte for byte the same; 2 and 5 differ from
round 200 and 300 on, after a capital falls.

| Sum | Before | After |
| --- | --- | --- |
| Fighters / ships / settlers / envoys | 673 / 39 / 205 / 63 | 707 / 39 / 205 / 72 |
| Civs / cities / population | 31 / 185 / 742 | 32 / 185 / 727 |
| Buildings / wonders / advances | 912 / 110 / 784 | 992 / 112 / 811 |
| Captures / visits cut off / missing locals | 104 / 320 / 0 | 104 / 342 / 0 |

## Saves

No format and no version changes. A save or checkpoint stores orders and replays them. One in which a computer civ of more than four cities lost its capital to a stronger
captor, or in which an event paid beyond the limits (or paid barbarians or a dead civ), now comes to another world and can be refused; all others load as before.

## Not tested

A human victim, network games, barbarian captors, wonders in the search, two units on a tile and a civ creation that fails; events with an amount that is no number; a running
original game.

## Found on the way

- #865: the turn start's own limit of 30,000 on every treasury.
- #866: `unit=ANYUNIT` in an event never matches; Midgard and Hannibal use it.
- #862 (open): a finished Palace leaves the old one standing. A war can now leave a victim two Palaces too, as in the original.

## `docs/evidence/README.md`

After "Civil war (#566)", add:

> ### After a civil war: the loot and the Palace (row 12)
>
> [`civil-war-capture.json`](civil-war-capture.json) and [`civil-war-capture-vectors.txt`](civil-war-capture-vectors.txt) retain 2,600 captures `0x53c765` up to `0x53d8c5` with the war
> `0x53b99f` run inside: 1,121 wars, 1,036 without a free civ, 443 without the question. The loot `0x53adc6` is worked out after the war (`0x53cc52`), from what it leaves, and cut to
> the victim's gold after a new Palace is paid. `0x4300af` only sets the bit, so the captured city keeps its Palace and the search for a new one goes on (291 bought). Without a free civ the
> central city (the captured one left out) starts a Palace and none is bought. Replayed by `native_civil_war_capture_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/civil_war_capture_check.py --report docs/evidence/civil-war-capture.json --vectors docs/evidence/civil-war-capture-vectors.txt
> ```
>
> ### ChangeMoney (row 12)
>
> [`event-money.json`](event-money.json) and [`event-money-vectors.txt`](event-money-vectors.txt) retain 3,000 runs of `0x4d1a81` through the original's parser and dispatcher. The amount is a
> signed word; a sum outside 0..30,000 becomes 0 for a negative amount, else 30,000; civ 0 and dead civs are left out. Replayed by `native_event_money_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_money_check.py --report docs/evidence/event-money.json --vectors docs/evidence/event-money-vectors.txt
> ```

In "T1-7 treasury + effects", replace "CHANGEMONEY clamps at 0 (Macro.txt)" with "CHANGEMONEY stays within 0 and 30,000 (§ChangeMoney)".

## `docs/evidence/mutations/README.md`

| `civil-war-capture.json` | `crates/engine/src/capital.rs` | `native_civil_war_capture` | 17 |
| `civil-war-capture-loot.json` | `crates/engine/src/capture.rs` | `after_the_war` | 5 |
| `civil-war-palace.json` | `crates/engine/src/civil_war.rs` | `after_the_war` | 4 |
| `event-money.json` | `crates/engine/src/effects.rs` | `native_event_money` | 12 |

## `CHANGELOG.md` (Unreleased, Rules)

- **Taking a capital** follows the original after a civil war (row 12): the loot comes from the half the war leaves the old owner, who may also buy a new Palace. When no civilization is free for
  the rebels, the old owner's most central city starts a Palace.
- **Scenario events that change money** stay within 0 and 30,000 gold, as in the original, and leave barbarians and destroyed civilizations out.
- A saved game in which one of these happened can be refused; all others load.

## `Makefile` (`py_compile` list)

`tools/civil_war_capture_check.py tools/event_money_check.py`

## `docs/scenario-engine-baseline.json`

Stale because of `crates/engine/src/effects.rs` only. Not refreshed. `actions.CHANGEMONEY.note` can become: "civ2.bak 0x4d1a81: the amount is a signed word, the result stays within 0 and 30000; barbarians and
dead civs are left out; supported receiver contexts only."

## `docs/codex-goal.md`, `docs/tracks/STATUS.md`

Row 12: done, with the merge commit. Log line: "Row 12: loot after a civil war, a Palace without a free civ, event money within 0 and 30,000; also the Palace the captured city keeps. New issues #865, #866."
