#!/usr/bin/env python3
"""Original map-link transit test 0x57393c(unit, x, y, map) (#22, #183), executed whole from the
unpatched civ2.bak under Unicorn: may this unit cross to another map at the same x, y by its own
"native transport" ability?

Every callee runs unchanged: the tile record 0x56fff0 and its readers 0x570f15 (flags), 0x570169
(owner), 0x57054f (unit's owner), 0x57042e (city's owner), 0x5700ff (terrain), the terrain test
0x57073a, the stack sum 0x56b64b and the stack walk 0x56909a/0x568fdf with its integrity check
0x568860. Nothing is replaced. The probe supplies the state the engine does not have: the link table
0x5f5380 with its count 0x5f5a94, four maps and each map's impassable terrain. The current map's
tiles sit behind 0x5deaa8, and its slot in the table 0x6762e8 holds other data, as a trap.
The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/map_transit_check.py --report docs/evidence/map-transit.json \\
      --vectors docs/evidence/map-transit-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

ROUTINE = 0x57393C
LINKS, LINK_COUNT, TYPES, UNITS, UNIT_COUNT = 0x5F5380, 0x5F5A94, 0x5F4700, 0x607C58, 0x607666
CURRENT, ACTIVE, TABLE, HEADER, OFF_MAP = 0x6762F8, 0x5DEAA8, 0x6762E8, 0x6705A0, 0x672860
IMPASSABLE = 0x66F8C6           # one byte per terrain row: 792 bytes a map, 24 a terrain; -2 bars it
MAPS, SENTINEL, STACK = 0x200000, 0x100000, 0x10F000
W, H = 8, 6
# The first instruction of each way out of a link (or of the routine), for the report's counts.
MARKS = {0x573A03: "second side of the link", 0x573A72: "type barred from the other map",
         0x573B14: "cargo barred from the other map", 0x573B33: "other map's tile has a unit",
         0x573B66: "reached the terrain test", 0x573B95: "reached the domain test",
         0x573BB8: "compared sea and land", 0x573C04: "allowed"}


class Machine:
    """civ2.bak mapped in the emulator, its data restored before every case."""
    window = (0x5CC000, 0xC0000)

    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ECX, UC_X86_REG_EIP, UC_X86_REG_ESP
        self.sp, self.ip, self.ax, self.cx = UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX, UC_X86_REG_ECX
        self.code = UC_HOOK_CODE
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        cpu.mem_map(MAPS, 0x40000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            _, address, size, raw = struct.unpack_from("<IIII", binary, pe + 32 + optional + 40 * i)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.data = bytes(cpu.mem_read(*self.window))

    def hook(self, address, action):
        self.cpu.hook_add(self.code, action, begin=address, end=address)

    def reset(self):
        self.cpu.mem_write(self.window[0], self.data)

    def w(self, address, value, fmt="<i"):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt="<i"):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def args(self, n):
        return struct.unpack(f"<{n}i", self.cpu.mem_read(self.cpu.reg_read(self.sp) + 4, 4 * n))

    def back(self, value, pop=0):
        """Return from a replaced callee."""
        esp = self.cpu.reg_read(self.sp)
        self.cpu.reg_write(self.ax, value & 0xFFFFFFFF)
        self.cpu.reg_write(self.sp, esp + 4 + pop)
        self.cpu.reg_write(self.ip, struct.unpack("<I", self.cpu.mem_read(esp, 4))[0])

    def call(self, routine, *args, this=0):
        self.cpu.mem_write(STACK, struct.pack(f"<I{len(args)}i", SENTINEL, *args))
        self.cpu.reg_write(self.sp, STACK)
        self.cpu.reg_write(self.cx, this)
        self.cpu.emu_start(routine, SENTINEL, count=5_000_000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]


def random_case(rng):
    """Values lean towards the ones that let a link through, so that every test decides often."""
    here = rng.randrange(4)
    links = []
    for _ in range(rng.choice((0, 1, 2, 3, 4, 6, 8, 16))):
        a, b = rng.randrange(4), rng.randrange(4)
        if rng.random() < 0.5:
            a, b = rng.choice(((here, b), (a, here)))
        links.append((rng.choice((-1, a, a, a, a, a, a, a)), b, rng.randrange(256)))
    owner = rng.choice((0, 1, 2, 3, 7))
    types = [{"native": rng.choice((0, 1, 2, 3, 5, 0x10, 0xFF, 0x7FFF, -1, -32768, rng.randrange(-32768, 32768))),
              "barred": rng.choice((0, 0, 0, 0, 1 << rng.randrange(4), rng.randrange(256))),
              "hold": rng.choice((0, 0, 2, 8, -1)), "domain": rng.choice((0, 0, 1, 2, 2, 3, -1)),
              "flags": rng.choice((0, 0, 0, 0xEF, 0x10, rng.randrange(256)))} for _ in range(4)]
    stack = [rng.randrange(4) for _ in range(rng.choice((1, 1, 2, 3, 5)))]
    sea = rng.random() < 0.5
    tiles = []
    for _ in range(4):
        flags = rng.choice((0, 0, 0, 1, 1, 2, 3, 0x42, 0x82, 0xC2, rng.randrange(256)))
        who = rng.choice((owner, owner, 15, rng.randrange(16)))
        terrain = rng.choice((10 if sea else rng.randrange(10), rng.randrange(16)))
        tiles.append([terrain | rng.randrange(16) << 4, flags, rng.randrange(256), rng.randrange(256),
                      rng.randrange(256), who << 4 | rng.randrange(16)])
    if rng.random() < 0.75:
        tiles[here][1] &= ~2                # no city here, or nothing after the first test runs
    barred = [sum(1 << t for t in range(16) if rng.random() < 0.15) for _ in range(4)]
    at = (rng.randrange(W), rng.randrange(H))
    if rng.random() < 0.05:
        at = rng.choice(((-1, 2), (W, 2), (3, -1), (3, H)))
    return {"map": here, "at": at, "links": links, "owner": owner, "types": types, "stack": stack,
            "mover": rng.randrange(len(stack)), "tiles": tiles, "impassable": barred,
            "current": rng.randrange(4), "noise": rng.randrange(1 << 30)}


def on_map(case):
    return 0 <= case["at"][0] < W and 0 <= case["at"][1] < H


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.seen = set()
        for address, note in MARKS.items():
            self.hook(address, lambda *_, note=note: self.seen.add(note))

    def run(self, case):
        self.reset()
        self.seen = set()
        noise = random.Random(case["noise"])
        self.w(HEADER, W, "<h")
        self.w(HEADER + 2, H, "<h")
        self.w(HEADER + 4, W * H // 2, "<h")
        size = W // 2 * H * 6
        x, y = case["at"]
        offset = (W // 2 * y + (x >> 1)) * 6
        self.w(CURRENT, case["current"])
        for m in range(4):
            data = bytearray(noise.randbytes(size))
            if on_map(case):
                data[offset:offset + 6] = bytes(case["tiles"][m])
            self.cpu.mem_write(MAPS + 0x1000 * m, bytes(data))
            place = MAPS + 0x1000 * m
            if m == case["current"]:
                self.w(ACTIVE, place, "<I")
                place = MAPS + 0x4000
                self.cpu.mem_write(place, noise.randbytes(size))
            self.w(TABLE + 4 * m, place, "<I")
            for t in range(16):
                self.w(IMPASSABLE + 792 * m + 24 * t,
                       -2 if case["impassable"][m] >> t & 1 else noise.choice((-1, 0, 1, 7)), "<b")
        if not on_map(case):                # the one record every off-map read answers with
            self.cpu.mem_write(OFF_MAP, bytes(case["tiles"][0]))
        for i, (a, b, c) in enumerate(case["links"]):
            self.cpu.mem_write(LINKS + 3 * i, struct.pack("<bbB", a, b, c))
        self.w(LINK_COUNT, len(case["links"]))
        for t, row in enumerate(case["types"]):
            base = TYPES + 40 * t
            self.cpu.mem_write(base, noise.randbytes(40))
            for at, key, fmt in ((0x22, "native", "<h"), (0x15, "barred", "<B"), (0x11, "hold", "<b"),
                                 (9, "domain", "<b"), (0x24, "flags", "<B")):
                self.w(base + at, row[key], fmt)
        n = len(case["stack"])
        slots = noise.sample(range(12), n)
        for i, t in enumerate(case["stack"]):
            base = UNITS + 40 * slots[i]
            self.cpu.mem_write(base, bytes(40))
            self.cpu.mem_write(base, struct.pack("<hhh", x, y, case["map"]))
            self.w(base + 8, t, "<B")
            self.w(base + 9, case["owner"], "<b")
            self.w(base + 0x1A, slots[i - 1] if i else -1, "<h")
            self.w(base + 0x1C, slots[i + 1] if i + 1 < n else -1, "<h")
            self.w(base + 0x1E, 100 + i)
        self.w(UNIT_COUNT, 12, "<h")
        return self.call(ROUTINE, slots[case["mover"]], x, y, case["map"]) & 0xFF


def encode(case, answer):
    t = case["types"][case["stack"][case["mover"]]]
    tiles = case["tiles"] if on_map(case) else [case["tiles"][0]] * 4
    return " ".join([
        str(case["map"]), str(int(on_map(case))),
        ":".join(str(v) for v in (t["native"], t["barred"], t["hold"], t["domain"], t["flags"], case["owner"])),
        ":".join(str(case["types"][k]["barred"]) for k in case["stack"]),
        ",".join(f"{a}:{b}" for a, b, _ in case["links"]) or "-",
        ",".join(bytes(r).hex() for r in tiles), ":".join(map(str, case["impassable"])), str(answer)])


HEADER_TEXT = ("# map on-map native:barred:hold:domain:flags:owner stack's-barred-masks links(a:b) "
               "tile-on-maps-0..3 impassable-terrain-masks answer\n")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--seed", type=int, default=57393)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng = Original(binary), random.Random(a.seed)
    lines, marks = [], {note: 0 for note in MARKS.values()}
    kinds = {"allowed": 0, "refused": 0, "off the map": 0, "no links": 0, "more than eight links": 0}
    for _ in range(a.count):
        case = random_case(rng)
        answer = o.run(case)
        for note in o.seen:
            marks[note] += 1
        kinds["allowed" if answer else "refused"] += 1
        kinds["off the map"] += not on_map(case)
        kinds["no links"] += not case["links"]
        kinds["more than eight links"] += len(case["links"]) > 8
        lines.append(encode(case, answer))
    text = HEADER_TEXT + "\n".join(lines) + "\n"
    report = {"probe": "tools/map_transit_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "routine": hex(ROUTINE),
              "evidence": "native probe", "contexts": a.count, "seed": a.seed, "outcomes": kinds,
              "contexts_reaching": marks, "replaced": [],
              "supplied": ["link table and count", "four maps' tiles", "impassable terrain per map", "unit types",
                           "one stack"],
              "not_reached": ["link entries outside -1..3 (the rules loader clamps to 0..3)",
                              "more than 16 links (the loader stops there)", "a broken stack list"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"outcomes": kinds, "reaching": marks}, indent=1))


if __name__ == "__main__":
    main()
