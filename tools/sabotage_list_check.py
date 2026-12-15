#!/usr/bin/env python3
"""Original human Spy's improvement list of Industrial Sabotage (#566): the part of the handler
0x4a67b2 that `tools/sabotage_check.py` stops at (the call 0x40cf20 at 0x4a69b4), executed from
the unpatched civ2.bak under Unicorn.

A human Spy with a target above 0 who answers the question 0x41f290 with 1 meets a menu: the
improvements the city has among ids 2..39 (0x43002e; ids from 36 up are never present), in order,
then the production (id 0). The pick ends the mission when it is the id 0x11 (a notice only); a
city with improvement 1, or a pick of 8, asks a yes/no box (0x40cf90: anything but yes ends the
mission); the escape pre-check 0x4a4bda then runs once, again for improvement 1 and again for
a pick of 8; the pick becomes the target (no production roll) and the effect and the escape
0x4a46c6 follow as for the random target.

Replaced callees: the steal and sabotage probes' stubs, the menu object (0x557b4b/0x40cf20/0x5590e8/
0x5590c4/0x559254/0x409580: the rows offered are recorded, the pick is the case's index into them),
the dialog helpers 0x40cdf0/0x40ce50/0x40ce70 and the notice 0x4a9a60. The yes/no box answers
from the case. The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sabotage_check as sb  # noqa: E402
import steal_tech_check as sc  # noqa: E402

LIST = 0x4A69B4
# The sabotage probe stops at the list: move that stop to an address the run never reaches.
sb.LIST_STOP = 0x10F100


class Original(sb.Original):
    FIRST_STOP = 4

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._enter, begin=LIST, end=LIST)
        for address in (0x40CDF0, 0x40CE50, 0x40CE70, 0x4A9A60):
            self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)

    def _enter(self, cpu, _address, _size, _):
        self.listed = True

    def call(self, routine, *args):
        self.listed, self.offered = False, []
        super().call(routine, *args)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address == 0x559254:
            def item(cpu, a, size, user):
                before = len(self.items)
                base(cpu, a, size, user)
                if self.listed and len(self.items) > before:
                    self.offered.append(self.items.pop())
            return item
        if address == 0x409580:
            def pick(cpu, a, size, user):
                base(cpu, a, size, user)
                if self.listed:
                    index = self.case["list_pick"]
                    cpu.reg_write(self.ax, self.offered[index % len(self.offered)]
                                  if self.offered else 0xFFFFFFFF)
            return pick
        if address == 0x40CF90:
            def box(cpu, a, size, user):
                base(cpu, a, size, user)
                cpu.reg_write(self.ax, self.case["danger"])
            return box
        return base


def random_case(rng, worlds):
    case = sb.random_case(rng, worlds)
    if rng.random() < 0.85:
        civ = case["civ"]
        case["human"] |= 1 << civ
        case["active"] = civ
        case["type"] = sc.SPY
        case["pick"] = 3
        case["specific"] = 1
        case["ask"] = 1
        # Improvements 1, 8 and 17 are the interesting ones.
        extra = bytearray(case["buildings"])
        for bit in (1, 8, 17):
            if rng.random() < 0.4:
                extra[bit // 8] |= 1 << (bit % 8)
        case["buildings"] = bytes(extra)
        case["shield_box"] = rng.choice((0, 1, rng.randint(1, 600)))
    case["list_pick"] = rng.randrange(1000)
    case["danger"] = rng.choice((0, 1, 1, 1))
    return case


def run_case(o, case, worlds):
    result = sb.run_case(o, case, worlds)
    result["listed"] = o.listed
    result["offered"] = list(o.offered)
    return result


def encode(case, result, worlds):
    line = sb.encode(case, result, worlds)
    head, tail = line.split(" -> ")
    offered = "+".join(str(t) for t in result["offered"]) or "-"
    return (f"{head} {case['list_pick']} {case['danger']} -> {tail} "
            f"{int(result['listed'])} {offered}")


HEADER = (
    sb.HEADER.replace("barb_option buildings", "barb_option buildings")
    .replace("shield_box ->", "shield_box list_pick(index into the menu) danger(yes/no box) ->")
    .replace("shield_box_after", "shield_box_after listed(0/1: the menu opened) "
             "offered(ids offered, 0 = production)")
)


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
    rng = random.Random(5664)
    worlds = [sc.make_world(rng) for _ in range(sc.WORLDS)]
    lines = [HEADER] + [sc.world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": a.count, "listed": 0, "lost_before_effect": 0, "effect": 0}
    for _ in range(a.count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        if result["listed"]:
            summary["listed"] += 1
            changed = (result["buildings"] != case["buildings"]
                       or result["shield_box"] != case["shield_box"])
            summary["effect"] += changed
            summary["lost_before_effect"] += any(
                c.startswith("incident:") for c in result["calls"])
        lines.append(encode(case, result, worlds))
    text = "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a67b2 (Industrial Sabotage), the human Spy's improvement list",
        "summary": summary, "declaration": " ".join(__doc__.split()),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
