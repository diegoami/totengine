#!/usr/bin/env python3
"""The unit AI's dispatcher: the routine `0x51b2bf`, called for one unit by the caller loop `0x51b414` (#114).

The routine runs whole (`Original.call`), from the active-unit word `0x60764e`. The view refresh `0x46d7ed`, the unit AI `0x50ee31` (the case's answer), the role-2
test `0x56af1f(x, y, civ)` (the case's answer) and the job test `0x4a399a(unit)` (the case's answer) are recorded (`view`, `ai`, `site:x:y:civ`, `job:unit`); the spend-all-movement
`0x56cddc` is the harness's recorded call (`spend:unit`) and the moves left `0x568f99` run natively.

What it does: a unit with movement spent (`+0xa` set) on go-to orders (`0x0c`) whose type holds nothing (`+0x11` clear) skips the AI unless it is a role 2 unit whose tile the
role-2 test accepts; any other unit runs the unit AI. A unit the AI left with moves (answer 0, moves left nonzero) or not handled at all, and a unit sent past the AI, is
finished: when the job test says it has none its movement is spent.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_common as rc  # noqa: E402
from ai_ring_gate_check import tally  # noqa: E402
import air_units_check as au  # noqa: E402

ENTRY = 0x51B2BF
VIEW, AI, SITE, JOB = 0x46D7ED, 0x50EE31, 0x56AF1F, 0x4A399A


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = {}

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address, hook in ((VIEW, self._view), (AI, self._ai), (SITE, self._site), (JOB, self._job)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)

    def _view(self, cpu, _address, _size, _):
        self.log.append("view")
        self._return(cpu, 0)

    def _ai(self, cpu, _address, _size, _):
        self.log.append("ai")
        self._return(cpu, self.ai_answer)

    def _site(self, cpu, _address, _size, _):
        self.log.append(f"site:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}:{self._arg(cpu, 3)}")
        self._return(cpu, self.site_answer)

    def _job(self, cpu, _address, _size, _):
        self.log.append(f"job:{self._arg(cpu, 1)}")
        self._return(cpu, self.job_answer)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=0.3, edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    case["spent"] = rng.choice((0, 0, 1, 3, 9))
    case["orders"] = mover["orders"] = rng.choice((0x0C, 0x0C, 0xFF, 3, 1))
    case["hold"] = rng.choice((0, 0, 0, 4))
    case["role"] = rng.choice((2, 2, 0, 1, 5))
    case["ai_answer"] = rng.choice((0, 1, 0, 2))
    case["site_answer"] = rng.choice((0, 1, 5))
    case["job_answer"] = rng.choice((0, 1, 7))
    case["work"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    base = au.UNITS + 40 * mover["slot"]
    mt = au.TYPES + 40 * mover["type"]
    o.w(base + 0x0A, case["spent"], "<B")
    o.w(mt + 0x11, case["hold"], "<B")
    o.w(mt + 0x12, case["role"], "<B")
    o.w(0x60764E, mover["slot"], "<h")
    o.ai_answer, o.site_answer, o.job_answer = case["ai_answer"], case["site_answer"], case["job_answer"]
    moves = o.call(0x568F99, mover["slot"])
    o.log = []
    o.call(ENTRY)
    mover_spent_after = o.r(base + 0x0A, "<B")
    allowance = o.call(0x568DA2, mover["slot"]) & 0xFF
    line = " ".join(map(str, [
        f"{mover['slot']},{mover['at'][0]},{mover['at'][1]},{mover['owner']},{case['spent']},0x{case['orders']:x},{case['hold']},"
        f"{case['role']},{case['ai_answer']},{case['site_answer']},{case['job_answer']},{allowance},{moves}", "->",
        f"{mover_spent_after}", "+".join(o.log) or "-"]))
    return line, "done"


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5987)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-dispatch.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-dispatch-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        tally(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_dispatch_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "slot0": dict(sorted(slot0.items())),
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
