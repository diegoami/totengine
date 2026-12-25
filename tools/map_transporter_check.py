#!/usr/bin/env python3
"""Original transporter test 0x573c1f(unit, x, y, map) and the far end of a transporter 0x572cbd(1, x, y,
map) (#22, #183), executed whole from the unpatched civ2.bak under Unicorn.

0x573c1f answers whether the unit may use the transporter on the tile; with y = -1 its x is the number of a
transporter instead (the caller 0x57448f). 0x572cbd names the map at the other end. Together they are the
first half of the human's command 0x549ce7 outside a city.

Every callee runs unchanged: the search 0x573ddc, the tile record 0x56fff0 and its readers 0x570f15,
0x570169, 0x57054f, 0x5700ff, and the terrain test 0x57073a. Nothing is replaced. The probe supplies the
transporter table 0x6031e8 (14 bytes a record, count 0x5f5ee4), the link table, the tiles and the impassable
terrain of four maps. The current map's slot in 0x6762e8 holds other data, as a trap.
The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/map_transporter_check.py --report docs/evidence/map-transporter.json \\
      --vectors docs/evidence/map-transporter-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import map_transit_check as mt

MAY_USE, FAR_END = 0x573C1F, 0x572CBD
SITES, SITE_COUNT = 0x6031E8, 0x5F5EE4
MARKS = {0x573D5A: "a usable link joins the two maps", 0x573D92: "no foreign unit there", 0x573DC1: "allowed"}


def random_case(rng):
    at = (rng.randrange(mt.W), rng.randrange(mt.H))
    here = rng.randrange(4)
    sites = []
    for _ in range(rng.choice((1, 1, 2, 3, 5))):
        place = at if rng.random() < 0.7 else (rng.randrange(mt.W), rng.randrange(mt.H))
        far = place if rng.random() < 0.7 else (rng.randrange(mt.W), rng.randrange(mt.H))
        a, b = rng.randrange(4), rng.randrange(4)
        if rng.random() < 0.7:
            a, b = rng.choice(((here, b), (a, here)))
        sites.append((*place, a, *far, b, rng.choice((-1, 0, 1, 2, 7, 7))))
    links = []
    for _ in range(rng.choice((0, 1, 2, 3, 4, 8, 16))):
        a, b = rng.randrange(4), rng.randrange(4)
        if rng.random() < 0.6:
            s = rng.choice(sites)
            a, b = rng.choice(((s[2], s[5]), (s[5], s[2])))
        links.append((rng.choice((-1,) + (a,) * 9), b, rng.randrange(256)))
    owner = rng.choice((0, 1, 2, 3, 7))
    tiles = []
    for _ in range(4):
        flags = rng.choice((0, 0, 0, 1, 1, 2, 3, 0x82, rng.randrange(256)))
        who = rng.choice((owner, 15, rng.randrange(16)))
        tiles.append([rng.randrange(256), flags, rng.randrange(256), rng.randrange(256), rng.randrange(256),
                      who << 4 | rng.randrange(16)])
    number = rng.randrange(len(sites)) if rng.random() < 0.15 else -1
    return {"map": here, "at": at, "sites": sites, "number": number, "links": links, "owner": owner,
            "use": rng.choice((0, 1, 3, 5, 0xFF, 0x7FFF, -1, -1, -1, -32768, rng.randrange(-32768, 32768))),
            "flags": rng.choice((0, 0, 0, 0xEF, 0x10, rng.randrange(256))), "tiles": tiles,
            "impassable": [sum(1 << t for t in range(16) if rng.random() < 0.2) for _ in range(4)],
            "off": rng.randbytes(6), "current": rng.randrange(4), "noise": rng.randrange(1 << 30)}


def found(case):
    """Whether the original finds a live transporter: without one it reads the bytes before the table."""
    return case["number"] >= 0 or any(
        s[:2] == case["at"] and case["map"] in (s[2], s[5]) and s[6] != -1 for s in case["sites"])


class Original(mt.Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.seen = set()
        for address, note in MARKS.items():
            self.hook(address, lambda *_, note=note: self.seen.add(note))

    def run(self, case):
        self.reset()
        self.seen = set()
        noise = random.Random(case["noise"])
        self.w(mt.HEADER, mt.W, "<h")
        self.w(mt.HEADER + 2, mt.H, "<h")
        size = mt.W // 2 * mt.H * 6
        x, y = case["at"]
        offset = (mt.W // 2 * y + (x >> 1)) * 6
        self.w(mt.CURRENT, case["current"])
        for m in range(4):
            data = bytearray(noise.randbytes(size))
            data[offset:offset + 6] = bytes(case["tiles"][m])
            place = mt.MAPS + 0x1000 * m
            self.cpu.mem_write(place, bytes(data))
            if m == case["current"]:
                self.w(mt.ACTIVE, place, "<I")
                place = mt.MAPS + 0x4000
                self.cpu.mem_write(place, noise.randbytes(size))
            self.w(mt.TABLE + 4 * m, place, "<I")
            for t in range(16):
                self.w(mt.IMPASSABLE + 792 * m + 24 * t,
                       -2 if case["impassable"][m] >> t & 1 else noise.choice((-1, 0, 1, 7)), "<b")
        self.cpu.mem_write(mt.OFF_MAP, case["off"])
        for i, link in enumerate(case["links"]):
            self.cpu.mem_write(mt.LINKS + 3 * i, struct.pack("<bbB", *link))
        self.w(mt.LINK_COUNT, len(case["links"]))
        for i, (x1, y1, a, x2, y2, b, kind) in enumerate(case["sites"]):
            self.cpu.mem_write(SITES + 14 * i, struct.pack("<hhbBhhbbBB", x1, y1, a, noise.randrange(256), x2, y2, b,
                                                           kind, noise.randrange(256), noise.randrange(256)))
        # The far end's search looks one record past the last: dead there, as the game leaves it.
        self.w(SITES + 14 * len(case["sites"]) + 11, -1, "<b")
        self.w(SITE_COUNT, len(case["sites"]))
        kind = noise.randrange(1, 80)
        base = mt.TYPES + 40 * kind
        self.cpu.mem_write(base, noise.randbytes(40))
        self.w(base + 0x20, case["use"], "<h")
        self.w(base + 0x24, case["flags"], "<B")
        unit = noise.randrange(12)
        self.cpu.mem_write(mt.UNITS + 40 * unit, struct.pack("<hhh", x, y, case["map"]))
        self.w(mt.UNITS + 40 * unit + 8, kind, "<B")
        self.w(mt.UNITS + 40 * unit + 9, case["owner"], "<b")
        far = self.call(FAR_END, 1, x, y, case["map"])
        where = (case["number"], -1) if case["number"] >= 0 else (x, y)
        if not found(case):
            return None, far
        return self.call(MAY_USE, unit, *where, case["map"]) & 0xFF, far


def encode(case, may, far):
    return " ".join([
        str(case["map"]), f"{case['at'][0]}:{case['at'][1]}", str(case["number"]),
        f"{case['use']}:{case['flags']}:{case['owner']}",
        ",".join(":".join(map(str, s)) for s in case["sites"]),
        ",".join(f"{a}:{b}" for a, b, _ in case["links"]) or "-",
        ",".join(bytes(r).hex() for r in case["tiles"]), case["off"].hex(), ":".join(map(str, case["impassable"])),
        "-" if may is None else str(may), str(far)])


HEADER_TEXT = ("# map x:y number(-1 by place) use:flags:owner transporters(x:y:map:x:y:map:byte-11) links(a:b) "
               "tile-on-maps-0..3 off-map-record impassable-terrain-masks may-use(- none found, not run) far-end\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--seed", type=int, default=5731)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng = Original(binary), random.Random(a.seed)
    lines, marks = [], {note: 0 for note in MARKS.values()}
    kinds = dict.fromkeys(("allowed", "refused", "no live transporter, 0x573c1f not run", "by number", "far end found",
                           "no far end"), 0)
    for _ in range(a.count):
        case = random_case(rng)
        may, far = o.run(case)
        for note in o.seen:
            marks[note] += 1
        kinds["no live transporter, 0x573c1f not run" if may is None else "allowed" if may else "refused"] += 1
        kinds["by number"] += case["number"] >= 0
        kinds["no far end" if far == -1 else "far end found"] += 1
        lines.append(encode(case, may, far))
    text = HEADER_TEXT + "\n".join(lines) + "\n"
    report = {"probe": "tools/map_transporter_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "routines": [hex(MAY_USE), hex(FAR_END)],
              "evidence": "native probe", "contexts": a.count, "seed": a.seed, "outcomes": kinds,
              "contexts_reaching": marks, "replaced": [],
              "supplied": ["transporter table and count", "link table and count", "four maps' tiles",
                           "impassable terrain per map", "one unit and its type"],
              "not_reached": ["0x573c1f without a live transporter: it then reads the 14 bytes before the table; its "
                              "callers look at the tile first", "0x572cbd modes 2 and 3",
                              "a live record behind the last transporter (0x572cbd looks one too far)"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"outcomes": kinds, "reaching": marks}, indent=1))


if __name__ == "__main__":
    main()
