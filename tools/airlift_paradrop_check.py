#!/usr/bin/env python3
"""Original Airlift and Paradrop commands (#564, fourth slice).

Executes the unpatched civ2.bak routines under Unicorn on synthetic contexts,
on the harness and 20x20 wrapping map of tools/air_units_check.py:

* drop-cmd - the Paradrop command 0x549316 (key P of a unit with type flag
             0x100): the active paratrooper must be unmoved (movement spent
             0, record flag 0x10 clear) and stand on a tile whose flag byte
             +1 has `& 0x82 == 2` (a city or an airbase); otherwise it shows
             PARADROPRULES1/2. A success enters the target mode (0x40e148,
             recorded as MODE);
* drop     - the Paradrop executor 0x4a9014(unit, x, y), called by the click
             handler 0x40e8aa on a target tile: ocean, a tile occupied by
             another civ's units, a tile beyond the Rules' paradrop range
             (@COSMIC row 19, byte 0x5f5ecb), a city of a civ the dropper
             holds a treaty with, an empty city of an enemy, or a plain land
             tile, for a human or an AI dropper;
* lift     - the Airlift command 0x54a474 (key L) with the airlift execution
             0x4a8e2c, for a land unit, a ship or an air unit in a city with
             or without an Airport, among the dropper's other cities, with
             enemy fighters (AI role 3, at war with the civ) in range.

Original callees execute unchanged: the stack walkers and placement
(0x569afe, 0x569f41, 0x56c174, 0x56adfe, 0x569856), the city lookups
0x42fe9b/0x43002e, the distance 0x566c40, the movement allowance 0x568da2,
the tile accessors and the unit kill 0x56a8c2. Replaced callees (declared in
the report): the CRT rand (the case's seed, draws counted), message boxes and
dialogs (recorded by key; the listbox 0x409580 answers with the case's pick,
the ENEMYFIGHTERS confirmation 0x435fd0 with the case's answer, the
diplomatic-incident check 0x53aede with the case's verdict), the city
capture 0x53c765 (recorded, returns 0), the target mode 0x40e148 (recorded)
and UI, animation, sound, network and debug helpers that write no game
state. The vectors hold synthetic maps and numbers only.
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

COMMAND, EXECUTOR, LIFT = 0x549316, 0x4A9014, 0x54A474
MODE, CAPTURE, INCIDENT = 0x40E148, 0x53C765, 0x53AEDE
LISTBOX = 0x409580
RANGE_BYTE = 0x5F5ECB
ALIVE_MASK, NET_MODE = 0x60765A, 0x607652
TREATY = 0x5F68C8
LOCAL, ENEMY, THIRD = 1, 2, 3
PARATROOPER = 23
LAND, SHIPS, AIR = au.LAND, au.SHIPS, au.AIR
# AI role (type byte +0x12): 3 = air superiority, what Airlift fears.
FIGHTERS = (40, 43)
KINDS = ("drop-cmd", "drop", "drop", "lift", "lift")
AIRPORT = 0x20
# Callees replaced by a value: address -> (return, bytes the callee pops).
STUBS = {
    0x40D7E7: (0, 0), 0x4F0910: (0, 0), 0x5373EB: (0, 0), 0x5346BE: (0, 0),
    0x40CEF0: (0, 0), 0x557B4B: (0, 4), 0x40CF20: (0, 8),
    0x55822A: (0, 0),
}


class Original(au.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address, (value, pop) in STUBS.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._fixed(value, pop), begin=address, end=address)
        for address, hook in ((MODE, self._mode), (CAPTURE, self._capture),
                              (INCIDENT, self._incident),
                              (LISTBOX, self._listbox), (0x559254, self._add),
                              (0x411C20, self._note), (0x4A9A60, self._note)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)
        self.pristine = bytes(self.cpu.mem_read(0x400000, 0x400000))
        self.verdict = self.answer = 0
        self.pick = -1
        self.candidates = []

    def _fixed(self, value, pop):
        def hook(cpu, _address, _size, _):
            self._return(cpu, value, pop)
        return hook

    def _arg(self, cpu, n):
        return struct.unpack("<i", cpu.mem_read(cpu.reg_read(self.sp) + 4 * n, 4))[0]

    def _key(self, cpu, pointer):
        return bytes(cpu.mem_read(pointer, 32)).split(b"\0")[0].decode("latin1")

    def _mode(self, cpu, _address, _size, _):
        self.popups.append("MODE")
        self._return(cpu, 0)

    def _capture(self, cpu, _address, _size, _):
        city, civ, mode = struct.unpack("<iii", cpu.mem_read(cpu.reg_read(self.sp) + 4, 12))
        self.popups.append(f"CAPTURE:{city}:{civ}:{mode}")
        self._return(cpu, 0)

    def _incident(self, cpu, _address, _size, _):
        a, b, mask = (self._arg(cpu, n) for n in (1, 2, 3))
        self.popups.append(f"INCIDENT:{a}:{b}:{mask:#x}={self.verdict}")
        self._return(cpu, self.verdict)

    def _popup2(self, cpu, _address, _size, _):
        # 0x435fd0, hooked by the base harness too: the ENEMYFIGHTERS question
        # gets the case's answer; the information boxes ignore it.
        self.popups.append(f"{self._key(cpu, self._arg(cpu, 1))}={self.answer}")
        self._return(cpu, self.answer)

    def _note(self, cpu, _address, _size, _):
        self.popups.append(self._key(cpu, self._arg(cpu, 1)))
        self._return(cpu, 0)

    def _add(self, cpu, _address, _size, _):
        # List box item (this = the box): name, value (the city), flag.
        city = self._arg(cpu, 2)
        self.candidates.append(city)
        self.popups.append(f"ADD:{city}")
        self._return(cpu, 0, 12)

    def _listbox(self, cpu, _address, _size, _):
        count = len(self.candidates)
        if 0 <= self.pick < count:
            choice = self.candidates[self.pick]
        else:
            choice = -1  # cancel (a pick past the list's end counts as one)
        self.popups.append(f"PICK:{choice}")
        self._return(cpu, choice, 4)


def tile_word(o, at):
    return o.r(sea.TILE_BASE + sea.stored(*at) * 6 + 1, "<B")


def unit_state(o, slot):
    base = au.UNITS + 40 * slot
    if not o.r(base + 0x1E, "<I"):
        return (0,)
    return (1, o.r(base, "<h"), o.r(base + 2, "<h"), o.r(base + 0x11, "<B"), o.r(base + 10, "<B"),
            o.r(base + 0x0C, "<B"), o.r(base + 0x0F, "<b"), o.r(base + 6, "<H"))


def city_state(o, slot):
    base = sea.CITIES + 92 * slot
    return (o.r(base + 0x0A, "<b"), o.r(base + 6, "<I"))


def near(rng, origin, reach, terrain=None):
    """Tiles of the origin's 9x9 window within `reach` (0x566c40) of it."""
    return [t for t in sea.window(origin) if t != origin
            and (abs(t[0] - origin[0]) + abs(t[1] - origin[1])) // 2 <= reach]


def random_case(rng, kind):
    origin = (rng.randrange(5, 15), rng.randrange(5, 15))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1, origin[1])
    terrain = {t: au.OCEAN for t in sea.tiles_on_map()}
    for t in sea.window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < 0.7 else au.OCEAN
    units, cities = [], []

    def unit(typ, owner, at, orders=0xFF, spent=0, counter=0, damage=0, veteran=None):
        units.append({"type": typ, "owner": owner, "at": at, "orders": orders, "spent": spent,
                      "counter": counter, "damage": damage,
                      "veteran": int(rng.random() < 0.25) if veteran is None else veteran})

    def city(at, owner, airport=False, lifted=False):
        terrain[at] = rng.randrange(10)
        cities.append({"at": at, "owner": owner, "airport": airport, "lifted": lifted})

    case = {"kind": kind, "terrain": terrain, "units": units, "cities": cities,
            "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6),
            "humans": rng.choice((2, 2, 6)), "net": 1,
            "range": rng.choice((2, 3, 4, 5, 10)), "treaties": {}, "verdict": rng.randrange(2),
            "answer": rng.choice((0, 1, 1)), "pick": -1, "target": origin, "origin_flags": 0,
            "variant": kind}
    if kind == "drop-cmd":
        owner = rng.choice((LOCAL, LOCAL, ENEMY))
        spent = rng.choice((0, 0, 0, 1, 3))
        case["origin_flags"] = rng.choice((0x02, 0x02, 0x42, 0x82, 0xC2, 0x40, 0x10, 0, 0x22))
        terrain[origin] = rng.randrange(10)
        unit(PARATROOPER, owner, origin, rng.choice((0xFF, 0xFF, 3, 2)), spent)
        case["flag10"] = int(rng.random() < 0.3)
        case["variant"] = f"cmd_flags{case['origin_flags']:#x}"
    elif kind == "drop":
        owner = rng.choice((LOCAL, LOCAL, ENEMY))
        other = ENEMY if owner == LOCAL else LOCAL
        terrain[origin] = rng.randrange(10)
        if rng.random() < 0.6:
            city(origin, owner)
        else:
            case["origin_flags"] = 0x42
        unit(PARATROOPER, owner, origin, rng.choice((0xFF, 0xFF, 3, 2)))
        reach = case["range"]
        # Tiles one beyond the range are used too: the out-of-range refusal.
        choices = near(rng, origin, reach if rng.random() < 0.8 else reach + 2)
        target = rng.choice(choices)
        case["target"] = target
        variant = rng.choice(("land", "land", "ocean", "own units", "foreign units",
                              "foreign units", "empty city", "empty city", "city units",
                              "own city", "territory", "treaty city", "treaty units",
                              "third units"))
        if variant == "ocean":
            terrain[target] = au.OCEAN
        else:
            terrain[target] = rng.randrange(10)
        if variant in ("own units", "foreign units", "city units", "treaty units", "third units"):
            who = {"own units": owner, "foreign units": other, "city units": other,
                   "treaty units": other, "third units": THIRD}[variant]
            for _ in range(rng.choice((1, 2))):
                unit(rng.choice(LAND), who, target)
        if variant in ("empty city", "city units", "own city", "treaty city", "treaty units"):
            city(target, owner if variant == "own city" else other)
        # A city's tile is owned by the city's owner, as in every real game.
        if variant == "territory":
            case["owner_tile"] = rng.choice((owner, other, THIRD))
        elif not any(c["at"] == target for c in cities):
            case["owner_tile"] = 15
        if variant in ("treaty city", "treaty units"):
            case["treaties"] = {(owner, other): rng.choice((2, 4, 8, 6, 0x0E, 0x20, 0)),
                                (other, owner): rng.choice((2, 4, 8, 0))}
        elif rng.random() < 0.2:
            case["treaties"] = {(owner, other): rng.choice((2, 4, 8))}
        if rng.random() < 0.25:
            case["alive"] = rng.choice((0x06, 0x0E, 0xFE, 0x1E))
        case["variant"] = variant.replace(" ", "_")
    else:  # lift
        owner = rng.choice((LOCAL, LOCAL, ENEMY))
        case["humans"] = rng.choice((2, 2, 6))
        typ = rng.choice(LAND * 4 + SHIPS[:1] + AIR[:1])
        source_has_airport = rng.random() < 0.9
        terrain[origin] = rng.randrange(10) if typ not in SHIPS else au.OCEAN
        in_city = rng.random() < 0.95 and typ not in SHIPS + AIR
        spots = [t for t in near(rng, origin, 6) if t != origin]
        rng.shuffle(spots)
        if in_city:
            city(origin, owner, source_has_airport, rng.random() < 0.12)
        for _ in range(rng.randrange(1, 6)):
            at = spots.pop()
            city(at, rng.choice((owner, owner, owner, owner, 5 - owner)), rng.random() < 0.85,
                 rng.random() < 0.1)
        unit(typ, owner, origin, rng.choice((0xFF, 3, 2)),
             rng.choice((0, 0, 1, 3)), 0, 0)
        enemy = 5 - owner
        # Aircraft of other civs hover over empty tiles of the window, never
        # in a stack with the airlifter or in a city.
        free = [t for t in sea.window(origin) if t != origin
                and t not in {c["at"] for c in cities}]
        for at in rng.sample(free, rng.choice((0, 1, 1, 2, 2, 3))):
            unit(rng.choice((40, 43, 40, 43, 41, 44, 45, 20)), rng.choice((enemy, enemy, THIRD, owner)),
                 at, spent=0, veteran=rng.randrange(2))
        # The airlifter's civ is at war with some of the others.
        for civ in (enemy, THIRD):
            case["treaties"][(owner, civ)] = rng.choice((0x2000, 0x2000, 0x2000, 0x2000, 0x0004,
                                                         0x0002, 0x0000, 0x2008))
        case["pick"] = rng.choice((-1, 0, 0, 1, 1, 2, 3, 99))
        case["variant"] = "lift_" + ("land", "air", "ship")[au.UNIT_TYPES[typ][0]]
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    case["placement"] = [units[i]["slot"] for i in order]
    return case


def setup(o, case):
    """The harness's world (au.setup) with this probe's cities, treaties and range."""
    mover = case["units"][0]
    origin = mover["at"]
    base = {
        "kind": "fly", "variant": "x", "terrain": case["terrain"], "units": case["units"],
        "placement": case["placement"], "direction": -1, "improvement": 0,
        "city_owner": -1, "dest_owner": 15, "origin_improvement": case["origin_flags"],
        "origin_city": False, "seed": case["seed"], "difficulty": case["difficulty"],
        "humans": case["humans"]}
    au.setup(o, dict(base, direction=0))  # builds everything; cities and tiles follow
    # Rebuild the tiles and cities of this probe.
    tiles = bytearray(o.cpu.mem_read(sea.TILE_BASE, (au.W // 2) * au.H * 6))
    for t in sea.tiles_on_map():
        off = sea.stored(*t) * 6
        tiles[off] = case["terrain"][t]
        tiles[off + 1] = 0
        tiles[off + 5] = 0xF0
    tiles[sea.stored(*origin) * 6 + 1] |= case["origin_flags"]
    o.cpu.mem_write(sea.CITIES, bytes(92 * 16))
    o.w(sea.CITY_COUNT, 16, "<h")
    for i, c in enumerate(case["cities"]):
        tiles[sea.stored(*c["at"]) * 6 + 1] |= 0x02
        tiles[sea.stored(*c["at"]) * 6 + 5] = c["owner"] << 4
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, *c["at"], 0)
        rec[0x0A], rec[0x0B] = c["owner"], 3
        rec[0x0F + c["owner"]] = 1
        struct.pack_into("<I", rec, 0x56, 901 + i)
        if c["airport"]:
            rec[0x36 + AIRPORT // 8] |= 1 << (AIRPORT % 8)
        if c["lifted"]:
            struct.pack_into("<I", rec, 6, 0x10000)
        o.cpu.mem_write(sea.CITIES + 92 * (au.CITY_SLOT + i), bytes(rec))
    o.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
    if "owner_tile" in case:
        t = case["target"]
        o.w(sea.TILE_BASE + sea.stored(*t) * 6 + 5, case["owner_tile"] << 4, "<B")
    # The units: placement after the tiles, as in au.setup.
    o.cpu.mem_write(au.UNITS, bytes(40 * au.SLOTS))
    by_slot = {u["slot"]: u for u in case["units"]}
    for slot in case["placement"]:
        u = by_slot[slot]
        rec = bytearray(40)
        struct.pack_into("<hh", rec, 0, -1, -1)
        rec[8], rec[9], rec[0x0D], rec[0x12] = u["type"], u["owner"], 0xFF, 0xFF
        rec[0x0B] = 0xFF
        if u["veteran"]:
            struct.pack_into("<H", rec, 6, 0x2000)
        struct.pack_into("<hh", rec, 0x14, -1, -1)
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + slot)
        o.cpu.mem_write(au.UNITS + 40 * slot, bytes(rec))
        o.call(sea.PLACE, slot, *u["at"], 0, 0)
        ub = au.UNITS + 40 * slot
        o.w(ub + 10, u["spent"], "<B")
        o.w(ub + 0x0C, u["damage"], "<B")
        o.w(ub + 0x0F, u["counter"], "<b")
        o.w(ub + 0x11, u["orders"], "<B")
        if case["kind"] == "drop-cmd" and u is mover and case["flag10"]:
            o.w(ub + 6, o.r(ub + 6, "<H") | 0x10, "<H")
    for typ in FIGHTERS:
        o.w(au.TYPES + 40 * typ + 0x12, 3, "<B")
    o.w(RANGE_BYTE, case["range"], "<B")
    o.w(ALIVE_MASK, case.get("alive", 0xFF), "<B")
    o.w(NET_MODE, case["net"], "<B")
    o.w(0x6031B8, 0, "<h")
    o.cpu.mem_write(TREATY, bytes(3348 * 8))
    for (a, b), word in case["treaties"].items():
        o.w(TREATY + 3348 * a + 4 * b, word, "<I")
    o.w(sea.ACTIVE, mover["slot"], "<h")
    o.seed = case["seed"]
    o.verdict, o.answer, o.pick, o.candidates = case["verdict"], case["answer"], case["pick"], []


def run_case(o, case):
    setup(o, case)
    mover = case["units"][0]
    target = case["target"]
    # Every tile that holds a unit or a city, and the target, in map order.
    watched = sorted({mover["at"], target} | {u["at"] for u in case["units"]}
                     | {c["at"] for c in case["cities"]}, key=lambda t: (t[1], t[0]))
    before = [sea.stack(o, t) for t in watched]
    if case["kind"] == "drop-cmd":
        o.call(COMMAND)
    elif case["kind"] == "drop":
        o.call(EXECUTOR, mover["slot"], *target)
    else:
        o.call(LIFT)
    after = {u["slot"]: unit_state(o, u["slot"]) for u in case["units"]}
    cities = {i: city_state(o, au.CITY_SLOT + i) for i in range(len(case["cities"]))}
    stacks = [sea.stack(o, t) for t in watched]
    return encode(case, before, {
        "popups": o.popups, "draws": o.draws, "seed": o.seed, "units": after, "cities": cities,
        "stacks": stacks, "tile": [(tile_word(o, t), o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5,
                                                          "<B") >> 4) for t in watched],
        "watched": watched})


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, before, outcome):
    mover = case["units"][0]
    terrain = "".join("0123456789o"[case["terrain"][t]] for t in sea.window(mover["at"]))
    units = joined(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},{u['orders']},"
                   f"{u['spent']},{u['damage']},{u['counter']},{u['veteran']}" for u in case["units"])
    cities = joined(f"{c['at'][0]},{c['at'][1]},{c['owner']},{int(c['airport'])},{int(c['lifted'])}"
                    for c in case["cities"])
    treaties = joined(f"{a}>{b}:{w:#x}" for (a, b), w in sorted(case["treaties"].items()))
    after = joined(",".join(map(str, (s, *state))) for s, state in sorted(outcome["units"].items()))
    cities_after = joined(f"{i},{c[0]},{c[1]:#x}" for i, c in sorted(outcome["cities"].items()))
    watched = joined(f"{x},{y}" for x, y in outcome["watched"])
    tiles = joined(f"{f:#x}:{o}" for f, o in outcome["tile"])
    stacks = ";".join(joined(s) for s in outcome["stacks"])
    return " ".join(map(str, [
        case["kind"], case["variant"], terrain, mover["slot"], f"{case['target'][0]},{case['target'][1]}",
        case["seed"], f"{case['difficulty']},{case['humans']},{case['net']},{case['range']},"
        f"{case.get('alive', 0xFF)},{case['origin_flags']:#x},{case.get('flag10', 0)},"
        f"{case.get('owner_tile', -1)}",
        f"{case['verdict']},{case['answer']},{case['pick']}", treaties, units, cities,
        ";".join(joined(s) for s in before), joined(outcome["popups"]), outcome["draws"],
        outcome["seed"], after, cities_after, watched, tiles, stacks]))


HEADER = (
    "# kind variant terrain(the dropper's 9x9 window, on-map tiles row-major, 'o' ocean; ocean elsewhere) "
    "active_slot target_x,target_y crt_seed difficulty,human_mask,net_mode,paradrop_range,alive_mask,"
    "origin_tile_flags,flag10_set,target_tile_owner(-1: none) incident_verdict,confirm_answer,listbox_pick(index into the list; -1 or past its end cancels) treaties(civ>civ:word) units(slot,type,owner,x,y,orders,spent,damage,counter,"
    "veteran; active first) cities(x,y,owner,airport,airlifted_flag; city slot 1 first) "
    "stacks_before(per watched tile) -> popups rand_draws crt_after "
    "units_after(slot,alive[,x,y,orders,spent,damage,counter,flags word]) cities_after(index,owner,flags) "
    "watched_tiles(every tile with a unit or a city, and the target; row-major) their flag byte:owner "
    "stacks_after(per watched tile)\n"
    "# civ 1 is the local human player; civ 2 an AI unless human_mask says so; game flags 0x10. types: "
    + " ".join(f"{t}:domain{d},moves{m},range{r},a{a},d{df},h{h},f{f},hold{hd},flags{fl:#x}"
               for t, (d, m, r, a, df, h, f, hd, fl) in au.UNIT_TYPES.items())
    + "\n# fighters (AI role 3): " + ",".join(map(str, FIGHTERS))
    + "\n# terrain move costs: " + ",".join(map(str, sea.MOVE_COST)) + "\n")


def run(binary, count, seed=5645):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng, KINDS[i % len(KINDS)])) for i in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=2000, help="contexts, the kinds in turn")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x549316 (Paradrop command), 0x4a9014 (paradrop), 0x54a474 (Airlift command), "
                    "0x4a8e2c (airlift)",
        "replacement_callees": {
            "as tools/air_units_check.py": "its harness's replacements",
            "0x53c765": "city capture: recorded as CAPTURE:city:civ:mode, returns 0",
            "0x40e148": "target mode: recorded as MODE",
            "0x53aede": "diplomatic incident check: the case's verdict, recorded",
            "0x435fd0": "confirmation dialog: the case's answer, recorded as key=answer",
            "0x409580": "airlift list box: the case's pick, recorded as PICK",
            "0x559254": "list box item: recorded as ADD:city",
            "0x411c20, 0x4a9a60": "message boxes: key recorded",
            "UI": "0x40d7e7 0x4f0910 0x5373eb 0x5346be 0x40cef0 0x557b4b 0x40cf20 0x55822a",
        },
        "cases": len(lines),
        "kinds": {k: sum(1 for line in lines if line.startswith(k + " ")) for k in dict.fromkeys(KINDS)},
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
