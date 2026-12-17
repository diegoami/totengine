#!/usr/bin/env python3
"""The original unit AI's prologue, part D (#560, #561): `0x50ee31` from `0x50f88e` to `0x50fa48`.

The probe of part C with another entry and stops (`0x51b297`, `0x50fa48`): the unit AI is entered at `0x50f88e` from a
sentinel-filled frame with the locals this block reads (health class `-0xd4`, unit `-0x168`, civ `-0x180`, reputation flag
`-0xec`, domain `-0x144`, own-city distance `-0x38`, the zone-of-control mark `-0x158`, the landmass counter `-0xf4`,
the tile `-0xd0`/`-0xe4`), the unit's record (`+0xa`, `+0xb`, `+0xc`), the human mask `0x60765b` and the types' role bytes. A
write hook on the frame lists every local written. `0x56b64b` (the stack count, mode 2) and `0x56b0d3` run unchanged.

What it does: a damaged unit that has not moved, with no reputation flag, may go to heal (`+0xe = 100`, `-0xc4 = 8`, exit `0x51b297`)
by the tests a sea unit meets (alone in its stack; class 1, or damage / 2 not above half the own-city distance; the unit's `+0xb` and
the human mask), a role equal to the landmass counter (not for sea), and by the domain's own test (a land unit: no zone-of-control
mark; others: no foreign unit beside it, `0x56b0d3`), which is stored in `-0x18c`. The vectors hold synthetic maps and numbers only.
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
    ENTRY = 0x50F88E
    STOPS = {0x51B297: "51b297", 0x50FA48: "50fa48"}


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    # Some units of the mover's own stack.
    slot = max(u["slot"] for u in case["units"]) + 1
    for _ in range(rng.choice((0, 0, 1, 2))):
        if slot < au.SLOTS:
            case["units"].append({"type": rng.choice(sorted(au.UNIT_TYPES)), "owner": mover["owner"],
                                  "at": mover["at"], "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0,
                                  "veteran": 0, "slot": slot})
            case["placement"].append(slot)
            slot += 1
    gate = rng.random() < 0.6
    case["health"] = rng.choice((1, 2, 3)) if gate else rng.choice((0, 1, 2, 3))
    case["ec"] = 0 if gate else rng.choice((0, 0, 1))
    case["domain"] = rng.choice((0, 0, 1, 2, 2)) if gate else rng.choice((0, 1, 2, 3))
    case["own_distance"] = rng.choice((0, 1, 2, 5, 9, 12, 20, 40, 9999, -1, -2, -5, -9))
    case["zoc"] = rng.choice((0, 0, 1))
    case["spent_b"] = 0 if gate else rng.choice((0, 0, 1))
    case["byte_b"] = rng.choice((0, 0, 1, 2, 4))
    case["damage"] = rng.choice((0, 1, 2, 3, 5, 8, 9, 10, 20))
    case["roles"] = [rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 9)) for _ in au.UNIT_TYPES]
    k = sorted(au.UNIT_TYPES).index(mover["type"])
    case["counter"] = case["roles"][k] if rng.random() < 0.4 else rng.choice((0, 1, 5, 9))
    if gate and rng.random() < 0.6:
        case["humans"] = rng.choice((0, 0, 0x01, 0x02, 0x04, 0xFF))
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 0x0A, case["spent_b"], "<B")
    o.w(base + 0x0B, case["byte_b"], "<B")
    o.w(base + 0x0C, case["damage"], "<B")
    o.w(base + 0x0E, 0, "<B")
    case["type_roles"] = {}
    for k, typ in enumerate(sorted(au.UNIT_TYPES)):
        o.w(au.TYPES + 40 * typ + 0x12, case["roles"][k], "<B")
        case["type_roles"][typ] = case["roles"][k]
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
               0x158: case["zoc"], 0xF4: case["counter"], 0x104: mover["type"]}
    stop = o.run_part(locals_)
    return encode(case, stop, o, base), stop


def encode(case, stop, o, base):
    mover = case["units"][0]
    units = ub.j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    tiles = ",".join(f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}2"
                     for t in sea.tiles_on_map())
    words = ",".join(f"{w:x}" for _k, w in sorted(case["all_words"].items()))
    roles = ub.j(f"{t},{r}" for t, r in sorted(case["type_roles"].items()))
    frame = ub.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    return " ".join(map(str, [
        mover["slot"], units, words, tiles, roles, case["humans"],
        f"{case['health']},{case['ec']},{case['domain']},{case['own_distance']},{case['zoc']},{case['counter']}",
        f"{case['spent_b']},{case['byte_b']},{case['damage']}", "->", stop, frame, o.r(base + 0x0E, "<B")]))


HEADER = (
    "# unit AI prologue part D, 0x50f88e -> 0x50fa48: slot units(slot,type,owner,x,y) treaty_words(64 hex) tiles(flags byte, owner "
    "nibble, terrain digit) type_roles(type,role) humans inputs(health -0xd4, rep flag -0xec, domain -0x144, own distance -0x38, "
    "zoc -0x158, counter -0xf4) unit(+0xa, +0xb, +0xc) -> stop frame_writes unit_byte_e_after\n")


def run(binary, count, seed=5663):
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
              "routines": "0x50ee31 (unit AI) from 0x50f88e to 0x50fa48; callees run unchanged",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
