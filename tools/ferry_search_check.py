#!/usr/bin/env python3
"""The original AI's search for the own port city to ferry to (#114): `0x50ee31` from `0x512950` to `0x512dba`.

The probe class of tools/unit_ai_prologue_b_check.py (a write hook on the frame, a sentinel-filled frame) enters the unit AI at `0x512950`,
the start of a loop over the city table, with the locals it reads set: the unit `-0x168` and its civ `-0x180`, its tile `-0xd0`/`-0xe4`,
its landmass `-0xfc`, the distance to the own nearest city `-0x38` and that city `-0x3c`. The loop keeps the **own** cities of the
active map that have the flag `0x80` (`+6`), pass the passenger test (flag `0x200` needs the unit's byte `+0xf` to be `-1 - (city & 0x3f)`),
share water with the unit (`0x435ca5` for a unit at the own city, `0x4358f8` otherwise), pass the landmass wants (`0x5f6a70` word against
`0x50cd73`, the counters `0x5f7270`/`0x5f7070`) and scores each by distance (`0x566dad`), +16 for a tile whose stack holds
more than one `0x56b92f(.., 4)` unit (0x5691ed) and +16 for a wanted landmass or minus a quarter of the word `0x5f6c70`; the **lowest** score wins
and, each time it improves, the unit gets go-to orders `0x505b1f(unit, 0x33, x, y)`. Every callee runs unchanged, `0x505b1f` included. The
tables `0x5f6a70`, `0x5f6c70`, `0x5f7070`, `0x5f7170`, `0x5f7270`, `0x5f6e70` (per civ and landmass) are inputs. The vectors hold synthetic maps and numbers only.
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
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402

STRIDE = 3348
W6A70, W6C70, B7070, B7170, B7270, B6E70 = 0x5F6A70, 0x5F6C70, 0x5F7070, 0x5F7170, 0x5F7270, 0x5F6E70
LANDMASSES = 6
CITY_COUNT = 0x607668


class Original(ub.Original):
    ENTRY = 0x512950
    STOPS = {0x512DBA: "512dba"}
    STUB_GOTO = False


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    civ = mover["owner"]
    tiles = list(sea.tiles_on_map())
    case["slot0"] = 0
    taken = {u["at"] for u in case["units"]}
    case["cities"] = []
    for _ in range(rng.choice((1, 2, 3, 4, 6, 9))):
        t = rng.choice(tiles)
        if t not in taken and t not in {c["at"] for c in case["cities"]}:
            case["cities"].append({"at": t, "owner": civ if rng.random() < 0.7 else rng.randrange(1, 8),
                                   "airport": False, "lifted": False})
    while not case["cities"]:
        t = rng.choice(tiles)
        if t not in taken:
            case["cities"].append({"at": t, "owner": civ, "airport": False, "lifted": False})
    case["landmass"] = {t: rng.choice((1, 2, 3, 4, 5)) for t in tiles}
    case["terrain"] = {t: (au.OCEAN if case["landmass"][t] in (2, 4) else 2) for t in tiles}
    case["terrain"][mover["at"]] = au.OCEAN
    case["landmass"][mover["at"]] = rng.choice((2, 4))
    case["flags"] = [rng.choice((0x80, 0x80, 0x280, 0x200, 0, 0x82, 0x2080)) for _ in case["cities"]]
    # Stacks with Role 4 units at some city tiles.
    slot = max(u["slot"] for u in case["units"]) + 1
    for c in case["cities"]:
        if rng.random() < 0.5 and slot < au.SLOTS:
            for _ in range(rng.choice((1, 2, 3))):
                if slot < au.SLOTS:
                    case["units"].append({"type": rng.choice(sorted(au.UNIT_TYPES)), "owner": c["owner"],
                                          "at": c["at"], "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0,
                                          "veteran": 0, "slot": slot})
                    case["placement"].append(slot)
                    slot += 1
    rng.shuffle(case["placement"])
    case["roles"] = [rng.choice((0, 1, 4, 4, 5, 2)) for _ in au.UNIT_TYPES]
    base = 1
    live = [base + i for i in range(len(case["cities"]))]
    case["own"] = rng.choice(live + [0])
    case["own_distance"] = rng.choice((0, 0, 1, 3, 9))
    case["unit_landmass"] = rng.choice((2, 4, 1, 3))
    case["byte_f"] = rng.choice((-1, 0, 3, -1 - (rng.choice(live) & 0x3F), -1 - (rng.choice(live) & 0x3F), -2))
    case["tables"] = {key: [[rng.choice(vals) for _ in range(LANDMASSES)] for _ in range(8)]
                      for key, vals in (("w6a70", (0, 1, 3, 6, 12, 40)), ("w6c70", (0, 4, 8, 20, 100)),
                                        ("b7070", (0, 0, 1, 2)), ("b7170", (0, 0, 1)),
                                        ("b7270", (0, 1, 2, 4, 4, 6)), ("b6e70", (0, 1, 3, 5, 8, 12)))}
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    for t in sea.tiles_on_map():
        o.w(sea.TILE_BASE + sea.stored(*t) * 6 + 3, case["landmass"][t], "<B")
    o.w(CITY_COUNT, 1 + len(case["cities"]), "<h")
    for i, flags in enumerate(case["flags"]):
        o.w(sea.CITIES + 92 * (1 + i) + 6, flags, "<I")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 0x0F, case["byte_f"], "<b")
    case["type_roles"] = {}
    for k, typ in enumerate(sorted(au.UNIT_TYPES)):
        o.w(au.TYPES + 40 * typ + 0x12, case["roles"][k], "<B")
        case["type_roles"][typ] = case["roles"][k]
    for civ in range(8):
        for lm in range(LANDMASSES):
            o.w(W6A70 + civ * STRIDE + 2 * lm, case["tables"]["w6a70"][civ][lm], "<H")
            o.w(W6C70 + civ * STRIDE + 2 * lm, case["tables"]["w6c70"][civ][lm], "<H")
            o.w(B7070 + civ * STRIDE + lm, case["tables"]["b7070"][civ][lm], "<B")
            o.w(B7170 + civ * STRIDE + lm, case["tables"]["b7170"][civ][lm], "<B")
            o.w(B7270 + civ * STRIDE + lm, case["tables"]["b7270"][civ][lm], "<B")
            o.w(B6E70 + civ * STRIDE + lm, case["tables"]["b6e70"][civ][lm], "<B")
    o.w(ua.HUMANS, case["humans"], "<B")
    locals_ = {0x168: mover["slot"], 0x180: mover["owner"], 0xD0: at[0], 0xE4: at[1], 0xFC: case["unit_landmass"],
               0x38: case["own_distance"], 0x3C: case["own"], 0x178: 5}
    stop = o.run_part(locals_)
    after = (o.r(base + 0x11, "<B"), o.r(base + 0x0E, "<B"), o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h"))
    return encode(case, stop, o, after), stop


def encode(case, stop, o, after):
    mover = case["units"][0]
    j = ua.j
    units = j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']},{f:x}" for c, f in zip(case["cities"], case["flags"]))
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}{case['landmass'][t]:x}"
        for t in sea.tiles_on_map())
    links = j(f"{u['slot']}:{o.r(au.UNITS + 40 * u['slot'] + 0x1A, '<h')}:{o.r(au.UNITS + 40 * u['slot'] + 0x1C, '<h')}"
              for u in case["units"])
    roles = j(f"{t},{r}" for t, r in sorted(case["type_roles"].items()))
    tables = "/".join(",".join(str(v) for row in case["tables"][k] for v in row)
                      for k in ("w6a70", "w6c70", "b7070", "b7170", "b7270", "b6e70"))
    frame = j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    return " ".join(map(str, [
        mover["slot"], units, cities, tiles, links, roles, tables, case["humans"],
        f"{case['own']},{case['own_distance']},{case['unit_landmass']},{case['byte_f']}", "->", stop, frame,
        ",".join(map(str, after))]))


HEADER = (
    "# ferry port search 0x512950 -> 0x512dba: slot units(slot,type,owner,x,y) cities(x,y,owner,flags hex; slots from 1) tiles(flags "
    "byte, owner nibble, terrain, landmass) links(slot:prev:next) type_roles(type,role) tables(w6a70/w6c70/b7070/b7170/b7270/b6e70, 8 civs x "
    f"{LANDMASSES} landmasses) humans inputs(own city -0x3c, own distance -0x38, unit landmass -0xfc, unit byte +0xf) -> stop frame_writes "
    "unit_after(orders, +0xe, goto x, goto y)\n")


def run(binary, count, seed=51295):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=2000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x512950 to 0x512dba; callees run unchanged",
              "cases": len(results), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
              "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
