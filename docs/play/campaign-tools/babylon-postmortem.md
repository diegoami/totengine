# Where the Hattusas expedition lost momentum

**All 54 assigned units left their starting squares. Only one was observed at 93,25 and none at the next waypoint.** The frozen specialist took Nineveh 77 turns later than the hand player on its best seed. It then lost almost its whole expedition on the road. Earlier launches alone did not solve the concentration problem in the other games.

## Evidence

Babylon seat 2, staged Prince (2) / Roving Bands (1), six `original-units-1` opponents. The original source scenario is Deity (5) / Raging Hordes (3). See the [judged records](../ae3500-hand/judged.md) for staging and engine commits. These are historical outcomes and new counts of recorded requests, with no new judged games.

| Milestone | Hand 20030 | Frozen 782403 |
| --- | ---: | ---: |
| Nineveh first held | T213 | T290 |
| First request to 93,25 | T226 | T291 |
| Turns from that order to deadline T352 | 126 | 61 |
| Requests to 93,25 / different slot numbers | 35 / 10 | 74 / 28 |
| Largest number of slots requesting 93,25 in a turn | 6 | 5 |
| Requests to 72,20 / slots | 0 / 0 | 2 / 1 |
| Requests to 75,15 / slots | 37 / 7 | 0 / 0 |
| Requests to 73,17 / slots | 33 / 7 | 0 / 0 |
| Requests to 73,15 / slots | 19 / 6 | 0 / 0 |
| Objectives at deadline | 5/7 | 4/7 |

The hand record shows six slots targeting 93,25 together by T228. Five requested 75,15 on T231 and six on T232. Five targeted 73,17 on T236 and a sixth on T237. Nine direct moves and one goto named Hattusas on T237. The [diary](../ae3500-hand/diary.md) records two losses and four entries. The counts above span the whole game, including subsequent defence. Although the strategy names 72,20 as an approach, the player never specified it as a destination. Replay still shows all six there during T236. This illustrates why destination counts alone can mislead.

In 782403, `Babylon.assign` increments `sent` on assignment and never decrements it. Its 54 Hattusas assignments include orders to stage at Nineveh and can include reassignments. The 28 different slots requesting 93,25 first did so on 19 different turns from T291 to T333, at most three new slots per turn. First requests continued 30 turns beyond the last order targeting 72,20. Slot 309 made both requests to 72,20 on T302–303. Its last order was a direct move to 83,27 on T303. The last recorded orders of those 28 slots were 15 moves, nine gotos and four fortifications. Slot reuse prevents equating these totals with unique units or attrition.

## What happened to the units

The hand replay matched board `0c8fcf53b8b6a350`. An instrumented run of the frozen program matched all 2,276 recorded actions and answers in sequence and board `3f2c0f3f37ae01ac`. Both ran with the staged version 50 scenario and matching events on engine `7c03ec61`. These counts use own slot plus unit ID through the last playable state on T351.

* **Launch and concentration.** The program made 54 assignments to 54 identities between T291 and T351. Every one changed position. Four began at Nineveh and 24 others were observed on its exact square. At turn openings west of Nineveh (x below 113), the largest stack of these units numbered two. The hand player's first six were all on 93,25 at the opening of T231. On T237 five were on 73,17 and one on 72,20. Four were inside the capital on T238.
* **Interception.** After assignment the program's units won 136 reported attacks and lost nine. Each loss immediately removed the attacker. Another 41 identities disappeared between turns. Every disappearance coincided with a defensive loss dispatch on the last known square at the next observation. This strongly supports combat attrition. A dispatch names the kind of lost unit and lacks a unique ID, so individual defensive kills remain inferred. Four late replacements assigned T348 or T351 were still on the eastern approach at T351.
* **Furthest progress.** Unit 309 (ID 1872) left 136,78 on T292, reached Nineveh on T297 and 93,25 on T301. It disappeared on T304 with a loss reported on 85,27. None of the 54 was observed at 72,20, 73,17 or Hattusas. Exact sightings omit movement between samples. No result established a zone-of-control block. Only 12 accepted gotos by assigned units left their positions unchanged immediately.
* **Continuing losses.** The program made 38 more assignments after T303. Ten last sightings were at 119,41 from T317 through T346, including six attacks lost into 118,40 from T335 through T344. In the hand game even the four later reinforcements sent on T336 all vanished on T339 around 101,33. The successful opening route had become dangerous too.

The strongest immediate test is to protect the approach to the staging city, keep a separate garrison and require a concentrated group before departure. Use fresh attack reports to suspend reinforcement through repeated loss sites. Test an alternate route against the same starting conditions. The observations cannot prove another route was safe.

## Other failures

Across the [24 frozen program records](https://github.com/diegoami/totengine-lab/tree/75fb765/results/ae-babylon/program), 12 games requested 93,25, nine requested 72,20, six requested 73,17 and one requested 73,15. No game had two distinct slots request 73,17 in the same turn. These are destination counts, independent of automatic movement or adjacent waypoint skipping.

| Seed | 93,25 first turn / slots | 72,20 slots | 73,17 requests / slots | 73,15 requests | Final held |
| --- | ---: | ---: | ---: | ---: | ---: |
| 782408 | 255 / 14 | 3 | 0 / 0 | 0 | 2 |
| 782411 | 215 / 22 | 11 | 2 / 1 | 0 | 1 |
| 782415 | 193 / 4 | 4 | 1 / 1 | 1 | 2 |
| 782422 | 193 / 2 | 2 | 45 / 1 | 0 | 1 |

In 782422 all 45 requests to 73,17 used slot 235 from T208 to T294. This is a useful stress case for a progress alarm. In 782415 the lone request to Hattusas came on T207, thirty turns earlier than the hand attack. The matched idle and original-AI controls each won zero of 24. Idle issued no movement requests. The arena AI summaries record objectives without individual seat orders. Neither supplies a comparable assault trace.

Two additional stock replays with the matching staged events and engine 7c03ec61 reached the recorded boards. Seed 782404 received 126 attack dispatches, gained five cities and lost five. No request targeted 93,25 and the player finished with one capital. In 782405 there were 303 attack dispatches, 25 gains and 14 losses. All four requests to 93,25 came from a single identity on T202–203. It changed position and disappeared without a recorded exact sighting at that waypoint. This player held two capitals at the deadline. Counts cover each entire campaign.

## Reproduce and test the hypotheses

```sh
for f in docs/play/ae3500-hand/{babylon-prince-20030,program-782403}.orders ../totengine-lab/results/ae-babylon/program/*.orders
do
  python3 tools/player/campaign_trace.py "$f" 93,25 72,20 75,15 73,17 73,15 --start 2
done
```

Add `--json` to inspect `slot_trails` from the first request to 93,25. These files alone cannot establish how many of the 54 assignments departed, died, diverted, encountered zones of control, or reached each point. Use the surveyed version 50 scenario with the matching Babylonian events. A separate version 40 archive is unsuitable for this comparison. Use [replay and assignment observations](diagnostics.md) to compare simultaneous rested troops, observed contacts and disappearances. Test a launch from a secure base, require coordinated arrivals, and stop feeding a route after repeated observed failures. Track whether these measures cost the base or delay other capitals.

## Reproduce the assignment audit

With the matching installation and engine, run from the repository root. This development-only observer instruments the unchanged frozen policy. It declines to report an assignment history if any order, answer or final board differs. It uses no privileged state. The independent stock replay follows destination cohorts and does not invoke this policy.

```sh
PYTHONPATH=tools/player python3 - <<'PY'
import json
from ae_babylon import Babylon, HATTUSAS, ROUTES
from campaign_trace import Trace

with open("docs/play/ae3500-hand/program-782403.orders") as f:
    record = json.load(f)
trace = Trace([*ROUTES[HATTUSAS], HATTUSAS])
trace.enrol_by_destination = False

class Monitor(Babylon):
    def assign(self, turn):
        previous = self.missions.copy()
        super().assign(turn)
        for slot, mission in self.missions.items():
            if mission[0] == HATTUSAS and previous.get(slot) is not mission:
                trace.assign(slot, HATTUSAS)

    def act(self, action, **args):
        result = super().act(action, **args)
        if result.get("ok"):
            trace.observe(self, args, result)
        return result

seat = Monitor(record["scenario"], record["civ"], record["seed"])
try:
    trace.initial(seat)
    seat.play()
    if seat.orders != record["orders"] or seat.over["board"] != record["board"]:
        raise ValueError("diverged from the frozen game")
    print(json.dumps(trace.report(record)))
finally:
    seat.close()
PY
```

## Follow-up with a larger muster

On ebcf3c06 the [wave player](../../../tools/player/ae_babylon_wave.py) kept three defenders and aimed to release six healthy chariots together. It allowed a group of three from T333. On 20030 it first held Nineveh at T336, released six westward and finished with Ur and Nineveh. On 782403 it took Nineveh at T321 and Ecbatana at T322, released three and held 3/7. On 782411 it sent 34 units toward Nineveh, never held it and finished at 1/6. All three reached T352 and lost. All boards matched on replay. The recorded releases count unit identities assigned to leave, not confirmed arrivals. These are development repeats on the same staged Prince / Roving Bands copy. [Orders and measurements](https://github.com/diegoami/totengine-lab/tree/a93ffdeb/results/assisted-walks).

This policy checks fresh loss sites on the western leg only. Move the experiment upstream. Log each unit reaching 119,41 and Nineveh, including health, losses and time there. Compare an escorted first approach with the existing rush while holding the economy fixed. Leave the frozen program and its judgment unchanged.

I also replayed the [previous hand victory](../ae3500-hand/20030-raw.orders) on ebcf3c06 with its recorded corrections. It reproduced board `0c8fcf53b8b6a350`, 5/7 at T352. The staged installation supports the winning recording. This verification does not add another hand attempt.
