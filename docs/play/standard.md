# How the standard AI fares in every scenario

*Made by `tools/standard_results.py`; do not edit by hand.*

The standard AI is the original's (`original-units-1`). **Computer's seat**: it plays every side. **Person's seat**: it leads the side that the author means to be played, by a person's rules, against itself; that is the harder seat ([why](levels.md)). Each at the level that stands there and the author's barbarians, four games if nothing else is said. The figures of all sides: [standard.json](standard.json).

Where one side's points decide for everybody, the others win when it loses, so only their points are given. In "Who wins there" the other sides have been led too; "doing nothing" is a seat that only ends its turns: where that wins as often, the AI has added nothing. "Place" is by score, where no points decide.

## Nearest to a win in the person's seat

Where no program of ours is a partner yet: by the share of the needed points that the standard AI reaches there by itself, mean of its games. A side whose opponent's points decide has no such share and stands by its wins. "Only set so in the file": the side its author had last, perhaps for a test; another may be the better choice.

| Scenario | Side | Why this side | Reached | Share | Won |
| --- | --- | --- | --- | ---: | ---: |
| The Crusades | Italians and Normans | its text says so | wins when Seljuk Turks fall to 30 points or fewer | – | 4 of 4 |
| The Great War | Russians | its text says so | wins when Central Powers fall to 38 points or fewer | – | 4 of 4 |
| ZEUS | HADES | only set so in the file | wins when Right Men fall to 13 points or fewer | – | 4 of 4 |
| Fall of the Roman Empire (ROMFALL_VAN) | Vandals | only set so in the file | 6 to 16 of 14 points | 70% | 1 of 4 |
| The American Revolution | British | its text says so | 13 to 18 of 24 points | 62% | 0 of 4 |
| The American Civil War | Federals | its text says so | 24 to 31 of 46 points | 60% | 0 of 4 |
| EASTWIND | Japanese | only set so in the file | 10 to 20 of 28 points | 59% | 0 of 4 |
| Fall of the Roman Empire (ROMFALL_FRA) | Francs | only set so in the file | 8 to 11 of 16 points | 57% | 0 of 4 |
| World War II -- Europe | Axis | only set so in the file | 16 to 20 of 32 points | 56% | 0 of 4 |
| Roman Civil War | Roman Senate | only set so in the file | 13 to 14 of 24 points | 55% | 0 of 4 |
| HIDDEN | Martians | only set so in the file | wins when Hidden Foundation fall to 20 points or fewer, wiped out in 2 | – | 2 of 4 |
| The Alien Invasion | Hodads | only set so in the file | 2 to 10 of 13 points | 50% | 0 of 4 |
| ATOLON | Hypnotists | only set so in the file | 0 to 5 of 10 points, wiped out in 1 | 38% | 0 of 4 |
| The Age Of Napoleon | French | its text says so | 10 of 27 points | 37% | 0 of 4 |
| Alexander the Great | Macedonian Greeks | its text says so | 7 of 21 points | 33% | 0 of 4 |
| Fall of the Roman Empire (ROMFALL_HUN) | Huns | only set so in the file | 9 to 22 of 49 points | 32% | 0 of 4 |
| Fall of the Roman Empire (ROMFALL_ERE) | Byzantines | only set so in the file | 3 to 33 of 46 points | 29% | 0 of 4 |
| Fall of the Roman Empire (ROMFALL_VIS) | Visigoths | only set so in the file | 1 to 6 of 13 points | 29% | 0 of 4 |
| Fall of the Roman Empire (ROMFALL_WRE) | West Romans | only set so in the file | 6 to 15 of 37 points | 26% | 0 of 4 |
| ANCIENT EMPIRES SERIES #1 (1200 BC) | Sea Peoples | only set so in the file | 1 to 15 of 30 points | 25% | 0 of 4 |
| Fall of the Roman Empire (ROMFALL_SAX) | Anglo-Saxons | only set so in the file | 0 to 4 of 12 points | 25% | 0 of 4 |
| Total War | Soviet Bloc | its text says so | 5 to 16 of 52 points | 18% | 0 of 4 |
| The Rise Of Rome | Celts | only set so in the file | 1 to 2 of 9 points | 17% | 0 of 4 |
| Seeds of Greatness | Hittites | only set so in the file | 0 to 1 of 5 points, wiped out in 1 | 16% | 0 of 4 |
| BRITAIN | Scots and Welsh | only set so in the file | 1 to 2 of 10 points | 15% | 0 of 4 |
| KESH | Ancients | only set so in the file | 0 to 3 of 60 points, wiped out in 1 | 1% | 0 of 4 |
| Jihad, The Rise Of Islam | Arabs | its text says so | wins when Byzantines fall to 18 points or fewer, wiped out in 3 | – | 0 of 4 |
| The Age of Constantine | Romans | its text says so | wins when Western Dyarchy fall to 7 points or fewer | – | 0 of 4 |
| The Mongol Horde | Mongols | its text says so | 0 of 32 points, wiped out in 4 | 0% | 0 of 4 |

## All scenarios

| Scenario | File | Level | Needed | Computer's seat: the best sides | The author's side | Person's seat, that side | Who wins there |
| --- | --- | --- | ---: | --- | --- | --- | --- |
| 30 Years´ War | `The_Thirty_Years_War_v2_3/30years.SCN` | Prince | 45 | Polish 40, drew 1 of 1; Protestants 31, lost all 1; Swedish 31, lost all 1 (1 game) | Spanish: only set so in the file | not played | – |
| After The Apocalypse | `APOCALYP/apocalyp.scn` | Prince | – | Mutants place 1.2, 37 cities; Eradicators place 2, 29.5 cities; Saurians place 2.8, 26.2 cities | New Beetles: its text says so | New Beetles place 6, 6.2 cities | – |
| AGE of the CRUSADES | `The_Age_of_Crusades/MEDIEVAL.SCN` | Prince | – | Greeks place 1, 43 cities; Fatamids place 2, 26 cities; Italians place 3, 17 cities (1 game) | Italians: only set so in the file | not played | – |
| Alexander the Great | `ALEXANDR/Alexandr.scn` | Prince | 21 (Macedonian Greeks decide) | Macedonian Greeks 7 to 8, lost all 4; Independent Greeks 6 to 10; Persians 0 to 10 | Macedonian Greeks: its text says so | Macedonian Greeks 7, lost all 4 | Independent Greeks 4 of 4; Persians 4 of 4; Indians 4 of 4; Egyptians 4 of 4 |
| ANCIENT EMPIRES SERIES #1 (1200 BC) | `ToT_AE-1200BC/ae-1200b.scn` | Prince | 30 | Assyrians 0 to 26, drew 1 of 4, wiped out in 1; Egyptians 13 to 20, lost all 4; Babylonians 0 to 18, lost all 4, wiped out in 2 | Sea Peoples: only set so in the file | Sea Peoples 1 to 15, lost all 4 | – |
| Atlantis | `ATLANTIS/ATLANTIS.SCN` | Prince | – | Sumerians place 2, 22 cities; Europeans place 3.2, 20.8 cities; Africans place 3.5, 24.5 cities | Atlanteans: its text says so | Atlanteans place 7, 0 cities, wiped out in 4 | – |
| ATOLON | `ATOLON/ATOLON.SCN` | Prince | 10 | Smiling Faces 7 to 19, won 2 of 4; Ultrariches 0 to 8, drew 1 of 4; Hypnotists 0 to 5, drew 1 of 4, wiped out in 2 | Hypnotists: only set so in the file | Hypnotists 0 to 5, drew 3 of 4, wiped out in 1 | – |
| BATTLE | `BATTLE/BATTLE.SCN` | Prince | – | Womyn place 1.2, 43.2 cities; Manly Men place 1.8, 34.5 cities | Manly Men: only set so in the file | Manly Men place 2, 24 cities | – |
| BEARS | `BEARS/BEARS.SCN` | Prince | – | Greens place 2, 15.5 cities; Grays place 3, 18 cities; Yellows place 3.2, 24.8 cities | Blues: only set so in the file | Blues place 5.2, 14 cities, wiped out in 1 | – |
| BIO | `BIO/BIO.SCN` | Prince | – | Halophiles place 1.2, 20.2 cities; Methanogens place 3.8, 9.2 cities; Actinomycetes place 3.8, 7.2 cities, wiped out in 1 | Archaecocci: only set so in the file | Archaecocci place 5.8, 2.5 cities, wiped out in 1 | – |
| Blood and Iron | `Blood_and_Iron_v2_01/blood&iron201.scn` | Prince | 102 | English 50, lost all 1; Prussians 50, lost all 1; Italians 42, lost all 1 (1 game) | Prussians: its text says so | not played | – |
| Bonaparte II | `Bonaparte_II/bonapart.scn` | Prince | 50 (French decide) | French 55, won 1 of 1; Russians 40; British 27 (1 game) | British: only set so in the file | not played | – |
| BRITAIN | `BRIT1011/BRITAIN.SCN` | Prince | 10 | Saxons 17 to 18, won 4 of 4; Scots and Welsh 1 to 2, lost all 4; Normans 0, lost all 4 | Scots and Welsh: only set so in the file | Scots and Welsh 1 to 2, lost all 4 | Saxons 4 of 4 |
| CROSCRES | `CROSCRES/CROSCRES.SCN` | Prince | – | Byzantines place 1.5, 99.2 cities; Arabs place 1.5, 56.2 cities; Franks place 3, 45 cities | Lombards: only set so in the file | Lombards place 6.5, 5.2 cities, wiped out in 3 | – |
| Die Ordensritter | `The_Teutonic_Knights_Die_Ordensritter/orden.scn` | Prince | – | Schweden place 1, 24 cities; Deutsche Hanse place 2, 10 cities; Deutscher Orden place 3, 20 cities (1 game) | Deutscher Orden: only set so in the file | not played | – |
| EASTWIND | `EASTWIND/EASTWIND.SCN` | Prince | 28 (Japanese decide) | Japanese 18 to 28, won 1 of 4; British Commonwealth 23 to 25; Americans 8 to 9 | Japanese: only set so in the file | Japanese 10 to 20, lost all 4 | Russians 4 of 4; Free French 4 of 4; Netherlands 3 of 4; Chinese 4 of 4; British Commonwealth 4 of 4; Americans 3 of 4 |
| Falklands War | `The_Falklands_War_v2_1/falkland.scn` | Prince | 6 (Argentinians decide) | Argentinians 6, won 1 of 1; British 0 (1 game) | Argentinians: only set so in the file | not played | – |
| Fall of the Roman Empire (ROMFALL) | `FallRome/ROMFALL.scn` | Prince | 37 (West Romans decide) | West Romans 11 to 26, lost all 4; Byzantines 22 to 34; Huns 8 to 36 | West Romans: the rules name it | West Romans 6 to 15, lost all 4 | Anglo-Saxons 4 of 4 (doing nothing 1 of 1); Francs 4 of 4 (doing nothing 1 of 1); Vandals 3 of 4 (doing nothing 1 of 1); Visigoths 4 of 4 (doing nothing 1 of 1); Byzantines 4 of 4 (doing nothing 1 of 1); Huns 3 of 4 (doing nothing 1 of 1) |
| Fall of the Roman Empire (ROMFALL_ERE) | `FallRome/SCN/ROMFALL_ERE.scn` | Prince | 46 (Byzantines decide) | Byzantines 20 to 27, lost all 4; Huns 26 to 37; West Romans 11 to 19 | Byzantines: only set so in the file | Byzantines 3 to 33, lost all 4 | West Romans 4 of 4; Anglo-Saxons 4 of 4; Francs 2 of 4; Vandals 3 of 4; Visigoths 4 of 4; Huns 4 of 4 |
| Fall of the Roman Empire (ROMFALL_FRA) | `FallRome/SCN/ROMFALL_FRA.scn` | Prince | 16 (Francs decide) | Francs 4 to 5, lost all 4; Byzantines 25 to 28; West Romans 13 to 23 | Francs: only set so in the file | Francs 8 to 11, lost all 4 | West Romans 4 of 4; Anglo-Saxons 4 of 4; Vandals 3 of 4; Visigoths 4 of 4; Byzantines 4 of 4; Huns 4 of 4 |
| Fall of the Roman Empire (ROMFALL_HUN) | `FallRome/SCN/ROMFALL_HUN.scn` | Prince | 49 (Huns decide) | Huns 13 to 36, lost all 4; Byzantines 25 to 31; West Romans 15 to 29 | Huns: only set so in the file | Huns 9 to 22, lost all 4 | West Romans 3 of 4; Anglo-Saxons 3 of 4; Francs 4 of 4; Vandals 3 of 4; Visigoths 4 of 4; Byzantines 4 of 4 |
| Fall of the Roman Empire (ROMFALL_SAX) | `FallRome/SCN/ROMFALL_SAX.scn` | Prince | 12 (Anglo-Saxons decide) | Anglo-Saxons 0 to 4, lost all 4; Byzantines 27 to 34; Huns 7 to 35 | Anglo-Saxons: only set so in the file | Anglo-Saxons 0 to 4, lost all 4 | West Romans 4 of 4; Francs 4 of 4; Vandals 4 of 4; Visigoths 4 of 4; Byzantines 4 of 4; Huns 4 of 4 |
| Fall of the Roman Empire (ROMFALL_VAN) | `FallRome/SCN/ROMFALL_VAN.scn` | Prince | 14 (Vandals decide) | Vandals 8 to 12, drew 1 of 4; Byzantines 25 to 33; West Romans 11 to 34 | Vandals: only set so in the file | Vandals 6 to 16, won 1 of 4 | Vandals 1 of 4; West Romans 2 of 4; Anglo-Saxons 4 of 4; Francs 4 of 4; Visigoths 2 of 4; Byzantines 4 of 4; Huns 2 of 4 |
| Fall of the Roman Empire (ROMFALL_VIS) | `FallRome/SCN/ROMFALL_VIS.scn` | Prince | 13 (Visigoths decide) | Visigoths 4 to 11, drew 1 of 4; Byzantines 26 to 29; Huns 18 to 35 | Visigoths: only set so in the file | Visigoths 1 to 6, lost all 4 | West Romans 4 of 4; Anglo-Saxons 4 of 4; Francs 3 of 4; Vandals 4 of 4; Byzantines 4 of 4; Huns 4 of 4 |
| Fall of the Roman Empire (ROMFALL_WRE) | `FallRome/SCN/ROMFALL_WRE.scn` | Prince | 37 (West Romans decide) | West Romans 11 to 26, lost all 4; Byzantines 22 to 34; Huns 8 to 36 | West Romans: only set so in the file | West Romans 6 to 15, lost all 4 | Anglo-Saxons 4 of 4; Francs 4 of 4; Vandals 3 of 4; Visigoths 4 of 4; Byzantines 4 of 4; Huns 3 of 4 |
| GULFWAR | `GULFWAR/GULFWAR.SCN` | Prince | – | Coalition place 1, 44.2 cities; Egyptians place 2, 24.5 cities; Iranians place 3.8, 12.5 cities | Iranians: only set so in the file | Iranians place 5, 4.5 cities, wiped out in 1 | – |
| Hannibal (Hannibal) | `Hannibal/Hannibal.scn` | Prince | 40 (Carthaginians decide) | Carthaginians 16 to 19, lost all 4; Romans 27 to 30; Macedonians 0 | Carthaginians: the rules name it | Carthaginians 15 to 16, lost all 4 | Romans 4 of 4; The Tribes 4 of 4; Macedonians 4 of 4 |
| Hannibal (Hannibal) | `Hannibal/Part1/Hannibal.scn` | Prince | 40 (Carthaginians decide) | Carthaginians 18, lost all 1; Romans 28; Macedonians 0 (1 game) | Carthaginians: its text says so | not played | – |
| HIDDEN | `HIDDEN/HIDDEN.SCN` | Prince | 28 (Hidden Foundation decide) | Hidden Foundation 7 to 8, lost all 4; Revolutionaries 3 to 11; G-Philes 4 to 6 | Martians: only set so in the file | Martians 0 to 1, won 2 of 4, wiped out in 2 | Martians 2 of 4; G-Philes 3 of 4; Paranoids 4 of 4; UNITED NATIONS 3 of 4; Revolutionaries 2 of 4 |
| HundredYrs | `Hundred_Years_War/HundredYrs.scn` | Prince | – | France place 1, 62 cities; England place 2, 28 cities; Scotland place 3, 25 cities (1 game) | England: its text says so | not played | – |
| Ice Planet | `ICEPLNET/ICEPLNET.SCN` | Prince | – | Ventry place 1, 53 cities; Galaxial Troops place 2, 17.5 cities; Kydextrians place 3, 11.2 cities | Ventry: only set so in the file | Ventry place 1, 74.5 cities | – |
| IRON CURTAIN | `Iron_Curtain_v1_2/Iron Curtain.scn` | Prince | 40 (USSR decide) | USSR 62, won 1 of 1; USA 55; China 38 (1 game) | USSR: only set so in the file | not played | – |
| Italian Wars | `The_Italian_Wars/Italy.scn` | Prince | – | French place 1, 37 cities; Aragonese place 2, 25 cities; Hungarians place 3, 8 cities (1 game) | Papacy: its text says so | not played | – |
| Jihad, The Rise Of Islam | `JIHAD/jihad.SCN` | Prince | 21 (Byzantines decide) | Byzantines 21 to 33, won 4 of 4; Persians 0 to 13, wiped out in 1; Franks 0 to 14, wiped out in 1 | Arabs: its text says so | Arabs 0 to 1, lost all 4, wiped out in 3 | Byzantines 1 of 4 |
| KESH | `KESH/KESH.SCN` | Prince | 60 | Empire Of Great Kesh 5 to 36, drew 2 of 4; Empire Of Novindus 12 to 22, drew 2 of 4; Manikor 11 to 26, drew 1 of 4 | Ancients: only set so in the file | Ancients 0 to 3, lost all 4, wiped out in 1 | – |
| MAMMOTH | `MAMMOTH/MAMMOTH.SCN` | Prince | – | Mavericks place 2.5, 10.2 cities; English place 2.5, 12.8 cities, wiped out in 2; Mexicans place 2.8, 18.5 cities, wiped out in 2 | Mavericks: only set so in the file | Mavericks place 1.8, 10.5 cities | – |
| Mars Now! | `MARS/MARS.SCN` | Prince | – | Russians place 2.2, 15 cities, wiped out in 1; Ukrainians place 2.2, 17.8 cities, wiped out in 1; Japanese place 3.2, 6.2 cities, wiped out in 2 | French: only set so in the file | French place 4.2, 0 cities, wiped out in 2 | – |
| Master of Magic | `MOMJR/MOM_JR.SCN` | Prince | – | Tribes of Sorcery place 1.8, 8 cities, wiped out in 1; Tribes of Death place 2.2, 13.8 cities, wiped out in 2; Tribes of Life place 2.5, 5 cities, wiped out in 1 | Tribes of Life: only set so in the file | Tribes of Life place 4.5, 0 cities, wiped out in 4 | – |
| Master of Orion | `MOOJR/MOO_JR.SCN` | Prince | – | Klackons place 1.8, 37 cities, wiped out in 1; Humans place 2.2, 15.8 cities; Darloks place 2.5, 10.2 cities, wiped out in 3 | Klackons: only set so in the file | Klackons place 2.5, 29.2 cities | – |
| Midgard | `MIDGARD/MIDGARD.SCN` | Prince | – | Infidels place 1.8, 32.2 cities; Merfolk place 3.2, 2 cities, wiped out in 1; Stygians place 3.2, 16.8 cities, wiped out in 2 | Buteons: only set so in the file | Buteons place 4.2, 5.2 cities | – |
| Midgard Scenario | `Midgard/Midgard.SCN` | Prince | – | Merfolk place 1.5, 12.5 cities; Buteos place 3, 8.8 cities; Goblins place 3.5, 7.8 cities | Infidels: only set so in the file | Infidels place 6.5, 0.2 cities, wiped out in 3 | – |
| PARADISE | `PARADISE/PARADISE.SCN` | Prince | – | Americans place 1, 26.2 cities; Spanish place 2, 8.2 cities, wiped out in 1; English place 3.2, 1.5 cities, wiped out in 2 | Americans: only set so in the file | Americans place 1, 19.5 cities | – |
| REBEL | `REBEL/REBEL.SCN` | Prince | – | Yuman place 1.8, 25.2 cities; Spanish place 2, 16 cities; Yokuts place 2.2, 9.5 cities, wiped out in 1 | Spanish: only set so in the file | Spanish place 2.5, 12.2 cities | – |
| Reconquista | `Reconquista/Reconq.scn` | Prince | – | Mauren place 1, 79 cities; Franzosen place 2, 17 cities; Portugiesen place 3, 10 cities (1 game) | Mauren: its text says so | not played | – |
| Roman Civil War | `Roman Civil Wars/RomCivWars.SCN` | Prince | 24 | Roman Senate 13 to 15, drew 4 of 4; Parthians 9 to 10, lost all 4; Egyptians 9 to 10, lost all 4 | Roman Senate: only set so in the file | Roman Senate 13 to 14, drew 4 of 4 | – |
| Samurai | `SAMURAI/SAMURAI.SCN` | Prince | – | Fujiwara clan place 1, 27.5 cities; Koreans place 2, 20.2 cities; Taira clan place 3.2, 3 cities | Hojo clan: its text says so | Hojo clan place 6.5, 0 cities, wiped out in 4 | – |
| Santa | `SANTA/Santa.scn` | Prince | – | Christmas place 2.8, 29.5 cities; Nicholas place 3, 20.2 cities; Reindeer place 3.8, 17 cities | Santa: only set so in the file | Santa place 4.2, 12.2 cities, wiped out in 1 | – |
| Seeds of Greatness | `Ancient Empires 3500 BC/AE-3500B.SCN` | Prince | 5 | Egyptians 1 to 2, lost all 4; Hittites 1 to 2, lost all 4; Greeks 1, lost all 4 | Hittites: only set so in the file | Hittites 0 to 1, lost all 4, wiped out in 1 | – |
| Sengoku Jidai | `Sengoku_Jidai_v2_0/sengoku.scn` | Prince | – | Imagawa place 1, 16 cities; Mori place 2, 17 cities; Shimazu place 3, 16 cities (1 game) | Shimazu: only set so in the file | not played | – |
| SIX DAYS AND SIX HOURS | `Six_Days_and_Six_Hours/1967.scn` | Prince | – | Syrians place 1, 52 cities; Egyptains place 2, 75 cities; Lebanease place 3, 17 cities (1 game) | Israelies: its text says so | not played | – |
| The Age of Constantine | `ToT_Constantine/Const.scn` | Prince | 12 (Western Dyarchy decide) | Western Dyarchy 13 to 18, won 4 of 4; Eastern Dyarchy 24 to 25; Germans 8 to 14 | Romans: its text says so | Romans 0 to 1, lost all 4 | Western Dyarchy 4 of 4 |
| The Age Of Discovery | `DISCOVER/DISCOVER.SCN` | Prince | – | Neutral Alliance place 1, 97.2 cities; True Peoples place 2, 34.2 cities; English place 3.2, 2.5 cities | English: its text says so | English place 6.5, 2.5 cities | – |
| The Age Of Napoleon | `NAPOLEON/napoleon.SCN` | Prince | 27 (French decide) | French 12 to 14, lost all 4; Russians 7 to 11; British 6 to 8 | French: its text says so | French 10, lost all 4 | Russians 4 of 4; Austrians 1 of 4; Neutral Alliance 4 of 4; Prussians 3 of 4; British 4 of 4; Ottoman Turks 3 of 4 |
| The Age of Reptiles | `DINOSAUR/DINOSAUR.SCN` | Prince | – | Aalu place 2.2, 8 cities; Marish place 2.2, 23.8 cities; Thruthvang place 3, 6.5 cities, wiped out in 2 | Aalu: only set so in the file | Aalu place 3.5, 3.5 cities, wiped out in 1 | – |
| The Alien Invasion | `ALIEN/ALIEN.SCN` | Prince | 13 (Hodads decide) | Hodads 7 to 22, won 3 of 4; Pan Americans 0 to 7, wiped out in 3; Australo-Asians 0 to 7, wiped out in 3 | Hodads: only set so in the file | Hodads 2 to 10, drew 3 of 4 | – |
| The American Civil War | `CIVILWAR/civilwar.SCN` | Prince | 46 (Federals decide) | Federals 27 to 36, lost all 4; Confederates 20 to 29; Kentuckians 4 | Federals: its text says so | Federals 24 to 31, lost all 4 | Europeans 4 of 4; Kentuckians 1 of 4; Confederates 1 of 4; Indians 4 of 4 |
| The American Revolution | `INDEPEND/independ.scn` | Prince | 24 (British decide) | British 15 to 25, won 2 of 4; Americans 5 to 13; French 0 to 2 | British: its text says so | British 13 to 18, drew 1 of 4 | – |
| The Boer War | `The_Boer_War_v1_4/BoerWar.scn` | Prince | 18 (Boers decide) | Boers 21, won 1 of 1; British Empire 11; Germans 6 (1 game) | Boers: its text says so | not played | – |
| The Crusades | `CRUSADES/crusades.scn` | Prince | 37 (Seljuk Turks decide) | Seljuk Turks 0 to 11, lost all 4, wiped out in 2; Byzantine Greeks 5 to 36; French and Burgundians 13 to 22 | Italians and Normans: its text says so | Italians and Normans 4 to 9, won 4 of 4 | Italians and Normans 4 of 4; English Normans 4 of 4; French and Burgundians 4 of 4; Byzantine Greeks 3 of 4; Fatimid Egyptians 4 of 4 |
| The English Civil War | `The_English_Civil_War_v2_3/1642-49.scn` | Prince | – | Parliamentary English place 1, 33 cities; Scots place 2, 15 cities; Royalists place 3, 3 cities (1 game) | Parliamentary English: its text says so | not played | – |
| The First World War | `The_First_World_War_v2_0/WW1V2.SCN` | Prince | 75 (Germans decide) | Germans 28, lost all 1; Russians 35; Austrian 27 (1 game) | Germans: only set so in the file | not played | – |
| The Great Game | `The_Great_Game_Russia_and_England_in_Central_Asia_v2/grtgame.scn` | Prince | 76 (Russians decide) | Russians 31, lost all 1; Mountain Peoples 32; Persians 28 (1 game) | English: its text says so | not played | – |
| The Great War | `WW1/WW1.SCN` | Prince | 55 (Central Powers decide) | Central Powers 20 to 40, drew 1 of 4; British 18 to 22; Russians 14 to 21 | Russians: its text says so | Russians 14 to 29, won 4 of 4 | Russians 4 of 4; Ottoman Turks 3 of 4; French 3 of 4; Americans and Neutrals 3 of 4; British 4 of 4; Italians 3 of 4 |
| The Mongol Horde | `MONGOL/mongol.SCN` | Prince | 32 (Mongols decide) | Mongols 0, lost all 4, wiped out in 3; Chinese 26 to 35; Turks 2 to 19 | Mongols: its text says so | Mongols 0, lost all 4, wiped out in 4 | Turks 3 of 4; Japanese 4 of 4; Franks 4 of 4; Egyptians 4 of 4; Chinese 4 of 4; Byzantine Greeks 4 of 4 |
| The New World | `NEWWORLD/NEWWORLD.SCN` | Prince | – | Chinook place 1.8, 43.8 cities; Anasazi place 2.2, 32.5 cities, wiped out in 1; Iroquois place 2.5, 8 cities, wiped out in 3 | Chinook: its text says so | Chinook place 5.2, 7.8 cities, wiped out in 3 | – |
| The Rise Of Rome | `ROME/ROME.SCN` | Prince | 9 | Ptolemaic Greeks 5, drew 4 of 4; Seleucid Greeks 4, drew 4 of 4; Romans 3 to 4, drew 1 of 4 | Celts: only set so in the file | Celts 1 to 2, lost all 4 | – |
| The Spanish Armada | `The_Spanish_Armada_v1_4/armada.scn` | Prince | 12 (Spanish decide) | Spanish 18, won 1 of 1; English 21; Holy League 2 (1 game) | Spanish: its text says so | not played | – |
| The World Of Jules Verne | `VERNE/VERNE.SCN` | Prince | – | Continental Alliance place 1, 26.5 cities; Aborigines place 2.5, 34.2 cities; Anglo Alliance place 3.2, 19 cities | Secret Evil Society: its text says so | Secret Evil Society place 6, 5 cities | – |
| Total War | `WW79/WW79.SCN` | Prince | 52 (Soviet Bloc decide) | Soviet Bloc 11 to 34, drew 1 of 4; North American 20 to 36; Chinese 12 to 25 | Soviet Bloc: its text says so | Soviet Bloc 5 to 16, lost all 4 | Neutral Alliance 4 of 4; West European 4 of 4; Indians 2 of 4 |
| USA2010 | `USA2010/USA2010.SCN` | Prince | – | Americans place 1, 34.2 cities; Russians place 2.2, 31.8 cities; Indians place 3, 21.2 cities | Russians: only set so in the file | Russians place 2, 56.2 cities | – |
| Warlords of China | `Warlords_of_China/Warlords.scn` | Prince | 12 | Kwantung Army 5, lost all 1; Kuomintang 3, lost all 1; League of 5 Provinces 2, lost all 1 (1 game) | Kuomintang: only set so in the file | not played | – |
| Warring States | `china/Warring States.scn` | Prince | – | A turn takes 2 to 4 seconds: its author's script goes over the whole world. | Qin: only set so in the file | not played | – |
| World War II -- Europe | `WWII/WWII.SCN` | Prince | 32 (Axis decide) | Axis 21 to 26, drew 4 of 4; Russians 21 to 26; Allies 17 to 18 | Axis: only set so in the file | Axis 16 to 20, drew 3 of 4 | – |
| X-COM | `X-COM/X-COM.SCN` | Prince | – | Aliens place 1, 8.5 cities; X-COM Squad place 2, 0.5 cities, wiped out in 2 | X-COM Squad: its text says so | X-COM Squad place 2, 1 cities, wiped out in 2 | – |
| ZEUS | `ZEUS/ZEUS.SCN` | Prince | 14 (Right Men decide) | Right Men 1, lost all 4; Cowards 9; The Followers 1 to 2 | HADES: only set so in the file | HADES 1, won 4 of 4 | HADES 4 of 4; OLYMPUS 4 of 4; Goody-goodies 4 of 4; The Followers 4 of 4; Cowards 4 of 4; The Believers 4 of 4 |
