# Comparing four sources: MGE, ToT, OpenCiv2 and ToTEngine

Issue [#792](https://github.com/diegoami/totengine/issues/792) (D3), with
[#778](https://github.com/diegoami/totengine/issues/778) (C2) and
[#779](https://github.com/diegoami/totengine/issues/779) (C3). A method note plus
one finished experiment; it changes no rule.

## Sources and what each can show

| Source | What it is | What an observation of it shows |
| --- | --- | --- |
| A. Original MGE | `civ2.exe` of the installation (5.4.0f, Patch 3) | What MGE does |
| B. Original ToT | `civ2.bak` (1.1), by native probe or observation | What ToT does |
| C. OpenCiv2 | The Cleanroom's specification and implementation; the reconstruction separately | What a third party wrote the rule to be, and what their program does |
| D. ToTEngine | The Rust engine | What we implemented |
| ToTPP runtime | `civ2.exe` of the ToT installation under the oracle rig | What the patched game does; always a separate row |

A result is labelled with its source and its category: specification text,
implementation reading, original observation, native probe, or engine run.

## Rules of the comparison

1. **Agreement between C and D proves nothing about the original.** Both are modern implementations; only A or B can show original behaviour.
2. **A difference between A and B is a finding, not a bug.** ToT and MGE are different programs. The ToT engine follows ToT.
3. **No raw address comparison without correspondence.** Establish it first: a file-hash comparison of companion files and an instruction-boundary check of cited addresses (`tools/openciv2_reference.py --check-mge`). Inside one build, derive addresses from the bytes.
4. **No assumed compatibility of saves or random state.** Compare at behavioural boundaries, never by replaying one edition's file in the other.
5. **A missing observation is unknown, never inferred** from a name, an offset or an identical seed.
6. **A mismatch is not fixed until its cause is known.** Record the first difference and stop.

## Where to compare

A behavioural boundary with a small input and a readable output: a city's
production before and after a switch; food processing at a turn transition; an
AI choice among controlled candidates; a move's cost on controlled terrain; a
battle with fixed random draws; an event consumed once.

The minimum common state for the city cases is what the native routines
themselves take: the difficulty byte, the snapshot of the city's current
category and shield stock, the penalty percent, and the requested item. No
larger abstraction is needed for the first experiment, and none should be built
before a second case asks for it.

## First experiment: shields after a production switch (C06)

`tools/edition_switch_check.py` runs the three native routines behind the rule in
A and B under Unicorn, with every operand address read from each executable's
own bytes. C and D are evaluated as formulas from their text, not run.

```sh
CIVTOT_HOME=... CIVMGE_HOME=... python3 tools/edition_switch_check.py
python3 tools/edition_switch_check.py --check docs/evidence/editions/production-switch.json
```

Record: [production-switch.json](evidence/editions/production-switch.json).

| Case (difficulty above Chieftain, penalty 50 % unless stated) | A: MGE | B: ToT | C: C06 | D: engine |
| --- | --- | --- | --- | --- |
| 101 shields, unit to improvement | 51 | 51 | 51 | 51 |
| Same category | 101 | 101 | 101 | 101 |
| Stock −1, category change | −32768 | −32768 | −32768 | −32768 |
| Penalty 100, then 150 | 0, −50 | 0, −50 | 0, −50 | 0, −50 |
| Stock 40000 and 65535 | 20000, 32768 | 20000, 32768 | 20000, 32768 | outside the engine's 16-bit input |
| Item −35 after an ordinary improvement | **51** | **101** | 51 | 101 |

Findings, by category:

- **Native probe, both originals.** Fourteen switch cases: the run equals the
  reading of the instructions in both, and the snapshot routine copies the city's
  current item and its sign-extended 16-bit shield word.
- **Static.** The category routine is 58 bytes in each and differs in one byte,
  the comparison value: ordinary improvements are items −35…−1 in ToT and
  −34…−1 in MGE. The switch routine (106 bytes) differs in 21 bytes, all
  addresses. The snapshot routine has the same logic over a different record:
  92 bytes per city in ToT, 88 in MGE.
- **First difference between the editions:** the 35th improvement. ToT groups it
  with wonders for the switch penalty; MGE treats it as an ordinary improvement.
  C06's "ordinary improvements through the 34th identity" is right for MGE.
- **C and D.** The Cleanroom's formula and the engine's expression are the same
  arithmetic as both originals, including the unsigned low word. The engine
  carries ToT's boundary, as a ToT engine should.

**What this does not show:** that either game's city window behaves this way in
play (the routines were run with supplied state, not observed through the UI);
anything about the ToTPP runtime; any other rule. The identity of the 35th
improvement in each edition's rules is not yet looked up.

## Next cases, in order

1. The same rule observed through the ToT oracle rig (ToTPP row) and, when a
   quiet machine is available, the MGE game: the UI path around the routine.
2. An AI production choice with controlled candidates (A02), the Cleanroom's
   other starting case for #778.
3. An event consumed once (S02), on the existing FallRome fixture.
