#!/usr/bin/env python3
"""The original's stack walkers and stack sums (#560, #561, #114): `0x56909a`, `0x568fdf`, `0x56b64b`, `0x56b92f`, `0x56b0d3`.

Executes the unpatched civ2.bak routines under Unicorn on the harness and 20x20 wrapping map of
tools/pillage_check.py. Units are stacked by the original's own placement `0x569856`, so the
links (`+0x1a` towards the head, `+0x1c` towards the tail) are the game's. For every unit of the
stack the probe asks the head `0x56909a`, the next `0x568fdf`, the sums `0x56b64b(unit, mode)` for modes
0..12 (twelve table entries; mode 11 starts at the unit, not the head, and walks without the
integrity check; 12 is outside the table), the role counts `0x56b92f(unit, role)` for roles 0..9
and 0x15, and the neighbour test `0x56b0d3(x, y, civ, map)` (its global `0x6673f4`). The type
records get random attack, defence, range, cost, hold, role and flag bits. Every callee runs unchanged.
The vectors hold synthetic maps and numbers only.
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

HEAD, NEXT, SUM, ROLE_COUNT, NEIGHBOUR = 0x56909A, 0x568FDF, 0x56B64B, 0x56B92F, 0x56B0D3
ENEMY = 0x6673F4
TREATY, STRIDE = 0x5F68C8, 3348
MODES = list(range(13))
ROLES = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x15)


def random_case(rng):
    case = pc.random_case(rng, "work")
    case["cities"] = []
    mover = case["units"][0]
    case["units"] = []
    case["placement"] = []
    origin = mover["at"]
    spots = [origin] + [t for t in ap.near(rng, origin, 2) if t != origin]
    slot = 1
    for at in rng.sample(spots, k=min(len(spots), rng.choice((1, 1, 2, 3)))):
        owner = rng.randrange(1, 8)
        second = rng.randrange(1, 8) if rng.random() < 0.3 else None
        for k in range(rng.choice((1, 2, 3, 4, 6))):
            if second is not None and k % 2:
                owner = second
            if slot >= au.SLOTS:
                break
            case["units"].append({"type": rng.choice(sorted(au.UNIT_TYPES)), "owner": owner, "at": at,
                                  "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0, "veteran": 0,
                                  "slot": slot})
            case["placement"].append(slot)
            slot += 1
    rng.shuffle(case["placement"])
    case["words"] = {(a, b): rng.choice((0, 0, 4, 8, 0x0C, 0x2000))
                     for a in range(8) for b in range(8) if rng.random() < 0.6}
    case["probe_civ"] = rng.randrange(1, 8)
    case["probe_at"] = rng.choice(spots)
    return case


def run_case(o, case):
    au.CITY_SLOT = 1
    case["slot0"] = False
    pc.setup(o, case)
    o.cpu.mem_write(au.UNITS, bytes(40 * au.SLOTS))
    by_slot = {u["slot"]: u for u in case["units"]}
    for slot in case["placement"]:
        u = by_slot[slot]
        rec = bytearray(40)
        struct.pack_into("<hh", rec, 0, -1, -1)
        rec[8], rec[9], rec[0x0D], rec[0x12] = u["type"], u["owner"], 0xFF, 0xFF
        rec[0x0B] = 0xFF
        struct.pack_into("<hh", rec, 0x14, -1, -1)
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + slot)
        o.cpu.mem_write(au.UNITS + 40 * slot, bytes(rec))
        o.call(sea.PLACE, slot, *u["at"], 0, 0)
    case["types"] = {}
    for typ in sorted(au.UNIT_TYPES):
        base = au.TYPES + 40 * typ
        fields = {"flags": rng_types.choice((0, 0x80, 0x08, 0x1000, 0x1088, rng_types.randrange(1 << 16))),
                  "range": rng_types.choice((0, 1, 2, 4)), "attack": rng_types.choice((0, 1, 4, 12)),
                  "defense": rng_types.choice((0, 1, 3, 8)), "cost": rng_types.choice((1, 3, 10, 30, 90)),
                  "hold": rng_types.choice((0, 0, 1, 3, 8)), "role": rng_types.choice(ROLES)}
        o.w(base + 4, fields["flags"], "<I")
        o.w(base + 0x0B, fields["range"], "<B")
        o.w(base + 0x0C, fields["attack"], "<B")
        o.w(base + 0x0D, fields["defense"], "<B")
        o.w(base + 0x10, fields["cost"], "<B")
        o.w(base + 0x11, fields["hold"], "<B")
        o.w(base + 0x12, fields["role"], "<B")
        case["types"][typ] = (au.UNIT_TYPES[typ][0], fields)
    for a in range(8):
        for b in range(8):
            o.w(TREATY + a * STRIDE + 4 * b, case["words"].get((a, b), 0), "<I")
    o.w(ENEMY, -7, "<i")
    out = []
    for u in case["units"]:
        slot = u["slot"]
        base = au.UNITS + 40 * slot
        links = (o.r(base + 0x1A, "<h"), o.r(base + 0x1C, "<h"))
        head, nxt = o.call(HEAD, slot), o.call(NEXT, slot)
        sums = [o.call(SUM, slot, m) for m in MODES]
        roles = [o.call(ROLE_COUNT, slot, r) for r in ROLES]
        out.append((slot, links, head, nxt, sums, roles))
    x, y = case["probe_at"]
    o.w(ENEMY, -7, "<i")
    found = o.call(NEIGHBOUR, x, y, case["probe_civ"], 0)
    negative = [o.call(HEAD, -1), o.call(NEXT, -2), o.call(SUM, -1, 0), o.call(ROLE_COUNT, -3, 0)]
    return encode(case, out, found, o, negative), None


def j(values):
    return "+".join(map(str, values)) or "-"


def encode(case, out, found, o, negative):
    units = j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    tiles = ",".join(f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}2"
                     for t in sea.tiles_on_map())
    types = j(f"{t},{d}," + ",".join(str(f[k]) for k in ("flags", "range", "attack", "defense", "cost", "hold", "role"))
              for t, (d, f) in sorted(case["types"].items()))
    words = ",".join(f"{o.r(TREATY + a * STRIDE + 4 * b, '<I'):x}" for a in range(8) for b in range(8))
    results = j(f"{s}:{l[0]}:{l[1]}:{h}:{n}:" + ",".join(map(str, sm)) + ":" + ",".join(map(str, rc))
                for s, l, h, n, sm, rc in out)
    return " ".join(map(str, [units, tiles, types, words, f"{case['probe_at'][0]},{case['probe_at'][1]},{case['probe_civ']}",
                              "->", results, f"{found},{o.r(ENEMY, '<i')}", ",".join(map(str, negative))]))


HEADER = (
    "# stack walkers and sums: units(slot,type,owner,x,y) tiles(flags byte, owner nibble) types(type,domain,flags,range,attack,"
    "defense,cost,hold,role) treaty_words(64 hex) neighbour_probe(x,y,civ) -> per unit slot:link_prev:link_next:head:next:"
    "sum0..sum12:role_count[0..9,0x15] then neighbour_result,enemy_global, head(-1),next(-2),sum(-1,0),role_count(-3,0)\n")

rng_types = random.Random(114)


def run(binary, count, seed=114):
    o = pc.Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1500)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x56909a, 0x568fdf, 0x56b64b, 0x56b92f, 0x56b0d3 with everything they call",
              "cases": len(results), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
              "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
