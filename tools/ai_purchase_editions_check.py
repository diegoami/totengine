#!/usr/bin/env python3
"""The computer purchase phase in both originals: Test of Time 1.1 and MGE 5.4.0f (C06, #792).

Runs the contexts of tools/ai_purchase_check.py in civ2.bak and again in the same block of the MGE
civ2.exe (0x4ee5eb..0x4eeecf inside its city production routine). ToT has one improvement more, so
the items from its 36th on have a number one lower in MGE, and contexts that build ToT's 35th are
left out. A difference is a finding about the editions; the engine follows ToT.

The routine comes from the Cleanroom's C06; the block and every operand are read in its
disassembly. Nothing is launched and no file of either installation is written.

  CIVTOT_HOME=... CIVMGE_HOME=... python3 tools/ai_purchase_editions_check.py \\
      --out docs/evidence/ai-purchase-editions.json
"""

import argparse
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_purchase_check as buy  # noqa: E402
import pollution_editions_check as pair  # noqa: E402

MGE_RANGES = pair.RANGES + [(0x607760, 0x655C10, 0x20), (buy.ROWS, 0x6A657C, 4), (buy.SUPPORT, 0x6A6568, 4),
                            (buy.GROUP_MIN, 0x673AF8, 4), (buy.GROUP_MAX, 0x673AFC, 4)]
CITY_FIELDS = pair.CITY_FIELDS + ((0x1E, 0x1C, 2), (0x3B, 0x39, 1))
CIV_FIELDS = pair.CIV_FIELDS + ((10, 10, 4), (31, 31, 4), (0xE0, 0xE0, 62), (0x9D0 + buy.LANDMASS, 0x39A + buy.LANDMASS, 1))
MGE_IMPROVEMENT_COST, MGE_UNIT_COST, MGE_UNIT_ROLE = 0x64C48C, 0x64B1C8, 0x64B1CA


class Mge(buy.Original):
    notes, silent, waste, warming, skip, window = (pair.Mge.notes, pair.Mge.silent, pair.Mge.waste, pair.Mge.warming,
                                                   None, pair.Mge.window)
    entry = {"start": 0x4EE5EB, "end": 0x4EEECF, "notice": 0x4EEDFD}
    questions = (0x441B11, 0x4A75A6, 0x598D45)

    def __init__(self, binary):
        super().__init__(binary)
        self.cpu.mem_map(pair.NOWHERE & ~0xFFFF, 0x10000)

    def at(self, address):
        if address < 0x400000:
            return address
        for tot, mge, length in MGE_RANGES:
            if tot <= address < tot + length:
                return mge + address - tot
        for tot, stride, mge, size, count in ((buy.IMPROVEMENT_COST, 8, MGE_IMPROVEMENT_COST, 8, 67),
                                              (buy.UNIT_COST, 40, MGE_UNIT_COST, 20, 62), (buy.UNIT_ROLE, 40, MGE_UNIT_ROLE, 20, 62)):
            slot, offset = divmod(address - tot, stride)
            if 0 <= slot < count and offset == 0:
                return mge + size * slot
        for start, size, count, to, to_size, fields in (
                (buy.p.CITIES, 92, 64, pair.MGE_CITIES, pair.MGE_CITY_SIZE, CITY_FIELDS),
                (buy.p.CIVS, buy.p.CIV_SIZE, 8, pair.MGE_CIVS, pair.MGE_CIV_SIZE, CIV_FIELDS)):
            slot, offset = divmod(address - start, size)
            if 0 <= slot < count:
                for a, b, length in fields:
                    if a <= offset < a + length:
                        return to + to_size * slot + b + offset - a
        return pair.NOWHERE

    def put(self, address, data):
        if address < 0x400000:
            return super().put(address, data)
        for i, byte in enumerate(data):
            self.cpu.mem_write(self.at(address + i), bytes([byte]))

    def w(self, address, value, fmt="<i"):
        if address == buy.p.CITIES + 92 + 0x3B:  # the item, renumbered
            value += value <= -36
        super().w(address, value, fmt)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    data = pair.originals()
    tot, mge = buy.Original(data["tot"]), Mge(data["mge"])
    rng, rows, left_out = random.Random("C06 purchase"), [], 0
    for _ in range(buy.CASES):
        case = buy.a_case(rng)
        if case["item"] == -35 or case["item"] >= 62:  # items MGE does not have
            left_out += 1
            continue
        rows.append(pair.row("purchase", case, tot, mge, lambda o: buy.run_case(o, case)))
    out = pair.record("computer-purchase", "C06", data, {
        "tot": "0x4c821f..0x4c8b58 in 0x4c6208", "mge": "0x4ee5eb..0x4eeecf",
        "correspondence": "both disassemblies read side by side; the MGE production routine from the Cleanroom's appendix"},
        rows, sorted(rows[0]["tot"]), observation_boundary="the block's end",
        substitutions=["the production chooser, the spaceship and space-race tests: answered by the context, recorded",
                       "the ALMOSTWONDER notice: recorded"],
        bounds=f"synthetic state; {left_out} contexts with an item MGE lacks left out; MGE's improvement numbers from ToT's 36th on are one lower",
        engine_run="crates/engine/src/ai_purchase.rs, native_ai_purchase_vectors, on the ToT side")
    print(out["case"], out["classification"], json.dumps({k: out["comparisons"]["mge_vs_tot"][k] for k in ("compared", "differing", "fields_differing")}))
    if args.out:
        args.out.write_text(json.dumps(out, indent=1, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
