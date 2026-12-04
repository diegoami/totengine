#!/usr/bin/env python3
"""Original unit losses: battles at sea and on land, and Triremes lost at sea (#563).

Executes the unpatched civ2.bak unit move 0x54c69b(unit, direction, 3) under
Unicorn on synthetic contexts, with the original battle routine 0x541425
reached through it. The Original rules' terrain move and defence columns are
written into the terrain table 0x5d11f0 (+0, +1), as the Rules.txt loader
does; game flag 0x10 is set as in every real game (without it the hit-point
helper 0x568d3e clears damage and a battle stops after one round). The CRT rand 0x5b11d0 is replaced by the CRT recurrence
itself (x = x*214013 + 2531011, return (x >> 16) & 0x7fff) from the case's
seed, so every combat round and loss roll draws what the original would.
Each context is a 20x20 wrapping map whose land lies within 4 tiles of the
moving unit; the difficulty varies and civ 2 is sometimes human too:

* sea     - a civ 1 ship, perhaps with cargo and another civ 1 ship beside
            it, attacks civ 2 ships and their cargo on an adjacent ocean tile;
* shore   - the same attackers against civ 2 land units on an adjacent land
            tile;
* land    - a civ 1 land unit attacks civ 2 land units on an adjacent land
            tile, which may hold a fortress (0x40), an airbase (0x42) or a
            road (0x10) and be owned by either civ or none;
* trireme - a ship, usually with the Trireme flag, steps from ocean to
            ocean, perhaps with cargo; its owner is the local player (civ 1)
            or not (civ 2), it may own the Lighthouse (wonder 3) and know
            Seafaring (75) and Navigation (57), and @COSMIC's "1 in x chance
            Trireme lost" varies; another ship of its civ may wait at the
            destination with cargo of its own;
* amphibious - a civ 1 land unit aboard a ship at sea attacks civ 2 land
            units on an adjacent land tile, with or without the amphibious
            flag (0x4); generated after the others from its own stream;
* coast   - a civ 1 ship, perhaps loaded and perhaps a Trireme spending its
            last move, is steered onto an adjacent land tile that is empty,
            holds civ 1 or civ 2 units, or holds a city of civ 1 or civ 2
            (with or without defenders), sometimes on a one-tile island; the
            LANDFALL choice is answered either way; from its own stream too.

Units are placed with the original placement routine 0x569856, so the tile
stacks are the original's. Their last direction (+0x0d) is -1, so the AI's
rule against stepping straight back (0x54ee56) never applies. Original callees execute unchanged, including the
defender choice 0x53fa30, the stack kill 0x53fef0, the single kill 0x53fd49,
the unit deletions 0x56a8c2/0x56c376 and the cargo walk 0x56b9a4. Replaced
callees (declared in the report): the CRT rand, the message boxes 0x40cf90
and 0x435fd0 (key recorded), the casualty report 0x556837 and the UNITKILLED
event check 0x4d32f7 (both recorded; events are switched on) and UI,
animation, sound, network and debug-log helpers that write no game state.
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

UNITS, TYPES = sea.UNITS, sea.TYPES
W = H = 20
OCEAN = 10
SLOTS = 16
LOCAL = 1
ENEMY = 2
DX, DY = sea.DX, sea.DY
WONDER_CITY = 0x607736
TECHS, CIV_STRIDE = 0x5F6900, 3348
TRIREME_CHANCE = 0x5F5EB9
LIGHTHOUSE, SEAFARING, NAVIGATION = 3, 75, 57
TRIREME_FLAG = 0x20
AMPHIBIOUS_FLAG = 0x4
# @TERRAIN defence column of the Original rules (Desert .. Ocean), in halves.
DEFENSE = (2, 2, 2, 3, 4, 6, 2, 2, 3, 3, 2)
# Probe unit types: id -> (domain, moves, attack, defense, hit points, firepower, hold, flags).
UNIT_TYPES = {
    20: (0, 1, 1, 1, 1, 1, 0, 0),
    21: (0, 1, 4, 2, 1, 1, 0, 0),
    22: (0, 2, 2, 3, 2, 1, 0, 0),
    23: (0, 1, 6, 2, 2, 2, 0, 0),
    30: (2, 3, 1, 1, 1, 1, 2, TRIREME_FLAG),
    31: (2, 4, 4, 2, 2, 1, 3, 0),
    32: (2, 5, 6, 4, 3, 2, 0, 0),
    33: (2, 3, 2, 2, 1, 1, 4, TRIREME_FLAG),
    24: (0, 1, 4, 2, 1, 1, 0, AMPHIBIOUS_FLAG),
}
LAND = [t for t, v in UNIT_TYPES.items() if v[0] == 0 and not v[7] & AMPHIBIOUS_FLAG]
SHIPS = [t for t, v in UNIT_TYPES.items() if v[0] == 2]
TRIREMES = [t for t in SHIPS if UNIT_TYPES[t][7] & TRIREME_FLAG]
KINDS = ("sea", "shore", "land", "trireme")
# Generated after the first four kinds, from its own stream, so their
# contexts stay byte-identical.
AMPHIBIOUS_CASES, AMPHIBIOUS_SEED = 200, 5631
COAST_CASES, COAST_SEED = 300, 5632
COAST_VARIANTS = ("empty", "own units", "enemy units", "own city", "own city", "enemy city",
                  "enemy city defended")
CITY_SLOT = 1  # city record of the coast kind (record 0 holds the Lighthouse)
IMPROVEMENTS = (0x00, 0x00, 0x40, 0x42, 0x10)
POPUP2 = 0x435FD0
UNITKILLED, EVENTS_ON = 0x4D32F7, 0x5D0A0C
CASUALTY = 0x556837
EXTRA_STUBS = {
    0x40CFE0: 0, 0x40D510: 0, 0x40D0ED: 0, 0x40D00E: -1,  # battle animation
    0x467C89: 0, 0x490851: 0,  # tile redraw, sound
    0x41B190: 0,  # debug text
}
TIMER = 0x691ABC  # imported timeGetTime


class Original(sea.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.seed = 0
        for address, value in EXTRA_STUBS.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._value(value), begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self._popup2, begin=POPUP2, end=POPUP2)
        self.cpu.hook_add(UC_HOOK_CODE, self._casualty, begin=CASUALTY, end=CASUALTY)
        self.cpu.hook_add(UC_HOOK_CODE, self._unitkilled, begin=UNITKILLED, end=UNITKILLED)
        # An advancing timer for the animation waits: +0x100 per call.
        self.cpu.mem_write(0x900, bytes.fromhex("a1000a00000500010000a3000a0000c3"))
        self.cpu.mem_write(TIMER, struct.pack("<I", 0x900))
        self.pristine = bytes(self.cpu.mem_read(0x400000, 0x400000))

    def _value(self, value):
        def hook(cpu, _address, _size, _):
            self._return(cpu, value)
        return hook

    def _rand(self, cpu, _address, _size, _):
        self.seed = (self.seed * 214013 + 2531011) & 0xFFFFFFFF
        self.draws += 1
        self._return(cpu, (self.seed >> 16) & 0x7FFF)

    def _popup2(self, cpu, _address, _size, _):
        key = struct.unpack("<I", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
        self.popups.append(bytes(cpu.mem_read(key, 32)).split(b"\0")[0].decode("latin1"))
        self._return(cpu, 0)

    def _choose(self, cpu, _address, _size, _):
        # The case's choice answers the landfall dialogs only; every other
        # choice (FATIGUE, PROMOTED ...) gets 0, as in the first kinds.
        key = struct.unpack("<I", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
        name = bytes(cpu.mem_read(key, 32)).split(b"\0")[0].decode("latin1")
        answer = self.choice if name in ("LANDFALL", "NOLANDFALL") else 0
        self.popups.append(f"{name}={answer}")
        self._return(cpu, answer)

    def _unitkilled(self, cpu, _address, _size, _):
        esp = cpu.reg_read(self.sp)
        typ, killer, owner = struct.unpack("<iii", cpu.mem_read(esp + 4, 12))
        self.popups.append(f"UNITKILLED:{typ}:{killer}:{owner}")
        self._return(cpu, 0, 12)

    def _casualty(self, cpu, _address, _size, _):
        self.popups.append("casualty")
        self._return(cpu, 0)


def random_case(rng, kind):
    origin = (rng.randrange(4, 16), rng.randrange(4, 16))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1, origin[1])
    direction = rng.randrange(8)
    dest = (origin[0] + DX[direction], origin[1] + DY[direction])
    terrain = {t: OCEAN for t in sea.tiles_on_map()}
    density = rng.choice((0.0, 0.1, 0.3, 0.5))
    for t in sea.window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < density else OCEAN
    origin_land = kind == "land"
    dest_land = kind in ("shore", "land", "amphibious", "coast")
    terrain[origin] = rng.choice((0, 1, 2, 3, 6)) if origin_land else OCEAN
    terrain[dest] = rng.choice((0, 1, 2, 3, 6)) if dest_land else OCEAN
    units = []
    free = list(range(SLOTS))
    rng.shuffle(free)

    def unit(typ, owner, at, orders=0xFF, word14=-1, spent=0):
        u = {"slot": free.pop(), "type": typ, "owner": owner, "at": at, "orders": orders,
             "word14": word14, "spent": spent, "veteran": int(rng.random() < 0.2)}
        units.append(u)
        return u

    case = {"kind": kind, "terrain": terrain, "direction": direction,
            "difficulty": rng.choice((0, 0, 1, 2, 3, 5)),
            "humans": rng.choice((1 << LOCAL, 1 << LOCAL, 1 << LOCAL | 1 << ENEMY)),
            "seed": rng.getrandbits(32), "improvement": 0, "chance": 2,
            "local": LOCAL, "lighthouse": 0, "techs": 0, "dest_owner": 15}
    if kind == "coast":
        variant = rng.choice(COAST_VARIANTS)
        if rng.random() < 0.3:
            # A one-tile island: every neighbour of the destination is ocean.
            for d in range(8):
                terrain[(dest[0] + DX[d], dest[1] + DY[d])] = OCEAN
        typ = rng.choice(SHIPS + TRIREMES * 2)
        moves = 3 * UNIT_TYPES[typ][1]
        mover = unit(typ, LOCAL, origin,
                     spent=rng.choice((0, moves - 3, moves - 3, rng.randrange(moves))))
        for _ in range(rng.randrange(UNIT_TYPES[typ][6] + 1)):
            cargo_type = rng.choice(LAND + [24])
            unit(cargo_type, LOCAL, origin, rng.choice((3, 3, 3, 0xFF)),
                 rng.choice((mover["slot"], mover["slot"], -1)),
                 rng.choice((0, 0, 0, rng.randrange(3 * UNIT_TYPES[cargo_type][1]))))
        city_owner = {"own city": LOCAL, "enemy city": ENEMY,
                      "enemy city defended": ENEMY}.get(variant, -1)
        occupants = {"own units": LOCAL, "enemy units": ENEMY,
                     "enemy city defended": ENEMY}.get(variant)
        if variant == "own city" and rng.random() < 0.5:
            occupants = LOCAL
        if occupants is not None:
            for _ in range(rng.choice((1, 1, 2, 3))):
                unit(rng.choice(LAND), occupants, dest, rng.choice((0xFF, 0xFF, 1, 2)))
        case["city_owner"] = city_owner
        case["landfall_choice"] = rng.randrange(2)
        case["chance"] = rng.choice((1, 2, 2, 3))
        case["improvement"] = rng.choice((0, 0, 0x10))
        # A city's tile belongs to its civ.
        case["dest_owner"] = city_owner if city_owner >= 0 else rng.choice((15, LOCAL, ENEMY))
    elif kind == "amphibious":
        # A civ 1 land unit aboard a ship at sea attacks civ 2 land units on
        # an adjacent land tile; it may have the amphibious flag (0x4).
        ship = unit(rng.choice([t for t in SHIPS if UNIT_TYPES[t][6] > 0]), LOCAL, origin)
        attacker_type = rng.choice((24, 24, 21, 23, 20))
        moves = 3 * UNIT_TYPES[attacker_type][1]
        mover = unit(attacker_type, LOCAL, origin, rng.choice((3, 0xFF)), ship["slot"],
                     rng.choice((0, 0, rng.randrange(moves))))
        units.remove(mover)
        units.insert(0, mover)
        for _ in range(rng.randrange(UNIT_TYPES[ship["type"]][6])):
            unit(rng.choice(LAND + [24]), LOCAL, origin, 3, ship["slot"])
        for _ in range(rng.choice((1, 1, 2, 3))):
            unit(rng.choice(LAND), ENEMY, dest, rng.choice((0xFF, 0xFF, 1, 2)))
        case["improvement"] = rng.choice(IMPROVEMENTS)
        case["dest_owner"] = rng.choice((15, ENEMY))
    elif kind == "trireme":
        owner = rng.choice((LOCAL, LOCAL, LOCAL, ENEMY))
        typ = rng.choice(TRIREMES * 4 + [31])
        moves = 3 * UNIT_TYPES[typ][1]
        spent = rng.choice((moves - 3, moves - 3, moves - 2, rng.randrange(moves)))
        mover = unit(typ, owner, origin, spent=max(spent, 0))
        for _ in range(rng.choice((0, 0, 1, 2, 3))):
            unit(rng.choice(LAND), owner, origin, rng.choice((3, 3, 0xFF)),
                 rng.choice((mover["slot"], mover["slot"], -1)))
        if rng.random() < 0.3:
            # Another ship of the same civ, perhaps with cargo, already at the destination.
            other = unit(rng.choice(SHIPS), owner, dest, rng.choice((0xFF, 3)))
            for _ in range(rng.randrange(UNIT_TYPES[other["type"]][6] + 1)):
                unit(rng.choice(LAND), owner, dest, rng.choice((3, 3, 0xFF)),
                     rng.choice((other["slot"], other["slot"], -1)))
        case["chance"] = rng.choice((0, 1, 2, 2, 3, 4))
        case["lighthouse"] = int(rng.random() < 0.2)
        case["techs"] = rng.choice((0, 0, 1, 2, 3))  # bit 0 Seafaring, bit 1 Navigation
        case["owner_civ"] = owner
        # The check is for the local player (0x67a6e0); the engine's sessions
        # have one human, so civ 2 stays an AI here.
        case["humans"] = 1 << LOCAL
    else:
        attacker_type = rng.choice([t for t in (SHIPS if kind != "land" else LAND)
                                    if UNIT_TYPES[t][2] > 0])
        moves = 3 * UNIT_TYPES[attacker_type][1]
        mover = unit(attacker_type, LOCAL, origin, spent=rng.choice((0, 0, rng.randrange(moves))))
        if kind != "land":
            carriers = [mover]
            if rng.random() < 0.3:
                # Another civ 1 ship on the attacker's tile.
                carriers.append(unit(rng.choice(SHIPS), LOCAL, origin, rng.choice((0xFF, 3))))
            room = sum(UNIT_TYPES[c["type"]][6] for c in carriers)
            for _ in range(rng.randrange(room + 1)):
                # Cargo: sentried for one of the ships or for none, or not sentried.
                unit(rng.choice(LAND), LOCAL, origin, rng.choice((3, 3, 3, 0xFF)),
                     rng.choice([c["slot"] for c in carriers] * 3 + [-1]))
        if kind == "sea":
            ships = [unit(rng.choice(SHIPS), ENEMY, dest, rng.choice((0xFF, 0xFF, 3)))
                     for _ in range(rng.choice((1, 1, 2)))]
            room = sum(UNIT_TYPES[s["type"]][6] for s in ships)
            for _ in range(rng.randrange(room + 1)):
                unit(rng.choice(LAND), ENEMY, dest, 3, rng.choice(ships)["slot"])
        else:
            for _ in range(rng.choice((1, 1, 2, 3, 4))):
                unit(rng.choice(LAND), ENEMY, dest, rng.choice((0xFF, 0xFF, 1, 2, 3)))
            case["improvement"] = rng.choice(IMPROVEMENTS)
            case["dest_owner"] = rng.choice((15, ENEMY, LOCAL))
    order = units[1:]
    rng.shuffle(order)
    order.insert(rng.randrange(len(order) + 1), units[0])
    case["units"] = units
    case["placement"] = [u["slot"] for u in order]
    return case


def setup(o, case):
    o.reset()
    o.w(0x5F5EB8, 3, "<B")
    o.w(TRIREME_CHANCE, case["chance"], "<B")
    o.cpu.mem_write(WONDER_CITY, b"\xff\xff" * 28)
    o.w(EVENTS_ON, 1, "<i")  # scenario events on: kills reach the UNITKILLED check
    o.w(sea.GAME_FLAGS, 0x10, "<H")  # damage persists, as in every real game (0x568d3e)
    o.w(0x607658, case["difficulty"], "<B")
    o.w(sea.MAP_W, W, "<h")
    o.w(sea.MAP_H, H, "<h")
    o.w(sea.MAP_AREA, (W // 2) * H, "<h")
    o.w(sea.CUR_MAP, 0, "<i")
    o.w(sea.TILES, sea.TILE_BASE, "<I")
    o.w(sea.TURN, 37, "<h")
    for terrain, cost in enumerate(sea.MOVE_COST):
        o.w(sea.TERRAIN + 24 * terrain, cost, "<B")
        o.w(sea.TERRAIN + 24 * terrain + 1, DEFENSE[terrain], "<B")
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
    dest = (mover["at"][0] + DX[case["direction"]], mover["at"][1] + DY[case["direction"]])
    tiles[sea.stored(*dest) * 6 + 1] |= case["improvement"]
    city_owner = case.get("city_owner", -1)
    if city_owner >= 0:
        tiles[sea.stored(*dest) * 6 + 1] |= 0x02
    o.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
    o.cpu.mem_write(sea.CITIES, bytes(92 * 8))
    o.w(sea.CITY_COUNT, 8, "<h")
    if city_owner >= 0:
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, *dest, 0)
        rec[0x0A], rec[0x0B] = city_owner, 3
        rec[0x0F + city_owner] = 1
        struct.pack_into("<I", rec, 0x56, 901)
        o.cpu.mem_write(sea.CITIES + 92 * CITY_SLOT, bytes(rec))
    o.choice = case.get("landfall_choice", 0)
    owner = case.get("owner_civ", LOCAL)
    if case["lighthouse"]:
        # The Lighthouse in a city of the mover's owner, far from the action.
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, 0, 0, 0)
        rec[0x0A], rec[0x0B] = owner, 3
        struct.pack_into("<I", rec, 0x56, 900)
        o.cpu.mem_write(sea.CITIES, bytes(rec))
        o.w(WONDER_CITY + 2 * LIGHTHOUSE, 0, "<h")
    for bit, advance in ((1, SEAFARING), (2, NAVIGATION)):
        if case["techs"] & bit:
            address = TECHS + CIV_STRIDE * owner + advance // 8
            o.w(address, o.r(address, "<B") | 1 << (advance % 8), "<B")
    for typ, (domain, moves, attack, defense, hp, fp, hold, flags) in UNIT_TYPES.items():
        rec = bytearray(40)
        struct.pack_into("<I", rec, 4, flags)
        rec[9], rec[10] = domain, 3 * moves
        rec[0x0C], rec[0x0D], rec[0x0E], rec[0x0F] = attack, defense, 10 * hp, fp
        rec[0x11] = hold
        o.cpu.mem_write(TYPES + 40 * typ, bytes(rec))
    o.cpu.mem_write(UNITS, bytes(40 * SLOTS))
    o.w(0x607660, SLOTS, "<h")
    o.w(0x607666, SLOTS, "<h")
    o.w(0x67A6E0, case["local"], "<i")
    o.w(0x607655, owner, "<B")  # current player
    o.w(sea.HUMAN_MASK, case["humans"], "<B")
    o.w(0x607657, 0, "<B")
    by_slot = {u["slot"]: u for u in case["units"]}
    for slot in case["placement"]:
        u = by_slot[slot]
        rec = bytearray(40)
        struct.pack_into("<hh", rec, 0, -1, -1)
        rec[8], rec[9], rec[0x0D], rec[0x12] = u["type"], u["owner"], 0xFF, 0xFF
        if u["veteran"]:
            struct.pack_into("<H", rec, 6, 0x2000)
        struct.pack_into("<hh", rec, 0x14, -1, -1)
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + slot)
        o.cpu.mem_write(UNITS + 40 * slot, bytes(rec))
        o.call(sea.PLACE, slot, *u["at"], 0, 0)
        o.w(UNITS + 40 * slot + 10, u["spent"], "<B")
        o.w(UNITS + 40 * slot + 0x11, u["orders"], "<B")
        o.w(UNITS + 40 * slot + 0x14, u["word14"], "<h")
    # The tile owner of the destination, written after placement (which
    # claims the tiles units are placed on).
    o.w(sea.TILE_BASE + sea.stored(*dest) * 6 + 5, case["dest_owner"] << 4, "<B")
    o.w(sea.ACTIVE, mover["slot"], "<h")
    o.seed = case["seed"]
    return dest


def unit_state(o, slot):
    base = UNITS + 40 * slot
    alive = int(o.r(base + 0x1E, "<I") != 0)
    if not alive:
        return (0,)
    return (1, o.r(base, "<h"), o.r(base + 2, "<h"), o.r(base + 0x11, "<B"),
            o.r(base + 10, "<B"), o.r(base + 0x0C, "<B"), int(o.r(base + 6, "<H") & 0x2000 != 0))


def run(binary, count):
    o = Original(binary)
    rng = random.Random(5630)
    lines = []
    for i in range(count):
        kind = KINDS[i % len(KINDS)]
        case = random_case(rng, kind)
        dest = setup(o, case)
        mover = case["units"][0]
        before = {"origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
        result = o.call(sea.MOVE, mover["slot"], case["direction"], 3)
        after = {u["slot"]: unit_state(o, u["slot"]) for u in case["units"]}
        outcome = {"result": result, "popups": o.popups, "draws": o.draws, "seed": o.seed,
                   "units": after, "origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
        lines.append(encode(case, before, outcome))
    rng = random.Random(AMPHIBIOUS_SEED)
    for _ in range(AMPHIBIOUS_CASES):
        lines.append(run_case(o, random_case(rng, "amphibious")))
    rng = random.Random(COAST_SEED)
    for _ in range(COAST_CASES):
        lines.append(run_case(o, random_case(rng, "coast")))
    return lines


def run_case(o, case):
    dest = setup(o, case)
    mover = case["units"][0]
    before = {"origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
    result = o.call(sea.MOVE, mover["slot"], case["direction"], 3)
    after = {u["slot"]: unit_state(o, u["slot"]) for u in case["units"]}
    outcome = {"result": result, "popups": o.popups, "draws": o.draws, "seed": o.seed,
               "units": after, "origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
    if "city_owner" in case:
        rec = sea.CITIES + 92 * CITY_SLOT
        outcome["city"] = (o.r(rec + 0x0A, "<b"), o.r(rec + 0x0B, "<B")) \
            if case["city_owner"] >= 0 else None
    return encode(case, before, outcome)


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, before, outcome):
    mover = case["units"][0]
    terrain = "".join("0123456789o"[case["terrain"][t]] for t in sea.window(mover["at"]))
    units = joined(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},"
                   f"{u['orders']},{u['spent']},{u['word14']},{u['veteran']}" for u in case["units"])
    after = joined(",".join(map(str, (s, *state))) for s, state in sorted(outcome["units"].items()))
    dest = f"{case['improvement']},{case['dest_owner']}"
    tail = []
    if "city_owner" in case:
        dest += f",{case['city_owner']},{case['landfall_choice']}"
        city = outcome.get("city")
        tail = [f"{city[0]},{city[1]}" if city else "-"]
    return " ".join(map(str, [
        case["kind"], terrain, dest, mover["slot"], case["direction"], case["seed"],
        case["chance"], case["lighthouse"], f"{case['techs']},{case['difficulty']},{case['humans']}", units,
        joined(before["origin"]), joined(before["dest"]),
        outcome["result"], joined(outcome["popups"]), outcome["draws"], outcome["seed"], after,
        joined(outcome["origin"]), joined(outcome["dest"]), *tail]))


HEADER = (
    "# kind terrain(the mover's 9x9 window, on-map tiles row-major, 'o' ocean; ocean elsewhere) "
    "dest_improvement,dest_owner(15 none)[,city_owner(-1 none),landfall_choice: coast] mover direction crt_seed trireme_chance lighthouse techs(1 Seafaring, 2 Navigation),difficulty,human_mask "
    "units(slot,type,owner,x,y,orders,spent,word14,veteran; mover first) origin_stack dest_stack "
    "-> result popups rand_draws crt_after units_after(slot,alive[,x,y,orders,spent,damage,veteran]) "
    "origin_stack dest_stack [city_owner,size after, '-' none: coast]\n"
    "# civ 1 is the local human player; civ 2 an AI unless human_mask says so; game flags 0x10. types: "
    + " ".join(f"{t}:domain{d},moves{m},a{a},d{df},h{h},f{f},hold{hd},flags{fl:#x}"
               for t, (d, m, a, df, h, f, hd, fl) in UNIT_TYPES.items())
    + "\n# terrain move costs: " + ",".join(map(str, sea.MOVE_COST))
    + "\n# terrain defence: " + ",".join(map(str, DEFENSE)) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=800,
                        help="contexts of the first four kinds, 200 each (200 amphibious and 300 coast follow)")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x54c69b (flags 3), reaching the battle 0x541425",
        "placement": "0x569856",
        "replacement_callees": {
            "0x5b11d0": "CRT rand: the CRT recurrence from the case's seed; draws counted",
            "0x40cf90": "message box: key recorded, returns 0",
            "0x435fd0": "message box (TRIREME ...): key recorded, returns 0",
            "0x556837": "casualty report: recorded as 'casualty'",
            "0x4d32f7": "UNITKILLED event check (events on, 0x5d0a0c = 1): recorded as "
                        "UNITKILLED:type:killer civ:owner civ, returns 0",
            "0x436000": "choice dialog: key recorded; LANDFALL/NOLANDFALL return the case's "
                        "landfall choice (always 0 but in the coast kind), every other key 0",
            "0x40cfe0/0x40d510/0x40d0ed/0x40d00e": "battle animation (UI); the frame query returns -1",
            "0x691abc": "timeGetTime import: advances 0x100 per call",
            "0x467c89": "tile redraw (UI)", "0x490851": "sound", "0x41b190": "debug text",
            **{k: v for k, v in {
                "0x4029f0": "message pump (UI)", "0x41f704": "unit move animation (UI)",
                "0x41f4b8": "unit picture (UI)", "0x467d19": "tile redraw (UI)",
                "0x4ede27": "unit panel refresh (UI)", "0x45711a": "multiplayer message (network)",
                "0x58fa3b/0x58fa59/0x58fa88": "debug log"}.items()},
        },
        "cases": len(lines),
        "kinds": {k: sum(1 for l in lines if l.startswith(k + " ")) for k in (*KINDS, "amphibious", "coast")},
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
