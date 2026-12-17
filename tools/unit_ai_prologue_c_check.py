#!/usr/bin/env python3
"""The original unit AI's prologue, part C (#560, #561): `0x50ee31` from `0x50f716` to `0x50f88e`.

The probe of part B (tools/unit_ai_prologue_b_check.py) with another entry: the unit AI is entered at `0x50f716`
with a sentinel-filled frame and the locals this block reads set (the health class `-0xd4`, the unit `-0x168`
and its civ `-0x180`, the reputation flag `-0xec`, the domain `-0x144`, the tile `-0xd0`/`-0xe4`, the distance to the
own nearest city `-0x38` and to the nearest city of any civ `-0x178`), and stops at `0x51b29c` or at `0x50f88e`,
where the next block begins. A write hook on the frame lists every local written.

What it does: a damaged unit (class 1..3) that has not moved (`+0xa == 0`), with no reputation flag, of air domain,
whose type's range byte `+0xb` is 0 and that has `+0xb == 0` itself, with no foreign unit beside it (`0x56b0d3`) and
more than 12 from its own city rests when its class is 2, or its word `+6` has bit `0x8`, or its class is 3 with its
own city between 24 and the sentinel and the nearest city more than 8 away: the word gets bit `0x8`, byte `+0xe` becomes
100, `-0xc4 = 8`, exit `0x51b29c`. Otherwise bit `0x8` is cleared and the next block follows. `0x56b0d3` and its
callees run unchanged. The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402


class Original(ub.Original):
    ENTRY = 0x50F716
    STOPS = {0x51B29C: "51b29c", 0x50F88E: "50f88e"}


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    case["health"] = rng.choice((0, 1, 2, 3, 3, 2, 1))
    case["ec"] = rng.choice((0, 0, 0, 1))
    case["domain"] = rng.choice((1, 1, 1, 1, 0, 2))
    case["own_distance"] = rng.choice((0, 5, 12, 13, 17, 23, 24, 25, 30))
    case["distance"] = rng.choice((0, 5, 8, 9, 15))
    case["spent_b"] = rng.choice((0, 0, 0, 1))
    case["byte_b"] = rng.choice((0, 0, 0, 1))
    case["flags"] = rng.choice((0, 0x8, 0x8, 0x200, 0x208, rng.randrange(0x10000)))
    case["type_range"] = [rng.choice((0, 0, 0, 1, 2)) for _ in au.UNIT_TYPES]
    # Half of the contexts open every gate of the resting block, and vary the last conditions.
    if rng.random() < 0.5:
        case["health"] = rng.choice((1, 2, 3, 3))
        case["ec"], case["domain"], case["spent_b"], case["byte_b"] = 0, 1, 0, 0
        case["own_distance"] = rng.choice((13, 17, 23, 24, 25, 30, 0, 12))
        case["distance"] = rng.choice((0, 5, 8, 9, 15))
        k = sorted(au.UNIT_TYPES).index(mover["type"])
        case["type_range"][k] = 0
        if rng.random() < 0.75:
            case["units"] = [mover]
            case["placement"] = [mover["slot"]]
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 0x0A, case["spent_b"], "<B")
    o.w(base + 0x0B, case["byte_b"], "<B")
    o.w(base + 6, case["flags"], "<H")
    o.w(base + 0x0E, 0, "<B")
    case["ranges"] = {}
    for k, typ in enumerate(sorted(au.UNIT_TYPES)):
        o.w(au.TYPES + 40 * typ + 0x0B, case["type_range"][k], "<B")
        case["ranges"][typ] = case["type_range"][k]
    o.w(ua.HUMANS, case["humans"], "<B")
    o.w(ub.ENEMY, -1, "<i")
    for civ in range(8):
        for other in range(8):
            word = case["words"].get((civ, other))
            if word is not None:
                o.w(ub.TREATY + civ * ub.STRIDE + 4 * other, word, "<I")
    case["all_words"] = {(a, b): o.r(ub.TREATY + a * ub.STRIDE + 4 * b, "<I") for a in range(8) for b in range(8)}
    locals_ = {0xD4: case["health"], 0x168: mover["slot"], 0x180: mover["owner"], 0xEC: case["ec"],
               0x144: case["domain"], 0xD0: at[0], 0xE4: at[1], 0x38: case["own_distance"],
               0x178: case["distance"], 0x104: mover["type"]}
    stop = o.run_part(locals_)
    return encode(case, stop, o, base), stop


def encode(case, stop, o, base):
    mover = case["units"][0]
    units = ub.j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    tiles = ",".join(f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}2"
                     for t in sea.tiles_on_map())
    words = ",".join(f"{w:x}" for _k, w in sorted(case["all_words"].items()))
    ranges = ub.j(f"{t},{r}" for t, r in sorted(case["ranges"].items()))
    frame = ub.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    return " ".join(map(str, [
        mover["slot"], units, words, tiles, ranges,
        f"{case['health']},{case['ec']},{case['domain']},{case['own_distance']},{case['distance']}",
        f"{case['spent_b']},{case['byte_b']},{case['flags']:#x}", "->", stop, frame,
        f"{o.r(base + 6, '<H'):#x},{o.r(base + 0x0E, '<B')}"]))


HEADER = (
    "# unit AI prologue part C, 0x50f716 -> 0x50f88e: slot units(slot,type,owner,x,y) treaty_words(64 hex) tiles(flags byte, owner "
    "nibble, terrain digit) type_ranges(type,range) inputs(health -0xd4, rep flag -0xec, domain -0x144, own distance -0x38, "
    "distance -0x178) unit(+0xa, +0xb, +6 before) -> stop frame_writes unit_after(+6 word, +0xe)\n")


def run(binary, count, seed=5662):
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
    stops = {}
    for _, stop in results:
        stops[stop] = stops.get(stop, 0) + 1
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x50f716 to 0x50f88e; callees run unchanged",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
