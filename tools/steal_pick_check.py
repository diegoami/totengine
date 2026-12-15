#!/usr/bin/env python3
"""Original technology pick 0x53b26b(thief, victim) for any thief (#566): the routine run from its
first instruction, a computer thief taking the candidate of the highest value (a later row wins a
tie; a value below -999 excludes the row) and a human choosing from the menu it fills. Callers: the
human Spy's list (tools/steal_list_check.py) and the conquest of a city (0x53e702 in 0x53c765).

Run unchanged: 0x49c820, 0x4a2111 and everything the steal probe runs. Replaced callees: the advance
value 0x49c95d (the case's value per advance: it is the research valuation of engine::ai_research,
verified by tools/ai_research_value_check.py), the menu object (the rows are recorded and the human's
pick is the case's index), the grant 0x49dedf, the notices 0x4a2510/0x4357ec/0x49fd08 and the
network message 0x4f0910 (recorded). The vectors hold synthetic numbers only.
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
import steal_list_check as sl  # noqa: E402
import steal_tech_check as sc  # noqa: E402

LIST = 0x53B26B
VALUES = (-2000, -999, -998, -500, 0, 5, 5, 40, 100)


class Original(sl.Original):
    def __init__(self, binary):
        super().__init__(binary)

    def _stub(self, address, pop):
        base = super()._stub(address, pop)
        if address == 0x49C95D:
            def value(cpu, a, size, user):
                tech = struct.unpack("<2i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 8))[1]
                base(cpu, a, size, user)
                cpu.reg_write(self.ax, self.case["values"][tech] & 0xFFFFFFFF)
            return value
        if address in (0x4A2510, 0x4357EC, 0x49FD08):
            def note(cpu, a, size, user):
                args = struct.unpack("<3i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 12))
                self.calls.append(f"{address:x}:" + ":".join(str(x) for x in args))
                base(cpu, a, size, user)
            return note
        return base


def random_case(rng, worlds):
    case = sc.random_case(rng, worlds)
    civ = case["civ"]
    case["human"] = (case["human"] | (1 << civ)) if rng.random() < 0.5 else case["human"] & ~(1 << civ)
    case["active"] = civ if rng.random() < 0.8 else rng.randint(0, 7)
    case["battle"] = rng.choice((0, 0, 0, 1))
    if rng.random() < 0.04:
        case["civ"], case["human"] = 0, case["human"] & ~1
    case["tech_pick"] = rng.randrange(1000)
    case["settings"] = rng.choice((0, 0x80))
    case["scenario"] = rng.choice((0, 0x10, 0x11))
    case["values"] = [rng.choice(VALUES) for _ in range(100)]
    return case


def run_case(o, case, worlds):
    sc.setup(o, case, worlds)
    o.w(sl.SETTINGS, case["settings"], "<H")
    o.w(sl.SCENARIO, case["scenario"], "<H")
    o.case = case
    o.call(LIST, case["civ"], case["owner"])
    return {"calls": list(o.calls), "offered": list(o.offered)}


def joined(values):
    return "+".join(str(v) for v in values) or "-"


def encode(case, result, worlds):
    line = sc.encode(case, {"items": [], "dispatched": [], "stopped": None, "draws": 0,
                            "treaty": 0, "back": 0, "spent": 0, "x": 0, "y": 0, "word": 0,
                            "flags": 0, "calls": []}, worlds)
    head = line.split(" -> ")[0]
    return (f"{head} {case['tech_pick']} {case['settings']:x} {case['scenario']:x} "
            f"{case['battle']} {joined(case['values'])} -> {joined(result['offered'])} "
            f"{joined(result['calls']).replace(' ', '_')}")


HEADER = (
    "# (the fields of tools/steal_tech_check.py, civ = thief, owner = victim) tech_pick settings(hex) "
    "scenario(hex) battle values(100) -> offered(human's rows) calls"
)


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(5664)
    worlds = [sc.make_world(rng) for _ in range(sc.WORLDS)]
    lines = [HEADER] + [sc.world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": a.count, "human": 0, "computer": 0, "granted": 0, "none": 0}
    for _ in range(a.count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        human = case["human"] >> case["civ"] & 1
        summary["human" if human else "computer"] += 1
        granted = any(c.startswith("grant:") for c in result["calls"])
        summary["granted"] += granted
        summary["none"] += not granted
        lines.append(encode(case, result, worlds))
    text = "\n".join(lines) + "\n"
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps({"source_sha256": hashlib.sha256(binary).hexdigest(),
                                        "routine": "0x53b26b", "summary": summary,
                                        "declaration": " ".join(__doc__.split()),
                                        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()},
                                       indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
