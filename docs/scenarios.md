# The scenarios we use

*Made by `tools/scenario_reference.py` from the measured data; do not edit by hand.*

Every scenario ToTEngine was tried on, where it comes from and which computer players play it. None of the files is in this repository: they belong to their authors and publishers.

- **How to start one**, to watch it or to play it: [issue 905](https://github.com/diegoami/totengine/issues/905).
- **Who wins which**, with the AI, the seed and the command: [the guide](scenario-guide.md), and in short [issue 896](https://github.com/diegoami/totengine/issues/896).
- **How far each one plays, and what is missing in it**: [scenarios-by-age.md](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/scenarios-by-age.md) (archived).

**Original's AI** and **own AI** say whether that computer player plays every side of the scenario here. *First map only* means that the scenario has more maps with somebody on them, and ToTEngine plays the first alone.

| Where from | Scenario files | Original's AI plays | Own AI plays |
| --- | ---: | ---: | ---: |
| Test of Time installation | 14 | 12 | 13 |
| Multiplayer Gold and its scenario discs | 41 | 41 | 41 |
| Scenario League | 78 | 69 | 78 |

## In the Test of Time installation

The file is written as `--watch=` wants it. Your installation may lack some: several of these were made by fans and added to it later.

| Scenario | Age | Time | File | Sides | Original's AI | Own AI |
| --- | --- | --- | --- | --- | --- | --- |
| Ancient Empires 1200 BC | Ancient | 1200 B.C. to 455 B.C. | `Scenario/ToT_AE-1200BC/ae-1200b.scn` | Sea Peoples, Babylonians, Hittites, Assyrians, Egyptians, Greeks, Minor Powers | yes | yes |
| Constantine | Ancient | Aug 306 to June 337 | `Scenario/ToT_Constantine/Const.scn` | Romans, Persians, Germans, Eastern Dyarchy, Western Dyarchy, Armenians, Huns | yes | yes |
| Hannibal | Ancient | Oct 219 to Sept 202 | `Scenario/Hannibal/Hannibal.scn` | Romans, The Tribes, Macedonians, Carthaginians | yes | yes |
| Roman Civil Wars | Ancient | Dec 55 to Feb 27 | `Scenario/Roman Civil Wars/RomCivWars.SCN` | Roman Senate, Syrian Legions, Gauls, Egyptians, Parthians, Spanish Legions, Cisalpine Legions | yes | yes |
| The Fall of Rome | Ancient | Dec 429 to Mar 476 | `FallRome/ROMFALL.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| The Fall of Rome (Anglo-Saxons) | Ancient | Dec 429 to Mar 476 | `FallRome/SCN/ROMFALL_SAX.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| The Fall of Rome (Byzantines) | Ancient | Dec 429 to Mar 476 | `FallRome/SCN/ROMFALL_ERE.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| The Fall of Rome (Franks) | Ancient | Dec 429 to Mar 476 | `FallRome/SCN/ROMFALL_FRA.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| The Fall of Rome (Huns) | Ancient | Dec 429 to Mar 476 | `FallRome/SCN/ROMFALL_HUN.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| The Fall of Rome (Vandals) | Ancient | Dec 429 to Mar 476 | `FallRome/SCN/ROMFALL_VAN.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| The Fall of Rome (Visigoths) | Ancient | Dec 429 to Mar 476 | `FallRome/SCN/ROMFALL_VIS.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| The Fall of Rome (West Romans) | Ancient | Dec 429 to Mar 476 | `FallRome/SCN/ROMFALL_WRE.scn` | West Romans, Anglo-Saxons, Francs, Vandals, Visigoths, Byzantines, Huns | yes | yes |
| Warring States | Ancient | Feb 116 to Mar 34 | `Scenario/china/Warring States.scn` | Qin, Zhao, Chu, Wei, Yan, Han, Qi | no | no |
| Midgard (Test of Time) | Fictional | Hel 10 to Bor 59 | `Midgard/Midgard.SCN` | Infidels, Humans, Elves | no | first map only |

## From Multiplayer Gold and its scenario discs

The file is written from Multiplayer Gold's folder `SCENARIO`. Copy the scenario's own folder into `Scenario` of the Test of Time installation and start it from there: `ALEXANDR/Alexandr.scn` becomes `--watch=Scenario/ALEXANDR/Alexandr.scn`. The Rise of Rome and World War II, Europe lie in Multiplayer Gold's main folder instead; make the folder for them yourself and copy the `.scn` file with the `.txt` file of the same name.

| Scenario | Age | Time | File | Sides | Original's AI | Own AI |
| --- | --- | --- | --- | --- | --- | --- |
| Alexander the Great | Ancient | Oct 335 to Mar 322 | `ALEXANDR/Alexandr.scn` | Macedonian Greeks, Independent Greeks, Persians, Indians, Egyptians, Phoenicians, Thracians and Allies | yes | yes |
| The Rise of Rome | Ancient | 278 B.C. to 28 B.C. | `Rome/ROME.SCN` | Romans, Carthaginians, Macedonian Greeks, Ptolemaic Greeks, Seleucid Greeks, Ind. Greeks and Allies, Celts | yes | yes |
| Cross and Crescent | Middle Ages | A.D. 699 to A.D. 1099 | `BESTONET/CROSCRES/CROSCRES.SCN` | Lombards, Franks, Byzantines, Bulgars, Visigoths, Arabs, Slavs | yes | yes |
| Jihad, the Rise of Islam | Middle Ages | A.D. 632 to A.D. 756 | `JIHAD/jihad.SCN` | Arabs, Visigoths, Franks, Persians, Byzantines, Indians | yes | yes |
| Samurai | Middle Ages | A.D. 1301 to A.D. 1749 | `SAMURAI/SAMURAI.SCN` | Fujiwara clan, Taira clan, Shimaru clan, Europeans, Minamoto clan, Koreans, Hojo clan | yes | yes |
| The Conquest of Britain | Middle Ages | Feb 1066 to Feb 1072 | `BESTONET/BRIT1011/BRITAIN.SCN` | Scots and Welsh, Norwegians, Normans, Saxons | yes | yes |
| The Crusades | Middle Ages | A.D. 1096 to A.D. 1220 | `CRUSADES/crusades.scn` | English Normans, Italians and Normans, Germans, French and Burgundians, Seljuk Turks, Byzantine Greeks, Fatimid Egyptians | yes | yes |
| The Fall of Great Kesh | Middle Ages | A.D. 569 to A.D. 868 | `BESTONET/KESH/KESH.SCN` | Midekemia, Telis, Kyhra, Manikor, Empire Of Great Kesh, Empire Of Novindus, Ancients | yes | yes |
| The Mongol Horde | Middle Ages | A.D. 1209 to A.D. 1328 | `MONGOL/mongol.SCN` | Turks, Japanese, Franks, Egyptians, Chinese, Byzantine Greeks, Mongols | yes | yes |
| Settle Cali. | Renaissance to 18th century | A.D. 1699 to A.D. 1899 | `BESTONET/REBEL/REBEL.SCN` | Spanish, Yokuts, Yuman | yes | yes |
| The Age of Discovery | Renaissance to 18th century | A.D. 1492 to A.D. 1741 | `DISCOVER/DISCOVER.SCN` | English, Dutch, French, Spanish, Portuguese, Neutral Alliance, True Peoples | yes | yes |
| The American Revolution | Renaissance to 18th century | Aug 1776 to Jan 1783 | `INDEPEND/independ.scn` | French, Americans, British, Iroquois and Allies | yes | yes |
| The Age of Napoleon | Napoleonic | July 1798 to May 1818 | `NAPOLEON/napoleon.SCN` | Russians, Austrians, French, Neutral Alliance, Prussians, British, Ottoman Turks | yes | yes |
| The American Civil War | Industrial | July 1861 to June 1868 | `CIVILWAR/civilwar.SCN` | Europeans, Kentuckians, Federals, Confederates, Indians | yes | yes |
| The World of Jules Verne | Industrial | Apr 1861 to Feb 1911 | `VERNE/VERNE.SCN` | Secret Evil Society, Aborigines, Continental Alliance, Muslims, Asians, Anglo Alliance, Exotics | yes | yes |
| The Great War | First World War | Aug 1914 to Jan 1920 | `WW1/WW1.SCN` | Russians, Ottoman Turks, Central Powers, French, Americans and Neutrals, British, Italians | yes | yes |
| East Wind, Rain | Second World War | Dec 1941 to Sept 1945 | `BESTONET/EASTWIND/EASTWIND.SCN` | Russians, Japanese, Free French, Netherlands, Chinese, British Commonwealth, Americans | yes | yes |
| World War II, Europe | Second World War | June 1940 to Dec 1947 | `WW2/WWII.SCN` | Russians, Turks, Axis, Spanish, Neutrals, Allies, French | yes | yes |
| Gulf War | Modern and near future | Jan 1991 to Mar 1995 | `BESTONET/GULFWAR/GULFWAR.SCN` | Arab Alliance, Iranians, Israelis, Russians, Coalition, Iraqis, Egyptians | yes | yes |
| Mammoth | Modern and near future | A.D. 2250 to A.D. 2600 | `BESTNET2/MAMMOTH/MAMMOTH.SCN` | Russians, Japanese, Germans, Mexicans, Mavericks, English, Mongols | yes | yes |
| Paradise World | Modern and near future | A.D. 2310 to A.D. 2701 | `BESTNET2/PARADISE/PARADISE.SCN` | Russians, Japanese, Germans, Spanish, Americans, English, Indians | yes | yes |
| The Alien Invasion | Modern and near future | A.D. 1998 to A.D. 2147 | `ALIEN/ALIEN.SCN` | Hodads, Australo-Asians, Pan Americans, Europeans | yes | yes |
| Total War | Modern and near future | Dec 1979 to Aug 1990 | `WW79/WW79.SCN` | Soviet Bloc, Neutral Alliance, West European, Middle East , North American , Chinese, Indians | yes | yes |
| USA 2010 | Modern and near future | A.D. 2010 to A.D. 2359 | `BESTNET2/USA2010/USA2010.SCN` | Russians, Iraqis, Mexicans, Americans, Turks, Indians | yes | yes |
| X-COM | Modern and near future | Jan 2008 to Jan 2035 | `X-COM/X-COM.SCN` | X-COM Squad, Aliens | yes | yes |
| Atlantis | Long spans of history | 9970 B.C. to A.D. 2000 | `ATLANTIS/ATLANTIS.SCN` | Europeans, Sumerians, Lemurians, Egyptians, Atlanteans, Greeks, Africans | yes | yes |
| Atolon | Long spans of history | A.D. 1 to A.D. 1000 | `BESTONET/ATOLON/ATOLON.SCN` | Shamans, Smiling Faces, Ultrariches, Peacemakers, Ecologists, Hypnotists, Bloodseekers | yes | yes |
| Battle of the Sexes | Long spans of history | A.D. 1 to A.D. 1949 | `BESTNET2/BATTLE/BATTLE.SCN` | Womyn, Manly Men | yes | yes |
| Bears at Play | Long spans of history | 3900 B.C. | `BESTNET2/BEARS/BEARS.SCN` | Whites, Oranges, Browns, Greens, Blues, Yellows, Grays | yes | yes |
| Hidden | Long spans of history | A.D. 1500 to A.D. 1949 | `BESTNET2/HIDDEN/HIDDEN.SCN` | Hidden Foundation, G-Philes, Freaks, Paranoids, UNITED NATIONS, Revolutionaries, Martians | yes | yes |
| Santa is Coming | Long spans of history | 3880 B.C. | `BESTNET2/SANTA/Santa.scn` | Santa, Nicholas, Jolly, Christmas, Snowmen, Reindeer, Claus | yes | yes |
| The New World | Long spans of history | 4000 B.C. | `NEWWORLD/NEWWORLD.SCN` | Chinook, Iroquois, Adena, Anasazi, Maya, Aztecs, Africans | yes | yes |
| Zeus | Long spans of history | A.D. 1000 to A.D. 1745 | `BESTONET/ZEUS/ZEUS.SCN` | OLYMPUS, Goody-goodies, The Followers, Right Men, Cowards, The Believers, HADES | yes | yes |
| After the Apocalypse | Fictional | A.D. 25 to A.D. 274 | `APOCALYP/apocalyp.scn` | Mutants, Kamikazes, New Beetles, Eradicators, Saurians, Kritters, Serene Lights | yes | yes |
| Civ-Life! | Fictional | 3600 M.A. to A.D. 0 | `BESTNET2/BIO/BIO.SCN` | Archaecocci, Methanogens, Thermoacidophiles, Halophiles, Spirochetes, Chlamydias, Actinomycetes | yes | yes |
| Ice Planet | Fictional | A.D. 3981 to A.D. 4981 | `ICEPLNET/ICEPLNET.SCN` | Ventry, Galaxial Troops, Kydextrians | yes | yes |
| Mars Now! | Fictional | N.B. 1 to N.B. 400 | `MARS/MARS.SCN` | Americans, Martians, Japanese, Russians, Australians, Ukrainians, French | yes | yes |
| Master of Magic | Fictional | Jan 1400 to Dec 1440 | `MOMJR/MOM_JR.SCN` | Tribes of Life, Tribes of Nature, Tribes of Sorcery, Tribes of Death, Tribes of Chaos | yes | yes |
| Master of Orion | Fictional | A.D. 3500 to A.D. 4000 | `MOOJR/MOO_JR.SCN` | Klackons, Sakkra, Elerians, Gnolams, Darloks, Humans | yes | yes |
| Midgard (Fantastic Worlds) | Fictional | Y.E.D. 15 to Y.E.D. 4005 | `MIDGARD/MIDGARD.SCN` | Buteons, Elves, Merfolk, Stygians, Goblins, Humans, Infidels | yes | yes |
| The Age of Reptiles | Fictional | 500 MillionB.C. to 65 MillionB.C. | `DINOSAUR/DINOSAUR.SCN` | Aalu, Marish, Thruthvang, Devaloka, Gondwana, Fensaliri, Kore | yes | yes |

## From the Scenario League

The name links to the scenario's page on the [Scenario League's wiki](https://sleague.civfanatics.com), with its download. Unpack it into a folder of its own in `Scenario`. The addresses of all files: [scenarios-by-age.tsv](scenario-data/scenarios-by-age.tsv) for those made for Test of Time, [older-scenarios.tsv](scenario-data/older-scenarios.tsv) for the older ones.

| Scenario | Age | Made for | File | Sides | Original's AI | Own AI |
| --- | --- | --- | --- | --- | --- | --- |
| [Ancient Empires 3500 BC](https://sleague.civfanatics.com/index.php?title=Ancient_Empires_3500_BC_-_Seeds_of_Greatness_v1.1) | Ancient | older editions | `AE-3500B.scn` | Hittites, Babylonians, Assyrians, Egyptians, Persians, Greeks, Minoans | yes | yes |
| [Ancient Steel](https://sleague.civfanatics.com/index.php/Ancient_Steel) | Ancient | Test of Time | `ANCIENT STEEL.SCN` | Mauritanians, Iberians, Numidians, Celts, Greeks, Carthaginians, Romans | yes | yes |
| [Caesar's Gallic Wars](https://sleague.civfanatics.com/index.php/Caesar%27s_Gallic_Wars) | Ancient | Test of Time | `Caesar.scn` | Helvetii, Barbarians, Arverni, Belgae, Aquitani, Romans, Veneti | yes | yes |
| [Cradle of Blood (COMPLETE)](https://sleague.civfanatics.com/index.php/Cradle_of_Blood) | Ancient | Test of Time | `COMPLETE.SCN` | Free Peoples, Achaeans, Assyrians, Mitanni, Arzawa, Egyptians, Hittites | yes | yes |
| [Cradle of Blood (HEARTLAND)](https://sleague.civfanatics.com/index.php/Cradle_of_Blood) | Ancient | Test of Time | `HEARTLAND.SCN` | Free Peoples, Achaeans, Assyrians, Mitanni, Arzawa, Egyptians, Hittites | yes | yes |
| [Germanicus on the Rhine](https://sleague.civfanatics.com/index.php/Germanicus_on_the_Rhine) | Ancient | Test of Time | `Germanicus.scn` | Rhine Legions, Imperial Rome, Cherusci, Marsi, Chatti, The Gods | yes | yes |
| [Roman Civil Wars](https://sleague.civfanatics.com/index.php/Roman_Civil_Wars) | Ancient | Test of Time | `RomCivWars.SCN` | Roman Senate, Syrian Legions, Gauls, Egyptians, Parthians, Spanish Legions, Cisalpine Legions | yes | yes |
| [Hundred Years' War](https://sleague.civfanatics.com/index.php/Hundred_Years%27_War) | Middle Ages | older editions | `HundredYrs.scn` | the Irish, Wales, France, Scotland, Brittany, England, the French Duchies | yes | yes |
| [Mongols ToT v3.1a](https://sleague.civfanatics.com/index.php/Mongols_ToT_v3.1a) | Middle Ages | Test of Time | `Mongols.scn` | Mongols, Chin / Kara-Khitai, Sung Chinese, Indians, Khwarizmians, Muslims, Christians | yes | yes |
| [Reconquista](https://sleague.civfanatics.com/index.php/Reconquista) | Middle Ages | older editions | `Reconq.scn` | Mauren, Aragonier, Navarra, Kastilier, Leoner, Portugiesen, Franzosen | yes | yes |
| [The Age of Crusades](https://sleague.civfanatics.com/index.php/The_Age_of_Crusades) | Middle Ages | older editions | `MEDIEVAL.SCN` | Italians, Fatamids, Franks, Spanish, Germans, Greeks, Turks | yes | yes |
| [The Teutonic Knights (Die Ordensritter)](https://sleague.civfanatics.com/index.php/The_Teutonic_Knights_%28Die_Ordensritter%29) | Middle Ages | older editions | `orden.scn` | Russen, Norwegen, Deutscher Orden, Schweden, Dänen, Polen, Deutsche Hanse | yes | yes |
| [The Viking Age](https://sleague.civfanatics.com/index.php/The_Viking_Age) | Middle Ages | older editions | `Viking Age.scn` | Uí Néill, Britons, Danes, Norse, Scots, English, Munstermen | yes | yes |
| [War of the Roses](https://sleague.civfanatics.com/index.php/War_of_the_Roses) | Middle Ages | older editions | `ROSEWAR.SCN` | House of Lancaster, Neutral Province, Kingdom of Bristol, House of York, Kingdom of London | yes | yes |
| [American War of Independence](https://sleague.civfanatics.com/index.php/American_War_of_Independence) | Renaissance to 18th century | Test of Time | `AWI.scn` | Dutch, Woodland Indians, French, Spanish Empire, Americans, British Empire, Pirates | yes | yes |
| [Frederick the Great](https://sleague.civfanatics.com/index.php/Frederick_the_Great) | Renaissance to 18th century | Test of Time | `Frederick.scn` | Russians, Imperials, Prussians, Austrians, French, British, Swedes | yes | yes |
| [Sengoku Jidai v2.0](https://sleague.civfanatics.com/index.php/Sengoku_Jidai_v2.0) | Renaissance to 18th century | older editions | `sengoku.scn` | Shimazu, Hojo, Mori, Oda, Imagawa, Takeda, Uesugi | yes | yes |
| [The English Civil War v2.3](https://sleague.civfanatics.com/index.php/The_English_Civil_War_v2.3) | Renaissance to 18th century | older editions | `1642-49.scn` | Royalists, Parliamentary English, Scots | yes | yes |
| [The Habsburg Bid for Mastery v2.0](https://sleague.civfanatics.com/index.php/The_Habsburg_Bid_for_Mastery_v2.0) | Renaissance to 18th century | older editions | `habsburg.scn` | Catholic Cities, Protestant Cities, French, Habsburgs, Ottoman Turks, English, Netherlands | yes | yes |
| [The Italian Wars](https://sleague.civfanatics.com/index.php/The_Italian_Wars) | Renaissance to 18th century | older editions | `Italy.scn` | Papacy, Milanese, French, Aragonese, Hungarians, Venetians, Medicis | yes | yes |
| [The Spanish Armada v1.4](https://sleague.civfanatics.com/index.php/The_Spanish_Armada_v1.4) | Renaissance to 18th century | older editions | `armada.scn` | Dutch, Holy League, Huguenots, English, French, Spanish, Scots | yes | yes |
| [The Thirty Years' War v2.3](https://sleague.civfanatics.com/index.php/The_Thirty_Years%27_War_v2.3) | Renaissance to 18th century | older editions | `30years.SCN` | Imperials, Danish, French, Spanish, Swedish, Polish, Protestants | yes | yes |
| [Bonaparte II](https://sleague.civfanatics.com/index.php/Bonaparte_II) | Napoleonic | older editions | `bonapart.scn` | Austrians, Russians, French, Spanish, Swedes, British, Prussians | yes | yes |
| [Napoléon I](https://sleague.civfanatics.com/index.php/Napol%C3%A9on_I) | Napoleonic | Test of Time | `Napoleon.scn` | Russia, Austria, Prussia, Spain, Ottoman, France, England | yes | yes |
| [The Age of Napoleon v1.2](https://sleague.civfanatics.com/index.php/The_Age_of_Napoleon_v1.2) | Napoleonic | older editions | `The Age of Napoleon.scn` | Russian Empire, Kingdom of Prussia, Empire of France, Austrian Empire, United States, British Empire, European Coalition | yes | yes |
| [War of 1812 v1.2](https://sleague.civfanatics.com/index.php/War_of_1812_v1.2) | Napoleonic | older editions | `1812.scn` | Six Nations, Americans, British | yes | yes |
| [A House Divided 1861 -1865](https://sleague.civfanatics.com/index.php/A_House_Divided_1861_-1865) | Industrial | Test of Time | `AHD1861.scn` | Confederates, French, Border States, Union, English | yes | yes |
| [American Civil War](https://sleague.civfanatics.com/index.php/American_Civil_War) | Industrial | Test of Time | `American Civil War.scn` | Confederate States, Neutral States, Plains Indians, Civilized Tribes, United States, British, Sioux Nation | yes | yes |
| [Blood and Iron v2.01](https://sleague.civfanatics.com/index.php/Blood_and_Iron_v2.01) | Industrial | older editions | `blood&iron201.scn` | Russians, Austrians, Prussians, French, Neutro-German Conf., English, Italians | yes | yes |
| [El Aurens v2](https://sleague.civfanatics.com/index.php/El_Aurens_v2) | Industrial | Test of Time | `1915dec.scn` | Entente Allies, Turks, Sanussis, Ruwalla, Italians, Mittelmeer Fl, × | no | first map only |
| [The Boer War v1.4](https://sleague.civfanatics.com/index.php/The_Boer_War_v1.4) | Industrial | older editions | `BoerWar.scn` | Zulus, Germans, Portuguese, Boers, British Empire, Neutral Africans | yes | yes |
| [The Great Game - Russia and England in Central Asia v2](https://sleague.civfanatics.com/index.php/The_Great_Game_-_Russia_and_England_in_Central_Asia_v2) | Industrial | older editions | `grtgame.scn` | Russians, Afghanis, Turks, Turcomans, Persians, English, Mountain Peoples | yes | yes |
| [The River War v4.0](https://sleague.civfanatics.com/index.php/The_River_War_v4.0) | Industrial | Test of Time | `riverwar.scn` | British and Egyptians, Nature, French, Mahdists, Italians, Abyssinians | yes | yes |
| [Warlords of China](https://sleague.civfanatics.com/index.php/Warlords_of_China) | Industrial | Test of Time | `Warlords.scn` | Kuomintang, Kwantung Army, Fengtien Faction, Chihili Clique, Communists, League of 5 Provinces, Kuominchun Clique | yes | yes |
| [Red October - The Russian Civil War](https://sleague.civfanatics.com/index.php/Red_October_-_The_Russian_Civil_War) | First World War | Test of Time | `RedOct.SCN` | Bolsheviks, Poles, Central Powers, Nationalists, Whites, Entente, Japanese | yes | yes |
| [The First World War v2.0](https://sleague.civfanatics.com/index.php/The_First_World_War_v2.0) | First World War | older editions | `WW1V2.SCN` | Russians, Italian, Germans, Austrian, Turkish, English, French | yes | yes |
| [World War One v2.0](https://sleague.civfanatics.com/index.php/World_War_One_v2.0) | First World War | older editions | `worldwarone.scn` | Russian Empire, Austria-Hungary, German Empire, Ottoman Empire, United States, Entente cordiale, Italy | yes | yes |
| [Battle of France 1944](https://sleague.civfanatics.com/index.php/Battle_of_France_1944) | Second World War | Test of Time | `BoF1944.scn` | Germans, Allies | yes | yes |
| [Battle of Iwo Jima 1945](https://sleague.civfanatics.com/index.php/Battle_of_Iwo_Jima_1945) | Second World War | Test of Time | `BOIJ45.scn` | Japanese, Nature, Americans | no | first map only |
| [Battle World War II](https://sleague.civfanatics.com/index.php/Battle_World_War_II) | Second World War | Test of Time | `battle1.SCN` | Soviet Union, Japanese Empire, Third Reich, Allied Nations, United States, British Allies, Asian Allies | yes | yes |
| [Burma Campaign](https://sleague.civfanatics.com/index.php/Burma_Campaign) | Second World War | Test of Time | `Burma Campaign.SCN` | Lend-Lease, Japanese, Thais, Chinese, British | yes | yes |
| [Dictator II - Final Battle v2.1](https://sleague.civfanatics.com/index.php/Dictator_II_-_Final_Battle_v2.1) | Second World War | Test of Time | `dict-final1.SCN` | Soviet Union, Japanese Empire, Third Reich, Allied Nations, United States, British Allies, Eastern Allies | yes | yes |
| [Dictator V](https://sleague.civfanatics.com/index.php/Dictator_V) | Second World War | Test of Time | `D5.SCN` | USSR, Japanese Empire, Third Reich, Chinese Empire, USA, British Empire, Commonwealth | yes | yes |
| [Dictator VI - Nations of Steel](https://sleague.civfanatics.com/index.php/Dictator_VI_-_Nations_of_Steel) | Second World War | Test of Time | `DictatorVI.SCN` | USSR, Japanese Empire, Third Reich, Australians, USA, British Empire, Chinese Republic | yes | yes |
| [Dictator VII v2](https://sleague.civfanatics.com/index.php/Dictator_VII_v2) | Second World War | Test of Time | `Dictator7.scn` | Italian Empire, Republic of Finland, Third Reich, Romanian Nation, Vichy Regime, Western Allies, Soviet Union | yes | yes |
| [Fortress Europe](https://sleague.civfanatics.com/index.php/Fortress_Europe) | Second World War | Test of Time | `FORTRESSv1-3BETA.scn` | Soviets, Turkish, Axis, Spanish, Vichy French, Allies, Finnish | yes | yes |
| [Kyokujitsu beta (kbrink)](https://sleague.civfanatics.com/index.php/Kyokujitsu_beta) | Second World War | Test of Time | `kbrink.scn` | IJA, IJN, Allies, Chinese, Indochinese | no | first map only |
| [Kyokujitsu beta (kjitsu)](https://sleague.civfanatics.com/index.php/Kyokujitsu_beta) | Second World War | Test of Time | `kjitsu.SCN` | Allies, Chinese, Indochinese | no | first map only |
| [Operation Market Garden](https://sleague.civfanatics.com/index.php/Operation_Market_Garden) | Second World War | Test of Time | `Market-Garden.scn` | Germans, Allies | yes | yes |
| [Operation Sea Lion](https://sleague.civfanatics.com/index.php/Operation_Sea_Lion) | Second World War | Test of Time | `SeaLion v2.0.SCN` | Germans, British | yes | yes |
| [The Eurasian Wars](https://sleague.civfanatics.com/index.php/The_Eurasian_Wars) | Second World War | Test of Time | `EW.scn` | Italian Empire, Japanese Empire, German Reich, Neutrals, Chinese Republic, Western Allies, Soviet Union | yes | yes |
| [The Spanish Civil War ToTPP](https://sleague.civfanatics.com/index.php/The_Spanish_Civil_War_ToTPP) | Second World War | Test of Time | `SPANISH CIVIL WAR v2 ToTPP.scn` | French, Republican Spanish, Nationalist Spanish, Portuguese, English, Tánger | yes | yes |
| [Total War 1941 - 1945 (TotalWar)](https://sleague.civfanatics.com/index.php/Total_War_1941_-_1945) | Second World War | Test of Time | `TotalWar.scn` | Russians, Japanese, Germans, Neutrals, Americans, British, Chinese | yes | yes |
| [Total War 1941 - 1945 (TotalWar_BR)](https://sleague.civfanatics.com/index.php/Total_War_1941_-_1945) | Second World War | Test of Time | `TotalWar_BR.scn` | Russians, Japanese, Germans, Neutrals, Americans, British, Chinese | yes | yes |
| [Total War 1941 - 1945 (TotalWar_US)](https://sleague.civfanatics.com/index.php/Total_War_1941_-_1945) | Second World War | Test of Time | `TotalWar_US.scn` | Russians, Japanese, Germans, Neutrals, Americans, British, Chinese | yes | yes |
| [Great War of Africa (congo[C])](https://sleague.civfanatics.com/index.php/Great_War_of_Africa) | Cold War and after | Test of Time | `congo[C].scn` | Angolans, South Africans, Rwandans, Neutral States, Zimbabweans, Congolese, Ugandans | yes | yes |
| [Great War of Africa (congo[R])](https://sleague.civfanatics.com/index.php/Great_War_of_Africa) | Cold War and after | Test of Time | `congo[R].SCN` | Angolans, South Africans, Rwandans, Neutral States, Zimbabweans, Congolese, Ugandans | yes | yes |
| [Iron Curtain v1.2](https://sleague.civfanatics.com/index.php/Iron_Curtain_v1.2) | Cold War and after | older editions | `Iron Curtain.scn` | USSR, USA, NATO, China, India, SEATO, Pro-east | yes | yes |
| [Six Days and Six Hours](https://sleague.civfanatics.com/index.php/Six_Days_and_Six_Hours) | Cold War and after | older editions | `1967.scn` | Israelies, Jordanians, Syrians, Egyptains, Lebanease, Soviets, Palestinians | yes | yes |
| [The Falklands War v2.1](https://sleague.civfanatics.com/index.php/The_Falklands_War_v2.1) | Cold War and after | older editions | `falkland.scn` | Argentinians, British | yes | yes |
| [The Korean War (Alpha)](https://sleague.civfanatics.com/index.php/The_Korean_War_(Alpha)) | Cold War and after | Test of Time | `Korea.scn` | North Koreans, United Nations, Chinese, Chinese Border | yes | yes |
| [The Korean War Redux](https://sleague.civfanatics.com/index.php/The_Korean_War_Redux) | Cold War and after | Test of Time | `KOREAN WAR ToTPP v1.scn` | North Koreans, United Nations, Chinese, Chinese Border | yes | yes |
| [The Yugoslav Wars v2.0](https://sleague.civfanatics.com/index.php/The_Yugoslav_Wars_v2.0) | Cold War and after | Test of Time | `yugoslav.scn` | Serbs, Kosovars, Croatians, Slovenians, N.A.T.O., Macedonians, Bosnians | yes | yes |
| [Vietnam 1965- 1975](https://sleague.civfanatics.com/index.php/Vietnam_1965-_1975) | Cold War and after | Test of Time | `Nam65.scn` | North Vietnam, Thailand, PR of China, South Vietnam, Cambodia | no | first map only |
| [Yom Kipur -Day of Treason v2.0 + Mod](https://sleague.civfanatics.com/index.php/Yom_Kipur_-Day_of_Treason_v2.0_%2B_Mod) | Cold War and after | older editions | `Yom Kipur War.scn` | Soviets, PLO, Jordanians, United Arab Republic, Israelis, Americans, Lebanese | yes | yes |
| [Bitterfrost II](https://sleague.civfanatics.com/index.php/Bitterfrost_II) | Fictional | Test of Time | `Bitter1.SCN` | The Coven, Zatarn Tribe, Urzit Allies, Bursar Council, Crusader Kingdom, Undead Army, Ancient Empire | yes | yes |
| [Bitterfrost III - Darkest Aeon](https://sleague.civfanatics.com/index.php/Bitterfrost_III_-_Darkest_Aeon) | Fictional | Test of Time | `DA.SCN` | Skeer Empire, Shuuk Society, Stavark Empire, Daargan Empire, Brotherhood, Khaarov Empire, Dreadful Alliance | yes | yes |
| [Bitterfrost IV - Age Of The Warrior](https://sleague.civfanatics.com/index.php/Bitterfrost_IV_-_Age_Of_The_Warrior) | Fictional | Test of Time | `BF4.SCN` | Vodaan Zatarn, Murkland Society, Herjaar Zatarn, Kaneg Empire, Stold Zatarn, Vorak Shoganate, Zefir Zatarn | yes | yes |
| [Bitterfrost V - Thunder on the Tundra](https://sleague.civfanatics.com/index.php/Bitterfrost_V_-_Thunder_on_the_Tundra) | Fictional | Test of Time | `BF5.SCN` | Khaarov Commonwealth, Vorak Dynasty, Kaneg Empire, Skeer Brotherhood, Stavark Syndicate, Zatarn Homelands, Dark Order | yes | yes |
| [Extermination](https://sleague.civfanatics.com/index.php/Extermination) | Fictional | Test of Time | `Exterm1.SCN` | UNIT Garrison, Dalek Taskforce | yes | yes |
| [Lost Legions v1.1](https://sleague.civfanatics.com/index.php/Lost_Legions_v1.1) | Fictional | Test of Time | `Lost Legions.SCN` | Gauls, Nature, Tools, Romans, Scythians, Germans, Renegades | yes | yes |
| [Necrociv - The Rise of the Necromancer](https://sleague.civfanatics.com/index.php/Necrociv_-_The_Rise_of_the_Necromancer) | Fictional | Test of Time | `necrociv.SCN` | Vampyres, Muetarians, Immerites, Rombians, Free Cities | no | first map only |
| [SubWar](https://sleague.civfanatics.com/index.php/SubWar) | Fictional | Test of Time | `SUBWAR.SCN` | Unions, Rebells, SFPacifX, SFAtlantX, SFCentralX, Atlantids, Beasts | yes | yes |
| [The Horror of Dracula](https://sleague.civfanatics.com/index.php/The_Horror_of_Dracula) | Fictional | Test of Time | `Dracula.SCN` | Romans, Undead, English | no | first map only |
| [The Lost Colony](https://sleague.civfanatics.com/index.php/The_Lost_Colony) | Fictional | Test of Time | `Lost.SCN` | Etuscani, Asharians, Vastars, Muscovians, Amerovians, Kovalians, Cheng-sa | yes | yes |
| [The Time Threat Paradox (Time)](https://sleague.civfanatics.com/index.php/The_Time_Threat_Paradox) | Fictional | Test of Time | `Time.SCN` | West Alliance, Russian Bloc, Asians, Islamic League, Neutrals, Fabians | no | first map only |
| [The Time Threat Paradox (Time2)](https://sleague.civfanatics.com/index.php/The_Time_Threat_Paradox) | Fictional | Test of Time | `Time2.SCN` | West Alliance, German Reich, Asians, Islamic League, Neutrals | no | first map only |
| [Xarthage](https://sleague.civfanatics.com/index.php/Xarthage) | Fictional | Test of Time | `XARTHAGE.SCN` | Xreex, Numixians, Xeltix, Maxedonians, Xerxians, Xarthaginians, Zomans | yes | yes |

## Looked for and not used

| Scenario | Why |
| --- | --- |
| [A Divided Nation - US Civil War](https://sleague.civfanatics.com/index.php/A_Divided_Nation_-_US_Civil_War) | no file on the wiki that could be had |
| [African Colonies](https://sleague.civfanatics.com/index.php/African_Colonies) | no file on the wiki that could be had |
| [American Kingdoms](https://sleague.civfanatics.com/index.php/American_Kingdoms) | no file on the wiki that could be had |
| [Battle of Alesia 52 BC](https://sleague.civfanatics.com/index.php/Battle_of_Alesia_52_BC) | no file on the wiki that could be had |
| [Battle of Italy 1943 - 1945](https://sleague.civfanatics.com/index.php/Battle_of_Italy_1943_-_1945) | no file on the wiki that could be had |
| [Battle of Zarklaw II](https://sleague.civfanatics.com/index.php/Battle_of_Zarklaw_II) | no file on the wiki that could be had |
| [Battle of Zarklaw](https://sleague.civfanatics.com/index.php/Battle_of_Zarklaw) | no file on the wiki that could be had |
| [Congo!](https://sleague.civfanatics.com/index.php/Congo!) | no file on the wiki that could be had |
| [Dalek Tyranny](https://sleague.civfanatics.com/index.php/Dalek_Tyranny) | no file on the wiki that could be had |
| [Escape from Sol v1.2](https://sleague.civfanatics.com/index.php/Escape_from_Sol_v1.2) | the file does not open: for ToTEngine no living civilization in it has a city or a unit |
| [The Age of Reformation](https://sleague.civfanatics.com/index.php/The_Age_of_Reformation) | no file on the wiki that could be had |
| [The Korean War ToTPP](https://sleague.civfanatics.com/index.php/The_Korean_War_ToTPP) | no file on the wiki that could be had |
| [War of the Ring v1.11](https://sleague.civfanatics.com/index.php/War_of_the_Ring_v1.11) | no file on the wiki that could be had |
