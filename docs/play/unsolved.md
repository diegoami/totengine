# Scenarios nobody wins yet

Neither the standard AI (the original's, `original-units-1`) nor a player program of ours wins these at the author's level, with the standard AI on all other sides. Nearest first: **points** is the best result of 24 games against what a marginal victory needs.

| # | Scenario | Side | Points | Needed | Of 24 games | Turns | Who works on it |
| ---: | --- | --- | ---: | ---: | --- | ---: | --- |
| 1 | The Rise of Rome | Ptolemaic Greeks | 7 | 9 | 24 draws | 250 | free |
| 2 | Bronze Age, Ancient Empires 1200 BC | Assyrians (or Egyptians, 23) | 24 | 30 | 4 draws, 20 defeats | 150 | free |
| 3 | World War II, Europe | Axis | 24 | 32 | 24 draws | 46 | free |
| 4 | Roman Civil Wars | Roman Senate | 16 | 24 | 24 draws | 164 | free |
| 5 | The Crusades | Seljuk Turks | 31 | 37 | 1 draw, 23 defeats | 125 | free |
| 6 | The Great War | Central Powers | 40 | 55 | 3 draws, 21 defeats | 66 | free |
| 7 | The American Civil War | Federals | 34 | 46 | 24 defeats | 84 | free |
| 8 | The Age of Napoleon | French | 16 | 27 | 2 draws, 22 defeats | 120 | free |

Far off, for later: Alexander the Great (Macedonians; a program wins on Chieftain and Warlord only), The Fall of Rome as Huns, Visigoths, Franks or Anglo-Saxons, Caesar's Gallic Wars (Romans, 32 of 50 points by hand), Ancient Empires 3500 BC (won once by hand with Babylon), Napoléon I, World War One, The First World War.

Counted on 28 December 2026, engine `ed19ae1f`, before later changes of the AI. Points as ToTPP counts them, a major objective three. The draws and defeats are those of the scenario's own table.

## How they are to be won

**The standard AI stays the base. We correct only where it goes wrong**: a city it leaves empty, an objective it never attacks, troops that stand idle, gold it does not spend. No whole new program, and no change of the engine or of the computer sides' play.

1. Look at 8 to 12 of its games with [`why_lost.py`](why-lost.md) and write one page: which points it holds at the end, which it loses, when and to whom, which it never attacks, what stands idle.
   It ends with the names of the [common fixes](common-fixes.md) to try; `try_fixes.py` plays them on the same seeds.
2. Choose the two or three corrections that bring the missing points. Test the chosen way by hand where it is in doubt.
3. Write them as a short file of tweaks on the standard AI. The base for it is being built; until it is merged, do steps 1 and 2.
4. Judge: criterion written first, a frozen commit, at least 24 fresh seeds, the standard AI alone on the same seeds beside it. Good enough: 12 wins of 24. Write down a miss as a miss.
