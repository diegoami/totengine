# Following a campaign

From the repository root, start with the record alone. No installation or engine is needed. Supply a known opening turn, or leave out `--start` to count end turns from zero. Give coordinates in seat units (east adds two to x). Without coordinates the text report lists the 15 most requested destinations. JSON includes them all.

```sh
python3 tools/player/campaign_trace.py docs/play/ae3500-hand/program-782403.orders 93,25 72,20 73,17 73,15 --start 2
python3 tools/player/test_trace.py
```

A request counts a recorded `move` or `goto`. The peak counts different slots requesting that destination in one turn. Repeats count matching consecutive movement requests for one slot, even across turns. Slots can be reused. Combat, delayed automatic movement and traffic can all produce repeated destinations. The record omits refused orders and private intentions.

## Observe a replay

Use the compatible seat executable and staged scenario described by the record, including events, rules and levels. For Babylon see [judged.md](../ae3500-hand/judged.md). Set `CIVTOT_HOME` and optionally `SEAT` as for [normal replay](../protocol.md). Run only trusted records.

```sh
python3 tools/player/campaign_trace.py docs/play/ae3500-hand/program-782403.orders 93,25 72,20 73,17 73,15 --replay --json > trace.json
```

Replay is an offline operation on a new process. The stock replay sends the recorded orders and answers. The observer reads the initial view and the seat after each action. It sends nothing, does not answer questions or request extra views, and does not consult the opponent. A refusal or board mismatch fails replay. With no recorded checksum, `board_verified` is false. Matching the final board checks the outcome only.

- `requests` remains a count of destinations. `replay.cohort` follows each own unit from its first request to the **first** supplied destination. Other points are observation sites. Identities combine slot and seat ID or a generation number after a visible absence on older seats. Reuse between views can escape detection without IDs.
- `departed` marks the first observed change from origin, including involuntary movement. `arrivals` records first exact sightings after enrolment and elapsed turns since enrolment. A path through a point between views can be missed. `last` is the latest observed position and `missing` the first absent turn. Survivors are observed through the last playable state only.
- `replay.events` distinguishes appearances, production notices, disappearances, city ownership changes, attack dispatches with reported losses, treasury deltas during orders and cohort relocations. On moves, negative `distance_delta` means closer by map distance, zero can be a detour or combat, and null means no comparable position. The result's `won` is present as a boolean for reported battles. A gain may be settlement or incitement. A disappearance may be disbandment, transformation or loss. Never infer a specific attacker from distance. Treasury changes include nonmilitary purchases and omit between-turn income and costs.
- `replay.samples` records turn openings with gold, own unit counts, held objective coordinates, city land guards and cohort stacks with adjacent foreign presence. Guards count role 0 or 1 land units with positive defence, including cohort members. A zero count flags exposure. A positive count cannot guarantee safety. Contact can be friendly. Check ownership changes between openings in events. The final game-over message does not provide a fresh playable view.
- `replay.indicators` counts stationary gotos, successful and failed reported attacks, losses named by defensive dispatches, negative treasury changes by action, exposed city turns and the largest cohort stack at turn opening. Repeated stationary requests are grouped by identity, origin and destination over the whole run. Check the event timeline before treating these as a continuous stall.
- For instrumented development runs, create `Trace(points)`, set `enrol_by_destination = False`, call `initial(player)` before play, then `assign(slot, target)` on each relevant assignment and `observe(player, arguments, result)` after each accepted action. The assignment events preserve repeated assignments. The cohort follows an identity from first assignment. Keep the trace out of decisions and compare both the full order sequence and the board with the frozen run. See the [Babylon investigation](babylon-postmortem.md).

Treat traces as local working material. They can contain unit and city names. Publish derived summaries only.
