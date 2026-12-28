#!/usr/bin/env python3
"""The original's AI on its way to another map (#183), executed from the unpatched civ2.bak under Unicorn:

* the draw 0x574505(unit, map), whole: does the unit go there now?
* the nearest transporter the unit may use, 0x5743e3(unit, limit), whole;
* the block 0x516a6e..0x516d97 of the unit AI 0x50ee31, from a hand-made frame, with links, transporters
  and four maps (tools/ai_settler_maps_check.py runs the same block with an empty table of links).

Every callee runs unchanged (0x57393c, 0x573e89, 0x573c1f, 0x572cbd, 0x5704fa, 0x57042e, 0x505b1f, 0x566c40 and
their readers) but three: the crossing 0x571fa0, recorded with its arguments (tools/map_crossing_check.py runs
that whole), and the C library's rand 0x5b11d0, whose answers are an input and whose
calls are counted, and the menu that 0x573e89 makes and unmakes (0x557b4b, 0x55822a) without showing it to a computer.
The probe supplies the transporter table, the link table, the tiles and closed terrain of four maps, the record
0x672860 for places off the map, the unit, its type, the civ's leader and the game's words. The unit has nobody
with it and its civ is a computer's; the table 0x6762e8 holds other data for the current map, as a trap.
The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/ai_map_way_check.py --report docs/evidence/ai-map-way.json \\
      --vectors docs/evidence/ai-map-way-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import map_transit_check as mt

DRAW, NEAREST, BLOCK = 0x574505, 0x5743E3, 0x516A6E
SITES, SITE_COUNT = 0x6031E8, 0x5F5EE4
FAMILY, TURN, DIFFICULTY, HUMANS, LAST_MAP, FLAT = 0x607782, 0x607648, 0x607658, 0x60765B, 0x6705AE, 0x607638
CIVS, LEADER_MAP = 0x5F68AE, 0x606F80
POLICY = 0x5F7270
STOPS = {0x516D97: "on", 0x51B170: "crossed", 0x51B16B: "passed", 0x51B166: "sent"}
MARKS = {0x574626: "draw: fantasy", 0x57462B: "draw: science fiction", 0x57466E: "draw: barbarians",
         0x574740: "draw: whole barbarians", 0x574795: "draw: early barbarians", 0x516B39: "block: crosses by itself",
         0x516C3B: "block: takes the transporter", 0x516C86: "block: leaves the transporter",
         0x516D3F: "block: sent to a transporter", 0x573D92: "a usable link"}
W, H = 24, 16
FRAME, SP = 0x10E000, 0x10C000


def random_case(rng):
    here = rng.randrange(4)
    at = (rng.randrange(W // 2) * 2, rng.randrange(H // 2) * 2)
    if rng.random() < 0.5:
        at = (at[0] + 1, at[1] + 1)
    owner = rng.choice((0, 1, 2, 3, 7))
    fly, use = (rng.choice((0, 0, 1, 3, 5, 0xFF, -1, rng.randrange(-32768, 32768))) for _ in range(2))
    sites = []
    for _ in range(rng.choice((0, 1, 1, 2, 3, 5))):
        place = at if rng.random() < 0.3 else ((at[0] + rng.randrange(-7, 8)) % W, max(0, min(H - 1, at[1] + rng.randrange(-7, 8))))
        a, b = rng.choice(((here, rng.randrange(4)), (rng.randrange(4), here), (rng.randrange(4), rng.randrange(4))))
        sites.append((*place, a, *place, b, rng.choice((0, 1, 7, 7))))
    links = []
    for _ in range(rng.choice((0, 1, 2, 3, 6, 16))):
        a, b = rng.randrange(4), rng.randrange(4)
        if sites and rng.random() < 0.6:
            s = rng.choice(sites)
            a, b = rng.choice(((s[2], s[5]), (s[5], s[2])))
        links.append((a, b, rng.randrange(256)))
    sea = rng.random() < 0.3
    on_site = [any(s[:2] == at and m in (s[2], s[5]) for s in sites) for m in range(4)]
    tiles = []
    for m in range(4):
        flags = rng.choice((0, 0, 0, 0, 1, 2, 3, 0x10, 0x42, 0x80))
        who = rng.choice((owner, owner, 15, rng.randrange(8)))
        if on_site[m] and rng.random() < 0.9:
            flags, who = 0x82 | rng.randrange(2), rng.choice((owner, owner, rng.randrange(8), 15))
        terrain = 10 if sea else rng.randrange(10)
        tiles.append([terrain if rng.random() < 0.9 else rng.randrange(16), flags, rng.randrange(256),
                      rng.randrange(1, 64) + 64 * m, rng.randrange(256), who << 4 | rng.randrange(16)])
    going = rng.random() < 0.4
    goal = rng.choice(((*at, here), (*at, here), (*at, (here + 1) % 4), (at[0] ^ 1, at[1], here), (-1, -1, here)))
    family, difficulty = rng.choice((0, 0, 1, 2, 2)), rng.choice((0, 2, 4, 4, 5))
    if owner == 0 and family == 0:
        difficulty = 5      # below it the draw reads a local that nothing wrote
    draws = [rng.choice((0, 0, 0, 1, 6, 12, 18, 50, 100, 250, 384, 576, 1152, rng.randrange(32768))) for _ in range(3)]
    damage, turn = rng.choice((0, 0, 3, 9, 10, 20)), rng.choice((0, 5, 19, 20, 24, 25, 60, 150, 300, 599))
    if owner == 0 and rng.random() < 0.3:
        # Wounded, late and in science fiction: the one draw of barbarians that asks how far the map is.
        family, damage, turn, draws[0] = 1, 20, 599, 32 * rng.randrange(1, 32)
    return {"map": here, "at": at, "owner": owner, "sites": sites, "links": links, "fly": fly, "use": use,
            "barred": rng.choice((0, 0, 0, 1 << rng.randrange(4))), "domain": rng.choice((0, 0, 0, 1, 2)),
            "role": rng.choice((0, 1, 2, 3, 4, 4, 5, 5, 6, 7)), "flags": rng.choice((0, 0, 0, 0x10)),
            "tiles": tiles, "impassable": [sum(1 << t for t in range(16) if rng.random() < 0.1) for _ in range(4)],
            "off": [rng.randrange(256) for _ in range(6)], "orders": 12 if going else rng.choice((255, 255, 3, 28)),
            "goal": goal, "damage": damage, "family": family,
            "turn": turn, "difficulty": difficulty,
            "leader": rng.randrange(21), "home": rng.randrange(4), "policy": rng.choice((0, 1, 4, 4, 5)),
            "target": rng.randrange(4), "limit": rng.choice((1, 3, 6, 6, 9)), "flat": rng.random() < 0.3,
            "draws": draws, "noise": rng.randrange(1 << 30)}


class Original(mt.Machine):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn.x86_const import UC_X86_REG_EBP
        self.bp = UC_X86_REG_EBP
        self.cpu.mem_map(0, 0x1000)
        self.seen, self.drawn, self.crossed, self.case, self.stop = set(), 0, [], None, None
        for address, note in MARKS.items():
            self.hook(address, lambda *_, note=note: self.seen.add(note))
        self.hook(0x5B11D0, self._rand)
        self.hook(0x571FA0, self._cross)
        self.hook(0x557B4B, lambda *_: self.back(0, 4))
        self.hook(0x55822A, lambda *_: self.back(0))
        for address, name in STOPS.items():
            self.hook(address, lambda *_, name=name: self._end(name))

    def _rand(self, *_):
        self.drawn += 1
        self.back(self.case["draws"][self.drawn - 1])

    def _cross(self, *_):
        self.crossed.append(self.args(3))
        self.back(1)

    def _end(self, name):
        self.stop = name
        self.cpu.emu_stop()

    def setup(self, case):
        self.reset()
        self.case, self.drawn, self.crossed, self.stop = case, 0, [], None
        noise = random.Random(case["noise"])
        self.w(mt.HEADER, W, "<h")
        self.w(mt.HEADER + 2, H, "<h")
        size = W // 2 * H * 6
        x, y = case["at"]
        offset = (W // 2 * y + (x >> 1)) * 6
        self.w(mt.CURRENT, case["map"])
        self.w(LAST_MAP, 3, "<h")
        for m in range(4):
            data = bytearray(noise.randbytes(size))
            data[offset:offset + 6] = bytes(case["tiles"][m])
            place = mt.MAPS + 0x1000 * m
            self.cpu.mem_write(place, bytes(data))
            if m == case["map"]:
                self.w(mt.ACTIVE, place, "<I")
            self.w(mt.TABLE + 4 * m, place, "<I")
            for t in range(16):
                self.w(mt.IMPASSABLE + 792 * m + 24 * t,
                       -2 if case["impassable"][m] >> t & 1 else noise.choice((-1, 0, 1, 7)), "<b")
        self.cpu.mem_write(mt.OFF_MAP, bytes(case["off"]))
        for i, link in enumerate(case["links"]):
            self.cpu.mem_write(mt.LINKS + 3 * i, struct.pack("<bbB", *link))
        self.w(mt.LINK_COUNT, len(case["links"]))
        for i, (x1, y1, a, x2, y2, b, kind) in enumerate(case["sites"]):
            self.cpu.mem_write(SITES + 14 * i, struct.pack("<hhbBhhbbBB", x1, y1, a, noise.randrange(256), x2, y2, b,
                                                           kind, noise.randrange(256), noise.randrange(256)))
        self.w(SITES + 14 * len(case["sites"]) + 11, -1, "<b")
        self.w(SITE_COUNT, len(case["sites"]))
        self.kind = noise.randrange(1, 80)
        base = mt.TYPES + 40 * self.kind
        self.cpu.mem_write(base, noise.randbytes(40))
        self.w(base + 9, case["domain"], "<b")
        self.w(base + 0x11, 0, "<b")
        self.w(base + 0x12, case["role"], "<b")
        self.w(base + 0x15, case["barred"], "<B")
        self.w(base + 0x20, case["use"], "<h")
        self.w(base + 0x22, case["fly"], "<h")
        self.w(base + 0x24, case["flags"], "<B")
        self.unit = case["noise"] % 12
        record = mt.UNITS + 40 * self.unit
        self.cpu.mem_write(record, struct.pack("<hhh", x, y, case["map"]))
        self.w(record + 8, self.kind, "<B")
        self.w(record + 9, case["owner"], "<b")
        self.w(record + 0xC, case["damage"], "<B")
        self.w(record + 0xE, 0, "<B")
        self.w(record + 0x11, case["orders"], "<B")
        self.cpu.mem_write(record + 0x14, struct.pack("<hhh", *case["goal"]))
        self.cpu.mem_write(record + 0x1A, struct.pack("<hhi", -1, -1, 1))
        self.w(mt.UNIT_COUNT, self.unit + 1, "<h")
        self.w(FAMILY, case["family"], "<B")
        self.w(TURN, case["turn"], "<h")
        self.w(DIFFICULTY, case["difficulty"], "<B")
        self.w(HUMANS, 0xFF & ~(1 << case["owner"]), "<B")
        self.w(FLAT, 0x8000 if case["flat"] else 0, "<H")
        self.w(CIVS + 3348 * case["owner"], case["leader"], "<h")
        for row in range(21):
            self.w(LEADER_MAP + 60 * row, noise.randrange(4), "<B")
        self.w(LEADER_MAP + 60 * case["leader"], case["home"], "<B")

    def run(self, case):
        self.setup(case)
        draw = self.call(DRAW, self.unit, case["target"]) & 0xFF
        answers = [draw, self.drawn]
        self.setup(case)
        answers += [self.call(NEAREST, self.unit, case["limit"]), self.drawn]
        self.setup(case)
        land = case["tiles"][case["map"]][3]
        self.w(POLICY + 3348 * case["owner"] + land, case["policy"], "<B")
        for local, value in {0x168: self.unit, 0x180: case["owner"], 0xD0: case["at"][0], 0xE4: case["at"][1],
                             0x10C: case["map"], 0xFC: land, 0x34: -77}.items():
            self.w(FRAME - local, value)
        self.cpu.reg_write(self.bp, FRAME)
        self.cpu.reg_write(self.sp, SP)
        self.cpu.emu_start(BLOCK, 0, count=5_000_000)
        assert self.stop, "the block did not come to an end"
        record = mt.UNITS + 40 * self.unit
        goal = struct.unpack("<hhh", self.cpu.mem_read(record + 0x14, 6))
        assert all(c[0] == self.unit and c[2] == 2 for c in self.crossed)
        to = self.crossed[0][1] if self.crossed else -1
        block = f"{self.stop}:{to}:{self.r(record + 0x11, '<B')}:{self.r(record + 0xE, '<B')}:" + ":".join(map(str, goal))
        return ":".join(map(str, answers)), f"{block}:{self.r(FRAME - 0x34)}:{self.drawn}"


def encode(case, slot, answers, block):
    j = ":".join
    return " ".join([
        j(map(str, (case["map"], *case["at"], case["owner"], slot, case["orders"], *case["goal"], case["damage"]))),
        j(map(str, (case["use"], case["fly"], case["barred"], case["domain"], case["role"], case["flags"]))),
        j(map(str, (case["family"], case["turn"], case["difficulty"], case["home"], case["policy"], int(case["flat"])))),
        j(map(str, (case["target"], case["limit"], *case["draws"]))),
        ",".join(j(map(str, s)) for s in case["sites"]) or "-",
        ",".join(f"{a}:{b}" for a, b, _ in case["links"]) or "-",
        ",".join(bytes(r).hex() for r in case["tiles"]), bytes(case["off"]).hex(), j(map(str, case["impassable"])),
        answers, block])


HEADER_TEXT = ("# map:x:y:owner:slot:orders:goto-x:y:map:damage use:native:barred:domain:role:flags "
               "family:turn:difficulty:leader's-map:policy:flat target:limit:rand x3 "
               "transporters(x:y:map:x:y:map:byte-11) links(a:b) tile-on-maps-0..3 off-map-record "
               "impassable-terrain-masks goes:draws:nearest:draws "
               "exit:map-crossed-to:orders:mission:goto-x:y:map:local-0x34:draws\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--seed", type=int, default=5745)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng = Original(binary), random.Random(a.seed)
    lines, marks, exits, skipped = [], {note: 0 for note in MARKS.values()}, {}, 0
    outcomes = {"the draw says go": 0, "a transporter near": 0}
    while len(lines) < a.count:
        case = random_case(rng)
        # A tile that shows a transporter without a record: 0x573c1f would read the bytes before the table.
        here = case["tiles"][case["map"]]
        if here[1] & 0x82 == 0x82 and here[5] >> 4 != 15 and not any(
                s[:2] == case["at"] and case["map"] in (s[2], s[5]) for s in case["sites"]):
            skipped += 1
            continue
        o.seen = set()
        answers, block = o.run(case)
        for note in o.seen:
            marks[note] += 1
        exits[o.stop] = exits.get(o.stop, 0) + 1
        outcomes["the draw says go"] += answers.startswith("1")
        outcomes["a transporter near"] += answers.split(":")[2] != "-1"
        lines.append(encode(case, o.unit, answers, block))
    text = HEADER_TEXT + "\n".join(lines) + "\n"
    report = {"probe": "tools/ai_map_way_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "routines": [hex(DRAW), hex(NEAREST)],
              "block": "0x516a6e..0x516d97 of 0x50ee31", "evidence": "native probe", "contexts": a.count,
              "seed": a.seed, "outcomes": outcomes, "block_exits": exits, "contexts_reaching": marks,
              "replaced": ["0x571fa0, recorded", "0x5b11d0, its answers are an input",
                           "0x557b4b and 0x55822a, the menu made and unmade"],
              "not_reached": ["a unit with others on its square", "a person's civ",
                              "barbarians in an ordinary game below the highest difficulty: the draw reads a local "
                              "nothing wrote",
                              "a transporter on the map without its record"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"outcomes": outcomes, "exits": exits, "reaching": marks, "skipped": skipped}, indent=1))


if __name__ == "__main__":
    main()
