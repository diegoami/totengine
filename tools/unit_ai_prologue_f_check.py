#!/usr/bin/env python3
"""The original unit AI's prologue, part F (#560, #561): `0x50ee31` from `0x50fc6d` to `0x50fd77`.

The probe class of part B again: the unit AI is entered at `0x50fc6d` from a sentinel-filled frame with the locals this block reads (the civ `-0x180`,
the domain `-0x144`, the own-city distance `-0x38`, the unit `-0x168`, the own nearest city `-0x3c`, the effective role `-0xe0`, the landmass counter
`-0xf4`), the globals `0x607640`, `0x5f5e50` and `0x607648` (a game-option word, a rules word and the turn), and stops at `0x50fd77` (the air
section's test follows) or at the tails `0x51b279` and `0x51b274`. A write hook on the frame lists every local written. The vectors hold synthetic
maps and numbers only.

What it does: in an option game (`0x607640 & 0x80`, `0x5f5e50 & 0x8000`) civ 1 with no `0x2000` in its treaty word to civ 3, before turn 6, with its unit west
of x = 80, rests (`-0xc4 = 8`, `0x51b279`); a land unit in its own city (distance 0) without word bit `0x100`, whose city has flag `0x200` and whose
role differs from the civ's landmass counter, sets `-0x12c = 1` (`0x51b274`); else it falls to the air section.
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

OPTIONS, RULES_WORD, TURN = 0x607640, 0x5F5E50, 0x607648


class Original(ub.Original):
    ENTRY = 0x50FC6D
    STOPS = {0x50FD77: "50fd77", 0x51B279: "51b279", 0x51B274: "51b274"}
    STUB_GOTO = False


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.choice((1, 1, 1, 2, 3, 5))
    mover["type"] = rng.choice(au.LAND + au.SHIPS)
    case["slot0"] = 0
    # An own city to stand on for half of the contexts.
    if rng.random() < 0.5:
        case["cities"] = [c for c in case["cities"] if c["at"] != mover["at"]]
        case["cities"].append({"at": mover["at"], "owner": mover["owner"], "airport": False, "lifted": False})
        case["on_city"] = True
    else:
        case["on_city"] = False
    case["flags_city"] = rng.choice((0, 0x200, 0x200, 0x80, 0x280))
    case["options"] = rng.choice((0x80, 0x80, 0, 0x180, rng.randrange(0x10000)))
    case["rules_word"] = rng.choice((0x8000, 0x8000, 0, 0xFFFF, rng.randrange(0x10000)))
    case["turn"] = rng.choice((0, 1, 5, 6, 7, 100))
    case["x_limit"] = rng.choice((0, 0, 1))
    case["health"] = 0
    case["domain"] = rng.choice((0, 0, 0, 1, 2))
    case["own_distance"] = rng.choice((0, 0, 0, 1, 5))
    case["role"] = rng.choice((0, 1, 4, 5, 6, 9))
    case["counter"] = rng.choice((0, 1, 4, 5, 6, 9))
    case["flags"] = rng.choice((0, 0x100, 0x100, 0x8, 0x108))
    case["civ_word"] = rng.choice((0, 0x2000, 0x2000, 0x4, 0x2004))
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 6, case["flags"], "<H")
    o.w(OPTIONS, case["options"], "<H")
    o.w(RULES_WORD, case["rules_word"], "<H")
    o.w(TURN, case["turn"], "<h")
    o.w(ub.TREATY + 1 * ub.STRIDE + 4 * 3, case["civ_word"], "<I")
    own = 0
    if case["on_city"]:
        own = 1 + [c["at"] for c in case["cities"]].index(at)
        o.w(sea.CITIES + 92 * own + 6, case["flags_city"], "<I")
    case["own"] = own
    locals_ = {0x180: mover["owner"], 0x144: case["domain"], 0x38: case["own_distance"] if not case["on_city"] else
               case["own_distance"], 0x168: mover["slot"], 0x3C: own, 0xE0: case["role"], 0xF4: case["counter"],
               0xD0: at[0], 0xE4: at[1], 0x104: mover["type"], 0xD4: 0}
    stop = o.run_part(locals_)
    return encode(case, stop, o), stop


def encode(case, stop, o):
    mover = case["units"][0]
    j = ua.j
    unit = f"{mover['slot']},{mover['type']},{mover['owner']},{mover['at'][0]},{mover['at'][1]}"
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    frame = j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    return " ".join(map(str, [
        mover["slot"], unit, cities, f"{case['options']:#x},{case['rules_word']:#x},{case['turn']},{case['civ_word']:#x}",
        f"{case['domain']},{case['own_distance']},{case['own']},{case['role']},{case['counter']},{case['flags']:#x},"
        f"{case['flags_city']:#x}", "->", stop, frame]))


HEADER = (
    "# unit AI prologue part F, 0x50fc6d -> 0x50fd77: slot unit(slot,type,owner,x,y) cities(x,y,owner; slots from 1) "
    "globals(0x607640, 0x5f5e50, turn 0x607648, treaty word [1][3]) inputs(domain, own distance, own city -0x3c, role, counter, unit word +6, "
    "own city flags) -> stop frame_writes\n")


def run(binary, count, seed=5665):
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
              "routines": "0x50ee31 (unit AI) from 0x50fc6d to 0x50fd77",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
