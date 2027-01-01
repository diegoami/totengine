# Scenarios nobody wins yet

What the standard AI (the original's, `original-units-1`) reaches when it leads **the person's side**, with the standard AI on all other sides, on Prince, seeds 1 to 8, 1 January 2027. Nearest to a win first. The sides are those the authors mean a person to play ([their words](../scenario-readmes.md)).

| # | Scenario | Side | Result of 8 games | Points | A win needs |
| ---: | --- | --- | --- | --- | --- |
| - | The American Civil War | Confederates | **solved at Prince: [24 of 24](civil-war-south/judged.md)** with three common fixes, 1 January 2027; the standard AI alone 7 of the same 24 | the Federals hold 30 to 40 | the Federals at 40 or fewer |
| - | The Rise of Rome | Ptolemaic Greeks | **solved at Prince: [14 of 24](rise-of-rome/prince-judged.md)** by wonders, walls and guards, 1 January 2027; the standard AI alone 0 of the same 24 | 9 to 11 in the games won | 9 |
| 3 | Roman Civil Wars | Roman Senate | 8 draws | 13 to 15 | 24 |
| 4 | World War II, Europe | Axis | 7 draws, 1 defeat | 15 to 20 | 32 |
| 5 | The American Revolution | British | 2 draws, 6 defeats | 10 to 20 | 24 |
| 6 | The Age of Napoleon | French | 8 defeats | 10 to 12 | 27 |
| 7 | Alexander the Great | Macedonian Greeks | 8 defeats | 7 in every game | 21 |
| 8 | Constantine | Constantine's Romans | 8 defeats | the Western Dyarchy holds 17 to 20 | the Western Dyarchy at 7 or fewer |
| 9 | The American Civil War | Federals | 8 defeats | 26 to 31 | 46 |
| 10 | Bronze Age, Ancient Empires 1200 BC | Egyptians | 7 defeats, wiped out once | 4 to 14 | 30 |
| 11 | Jihad, the Rise of Islam | Arabs | wiped out in 7 of 8 | | the Byzantines at 18 or fewer |

**Solved on 1 January 2027: The American Civil War as the Confederates**, 24 of 24 fresh games on Prince with the standard AI and three common fixes (guard_objectives, spend_gold, calm_cities); the standard AI alone won 7 of the same.

The same three fixes elsewhere, Prince, seeds 1 to 8: The American Revolution 5 draws and 3 defeats (12 to 19 points), World War II 8 draws (17 to 22), The Rise of Rome 8 draws (4 to 6), Napoleon 11 to 13 points, Constantine's Romans, Alexander, the Egyptians and the West Romans no better. They keep what one has; what is missing there is an AI that takes objectives.

The Crusades are no open case: the English Normans win 8 of 8 decisively, for the Seljuk Turks, whose objectives decide, fall by themselves. Partner programs of ours win The Fall of Rome (West Romans), the Falklands War (British) and Hannibal (Carthaginians). Not measured here: Ancient Empires 3500 BC (won once by hand, with Babylon), Caesar's Gallic Wars, Napoléon I, the World War One scenarios.

**Two seats, two results.** [`standard.json`](standard.json) has the same AI as a COMPUTER's side at the author's level. A computer's side has advantages that a person's has not (no upkeep; on Emperor and Deity cheaper building), so its figures are higher and say nothing about how near a person's side is to a win.

What the missing points can be made of, town by town: [World War II](missing-points/world-war-ii.md) · [The American Revolution](missing-points/american-revolution.md).

## How they are to be won

**The standard AI stays the base. We correct only where it goes wrong**: a city it leaves empty, an objective it never attacks, troops that stand idle, gold it does not spend. No whole new program, and no change of the engine or of the computer sides' play.

1. Play 8 games of it in the person's seat (`tools/player/standard.py`) and write one page: what costs the victory. [`why_lost.py`](why-lost.md) helps with the map and the targets, and ends with the names of the [common fixes](common-fixes.md) to try; `try_fixes.py` plays them on the same seeds.
2. Choose the two or three corrections that bring the missing points.
3. Write them as a short file of tweaks (`docs/play/protocol.md`), with the common fixes where they fit. One change at a time, on the same seeds.
4. Judge: criterion written first, a frozen commit, at least 24 fresh seeds, the AI without tweaks on the same seeds beside it. Write down a miss as a miss.
