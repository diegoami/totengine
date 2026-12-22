#!/usr/bin/env python3
"""The unit AI's finishing block: `0x50ee31` from `0x51add9` to the epilogue `0x51b2ba` (#114).

Entered at `0x51add9` (the tail that the role blocks' `jmp 0x51add9` exits share) from a sentinel frame with the
unit `-0x168` and the locals `-0x144` and `-0x12c`; stops at the epilogue `0x51b2ba` (the answer is `-0xe8`, 0
unless the air exit `0x51b0c6` returns the frame's own value). The spend-all-movement `0x56cddc` is recorded
(`spend:unit`; the vector holds the movement allowance `0x568da2` it writes to `+0xa`); the stack counter `0x56b92f` runs natively.

What it does: a unit whose orders (`+0x11`) are none (`0xff`), `0x10`, 1 or 2 ends its turn: orders `0x10` set the
mission byte (`+0xe`) to `0x30`; a unit of domain 1 gets orders `0xff` and `+0xa` raised by the move unit
`0x5f5eb8` (and the block returns at once), any other spends its movement and then, without `-0x144` and with a
role other than 5, goes to orders 1 (2 when the flag word `+6` has bit `0x100`, `0xff` when `-0x12c` is set); a role
5 unit or one with `-0x144` set ends with orders `0xff`. Orders `0x0c` (also those set above) with the go-to at the
unit's own tile arrive: flag `0x80`, orders `0xff`, and a unit with `+0xa` set spends its movement unless it is a
role 2 unit whose stack holds no role 4 unit (`0x56b92f(unit, 4)`).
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
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x51ADD9
STOPS = {0x51B2BA: "51b2ba"}
MOVE_BYTE = 0x5F5EB8


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.4)), edge=0.3, slot0_rate=0.5)
    mover = case["units"][0]
    here = mover["at"]
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 0, 1, 2, 3))):
        rc.add_unit(case, rng.choice(tids), mover["owner"], here)
    if rng.random() < 0.3:
        # A role 2 mover with a role 4 mate (the arrival's `0x56b92f(unit, 4)` branch), or without one.
        case["roles"][mover["type"]] = 2
        mate = rc.add_unit(case, rng.choice([t for t in tids if t != mover["type"]]), mover["owner"], here)
        if mate is not None and rng.random() < 0.6:
            case["roles"][case["units"][-1]["type"]] = 4
    mover["spent"] = rng.choice((0, 0, 1, 2, 3, 6, 9, 20, 30))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0x10, 0x10, 1, 2, 2, 0x0C, 0x0C, 0x0C, 3, 0, 5))
    tiles = list(sea.tiles_on_map())
    case["goto"] = rng.choice((here, here, here, tuple(rng.choice(tiles)), (-1, -1), (here[0], here[1] ^ 1),
                               (here[0] ^ 1, here[1])))
    case["mission"] = rng.choice((0, 0, 0x33, 0x41))
    case["move_byte"] = rng.choice((1, 2, 3, 3, 4, 6, 255))
    case["domain"] = rng.choice((0, 1, 1, 2))
    case["flags6"] = rng.choice((0, 0, 0x100, 0x80, 0x180, 0x8000, 0x8100, 0x40, 0xFFFF))
    case["f144"] = rng.choice((0, 0, 0, 1, 5))
    case["f12c"] = rng.choice((0, 0, 1, 7))
    case["work"] = 0xFF
    mates = [u for u in case["units"][1:] if u["at"] == mover["at"]]
    if mates and rng.random() < 0.25 and all(u["slot"] != 0 for u in case["units"]):
        rc.move_to_low_slot(case, rng.choice(mates), 0)
    return case


def stack_roles(o, case):
    """The roles of the mover's stack, head first, from the original's links."""
    mover = case["units"][0]
    cur, seen = mover["slot"], set()
    while cur >= 0 and cur not in seen:
        seen.add(cur)
        p = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
        if p < 0 or p == cur:
            break
        cur = p
    roles, seen = [], set()
    while cur >= 0 and cur not in seen and len(seen) <= au.SLOTS:
        seen.add(cur)
        roles.append(o.r(au.TYPES + 40 * o.r(au.UNITS + 40 * cur + 8, "<B") + 0x12, "<B"))
        cur = o.r(au.UNITS + 40 * cur + 0x1C, "<h")
    return roles


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0A, mover["spent"], "<B")
    o.w(base + 0x06, case["flags6"], "<H")
    o.w(MOVE_BYTE, case["move_byte"], "<B")
    o.w(au.TYPES + 40 * mover["type"] + 9, case["domain"], "<B")
    role = o.r(au.TYPES + 40 * mover["type"] + 0x12, "<B")
    roles = stack_roles(o, case)
    # The unit's whole movement allowance `0x568da2(unit)`, the value `0x56cddc` writes into `+0xa`.
    allowance = o.call(0x568DA2, mover["slot"]) & 0xFF
    locals_ = {0x168: mover["slot"], 0x144: case["f144"], 0x12C: case["f12c"]}
    stop = o.run_part(locals_)
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},0x{o.r(base + 0x06, '<H'):x},"
             f"{o.r(base + 0x0A, '<B')}")
    line = " ".join(map(str, [
        f"{case['domain']},{role},{mover['at'][0]},{mover['at'][1]},{case['move_byte']},{case['f144']},{case['f12c']}",
        f"0x{case['orders']:x},0x{case['flags6']:x},{mover['spent']},{case['goto'][0]},{case['goto'][1]},0x{case['mission']:x}",
        f"{allowance}", "/".join(map(str, roles)), "->", stop, rc.enc_frame(o), after, "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5961)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-tail.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-tail-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_tail_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
