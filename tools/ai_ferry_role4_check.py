#!/usr/bin/env python3
"""The unit AI's role-4 prelude: `0x50ee31` from `0x5127d5` to the port search
entry `0x512950` or its skip exit `0x513464` (#114).

The probe class of part B: the unit AI is entered at `0x5127d5` from a
sentinel frame with the locals this prelude reads (the nearest city's distance
`-0x178`, the unit `-0x168`, the sea stack pass's mask `-8` and cleared count
`-0x30`, the part-B hold flag `-0x1c`, the unit's tile `-0xd0`/`-0xe4` and
owner `-0x180`), stopping at `0x513464` (skip the ferry search) or `0x512950`
(the ferry port search's entry). Nothing is stubbed: the type's hold byte and
the unit's `+0xf`/`+0x11` record bytes are read directly.

What it does: at nearest city distance 0 a negative record byte `+0xf`
(`0x607c67`) becomes `turn & 7`. `-0xa4` is 1 when the mask `-8` with bit
`0x80` cleared equals `0x20` and the type's hold byte exceeds the cleared
count `-0x30`; `-0xc8` is 1 when the exact mask is `0x20` and the unit's
orders byte is not `0x0c`; `-0xc0` starts at `-0x1c == 0`. A nonzero `-0x1c`
leaves at `0x513464`. Otherwise `-0x190` is 1 when the nearest city is not at
distance 0 and `-0xc8` is clear, else the hold byte capped at 3; when
`-0x190` exceeds the cleared count or `-0xa4` is set, `-0xc0 = -0xa4` and the
block continues at `0x512950`, else it leaves at `0x513464`.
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
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402

ENTRY = 0x5127D5
STOPS = {
    0x513464: "513464",
    0x512950: "512950",
}
TURN = 0x607648


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = STOPS


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["cities"] = []
    mover["type"] = rng.choice(sorted(au.UNIT_TYPES))
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    tids = sorted(au.UNIT_TYPES)
    case["types"] = {typ: rng.choice((0, 0, 1, 2, 3, 3, 4, 8)) for typ in tids}
    mover["work"] = rng.choice((0, 0, 1, 3, 7, 0x7F, 0x80, 0xFE, 0xFF))
    mover["orders"] = rng.choice((0xC, 0xC, 0xFF, 3, 1, 2, 0, 0x46))
    case["turn"] = rng.choice((0, 1, 7, 8, 16, 31, 37, 40))
    case["nearest_dist"] = rng.choice((0, 0, 0, 1, 2, 5, 9))
    case["mask"] = rng.choice((0, 0x20, 0x20, 0x20, 0xA0, 0x21, 0x28, 0x80,
                               0x120, 0x220, 0x100, 0xA1))
    case["cleared"] = rng.choice((0, 0, 1, 2, 3, 4, 5))
    case["hold_flag"] = rng.choice((0, 0, 0, 1))
    low.low_unit(rng, case, case["units"], 0.25)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for typ, hold in case["types"].items():
        o.w(au.TYPES + 40 * typ + 0x11, hold, "<b")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0F, mover["work"], "<B")
    o.w(base + 0x11, mover["orders"], "<B")
    o.w(TURN, case["turn"], "<h")
    locals_ = {
        0x178: case["nearest_dist"], 0x168: mover["slot"], 0x8: case["mask"],
        0x30: case["cleared"], 0x1C: case["hold_flag"],
        0xD0: mover["at"][0], 0xE4: mover["at"][1], 0x180: me,
    }
    stop = o.run_part(locals_)
    types = ua.j(f"{typ},{hold}" for typ, hold in sorted(case["types"].items()))
    unit = (f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]},"
            f"0x{mover['work']:x},0x{mover['orders']:x}")
    after = f"0x{o.r(base + 0x0F, '<B'):x},0x{o.r(base + 0x11, '<B'):x}"
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['nearest_dist']},{case['mask']},{case['cleared']},"
        f"{case['hold_flag']},{case['turn']}",
        types, unit, "->", stop, frame, after]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5855)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-role4.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-role4-vectors.txt"))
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
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ferry_role4_check.py",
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
