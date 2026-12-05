#!/usr/bin/env python3
"""Original moves into an undefended enemy city: who captures it (#564).

Executes the unpatched civ2.bak unit move 0x54c69b(unit, direction, 3) under
Unicorn, on the harness and synthetic map of tools/air_units_check.py, for a
civ 1 unit stepping from an adjacent tile into a city of civ 2 that no unit
defends. The mover is a land unit, a helicopter-like air unit (range 0),
another air unit (range 1, 2 or 4) or a ship (from the ocean), perhaps
damaged, veteran or part-way through its movement, always with movement
left (a damaged ship has not moved yet).

The capture routine 0x53c765(city, civ, mode) is replaced: the probe records
its arguments and the mover's state at the call (CAPTURE), and returns
without capturing. The rest of the move routine runs unmodified: branch
0x54e6e8 sends land units and range-0 air units down the land path, any
other unit is refused (OCCUPY for attack values below 99); the unit enters
the city (0x569f41) and its damage byte is set to 0 (0x54fe75) just before
the capture call. Everything after the capture routine, which the original
would run on a captured city, is outside this probe. The vectors hold
synthetic maps and numbers only.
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
import sea_transport_check as sea  # noqa: E402

CAPTURE = 0x53C765
LOCAL, ENEMY = au.LOCAL, au.ENEMY
MOVERS = {"land": au.LAND, "helicopter": [42], "aircraft": [40, 41, 43, 45], "ship": au.SHIPS}


class Original(au.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._capture, begin=CAPTURE, end=CAPTURE)
        self.mover = None

    def _capture(self, cpu, _address, _size, _):
        city, civ, mode = struct.unpack("<iii", cpu.mem_read(cpu.reg_read(self.sp) + 4, 12))
        state = ",".join(map(str, au.unit_state(self, self.mover)[1:]))
        self.popups.append(f"CAPTURE:{city}:{civ}:{mode}:{state}")
        self._return(cpu, 0)


def random_case(rng, kind):
    while True:
        origin = (rng.randrange(5, 15), rng.randrange(5, 15))
        if (origin[0] + origin[1]) % 2 == 0:
            break
    direction = rng.randrange(8)
    dest = (origin[0] + au.DX[direction], origin[1] + au.DY[direction])
    terrain = {t: au.OCEAN for t in sea.tiles_on_map()}
    for t in sea.window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < 0.6 else au.OCEAN
    terrain[dest] = rng.randrange(10)
    typ = rng.choice(MOVERS[kind])
    domain, moves, rng_range = au.UNIT_TYPES[typ][:3]
    terrain[origin] = au.OCEAN if domain == 2 else (rng.randrange(10) if domain == 0 or
                                                    rng.random() < 0.6 else au.OCEAN)
    full = 3 * moves
    hp = 10 * au.UNIT_TYPES[typ][5]
    units = [{"type": typ, "owner": LOCAL, "at": origin, "orders": rng.choice((0xFF, 0xFF, 3, 2)),
              "spent": rng.choice((0, 0, full - 3, rng.randrange(full))),
              "counter": rng.randrange(rng_range + 1) if rng_range else 0,
              "damage": rng.choice((0, 0, rng.randrange(1, hp))),
              "veteran": int(rng.random() < 0.2)}]
    if domain == 2 and units[0]["damage"]:
        # Damage cuts a ship's movement; the game moves only units with
        # movement left, so a damaged ship starts its turn here.
        units[0]["spent"] = 0
    if rng.random() < 0.3 and domain != 2:
        # A friendly unit left behind on the origin tile.
        units.append({"type": rng.choice(au.LAND), "owner": LOCAL, "at": origin, "orders": 0xFF,
                      "spent": 0, "counter": 0, "damage": 0, "veteran": 0})
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    return {"kind": kind, "variant": "empty_city", "terrain": terrain, "units": units,
            "placement": [u["slot"] for u in units], "direction": direction, "improvement": 0,
            "city_owner": ENEMY, "dest_owner": ENEMY, "origin_improvement": 0,
            "origin_city": False, "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6),
            "humans": rng.choice((2, 2, 6))}


def run_case(o, case):
    dest = au.setup(o, case)
    mover = case["units"][0]
    o.mover = mover["slot"]
    before = {"origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
    result = o.call(sea.MOVE, mover["slot"], case["direction"], 3)
    after = {u["slot"]: au.unit_state(o, u["slot"]) for u in case["units"]}
    return au.encode(case, before, {
        "result": result, "popups": o.popups, "draws": o.draws, "seed": o.seed, "units": after,
        "origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest),
        "owner": o.r(sea.TILE_BASE + sea.stored(*dest) * 6 + 5, "<B") >> 4})


KINDS = ("land", "helicopter", "helicopter", "aircraft", "ship")
HEADER = au.HEADER.replace(
    "-> result popups", "-> result popups(CAPTURE:city:civ:mode:x,y,orders,spent,damage,counter,"
    "moved at the capture call)")


def run(binary, count, seed=5642):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng, KINDS[i % len(KINDS)])) for i in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=500, help="contexts, the kinds in turn")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    kinds = {k: sum(1 for line in lines if line.startswith(k + " ")) for k in dict.fromkeys(KINDS)}
    captures = {k: sum(1 for line in lines if line.startswith(k + " ") and "CAPTURE:" in line)
                for k in kinds}
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x54c69b (flags 3) into an undefended city of another civ",
        "replacement_callees": {
            "as tools/air_units_check.py": "its harness's replacements",
            "0x53c765": "city capture: records CAPTURE:city:civ:mode and the mover's state, "
                        "returns 0 without capturing",
        },
        "cases": len(lines),
        "kinds": kinds,
        "captures": captures,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": len(lines), "kinds": kinds, "captures": captures,
                      "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
