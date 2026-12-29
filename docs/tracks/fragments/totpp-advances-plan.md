# ToTPP's extra advances: what it does, and a plan (issue 974)

Read in `TOTPP.dll` 0.18.4, whose installer "Extra techs" (`0x1001ad7b`, `[Techs]` in `TOTPP.ini`) was also run over the unpatched `civ2.bak` in the probe: it changes 113 routines. What those then do is read, not yet run. Nothing is built.

## What it does

* **How many**: the row `NumberOfTechs` of `@COSMIC2`, held between 100 and 253; without it 100. More rows of `@CIVILIZE` alone change nothing.
* **Identifiers**: the original's 100, then `X` and the slot in hexadecimal: `X64` is slot 100, **`X68` is slot 104**, `XFC` is 252.
* **Rules**: names and numbers from as many rows of `@CIVILIZE`, groups from as many of `@CIVILIZE2`.
* **Numbers in a byte**: -1 nil, -2 no, -3 unknown name; every other negative one is the slot less 256.
* **In a save**: a section `TECH` behind everything else, framed as `UNIT` is (length, name, data), written only with more than 100: the number (i32), 32 bytes of known advances for each of 8 civs, a byte an advance for who found it first, a byte an advance for who knows it. It takes the place of the tables in the save's old part.
* **Loops to the new number**: scoring and choosing (`0x49c95d`, `0x49fd08`, `0x4a0ab4`), the research list (`0x4a218b`, `0x4a2363`), exchange and gifts in talks, huts, conquest, civil war, a new tribe's empty tables, the reports and lists, the depth in the tree. `0x49c820` answers no from the new number on.
* **What stays at 100, in ToTPP too**
  * a thief's search (`0x4a5f5a`, `0x4a5f96`): the start and the row are still taken modulo 100, only the count of steps is new. So only the first 100 can be stolen by chance, while the leader's group is asked for steps beyond them;
  * a new tribe is given advances 0 to 98 at most (`0x488cfd`);
  * slot 89 stays future technology, and the numbers the program itself asks for (Philosophy, Fusion Power, the wonders' and buildings' own) stay as they are.

## An unknown name in the rules

`0x490440` gives -3, and its five callers (`0x4130c6` advances, `0x4133e2` and `0x4134b2` improvements and wonders, `0x4135d7` and `0x4136c7` units) report it and go on. `0x49c820` answers **yes** for -3, for everybody but in the case of -2: such a prerequisite is met from the start. Ours refuses the whole scenario in the research scoring, and says no or never in five other places (`WorldState::knows`, `strategy_missions`, `native_ai/production/inputs`, `civ_pass`, `steal`; `ai_rest` has -3 already). What an unknown name does where a unit or a wonder ends will be run in the probe before it is built.

## Test pieces

None of the scenarios here has the row `NumberOfTechs` or a section `TECH`. Three have a 101st row of `@CIVILIZE` that nothing reads: The Lost Colony, and MGE's New World and X-COM. The Colonialism of the issue is the only one known, and its file is not here. Until it is: made-up rules with 101, 160 and 253 advances, and a made-up save with the section.

## What it needs in our own files

* **Nothing new in a checkpoint, a recording or an order.** They hold the scenario's mark and the inputs, and an advance is a plain number there already.
* Reading the section `TECH` of the original's saves. We write no such saves.
* The world's fingerprint keeps its bytes for games of 100; the further ones are mixed in only where there are more.
* **One correction, 17179869184 (2^34)**, asked by new games with more than 100 advances or with an unknown name. A game already begun with either goes on as it went.

## Slices, each with one gate

1. **Reading and showing**: the number, identifiers, names, groups, the section `TECH`, the world's tables (13 to 32 bytes a civ), the Civilopedia, lists, science report and MCP. The scenario opens and shows its advances.
2. **A person's research**, and what goes with it: choice, goal, cost, exchange, huts, conquest, theft, new tribes, civil war, events (`GiveTechnology`, `ReceivedTechnology`), future technology; and the unknown names, with the probe for the callers.
3. **The computers**: the scoring and its callers, production, talks, for `original-units-1`, and our own bots. Native vectors with the library's patches at 101, 160 and 253 advances; issue 974's error is gone here.
4. **Lua**: `civ.getTech`, `hasTech`, `giveTech`, `takeTech`, `enableTechGroup`, `numTechs`, the rows of `civ.cosmic`.
5. **Colonialism itself**, when its file is there: opened, played by a person's test and by both AIs.
