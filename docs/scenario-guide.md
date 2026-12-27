# Scenarios to watch, and who comes out ahead

**These are games of computer players among themselves.** They show which side comes out ahead with which AI. They are not a way to win: nobody plays to a plan here, and a seed only starts the same game again.

Every game named here was replayed on engine commit `81bc1627`. Computer play changes after that commit: on a newer version the same seed plays another game. To see the games of this page, `git checkout 81bc1627` first.

Each scenario plays itself: a computer player for every civilization, and you look on. The first command of a pair opens your browser, the second a window of its own. What to do once and each time before it, and how to play one yourself: [step by step](https://github.com/diegoami/totengine/issues/905). The commands for Windows and the other choices: [the user guide](manual.md#watching-from-the-command-line). While it plays, **Space** holds it, **1** to **4** set the speed, **F** follows another civilization, **V** shows the whole map, **H** shows only the map with the list and the messages lying on it, and **L** and **M** hide those two.

**Two kinds of computer player.** "The original's AI" is the original game's, ported; "ToTEngine's own" is ours and weaker. The same file, players and seed play the same game until computer play changes.

**What a win is.** Points are the scenario's objectives, a major one three points, as ToTPP counts them with `[MajorObjective]` on. Without that in your `TOTPP.ini` the clients count each ordinary objective once and the major ones not at all, and may show another verdict. The tables say how a civilization fared by the scenario's own thresholds at its last turn. Where the objectives of one civilization decide, its defeat is a victory of the others; the tables count its own. Where each is judged by its own, they name the winners and whoever has a computer player of its own. *Games* are the sound ones; they were counted while the engine was still changing, so a count can be off by a game, but every game a command starts was replayed on the commit above. *Faulty* ones, in which the original's AI came to something ToTEngine does not have yet, are left out of everything else. *About a game* is roughly how long one took without pictures on a small server that played four or more at a time, some of them with an earlier and slower build; alone it is quicker.

**Scenarios of the older editions and of the Scenario League** are not part of Test of Time. [The list of all scenarios](scenarios.md) says where each comes from; put it into the folder named here, with everything that lay beside it. ToTEngine converts an older file when it opens it, and plays it by Test of Time's rules.

These are games of our engine. They do not say how the original would end them.

## At a glance

Which side comes out ahead most often, and with which computer players. The commands are under each scenario.

| Age | Scenario | Comes out ahead | Who plays | Won |
| --- | --- | --- | --- | ---: |
| Ancient | [Bronze Age, Ancient Empires 1200 BC](#bronze-age-ancient-empires-1200-bc) | Sea Peoples | the original's for the Sea Peoples, ToTEngine's own for the others | 24 of 24 |
| Ancient | [Alexander the Great](#alexander-the-great) | Macedonian Greeks | the original's for the Macedonian Greeks, ToTEngine's own for the others | 16 of 24 |
| Ancient | [Hannibal](#hannibal) | nobody | the original's for the Carthaginians, ToTEngine's own for the others |  |
| Ancient | [Roman Civil Wars](#roman-civil-wars) | nobody | the original's for the Syrian Legions, ToTEngine's own for the others |  |
| Ancient | [Constantine](#constantine) | Western Dyarchy | the original's for the Western Dyarchy, ToTEngine's own for the others | 24 of 24 |
| Ancient | [The Fall of Rome](#the-fall-of-rome) | West Romans | the original's for the West Romans, ToTEngine's own for the others | 24 of 24 |
| Ancient | [The Fall of Rome, the West Romans' version](#the-fall-of-rome-the-west-romans-version) | West Romans | the original's for the West Romans, ToTEngine's own for the others | 24 of 24 |
| Ancient | [The Fall of Rome, the Byzantines' version](#the-fall-of-rome-the-byzantines-version) | Byzantines | the original's for the Byzantines, ToTEngine's own for the others | 24 of 24 |
| Ancient | [The Fall of Rome, the Huns' version](#the-fall-of-rome-the-huns-version) | Huns | the original's for the Huns, ToTEngine's own for the others | 24 of 24 |
| Ancient | [The Fall of Rome, the Vandals' version](#the-fall-of-rome-the-vandals-version) | Vandals | the original's for the Vandals, ToTEngine's own for the others | 24 of 24 |
| Ancient | [The Fall of Rome, the Visigoths' version](#the-fall-of-rome-the-visigoths-version) | Visigoths | the original's for the Visigoths, ToTEngine's own for the others | 10 of 24 |
| Ancient | [The Fall of Rome, the Francs' version](#the-fall-of-rome-the-francs-version) | Francs | the original's for the Francs, ToTEngine's own for the others | 13 of 24 |
| Ancient | [The Fall of Rome, the Anglo-Saxons' version](#the-fall-of-rome-the-anglo-saxons-version) | Anglo-Saxons | the original's for the Anglo-Saxons, ToTEngine's own for the others | 8 of 24 |
| Medieval | [Jihad, the Rise of Islam](#jihad-the-rise-of-islam) | Byzantines | the original's for the Byzantines, ToTEngine's own for the others | 24 of 24 |
| Medieval | [The Crusades](#the-crusades) | Seljuk Turks | the original's for the Seljuk Turks, ToTEngine's own for the others | 24 of 24 |
| Renaissance and discovery | [The Spanish Armada](#the-spanish-armada) | Spanish | the original's for the Spanish, ToTEngine's own for the others | 24 of 24 |
| Renaissance and discovery | [The Thirty Years' War](#the-thirty-years-war) | Polish | the original's for the Danish, ToTEngine's own for the others | 18 of 24 |
| 18th century and Napoleonic | [The American Revolution](#the-american-revolution) | British | the original's for the British, ToTEngine's own for the others | 24 of 24 |
| 18th century and Napoleonic | [The Age of Napoleon](#the-age-of-napoleon) | French | the original's for the French, ToTEngine's own for the others | 24 of 24 |
| 18th century and Napoleonic | [Bonaparte II](#bonaparte-ii) | French | the original's for the French, ToTEngine's own for the others | 24 of 24 |
| 18th century and Napoleonic | [War of 1812](#war-of-1812) | Americans | ToTEngine's own for all | 15 of 24 |
| Industrial | [The American Civil War](#the-american-civil-war) | Federals | the original's for the Federals, ToTEngine's own for the others | 18 of 24 |
| Industrial | [The Boer War](#the-boer-war) | Boers | the original's for the Boers, ToTEngine's own for the others | 24 of 24 |
| World wars | [The Great War](#the-great-war) | Central Powers | the original's for the Central Powers, ToTEngine's own for the others | 9 of 24 |
| World wars | [World War II, Europe](#world-war-ii-europe) | Axis | the original's for the Axis, ToTEngine's own for the others | 23 of 24 |
| World wars | [The First World War](#the-first-world-war) | Germans | the original's for the Germans, ToTEngine's own for the others | 4 of 24 |
| Modern | [The Falklands War](#the-falklands-war) | Argentinians | the original's for the Argentinians, ToTEngine's own for the others | 24 of 24 |
| Modern | [Yom Kipur, Day of Treason](#yom-kipur-day-of-treason) | Israelis | ToTEngine's own for all | 24 of 24 |

**Nobody can win these**, for they set no objectives; they can be watched all the same: [Cross and Crescent](#cross-and-crescent); [Samurai](#samurai); [Hundred Years' War](#hundred-years-war); [The Age of Crusades](#the-age-of-crusades); [The Viking Age](#the-viking-age); [Reconquista](#reconquista); [War of the Roses](#war-of-the-roses); [The Teutonic Knights](#the-teutonic-knights); [The Age of Discovery](#the-age-of-discovery); [The Italian Wars](#the-italian-wars); [The English Civil War](#the-english-civil-war); [Sengoku Jidai](#sengoku-jidai); [Settle Cali.](#settle-cali); [The Age of Napoleon, v1.2 of the Scenario League](#the-age-of-napoleon-v12-of-the-scenario-league); [The World of Jules Verne](#the-world-of-jules-verne); [Gulf War](#gulf-war); [X-COM](#x-com); [USA 2010](#usa-2010); [Mammoth](#mammoth); [Paradise World](#paradise-world); [Six Days and Six Hours](#six-days-and-six-hours); [The New World](#the-new-world); [Atlantis](#atlantis); [Bears at Play](#bears-at-play); [Santa is Coming](#santa-is-coming); [Battle of the Sexes](#battle-of-the-sexes); [The Age of Reptiles](#the-age-of-reptiles); [Civ-Life!](#civ-life); [Midgard, of Fantastic Worlds](#midgard-of-fantastic-worlds); [Master of Magic](#master-of-magic); [Mars Now!](#mars-now); [Ice Planet](#ice-planet); [Master of Orion](#master-of-orion); [After the Apocalypse](#after-the-apocalypse); [Midgard, of Test of Time](#midgard-of-test-of-time).

**Not played enough to say**: The Rise of Rome; The Fall of Great Kesh; The Conquest of Britain; The Mongol Horde; The Habsburg Bid for Mastery; Blood and Iron; The Great Game, Russia and England in Central Asia; East Wind, Rain; World War One; Total War; The Alien Invasion; Iron Curtain; Atolon; Zeus; Hidden.

## Ancient

### Bronze Age, Ancient Empires 1200 BC

1200 B.C. to 455 B.C. Test of Time, made by its players, in `Scenario/ToT_AE-1200BC`.
Each civilization is judged by its own objectives: 30 of 52 points are a marginal victory, 45 a decisive one; 20 or fewer a marginal defeat, 10 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's for the Sea Peoples, ToTEngine's own for the others | Sea Peoples | 24 | 12 | 0 | 0 | 24 | 0 | 42 s |
| the original's for the Babylonians, ToTEngine's own for the others | Babylonians | 3 | 0 | 21 | 0 | 24 | 0 | 39 s |
| the original's for the Hittites, ToTEngine's own for the others | Hittites | 24 | 0 | 0 | 0 | 24 | 0 | 38 s |
| the original's for the Assyrians, ToTEngine's own for the others | Assyrians | 20 | 0 | 4 | 0 | 24 | 0 | 36 s |
| the original's for the Egyptians, ToTEngine's own for the others | Egyptians | 17 | 0 | 7 | 0 | 24 | 0 | 42 s |
| the original's for the Greeks, ToTEngine's own for the others | Greeks | 0 | 0 | 0 | 24 | 24 | 0 | 49 s |
| the original's for the Minor Powers, ToTEngine's own for the others | Minor Powers | 17 | 0 | 7 | 0 | 24 | 0 | 38 s |

No civilization won with the original's AI for all or with ToTEngine's own for all, 24 games each.

**Sea Peoples: decisive victory** with 45 points, the original's for the Sea Peoples, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
```

**Hittites: marginal victory** with 37 points, the original's for the Hittites, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
```

**Assyrians: marginal victory** with 36 points, the original's for the Assyrians, ToTEngine's own for the others, seed 1. They win 20 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,4=original-units-1 --follow=4
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,4=original-units-1 --follow=4
```

**Egyptians: marginal victory** with 34 points, the original's for the Egyptians, ToTEngine's own for the others, seed 3. They win 17 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=3 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=3 --bots=builtin-1,5=original-units-1 --follow=5
```

**Minor Powers: marginal victory** with 30 points, the original's for the Minor Powers, ToTEngine's own for the others, seed 1. They win 17 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,7=original-units-1 --follow=7
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=1 --bots=builtin-1,7=original-units-1 --follow=7
```

**Babylonians: marginal victory** with 30 points, the original's for the Babylonians, ToTEngine's own for the others, seed 4. They win 3 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=4 --bots=builtin-1,2=original-units-1 --follow=2
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_AE-1200BC/ae-1200b.scn --seed=4 --bots=builtin-1,2=original-units-1 --follow=2
```

### Alexander the Great

Oct 335 to Mar 322 B.C. Multiplayer Gold Edition. It goes into `Scenario/ALEXANDR` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Macedonian Greeks decide: 21 of 30 points are a marginal victory, 28 a decisive one; 16 or fewer a marginal defeat, 10 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Macedonian Greeks | 0 | 0 | 0 | 24 | 24 | 0 | 6 s |
| ToTEngine's own for all | Macedonian Greeks | 0 | 0 | 0 | 24 | 24 | 0 | 29 s |
| the original's for the Macedonian Greeks, ToTEngine's own for the others | Macedonian Greeks | 16 | 3 | 7 | 1 | 24 | 0 | 11 s |

**Macedonian Greeks: decisive victory** with 28 points, the original's for the Macedonian Greeks, ToTEngine's own for the others, seed 1. They win 16 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ALEXANDR/Alexandr.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ALEXANDR/Alexandr.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
```

### Hannibal

Oct 219 to Sept 202 B.C. Test of Time, made by its players, in `Scenario/Hannibal`.
The objectives of the Carthaginians decide: 40 of 46 points are a marginal victory, 45 a decisive one; 26 or fewer a marginal defeat, 15 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Carthaginians | 0 | 0 | 0 | 24 | 24 | 0 | 95 s |
| ToTEngine's own for all | Carthaginians | 0 | 0 | 0 | 24 | 24 | 0 | 378 s |
| the original's for the Carthaginians, ToTEngine's own for the others | Carthaginians | 0 | 0 | 1 | 23 | 24 | 0 | 83 s |

Nobody wins. The best game: the Carthaginians, stalemate with 29 points, the original's for the Carthaginians, ToTEngine's own for the others, seed 2.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Hannibal/Hannibal.scn --seed=2 --bots=builtin-1,6=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Hannibal/Hannibal.scn --seed=2 --bots=builtin-1,6=original-units-1 --follow=6
```

### Roman Civil Wars

Dec 55 to Feb 27 B.C. Test of Time, made by its players, in `Scenario/Roman Civil Wars`.
Each civilization is judged by its own objectives: 24 of 53 points are a marginal victory, 36 a decisive one; 12 or fewer a marginal defeat, 6 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's for the Roman Senate, ToTEngine's own for the others | Roman Senate | 0 | 0 | 24 | 0 | 24 | 0 | 49 s |
| the original's for the Syrian Legions, ToTEngine's own for the others | Syrian Legions | 0 | 0 | 8 | 16 | 24 | 0 | 51 s |
| the original's for the Gauls, ToTEngine's own for the others | Gauls | 0 | 0 | 6 | 18 | 24 | 0 | 44 s |
| the original's for the Egyptians, ToTEngine's own for the others | Egyptians | 0 | 0 | 2 | 22 | 24 | 0 | 41 s |
| the original's for the Parthians, ToTEngine's own for the others | Parthians | 0 | 0 | 7 | 17 | 24 | 0 | 74 s |
| the original's for the Spanish Legions, ToTEngine's own for the others | Spanish Legions | 0 | 0 | 0 | 24 | 24 | 0 | 50 s |
| the original's for the Cisalpine Legions, ToTEngine's own for the others | Cisalpine Legions | 0 | 0 | 0 | 24 | 24 | 0 | 40 s |

No civilization won with the original's AI for all or with ToTEngine's own for all, 24 games each.

Nobody wins. The best game: the Syrian Legions, stalemate with 21 points, the original's for the Syrian Legions, ToTEngine's own for the others, seed 10.

```bash
cargo run --release -p totui --bin totplay -- "--watch=Scenario/Roman Civil Wars/RomCivWars.SCN" --seed=10 --bots=builtin-1,2=original-units-1 --follow=2
cargo run --release -p totui --features desktop --bin totdesktop -- "--watch=Scenario/Roman Civil Wars/RomCivWars.SCN" --seed=10 --bots=builtin-1,2=original-units-1 --follow=2
```

### Constantine

Aug 306 to June 337. Test of Time, made by its players, in `Scenario/ToT_Constantine`.
The objectives of the Western Dyarchy decide: 12 of 54 points are a marginal victory, 26 a decisive one; 7 or fewer a marginal defeat, 3 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Western Dyarchy | 23 | 0 | 1 | 0 | 24 | 0 | 54 s |
| ToTEngine's own for all | Western Dyarchy | 24 | 0 | 0 | 0 | 24 | 0 | 61 s |
| the original's for the Western Dyarchy, ToTEngine's own for the others | Western Dyarchy | 24 | 6 | 0 | 0 | 24 | 0 | 42 s |

**Western Dyarchy: decisive victory** with 26 points, the original's for the Western Dyarchy, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_Constantine/Const.scn --seed=1 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_Constantine/Const.scn --seed=1 --bots=builtin-1,5=original-units-1 --follow=5
```

**Western Dyarchy, the closest contest: marginal victory** with 16 points, the original's AI for all, seed 1. They win 23 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ToT_Constantine/Const.scn --seed=1 --bots=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ToT_Constantine/Const.scn --seed=1 --bots=original-units-1 --follow=5
```

### The Fall of Rome

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome`.
The objectives of the West Romans decide: 37 of 100 points are a marginal victory, 42 a decisive one; 31 or fewer a marginal defeat, 26 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | West Romans | 2 | 0 | 8 | 14 | 24 | 0 | 19 s |
| ToTEngine's own for all | West Romans | 0 | 0 | 0 | 24 | 24 | 0 | 24 s |
| the original's for the West Romans, ToTEngine's own for the others | West Romans | 24 | 24 | 0 | 0 | 24 | 0 | 18 s |

**West Romans: decisive victory** with 61 points, the original's for the West Romans, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/ROMFALL.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
```

**West Romans, the closest contest: marginal victory** with 40 points, the original's AI for all, seed 16. They win 2 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1 --follow=1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1 --follow=1
```

### The Fall of Rome, the West Romans' version

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome/SCN`.
The objectives of the West Romans decide: 37 of 100 points are a marginal victory, 42 a decisive one; 31 or fewer a marginal defeat, 26 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | West Romans | 2 | 0 | 8 | 14 | 24 | 0 | 25 s |
| ToTEngine's own for all | West Romans | 0 | 0 | 0 | 24 | 24 | 0 | 44 s |
| the original's for the West Romans, ToTEngine's own for the others | West Romans | 24 | 24 | 0 | 0 | 24 | 0 | 32 s |

**West Romans: decisive victory** with 61 points, the original's for the West Romans, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_WRE.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_WRE.scn --seed=1 --bots=builtin-1,1=original-units-1 --follow=1
```

**West Romans, the closest contest: marginal victory** with 40 points, the original's AI for all, seed 16. They win 2 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_WRE.scn --seed=16 --bots=original-units-1 --follow=1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_WRE.scn --seed=16 --bots=original-units-1 --follow=1
```

### The Fall of Rome, the Byzantines' version

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome/SCN`.
The objectives of the Byzantines decide: 46 of 100 points are a marginal victory, 55 a decisive one; 35 or fewer a marginal defeat, 26 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Byzantines | 0 | 0 | 7 | 17 | 24 | 0 | 24 s |
| ToTEngine's own for all | Byzantines | 0 | 0 | 5 | 19 | 24 | 0 | 42 s |
| the original's for the Byzantines, ToTEngine's own for the others | Byzantines | 24 | 14 | 0 | 0 | 24 | 0 | 24 s |

**Byzantines: decisive victory** with 58 points, the original's for the Byzantines, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_ERE.scn --seed=1 --bots=builtin-1,6=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_ERE.scn --seed=1 --bots=builtin-1,6=original-units-1 --follow=6
```

### The Fall of Rome, the Huns' version

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome/SCN`.
The objectives of the Huns decide: 49 of 100 points are a marginal victory, 66 a decisive one; 36 or fewer a marginal defeat, 23 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Huns | 0 | 0 | 0 | 24 | 24 | 0 | 22 s |
| ToTEngine's own for all | Huns | 0 | 0 | 0 | 24 | 24 | 0 | 41 s |
| the original's for the Huns, ToTEngine's own for the others | Huns | 24 | 23 | 0 | 0 | 24 | 0 | 37 s |

**Huns: decisive victory** with 76 points, the original's for the Huns, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_HUN.scn --seed=1 --bots=builtin-1,7=original-units-1 --follow=7
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_HUN.scn --seed=1 --bots=builtin-1,7=original-units-1 --follow=7
```

### The Fall of Rome, the Vandals' version

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome/SCN`.
The objectives of the Vandals decide: 14 of 100 points are a marginal victory, 21 a decisive one; 11 or fewer a marginal defeat, 8 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Vandals | 0 | 0 | 0 | 24 | 24 | 0 | 24 s |
| ToTEngine's own for all | Vandals | 5 | 0 | 5 | 14 | 24 | 0 | 43 s |
| the original's for the Vandals, ToTEngine's own for the others | Vandals | 24 | 22 | 0 | 0 | 24 | 0 | 45 s |

**Vandals: decisive victory** with 27 points, the original's for the Vandals, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_VAN.scn --seed=1 --bots=builtin-1,4=original-units-1 --follow=4
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_VAN.scn --seed=1 --bots=builtin-1,4=original-units-1 --follow=4
```

**Vandals, the closest contest: marginal victory** with 14 points, ToTEngine's own for all, seed 4. They win 5 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_VAN.scn --seed=4 --bots=builtin-1 --follow=4
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_VAN.scn --seed=4 --bots=builtin-1 --follow=4
```

### The Fall of Rome, the Visigoths' version

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome/SCN`.
The objectives of the Visigoths decide: 13 of 100 points are a marginal victory, 18 a decisive one; 9 or fewer a marginal defeat, 7 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Visigoths | 0 | 0 | 0 | 24 | 24 | 0 | 22 s |
| ToTEngine's own for all | Visigoths | 0 | 0 | 1 | 23 | 24 | 0 | 43 s |
| the original's for the Visigoths, ToTEngine's own for the others | Visigoths | 10 | 1 | 8 | 6 | 24 | 0 | 39 s |

**Visigoths: decisive victory** with 19 points, the original's for the Visigoths, ToTEngine's own for the others, seed 24. They win 10 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_VIS.scn --seed=24 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_VIS.scn --seed=24 --bots=builtin-1,5=original-units-1 --follow=5
```

### The Fall of Rome, the Francs' version

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome/SCN`.
The objectives of the Francs decide: 16 of 100 points are a marginal victory, 21 a decisive one; 11 or fewer a marginal defeat, 9 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Francs | 0 | 0 | 0 | 24 | 24 | 0 | 21 s |
| ToTEngine's own for all | Francs | 0 | 0 | 0 | 24 | 24 | 0 | 39 s |
| the original's for the Francs, ToTEngine's own for the others | Francs | 13 | 4 | 3 | 8 | 24 | 0 | 27 s |

**Francs: decisive victory** with 27 points, the original's for the Francs, ToTEngine's own for the others, seed 3. They win 13 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_FRA.scn --seed=3 --bots=builtin-1,3=original-units-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_FRA.scn --seed=3 --bots=builtin-1,3=original-units-1 --follow=3
```

### The Fall of Rome, the Anglo-Saxons' version

Dec 429 to Mar 476. Test of Time, made by its players, in `FallRome/SCN`.
The objectives of the Anglo-Saxons decide: 12 of 100 points are a marginal victory, 19 a decisive one; 9 or fewer a marginal defeat, 6 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Anglo-Saxons | 0 | 0 | 0 | 24 | 24 | 0 | 15 s |
| ToTEngine's own for all | Anglo-Saxons | 0 | 0 | 1 | 23 | 24 | 0 | 21 s |
| the original's for the Anglo-Saxons, ToTEngine's own for the others | Anglo-Saxons | 8 | 2 | 5 | 11 | 24 | 0 | 28 s |

**Anglo-Saxons: decisive victory** with 22 points, the original's for the Anglo-Saxons, ToTEngine's own for the others, seed 10. They win 8 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=FallRome/SCN/ROMFALL_SAX.scn --seed=10 --bots=builtin-1,2=original-units-1 --follow=2
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=FallRome/SCN/ROMFALL_SAX.scn --seed=10 --bots=builtin-1,2=original-units-1 --follow=2
```

## Medieval

### Jihad, the Rise of Islam

A.D. 632 to A.D. 756. Multiplayer Gold Edition. It goes into `Scenario/JIHAD` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Byzantines decide: 21 of 56 points are a marginal victory, 30 a decisive one; 18 or fewer a marginal defeat, 12 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Byzantines | 23 | 9 | 0 | 1 | 24 | 0 | 10 s |
| ToTEngine's own for all | Byzantines | 16 | 0 | 2 | 6 | 24 | 0 | 17 s |
| the original's for the Byzantines, ToTEngine's own for the others | Byzantines | 24 | 24 | 0 | 0 | 24 | 0 | 7 s |

**Byzantines: conquest of everybody after 119 turns,** with 50 points, the original's for the Byzantines, ToTEngine's own for the others, seed 1. They win 24 of 24 games so, 17 of them by conquest.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/JIHAD/jihad.SCN --seed=1 --bots=builtin-1,6=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/JIHAD/jihad.SCN --seed=1 --bots=builtin-1,6=original-units-1 --follow=6
```

**Byzantines, the closest contest: marginal victory** with 21 points, ToTEngine's own for all, seed 1. They win 16 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/JIHAD/jihad.SCN --seed=1 --bots=builtin-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/JIHAD/jihad.SCN --seed=1 --bots=builtin-1 --follow=6
```

### Cross and Crescent

A.D. 699 to A.D. 1099. Multiplayer Gold Edition. It goes into `Scenario/CROSCRES` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/CROSCRES/CROSCRES.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/CROSCRES/CROSCRES.SCN --seed=1 --bots=original-units-1
```

### The Crusades

A.D. 1096 to A.D. 1220. Multiplayer Gold Edition. It goes into `Scenario/CRUSADES` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Seljuk Turks decide: 37 of 52 points are a marginal victory, 44 a decisive one; 30 or fewer a marginal defeat, 22 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Seljuk Turks | 0 | 0 | 1 | 23 | 24 | 0 | 14 s |
| ToTEngine's own for all | Seljuk Turks | 3 | 0 | 5 | 16 | 24 | 0 | 74 s |
| the original's for the Seljuk Turks, ToTEngine's own for the others | Seljuk Turks | 24 | 24 | 0 | 0 | 24 | 0 | 24 s |

**Seljuk Turks: decisive victory** with 51 points, the original's for the Seljuk Turks, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/CRUSADES/crusades.scn --seed=1 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/CRUSADES/crusades.scn --seed=1 --bots=builtin-1,5=original-units-1 --follow=5
```

**Seljuk Turks, the closest contest: marginal victory** with 37 points, ToTEngine's own for all, seed 3. They win 3 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/CRUSADES/crusades.scn --seed=3 --bots=builtin-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/CRUSADES/crusades.scn --seed=3 --bots=builtin-1 --follow=5
```

### Samurai

A.D. 1301 to A.D. 1749. Multiplayer Gold Edition. It goes into `Scenario/SAMURAI` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/SAMURAI/SAMURAI.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/SAMURAI/SAMURAI.SCN --seed=1 --bots=original-units-1
```

### Hundred Years' War

Anno Domini 1224. The Scenario League. The folder inside its archive goes into `Scenario/HundredYrs` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/HundredYrs/HundredYrs.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/HundredYrs/HundredYrs.scn --seed=1 --bots=original-units-1
```

### The Age of Crusades

Winter 1000 to Winter 1250. The Scenario League. It goes into `Scenario/AgeOfCrusades` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/AgeOfCrusades/MEDIEVAL.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/AgeOfCrusades/MEDIEVAL.SCN --seed=1 --bots=original-units-1
```

### The Viking Age

Anno Domini 900 to Anno Domini 1249. The Scenario League. The folder inside its archive goes into `Scenario/Viking Age` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- "--watch=Scenario/Viking Age/Viking Age.scn" --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- "--watch=Scenario/Viking Age/Viking Age.scn" --seed=1 --bots=original-units-1
```

### Reconquista

A.D. 1049 to A.D. 1447. The Scenario League. It goes into `Scenario/Reconquista` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Reconquista/Reconq.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Reconquista/Reconq.scn --seed=1 --bots=original-units-1
```

### War of the Roses

Jan 1455 to May 1485. The Scenario League. It goes into `Scenario/Rosewar` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Rosewar/ROSEWAR.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Rosewar/ROSEWAR.SCN --seed=1 --bots=original-units-1
```

### The Teutonic Knights

A.D. 1251 to A.D. 1449. The Scenario League. It goes into `Scenario/Orden` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Orden/orden.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Orden/orden.scn --seed=1 --bots=original-units-1
```

## Renaissance and discovery

### The Age of Discovery

A.D. 1492 to A.D. 1741. Multiplayer Gold Edition. It goes into `Scenario/DISCOVER` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/DISCOVER/DISCOVER.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/DISCOVER/DISCOVER.SCN --seed=1 --bots=original-units-1
```

### The Italian Wars

Spring 1494 to Winter 1544. The Scenario League. It goes into `Scenario/ItalianWars` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ItalianWars/Italy.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ItalianWars/Italy.scn --seed=1 --bots=original-units-1
```

### The Spanish Armada

Jan 1584 to Jan 1589. The Scenario League. It goes into `Scenario/Armada` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Spanish decide: 12 of 41 points are a marginal victory, 24 a decisive one; 10 or fewer a marginal defeat, 8 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Spanish | 6 | 0 | 3 | 15 | 24 | 0 | 6 s |
| ToTEngine's own for all | Spanish | 0 | 0 | 0 | 24 | 24 | 0 | 5 s |
| the original's for the Spanish, ToTEngine's own for the others | Spanish | 24 | 1 | 0 | 0 | 24 | 0 | 6 s |

**Spanish: decisive victory** with 24 points, the original's for the Spanish, ToTEngine's own for the others, seed 7. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Armada/armada.scn --seed=7 --bots=builtin-1,6=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Armada/armada.scn --seed=7 --bots=builtin-1,6=original-units-1 --follow=6
```

**Spanish, the closest contest: marginal victory** with 12 points, the original's AI for all, seed 1. They win 6 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Armada/armada.scn --seed=1 --bots=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Armada/armada.scn --seed=1 --bots=original-units-1 --follow=6
```

### The Thirty Years' War

Mar 1618 to June 1648. The Scenario League. It goes into `Scenario/30YearsWar` of your Test of Time installation; [where to get it](scenarios.md).
Each civilization is judged by its own objectives: 45 of 253 points are a marginal victory, 60 a decisive one; 35 or fewer a marginal defeat, 25 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Spanish | 5 | 0 | 16 | 3 | 24 | 0 | 30 s |
| the original's AI for all | Swedish | 11 | 2 | 7 | 6 | 24 | 0 | 30 s |
| the original's AI for all | Protestants | 1 | 0 | 4 | 19 | 24 | 0 | 30 s |
| ToTEngine's own for all | Polish | 4 | 0 | 15 | 5 | 24 | 0 | 24 s |
| the original's for the Imperials, ToTEngine's own for the others | Imperials | 0 | 0 | 0 | 24 | 24 | 0 | 30 s |
| the original's for the Imperials, ToTEngine's own for the others | Polish | 11 | 1 | 10 | 3 | 24 | 0 | 30 s |
| the original's for the Danish, ToTEngine's own for the others | Danish | 0 | 0 | 0 | 24 | 24 | 0 | 29 s |
| the original's for the Danish, ToTEngine's own for the others | Polish | 18 | 2 | 4 | 2 | 24 | 0 | 29 s |
| the original's for the French, ToTEngine's own for the others | French | 0 | 0 | 0 | 24 | 24 | 0 | 31 s |
| the original's for the French, ToTEngine's own for the others | Polish | 10 | 0 | 11 | 3 | 24 | 0 | 31 s |
| the original's for the Spanish, ToTEngine's own for the others | Danish | 1 | 0 | 4 | 19 | 24 | 0 | 26 s |
| the original's for the Spanish, ToTEngine's own for the others | Spanish | 0 | 0 | 7 | 17 | 24 | 0 | 26 s |
| the original's for the Spanish, ToTEngine's own for the others | Polish | 7 | 0 | 12 | 5 | 24 | 0 | 26 s |
| the original's for the Swedish, ToTEngine's own for the others | Swedish | 0 | 0 | 1 | 23 | 24 | 0 | 33 s |
| the original's for the Swedish, ToTEngine's own for the others | Polish | 2 | 0 | 14 | 8 | 24 | 0 | 33 s |
| the original's for the Polish, ToTEngine's own for the others | Danish | 1 | 0 | 11 | 12 | 24 | 0 | 28 s |
| the original's for the Polish, ToTEngine's own for the others | Polish | 0 | 0 | 8 | 16 | 24 | 0 | 28 s |
| the original's for the Protestants, ToTEngine's own for the others | Polish | 10 | 0 | 12 | 2 | 24 | 0 | 38 s |
| the original's for the Protestants, ToTEngine's own for the others | Protestants | 0 | 0 | 0 | 24 | 24 | 0 | 38 s |

**Polish: decisive victory** with 61 points, the original's for the Danish, ToTEngine's own for the others, seed 6. They win 18 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/30YearsWar/30years.SCN --seed=6 --bots=builtin-1,2=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/30YearsWar/30years.SCN --seed=6 --bots=builtin-1,2=original-units-1 --follow=6
```

**Polish, the closest contest: decisive victory** with 62 points, the original's for the Imperials, ToTEngine's own for the others, seed 19. They win 11 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/30YearsWar/30years.SCN --seed=19 --bots=builtin-1,1=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/30YearsWar/30years.SCN --seed=19 --bots=builtin-1,1=original-units-1 --follow=6
```

**Swedish: decisive victory** with 64 points, the original's AI for all, seed 12. They win 11 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/30YearsWar/30years.SCN --seed=12 --bots=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/30YearsWar/30years.SCN --seed=12 --bots=original-units-1 --follow=5
```

**Spanish: marginal victory** with 45 points, the original's AI for all, seed 2. They win 5 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/30YearsWar/30years.SCN --seed=2 --bots=original-units-1 --follow=4
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/30YearsWar/30years.SCN --seed=2 --bots=original-units-1 --follow=4
```

**Protestants: marginal victory** with 47 points, the original's AI for all, seed 11. They win 1 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/30YearsWar/30years.SCN --seed=11 --bots=original-units-1 --follow=7
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/30YearsWar/30years.SCN --seed=11 --bots=original-units-1 --follow=7
```

**Danish: marginal victory** with 49 points, the original's for the Spanish, ToTEngine's own for the others, seed 1. They win 1 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/30YearsWar/30years.SCN --seed=1 --bots=builtin-1,4=original-units-1 --follow=2
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/30YearsWar/30years.SCN --seed=1 --bots=builtin-1,4=original-units-1 --follow=2
```

**Danish, the closest contest: marginal victory** with 48 points, the original's for the Polish, ToTEngine's own for the others, seed 19. They win 1 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/30YearsWar/30years.SCN --seed=19 --bots=builtin-1,6=original-units-1 --follow=2
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/30YearsWar/30years.SCN --seed=19 --bots=builtin-1,6=original-units-1 --follow=2
```

### The English Civil War

Aug 1642 to Jan 1649. The Scenario League. It goes into `Scenario/EnglishCivilWar` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/EnglishCivilWar/1642-49.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/EnglishCivilWar/1642-49.scn --seed=1 --bots=original-units-1
```

### Sengoku Jidai

A.D. 1530 to A.D. 1649. The Scenario League. The folder inside its archive goes into `Scenario/sengoku` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/sengoku/sengoku.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/sengoku/sengoku.scn --seed=1 --bots=original-units-1
```

## 18th century and Napoleonic

### Settle Cali.

A.D. 1699 to A.D. 1899. Multiplayer Gold Edition. It goes into `Scenario/REBEL` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/REBEL/REBEL.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/REBEL/REBEL.SCN --seed=1 --bots=original-units-1
```

### The American Revolution

Aug 1776 to Jan 1783. Multiplayer Gold Edition. It goes into `Scenario/INDEPEND` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the British decide: 24 of 34 points are a marginal victory, 31 a decisive one; 15 or fewer a marginal defeat, 8 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | British | 0 | 0 | 8 | 16 | 24 | 0 | 4 s |
| ToTEngine's own for all | British | 0 | 0 | 0 | 24 | 24 | 0 | 22 s |
| the original's for the British, ToTEngine's own for the others | British | 24 | 14 | 0 | 0 | 24 | 0 | 8 s |

**British: decisive victory** with 31 points, the original's for the British, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/INDEPEND/independ.scn --seed=1 --bots=builtin-1,6=original-units-1 --follow=6
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/INDEPEND/independ.scn --seed=1 --bots=builtin-1,6=original-units-1 --follow=6
```

### The Age of Napoleon

July 1798 to May 1818. Multiplayer Gold Edition. It goes into `Scenario/NAPOLEON` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the French decide: 27 of 50 points are a marginal victory, 42 a decisive one; 15 or fewer a marginal defeat, 9 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | French | 0 | 0 | 3 | 21 | 24 | 0 | 21 s |
| ToTEngine's own for all | French | 2 | 0 | 18 | 4 | 24 | 0 | 67 s |
| the original's for the French, ToTEngine's own for the others | French | 24 | 0 | 0 | 0 | 24 | 0 | 37 s |

**French: marginal victory** with 39 points, the original's for the French, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/NAPOLEON/napoleon.SCN --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/NAPOLEON/napoleon.SCN --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
```

**French, the closest contest: marginal victory** with 32 points, ToTEngine's own for all, seed 1. They win 2 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/NAPOLEON/napoleon.SCN --seed=1 --bots=builtin-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/NAPOLEON/napoleon.SCN --seed=1 --bots=builtin-1 --follow=3
```

### The Age of Napoleon, v1.2 of the Scenario League

Dec 1802 to Dec 1821. The Scenario League. The folder inside its archive goes into `Scenario/TAONv1.2` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- "--watch=Scenario/TAONv1.2/The Age of Napoleon.scn" --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- "--watch=Scenario/TAONv1.2/The Age of Napoleon.scn" --seed=1 --bots=original-units-1
```

### Bonaparte II

May 1803 to Sept 1815. The Scenario League. It goes into `Scenario/Bonaparte2` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the French decide: 50 of 251 points are a marginal victory, 120 a decisive one; 36 or fewer a marginal defeat, 30 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | French | 22 | 0 | 2 | 0 | 24 | 0 | 77 s |
| ToTEngine's own for all | French | 17 | 0 | 7 | 0 | 24 | 0 | 90 s |
| the original's for the French, ToTEngine's own for the others | French | 24 | 0 | 0 | 0 | 24 | 0 | 66 s |

**French: marginal victory** with 79 points, the original's for the French, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Bonaparte2/bonapart.scn --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Bonaparte2/bonapart.scn --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
```

**French, the closest contest: marginal victory** with 55 points, ToTEngine's own for all, seed 1. They win 17 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Bonaparte2/bonapart.scn --seed=1 --bots=builtin-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Bonaparte2/bonapart.scn --seed=1 --bots=builtin-1 --follow=3
```

### War of 1812

July 1812 to June 1816. The Scenario League. It goes into `Scenario/War1812` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Americans decide: 24 of 28 points are a marginal victory, 27 a decisive one; 20 or fewer a marginal defeat, 10 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Americans | 4 | 2 | 0 | 20 | 24 | 0 | 2 s |
| ToTEngine's own for all | Americans | 15 | 9 | 8 | 1 | 24 | 0 | 2 s |
| the original's for the Americans, ToTEngine's own for the others | Americans | 7 | 2 | 0 | 17 | 24 | 0 | 2 s |

In some games an event of the scenario removes every civilization before the last date, and they count as lost for all: 20 of 24 with the original's AI for all; 17 of 24 with the original's for the Americans, ToTEngine's own for the others.

**Americans: decisive victory** with 28 points, ToTEngine's own for all, seed 2. They win 15 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/War1812/1812.scn --seed=2 --bots=builtin-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/War1812/1812.scn --seed=2 --bots=builtin-1 --follow=5
```

**Americans, the closest contest: decisive victory** with 28 points, the original's for the Americans, ToTEngine's own for the others, seed 7. They win 7 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/War1812/1812.scn --seed=7 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/War1812/1812.scn --seed=7 --bots=builtin-1,5=original-units-1 --follow=5
```

## Industrial

### The World of Jules Verne

Apr 1861 to Feb 1911. Multiplayer Gold Edition. It goes into `Scenario/VERNE` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/VERNE/VERNE.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/VERNE/VERNE.SCN --seed=1 --bots=original-units-1
```

### The American Civil War

July 1861 to June 1868. Multiplayer Gold Edition. It goes into `Scenario/CIVILWAR` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Federals decide: 46 of 60 points are a marginal victory, 53 a decisive one; 40 or fewer a marginal defeat, 33 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Federals | 0 | 0 | 0 | 24 | 24 | 0 | 16 s |
| ToTEngine's own for all | Federals | 0 | 0 | 0 | 24 | 24 | 0 | 23 s |
| the original's for the Federals, ToTEngine's own for the others | Federals | 18 | 0 | 6 | 0 | 24 | 0 | 13 s |

**Federals: marginal victory** with 50 points, the original's for the Federals, ToTEngine's own for the others, seed 2. They win 18 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/CIVILWAR/civilwar.SCN --seed=2 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/CIVILWAR/civilwar.SCN --seed=2 --bots=builtin-1,5=original-units-1 --follow=5
```

### The Boer War

Jan 1899 to July 1914. The Scenario League. It goes into `Scenario/BoerWar` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Boers decide: 18 of 39 points are a marginal victory, 25 a decisive one; 12 or fewer a marginal defeat, 6 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Boers | 18 | 0 | 6 | 0 | 24 | 0 | 21 s |
| ToTEngine's own for all | Boers | 1 | 0 | 23 | 0 | 24 | 0 | 17 s |
| the original's for the Boers, ToTEngine's own for the others | Boers | 24 | 20 | 0 | 0 | 24 | 0 | 18 s |

**Boers: decisive victory** with 25 points, the original's for the Boers, ToTEngine's own for the others, seed 2. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/BoerWar/BoerWar.scn --seed=2 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/BoerWar/BoerWar.scn --seed=2 --bots=builtin-1,5=original-units-1 --follow=5
```

**Boers, the closest contest: marginal victory** with 22 points, the original's AI for all, seed 1. They win 18 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/BoerWar/BoerWar.scn --seed=1 --bots=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/BoerWar/BoerWar.scn --seed=1 --bots=original-units-1 --follow=5
```

## World wars

### The Great War

Aug 1914 to Jan 1920. Multiplayer Gold Edition. It goes into `Scenario/WW1` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Central Powers decide: 55 of 101 points are a marginal victory, 75 a decisive one; 38 or fewer a marginal defeat, 23 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Central Powers | 0 | 0 | 6 | 18 | 24 | 0 | 26 s |
| ToTEngine's own for all | Central Powers | 0 | 0 | 0 | 24 | 24 | 0 | 44 s |
| the original's for the Central Powers, ToTEngine's own for the others | Central Powers | 9 | 0 | 15 | 0 | 24 | 0 | 28 s |

**Central Powers: marginal victory** with 55 points, the original's for the Central Powers, ToTEngine's own for the others, seed 1. They win 9 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/WW1/WW1.SCN --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/WW1/WW1.SCN --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
```

### World War II, Europe

June 1940 to Dec 1947. Multiplayer Gold Edition. It goes into `Scenario/WWII` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Axis decide: 32 of 70 points are a marginal victory, 54 a decisive one; 16 or fewer a marginal defeat, 6 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Axis | 0 | 0 | 24 | 0 | 24 | 0 | 19 s |
| ToTEngine's own for all | Axis | 0 | 0 | 24 | 0 | 24 | 0 | 45 s |
| the original's for the Axis, ToTEngine's own for the others | Axis | 23 | 0 | 1 | 0 | 24 | 0 | 28 s |

**Axis: marginal victory** with 37 points, the original's for the Axis, ToTEngine's own for the others, seed 1. They win 23 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/WWII/WWII.SCN --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/WWII/WWII.SCN --seed=1 --bots=builtin-1,3=original-units-1 --follow=3
```

### The First World War

Aug 1914 to Dec 1918. The Scenario League. It goes into `Scenario/WW1v2` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Germans decide: 75 of 160 points are a marginal victory, 90 a decisive one; 60 or fewer a marginal defeat, 40 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Germans | 0 | 0 | 0 | 24 | 24 | 0 | 78 s |
| ToTEngine's own for all | Germans | 0 | 0 | 0 | 24 | 24 | 0 | 84 s |
| the original's for the Germans, ToTEngine's own for the others | Germans | 4 | 0 | 19 | 1 | 24 | 0 | 67 s |

**Germans: marginal victory** with 79 points, the original's for the Germans, ToTEngine's own for the others, seed 2. They win 4 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/WW1v2/WW1V2.SCN --seed=2 --bots=builtin-1,3=original-units-1 --follow=3
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/WW1v2/WW1V2.SCN --seed=2 --bots=builtin-1,3=original-units-1 --follow=3
```

## Modern

### Gulf War

Jan 1991 to Mar 1995. Multiplayer Gold Edition. It goes into `Scenario/GULFWAR` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/GULFWAR/GULFWAR.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/GULFWAR/GULFWAR.SCN --seed=1 --bots=original-units-1
```

### X-COM

Jan 2008 to Jan 2035. Multiplayer Gold Edition. It goes into `Scenario/X-COM` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/X-COM/X-COM.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/X-COM/X-COM.SCN --seed=1 --bots=original-units-1
```

### USA 2010

A.D. 2010 to A.D. 2359. Multiplayer Gold Edition. It goes into `Scenario/USA2010` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/USA2010/USA2010.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/USA2010/USA2010.SCN --seed=1 --bots=original-units-1
```

### Mammoth

A.D. 2250 to A.D. 2600. Multiplayer Gold Edition. It goes into `Scenario/MAMMOTH` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/MAMMOTH/MAMMOTH.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/MAMMOTH/MAMMOTH.SCN --seed=1 --bots=original-units-1
```

### Paradise World

A.D. 2310 to A.D. 2701. Multiplayer Gold Edition. It goes into `Scenario/PARADISE` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/PARADISE/PARADISE.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/PARADISE/PARADISE.SCN --seed=1 --bots=original-units-1
```

### The Falklands War

Apr 1982 to Apr 1983. The Scenario League. It goes into `Scenario/Falklands` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Argentinians decide: 6 of 9 points are a marginal victory, 9 a decisive one; 3 or fewer a marginal defeat, 0 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Argentinians | 13 | 6 | 0 | 11 | 24 | 0 | 0 s |
| ToTEngine's own for all | Argentinians | 23 | 18 | 0 | 1 | 24 | 0 | 0 s |
| the original's for the Argentinians, ToTEngine's own for the others | Argentinians | 24 | 22 | 0 | 0 | 24 | 0 | 0 s |

**Argentinians: decisive victory** with 9 points, the original's for the Argentinians, ToTEngine's own for the others, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Falklands/falkland.scn --seed=1 --bots=builtin-1,5=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Falklands/falkland.scn --seed=1 --bots=builtin-1,5=original-units-1 --follow=5
```

**Argentinians, the closest contest: decisive victory** with 9 points, the original's AI for all, seed 3. They win 13 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/Falklands/falkland.scn --seed=3 --bots=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/Falklands/falkland.scn --seed=3 --bots=original-units-1 --follow=5
```

### Yom Kipur, Day of Treason

Oct 1973 to Oct 1976. The Scenario League. It goes into `Scenario/YomKipur` of your Test of Time installation; [where to get it](scenarios.md).
The objectives of the Israelis decide: 14 of 35 points are a marginal victory, 20 a decisive one; 14 or fewer a marginal defeat, 5 or fewer a decisive one.

| Who plays | Civilization | Won | Decisive | Stalemate | Lost | Games | Faulty | About a game |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| the original's AI for all | Israelis | 23 | 11 | 0 | 1 | 24 | 0 | 11 s |
| ToTEngine's own for all | Israelis | 24 | 24 | 0 | 0 | 24 | 0 | 56 s |
| the original's for the Israelis, ToTEngine's own for the others | Israelis | 24 | 24 | 0 | 0 | 24 | 0 | 27 s |

**Israelis: decisive victory** with 28 points, ToTEngine's own for all, seed 1. They win 24 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- "--watch=Scenario/YomKipur/Yom Kipur War.scn" --seed=1 --bots=builtin-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- "--watch=Scenario/YomKipur/Yom Kipur War.scn" --seed=1 --bots=builtin-1 --follow=5
```

**Israelis, the closest contest: decisive victory** with 21 points, the original's AI for all, seed 3. They win 23 of 24 games so.

```bash
cargo run --release -p totui --bin totplay -- "--watch=Scenario/YomKipur/Yom Kipur War.scn" --seed=3 --bots=original-units-1 --follow=5
cargo run --release -p totui --features desktop --bin totdesktop -- "--watch=Scenario/YomKipur/Yom Kipur War.scn" --seed=3 --bots=original-units-1 --follow=5
```

### Six Days and Six Hours

July 1967 to Sept 2000. The Scenario League. It goes into `Scenario/SixDays` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/SixDays/1967.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/SixDays/1967.scn --seed=1 --bots=original-units-1
```

## Fantasy and other

### The New World

4000 B.C. Multiplayer Gold Edition. It goes into `Scenario/NEWWORLD` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/NEWWORLD/NEWWORLD.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/NEWWORLD/NEWWORLD.SCN --seed=1 --bots=original-units-1
```

### Atlantis

9970 B.C. to A.D. 2000. Multiplayer Gold Edition. It goes into `Scenario/ATLANTIS` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ATLANTIS/ATLANTIS.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ATLANTIS/ATLANTIS.SCN --seed=1 --bots=original-units-1
```

### Bears at Play

3900 B.C. Multiplayer Gold Edition. It goes into `Scenario/BEARS` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/BEARS/BEARS.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/BEARS/BEARS.SCN --seed=1 --bots=original-units-1
```

### Santa is Coming

3880 B.C. Multiplayer Gold Edition. It goes into `Scenario/SANTA` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/SANTA/Santa.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/SANTA/Santa.scn --seed=1 --bots=original-units-1
```

### Battle of the Sexes

A.D. 1 to A.D. 1949. Multiplayer Gold Edition. It goes into `Scenario/BATTLE` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/BATTLE/BATTLE.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/BATTLE/BATTLE.SCN --seed=1 --bots=original-units-1
```

### The Age of Reptiles

500 MillionB.C. to 65 MillionB.C. Multiplayer Gold Edition. It goes into `Scenario/DINOSAUR` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/DINOSAUR/DINOSAUR.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/DINOSAUR/DINOSAUR.SCN --seed=1 --bots=original-units-1
```

### Civ-Life!

3600 M.A. to A.D. 0. Multiplayer Gold Edition. It goes into `Scenario/BIO` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/BIO/BIO.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/BIO/BIO.SCN --seed=1 --bots=original-units-1
```

### Midgard, of Fantastic Worlds

Y.E.D. 15 to Y.E.D. 4005. Multiplayer Gold Edition. It goes into `Scenario/MIDGARD` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/MIDGARD/MIDGARD.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/MIDGARD/MIDGARD.SCN --seed=1 --bots=original-units-1
```

### Master of Magic

Jan 1400 to Dec 1440. Multiplayer Gold Edition. It goes into `Scenario/MOMJR` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/MOMJR/MOM_JR.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/MOMJR/MOM_JR.SCN --seed=1 --bots=original-units-1
```

### Mars Now!

N.B. 1 to N.B. 400. Multiplayer Gold Edition. It goes into `Scenario/MARS` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/MARS/MARS.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/MARS/MARS.SCN --seed=1 --bots=original-units-1
```

### Ice Planet

A.D. 3981 to A.D. 4981. Multiplayer Gold Edition. It goes into `Scenario/ICEPLNET` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/ICEPLNET/ICEPLNET.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/ICEPLNET/ICEPLNET.SCN --seed=1 --bots=original-units-1
```

### Master of Orion

A.D. 3500 to A.D. 4000. Multiplayer Gold Edition. It goes into `Scenario/MOOJR` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/MOOJR/MOO_JR.SCN --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/MOOJR/MOO_JR.SCN --seed=1 --bots=original-units-1
```

### After the Apocalypse

A.D. 25 to A.D. 274. Multiplayer Gold Edition. It goes into `Scenario/APOCALYP` of your Test of Time installation; [where to get it](scenarios.md).

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Scenario/APOCALYP/apocalyp.scn --seed=1 --bots=original-units-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Scenario/APOCALYP/apocalyp.scn --seed=1 --bots=original-units-1
```

### Midgard, of Test of Time

Hel 10 to Bor 59. Test of Time, in `Midgard`.

The file sets no objectives to win by, so nobody wins: the game goes to its last date, if it has one. It can be watched all the same:

```bash
cargo run --release -p totui --bin totplay -- --watch=Midgard/Midgard.SCN --seed=1 --bots=builtin-1
cargo run --release -p totui --features desktop --bin totdesktop -- --watch=Midgard/Midgard.SCN --seed=1 --bots=builtin-1
```
