#!/usr/bin/env python3
"""The unit AI's settler section, terrain-work orders block: `0x50ee31` from `0x517352` to `0x5177f4` (#114).

Entered at `0x517352` (after the role-5 go-to and ferry-request block, `tools/ai_settler_job_check.py`) from a
sentinel frame with the locals it reads: `-0xf0`, `-0x150`, `-0x38` (own-city distance), `-0x3c` (own-city slot),
`-0x7c` (the unit's terrain), `-0xf4`, the unit `-0x168`, its civ `-0x180`, its tile `-0xd0`/`-0xe4` and map
`-0x10c`; stops at `0x5177f4` (the next block) or an exit `0x51b152`, `0x51b14d`, `0x51b148`, `0x51b143`,
`0x51b13e`, `0x51b139` (each follows a `mov` of the orders byte and the mission byte). Nothing is stubbed: the
terrain-work value `0x56cf7a` (`tools/ai_settler_work_check.py`), the foreign-neighbour test `0x56b0d3`, the
special-resource test `0x5707a6`, the advance test `0x49c820`, the AI-slot table read `0x479509` and the stack
counter `0x56b64b` run natively over the harness world, whose terrain table `0x5d11f0`, civ bytes, advances,
resource seed and unit flag word are random.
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

ENTRY = 0x517352
STOPS = {0x5177F4: "5177f4", 0x51B152: "51b152", 0x51B14D: "51b14d", 0x51B148: "51b148", 0x51B143: "51b143",
         0x51B13E: "51b13e", 0x51B139: "51b139"}
TABLE, CIV_BYTE, TECHS, SEED, AI_SLOTS = 0x5D11F0, 0x5F68BD, 0x5F6900, 0x6705A8, 0x5F73B2
BYTES = (3, 6, 7, 0xA, 0xC, 0xD)


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def count_slot0(counts, case):
    """Count the cases with a live unit in slot 0, and where it is the mover or on the mover's tile."""
    mover = case["units"][0]
    low = next((u for u in case["units"] if u["slot"] == 0), None)
    if low is not None:
        counts["live"] += 1
        counts["mover"] += low is mover
        counts["stack_mate"] += low is not mover and low["at"] == mover["at"]


def stack_mate_to_slot0(rng, case, rate=0.25):
    """In a share `rate` of the cases with units stacked on the mover and slot 0 free, one of them takes slot 0."""
    mover = case["units"][0]
    mates = [u for u in case["units"][1:] if u["at"] == mover["at"]]
    if mates and all(u["slot"] != 0 for u in case["units"]) and rng.random() < rate:
        rc.move_to_low_slot(case, rng.choice(mates), 0)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.5)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    tiles = list(sea.tiles_on_map())
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    case["cities"] = [c for c in case["cities"] if c["at"] != here] or [
        {"at": rng.choice([t for t in tiles if t != here]), "owner": me, "airport": False, "lifted": False,
         "flags": 0, "size": 3, "routes": []}]
    for c in case["cities"]:
        if rng.random() < 0.3:
            c["owner"] = 0  # owner 0 is a real owner, not "none"
        c["flags"] = rng.choice((0, 0x40, 0x08000000, 0x40))
        c["size"] = rng.choice((0, 1, 2, 3, 5, 6, 8, 9, 10, 11, 12, 15, 20, 130, 255))
    case["terrain"][here] = rng.choice((0, 1, 2, 2, 3, 4, 5, 6, 7, 8, 9)) if rng.random() < 0.9 else au.OCEAN
    for t in ring:
        if rng.random() < 0.3:
            case["terrain"][t] = rng.choice((0, 2, au.OCEAN))
    case["rivers"] = {t: rng.choice((0x80, 0x40, 0xC0)) for t in tiles if rng.random() < 0.2}
    case["flags"] = {t: rng.choice((0, 0, 0x01, 0x04, 0x08, 0x10, 0x20, 0x30, 0x14, 0x80, 0x82, 0x24))
                     for t in (here, *ring) if rng.random() < 0.5}
    if rng.random() < 0.6:
        case["flags"][here] = rng.choice((0, 0x10, 0x10, 0x30, 0x04, 0x08, 0x14, 0x18))
    case["table"] = [[rng.choice((-1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 14, 15, 20, 25, 30, 127)) for _ in BYTES]
                     for _ in range(11)]
    case["civ_bytes"] = [rng.choice((0, 1, 2, 5, 10, 255, 4, 3)) for _ in range(8)]
    case["techs"] = [(rng.choice((0, 0x80, 0xFF, 0x7F)), rng.choice((0, 0x08, 0x40, 0x48, 0xFF))) for _ in range(8)]
    case["seed"] = rng.randrange(0x10000)
    live = len(case["cities"])
    case["f0"] = rng.choice((0, 1, 2, 2, 2))
    case["f150"] = rng.choice((0, 1))
    case["own_dist"] = rng.choice((0, 1, 1, 2, 2, 3, 4))
    case["own_slot"] = rng.randrange(1, 1 + live) if rng.random() < 0.9 else live + rng.choice((1, 3))
    case["f7c"] = case["terrain"][here] if rng.random() < 0.8 else rng.choice((0, 1, 2, 3, 5, 9, 10))
    case["f4"] = rng.choice((0, 1, 4, 4))
    case["map"] = rng.choice((0, 0, 0, 1))
    case["uflags"] = rng.choice((0, 0, 0x80, 0x8000, 0x8080, 0x0200, 0x0280, 0x08))
    case["slots"] = [(7, 7, 5, 9, 0)] * 48
    if rng.random() < 0.5:
        case["slots"] = [(rng.choice((here[0], 3)), rng.choice((here[1], 4)), rng.choice((0, 0, case["map"])),
                          rng.choice((0x15, 0x15, 1, 2)), rng.choice((0, 1, 5, -3, 127, -128)))
                         if rng.random() < 0.3 else (7, 7, 5, 9, 0) for _ in range(48)]
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0x0C, 3))
    case["goto"] = (-1, -1)
    case["work"] = 0xFF
    case["mission"] = rng.choice((0, 0x33))
    for _ in range(rng.choice((0, 0, 1, 2))):
        rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), me, here)
    for t in ring:
        if rng.random() < 0.2:
            rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), rng.randrange(8), t)
    stack_mate_to_slot0(rng, case)
    return case


def run_case(o, case, extra_locals=None, extra=(), setup=None, with_log=False):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    for t, bits in case["rivers"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(off, o.r(off, "<B") | bits, "<B")
    for t, bits in case["flags"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(off, o.r(off, "<B") | bits, "<B")
    for terr, row in enumerate(case["table"]):
        for off, v in zip(BYTES, row):
            o.w(TABLE + 24 * terr + off, v, "<b")
    for civ in range(8):
        o.w(CIV_BYTE + rc.STRIDE * civ, case["civ_bytes"][civ], "<B")
        o.w(TECHS + rc.STRIDE * civ, case["techs"][civ][0], "<B")
        o.w(TECHS + rc.STRIDE * civ + 8, case["techs"][civ][1], "<B")
    o.w(SEED, case["seed"], "<H")
    for k, (x, y, m, kind, value) in enumerate(case["slots"]):
        at = AI_SLOTS + me * rc.STRIDE + 8 * k
        o.w(at, x, "<h")
        o.w(at + 2, y, "<h")
        o.w(at + 4, m, "<h")
        o.w(at + 6, kind, "<b")
        o.w(at + 7, value, "<b")
    if setup:
        setup(o)
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 6, case["uflags"], "<H")
    locals_ = {
        0xF0: case["f0"], 0x150: case["f150"], 0x38: case["own_dist"], 0x3C: case["own_slot"],
        0x7C: case["f7c"], 0xF4: case["f4"], 0x168: mover["slot"], 0x180: me,
        0xD0: mover["at"][0], 0xE4: mover["at"][1], 0x10C: case["map"], **(extra_locals or {}),
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    after = f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x}"
    table = "/".join(",".join(f"{v & 0xFF:x}" for v in row) for row in case["table"])
    civs = ",".join(f"{b:x}:{t[0]:x}:{t[1]:x}" for b, t in zip(case["civ_bytes"], case["techs"]))
    rivers = ",".join(f"{t[0]}:{t[1]}:{b:x}" for t, b in case["rivers"].items()) or "-"
    slots = "+".join("".join(f"{v & 0xFFFF:04x}" for v in e) for e in case["slots"])
    line = " ".join(map(str, [
        f"{case['f0']},{case['f150']},{case['own_dist']},{case['own_slot']},{case['f7c']},{case['f4']},{case['map']},"
        f"{case['humans']},{case['seed']},0x{case['uflags']:x},0x{case['mission']:x}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), rivers, table, civs, slots, *extra, "->", stop, rc.enc_frame(o), after, *(["+".join(o.log) or "-"] if with_log else [])]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5942)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-dest.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-dest-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    slot0 = {"live": 0, "mover": 0, "stack_mate": 0}
    for _ in range(args.count):
        case = random_case(rng)
        count_slot0(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_settler_dest_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "slot0": slot0,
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
