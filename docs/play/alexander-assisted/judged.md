# Alexander the Great · Macedonian Greeks, seat 1

The scenario's own levels are Deity (5) and Restless Tribes (2). All opponents used original-units-1. The first [advisor-assisted hand attempt](diary.md) used the difficulty override Chieftain (0), keeping barbarian activity unchanged. The two previous Deity defeats and Chieftain stalemate remain in [the earlier records](../alexander-hand/README.md).

Seed 31001 on ebcf3c06 reached 21 on T84 and finished with **Marginal Victory, 21/30 on T150**. An independent stock replay matched board `c28575c6416ceb3f`. [Strategy](strategy.md) · [Orders](31001.orders)

With the matching stock seat and Scenario/ALEXANDR/Alexandr.scn in the working installation, run from the repository root.

```sh
python3 tools/player/seat.py replay docs/play/alexander-assisted/31001.orders
```

This is a hand result. It supplies no judged program win rate.

## Scripted rehearsal and transfer tests

I converted the hand game into a fixed timetable with live unit selection. The [player](../../../tools/player/alexander_coast.py) matches an actor by type and position, follows its identity across turns, checks ownership and routes distant moves. It answers diplomacy through the stock player. Run `python3 tools/player/alexander_coast.py` to regenerate the role list from the verified hand game.

On the same engine and levels, it reproduced 31001 exactly. This is a training check. On 31101 it took Ephesus, Sardis and Miletus by T6, then stopped gaining cities and finished with 10/30. On 31102 it took Ephesus, Sardis and Halicarnassus by T15, finishing with 12/30. Both lost. Neither captured Tyre. The timetable skipped 117 and 155 orders respectively for lack of a matching actor. All three boards replayed exactly. [Development records](https://github.com/diegoami/totengine-lab/tree/play/assisted-walks/results/assisted-walks).

Replace the T25 departure with a check for two loaded transports, three guns and cavalry. If short, train or redirect troops and wait for an actual landing before assaulting. Verify transfer on unused development games before judging. Keep Restless Tribes fixed. After Chieftain, play Warlord, Prince, King, Emperor and Deity in order, winning each by hand before testing the script there.
