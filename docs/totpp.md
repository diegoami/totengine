# ToTPP: what scenarios ask of it, and what ToTEngine does

ToTPP is the Test of Time Patch Project by **TheNamelessOne**: a library, `TOTPP.dll`, that a changed `civ2.exe` loads beside the original program. It mends faults, lifts limits, and gives scenario authors new rules, most of them as rows of a section `@COSMIC2` in the scenario's `Rules.txt`. This page is about version 0.18.4, the one in the installation we measure by (`f92c67b1…`, 2022).

**Whose it is.** No terms of use were found: `TOTPP.txt` is a log, `TOTPP/desc` holds four descriptions, and neither the library nor its launcher names a licence; the library says "Copyright © 2018". So nothing of it is in this repository, no text, no code, no decompiled listing. What it does was read and is told here in our words, and our code is our own.

**How we know.** *Author:* the launcher `TOTLauncher.exe` holds the author's description of every patch. *Static:* read in the library. *Native:* `tools/totpp_library.py` maps the installed library beside the unpatched original in an emulator and lets it write its own patches there.

## 1. Which scenarios expect it

Sorted by their files (rows of `@COSMIC2`, the format number, grounds and unit types past the original's), their readmes and their pages of the [Scenario League](https://sleague.civfanatics.com). The original was not run without the library.

**They do not play as meant without it.**

| Scenario | In its files | Its page or readme |
| --- | --- | --- |
| Warring States (installation) | 0x33, 189 unit types, 16 grounds, Lua | nothing said |
| Hannibal (installation) | 16 grounds asked for, 61 squares of the twelfth | nothing said |
| American War of Independence | 0x33, 127 types, 16 grounds | requires 0.15 |
| Napoléon I | 0x33, 127 types, 16 grounds, Lua | requires 0.15.1 |
| Caesar's Gallic Wars | 0x33, 127 types, 16 grounds, Lua | requires 0.15.1 |
| The Korean War (Alpha) | 0x33, own numbers of attacks | "ToTPP version 2.0" is the download |
| The Korean War Redux | 0x33, 127 types, 14 grounds | requires 0.13 |
| Vietnam 1965-1975 | 0x33, 126 types, 16 grounds | requires "0.131" |
| Burma Campaign | 0x33, 102 types, 16 grounds | requires 0.13 or later |
| Operation Sea Lion | 0x33, 127 types, 16 grounds | requires 0.13 or 0.14 |
| The Spanish Civil War ToTPP | 0x33, 127 types, 15 grounds | requires the latest |
| Battle of Alesia, Battle of Italy, The Age of Reformation, A Divided Nation, African Colonies | not opened here | require 0.18.4, 0.18.4, 0.18.4, 0.16; made with 0.15.1 |

**They play, but differ.** Files of the original's own format with rows of `@COSMIC2`: The Fall of Rome (eight files), Ancient Empires 1200 BC and Constantine, whose readmes do not mention ToTPP; and Red October 3.0, whose readme requires 0.13 or 0.14.

**Indifferent.** The rest: no row, and no word of it. That is every scenario of Multiplayer Gold, the 24 older ones we converted, Roman Civil Wars, Midgard and the other scenarios of the League for Test of Time.

**Across all of these: major objectives.** Cities that count three points are in many files that know nothing of ToTPP, nine of Multiplayer Gold's among them. The author says his patch *restores* what Fantastic Worlds did and Test of Time lost, and the unpatched original does not count them. So this is no rule a scenario asks ToTPP for, and the mode below leaves it alone.

## 2. The rows

"First of a name counts" and "any case" were read in the library; the meanings are the author's unless marked. *Followed* is what a new game of ToTEngine does.

| Row | Meaning, and the value without it | Followed |
| --- | --- | --- |
| `NoStackKills` | not 0: only the beaten defender dies; a ship with room takes the units loaded on it, aeroplanes stay; 0 | yes, native |
| `CityPopulationLossAttack` | a city whose defender was beaten: 0 loses a citizen, 1 does not, 2 does but never its last; 0 | yes, native |
| `CityPopulationLossCapture` | the same for a city that is taken; 0 | yes, native |
| `RoadMultiplier`, `RailroadMultiplier`, `RiverMultiplier`, `AlpineMultiplier` | `1, N`: N squares to a move by road, by rail, along a river, for a unit to which all squares are road; 0 the ground's own cost, -1 free. A move is counted in the least number all of them divide, 15 in the Fall of Rome. Without a row: rail free, the others the first row of `@COSMIC` | yes, native |
| `MovementMultipliers` | not described by the author; read in the library: 1 lets railroads and rivers be written `Name, N`, and makes the roads those of `@COSMIC` | yes, native |
| `NavigableRiversIntercardinal` | 0: ships that may use rivers go in all directions there; 1 | no |
| `ImpassableAir` | 1: closed ground is closed to aeroplanes too, unless a type stands anywhere; 0 | yes, native |
| `FortifyDefense`, `FortressDefense`, `CityWallsDefense`, `CoastalFortressDefense`, `AegisVSAirDefense`, `AegisVSMissileDefense`, `SAMDefense`, `SDIDefense` | the defence in halves; 3, 4, 6, 4, 6, 10, 4, 4 | yes, native |
| `TerrainDefenseForAir`, `TerrainDefenseForSea` | 0: the ground does not help them; 1 | yes, native |
| `TradeGoldMultiplier`, `TradeScienceMultiplier` | percent of a caravan's revenue in gold and in science; 100 | yes, native |
| `TradeWonderMultiplier` | percent of its cost that a caravan adds to a wonder; 100 | no, no scenario here has it |
| `NoIncrementalRushBuy` | 1: after buying, the city's production is locked for the turn; 0 | yes, native |
| `ProductionCarryOver` | 1: shields left over stay for the next item; three values: for units, improvements, wonders; 0 | yes, native |
| `LWPreserveVeterancy` | 1: Leonardo's Workshop leaves veterans what they are; 0 | yes, native |
| `AICapitalizationLimit` | with so many units a computer's civ turns to Capitalization; 512 | yes, native |
| `BarbOffensiveUnitLimit` | with more attackers than this on a landmass barbarian cities stop building; -1 no limit; 16 | yes, native; the 16 itself is in new games of every kind |
| `BarbUnitSupport`, `BarbResearch` | 1: barbarian units may have a home; barbarians may own advances; 0 | no, no scenario here has them |
| `PlayableTribes`, `PlayableDifficulties` | bits of the civs and difficulties that a person is offered; all | the start box tells whom the author meant and at which levels, and offers all |
| `NumberOfUnitTypes`, `NumberOfTerrainTypes` | up to 189 types, up to 16 grounds a map; 80, 11 | the tables are read as long as they are |
| `NumberOfTechs` | 100 to 253 advances, from as many rows of `@CIVILIZE` and `@CIVILIZE2`; those from the 101st are called `X64`, `X65` and so on, the slot in hexadecimal; 100 | yes, native, in every new game (correction 17179869184), whatever the choice at the start; Lua scripts know them too |
| `UnitShieldColor`, `MountainHeight`, `CitySpritesPerMap`, `CitySpritesPerTribe`, `NumberOfStaticUnitSprites`, `NumberOfAnimatedUnitSprites`, `NumberOfAnimatedResources` | pictures | no |
| `EventHeapSize` | room for events | needless |

Other sections of the rules it adds: `@ATTACKS` (attacks a turn, the Korean War Alpha has it), `@TRANSFORM`, `@FERTILITY`, `@OVERLAYS` (followed), `@MOD`.

## 3. What ToTEngine did of it before

Reading files of number 0x33 without the library's own sections; unit types past 80 and grounds past 11 in the engine, the original's AI and the pictures; three points for a major objective, by the switch in the installation's `TOTPP.ini`; the movement parts of saved games (15 in the Fall of Rome). Lua scripts are not run: the start box says so.

## 4. The mode

A new game of a scenario whose rules ask for a rule we follow does so. **ToTPP rules: on / off** stands in the start box of both clients, and only there where it makes a difference; `--totpp=off` says it with `--watch=`. Off plays as the unpatched original. The start box names the rows that are asked for and not followed yet, and those the player left out.

**Sixteen grounds** are not part of that choice: every new game whose rules have a table of 48 terrain rows reads the special resources sixteen rows after their grounds (correction 33554432, `several_maps::SIXTEEN_GROUNDS`), map by map, scripts or not. Known by the yields stored in the files: all 102 cities of Hannibal agree in food, shields and trade, where 52, 78 and 64 did by elevens; so do Napoléon's 48 French and the American War's 21 British cities. It touches Hannibal, the American War, Caesar, Napoléon and Warring States here. Two places read those rows, the yields and the workers' choice of land; the rest only asks whether there is a resource.

A saved game says which it is (`corrections`, bit 2048 for battles and cities, 8192 for movement, 16384 for production and trade, 32768 for limits and closed air, 524288 for what the library mends unasked), so one that began without goes on without. The values are always those of the scenario's own file: the switches of a person's `TOTPP.ini` are not looked at, though the library would be told by them.

The original's AI is the unpatched program's and still reckons that a stack dies as one; the library does not teach it otherwise in what was read for these rows. The defence rows it does see, for it asks the routine that the library changes. The movement rows change the step alone: the original's searches for a route, a person's Go To among them, still take a square by road for one part of a move and by rail for nothing, and the library leaves them so.

## 5. Second stage: what it changes without being asked

With `Enabled=1` in the installation's `TOTPP.ini` these hold in every scenario. ToTEngine follows those marked **built** in a new game of a scenario whose rules ask ToTPP for something, for there alone it is known that the author played with it, and under the same choice at the start (correction 524288, `crates/engine/src/totpp/unasked.rs`, run natively with the library's own patches by `tools/totpp_unasked_check.py`).

| Patch | What it does | Ours today | Judgement |
| --- | --- | --- | --- |
| `TakeTechnology` | an advance taken away is no longer counted; in the original it stays counted, and every new gift counts again, so research grows dearer (`0x4a23fe`) | as the original | **built** |
| `PikemenFlag` | the flag goes by the attacker's movement in the rules, not by what is left after damage (`0x54171e`) | as the original | **built** |
| `Fertility` | a square with the second special counted the first one's yield, and `@FERTILITY` names the ground computers settle | as the original | **nothing to do for a scenario.** The pass `0x40328f` runs only when a map is generated or loaded as a plain map (`0x404c1a`, `0x405e65`, reached from the dialogs of a new game); a scenario's file holds its fertility already, and the library changes nothing else |
| `ModifyReputation` | `modifier=` takes a negative number (`0x4da8d9`); `betray=` does not | refused, as in the original | **built**; no scenario installed here uses it |
| `GlobalWarming` | the sea around a square was counted over 20 places of a list of 8 neighbours (`0x46f769`), four of them twice | as the original | **built** |
| `CityWorkingTiles` | two cities across the date line could work one square (`0x4c1645`, `0x4c16ba`) | as the original | **built**; round maps alone |
| `ShipDisband` | a ship disbanded at sea took every unit on the square, other ships too (`0x56c5b7`); now its own cargo alone | as the original in every new game (correction 1048576) | **built** |
| `FixHostility` | the attitude to a person was the worst by an uninitialised local (`0x529fbd`) | ours takes 0 there, which is what the library sets | nothing to do |
| `StealTech` | advances forbidden by `@LEADERS2` could be stolen | ours asks after them | nothing to do |
| `MoveUnitEvent` | a unit named in MOVEUNIT | ours | nothing to do |
| `TransformCheck` | ground without a transformation became no ground at all | ours leaves such ground as it is | nothing to do |
| `MajorObjective` | three points | three in every game | nothing to do |
| `CityUnitLimits`, `NoLimits` | 1024 cities and 4096 units, more gold and people | 255 and 2048 | leave: it changes the saved file, and is a matter of size |
| `TeleporterMapCheck`, `NativeTransport` | units kept off barred maps | no client offers several maps | leave until one does |
| `TransformOcean`, `TransformTech`, `NavigableRivers`, `SettlerFlags`, `ImprovementFlags` | only with flags or sections in the file | not followed | with the rows a file asks for, not here |
| `AttacksPerTurn` | the section `@ATTACKS` says how often a type may attack in a turn | yes, `totpp/attacks.rs` (correction 67108864) | **built**; The Korean War v2.0 has numbers for ninety types, 1 to 3 |
| The others | windows, sound, pictures, keys, processor load | | no play |
