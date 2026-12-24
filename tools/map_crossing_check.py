#!/usr/bin/env python3
"""Original crossing to another map 0x571fa0(unit, map, mode) (#22, #183), executed whole from the
unpatched civ2.bak under Unicorn: the unit keeps its x, y and changes its map.

Run unchanged: the routine; the detach 0x56c174 with a ship's cargo 0x56b9a4 (ships first 0x569ffb, the sentry
order 0x5692f7); the unlink 0x569547 and the placement 0x569afe/0x569856 with the stack search 0x569113; the
stack's placement 0x569f41; the step to the bottom of a stack 0x569cd5 (0x569021); the stack walks 0x56909a,
0x568fdf, 0x56b64b and the integrity check 0x568860; the tile's owner 0x570599 and unit 0x5691ed; the hut
test 0x57093f; the visibility bytes 0x56adfe, 0x56aebe, 0x56ae5b; the spent movement 0x56cddc with the
allowance 0x568da2; and the change of the current map 0x56e2c3 with its block copies.
Replaced and recorded, with the current map at that moment where it matters: the refresh 0x41f704 (`sight`;
engine::refresh has it for one map), the hut's outcome 0x54ab80, the question to a unit on an automatic order
0x436000 (its answer is an input), the tutorial text 0x45a4b0, the tile redraw 0x467d19, the redraw of the map
0x56e2c3 asks for. Two effects of replaced callees are varied: the refresh may clear the unit's orders (it wakes
units), the hut may change the number of unit records.
Replaced without a record: the message pump 0x4029f0, the city window 0x4ede27, the pauses 0x45a815, the key
state behind 0x691a7c, the resource pictures 0x40d166/0x58a338.
Network games (0x607652 >= 3) are not run.

With --sight N the refresh runs unchanged too, on N further contexts with a unit crossing alone, and the report
counts on which map tiles become explored. With --switch the report lists what 0x56e2c3 copies.
The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/map_crossing_check.py --sight 400 --switch \\
      --report docs/evidence/map-crossing.json --vectors docs/evidence/map-crossing-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import map_transit_check as mt

ROUTINE, SWITCH = 0x571FA0, 0x56E2C3
MAPS = 4
HUMANS, ON_SCREEN, BATTLE, STATE, TURN = 0x60765B, 0x67A6E0, 0x6031B8, 0x60763E, 0x607648
MODE, LAST_MAP, HUTS, SEED, MAP_ROW = 0x65B63C, 0x6705AE, 0x5F5ED6, 0x6705A8, 0x670518
POLICY, UNIT_POINT, CACHES, CACHE_TABLE = 0x5F7270, 0x5F5EB8, 0x5DEAD0, 0x676318
STUBS, CACHE = 0x10F800, 0x230000
FIELDS = (("x", 0, "h"), ("y", 2, "h"), ("map", 4, "h"), ("kind", 8, "B"), ("owner", 9, "b"), ("status", 6, "H"),
          ("spent", 0xA, "B"), ("seen", 0xB, "B"), ("last", 0xD, "b"), ("fuel", 0xF, "b"), ("counter", 0x10, "b"),
          ("orders", 0x11, "b"), ("word", 0x14, "h"), ("prev", 0x1A, "h"), ("next", 0x1C, "h"))
MARKS = {0x57216C: "no map given: the movement is spent", 0x57222C: "impassable there", 0x57233D: "foreign unit there",
         0x5722E7: "hidden submarine found", 0x57235B: "land unit, sea there", 0x572379: "ship, land there",
         0x572392: "question only", 0x5723A3: "crossed", 0x56BAFC: "ship crossing", 0x56C012: "cargo taken",
         0x56BE75: "sentried for this ship looked at", 0x56BF38: "land unit of a computer civ, policy 1",
         0x5725C3: "unarmed unit to the bottom", 0x5726F0: "hut entered", 0x572793: "automatic order questioned",
         0x5727EE: "return counter cleared", 0x572875: "number of units changed", 0x572886: "orders lost",
         0x5728AB: "automatic order refused: movement spent", 0x5728DA: "settler-like role notes the turn",
         0x572920: "orders 2 after refusal", 0x572952: "twenty refusals: movement spent"}


def random_case(rng):
    here = rng.randrange(MAPS)
    there = rng.choice([m for m in range(MAPS) if m != here] * 4 + [here, -1])
    at = (rng.randrange(mt.W), rng.randrange(mt.H))
    owner = rng.choice((0, 0, 1, 2, 3, 7))
    kinds = []
    for k in range(8):
        # 0, 1 ships; 2, 3, 4 land; 5, 6 air; 7 any
        domain = (2, 2, 0, 0, 0, 1, 1, rng.choice((0, 1, 2, 3)))[k]
        ship = domain == 2
        kinds.append({"flags": rng.choice((0, 0, 0x80, 8, 0x88) if ship else (0, 0, 8, 8)) | (rng.random() < 0.5) << 12,
                      "domain": domain, "range": rng.choice((0, 0, 1, 2)), "attack": rng.choice((0, 1, 4)),
                      "hold": rng.choice((0, 1, 2, 3, 8)) if ship else rng.choice((0, 0, 2)),
                      "role": rng.choice((0, 1, 3, 4, 4, 5, 6)), "any": rng.choice((0, 0, 0, 0xEF, 0x10, 0x30)),
                      "moves": rng.choice((0, 3, 6, 9, 18))})
    mover = rng.choice((0, 0, 0, 1, 2, 3, 4, 5, 6, 7))
    sea = kinds[mover]["domain"] == 2 or rng.random() < 0.3
    tiles = []
    for m in range(MAPS):
        wet = (sea if m != here else sea and rng.random() < 0.5) if rng.random() < 0.85 else rng.random() < 0.5
        flags = rng.choice((0, 0, 0, 2, 0x42, 0x82, 0xC2, rng.randrange(256) & ~1))
        who = rng.choice((owner, owner, 15, 15, 15, rng.randrange(16)))
        tiles.append([(10 if wet else rng.randrange(10)) | rng.randrange(16) << 4, flags, rng.randrange(256),
                      rng.randrange(256), rng.randrange(256), who << 4 | rng.randrange(16)])
    slot = rng.randrange(3)
    units = []

    def add(place, m, civ, kind):
        units.append({"x": place[0], "y": place[1], "map": m, "kind": kind, "owner": civ, "live": rng.random() < 0.95,
                      "status": rng.randrange(1 << 16) & (0xFFFF if rng.random() < 0.3 else 0x7FFF),
                      "spent": rng.randrange(20), "seen": rng.choice((0, rng.randrange(256))), "fuel": rng.randrange(4),
                      "last": rng.choice((there ^ 4, rng.randrange(-1, 8))),
                      "counter": rng.choice((0, 0, 1, 18, 19, 20, 32, 33, 46, 47, 48, 127, -5)),
                      "orders": rng.choice((-1, -1, 1, 2, 3, 3, 3, 0xC, 0xB, 6)),
                      "word": rng.choice((slot, slot, -1, rng.randrange(12)))})

    for _ in range(slot):
        add(at, rng.choice((here, there)) % MAPS, owner, rng.randrange(8))
    add(at, here, owner, mover)
    units[slot]["live"] = True
    for _ in range(rng.choice((0, 1, 2, 3, 5, 7))):
        add(at, here, owner, rng.choice((0, 1, 2, 2, 3, 4, 5, 6, 7)))
    if there >= 0 and there != here:
        foreign = rng.random() < 0.3
        other = rng.choice([c for c in range(8) if c != owner])
        for _ in range(rng.choice((0, 0, 0, 1, 1, 1, 2))):
            add(at, there, other if foreign else owner, rng.randrange(8))
        if foreign and rng.random() < 0.3:  # one or two submarines nobody has seen
            for _ in range(rng.choice((1, 2))):
                add(at, there, other, 0)
                units[-1].update(live=True, seen=0)
            for u in units:
                u["live"] &= u["map"] != there or u["kind"] == 0 and u["owner"] == other
            kinds[0]["flags"] |= 8
        elif not foreign and rng.random() < 0.1:    # both civs there, the tile ours
            add(at, there, other, rng.randrange(8))
            add(at, there, owner, rng.randrange(8))
        elif rng.random() < 0.08:           # a foreign city with nobody in it
            for u in units:
                u["live"] &= u["map"] != there
            tiles[there][1], tiles[there][5] = 2, other << 4
    for _ in range(rng.randrange(3)):       # elsewhere
        add((rng.randrange(mt.W), rng.randrange(mt.H)), rng.randrange(MAPS), rng.choice((owner, 5)), rng.randrange(8))
    bare = there >= 0 and there != here and rng.random() < 0.08
    if bare:                                # empty land for a hut, impassable, but not for this type
        for u in units:
            u["live"] &= u["map"] != there
        tiles[there][1], tiles[there][5] = 0, 0xF0
        if kinds[mover]["domain"] != 2:
            tiles[there][0] = rng.randrange(10)
    # The unit flag and the owner of the tiles agree with the units, most of the time.
    for m in range(MAPS):
        tiles[m][1] &= ~1
        for u in units:
            if u["live"] and (u["x"], u["y"], u["map"]) == (*at, m):
                tiles[m][1] |= 1
                if rng.random() < 0.97:
                    tiles[m][5] = tiles[m][5] & 15 | u["owner"] << 4
    if rng.random() < 0.02:
        tiles[there][1] ^= 1
    impassable = [sum(1 << t for t in range(16) if rng.random() < (0.08 if kinds[mover]["domain"] != 2 or t != 10 else 0.05))
                  for _ in range(MAPS)]
    if bare:
        impassable[there] |= 1 << (tiles[there][0] & 15)
        kinds[mover]["any"] |= 0x10
    order = list(range(len(units)))
    rng.shuffle(order)
    last = {}
    for i in units:
        i["prev"] = i["next"] = -1
    for i in order:
        u = units[i]
        if u["live"]:
            key = (u["x"], u["y"], u["map"], u["owner"])
            if key in last:
                u["prev"], units[last[key]]["next"] = last[key], i
            last[key] = i
    # A hut is likely enough to matter: search a seed that puts one on the tile there.
    seeds = [rng.randrange(1 << 16) for _ in range(MAPS)]
    if bare or rng.random() < 0.65:
        seeds[there] = rng.choice([s for s in range(32) if hut_pattern(*at, s)] or [0]) + 32 * rng.randrange(2048)
        if rng.random() < 0.9:
            tiles[there][5] |= 0xF0 if not tiles[there][1] & 1 else 0
    return {"unit": slot, "there": there, "mode": rng.choice((2, 2, 2, 2, 2, 3, 3, 3, 0, 1)), "at": at, "here": here,
            "kinds": kinds, "tiles": tiles, "impassable": impassable, "units": units, "seeds": seeds,
            "huts": rng.choice((15, 15, 15, rng.randrange(16))), "humans": rng.randrange(256),
            "on_screen": owner if rng.random() < 0.6 else rng.randrange(8), "battle": rng.random() < 0.1,
            "air_huts": rng.random() < 0.5, "turn": rng.randrange(500),
            "policy": rng.choice((1, 1, 1, 0, 2)), "stop": rng.random() < 0.5, "woken": rng.random() < 0.15,
            "hut_units": rng.random() < 0.25, "noise": rng.randrange(1 << 30)}


def hut_pattern(x, y, seed):
    """Only to steer the cases: which seeds put a hut at x, y. The answer that counts is the original's."""
    a = (x + y) >> 1
    b = x - a
    return (a & 3) + 4 * (b & 3) == (seed + 13 * (b >> 2) + 11 * (a >> 2) + 8) & 31


class Original(mt.Machine):
    def __init__(self, binary, sight=False):
        super().__init__(binary)
        self.seen, self.calls, self.case, self.sight = set(), [], None, sight
        self.repairs = 0
        for address, note in MARKS.items():
            self.hook(address, lambda *_, note=note: self.seen.add(note))
        for address, pop in ((0x4029F0, 0), (0x4EDE27, 16), (0x45A815, 0), (0x58A338, 0), (0x490851, 0),
                             (0x45711A, 0)):
            self.hook(address, lambda *_, pop=pop: self.back(0, pop))
        self.hook(0x40D166, lambda *_: self.back(0x1004000))
        self.hook(STUBS, lambda *_: self.back(0, 4))
        self.cpu.mem_write(0x691A7C, struct.pack("<I", STUBS))
        self.hook(0x45A4B0, self._note("text", 4))
        self.hook(0x467D19, self._note("tile", 2))
        self.hook(0x577774, self._note("map", 0))
        self.hook(0x436000, self._ask)
        self.hook(0x54AB80, self._hut)
        self.hook(0x58FA59, self._repair)
        if sight:
            for address in (0x526ACA, 0x4796D0, 0x467C89, 0x467D9D, 0x571972, 0x5719C8):
                self.hook(address, lambda *_: self.back(0))
        else:
            self.hook(0x41F704, self._refresh)
        for address in (0x59769B, 0x5B0A5C):    # the assertion and the network wait: never
            self.hook(address, self._never)

    def _never(self, _cpu, address, *_):
        raise AssertionError(f"reached {address:#x}")

    def _repair(self, *_):
        self.repairs += 1
        self.back(0)

    def _note(self, name, n):
        def action(*_):
            tail = "" if name != "map" else f":{self.r(mt.CURRENT)}"
            self.calls.append(":".join([name, *(str(v) for v in self.args(n))]) + tail)
            self.back(0)
        return action

    def _refresh(self, *_):
        unit, notify = self.args(2)
        self.calls.append(f"sight:{unit}:{notify}:{self.r(mt.CURRENT)}")
        if self.case["woken"]:
            self.w(mt.UNITS + 40 * unit + 0x11, -1, "<b")
        self.back(0)

    def _hut(self, *_):
        self.calls.append(f"hut:{self.args(1)[0]}")
        if self.case["hut_units"]:
            self.w(mt.UNIT_COUNT, self.r(mt.UNIT_COUNT, "<h") + 1, "<h")
        self.back(0)

    def _ask(self, *_):
        self.calls.append(f"ask:{self.args(2)[1]}")
        self.back(int(self.case["stop"]))

    def setup(self, case):
        self.reset()
        self.seen, self.calls, self.case = set(), [], case
        noise = random.Random(case["noise"])
        x, y = case["at"]
        owner = case["units"][case["unit"]]["owner"]
        for address, value, fmt in (
                (mt.HEADER, mt.W, "<h"), (mt.HEADER + 2, mt.H, "<h"), (LAST_MAP, MAPS - 1, "<h"),
                (mt.CURRENT, case["here"], "<i"), (HUMANS, case["humans"], "<B"), (ON_SCREEN, case["on_screen"], "<i"),
                (BATTLE, case["battle"], "<h"), (STATE, 0x20 * case["air_huts"], "<H"), (TURN, case["turn"], "<h"),
                (HUTS, case["huts"], "<B"), (UNIT_POINT, 3, "<B")):
            self.w(address, value, fmt)
        size = mt.W // 2 * mt.H * 6
        self.offset = (mt.W // 2 * y + (x >> 1)) * 6
        for m in range(MAPS):
            data = bytearray(noise.randbytes(size))
            if self.sight:                  # nothing explored, no unit or city elsewhere
                for i in range(0, size, 6):
                    data[i + 1] &= 0x3C
                    data[i + 4], data[i + 5] = 0, 0xF0
            data[self.offset:self.offset + 6] = bytes(case["tiles"][m])
            self.cpu.mem_write(mt.MAPS + 0x1000 * m, bytes(data))
            self.w(mt.TABLE + 4 * m, mt.MAPS + 0x1000 * m, "<I")
            for civ in range(8):
                self.w(CACHE_TABLE + 32 * m + 4 * civ, CACHE + 0x800 * m + 0x100 * civ, "<I")
                self.w(CACHES + 4 * civ, CACHE + 0x800 * case["here"] + 0x100 * civ, "<I")
            self.w(MAP_ROW + 36 * m, case["seeds"][m], "<H")
            for t in range(16):
                self.w(mt.IMPASSABLE + 792 * m + 24 * t,
                       -2 if case["impassable"][m] >> t & 1 else noise.choice((-1, 0, 1, 7)), "<b")
        self.w(mt.ACTIVE, mt.MAPS + 0x1000 * case["here"], "<I")
        self.w(SEED, case["seeds"][case["here"]], "<H")
        # The civ's policy byte for the landmass here; every other civ's and landmass's says otherwise.
        landmass = case["tiles"][case["here"]][3]
        for civ in range(8):
            self.cpu.mem_write(POLICY + 3348 * civ, bytes([0 if case["policy"] == 1 else 1]) * 256)
        self.w(POLICY + 3348 * owner + landmass, case["policy"], "<B")
        for k, row in enumerate(case["kinds"]):
            base = mt.TYPES + 40 * k
            self.cpu.mem_write(base, noise.randbytes(40))
            for at, key, fmt in ((4, "flags", "<I"), (9, "domain", "<b"), (0xA, "moves", "<b"), (0xB, "range", "<b"),
                                 (0xC, "attack", "<b"), (0x11, "hold", "<b"), (0x12, "role", "<b"), (0x24, "any", "<B")):
                self.w(base + at, row[key], fmt)
        for i, u in enumerate(case["units"]):
            base = mt.UNITS + 40 * i
            self.cpu.mem_write(base, bytes(40))
            for key, at, fmt in FIELDS:
                self.w(base + at, u[key], "<" + fmt)
            self.w(base + 0x1E, 100 + i if u["live"] else 0)
        self.w(mt.UNIT_COUNT, len(case["units"]), "<h")

    def run(self, case):
        self.setup(case)
        self.allowance = self.call(0x568DA2, case["unit"]) & 0xFF
        answer = self.call(ROUTINE, case["unit"], case["there"], case["mode"])
        assert self.r(MODE, "<B") == case["mode"] and self.r(STATE, "<H") == 0x20 * case["air_huts"] | 4
        units = [{key: self.r(mt.UNITS + 40 * i + at, "<" + fmt) for key, at, fmt in FIELDS}
                 | {"live": self.r(mt.UNITS + 40 * i + 0x1E) != 0} for i in range(len(case["units"]))]
        tiles = [bytes(self.cpu.mem_read(mt.MAPS + 0x1000 * m + self.offset, 6)) for m in range(MAPS)]
        return answer, self.r(mt.CURRENT), units, tiles


def unit_text(u):
    return ":".join(str(int(u[key])) for key, _, _ in FIELDS) + f":{int(u['live'])}"


def encode(case, o, result):
    answer, current, units, tiles = result
    changed = [f"{i}={unit_text(u)}" for i, u in enumerate(units) if unit_text(u) != unit_text(case["units"][i])]
    return " ".join([
        f"{case['unit']}:{case['there']}:{case['mode']}:{case['here']}",
        ":".join(str(int(case[k])) for k in ("huts", "humans", "on_screen", "battle", "air_huts", "turn", "policy", "stop",
                                             "woken", "hut_units")) + f":{o.allowance}",
        ",".join(":".join(str(row[k]) for k in ("flags", "domain", "range", "attack", "hold", "role", "any"))
                 for row in case["kinds"]),
        ",".join(bytes(t).hex() for t in case["tiles"]), ":".join(map(str, case["impassable"])),
        ":".join(map(str, case["seeds"])), ",".join(map(unit_text, case["units"])), str(answer), str(current),
        ",".join(t.hex() for t in tiles), ",".join(changed) or "-", ",".join(o.calls) or "-"])


HEADER_TEXT = ("# unit:map-asked-for:mode:map-here huts:humans:on-screen:battle:air-huts:turn:policy:stop:woken:hut-units:"
               "allowance unit-types(flags:domain:range:attack:hold:role:any-terrain) tile-on-maps-0..3 impassable-masks "
               "map-seeds units(" + ":".join(k for k, _, _ in FIELDS) + ":live) answer current-map tiles-after "
               "changed-units calls\n")


def sight_runs(binary, count, seed):
    """The refresh unchanged: which map's tiles does a crossing explore, and for whom?"""
    o, rng = Original(binary, sight=True), random.Random(seed)
    out = {"contexts": 0, "crossed": 0, "tiles explored on the new map": 0, "tiles explored on any other map": 0,
           "explored for another civ": 0, "crossings that explored nothing": 0}
    while out["contexts"] < count:
        case = random_case(rng)
        me = case["units"][case["unit"]]
        me["prev"] = me["next"] = -1
        case["units"], case["unit"] = [me], 0
        if case["there"] < 0 or case["mode"] & 2 == 0:
            continue
        for m, t in enumerate(case["tiles"]):
            t[1] &= 0x3C
            t[1] |= m == case["here"]
            t[4], t[5] = 0, me["owner"] << 4 if m == case["here"] else 0xF0
        answer = o.run(case)[0]
        out["contexts"] += 1
        out["crossed"] += answer
        new = 0
        for m in range(MAPS):
            data = o.cpu.mem_read(mt.MAPS + 0x1000 * m, mt.W // 2 * mt.H * 6)
            for i in range(4, len(data), 6):
                if data[i]:
                    new += m == case["there"]
                    out["tiles explored on the new map" if m == case["there"] else "tiles explored on any other map"] += 1
                    out["explored for another civ"] += data[i] != 1 << me["owner"]
        out["crossings that explored nothing"] += bool(answer) and not new
    return out


def switch_copies(binary):
    """What 0x56e2c3 copies when the current map changes: every write, with the table it comes from."""
    from unicorn import UC_HOOK_MEM_WRITE
    o = Original(binary)
    o.reset()
    copies, writes = [], []
    o.hook(0x5B1060, lambda *_: copies.append(o.args(3)))
    o.w(LAST_MAP, 3, "<h")
    o.cpu.hook_add(UC_HOOK_MEM_WRITE, lambda _c, _k, at, size, value, _u: writes.append((at, size)),
                   begin=0x5CC000, end=0x68BFFF)
    sources = {}
    for to in (1, 2):
        copies.clear()
        o.w(mt.CURRENT, 0)
        o.call(SWITCH, to, 0, 0)
        for target, source, size in copies:
            sources.setdefault((target, size), []).append(source)
    blocks = [{"to": hex(target), "bytes": size, "from map 0 at": hex(2 * a - b), "bytes per map": b - a}
              for (target, size), (a, b) in sources.items()]
    inside = [(t, t + s) for t, s in sources]
    single = sorted({at for at, size in writes if not any(lo <= at < hi for lo, hi in inside)})
    return {"blocks": blocks, "single values written": [hex(v) for v in single]}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--seed", type=int, default=5719)
    p.add_argument("--sight", type=int, default=0)
    p.add_argument("--switch", action="store_true")
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng = Original(binary), random.Random(a.seed)
    lines, marks = [], {note: 0 for note in MARKS.values()}
    kinds = dict.fromkeys(("answer 1", "answer 0", "unit changed map", "with company", "unit lost movement"), 0)
    spent_only = set()
    for _ in range(a.count):
        case = random_case(rng)
        result = o.run(case)
        for note in o.seen:
            marks[note] += 1
        answer, _, units, _ = result
        before = case["units"]
        moved = [i for i, u in enumerate(units) if u["map"] != before[i]["map"]]
        kinds["answer 1" if answer else "answer 0"] += 1
        kinds["unit changed map"] += case["unit"] in moved
        kinds["with company"] += len(moved) > 1
        if any(u["spent"] != before[i]["spent"] for i, u in enumerate(units)):
            kinds["unit lost movement"] += 1
            spent_only.add(tuple(sorted(o.seen & {MARKS[0x57216C], MARKS[0x5728AB], MARKS[0x572952]})))
        lines.append(encode(case, o, result))
    assert o.repairs == 0, "a stack was repaired: the cases must hold consistent stacks"
    text = HEADER_TEXT + "\n".join(lines) + "\n"
    report = {"probe": "tools/map_crossing_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "routine": hex(ROUTINE),
              "evidence": "native probe", "contexts": a.count, "seed": a.seed, "outcomes": kinds,
              "contexts_reaching": marks,
              "every loss of movement came with one of": sorted({n for s in spent_only for n in s}),
              "a loss of movement without them": () in spent_only,
              "replaced": ["0x41f704 refresh (recorded; may clear the unit's orders)", "0x54ab80 hut outcome (recorded; may "
                           "change the unit count)", "0x436000 question (answer supplied)", "0x45a4b0 text", "0x467d19 redraw",
                           "0x577774 redraw", "0x4029f0 message pump", "0x4ede27 city window", "0x45a815 pause",
                           "[0x691a7c] key state", "0x40d166, 0x58a338 pictures"],
              "supplied": ["one tile on four maps", "impassable terrain and seed per map", "eight unit types", "the units",
                           "humans, civ on screen, turn", "the civ's policy byte for the landmass"],
              "not_reached": ["network games (0x607652 >= 3)", "a unit off the map", "a unit on another map than the current one",
                              "a broken stack list", "0x5de648 other than 0",
                              "0x5724f9..0x57259e (barbarians and the visibility of the tile): it needs an owner that differs "
                              "from itself"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.sight:
        report["sight"] = sight_runs(binary, a.sight, a.seed + 1)
    if a.switch:
        report["map_switch"] = switch_copies(binary)
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in report if k not in ("replaced", "supplied", "not_reached")}, indent=1))


if __name__ == "__main__":
    main()
