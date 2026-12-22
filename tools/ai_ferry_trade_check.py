#!/usr/bin/env python3
"""The unit AI's trade-city picker: `0x50ee31` from `0x514eaa` to `0x51544e` (#114).

Entered at `0x514eaa` (after the foreign-city picker, `tools/ai_ferry_foreign_check.py`) from a sentinel
frame with the unit `-0x168`, the role mask `-8`, the civ `-0x180`, the own-city distance `-0x38` and slot
`-0x3c`, the water body `-0xfc`, the unit's tile `-0xd0`/`-0xe4` and the stale local `-0x74`; stops at
`0x51544e` (the early exits and the end of the city loop). Nothing is stubbed.

What it does: go-to orders (`0x0c`), a mask without bit `0x80` and a type with no hold skip the block.
The unit's stack is walked (reusing `-0x168`, restored after): the last role-7 member with a home city
(byte `+0x12`, not 255) sets `-0x40`; else `-0x40` is the civ's nearest city (`0x42fffc`), at least 0.
Live cities of the active map whose landmass is not the unit's (`0x5701fc`) and that are reachable (the
own civ's: `0x435ca5` from the own city at own distance 0, `0x4358f8` with the water body otherwise;
another civ's: `0x435b65`/`0x570e6e`) are scored as a trade value: the distance from the `-0x40` city
(`0x566dad`), halved for an own city, less a third at war (`word & 0x2000`), plus a third allied
(`& 8`), halved for a human civ of power rank 7 whose word `0x5f6910[-0x74]` exceeds 4, times the city's
route trade (`+0x20`), divided by the unit's distance over 8 plus 1. The strictly greatest value
(from -999) issues `0x505b1f(unit, 0x54, x, y)`.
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
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x514EAA
STOPS = {0x51544E: "51544e"}
LM_RECORD = 0x61BCA8
RANK, CITY_COUNT_WORD = 0x607772, 0x5F6910


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.15, 0.3, 0.5)), edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    tiles = list(sea.tiles_on_map())
    taken = {c["at"] for c in case["cities"]} | {mover["at"]}
    for _ in range(rng.choice((0, 2, 4, 7))):
        spot = rng.choice([t for t in tiles if t not in taken])
        taken.add(spot)
        case["cities"].append({"at": spot, "owner": rng.choice([c for c in range(1, 8)]),
                               "airport": False, "lifted": False, "flags": 0, "size": 3,
                               "routes": []})
        case["terrain"][spot] = rng.choice((0, 2, 2, 4))
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 1, 2, 3))):
        rc.add_unit(case, rng.choice(tids), me, mover["at"], home=rng.choice((0xFF, 0, 1, 2, 3, 5)))
    numbers = (1, 2, 2, 3, 4, 5, 9, 10, 17)
    for t in tiles:
        case["landmass_map"][t] = rng.choice(numbers)
    case["holds"] = {t: rng.choice((0, 0, 1, 3, 0xFF, 0x80)) for t in tids}
    for t in set(case["roles"]):
        if rng.random() < 0.4:
            case["roles"][t] = 7
    case["mask"] = rng.choice((0x80, 0x80, 0x80, 0x81, 0x83, 0x01, 0))
    case["own_dist"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["own_slot"] = rng.choice(list(range(0, 2 + len(case["cities"]))))
    case["body"] = rng.choice((0, 1, 2, 3, 4, 5, 9, 10, 17))
    case["stale"] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 8))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x0C, 3))
    case["bits"] = [[rng.choice((0, 0, 0xFF, rng.randrange(256))) for _ in range(3)] for _ in range(21)]
    case["trades"] = [rng.choice((0, 1, 4, 7, 24, 100, -3)) for _ in case["cities"]]
    case["ranks"] = [rng.choice((0, 3, 7, 7)) for _ in range(8)]
    case["counts"] = [rng.choice((0, 3, 4, 5, 6, 12)) for _ in range(8)]
    # The map word of city slot 1 is what the stale local 8 reads as a city count.
    case["map1"] = rng.choice((0, 0, 0, 5, 9))
    case["work"] = 0xFF
    case["mission"] = 0
    case["goto"] = (-1, -1)
    for a in range(8):
        for b in range(8):
            case["words"][(a, b)] = rng.choice((0, 0, 0x2000, 0x8, 0x2008, 0x4, 0x20, 0x800))
    low.low_unit(rng, case, low.stack_mates(case), 0.25)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for lm, bits in enumerate(case["bits"]):
        o.cpu.mem_write(LM_RECORD + 40 * lm + 7, bytes(bits) + bytes(29))
    for typ, hold in case["holds"].items():
        o.w(au.TYPES + 40 * typ + 0x11, hold, "<B")
    for i, trade in enumerate(case["trades"]):
        o.w(sea.CITIES + 92 * (1 + i) + 0x20, trade, "<h")
    for civ in range(8):
        o.w(RANK + civ, case["ranks"][civ], "<B")
        o.w(CITY_COUNT_WORD + rc.STRIDE * civ, case["counts"][civ], "<h")
    o.w(rc.CITY_COUNT, 1 + len(case["cities"]), "<h")
    o.w(sea.CITIES + 92 + 4, case["map1"], "<h")
    locals_ = {
        0x168: mover["slot"], 0x8: case["mask"], 0x180: me, 0x38: case["own_dist"],
        0x3C: case["own_slot"], 0xFC: case["body"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
        0x74: case["stale"],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},"
             f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    types = rc.j(f"{t}:{case['advanced'][t]:x}:{case['roles'][t]:x}:{case['holds'][t]:x}"
                 for t in sorted({u['type'] for u in case['units']}))
    line = " ".join(map(str, [
        f"0x{case['mask']:x},{case['own_dist']},{case['own_slot']},{case['body']},{case['stale']},"
        f"{case['humans']},0x{case['orders']:x},{case['map1']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        ",".join("".join(f"{b:02x}" for b in bits) for bits in case["bits"]), types + ";0",
        ",".join(map(str, case["trades"])) or "-", ",".join(map(str, case["ranks"])),
        ",".join(map(str, case["counts"])), "->", stop, rc.enc_frame(o), after,
        "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5928)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-trade.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-trade-vectors.txt"))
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
        "probe": "tools/ai_ferry_trade_check.py",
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
