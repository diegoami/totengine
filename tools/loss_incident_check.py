#!/usr/bin/env python3
"""Original loss incident 0x4a411a(civ, victim) (#566), the routine the Diplomat missions call
after a thief is lost, executed from the unpatched civ2.bak under Unicorn.

Verified here is the routine's opening: it returns at once when the victim's treaty word
toward the thief has bit 0x2000 (war, byte +1 bit 0x20) and, when that word has none of the
bits 0x0e, it raises the victim's attitude towards the thief by 20 (0x447160, clamped to
100) and returns. Any other context goes on to the questions, the treaty-break cascade 0x44af04
and the senate (not ported); the probe records which callees were reached (`calls`) so the
replay can check that the ported prefix never claims a context that goes on.

Run unchanged: 0x447160, 0x4546ae/0x4546dc, 0x566a30 and the routine's own tests. Replaced
callees (UI, network, cascades): 0x47a074, 0x40cef0, 0x40cfc0, 0x490851, 0x45711a, 0x40cf90,
0x454500, 0x4545d2, 0x44af04, 0x44729b, 0x448c78, 0x52588e and rand(), all recorded. The vectors
hold synthetic numbers only. The entry is started one byte in (the push of ebp is done by
hand) because the shared stub set hooks the routine's first instruction.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steal_tech_check as sc  # noqa: E402

ROUTINE, ATTITUDE = 0x4A411A, 0x5F68E8
RECORDED = (0x47A074, 0x40CEF0, 0x40CFC0, 0x490851, 0x45711A, 0x40CF90, 0x454500, 0x4545D2,
            0x44AF04, 0x44729B, 0x448C78, 0x52588E, 0x5B11D0)
WORDS = (0, 0, 0x02, 0x04, 0x08, 0x0C, 0x0E, 0x10, 0x80, 0x2000, 0x2002, 0x20000, 0x2000E, 0x110)


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in RECORDED:
            if address not in sc.CDECL:
                self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address,
                                  end=address)

    def run(self, civ, victim):
        self.items, self.greyed, self.calls, self.dispatched = [], [], [], []
        self.stopped, self.draws_used = None, 0
        # `push ebp` by hand: the stub set hooks the routine's first instruction.
        frame = struct.pack("<II", 0, sc.SENTINEL) + struct.pack("<ii", civ, victim)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.reg_write(self.bp, 0)
        self.cpu.emu_start(ROUTINE + 1, sc.SENTINEL, count=3_000_000)


def random_case(rng):
    civ, victim = rng.sample(range(1, 8), 2)
    return {"civ": civ, "victim": victim, "word": rng.choice(WORDS), "back": rng.choice(WORDS),
            "attitude": rng.choice((0, 10, 79, 80, 99, 100)), "draws": [rng.randrange(32768)],
            "human": rng.choice((0, 1 << civ, 1 << victim, 0xFF)), "answer": rng.choice((0, 1)),
            "net": rng.choice((0, 3)), "battle": rng.choice((0, 0, 0, 1)),
            "gov": rng.choice((0, 3, 4, 5, 6))}


def run_case(o, case):
    o.reset()
    civ, victim = case["civ"], case["victim"]
    o.w(sc.HUMAN_MASK, case["human"], "<B")
    o.w(sc.NET_MODE, case["net"], "<B")
    o.w(sc.BATTLE, case["battle"], "<h")
    o.w(sc.ACTIVE_CIV, civ, "<i")
    for a in range(8):
        for b in range(8):
            o.w(sc.TREATY + a * sc.CIV_STRIDE + 4 * b, 0, "<I")
            o.w(ATTITUDE + a * sc.CIV_STRIDE + b, 0, "<B")
    o.w(sc.TREATY + victim * sc.CIV_STRIDE + 4 * civ, case["word"], "<I")
    o.w(sc.TREATY + civ * sc.CIV_STRIDE + 4 * victim, case["back"], "<I")
    o.w(ATTITUDE + victim * sc.CIV_STRIDE + civ, case["attitude"], "<B")
    o.w(sc.CIVS + civ * sc.CIV_STRIDE + 0x15, case["gov"], "<B")
    o.case = case
    o.case.setdefault("pick", -1)
    o.run(civ, victim)
    return {
        "calls": list(o.calls), "word": o.r(sc.TREATY + victim * sc.CIV_STRIDE + 4 * civ, "<I"),
        "back": o.r(sc.TREATY + civ * sc.CIV_STRIDE + 4 * victim, "<I"),
        "attitude": o.r(ATTITUDE + victim * sc.CIV_STRIDE + civ, "<B"),
    }


def encode(case, result):
    calls = "+".join(result["calls"]).replace(" ", "_") or "-"
    return (f"{case['civ']} {case['victim']} {case['word']:x} {case['back']:x} "
            f"{case['attitude']} {case['human']} {case['net']} {case['battle']} {case['gov']} -> "
            f"{result['word']:x} {result['back']:x} {result['attitude']} {calls}")


HEADER = ("# civ victim word(victim>civ,hex) back(civ>victim,hex) attitude(victim towards civ) "
          "human net battle gov -> word back attitude calls(callees reached; empty = the routine "
          "ended in its opening)\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=1500)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(5666)
    lines, opening = [], 0
    for _ in range(a.count):
        case = random_case(rng)
        result = run_case(o, case)
        opening += not result["calls"]
        lines.append(encode(case, result))
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a411a (loss incident), its opening", "cases": a.count,
        "ended_in_opening": opening, "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
