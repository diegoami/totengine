#!/usr/bin/env python3
"""Pollution and global warming inside the original's turn (#23): where the unpatched civ2.bak calls
the rules of tools/pollution_check.py, and what the turn's other steps do to the counters.

* `phase` 0x4cb01d(city): whole city phases on authored worlds, with the order of the calls;
* `round` 0x4702fc: the round close from its entry to the new turn number (stopped at 0x470354);
* `clean` 0x4a2560(unit, 9): the clean-up job and the polluted-tile counter;
* `load`  0x45f132(0x32, file) and 0x56fcb1(file, 0): the counters after the loader has read the
          game block and the maps of a file, one to four maps;
* `score` 0x486a80(civ): which copy of the counters the score's pollution line reads.

Run unchanged: growth, both totals passes, collection, production (Capitalization), support, disorder,
research, a human civ's forced anarchy, pollution, meltdown, upkeep; the warming with its terrain pass and the
power ranking; rand(). In the contexts where a computer civ discovers something 0x49dedf (what an
advance grants) is replaced, and 0x47e26b (what a computer city would build) returns after its
call of the totals 0x4c5268: whether that call runs a pass is the question there (it never does: 0x4c5289
compares the last city 0x5d75b8 with itself, so an unforced call returns the totals it has). Replaced everywhere, and declared in
the report: notices, views, redraws, the blast's animation, file reads (`load`) and memory for maps.
Nothing comes from the installation but the executable; the rules are
docs/evidence/pollution-turn-rules.txt, authored for this check.

  CIVTOT_HOME=... python3 tools/pollution_turn_check.py --report docs/evidence/pollution-turn.json \\
      --vectors docs/evidence/pollution-turn-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import palace_waste_check as palace
from palace_waste_check import CITY, CIV, HEIGHT, RADIUS, STORED, TILES, UNIT, tile
from totctl import parse_rules_text

RULES = Path(__file__).resolve().parents[1] / "docs/evidence/pollution-turn-rules.txt"
PHASE, ROUND, NUMBERED, JOB, SCORE = 0x4CB01D, 0x4702FC, 0x470354, 0x4A2560, 0x486A80
READ_BLOCK, READ_MAPS, FREAD = 0x45F132, 0x56FCB1, 0x5B3810
LIVE = ((0x60765E, "<b"), (0x60765F, "<b"), (0x607660, "<h"), (0x607662, "<h"))
ROWS = ((0x607784, "<b", 1), (0x607788, "<b", 1), (0x60778C, "<h", 2), (0x607794, "<h", 2))
RAND, INTENSITY, IMPASSABLE, KNOWN = 0x5E2590, 0x653804, 0x66F8C6, TILES + 0x4000
DISCOVERY, WORTH = 0x49DEDF, 0x47E2B2
SEEN = (0xFF, 0xFD, 0xFB, 0)                           # by all, not by civ 1, not by civ 2, by nobody
OCEAN, FACTORIES, PLANTS = 10, (15, 16, 19), (20, 21, 29)
KINDS = (("phase", 800), ("round", 300), ("clean", 200), ("load", 200), ("score", 100))
# What the call log names. A totals pass (0x4c5268) is told from a cached one by its worker pass.
STEPS = {0x4C596B: "growth", 0x4C109F: "totals", 0x4C6208: "production", 0x4C92A4: "support",
         0x4C998E: "mood", 0x4CA000: "research", 0x4CA17C: "pollution", 0x4CA6E0: "upkeep",
         0x4CAD56: "repairs", 0x52522F: "anarchy", 0x4357EC: "choices", 0x47E26B: "choice", 0x46E6CD: "barbarians",
         0x46FA3E: "warming", 0x46DE84: "power", 0x46FDBD: "history", 0x46DA89: "year"}
# Replaced: address -> bytes the callee pops. All UI, sound, network or files.
SILENT = {0x40D5E0: 8, 0x4C52EC: 0, 0x40D7E7: 0, 0x540633: 0, 0x4CBC30: 0, 0x40CF90: 0, 0x467D19: 0,
          0x467C89: 0, 0x577774: 0, 0x4C558F: 0, 0x45A4B0: 0, 0x45711A: 0, 0x4F0910: 0, 0x4EAA2C: 0,
          0x4EABED: 4, 0x4C0EE6: 0, 0x4796D0: 0, 0x5519B3: 0, 0x4EDE27: 16, 0x4EE10A: 0, 0x435FD0: 0,
          0x5346BE: 0, 0x557B4B: 4, 0x4357C8: 0, 0x4A1ABB: 0,  # text buffers
          0x4A1436: 0}  # the next research project
# Memory and pictures of a map, after its size is known.
LOADING = {0x56F349: 0, 0x56E16B: 0, 0x43ABC1: 0, 0x56DDA0: 0, 0x56F829: 0, 0x58FA97: 0}


class Original(palace.Original):
    def __init__(self, binary, rules):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary, rules)
        self.cpu.mem_map(0, 0x1000)                     # the exception chain at fs:[0]
        for i, row in enumerate(rules["IMPROVE"]["rows"][:68]):
            self.put_rule(0x5F6684 + 8 * i, int(row[1]))
            self.put_rule(0x5F6685 + 8 * i, int(row[2]))
        for i in range(100):                            # every advance exists and needs none
            self.put_rule(0x5D0A25 + 20 * i, 1)
            self.write(0x5D0A2A + 20 * i, -1, "<b")
        for i, row in enumerate(rules["TERRAIN"]["rows"][:11]):
            self.write(IMPASSABLE + 24 * i, -2 if row[15] == "yes" else -1, "<b")
        self.data = bytes(self.cpu.mem_read(0x5CC000, 0xC0000))
        self.log, self.granted, self.file = [], None, None

        def hook(address, action):
            self.cpu.hook_add(UC_HOOK_CODE, action, begin=address, end=address)

        for address, name in STEPS.items():
            hook(address, lambda _c, _a, _s, _u, name=name: self.log.append(
                f"{name}:{self.arg(0)}" if name in ("totals", "pollution") else name))
        for address, pop in SILENT.items():
            hook(address, lambda _c, _a, _s, _u, pop=pop: self.back(0, pop))
        for address, pop in LOADING.items():
            hook(address, lambda _c, _a, _s, _u, pop=pop: self.file is not None and self.back(0, pop))
        hook(0x411C50, lambda *_: self.back(-1))        # no city window is open
        hook(0x56E76E, lambda c, *_: c.reg_write(self.ip, 0x56E861))  # the map switch's pictures
        hook(DISCOVERY, self._grant)
        hook(WORTH, self._worth)
        hook(FREAD, self._read)
        self.cpu.ctl_flush_tb()                         # blocks translated before the hooks

    def arg(self, n):
        return struct.unpack("<i", self.cpu.mem_read(self.cpu.reg_read(self.sp) + 4 + 4 * n, 4))[0]

    def back(self, value, pop=0):
        esp = self.cpu.reg_read(self.sp)
        self.cpu.reg_write(self.ax, value & 0xFFFFFFFF)
        self.cpu.reg_write(self.sp, esp + 4 + pop)
        self.cpu.reg_write(self.ip, struct.unpack("<I", self.cpu.mem_read(esp, 4))[0])

    def _grant(self, *_):
        self.log.append("discovery")
        self.back(0)

    def _worth(self, cpu, *_):
        """0x47e26b has called the totals: leave it with 99, no opinion."""
        from unicorn.x86_const import UC_X86_REG_EBP, UC_X86_REG_EBX, UC_X86_REG_EDI, UC_X86_REG_ESI
        base = cpu.reg_read(UC_X86_REG_EBP)
        saved = struct.unpack("<3I", cpu.mem_read(base - 0x428 - 12, 12))
        for register, value in zip((UC_X86_REG_EDI, UC_X86_REG_ESI, UC_X86_REG_EBX), saved):
            cpu.reg_write(register, value)
        old, ret = struct.unpack("<2I", cpu.mem_read(base, 8))
        cpu.reg_write(UC_X86_REG_EBP, old)
        cpu.reg_write(self.sp, base + 8)
        cpu.reg_write(self.ax, 99)
        cpu.reg_write(self.ip, ret)

    def _read(self, cpu, *_):
        where, size, count = self.arg(0), self.arg(1), self.arg(2)
        data = self.file.get(where, bytes(size * count))
        assert len(data) == size * count, hex(where)
        if 0x5CC000 <= where < 0x68C000:
            cpu.mem_write(where, data)
        elif where >= 0x100000 and where < 0x110000:
            # The map header is read to the stack and copied from there.
            cpu.mem_write(where, self.file["header"][:len(data)])
        self.back(1)

    def reset(self):
        self.cpu.mem_write(0x5CC000, self.data)
        self.log, self.file = [], None

    def run(self, address, *args, stop=0x100000):
        self.cpu.mem_write(0x108000, struct.pack(f"<I{len(args)}i", 0x100000, *args))
        self.cpu.reg_write(self.sp, 0x108000)
        self.cpu.emu_start(address, stop, count=40_000_000)
        assert self.cpu.reg_read(self.ip) == stop, f"{address:#x} did not reach {stop:#x}"

    def read(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def live(self):
        return [self.read(a, f) for a, f in LIVE]

    def rows(self, count):
        return [[self.read(a + size * i, f) for a, f, size in ROWS] for i in range(count)]

    def put_counters(self, live, rows):
        for (a, f), value in zip(LIVE, live):
            self.write(a, value, f)
        for i, row in enumerate(rows):
            for (a, f, size), value in zip(ROWS, row):
                self.write(a + size * i, value, f)


def a_world(rng, polluted=0.25):
    n = STORED * HEIGHT
    land = [rng.choice((0, 1, 1, 2, 3, 3, 4, 4, 5, 7, 10)) for _ in range(n)]
    case = {"flat": rng.randrange(2), "difficulty": rng.randrange(6), "humans": rng.choice((2, 2, 2, 6, 0)),
            "terrain": land, "turn": rng.randrange(1, 400), "seed": rng.randrange(1 << 31),
            "improvements": [rng.choice((0x80, 0x90, 0x84, 0x88)) if t != OCEAN and rng.random() < polluted else
                             rng.choice((0, 0x10, 0x10, 0x14, 0x18, 0x30, 0x0C, 0x40, 0x42, 0xC2)) if t != OCEAN
                             else 0 for t in land],
            "visible": [rng.choice((0xFF, 0xFF) + SEEN) for _ in range(n)],
            "live": [rng.choice((0, 5, 11, 12, 15, 16, 17, 40)), rng.choice((0, 0, 1, 2)), rng.choice((0, 0, 3, 9)),
                     rng.choice((0, 3, 8, 14, 20, 60, 32767))],
            "row": [rng.choice((0, 7)), 0, rng.choice((0, 2)), rng.choice((0, 4, 31))]}
    places = []
    while len(places) < rng.randrange(2, 6):
        y = rng.randrange(3, HEIGHT - 3)
        x = 2 * rng.randrange(STORED) + y % 2
        if all(min(abs(x - a), 2 * STORED - abs(x - a)) + abs(y - b) >= 2 for a, b in places):
            places.append((x, y))
    case["cities"] = []
    for i, (x, y) in enumerate(places):
        built = sum(1 << b for b in FACTORIES + PLANTS + (4, 11, 13, 18)
                    if rng.random() < (0.6 if b in FACTORIES or b == 21 else 0.12))
        case["cities"].append({"x": x, "y": y, "owner": rng.choice((1, 1, 1, 2, 3)), "size": rng.randrange(1, 25),
                               "flags": rng.choice((0, 0, 1, 1, 0x2001)), "built": built})
        case["improvements"][tile(x, y)], case["terrain"][tile(x, y)] = 0x12, rng.choice((1, 2, 3, 4))
        case["visible"][tile(x, y)] = 0xFF
    return case


def case_phase(rng):
    case = a_world(rng, rng.choice((0.05, 0.3)))
    # No airbase or transporter: the engine's workers refuse such a tile, the original's do not
    # (docs/tracks/fragments/U.md, findings).
    case["improvements"] = [i & ~0x42 if i & 0x42 in (0x42, 0x40) else i for i in case["improvements"]]
    case["city"] = rng.randrange(len(case["cities"]))
    case["governments"] = [rng.choice((1, 2, 3, 4, 5, 6, 6)) for _ in range(8)]
    case["acquired"] = rng.choice((10, 60, 90, 120))
    case["techs"] = [sum(1 << a for a in (5, 26, 32, 37, 48, 62, 74) if rng.random() < (0.15 if a in (26, 32) else 0.6))
                     for _ in range(8)]
    owner = case["cities"][case["city"]]["owner"]
    # A computer civ may be about to learn something; a person's research never completes here.
    case["learns"] = int(not case["humans"] >> owner & 1 and rng.random() < 0.5)
    return case


def case_round(rng):
    case = a_world(rng, 0.1)
    case["turn"] = rng.choice((0, 1, 50, 200, 399))
    for c in case["cities"]:
        c["built"] = (1 << 29) * (rng.random() < 0.4)
    return case


def setup(o, case):
    o.reset()
    owned = {tile(c["x"], c["y"]): c["owner"] for c in case["cities"]}
    n = STORED * HEIGHT
    o.cpu.mem_write(TILES, b"".join(bytes([case["terrain"][i] | 0x40, case["improvements"][i], 0, 1, case["visible"][i],
                                           owned.get(i, 15) << 4]) for i in range(n)))
    for address, value, fmt in (
            (0x6705A0, 2 * STORED, "<h"), (0x6705A2, HEIGHT, "<h"), (0x6705A4, n, "<h"), (0x6705AE, 0, "<h"),
            (0x607638, 0x8000 * case["flat"], "<H"), (0x6762F8, 0, "<I"), (0x5DEAA8, TILES, "<I"),
            (0x62D3EC, -1, "<i"), (0x628BD8, -1, "<i"), (0x5D5858, 0, "<I"), (0x5D75A8, 0, "<I"),
            (0x5D75AC, 0, "<I"), (0x5D75A4, 0, "<I"), (0x5D75B8, -1, "<i"), (0x5DE648, 0, "<I"), (0x607652, 0, "<B"),
            (0x607658, case["difficulty"], "<B"), (0x607659, 0, "<B"), (0x60765A, 0xFF, "<B"),
            (0x60765B, case["humans"], "<B"), (0x607666, 0, "<h"), (0x607668, len(case["cities"]), "<h"),
            (0x607648, case["turn"], "<h"), (0x607640, 0, "<H"), (0x607642, 0, "<H"), (0x67A6E0, 7, "<i"),
            (0x6031B8, 0, "<h"), (0x5F5E46, 0, "<h"), (RAND, case["seed"], "<I")):
        o.write(address, value, fmt)
    o.cpu.mem_write(0x6762E8, struct.pack("<4I", *[TILES] * 4))
    o.cpu.mem_write(0x607736, b"\xff" * 56)             # no wonder is built
    o.cpu.mem_write(KNOWN, bytes(0x400 * 8))
    o.put_counters(case["live"], [case["row"]])
    for civ in range(8):
        base = CIV + 3348 * civ
        o.write(0x5DEAD0 + 4 * civ, KNOWN + 0x400 * civ, "<I")
        o.write(0x676318 + 4 * civ, KNOWN + 0x400 * civ, "<I")
        o.write(base + 10, 1000, "<i")
        o.write(base + 18, 1, "<h")
        o.write(base + 16, 30000 if case.get("learns") else 0, "<h")
        o.write(base + 24, case.get("acquired", 0), "<B")
        o.write(base + 27, 1, "<B")                     # science
        o.write(base + 28, 9, "<B")                     # taxes
        o.write(base + 29, case.get("governments", [1] * 8)[civ], "<B")
        o.cpu.mem_write(base + 96, case.get("techs", [0] * 8)[civ].to_bytes(13, "little"))
    for i, c in enumerate(case["cities"]):
        base = CITY + 92 * i
        o.cpu.mem_write(base, bytes(92))
        o.cpu.mem_write(base, struct.pack("<hhhIBB", c["x"], c["y"], 0, c["flags"], c["owner"], c["size"]))
        o.write(base + 50, 1 << 20, "<I")
        o.cpu.mem_write(base + 54, c["built"].to_bytes(5, "little"))
        o.write(base + 59, -39, "<b")                   # Capitalization
        o.write(base + 86, i + 1, "<I")
        o.cpu.mem_write(base + 66, b"\xff" * 10)        # no routes


def differences(o, case, what):
    now = [o.read(TILES + 6 * i + what, "<B") for i in range(STORED * HEIGHT)]
    if what == 0:
        now = [v & 15 for v in now]
    before = case["terrain" if what == 0 else "improvements"]
    return ",".join(f"{i}:{b}" for i, (a, b) in enumerate(zip(before, now)) if a != b) or "-"


def text(values):
    return ",".join(map(str, values)) or "-"


def world_text(case):
    cities = "+".join(text(c[k] for k in ("x", "y", "owner", "size", "flags", "built")) for c in case["cities"])
    tiles = "".join(f"{t:x}{i:02x}{SEEN.index(v)}" for t, i, v in zip(case["terrain"], case["improvements"], case["visible"]))
    return (f"flat={case['flat']} difficulty={case['difficulty']} humans={case['humans']} turn={case['turn']} "
            f"seed={case['seed']} live={text(case['live'])} row={text(case['row'])} cities={cities} tiles={tiles}")


def steps(log):
    """The log with the cities' numbers told from the processed one, repeats folded."""
    out = []
    for entry in log:
        name = entry.split(":")[0]
        if not out or out[-1].rstrip("+") != name:
            out.append(name)
        elif not out[-1].endswith("+"):
            out[-1] += "+"
    return " ".join(out)


def run_phase(o, case):
    setup(o, case)
    o.run(PHASE, case["city"])
    base, civ = CITY + 92 * case["city"], case["cities"][case["city"]]["owner"]
    late = o.log[o.log.index("support"):]
    passes = [int(e.split(":")[1]) for e in late if e.startswith("totals")]
    out = {"live": text(o.live()), "row": text(o.rows(1)[0]), "rand": o.read(RAND, "<I"),
           "intensity": o.read(INTENSITY, "<i"), "passes": text(passes),
           "discovery": int("discovery" in o.log), "imp": differences(o, case, 1),
           "ter": differences(o, case, 0), "sizes": text(o.read(CITY + 92 * i + 11, "<B") for i in range(len(case["cities"]))),
           "flags": o.read(base + 6, "<I") & 1, "buildings": int.from_bytes(o.cpu.mem_read(base + 54, 5), "little"),
           "government": o.read(CIV + 3348 * civ + 29, "<B"), "treasury": o.read(CIV + 3348 * civ + 10, "<i")}
    line = (f"{world_text(case)} city={case['city']} governments={text(case['governments'])} acquired={case['acquired']} "
            f"learns={case['learns']} techs={text(case['techs'])}")
    return line, out


def run_round(o, case):
    setup(o, case)
    o.run(ROUND, -1, stop=NUMBERED)
    return world_text(case), {"turn": o.read(0x607648, "<h"), "live": text(o.live()), "row": text(o.rows(1)[0]),
                              "imp": differences(o, case, 1), "ter": differences(o, case, 0), "rand": o.read(RAND, "<I")}


def run_clean(o, rng):
    case = a_world(rng, 0.2)
    case["cities"] = case["cities"][:1]
    x, y = rng.randrange(4, 14) & ~1, 2 * rng.randrange(2, 6)
    at = tile(x, y)
    case["terrain"][at] = rng.choice((0, 1, 2, 3, 4))
    case["improvements"][at] = rng.choice((0x80, 0x80, 0x90, 0x8C, 0xC0, 0xC2, 0x82, 0x10, 0))
    work = rng.randrange(0, 6)
    setup(o, case)
    o.write(0x607666, 1, "<h")
    o.cpu.mem_write(UNIT, bytes(40))
    for offset, value, fmt in ((0, x, "<h"), (2, y, "<h"), (8, 2, "<B"), (9, 1, "<B"), (15, work, "<b"), (17, 9, "<B"),
                               (18, 0xFF, "<B"), (26, -1, "<h"), (28, -1, "<h"), (30, 1, "<I")):
        o.write(UNIT + offset, value, fmt)
    o.run(JOB, 0, 9)
    return (f"terrain={case['terrain'][at]} improvement={case['improvements'][at]} work={work} live={text(case['live'])}",
            {"live": text(o.live()), "improvement": o.read(TILES + 6 * at + 1, "<B"), "orders": o.read(UNIT + 17, "<B")})


def some_counters(rng):
    return [rng.randrange(256), rng.randrange(256), rng.randrange(65536), rng.randrange(65536)]


def run_load(o, rng):
    count = rng.choice((1, 1, 2, 3, 4))
    live, rows = some_counters(rng), [some_counters(rng) for _ in range(4)]
    o.reset()
    block = bytearray(0x164)
    block[0x607652 - 0x607638] = 0
    struct.pack_into("<BBHH", block, 0x60765E - 0x607638, *live)
    for i, row in enumerate(rows):
        for (a, f, size), value in zip(ROWS, row):
            struct.pack_into(f.upper(), block, a + size * i - 0x607638, value)
    header = struct.pack("<8h", 8, 8, 32, 0, 1, 2, 2, count - 1)
    o.file = {0x607638: bytes(block), "header": header}
    o.run(READ_BLOCK, 0x32, 1)
    assert bytes(o.cpu.mem_read(0x607638, 0x164))[0x26:0x2C] == bytes(block)[0x26:0x2C]
    o.run(READ_MAPS, 1, 0)
    assert o.read(0x6762F8, "<i") == 0
    unsigned = lambda v: [v[0] & 255, v[1] & 255, v[2] & 65535, v[3] & 65535]
    return (f"maps={count} live={text(live)} rows={';'.join(map(text, rows))}", {"live": text(unsigned(o.live()))})


def run_score(o, rng):
    case = a_world(rng)
    setup(o, case)
    count = rng.choice((1, 1, 2, 4))
    rows = [[rng.randrange(0, 40), rng.randrange(0, 4), rng.choice((0, 0, 2, 9)), rng.randrange(0, 90)] for _ in range(count)]
    o.put_counters(case["live"], rows)
    o.write(0x6705AE, count - 1, "<h")
    o.write(0x5F5ED1, -10, "<b")
    o.run(SCORE, 1)
    return f"live={text(case['live'])} rows={';'.join(map(text, rows))}", {"pollution": o.read(0x628B78, "<i")}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    rules_text = RULES.read_text()
    o, lines, orders, shares = Original(binary, parse_rules_text(rules_text)), [], {}, {}

    def count(tag, yes=True):
        shares[tag] = shares.get(tag, 0) + bool(yes)

    for kind, contexts in KINDS:
        rng = random.Random(f"track U {kind}")
        for _ in range(contexts):
            if kind == "phase":
                case = case_phase(rng)
                line, out = run_phase(o, case)
                person = case["humans"] >> case["cities"][case["city"]]["owner"] & 1
                who = "a person's city" if person else "a computer civ's city"
                orders.setdefault(who, {}).setdefault(steps(o.log), 0)
                orders[who][steps(o.log)] += 1
                before, after = case["live"], [int(v) for v in out["live"].split(",")]
                count(f"phase: {who}")
                count(f"phase: {who}, counter of polluted tiles changed", before[3] != after[3])
                count(f"phase: {who}, tally changed", before[2] != after[2])
                count(f"phase: {who}, rand() drawn", out["rand"] != case["seed"])
                count("phase: meltdown", person and case["cities"][case["city"]]["built"] >> 21 & 1
                      and not out["buildings"] >> 21 & 1)
                count("phase: forced anarchy", "anarchy" in o.log)
                count("phase: discovery", "discovery" in o.log)
                assert person or (before[3], out["imp"], out["rand"]) == (after[3], "-", case["seed"]), line
            elif kind == "round":
                case = case_round(rng)
                line, out = run_round(o, case)
                key = "round close, turn 0" if case["turn"] == 0 else "round close"
                orders.setdefault(key, {}).setdefault(steps(o.log), 0)
                orders[key][steps(o.log)] += 1
                count("round: terrain changed", out["ter"] != "-")
                assert out["rand"] == case["seed"], line
            else:
                line, out = {"clean": run_clean, "load": run_load, "score": run_score}[kind](o, rng)
                if kind == "load":
                    given = dict(f.split("=") for f in line.split(" "))
                    count("load: the live copy of the file survives", given["live"] == out["live"])
                    count("load: map 0's row is taken", given["rows"].split(";")[0] == out["live"])
            lines.append(f"{kind} {line} -> " + " ".join(f"{k}={v}" for k, v in out.items()))
    body = ("# kind inputs -> outputs (tools/pollution_turn_check.py). Maps: 10 x 16 stored tiles, each terrain (1 digit),\n"
            "# improvements (2), visibility (1: 0 to 3 are ff, fd, fb, 00); cities x,y,owner,size,flags,buildings; counters pressure,warmed,tally,\n"
            "# polluted; `row` is map 0's place in the per-map tables. imp and ter list index:value of what changed;\n"
            "# passes are the cities whose totals ran from the phase's second pass on.\n" + "\n".join(lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched", "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "rules_sha256": hashlib.sha256(rules_text.encode()).hexdigest(),
        "command": "python3 tools/pollution_turn_check.py --report docs/evidence/pollution-turn.json "
                   "--vectors docs/evidence/pollution-turn-vectors.txt",
        "routines": {"0x4cb01d": "city phase", "0x4702fc..0x470354": "round close", "0x4a2560": "terrain job",
                     "0x45f132, 0x56fcb1": "loader: game block, maps", "0x486a80": "score"},
        "replacement_callees": {
            "UI, sound, network": sorted(f"{a:#x}" for a in SILENT),
            "memory and pictures of a map, `load` only": sorted(f"{a:#x}" for a in LOADING),
            "0x5b3810": "file read, `load` only: the authored block and map header, zeros for the rest",
            "0x411c50": "the open city window: none",
            "0x56e76e..0x56e861": "picture loop of the map switch",
            "0x49dedf": "what an advance grants (contexts with a discovery)",
            "0x47e2b2": "0x47e26b left after its call of the totals, answer 99 (contexts with a discovery or a computer city in disorder)"},
        "order_of_the_calls": {k: dict(sorted(v.items(), key=lambda e: -e[1])) for k, v in orders.items()},
        "cases": dict(KINDS, total=len(lines)), "shares": dict(sorted(shares.items())),
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(),
        "not_reached": ["an airbase or a transporter in the city's radius (`phase`)",
                        "barbarian landings (activity 0): their place in the order is recorded, not their draws",
                        "a person's discovery in the same phase", "a computer civ that changes its government on a discovery",
                        "units, trade routes and wonders", "network games", "the writer 0x45f89e (static)"],
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("order_of_the_calls", "cases", "shares", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
