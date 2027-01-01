# Scenarios nobody wins yet

Neither the standard AI (the original's, `original-units-1`) nor a player program of ours wins these at the author's level, with the standard AI on all other sides. Nearest first: **points** is the best result of 12 games against what a marginal victory needs.

| # | Scenario | Side | Points | Needed | Of 12 games | Turns | What goes wrong |
| ---: | --- | --- | ---: | ---: | --- | ---: | --- |
| 1 | Bronze Age, Ancient Empires 1200 BC | Egyptians | 24 | 30 | 3 draws, 9 defeats | 150 | 121 of 145 soldiers idle; Gaza, Askelon, Canopus fall at once with one soldier inside |
| 2 | The Rise of Rome | Ptolemaic Greeks | 6 | 9 | 12 draws | 250 | peace with nearly all, no objective ever attacked, 5,000 gold unspent |
| 3 | World War II, Europe | Axis | 25 | 32 | 12 draws | 46 | |
| 4 | Roman Civil Wars | Roman Senate | 16 | 24 | 12 draws | 164 | |
| 5 | The American Civil War | Federals | 38 | 46 | 12 defeats | 84 | |
| 6 | The Crusades | Seljuk Turks | 26 | 37 | 12 defeats | 125 | |
| 7 | The Age of Napoleon | French | 15 | 27 | 12 defeats | 120 | |
| 8 | The Great War | Central Powers | 39 | 55 | 1 draw, 11 defeats | 66 | |

Far off, for later: Alexander the Great (Macedonians; a program wins on Chieftain and Warlord only), The Fall of Rome as Huns, Visigoths, Franks or Anglo-Saxons, Caesar's Gallic Wars (Romans, 32 of 50 points by hand), Ancient Empires 3500 BC (won once by hand with Babylon), Napoléon I, World War One, The First World War.

Counted on 1 January 2027, engine `7deb6871`, seeds 1 to 12; all counted scenarios are in [`standard.json`](standard.json). In Bronze Age the Assyrians once reached 28, but 0 to 15 in most games. Points as ToTPP counts them, a major objective three. The draws and defeats are those of the scenario's own table.

## How they are to be won

**The standard AI stays the base. We correct only where it goes wrong**: a city it leaves empty, an objective it never attacks, troops that stand idle, gold it does not spend. No whole new program, and no change of the engine or of the computer sides' play.

1. Look at 8 to 12 of its games with [`why_lost.py`](why-lost.md) and write one page: which points it holds at the end, which it loses, when and to whom, which it never attacks, what stands idle.
2. Choose the two or three corrections that bring the missing points. Test the chosen way by hand where it is in doubt.
3. Write them as a short file of tweaks on the standard AI. The base for it is being built; until it is merged, do steps 1 and 2.
4. Judge: criterion written first, a frozen commit, at least 24 fresh seeds, the standard AI alone on the same seeds beside it. Good enough: 12 wins of 24. Write down a miss as a miss.
