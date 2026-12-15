#!/usr/bin/env python3
"""Original treaty-break consequences 0x44af04(who, whom, third) (#566), the routine the loss
incident, MAKEAGGRESSION, the battle and the Pillage/Paradrop callers run when a treaty is
broken, executed from the unpatched civ2.bak under Unicorn.

Run unchanged: the attitude changer 0x447160 (with 0x4546ae/0x4546dc/0x566a30) and the treaty
setter 0x4545d2. Replaced callees: the wonder test 0x444a61 (the case's answer for wonder 0x14)
and the two cascades 0x454cc7(who, whom) and 0x44ab7d(whom, who) (UI, allies; recorded with their
arguments, not run). The vectors hold synthetic numbers only.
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

ROUTINE, ATTITUDE, COUNTER, REPUTATION = 0x44AF04, 0x5F68E8, 0x5F68F0, 0x5F68C6
STAMP, RANK, CITIES, TURN, DIFFICULTY = 0x5F7380, 0x607772, 0x5F6910, 0x607648, 0x607658
FOLLOWED = {0x454CC7: 2, 0x44AB7D: 2}
WORDS = (0, 0, 0x2, 0x4, 0x6, 0x8, 0xC, 0x10, 0x80, 0x2000, 0x2006, 0xE, 0x1A, 0x20008, 0x40000)


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in FOLLOWED:
            self.cpu.hook_add(UC_HOOK_CODE, self._follow(address), begin=address, end=address)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address != 0x444A61:
            return base

        def hook(cpu, a, size, user):
            wonder = struct.unpack("<2i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 8))[1]
            base(cpu, a, size, user)  # pops the arguments and returns
            if wonder == 0x14:
                cpu.reg_write(self.ax, self.case["wonder"])
        return hook

    def _follow(self, address):
        count = FOLLOWED[address]

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack(f"<{count}i", cpu.mem_read(esp + 4, 4 * count))
            self.calls.append(f"{address:x}:" + ":".join(str(a) for a in args))
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.ax, 0)
            cpu.reg_write(self.sp, esp + 4)
            cpu.reg_write(self.ip, ret)
        return hook


def random_case(rng):
    who, whom = rng.sample(range(1, 8), 2)
    third = rng.choice((-1, -1, rng.randrange(0, 8), rng.randrange(1, 8), whom, who))
    return {"who": who, "whom": whom, "third": third, "word": rng.choice(WORDS),
            "back": rng.choice(WORDS), "human": rng.choice((0, 1 << who, 1 << who, 0xFF)),
            "difficulty": rng.choice((0, 1, 2, 3)), "wonder": rng.choice((0, 1)),
            "rank": rng.choice((0, 3, 7, 7)), "cities": rng.choice((0, 3, 4, 5, 9, 30)),
            "turn": rng.randrange(1, 500), "reputation": rng.choice((0, 1, 5, 200, 255)),
            "attitude": rng.choice((0, 10, 24, 25, 50, 99, 100)),
            "counters": [rng.choice((0, 1, 5, 255)), rng.choice((0, 1, 5, 255))],
            "draws": [1], "pick": -1, "marco": 0, "manhattan": -1}


def run_case(o, case):
    o.reset()
    who, whom, third = case["who"], case["whom"], case["third"]
    o.case = case
    o.w(sc.HUMAN_MASK, case["human"], "<B")
    o.w(DIFFICULTY, case["difficulty"], "<B")
    o.w(TURN, case["turn"], "<h")
    for a in range(8):
        for b in range(8):
            o.w(sc.TREATY + a * sc.CIV_STRIDE + 4 * b, 0, "<I")
            o.w(ATTITUDE + a * sc.CIV_STRIDE + b, 0, "<B")
            o.w(COUNTER + a * sc.CIV_STRIDE + b, 0, "<B")
            o.w(STAMP + a * sc.CIV_STRIDE + 2 * b, 0, "<H")
    o.w(sc.TREATY + who * sc.CIV_STRIDE + 4 * whom, case["word"], "<I")
    o.w(sc.TREATY + whom * sc.CIV_STRIDE + 4 * who, case["back"], "<I")
    o.w(RANK + who, case["rank"], "<B")
    o.w(CITIES + who * sc.CIV_STRIDE, case["cities"], "<h")
    o.w(REPUTATION + who * sc.CIV_STRIDE, case["reputation"], "<B")
    if third >= 0:
        o.w(ATTITUDE + third * sc.CIV_STRIDE + who, case["attitude"], "<B")
    o.w(COUNTER + who * sc.CIV_STRIDE + whom, case["counters"][1], "<B")
    if third >= 0:
        o.w(COUNTER + third * sc.CIV_STRIDE + who, case["counters"][0], "<B")
    o.call(ROUTINE, who, whom, third)
    t = max(third, 0)
    return {
        "calls": list(o.calls),
        "word": o.r(sc.TREATY + who * sc.CIV_STRIDE + 4 * whom, "<I"),
        "back": o.r(sc.TREATY + whom * sc.CIV_STRIDE + 4 * who, "<I"),
        "attitude": o.r(ATTITUDE + t * sc.CIV_STRIDE + who, "<B"),
        "counter_third": o.r(COUNTER + t * sc.CIV_STRIDE + who, "<B"),
        "counter_pair": o.r(COUNTER + who * sc.CIV_STRIDE + whom, "<B"),
        "reputation": o.r(REPUTATION + who * sc.CIV_STRIDE, "<B"),
        "stamp": o.r(STAMP + who * sc.CIV_STRIDE + 2 * whom, "<H"),
    }


def encode(case, r):
    calls = "+".join(r["calls"]) or "-"
    return (f"{case['who']} {case['whom']} {case['third']} {case['word']:x} {case['back']:x} "
            f"{case['human']:x} {case['difficulty']} {case['wonder']} {case['rank']} "
            f"{case['cities']} {case['turn']} {case['reputation']} {case['attitude']} "
            f"{case['counters'][0]},{case['counters'][1]} -> {r['word']:x} {r['back']:x} "
            f"{r['attitude']} {r['counter_third']},{r['counter_pair']} {r['reputation']} "
            f"{r['stamp']} {calls}")


HEADER = ("# who whom third word(who>whom,hex) back(whom>who,hex) human(hex) difficulty wonder(0x14 "
          "of who) rank(0x607772+who) cities(who) turn reputation(who) attitude(third towards "
          "who) counters(third>who,who>whom) -> word back attitude counters reputation "
          "stamp(who>whom) calls(cascades not run, in order)\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(44904)
    lines = []
    for _ in range(a.count):
        case = random_case(rng)
        lines.append(encode(case, run_case(o, case)))
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x44af04 (treaty-break consequences)", "cases": a.count,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
