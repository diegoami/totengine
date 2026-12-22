#!/usr/bin/env python3
"""The unit AI's ferry entry prelude: `0x50ee31` from `0x513464` to the ring
search entry `0x5135f7` or the next entry `0x514344` (#114).

The probe class of part B: the unit AI is entered at `0x513464` from a sentinel
frame with the locals this block reads (the own-city distance `-0x38`, the unit
`-0x168`, the `-0xc0` flag, the nearest city distance `-0x178`, the `-0x90`
flag, the part-B hold flag `-0x1c` and the unit landmass `-0xfc`), stopping at
`0x5135f7` or `0x514344`. Nothing is stubbed: the stack walkers, `0x569c88`
(stack head reorder), `0x42fe9b`, and the `0x4358f8` water test run natively.

What it does: a unit in its own nearest city (`-0x38 == 0`) walks its stack and
on the first role-5 unit calls `0x569c88(unit, 1)` (moving it to the stack
head) and stops the walk; the last walked slot stays in `-0xc8` (`-1` at the
end). A nonzero `-0xc0` is cleared when the unit's mission byte `+0xe` is
`0x41`, its orders byte `+0x11` is `0x0c`, the nearest city distance is not 0,
the city at its destination words `+0x14`/`+0x16` (`0x42fe9b`) has flags
`0x80`, the city touches the unit's water body (`0x4358f8(city, -0xfc)`), and
`turn & 0xf != 0`. The block continues at `0x5135f7` when `-0xc0`, `-0x90` or
`-0x1c` is nonzero, else leaves at `0x514344`.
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
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402

ENTRY = 0x513464
STOPS = {
    0x5135F7: "5135f7",
    0x514344: "514344",
}
TURN = 0x607648


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = STOPS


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
    tiles = list(sea.tiles_on_map())
    n = rng.choice((1, 1, 2, 2, 3))
    spots = rng.sample(tiles, n)
    case["cities"] = [
        {"at": t, "owner": rng.randrange(1, 8), "airport": False, "lifted": False,
         "flags": rng.choice((0, 0x80, 0x80, 0x180, 0x700, 0xA0))}
        for t in spots
    ]
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 1, 1, 2, 3))):
        add_unit(case, rng.choice(tids), me, origin, rng)
    if rng.random() < 0.15:
        add_unit(case, rng.choice(tids), rng.choice([c for c in range(8) if c != me]), origin, rng)
    for u in case["units"]:
        u["type"] = rng.choice(tids)
        u["orders"] = rng.choice((0xC, 0xC, 0xFF, 3, 1, 0))
    case["types"] = {}
    for typ in tids:
        dom = rng.choice((0, 0, 0, 2))
        role = rng.choice((0, 1, 4, 5, 5, 7, 9))
        case["types"][typ] = (dom, role)
    for u in case["units"][1:]:
        if u["at"] == origin and rng.random() < 0.45:
            dom, _ = case["types"][u["type"]]
            case["types"][u["type"]] = (dom, 5)
    if rng.random() < 0.15:
        dom, _ = case["types"][mover["type"]]
        case["types"][mover["type"]] = (dom, 5)
    if rng.random() < 0.1:
        dest = (-1, -1)
    elif rng.random() < 0.45:
        dest = rng.choice(spots)
    elif rng.random() < 0.2:
        dest = origin
    else:
        dest = rng.choice(tiles)
    case["dest"] = dest
    case["own_distance"] = rng.choice((0, 0, 0, 0, 1, 2, 5))
    case["flag_c0"] = rng.choice((1, 1, 1, 0))
    case["flag90"] = rng.choice((0, 0, 0, 1))
    case["hold_flag"] = rng.choice((0, 0, 0, 1))
    case["nearest_dist"] = rng.choice((0, 0, 1, 2, 5))
    case["landmass"] = rng.choice((1, 2, 3, 4, 5, 0xFF))
    case["mission"] = rng.choice((0x41, 0x41, 0x41, 0x40, 0x42, 0x55))
    case["orders"] = rng.choice((0xC, 0xC, 0xC, 0xFF, 3, 1))
    mover["orders"] = case["orders"]
    case["turn"] = rng.choice((1, 7, 8, 15, 16, 31, 37, 40))
    # Force the mission/orders gates sometimes when the city destination is set.
    if dest != (-1, -1) and rng.random() < 0.5:
        case["mission"] = 0x41
        case["orders"] = 0xC
        mover["orders"] = 0xC
        case["nearest_dist"] = rng.choice((1, 2, 5))
    # A targeted context for the -0xc0 clearing: destination is a port city
    # with flag 0x80 beside ocean of body 2, mission 0x41, orders 0x0c, a
    # nonzero nearest distance and turn & 0xf != 0.
    off_origin = [t for t in spots if t != origin]
    if rng.random() < 0.2 and off_origin:
        dest = rng.choice(off_origin)
        case["dest"] = dest
        for c in case["cities"]:
            if c["at"] == dest:
                c["flags"] |= 0x80
        around = [t for t in ap.near(rng, dest, 1) if t != dest]
        if around:
            case["terrain"][rng.choice(around)] = au.OCEAN
        case["landmass"] = 2
        case["mission"] = 0x41
        case["orders"] = 0xC
        mover["orders"] = 0xC
        case["nearest_dist"] = rng.choice((1, 2, 5))
        case["flag_c0"] = 1
        case["turn"] = rng.choice((1, 7, 15, 31))
        case["own_distance"] = rng.choice((0, 0, 1))
    low.low_unit(rng, case, case["units"], 0.35)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    dx, dy = case["dest"]
    base = au.UNITS + 40 * mover["slot"]
    for typ, (dom, role) in case["types"].items():
        tb = au.TYPES + 40 * typ
        o.w(tb + 9, dom, "<B")
        o.w(tb + 0x12, role, "<b")
    for u in case["units"]:
        o.w(au.UNITS + 40 * u["slot"] + 0x11, u["orders"], "<B")
    o.w(base + 0x0E, case["mission"], "<B")
    o.w(base + 0x11, case["orders"], "<B")
    o.w(base + 0x14, dx, "<h")
    o.w(base + 0x16, dy, "<h")
    for i, c in enumerate(case["cities"]):
        o.w(sea.CITIES + 92 * (1 + i) + 6, c["flags"], "<I")
    o.w(TURN, case["turn"], "<h")
    def stack_positions():
        out = {}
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
            out[u["slot"]] = min(pos, au.SLOTS)
        return out

    positions_before = stack_positions()
    locals_ = {
        0x38: case["own_distance"], 0x168: mover["slot"], 0xC0: case["flag_c0"],
        0x178: case["nearest_dist"], 0x90: case["flag90"], 0x1C: case["hold_flag"],
        0xFC: case["landmass"],
    }
    stop = o.run_part(locals_)
    positions = stack_positions()
    types = ua.j(f"{typ},{dom},{role}"
                 for typ, (dom, role) in sorted(case["types"].items()))
    cities = ua.j(f"{c['at'][0]},{c['at'][1]},{c['owner']},0x{c['flags']:x}"
                  for c in case["cities"])
    units = ua.j(
        f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},"
        f"{positions_before[u['slot']]},0x{u['orders']:x}" for u in case["units"])
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 3, '<B'):x}"
        for t in sea.tiles_on_map())
    after = ua.j(
        f"{u['slot']}:{positions[u['slot']]}"
        for u in sorted(case["units"], key=lambda x: x["slot"]))
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['own_distance']},{case['flag_c0']},{case['flag90']},"
        f"{case['hold_flag']},{case['nearest_dist']},{case['landmass']},"
        f"{case['mission']},0x{case['orders']:x},{case['turn']},{dx},{dy}",
        cities if cities != "-" else "-",
        types, units, tiles, "->", stop, frame, after]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5875)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-entry.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-entry-vectors.txt"))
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
        "probe": "tools/ai_ferry_entry_check.py",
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
