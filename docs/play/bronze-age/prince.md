# Bronze Age practice on Prince

Ancient Empires 1200 BC, engine `ea8ce885`, Prince (2) and Raging Hordes (3),
with the scenario’s ToTPP rules. A marginal victory takes 30 of 52 points
at turn 150. Every computer opponent uses `original-units-1`. In the player
seat, both the untouched and adjusted AI use `sees="seat"`.

## All-computer results

Eight complete games on practice seeds 1–8, with the original AI in all
seven seats. The same eight games supply each row.

| Civilization | Final points by seed | Mean | W–D–L |
| --- | --- | ---: | ---: |
| Sea Peoples | 3, 6, 8, 3, 17, 10, 1, 1 | 6.1 | 0–0–8 |
| Babylonians | 18, 0, 9, 0, 11, 1, 8, 0 | 5.9 | 0–0–8 |
| Hittites | 0, 0, 0, 0, 0, 0, 0, 0 | 0.0 | 0–0–8 |
| Assyrians | 0, 19, 7, 26, 0, 14, 16, 25 | 13.4 | 0–2–6 |
| Egyptians | 20, 16, 18, 13, 13, 18, 17, 14 | 16.1 | 0–0–8 |
| Greeks | 4, 6, 7, 4, 6, 4, 7, 6 | 5.5 | 0–0–8 |
| Minor Powers | 4, 3, 2, 4, 3, 3, 2, 3 | 3.0 | 0–0–8 |

Assyria came closest to victory with 26 and 25 points. Egypt had the highest
mean and kept at least its opening 13 points in all eight games. The
all-computer table measures the computer’s rules. The player-seat comparisons
below control for the different production, upkeep and diplomacy rules.

### Restless Tribes compared with Raging Hordes

I repeated the same eight all-computer games on `ea8ce885` with Restless
Tribes (2). Prince, the scenario rules, and the line-up stayed the same.
Each setting produced zero wins. Egypt's mean moved from 16.125 to 16.25
points. Assyria's best final score moved from 26 to 25. Barbarians took
45 cities under Raging Hordes and 44 under Restless Tribes, including 28
and 27 objective captures respectively. These counts include recaptures.

In both sets, the Sea Peoples took Gaza and Askelon on turn 2 and Canopus
on turn 13 in every game. Barbarians took one Egyptian objective in each
set, Damascus in seed 1. They took the Hittite objectives Ancyra and
Hattusas on turns 7 and 9 respectively in every game under both settings.
On Prince, the ordinary arrival phase becomes eligible on turn 90 with
Raging Hordes and turn 99 with Restless Tribes. The early losses precede
both arrival checks. [Arrival rules](../../../crates/engine/src/barbarians.rs)

I also repeated Egyptian seed 1 with the untouched, seat-visible AI in the
player's seat. Observations matched through turn 92. At turn 100 the seat
held 7 points under Raging Hordes and 9 under Restless Tribes. Both games
finished with 9 points at turn 150. The Restless Tribes final board was
`35eb762700a4a4b7`.

## Backtracking from the Egyptian opening

On seed 1, the untouched player seat lost Gaza and Askelon in the opening
and Canopus by turn 13. Keeping seven defenders in Canopus held it through
turn 20. Egypt had 9 points then, one below the untouched seat, which still
held Hazor and had retaken Gaza. A local defense can work while the front as
a whole gets worse.

The library’s `try_fixes.py --from` ran four fixes from the same turn-4
checkpoint through turn 15. Each arm reached 10 points. `guard_objectives`
held one more city and retained five more units than the end-turn control,
after spending 179 gold. `use_idle`, `hold_conquered` and `spend_gold` had
little or no effect in this short window. This first check let the seat end
its turns between fix orders.

I then restored the untouched player seat’s **same turn-14 board** for five
continuations to turn 30. The standard AI played in every arm. Both the board
checksum and the digest of the starting observation matched before the arms
gave orders. The policy’s private memory began fresh at the checkpoint in
every arm.

| Correction | Points | Cities | Units | Gold spent by the fix |
| --- | ---: | ---: | ---: | ---: |
| Untouched | 9 | 18 | 48 | 0 |
| `guard_objectives` | 9 | 18 | 57 | 19 |
| `use_idle` | 10 | 20 | 57 | 0 |
| `hold_conquered` | 10 | 20 | 57 | 120 |
| `spend_gold` | 9 | 18 | 48 | 0 |

These are practice continuations. The strongest observed effects were keeping
more units available and turning one of those advantages into one extra point.
The finished games below are the measure of whether an opening lead lasted.

## The other player seats

Each pair began at turn 1 on seed 1 and stopped at the beginning of turn 25.
The Sea Peoples’ trial used the existing path and combat helpers to try
nearby objectives before taking orders from the AI.

| Seat | Change | Standard points | Trial points | What changed |
| --- | --- | ---: | ---: | --- |
| Sea Peoples | Try nearby objectives first | 11 | 11 | 67 units and 212 gold versus 57 and 88. |
| Babylonians | `use_idle` | 7 | 6 | Lost one additional objective. |
| Hittites | `guard_objectives` | 1 | 2 | Kept one more objective despite losing most of the opening domain. |
| Assyrians | `hold_conquered` | 4 | 6 | Kept two additional objectives on this seed. |
| Greeks | `guard_objectives` | 2 | 2 | Spent 190 gold on defense and finished with three more units. |
| Minor Powers | `guard_objectives` | 6 | 6 | Kept one more town overall, with seven fewer units. |

Assyria then played seed 4, its strongest all-computer game, in the player
seat. The untouched arm was eliminated on turn 107. With
`hold_conquered`, it was eliminated on turn 71. The opening gain on seed 1
was insufficient evidence to keep the fix for Assyria.

Continuing the Hittite arms from the opening through elimination reversed
their early ordering as well. The guarded seat was eliminated on turn 52
and the untouched seat on turn 90. The Prince policy keeps the standard
AI's decisions for these six civilizations.

## Egypt's campaign plan

The chariot plan protects Canopus for the first 14 turns, researches Chariot
Tactics, builds Chariot IVs in seven inland depots and gives the army a
sequence of land objectives to work toward. It shifts from research to tax
income on turn 16. The untouched seat had 10 points and 54 units on turn 35.
The plan had 11 points and 60 units. With `use_idle` it had 11 points and
78 units. At turn 80 the plan without `use_idle` had 52 Spearmen and 11
Chariot IVs among 94 units. Only Byblos and Damascus were known objectives
held by a current enemy.

I restored that turn-80 board to try alternative continuations. Ranking
spare attackers by striking strength divided by travel time finished turn
105 with 10 points and 72 units. The same board continued with the earlier
plan had 12 points and 97 units. The late concentration change was dropped.
`buy_towns` spent 2,563 gold and briefly reached 14 points, then finished
at 12 with 57 units. `spend_gold` spent 3,526 gold and also finished at 12
points. The earlier plan finished this checkpoint comparison with the same
score and 1,645 gold still available.

The first chariot-only run hit my wall-time limit on turn 119. Its
continuation from the saved turn-110 board finished with 12 points. I
removed the limit for the candidate run, which keeps its full opening and
the policy's memory from turn to turn.

One last comparison restored the candidate's turn-100 board. At turn 125,
the continuation with `use_idle` alone had 14 points. Adding `buy_towns`
reached 16 after paying 2,807 gold. The uninterrupted candidate still held
17 at turn 125. The purchase orders earned points in this fork, while their
value over a full run remains unmeasured.

## Deadline results

| Practice seed | Standard AI in the same seat | Egyptian policy | Change | Policy verdict | Replay |
| ---: | ---: | ---: | ---: | --- | --- |
| 1 | 9 | 17 | +8 | Marginal defeat | [Orders](prince-egypt-seed1.orders) |
| 2 | 14 | 12 | −2 | Marginal defeat | [Orders](prince-egypt-seed2.orders) |

The candidate averaged 14.5 points against 11.5 for the untouched AI.
It won neither game. On seed 1 it held more of the eastern coast, and its
last observation showed 137 units and 1,922 gold. On seed 2 it finished
with 39 cities but scored only 12 objective points. The redistribution and
production changes can create a larger army and gain ground, but the
planner still fails to turn enough of that into objectives. These two
practice seeds do not establish an improvement on fresh games.

## Running the policy

The Python module is [`tools/player/tweaks/bronze_age.py`](../../../tools/player/tweaks/bronze_age.py).
Egypt is its default seat. Set `BRONZE_AGE_CIV` to another civilization's
number to use the same standard AI in that seat. Pass the Prince and
Raging Hordes options explicitly. The scenario file keeps its native levels.
Set `CIVTOT_HOME` to the installation and, to reproduce these results,
`SEAT` to the release example built at `ea8ce885`.

```bash
python3 tools/player/judge.py --difficulty 2 --barbarians 3 \
  --orders /tmp/bronze-prince-orders tweaks.bronze_age 1,2
```

For the matched control, start the same scenario and seat with `led(sees="seat")`
and the same difficulty and barbarian settings. The all-computer table uses
the observer instead, where each whole-game trace scores all seven civilizations.

```bash
python3 tools/player/why_lost.py Scenario/ToT_AE-1200BC/ae-1200b.scn 5 1-8 \
  --difficulty 2 --barbarians 3 --keep /tmp/bronze-prince-baseline
```
