#!/usr/bin/env python3
"""Original end-of-game decisions (#97), executed from the unpatched civ2.bak under Unicorn on
synthetic worlds: the final score 0x486a80, the date limit 0x473e70, the destroyed-civ test at the
head of 0x48bb52, the civilization rating 0x42c848..0x42c91e and what follows an end 0x4740f9
(single player: its screens are replaced and recorded, and the keep-playing box answers as given).

Run unchanged: those five pieces and the clamp 0x566a30. Replaced callees: 0x5519b3 (the spaceship's
statistics, out of scope: 0x65b658 stays 0, so the spaceship terms are 0), and the name, box and
network helpers of 0x473e70 (the box keys are recorded). Scenario objectives (0x607640 & 0x80 with
0x5f5e50 & 2) are not exercised. The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

SENTINEL, STACK = 0x1FFF0, 0x10F000
CITIES, CITY_STRIDE, UNITS, CIV_STRIDE = 0x5FD150, 92, 0x607C58, 3348
TYPES, OPTIONS, FLAGS, TURN, YEAR = 0x5F4712, 0x607638, 0x607640, 0x607648, 0x60764A
DIFFICULTY, BARBARIANS, ALIVE, OPPONENTS = 0x607658, 0x607659, 0x60765A, 0x60765D
PEACE, UNIT_COUNT, CITY_COUNT, WONDERS = 0x607664, 0x607666, 0x607668, 0x607736
COUNTED, POLLUTED, LAST_MAP = 0x60778C, 0x607794, 0x6705AE
WEIGHTS, FUTURE, REPUTATION, KILLS = 0x5F5ECE, 0x5F68B9, 0x5F68C6, 0x5F69D0
SCENARIO_FLAGS, SCENARIO_LIMIT, REASON = 0x5F5E50, 0x5F5EA8, 0x5F46F4
PARTS = (0x628B9C, 0x628B7C, 0x628B78, 0x628BB4, 0x628B8C, 0x628B94, 0x628BA0, 0x628B98,
         0x628BB0, 0x628BA4)
SCORE, DATE, DESTROY, DESTROYED_AT = 0x486A80, 0x473E70, 0x48BB52, 0x48BD82
RATING, RATING_END = 0x42C848, 0x42C91E
# Replaced callees: address -> the value left in eax.
STUBS = {0x5519B3: 0, 0x479F98: 0, 0x479F00: 0, 0x40CEF0: 0, 0x4F0910: 0, 0x45711A: 0}
BOX = 0x40CF90
DEFAULT_WEIGHTS = (1, 20, 1, -10, 1, 5, 0, 0)


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import (UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EIP,
                                       UC_X86_REG_ESP)
        self.sp, self.ip, self.ax, self.bp = (UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX,
                                              UC_X86_REG_EBP)
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0x10000, 0x10000)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            offset = pe + 24 + optional + 40 * i
            _, address, size, raw = struct.unpack_from("<IIII", binary, offset + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.pristine = bytes(cpu.mem_read(0x400000, 0x400000))
        self.boxes = []
        self.answer = 0
        for address, value in STUBS.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(value), begin=address, end=address)
        cpu.hook_add(UC_HOOK_CODE, self._box, begin=BOX, end=BOX)

    def _return(self, cpu, value):
        esp = cpu.reg_read(self.sp)
        cpu.reg_write(self.ax, value)
        cpu.reg_write(self.sp, esp + 4)
        cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])

    def _stub(self, value):
        def hook(cpu, _address, _size, _):
            self._return(cpu, value)
        return hook

    def _box(self, cpu, _address, _size, _):
        key = struct.unpack("<I", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
        self.boxes.append(bytes(cpu.mem_read(key, 24)).split(b"\0")[0].decode("latin1"))
        self._return(cpu, self.answer)

    def reset(self):
        self.cpu.mem_write(0x400000, self.pristine)
        self.boxes = []

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args, stop=SENTINEL):
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(STACK, frame)
        self.cpu.reg_write(self.sp, STACK)
        self.cpu.emu_start(routine, stop, count=2_000_000)
        assert self.cpu.reg_read(self.ip) == stop, f"{routine:#x} did not reach {stop:#x}"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]


def joined(items):
    return "+".join(items) or "-"


def cities_of(rng, civ):
    cities = []
    for _ in range(rng.choice((0, 1, 2, 3, 5, 8))):
        owner = civ if rng.random() < 0.6 else rng.randrange(8)
        cities.append((int(rng.random() < 0.85), owner, rng.choice((1, 2, 5, 9, 20, 40, 127)),
                       rng.randrange(0, 12), rng.randrange(0, 12)))
    return cities


def score_case(o, rng):
    o.reset()
    civ = rng.randrange(1, 8)
    cities = cities_of(rng, civ)
    wonders = [rng.randrange(len(cities)) if cities and rng.random() < 0.3 else -1
               for _ in range(28)]
    maps = [(rng.choice((0, 1, 5, 40)), rng.choice((0, 0, 1, 7))) for _ in
            range(rng.choice((1, 1, 1, 2, 4)))]
    turn = rng.choice((1, 50, 198, 199, 200, 201, 249, 250, 251, 400, 570, 700, 1200))
    peace = rng.choice((0, 1, 10, 33, 34, 80, -3))
    flags = rng.choice((0, 4, 8, 12, 0x10))
    options = rng.choice((0, 0, 0x100, 0x8000, 0x8100))
    difficulty, barbarians = rng.randrange(6), rng.randrange(4)
    opponents = rng.randrange(1, 7)
    alive = rng.choice((1 << civ, (1 << civ) | 1, (1 << civ) | 1 | (1 << rng.randrange(1, 8)),
                        0xFF, rng.randrange(256)))
    weights = list(DEFAULT_WEIGHTS)
    if rng.random() < 0.4:
        weights = [rng.randrange(-20, 21) for _ in range(8)]
    future, reputation = rng.choice((0, 0, 1, 5, 200)), rng.choice((0, 1, 3, 8, 200))
    kills = [(rng.randrange(80), rng.choice((1, 3, 200))) for _ in range(rng.choice((0, 0, 3)))]
    for k, (live, owner, size, happy, unhappy) in enumerate(cities):
        base = CITIES + CITY_STRIDE * k
        o.w(base + 0x56, live, "<I")
        o.w(base + 0x0A, owner, "<B")
        o.w(base + 0x0B, size, "<B")
        o.w(base + 0x54, happy, "<B")
        o.w(base + 0x55, unhappy, "<B")
    o.w(CITY_COUNT, len(cities), "<h")
    for i, slot in enumerate(wonders):
        o.w(WONDERS + 2 * i, slot, "<h")
    o.w(LAST_MAP, len(maps) - 1, "<h")
    for i, (polluted, counted) in enumerate(maps):
        o.w(POLLUTED + 2 * i, polluted, "<h")
        o.w(COUNTED + 2 * i, counted, "<h")
    o.w(TURN, turn, "<h")
    o.w(PEACE, peace, "<h")
    o.w(FLAGS, flags, "<H")
    o.w(OPTIONS, options, "<H")
    o.w(DIFFICULTY, difficulty, "<B")
    o.w(BARBARIANS, barbarians, "<B")
    o.w(OPPONENTS, opponents, "<B")
    o.w(ALIVE, alive, "<B")
    for i, value in enumerate(weights):
        o.w(WEIGHTS + i, value, "<b")
    o.w(FUTURE + CIV_STRIDE * civ, future, "<B")
    o.w(REPUTATION + CIV_STRIDE * civ, reputation, "<B")
    counts = [0] * 80
    for kind, count in kills:
        counts[kind] = count
    for kind, count in enumerate(counts):
        o.w(KILLS + CIV_STRIDE * civ + kind, count, "<B")
    ret = o.call(SCORE, civ)
    parts = [o.r(a, "<i") for a in PARTS]
    # The routine answers the larger of the bonus and the score.
    assert ret == max(parts[8], parts[9])
    return "score " + " ".join(map(str, (
        civ, turn, peace, flags, options, difficulty, barbarians, opponents, alive, future,
        reputation, sum(counts), ",".join(map(str, weights)),
        joined([",".join(map(str, c)) for c in cities]), ",".join(map(str, wonders)),
        joined([f"{p},{c}" for p, c in maps]), ",".join(map(str, parts)))))


def date_case(o, rng):
    o.reset()
    flags = rng.choice((0, 0, 2, 0x80, 0x80, 0x82, 0x20))
    reason = rng.choice((0, 0, 0, 1, 4))
    limit = rng.choice((0, 0, 100, 300))
    turn = rng.choice((1, 94, 95, 96, 99, 100, 101, 295, 300, 400))
    year = rng.choice((-4000, 1999, 2000, 2001, 2019, 2020, 2021))
    o.w(FLAGS, flags, "<H")
    o.w(REASON, reason, "<I")
    o.w(SCENARIO_LIMIT, limit, "<h")
    o.w(TURN, turn, "<h")
    o.w(YEAR, year, "<h")
    ret = o.call(DATE)
    return "date " + " ".join(map(str, (
        flags, reason, limit, turn, year, ret, o.r(FLAGS, "<H"), o.r(REASON, "<I"),
        joined(o.boxes))))


def destroy_case(o, rng):
    o.reset()
    civ = rng.randrange(0, 8)
    cities = [(int(rng.random() < 0.6), civ if rng.random() < 0.2 else rng.randrange(8))
              for _ in range(rng.choice((0, 1, 2, 4)))]
    roles = [rng.choice((0, 0, 1, 5, 6, 7)) for _ in range(6)]
    units = [(int(rng.random() < 0.7), civ if rng.random() < 0.5 else rng.randrange(8),
              rng.randrange(6)) for _ in range(rng.choice((0, 1, 2, 5)))]
    for k, (live, owner) in enumerate(cities):
        base = CITIES + CITY_STRIDE * k
        o.w(base + 0x56, live, "<I")
        o.w(base + 0x0A, owner, "<B")
    o.w(CITY_COUNT, len(cities), "<h")
    for kind, role in enumerate(roles):
        o.w(TYPES + 40 * kind, role, "<B")
    for k, (live, owner, kind) in enumerate(units):
        base = UNITS + 40 * k
        o.w(base + 0x1E, live, "<I")
        o.w(base + 9, owner, "<B")
        o.w(base + 8, kind, "<B")
    o.w(UNIT_COUNT, len(units), "<h")
    destroyed = 0
    from unicorn import UC_HOOK_CODE

    def reached(cpu, _address, _size, _):
        nonlocal destroyed
        destroyed = 1
        cpu.emu_stop()
    hook = o.cpu.hook_add(UC_HOOK_CODE, reached, begin=DESTROYED_AT, end=DESTROYED_AT)
    frame = struct.pack("<Iii", SENTINEL, civ, -1)
    o.cpu.mem_write(STACK, frame)
    o.cpu.reg_write(o.sp, STACK)
    o.cpu.emu_start(DESTROY, SENTINEL, count=2_000_000)
    o.cpu.hook_del(hook)
    assert destroyed or o.cpu.reg_read(o.ip) == SENTINEL
    return "destroy " + " ".join(map(str, (
        civ, joined([f"{a},{b}" for a, b in cities]), ",".join(map(str, roles)),
        joined([f"{a},{b},{c}" for a, b, c in units]), destroyed)))


def rating_case(o, rng):
    o.reset()
    difficulty = rng.randrange(6)
    bonus = rng.choice((0, 0, 700, 1500, 3000))
    score = rng.choice((0, 1, 4, 24, 25, 99, 150, 800, 1919, 1920, 2400, 5000, rng.randrange(6000)))
    o.w(DIFFICULTY, difficulty, "<B")
    o.w(0x628BA4, bonus, "<i")
    o.w(0x628BB0, score, "<i")
    o.cpu.mem_write(STACK - 0x200, bytes(0x200))
    o.cpu.reg_write(o.bp, STACK)
    o.cpu.reg_write(o.sp, STACK - 0x100)
    o.cpu.emu_start(RATING, RATING_END, count=10_000)
    assert o.cpu.reg_read(o.ip) == RATING_END
    return "rating " + " ".join(map(str, (
        difficulty, bonus, score, o.r(0x5E5E00, "<i"), o.r(0x5E5114, "<i"))))


DISPATCH, PLAYER = 0x4740F9, 0x67A6E0
# The screens 0x4740f9 calls, by name.
SCREENS = {0x45D360: "spaceship", 0x4F3EC2: "video", 0x45C870: "defeat", 0x4F304B: "history",
           0x428681: "graph", 0x42C741: "score", 0x42CBFA: "rating", 0x42DA0C: "fame"}


def after_case(o, rng):
    o.reset()
    reason = rng.randrange(1, 7)
    year = rng.choice((1500, 2000, 2019, 2020, 2021))
    flags = rng.choice((0, 2, 0x20, 0x22, 0x80))
    answer = rng.randrange(2)
    o.w(REASON, reason, "<I")
    o.w(YEAR, year, "<h")
    o.w(FLAGS, flags, "<H")
    o.w(PLAYER, 1, "<I")
    calls = []
    from unicorn import UC_HOOK_CODE

    def screen(name, value):
        def hook(cpu, _address, _size, _):
            calls.append(name)
            o._return(cpu, value)
        return hook
    hooks = [o.cpu.hook_add(UC_HOOK_CODE, screen(name, 0), begin=a, end=a)
             for a, name in SCREENS.items()]
    hooks += [o.cpu.hook_add(UC_HOOK_CODE, screen(None, 0), begin=a, end=a)
              for a in (0x45ABA2, 0x5748D0)]
    o.answer = answer
    quits = o.call(DISPATCH)
    o.answer = 0
    for hook in hooks:
        o.cpu.hook_del(hook)
    return "after " + " ".join(map(str, (
        reason, year, flags, answer, quits, o.r(FLAGS, "<H"), o.r(REASON, "<I"),
        joined([c for c in calls if c]), joined(o.boxes))))


HEADER = """# Vectors of tools/victory_check.py (unpatched civ2.bak under Unicorn); synthetic numbers.
# score civ turn peace flags options difficulty barbarians opponents alive future reputation kills weights cities(live,owner,size,happy,unhappy) wonders maps(polluted,counted) parts(citizens,wonders,pollution,peace,future,barbarians,casualties,betrayals,score,bonus)
# date flags reason limit turn year answer flags_after reason_after box
# destroy civ cities(live,owner) roles units(live,owner,type) destroyed
# rating difficulty bonus score rating title
# after reason year flags answer quits flags_after reason_after screens boxes
"""


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=1500, help="score cases; the others scale")
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(97)
    kinds = {"score": (score_case, a.count), "date": (date_case, a.count // 3),
             "destroy": (destroy_case, a.count // 2), "rating": (rating_case, a.count // 3),
             "after": (after_case, a.count // 2)}
    lines = [fn(o, rng) for fn, count in kinds.values() for _ in range(count)]
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": ["0x486a80 (final score)", "0x473e70 (date limit)",
                     "0x48bb52 head (destroyed civ)", "0x42c848..0x42c91e (rating)",
                     "0x4740f9 (after an end, keep playing)"],
        "cases": {name: count for name, (_, count) in kinds.items()},
        "declaration": " ".join(__doc__.split()),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
