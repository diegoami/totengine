# A march measured at checkpoints

The frozen [Babylon specialist](../../../tools/player/ae_babylon.py) already assigns quotas, protects a reserve at Nineveh and waits before attacking. Its assignment counter increases before any movement. The [registered series](https://github.com/diegoami/totengine-lab/tree/main/results/ae-babylon) and [postmortem](babylon-postmortem.md) motivate a narrower experiment. On Prince / Roving Bands, seed 782403 first held Nineveh on turn 290, 77 turns later than the hand win. There are 74 accepted orders to 93,25 and only two to 72,20. Changing the approach cannot alone solve late acquisition of Nineveh.

## Shared skill

[army.py](../../../tools/player/army.py) has no engine handle. A competing program supplies the assigned units from its seat, a distance function, and a readiness test. Sample each column once per turn before orders. For instance, a fleet can gather at a port and wait for loaded ships before sailing to an anchorage.

```python
from army import Checkpoint, Column

convoy = Column([Checkpoint(port, muster=3, wait=4), Checkpoint(anchorage)])
# Each turn, with the current assigned ships and cargo known to the player
destinations = convoy.observe(turn, ships, player.apart,
                              ready=lambda u: u["moves_left"] > 0 and loaded(u))
```

A checkpoint accepts positions within its radius. Ready members leave together when enough are present or when the earliest present ready member has been in range for the wait limit. A zero wait permits immediate departure. A held member or one within the final radius receives no goal. Leaving a radius before release restarts its wait. The caller decides whether and how to issue orders and must account for any outstanding automatic movement.

Events are `[turn, event, unit_id, zero_based_checkpoint]`. Read `assigned`, `in_radius`, `released`, `stalled` and `left_roster` literally. A release only authorizes movement. A later `departed` event means the member was seen outside that checkpoint’s radius after release. It may have moved in any direction. A unit leaving the roster might have been reassigned. A stall means no shorter observed distance for the configured interval, including deliberate detours. Sampling may miss intermediate positions or deaths within the turn. Unit IDs come from the human seat and differ from reusable order slots. Retain the column only within the same game and route.

## Babylon development hypothesis

[ae_babylon_dev.py](../../../tools/player/ae_babylon_dev.py) subclasses the frozen player. It preserves the opening, other campaigns and the assault routine. The Hattusas expedition aims to leave three fighters at Nineveh, gather six rested troops there for up to eight turns, pass 103,35 and regroup by 93,25 in threes for up to two turns. It uses 75,15 on the approach, following the [actual hand orders](../ae3500-hand/turns-20030.md) on turns 231–232. The hand strategy also mentions 72,20. An order destination cannot establish the exact path. At a three-turn stall it tries LandWar's adjacent clearance and known-ground routing, then falls back to the seat's go-to if still stationary. No forced declaration of war is added. Judge output stores the events under `parts.column`.

This is a development candidate. Its holds may cost valuable turns, regrouping can increase exposure to stack losses, and it cannot guarantee a safe route. The inherited siege logic can still attack with too few rested survivors. Compare approach timing and actual occupation as well as deadline ownership. Keep the staged file, events, policy and levels fixed. Develop on spent seeds, then register new matched arms in the lab before any judgement.
