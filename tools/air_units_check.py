#!/usr/bin/env python3
"""Original air units: movement, fuel, crashes, refuelling and attacks (#564).

Executes the unpatched civ2.bak unit move 0x54c69b(unit, direction, 3) under
Unicorn on synthetic contexts, as tools/unit_loss_check.py does for ships and
battles (same map, terrain tables, game flag 0x10, CRT recurrence and replaced
callees). Air units keep a turns-aloft counter in unit byte +0x0f (the byte
settlers use for terrain work); the type's range is type byte +0x0b. The
contexts are:

* fly     - an air unit of civ 1 (Fighter, Bomber, Helicopter, missile or
            Stealth-like probe types, perhaps damaged, with any counter up to
            its range) steps onto an adjacent tile: land or ocean, empty or
            holding a city of civ 1, an airbase (any owner), a fortress or a
            road, or civ 1 ships (a Carrier, a Submarine, another ship), land
            units or air units; enemy land units may stand next to the origin
            and the destination (zones of control);
* skip    - the same unit is moved in place (direction -1: Skip Turn,
            0x547530) on such a tile;
* attack  - the air unit attacks civ 2 land, sea or air units on an adjacent
            tile (in the open, in a city of civ 2, on an airbase), or flies
            at an undefended city of civ 2 (not a helicopter: one captures
            the city, branch 0x54e6e8, outside this probe), perhaps after
            having moved and with any counter;
* ground  - a civ 1 land unit or ship steps onto a tile that holds only
            civ 2 air units (perhaps with ground units);
* carrier - a civ 1 Carrier or Submarine, with civ 1 air units on its tile
            under various orders, sails one step.

Every unit is seen by every civ (unit byte +0x0b = 0xff): the original
silently stops a human's move onto a lone enemy Submarine it has not seen
(0x54d4df), a visibility rule this probe leaves out. Replaced callees are
those of tools/unit_loss_check.py and the AI city alert (declared in the
report). The probe types mirror the Original rules' air rows; the vectors
hold synthetic maps and numbers only.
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
import sea_transport_check as sea  # noqa: E402
import unit_loss_check as ul  # noqa: E402

UNITS, TYPES = sea.UNITS, sea.TYPES
W = H = 20
OCEAN = 10
SLOTS = 16
LOCAL, ENEMY = 1, 2
DX, DY = sea.DX, sea.DY
CITY_SLOT = 1
ATTACK_AIR, CARRIER, SUBMARINE, MISSILE, PARADROP = 0x10, 0x80, 0x08, 0x1000, 0x100
# Probe unit types: id -> (domain, moves, range, attack, defense, hp, firepower, hold, flags).
UNIT_TYPES = {
    20: (0, 1, 0, 1, 1, 1, 1, 0, 0),
    21: (0, 1, 0, 4, 2, 1, 1, 0, 0),
    22: (0, 2, 0, 2, 3, 2, 1, 0, 0),
    23: (0, 1, 0, 6, 4, 2, 1, 0, PARADROP),
    30: (2, 4, 0, 4, 2, 2, 1, 3, 0),
    31: (2, 5, 0, 1, 9, 4, 2, 0, CARRIER | 1),
    32: (2, 3, 0, 10, 2, 3, 2, 0, SUBMARINE | 1),
    40: (1, 10, 1, 4, 3, 2, 2, 0, ATTACK_AIR | 1),  # Fighter
    41: (1, 8, 2, 12, 1, 2, 2, 0, 1),  # Bomber
    42: (1, 6, 0, 10, 3, 2, 2, 0, 0x4001),  # Helicopter
    43: (1, 14, 1, 8, 4, 2, 2, 0, ATTACK_AIR | 1),  # Stealth Fighter
    44: (1, 12, 1, 18, 0, 1, 3, 0, MISSILE),  # Cruise Missile
    45: (1, 8, 4, 8, 8, 2, 2, 0, 0),  # Extra Air
}
LAND = [t for t, v in UNIT_TYPES.items() if v[0] == 0]
SHIPS = [t for t, v in UNIT_TYPES.items() if v[0] == 2]
AIR = [t for t, v in UNIT_TYPES.items() if v[0] == 1]
KINDS = ("fly", "skip", "attack", "ground", "carrier")
DEST_VARIANTS = ("open", "open", "city", "airbase", "fortress", "road", "carrier", "submarine",
                 "ship", "land units", "air units")
IMPROVEMENTS = {"open": 0, "city": 0, "airbase": 0x42, "fortress": 0x40, "road": 0x10}
ORDERS = (0xFF, 0xFF, 3, 3, 2, 1)


AI_ALERT = 0x434D81


class Original(ul.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._alert, begin=AI_ALERT, end=AI_ALERT)

    def _alert(self, cpu, _address, _size, _):
        city, code = struct.unpack("<ii", cpu.mem_read(cpu.reg_read(self.sp) + 4, 8))
        self.popups.append(f"ALERT:{city}:{code}")
        self._return(cpu, 0)


def full_moves(typ):
    return 3 * UNIT_TYPES[typ][1]


def random_case(rng, kind):
    origin = (rng.randrange(5, 15), rng.randrange(5, 15))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1, origin[1])
    direction = -1 if kind == "skip" else rng.randrange(8)
    dest = origin if direction < 0 else (origin[0] + DX[direction], origin[1] + DY[direction])
    terrain = {t: OCEAN for t in sea.tiles_on_map()}
    for t in sea.window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < 0.6 else OCEAN
    units = []

    def unit(typ, owner, at, orders=0xFF, spent=0, counter=0, damage=0):
        units.append({"type": typ, "owner": owner, "at": at, "orders": orders, "spent": spent,
                      "counter": counter, "damage": damage, "veteran": int(rng.random() < 0.2)})

    variant = rng.choice(DEST_VARIANTS)
    improvement = IMPROVEMENTS.get(variant, 0)
    city_owner = -1
    dest_owner = rng.choice((15, 15, LOCAL, ENEMY))
    if kind in ("fly", "skip", "attack"):
        typ = rng.choice(AIR)
        rng_range = UNIT_TYPES[typ][2]
        moves = full_moves(typ)
        spent = rng.choice((0, 0, moves - 3, moves - 3, moves - 1, rng.randrange(moves)))
        damage = rng.choice((0, 0, 0, rng.randrange(10 * UNIT_TYPES[typ][5])))
        unit(typ, LOCAL, origin, 0xFF, spent, rng.randrange(rng_range + 1) if rng_range else 0, damage)
        if variant == "city" and kind != "attack":
            city_owner = LOCAL
            terrain[dest] = rng.randrange(10)
        elif variant in ("airbase", "fortress", "road"):
            terrain[dest] = rng.randrange(10)
        if kind in ("fly", "skip"):
            if variant in ("carrier", "submarine", "ship"):
                terrain[dest] = OCEAN
                ship = {"carrier": 31, "submarine": 32, "ship": 30}[variant]
                unit(ship, LOCAL, dest, rng.choice(ORDERS))
                for _ in range(rng.choice((0, 0, 1, 2))):
                    unit(rng.choice(AIR), LOCAL, dest, rng.choice(ORDERS))
            elif variant == "land units":
                terrain[dest] = rng.randrange(10)
                for _ in range(rng.choice((1, 2))):
                    unit(rng.choice(LAND), LOCAL, dest, rng.choice(ORDERS))
            elif variant == "air units":
                for _ in range(rng.choice((1, 2))):
                    unit(rng.choice(AIR), LOCAL, dest, rng.choice(ORDERS))
            if kind == "fly":
                # Enemy land units beside the origin and the destination (zones of control).
                for _ in range(rng.choice((0, 0, 1, 2))):
                    near = [t for t in sea.window(origin) if terrain[t] != OCEAN
                            and t not in (origin, dest) and abs(t[0] - dest[0]) <= 2
                            and abs(t[1] - dest[1]) <= 2]
                    if near:
                        unit(rng.choice(LAND), ENEMY, rng.choice(near))
        else:  # attack
            # Only the airbase target carries an improvement: a city tile with
            # a fortress (0x02 | 0x40) would read as an airbase (0x42).
            improvement = 0
            target = rng.choice(("land", "land", "sea", "air", "city", "airbase", "mixed",
                                 "empty city"))
            if target == "empty city":
                # A helicopter (range 0) would capture the city through
                # 0x53c765 (branch 0x54e6e8), outside this probe.
                if units[0]["type"] == 42:
                    units[0]["type"] = rng.choice([t for t in AIR if t != 42])
                terrain[dest] = rng.randrange(10)
                city_owner = ENEMY
            elif target == "sea":
                terrain[dest] = OCEAN
                unit(rng.choice(SHIPS), ENEMY, dest)
            else:
                if target != "air" or rng.random() < 0.5:
                    terrain[dest] = rng.randrange(10)
                if target == "city":
                    city_owner = ENEMY
                if target == "airbase":
                    improvement = 0x42
                if target in ("air", "mixed", "airbase"):
                    for _ in range(rng.choice((1, 2))):
                        unit(rng.choice(AIR), ENEMY, dest)
                if target != "air" and terrain[dest] != OCEAN:
                    for _ in range(rng.choice((1, 2))):
                        unit(rng.choice(LAND), ENEMY, dest)
                if not any(u["at"] == dest for u in units):
                    unit(rng.choice(AIR), ENEMY, dest)
            variant = "attack " + target
        # The tile the mover starts on: a city, an airbase or a Carrier; a
        # skip stays on the variant's tile instead.
        start = "field" if kind == "skip" else rng.choice(("field", "field", "city", "airbase",
                                                             "carrier"))
        if start == "carrier":
            terrain[origin] = OCEAN
            unit(31, LOCAL, origin, rng.choice(ORDERS))
        elif start in ("city", "airbase"):
            terrain[origin] = rng.randrange(10)
        origin_improvement = 0x42 if start == "airbase" else 0
        origin_city = start == "city"
        if kind == "skip":
            # dest is the origin: the variant's improvement and city are its own.
            variant = "skip " + variant
    elif kind == "ground":
        improvement = 0
        mover = rng.choice(LAND + SHIPS[:1])
        land = mover in LAND
        moves = full_moves(mover)
        unit(mover, LOCAL, origin, 0xFF, rng.choice((0, 0, rng.randrange(moves))))
        terrain[origin] = rng.randrange(10) if land else OCEAN
        if land and rng.random() < 0.7:
            terrain[dest] = rng.randrange(10)
        for _ in range(rng.choice((1, 1, 2))):
            unit(rng.choice(AIR), ENEMY, dest)
        if terrain[dest] != OCEAN and rng.random() < 0.3:
            unit(rng.choice(LAND), ENEMY, dest)
        elif terrain[dest] == OCEAN and rng.random() < 0.3:
            unit(rng.choice(SHIPS), ENEMY, dest)
        if rng.random() < 0.2 and terrain[dest] != OCEAN:
            city_owner = ENEMY
        variant = "ground"
        origin_improvement, origin_city = 0, False
    else:  # carrier
        improvement = 0
        ship = rng.choice((31, 31, 32))
        terrain[origin] = OCEAN
        terrain[dest] = OCEAN if rng.random() < 0.8 else rng.randrange(10)
        if terrain[dest] != OCEAN:
            city_owner = LOCAL
        unit(ship, LOCAL, origin, 0xFF, rng.choice((0, 0, 3)))
        for _ in range(rng.choice((1, 2, 3))):
            typ = rng.choice(AIR)
            unit(typ, LOCAL, origin, rng.choice(ORDERS), rng.choice((0, 0, full_moves(typ))),
                 rng.randrange(UNIT_TYPES[typ][2] + 1) if UNIT_TYPES[typ][2] else 0)
        if rng.random() < 0.3:
            unit(rng.choice(LAND), LOCAL, origin, 3)
        variant = "carrier"
        origin_improvement, origin_city = 0, False
    # A city's tile is owned by the city's owner, as in every real game.
    if city_owner >= 0:
        dest_owner = city_owner
    elif kind == "skip" and origin_city:
        dest_owner = LOCAL
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    slots = rng.sample(range(2, SLOTS), len(units))
    for slot, u in zip(slots, units):
        u["slot"] = slot
    return {"kind": kind, "variant": variant, "terrain": terrain, "units": units,
            "placement": [units[i]["slot"] for i in order], "direction": direction,
            "improvement": improvement, "city_owner": city_owner, "dest_owner": dest_owner,
            "origin_improvement": origin_improvement, "origin_city": origin_city,
            "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6),
            "humans": rng.choice((2, 2, 6))}


def setup(o, case):
    o.reset()
    o.w(0x5F5EB8, 3, "<B")
    o.w(ul.TRIREME_CHANCE, 2, "<B")
    o.cpu.mem_write(ul.WONDER_CITY, b"\xff\xff" * 28)
    o.w(ul.EVENTS_ON, 1, "<i")
    o.w(sea.GAME_FLAGS, 0x10, "<H")
    o.w(0x607658, case["difficulty"], "<B")
    o.w(sea.MAP_W, W, "<h")
    o.w(sea.MAP_H, H, "<h")
    o.w(sea.MAP_AREA, (W // 2) * H, "<h")
    o.w(sea.CUR_MAP, 0, "<i")
    o.w(sea.TILES, sea.TILE_BASE, "<I")
    o.w(sea.TURN, 37, "<h")
    for terrain, cost in enumerate(sea.MOVE_COST):
        o.w(sea.TERRAIN + 24 * terrain, cost, "<B")
        o.w(sea.TERRAIN + 24 * terrain + 1, ul.DEFENSE[terrain], "<B")
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, sea.HEAP + 0x400 * civ, "<I")
    tiles = bytearray((W // 2) * H * 6)
    for t in sea.tiles_on_map():
        off = sea.stored(*t) * 6
        tiles[off] = case["terrain"][t]
        tiles[off + 3] = 1 if case["terrain"][t] != OCEAN else 2
        tiles[off + 4] = 0xFF
        tiles[off + 5] = 0xF0
    mover = case["units"][0]
    origin = mover["at"]
    d = case["direction"]
    dest = origin if d < 0 else (origin[0] + DX[d], origin[1] + DY[d])
    tiles[sea.stored(*origin) * 6 + 1] |= case["origin_improvement"]
    tiles[sea.stored(*dest) * 6 + 1] |= case["improvement"]
    cities = []
    if case["origin_city"]:
        cities.append((origin, LOCAL))
    if case["city_owner"] >= 0 and not (dest == origin and case["origin_city"]):
        cities.append((dest, case["city_owner"]))
    o.cpu.mem_write(sea.CITIES, bytes(92 * 8))
    o.w(sea.CITY_COUNT, 8, "<h")
    for i, (at, owner) in enumerate(cities):
        tiles[sea.stored(*at) * 6 + 1] |= 0x02
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, *at, 0)
        rec[0x0A], rec[0x0B] = owner, 3
        rec[0x0F + owner] = 1
        struct.pack_into("<I", rec, 0x56, 901 + i)
        o.cpu.mem_write(sea.CITIES + 92 * (CITY_SLOT + i), bytes(rec))
    o.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
    for typ, (domain, moves, rng_range, attack, defense, hp, fp, hold, flags) in UNIT_TYPES.items():
        rec = bytearray(40)
        struct.pack_into("<I", rec, 4, flags)
        rec[9], rec[10], rec[0x0B] = domain, 3 * moves, rng_range
        rec[0x0C], rec[0x0D], rec[0x0E], rec[0x0F] = attack, defense, 10 * hp, fp
        rec[0x11] = hold
        o.cpu.mem_write(TYPES + 40 * typ, bytes(rec))
    o.cpu.mem_write(UNITS, bytes(40 * SLOTS))
    o.w(0x607660, SLOTS, "<h")
    o.w(0x607666, SLOTS, "<h")
    o.w(0x67A6E0, LOCAL, "<i")
    o.w(0x607655, LOCAL, "<B")
    o.w(sea.HUMAN_MASK, case["humans"], "<B")
    o.w(0x607657, 0, "<B")
    by_slot = {u["slot"]: u for u in case["units"]}
    for slot in case["placement"]:
        u = by_slot[slot]
        rec = bytearray(40)
        struct.pack_into("<hh", rec, 0, -1, -1)
        rec[8], rec[9], rec[0x0D], rec[0x12] = u["type"], u["owner"], 0xFF, 0xFF
        # Seen by every civ (+0x0b): a lone enemy Submarine a human has not
        # seen stops the move silently (0x54d4df), a visibility rule outside
        # this probe.
        rec[0x0B] = 0xFF
        if u["veteran"]:
            struct.pack_into("<H", rec, 6, 0x2000)
        struct.pack_into("<hh", rec, 0x14, -1, -1)
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + slot)
        o.cpu.mem_write(UNITS + 40 * slot, bytes(rec))
        o.call(sea.PLACE, slot, *u["at"], 0, 0)
        base = UNITS + 40 * slot
        o.w(base + 10, u["spent"], "<B")
        o.w(base + 0x0C, u["damage"], "<B")
        o.w(base + 0x0F, u["counter"], "<b")
        o.w(base + 0x11, u["orders"], "<B")
    o.w(sea.TILE_BASE + sea.stored(*dest) * 6 + 5, case["dest_owner"] << 4, "<B")
    o.w(sea.ACTIVE, mover["slot"], "<h")
    o.seed = case["seed"]
    return dest


def unit_state(o, slot):
    base = UNITS + 40 * slot
    if not o.r(base + 0x1E, "<I"):
        return (0,)
    return (1, o.r(base, "<h"), o.r(base + 2, "<h"), o.r(base + 0x11, "<B"), o.r(base + 10, "<B"),
            o.r(base + 0x0C, "<B"), o.r(base + 0x0F, "<b"), int(o.r(base + 6, "<H") & 0x40 != 0))


def run_case(o, case):
    dest = setup(o, case)
    mover = case["units"][0]
    before = {"origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
    result = o.call(sea.MOVE, mover["slot"], case["direction"], 3)
    after = {u["slot"]: unit_state(o, u["slot"]) for u in case["units"]}
    return encode(case, before, {
        "result": result, "popups": o.popups, "draws": o.draws, "seed": o.seed, "units": after,
        "origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest),
        "owner": o.r(sea.TILE_BASE + sea.stored(*dest) * 6 + 5, "<B") >> 4})


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, before, outcome):
    mover = case["units"][0]
    terrain = "".join("0123456789o"[case["terrain"][t]] for t in sea.window(mover["at"]))
    units = joined(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},{u['orders']},"
                   f"{u['spent']},{u['damage']},{u['counter']},{u['veteran']}" for u in case["units"])
    after = joined(",".join(map(str, (s, *state))) for s, state in sorted(outcome["units"].items()))
    tiles = (f"{case['origin_improvement']},{int(case['origin_city'])},{case['improvement']},"
             f"{case['city_owner']},{case['dest_owner']}")
    return " ".join(map(str, [
        case["kind"], case["variant"].replace(" ", "_"), terrain, tiles, mover["slot"],
        case["direction"], case["seed"], f"{case['difficulty']},{case['humans']}", units,
        joined(before["origin"]), joined(before["dest"]),
        outcome["result"], joined(outcome["popups"]), outcome["draws"], outcome["seed"], after,
        joined(outcome["origin"]), joined(outcome["dest"]), outcome["owner"]]))


HEADER = (
    "# kind variant terrain(the mover's 9x9 window, on-map tiles row-major, 'o' ocean; ocean elsewhere) "
    "origin_improvement,origin_city(civ 1),dest_improvement,dest_city_owner(-1 none),dest_owner(15 none) "
    "mover direction(-1 in place) crt_seed difficulty,human_mask "
    "units(slot,type,owner,x,y,orders,spent,damage,counter,veteran; mover first) origin_stack dest_stack "
    "-> result popups rand_draws crt_after "
    "units_after(slot,alive[,x,y,orders,spent,damage,counter,moved(flags 0x40)]) origin_stack dest_stack dest_owner\n"
    "# civ 1 is the local human player; civ 2 an AI unless human_mask says so; game flags 0x10. types: "
    + " ".join(f"{t}:domain{d},moves{m},range{r},a{a},d{df},h{h},f{f},hold{hd},flags{fl:#x}"
               for t, (d, m, r, a, df, h, f, hd, fl) in UNIT_TYPES.items())
    + "\n# terrain move costs: " + ",".join(map(str, sea.MOVE_COST))
    + "\n# terrain defence: " + ",".join(map(str, ul.DEFENSE)) + "\n")


def run(binary, count, seed=5640):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng, KINDS[i % len(KINDS)])) for i in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=1000, help="contexts, the kinds in turn")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x54c69b (flags 3; direction -1 is Skip Turn 0x547530), reaching the battle 0x541425",
        "placement": "0x569856",
        "replacement_callees": {
            "as tools/unit_loss_check.py": "CRT rand, message boxes, casualty report, UNITKILLED "
                                           "check, choice dialog, animation, sound, UI, network, debug",
            "0x434d81": "AI city alert (an AI civ's cities in the attacked region, 0x4357ec): "
                        "recorded as ALERT:city:code, returns 0",
        },
        "cases": len(lines),
        "kinds": {k: sum(1 for line in lines if line.startswith(k + " ")) for k in KINDS},
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
