#!/usr/bin/env python3
"""The unit AI's sea-domain stack pass: `0x50ee31` from `0x5125a8` to the role
dispatch `0x5127c8` (exits `0x515af3`, `0x5127d5` and `0x514344`) (#114).

The probe class of part B: the unit AI is entered at `0x5125a8` from a sentinel
frame with the locals this pass reads (the domain `-0x144`, the unit `-0x168`,
its owner `-0x180`, its tile `-0xd0`/`-0xe4`, the own nearest city `-0x3c`,
the requested garrison `-0x11c`, the own-city distance `-0x38`, the landmass
counter `-0xf4` and the effective role `-0xe0`), stopping at `0x515af3` (not a
sea unit), `0x5127d5` (role 4) or `0x514344` (other roles). The plan-slot
consumer `0x4792e5` is stubbed and its calls recorded; every other callee (the
stack walkers `0x56909a`/`0x568fdf`) runs natively.

What it does: a domain-2 unit walks its same-owner stack from the head; only
land types (`+9 == 0`) are processed. A land stack mate with orders `2` counts
as assigned when the unit stands in its own city (`-0x38 == 0`); once the
assigned count passes the request `-0x11c` and the counter `-0xf4 == 4` or
nothing has been cleared yet, its orders become `0xff`, its role bit joins the
mask `-8` and the cleared count `-0x30` rises. Any other land mate of role 1
while the assigned count is below the request takes orders `1`; every other
land mate is cleared to `0xff`, with the same role-bit/count update. The unit
slot is restored (`-0x168 = -0x94`), a role-2 unit asks the plan consumer
`0x4792e5(me, 2, x, y, 0)` and `0x4792e5(me, 0x12, x, y, 0)`, and the role
dispatch follows (`-0xe0 == 4` to `0x5127d5`, else `0x514344`).
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x5125A8
PLAN = 0x4792E5
STOPS = {
    0x515AF3: "515af3",
    0x5127D5: "5127d5",
    0x514344: "514344",
}


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        self.plan_calls = []
        self.cpu.hook_add(UC_HOOK_CODE, self._plan, begin=PLAN, end=PLAN)

    def _plan(self, cpu, _address, _size, _):
        values = [self._arg(cpu, n) for n in range(1, 6)]
        self.plan_calls.append(":".join(map(str, values)))
        self._return(cpu, 0)

    def run_part(self, locals_):
        self.plan_calls = []
        return super().run_part(locals_)


def add_unit(case, typ, owner, at, rng):
    if len(case["units"]) >= 14:
        return None
    slot = next(s for s in range(2, au.SLOTS) if s not in {u["slot"] for u in case["units"]})
    unit = {"type": typ, "owner": owner, "at": at, "orders": 0xFF,
            "spent": 0, "counter": 0, "damage": 0, "veteran": 0, "slot": slot}
    case["units"].append(unit)
    case["placement"].append(slot)
    return unit


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    me = mover["owner"]
    case["slot0"] = 0
    origin = mover["at"]
    case["cities"] = []
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    tids = sorted(au.UNIT_TYPES)
    # Same-owner stack mates and, sometimes, a foreign unit on the same tile.
    for _ in range(rng.choice((0, 1, 1, 2, 3, 4))):
        add_unit(case, rng.choice(tids), me, origin, rng)
    if rng.random() < 0.25:
        other = rng.choice([c for c in range(8) if c != me])
        add_unit(case, rng.choice(tids), other, origin, rng)
    for u in case["units"]:
        u["type"] = rng.choice(tids)
        u["orders"] = rng.choice((0xFF, 0xFF, 2, 2, 2, 1, 3, 0xC, 0, 5))
    case["types"] = {}
    for typ in tids:
        dom = rng.choice((0, 0, 0, 1, 2))
        role = rng.choice((0, 1, 1, 1, 2, 4, 5, 9))
        case["types"][typ] = (dom, role)
    case["domain"] = rng.choice((2, 2, 2, 2, 0, 1))
    case["role"] = rng.choice((2, 2, 2, 4, 4, 1, 0, 5))
    case["own_slot"] = rng.choice((-1, 0, 1, 3, 5))
    case["requested"] = rng.choice((-1, 0, 0, 1, 1, 2, 3, 4, 5, 8))
    case["own_distance"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["counter"] = rng.choice((0, 0, 4, 4, 5, 7))
    low.low_unit(rng, case, case["units"], 0.35)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for typ, (dom, role) in case["types"].items():
        tb = au.TYPES + 40 * typ
        o.w(tb + 9, dom, "<B")
        o.w(tb + 0x12, role, "<b")
    for u in case["units"]:
        o.w(au.UNITS + 40 * u["slot"] + 0x11, u["orders"], "<B")
    locals_ = {
        0x144: case["domain"], 0x168: mover["slot"], 0x3C: case["own_slot"],
        0x11C: case["requested"], 0x38: case["own_distance"],
        0xF4: case["counter"], 0xE0: case["role"],
        0xD0: mover["at"][0], 0xE4: mover["at"][1], 0x180: me,
    }
    stop = o.run_part(locals_)
    positions = {}
    for u in case["units"]:
        cur = u["slot"]
        seen = set()
        while cur >= 0 and cur not in seen and len(seen) <= au.SLOTS:
            seen.add(cur)
            p = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            if p < 0 or p == cur:
                break
            cur = p
        pos = 0
        cur = cur
        seen = set()
        while cur >= 0 and cur not in seen and pos <= au.SLOTS:
            seen.add(cur)
            if cur == u["slot"]:
                break
            cur = o.r(au.UNITS + 40 * cur + 0x1C, "<h")
            pos += 1
        positions[u["slot"]] = min(pos, au.SLOTS)
    types = ua.j(f"{typ},{dom},{role}"
                 for typ, (dom, role) in sorted(case["types"].items()))
    units = ua.j(
        f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},"
        f"{positions[u['slot']]},0x{u['orders']:x}" for u in case["units"])
    after = ua.j(
        f"{u['slot']}:{o.r(au.UNITS + 40 * u['slot'] + 0x11, '<B'):x}"
        for u in sorted(case["units"], key=lambda x: x["slot"]))
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    calls = "+".join(o.plan_calls) if o.plan_calls else "-"
    line = " ".join(map(str, [
        f"{case['domain']},{case['role']},{case['own_slot']},{case['requested']},"
        f"{case['own_distance']},{case['counter']}",
        types, units, "->", stop, frame, after, calls]))
    return line, (stop, o.plan_calls)


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5845)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-stack.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-stack-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        low.tally(slot0, case)
        line, (stop, _calls) = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ferry_stack_check.py",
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
