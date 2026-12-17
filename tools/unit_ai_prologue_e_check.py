#!/usr/bin/env python3
"""The original unit AI's prologue, part E (#560, #561, #114): `0x50ee31` from `0x50fa48` to `0x50fc6d`.

The probe class of part B again: the unit AI is entered at `0x50fa48` from a sentinel-filled frame with the locals this block reads (the health
class `-0xd4`, the domain `-0x144`, the effective role `-0xe0`, the unit `-0x168`, the zone-of-control mark `-0x158`, the own-city distance `-0x38`,
the reputation flag `-0xec`, the fortress mark `-0xb8`, the tile's terrain `-0x7c`), and stops at `0x50fc6d` (the next block) or at the shared
tails the block leaves by (`0x51b292`, `0x51b28d`, `0x51b288`, `0x51b283`, `0x51b27e`). A write hook on the frame lists every local written.
Every callee runs unchanged, the go-home routine `0x4a3a6f` (ported: `engine::go_home`) and the stack sum `0x56b64b` among them. The
movement allowance `0x568da2` and the moves left `0x568f99` are read natively before the run (the engine's inputs). Land and sea units
only (air units are `engine::go_home`'s own business). The vectors hold synthetic maps and numbers only.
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

ALLOWANCE, MOVES_LEFT, MOVE_UNIT = 0x568DA2, 0x568F99, 0x5F5EB8


class Original(ub.Original):
    ENTRY = 0x50FA48
    STOPS = {0x51B292: "51b292", 0x51B28D: "51b28d", 0x51B288: "51b288", 0x51B283: "51b283", 0x51B27E: "51b27e",
             0x50FC6D: "50fc6d"}
    STUB_GOTO = False


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    mover["type"] = rng.choice(au.LAND + au.SHIPS)
    mover["spent"] = rng.choice((0, 0, 1, 2, 3, 6, 30))
    domain = au.UNIT_TYPES[mover["type"]][0]
    # More of the mover's own cities, some on its tile.
    case["health"] = rng.choice((0, 1, 2, 3, 3, 2, 3))
    case["domain"] = domain if rng.random() < 0.9 else rng.choice((0, 1, 2))
    case["role"] = rng.choice((0, 1, 2, 2, 4, 4, 5, 9, 0x15))
    case["zoc"] = rng.choice((0, 0, 1))
    case["own_distance"] = rng.choice((0, 3, 8, 9, 14))
    case["ec"] = rng.choice((0, 0, 0, 1))
    case["fortress"] = rng.choice((0, 0, 1))
    case["tile_terrain"] = rng.choice((0, 1, 3, 4, 5, 8, 9))
    case["flags"] = rng.choice((0, 0x100, 0x100, 0x8, 0x108, rng.randrange(0x10000)))
    case["move_unit"] = rng.choice((3, 3, 1, 6))
    # Cities of the mover's civ, so that the go-home routine finds a refuge.
    spots = [t for t in ap.near(rng, mover["at"], 6) if t not in {u["at"] for u in case["units"]}]
    for t in rng.sample(spots, k=min(len(spots), rng.choice((0, 1, 2, 3)))):
        case["cities"].append({"at": t, "owner": mover["owner"], "airport": False, "lifted": False})
    # A third of the contexts aim at the land unit's rest test: class 3, land, role 0 or 1, a good tile, the zone-of-control mark
    # set, a small move unit, and an own-city distance at the threshold.
    if rng.random() < 0.35:
        case["health"], case["domain"], case["role"] = 3, 0, rng.choice((0, 0, 1))
        case["zoc"], case["ec"] = 1, 0
        case["flags"], case["move_unit"] = 0x100, 1
        case["own_distance"] = rng.choice((7, 8, 9, 10))
    # A quarter aim at the sea unit's go-home: class 2, a ship, role 2 or 4, with few moves left.
    if rng.random() < 0.25:
        mover["type"] = rng.choice(au.SHIPS)
        mover["spent"] = rng.randrange(0, 16)
        case["health"], case["domain"], case["role"] = 2, 2, rng.choice((2, 4))
    # Own units on the mover's tile (stack counts 1..3).
    slot = max(u["slot"] for u in case["units"]) + 1
    for _ in range(rng.choice((0, 0, 1, 1, 2))):
        if slot < au.SLOTS:
            case["units"].append({"type": rng.choice(au.LAND + au.SHIPS), "owner": mover["owner"], "at": mover["at"],
                                  "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0, "veteran": 0, "slot": slot})
            case["placement"].append(slot)
            slot += 1
    rng.shuffle(case["placement"])
    case["slot0"] = 0
    case["types_roles"] = [rng.choice((0, 1, 2, 4, 5)) for _ in au.UNIT_TYPES]
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    at = mover["at"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 6, case["flags"], "<H")
    o.w(base + 0x11, 0xFF, "<B")
    o.w(base + 0x0E, 0, "<B")
    o.w(MOVE_UNIT, case["move_unit"], "<B")
    o.w(ua.HUMANS, case["humans"], "<B")
    case["type_roles"] = {}
    for k, typ in enumerate(sorted(au.UNIT_TYPES)):
        o.w(au.TYPES + 40 * typ + 0x12, case["types_roles"][k], "<B")
        case["type_roles"][typ] = case["types_roles"][k]
    case["defense"] = o.r(sea.TERRAIN + 24 * case["tile_terrain"] + 1, "<B")
    case["moves0"] = o.call(MOVES_LEFT, mover["slot"])
    case["allowance"] = o.call(ALLOWANCE, mover["slot"])
    locals_ = {0xD4: case["health"], 0x144: case["domain"], 0xE0: case["role"], 0x168: mover["slot"],
               0x158: case["zoc"], 0x38: case["own_distance"], 0xEC: case["ec"], 0xB8: case["fortress"],
               0x7C: case["tile_terrain"], 0x180: mover["owner"], 0xD0: at[0], 0xE4: at[1], 0x104: mover["type"]}
    stop = o.run_part(locals_)
    after = (o.r(base + 0x11, "<B"), o.r(base + 0x0E, "<B"), o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h"),
             o.r(base + 0x0A, "<B"))
    return encode(case, stop, o, after), stop


def encode(case, stop, o, after):
    mover = case["units"][0]
    j = ua.j
    units = j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 3, '<B'):x}"
        for t in sea.tiles_on_map())
    links = j(f"{u['slot']}:{o.r(au.UNITS + 40 * u['slot'] + 0x1A, '<h')}:{o.r(au.UNITS + 40 * u['slot'] + 0x1C, '<h')}"
              for u in case["units"])
    roles = j(f"{t},{r},{au.UNIT_TYPES[t][0]}" for t, r in sorted(case["type_roles"].items()))
    frame = j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    words = ",".join(f"{w:x}" for _k, w in sorted(case["all_words"].items())) if "all_words" in case else "-"
    return " ".join(map(str, [
        mover["slot"], units, cities, tiles, links, roles, case["humans"],
        f"{case['health']},{case['domain']},{case['role']},{case['zoc']},{case['own_distance']},{case['ec']},{case['fortress']},"
        f"{case['defense']},{case['move_unit']}",
        f"{case['flags']:#x},{case['moves0']},{case['allowance']},{mover['spent']}", "->", stop, frame,
        ",".join(map(str, after))]))


HEADER = (
    "# unit AI prologue part E, 0x50fa48 -> 0x50fc6d: slot units(slot,type,owner,x,y) cities(x,y,owner) tiles(flags byte, owner nibble, "
    "terrain, landmass) links(slot:prev:next) type_roles(type,role,domain) humans inputs(health, domain, role, zoc, own distance, rep flag, "
    "fortress, terrain defense, move unit 0x5f5eb8) unit(word +6, moves left, allowance, spent +0xa) -> stop frame_writes "
    "unit_after(orders, +0xe, goto x, goto y, +0xa)\n")


def run(binary, count, seed=5664):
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
              "routines": "0x50ee31 (unit AI) from 0x50fa48 to 0x50fc6d; callees run unchanged",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
