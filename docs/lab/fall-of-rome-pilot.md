# Fall of Rome human-seat pilot

Use the supplied `FallRome/ROMFALL.scn` and the West Roman seat, civilization 1, for the first single-map comparison. Keep the fixture and executable private. Use a fresh interactive start at the stored difficulty, then save at the first opportunity for the human player to act. Record the original executable hash, save hash and scenario dependency hashes. Start a second original session from the save for the reload comparison.

At `a120d7b54863eac25b5ce4b5780b883f37a06db8`, a headless boot with the supplied override reads version `0x32`, turn 0, calendar value 5159, difficulty 5, one stored 75×120 map, 710 unit slots and 146 cities. The first city entry is Roma, size 15, owner 1. This is a boot summary. `ORACLE1.SAV` has a different hash and 711 unit slots. The clone can read that snapshot with Original's rules, but fails earlier on the pristine scenario's rules override. It cannot substitute for the matched opening.

```sh
totctl boot "$CIVTOT_HOME/FallRome/ROMFALL.scn" --rules "$CIVTOT_HOME/FallRome/Rules.txt"
```

Compare the West Roman opening alert, owned units and cities, known foreign cities, map visibility and pending choices before admitting a headless controller. Verify one capture and one loss with an objective-bearing city, one scripted event and its persisted event state, then compare the deadline with the opposite player. Require the fixture and resource hashes on resume. The accepted action log must replay with the seat policy disconnected.

Treat rejection, timeout, unresolved outcome and victory as separate results. Conquest requires an explicit ending for the chosen seat. A script can end play without choosing a winner. An objective result needs the designated civilization's score and both-side threshold evidence. The supplied scenario may use its own calendar, so retain the raw date and the displayed date in the comparison.

The original installation was restored and fingerprinted in Cloud. Wine did not reach an interactive game window there. The generated headless controller, existing experimental Original checkpoint and any all-AI scenario playback do not establish this pilot's human-seat admission. Keep the first native scenario outcome open until the matched reference is available. [Pilot](https://github.com/diegoami/totengine/issues/855) · [Ending classification](https://github.com/diegoami/totengine/issues/856)
