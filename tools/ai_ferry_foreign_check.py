#!/usr/bin/env python3
"""The unit AI's foreign-city picker: `0x50ee31` from `0x514a0f` to `0x514eaa` (#114).

Entered at `0x514a0f` (after the war-target picker, `tools/ai_ferry_war_city_check.py`) from a sentinel
frame with the unit `-0x168`, the role mask `-8`, the civ `-0x180`, the own-city distance `-0x38` and slot
`-0x3c`, the unit's water body `-0xfc` and tile `-0xd0`/`-0xe4`; stops at `0x514eaa` (the early exits and the
end of the city loop). Nothing is stubbed: `0x5701fc`, `0x5701d1`, `0x435b65`, `0x570e6e`, `0x566dad`,
`0x57054f` and `0x505b1f` run natively.

What it does: go-to orders (`0x0c`) skip the block. `-0x110` is the ally scan: the last human civ, else the
first civ, that the unit's civ is allied to (`word & 8`). The block runs for a mask with bit 0, or without bit
`0x20`. The city table is walked from the slot `byte +0xf & 7` in steps of eight: live cities of the active
map of another civ the unit's civ is neither allied with (`& 8`) nor at peace without the `0x20` bit
(`& 4`) with, unless the civ `0x607781` is a human other than the unit's; whose landmass (`0x5701d1`) is not
the unit's (`0x5701fc`); and that are reachable: at own distance 0 `0x435b65(own city, landmass)` (the own
city's landmass, or a diagonal ocean neighbour of it whose water body the landmass touches, `0x570e6e`),
else `0x570e6e(landmass, -0xfc)`. The score is the distance `0x566dad`, halved when the ally `-0x110` is at
war with the city's civ (`& 0x2000`), halved when allied (`word & 0x800`), halved on a tile without units
under war, doubled by the city flag `0x08` of byte `+9`; the best (below 999) issues
`0x505b1f(unit, 0x34, x, y)`.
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

ENTRY = 0x514A0F
STOPS = {0x514EAA: "514eaa"}
LM_RECORD = 0x61BCA8
ACTIVE_CIV = 0x607781


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.15, 0.3, 0.5)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tiles = list(sea.tiles_on_map())
    taken = {c["at"] for c in case["cities"]} | {mover["at"]}
    extra = rng.choice((0, 0, 3, 8, 12))
    for _ in range(extra):
        spot = rng.choice([t for t in tiles if t not in taken])
        taken.add(spot)
        case["cities"].append({"at": spot, "owner": rng.choice([c for c in range(1, 8) if c != me] + [me]),
                               "airport": False, "lifted": False,
                               "flags": rng.choice((0, 0, 0x08000000)), "size": 3, "routes": []})
        case["terrain"][spot] = rng.choice((0, 2, 2, 4))
    tids = sorted(au.UNIT_TYPES)
    for c in case["cities"]:
        if rng.random() < 0.3 and c["at"] != mover["at"]:
            rc.add_unit(case, rng.choice(tids), rng.randrange(8), c["at"])
    case["mask"] = rng.choice((1, 3, 0x21, 0x20, 0x80, 0x81, 0, 2, 0x22))
    case["own_dist"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["own_slot"] = rng.choice(list(range(1, 1 + len(case["cities"]))) * 2 + [0, 1 + len(case["cities"]),
                                                                             15 - (len(case["cities"]) > 14)])
    # Cities on another map: the table's map word is not the active map.
    case["other_map"] = sorted(rng.sample(range(1, 1 + len(case["cities"])),
                                          k=rng.choice((0, 0, 0, 1, 2)) if len(case["cities"]) > 2 else 0))
    case["active"] = rng.choice((me, me, rng.randrange(8)))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x0C, 3))
    case["work"] = rng.choice((0, 1, 2, 3, 7, 8, 9, 0xFF, 0xFA))
    case["mission"] = rng.choice((0, 0x41))
    case["goto"] = rng.choice(((-1, -1), (0, 0), tuple(rng.choice(tiles))))
    # Landmass numbers beyond 7 so that the water-body bit index `body >> 3` varies.
    numbers = (1, 2, 2, 3, 4, 5, 9, 10, 17)
    for t in tiles:
        case["landmass_map"][t] = rng.choice(numbers)
    case["body"] = rng.choice((0, 1, 2, 3, 4, 5, 9, 10, 17))
    case["bits"] = [[rng.choice((0, 0, 0xFF, rng.randrange(256))) for _ in range(3)] for _ in range(21)]
    # Treaty words: alliance (8), peace (4), the 0x20 and war/other bits.
    for a in range(8):
        for b in range(8):
            case["words"][(a, b)] = rng.choice((0, 0x2000, 0x2000, 0x8, 0x4, 0x24, 0x2008, 0x800, 0x2800,
                                                0x820, 0x28, 0x4, 0x10))
    for c in case["cities"]:
        if rng.random() < 0.6:
            case["words"][(me, c["owner"])] = rng.choice((0, 0x2000, 0x2000, 0x800, 0x2800, 0x8, 0x4, 0x24))
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for lm, bits in enumerate(case["bits"]):
        o.cpu.mem_write(LM_RECORD + 40 * lm + 7, bytes(bits) + bytes(29))
    o.w(ACTIVE_CIV, case["active"], "<B")
    for slot in case["other_map"]:
        o.w(rc.sea.CITIES + 92 * slot + 4, 1, "<h")
    o.w(rc.CITY_COUNT, 1 + len(case["cities"]), "<h")
    locals_ = {
        0x168: mover["slot"], 0x8: case["mask"], 0x180: me, 0x38: case["own_dist"],
        0x3C: case["own_slot"], 0xFC: case["body"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = (f"0x{o.r(base + 0x0F, '<B'):x},0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},"
             f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    line = " ".join(map(str, [
        f"0x{case['mask']:x},{case['own_dist']},{case['own_slot']},{case['body']},{case['active']},"
        f"{case['humans']},{case['work']:x},0x{case['mission']:x},{case['goto'][0]},{case['goto'][1]}",
        "/".join(map(str, case["other_map"])) or "-",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        ",".join("".join(f"{b:02x}" for b in bits) for bits in case["bits"]), "->", stop, rc.enc_frame(o), after,
        "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5927)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-foreign.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-foreign-vectors.txt"))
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
        "probe": "tools/ai_ferry_foreign_check.py",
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
