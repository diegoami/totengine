#!/usr/bin/env python3
"""The original's report windows, executed from the unpatched civ2.bak under Unicorn.

`windows`: which dark picture belongs to which report. Each opener (`0x423f06` City Status and its nine neighbours) runs
unchanged together with the window's own `0x420eec`, up to the place where it names its drawing routine (`0x402ec0`).
Everything else they call is answered with 1 and does nothing. Kept: the resource number that reaches the loader of the
GIF pictures (`0x57b510`; the library is `TILES.DLL`, set at `0x420e48`) and the address of the drawing routine.

`top-five`: the choice of F8, `0x42954b` up to `0x4296db`, on drawn cities and wonders. Kept: the slots and their points.

`demographics`: the whole of F11, `0x429d77`, with the ranking `0x429b15`, the population `0x42fc04` and the bounds
`0x566a30` it calls, on drawn cities, squares and civs. Answered by the case: the city's recalculation `0x4c5268` (it stores
the totals the case has), its buildings `0x43002e`, the civs' wonders `0x444a61` and advances `0x49c820`. Everything else
only words and paints. Kept for each of the 13 lines: the figure shown, the rank, and whose the best is with its figure if
they are told.

Nothing is drawn and no installation picture is read or kept.

CIVTOT_HOME=... python3 tools/report_windows_check.py windows [--out FILE]
CIVTOT_HOME=... python3 tools/report_windows_check.py top-five|demographics [--cases N] --out VECTORS
CIVTOT_HOME=... python3 tools/report_windows_check.py top-five|demographics --check VECTORS
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

OPEN = (0x420EEC, 0x4212F4)
LOAD_GIF = 0x57B510
SET_DRAW = 0x402EC0
STUBS = 0x700000
# Name: the opener and where it ends.
OPENERS = {
    "city status": (0x423F06, 0x423F69),
    "defense": (0x425994, 0x425C00),
    "intelligence": (0x426F3E, 0x4271C0),
    "attitude": (0x424A06, 0x424A69),
    "trade": (0x423496, 0x423620),
    "science": (0x421DB7, 0x421FC0),
    "wonders": (0x4285D2, 0x428635),
    "top five": (0x429A66, 0x429AC9),
    "demographics": (0x42B6DF, 0x42B742),
    "score": (0x42C741, 0x42C7A4),
}


class Original:
    """The program's code and data in memory, with every call outside `inside` answered by 1."""

    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
        self.ax, self.ip, self.sp = UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0, 0x10000)
        cpu.mem_map(0x100000, 0x10000)
        cpu.mem_map(0x400000, 0x400000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            _, address, size, raw = struct.unpack_from("<IIII", binary, pe + 24 + optional + 40 * i + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        # The imported functions.
        cpu.mem_write(0x691000, struct.pack("<I", STUBS) * 0x700)
        self.inside, self.seen, self.stop, self.answers = [], [], None, {}
        cpu.hook_add(UC_HOOK_CODE, self.step)

    def step(self, cpu, address, _size, _):
        if any(a <= address < b for a, b in self.inside):
            return
        esp = cpu.reg_read(self.sp)
        back, first, second = struct.unpack("<3I", cpu.mem_read(esp, 12))
        self.seen.append((address, first, second))
        if address == self.stop or address == 0x100000:
            cpu.emu_stop()
            return
        answer = self.answers.get(address)
        cpu.reg_write(self.ax, answer(first, second) & 0xFFFFFFFF if answer else 1)
        cpu.reg_write(self.sp, esp + 4)
        cpu.reg_write(self.ip, back)

    def run(self, address, args, inside, stop):
        self.inside, self.seen, self.stop = inside, [], stop
        esp = 0x10F000
        self.cpu.mem_write(esp, struct.pack(f"<{len(args) + 1}I", 0x100000, *args))
        self.cpu.reg_write(self.sp, esp)
        self.cpu.emu_start(address, 0x100000, count=1_000_000)
        return self.seen


def windows(original):
    found = {}
    for name, where in OPENERS.items():
        seen = original.run(where[0], (1, 2), [where, OPEN], SET_DRAW)
        pictures = [s[1] for s in seen if s[0] == LOAD_GIF]
        assert len(pictures) == 1 and seen[-1][0] == SET_DRAW, (name, pictures, hex(seen[-1][0]))
        found[name] = {"opener": hex(where[0]), "picture": pictures[0], "draws": hex(seen[-1][1])}
    return found


CITY, CITY_SIZE, CITY_COUNT = 0x5FD150, 0x5C, 0x607668
CIV, CIV_SIZE = 0x5F68A8, 0xD14
WONDERS = 0x607736
TILES = 0x780000
HAPPY, UNHAPPY, LUXURY, TAX = 0x6537D0, 0x653828, 0x65387C, 0x6537D4
FOOD, SHIELDS, TRADE, DIVISOR, FACTOR = 0x653848, 0x65384C, 0x653850, 0x653878, 0x653844
SCREEN = 0x67A6E0


def signed(value):
    return struct.unpack("<i", struct.pack("<I", value & 0xFFFFFFFF))[0]


def put_cities(cpu, cities):
    cpu.mem_write(CITY_COUNT, struct.pack("<h", len(cities)))
    for i, c in enumerate(cities):
        at = CITY + CITY_SIZE * i
        cpu.mem_write(at + 0x0A, struct.pack("<bb", c["owner"], c["size"]))
        cpu.mem_write(at + 0x54, struct.pack("<bbI", c["happy"], c["unhappy"], c["live"]))


def top_five_case(r):
    small = r.random() < 0.3
    cities = [{"live": int(r.random() < 0.9), "owner": r.randrange(8), "size": r.randint(1, 4 if small else 30),
               "happy": r.randint(0, 3 if small else 12), "unhappy": r.randint(0, 9 if small else 14)}
              for _ in range(r.randint(0, 14))]
    wonders = [r.choice([-1, -2, r.randrange(14)]) for _ in range(28)]
    return cities, wonders


def top_five(original, case):
    cities, wonders = case
    put_cities(original.cpu, cities)
    original.cpu.mem_write(WONDERS, struct.pack("<28h", *wonders))
    original.answers = {}
    original.run(0x42954B, (1,), [(0x42954B, 0x4296DB)], 0x4296DB)
    # `run` puts the return address at 0x10f000, so the frame pointer stands four below it.
    ebp = 0x10F000 - 4
    points = struct.unpack("<5i", original.cpu.mem_read(ebp - 0x28, 20))
    slots = struct.unpack("<5i", original.cpu.mem_read(ebp - 0x78, 20))
    head = ",".join(f"{c['live']}:{c['size']}:{c['happy']}:{c['unhappy']}" for c in cities) or "-"
    return f"{head} | {' '.join(map(str, wonders))} -> {' '.join(f'{s}:{p}' for s, p in zip(slots, points))}"


# What the window asks of a civ, by the bit in a vector.
ADVANCES = {1: 0, 0x58: 1, 0x2B: 2, 0x55: 3, 0x32: 4}
CIV_WONDERS = {0: 0, 0x1B: 1, 9: 2, 0x18: 3}
BUILDINGS = {3: 0, 9: 1, 0x17: 2, 6: 3, 0xC: 4}


def demographics_case(r):
    rich = r.random() < 0.3
    n = r.choice([0, 1, 3, 8, 20])
    cities = [{"live": int(r.random() < 0.95), "owner": r.randrange(8), "size": r.randint(1, 40 if rich else 12),
               "happy": 0, "unhappy": 0, "now": (r.randint(0, 12), r.randint(0, 12)),
               "lux": r.randint(0, 90 if rich else 9), "tax": r.randint(0, 400 if rich else 20),
               "food": r.randint(0, 90), "shields": r.randint(0, 200 if rich else 25), "trade": r.randint(0, 120),
               "divisor": r.randint(-1, 3), "factor": r.randint(0, 6), "buildings": r.randrange(32)}
              for _ in range(n)]
    civs = [{"techs": r.randrange(32), "wonders": r.choice([0, 0, r.randrange(16)]), "military": r.randint(0, 300),
             "advances": r.randint(0, 100), "land": r.randint(0, 40), "embassies": r.choice([0, 0xFE, r.randrange(256)])}
            for _ in range(8)]
    own = r.randint(1, 7)
    return {"cities": cities, "civs": civs, "own": own, "alive": r.randrange(256) | 1 << own}


def demographics(original, case):
    cpu = original.cpu
    cities, civs, own = case["cities"], case["civs"], case["own"]
    put_cities(cpu, cities)
    squares = [c for c, civ in enumerate(civs) for _ in range(civ["land"])] + [15, 9]
    cpu.mem_write(TILES, b"".join(bytes([0, 0, 0, 0, 0, c << 4 | 5]) for c in squares))
    cpu.mem_write(0x5DEAA8, struct.pack("<I", TILES))
    cpu.mem_write(0x6705A4, struct.pack("<h", len(squares)))
    cpu.mem_write(0x60765A, bytes([case["alive"]]))
    cpu.mem_write(0x607657, bytes(1))
    cpu.mem_write(SCREEN, struct.pack("<I", own))
    cpu.mem_write(0x5E6B38, struct.pack("<I", own))
    for i, civ in enumerate(civs):
        cpu.mem_write(0x5F68B8 + CIV_SIZE * i, bytes([civ["advances"]]))
        cpu.mem_write(0x5F690E + CIV_SIZE * i, struct.pack("<h", civ["military"]))
        treaties = [0x80 if civ["embassies"] >> k & 1 else 0 for k in range(8)]
        cpu.mem_write(0x5F68C8 + CIV_SIZE * i, struct.pack("<8I", *treaties))

    def recalculated(city, _):
        c = cities[city]
        for at, value in ((HAPPY, c["now"][0]), (UNHAPPY, c["now"][1]), (LUXURY, c["lux"]), (TAX, c["tax"]),
                          (FOOD, c["food"]), (SHIELDS, c["shields"]), (TRADE, c["trade"]),
                          (DIVISOR, c["divisor"]), (FACTOR, c["factor"])):
            cpu.mem_write(at, struct.pack("<i", value))
        return 0

    said, first_of_rank = [], 0x18A

    def number(value, _):
        said.append(("n", signed(value)))
        return 0

    def label(index, _):
        if first_of_rank <= index < first_of_rank + 8:
            said.append(("rank", index - first_of_rank + 1))
        return 0

    def people(civ, _):
        said.append(("best", civ))
        return 0

    original.answers = {
        0x4C5268: recalculated,
        0x43002E: lambda city, b: cities[city]["buildings"] >> BUILDINGS[b] & 1,
        0x444A61: lambda civ, w: civs[civ]["wonders"] >> CIV_WONDERS[w] & 1,
        0x49C820: lambda civ, a: civs[civ]["techs"] >> ADVANCES[a] & 1,
        0x42F7B0: number,
        0x409520: label,
        0x47A074: people,
        # The own population is worded by a routine of its own (`0x42f930`); its figure is `0x42fc04`'s.
        0x42F930: lambda civ, _: said.append(("population", civ)) or 0,
    }
    window = [(0x429B15, 0x42B6DF), (0x42FB9B, 0x42FCC9), (0x566A30, 0x566A70)]
    original.run(0x429D77, (), window, 0x100000)
    assert cpu.reg_read(original.ip) == 0x100000, "the window did not return"
    out, shown, k = [], [], 0
    while k < len(said):
        kind, value = said[k]
        k += 1
        if kind == "population":
            shown.append("p")
        elif kind == "n":
            shown.append(str(value))
        elif kind == "rank":
            best = "-"
            if k < len(said) and said[k][0] == "best":
                best = f"{said[k][1]}={said[k + 1][1]}"
                k += 2
            out.append(f"{'.'.join(shown)}:{value}:{best}")
            shown = []
    assert len(out) == 13, out
    head = " ".join(f"{c['techs']}:{c['wonders']}:{c['military']}:{c['advances']}:{c['land']}:{c['embassies']}" for c in civs)
    town = " ".join(":".join(map(str, (c["live"], c["owner"], c["size"], *c["now"], c["lux"], c["tax"], c["food"],
                                       c["shields"], c["trade"], c["divisor"], c["factor"], c["buildings"])))
                    for c in cities) or "-"
    return f"{own} {case['alive']} | {head} | {town} -> {' '.join(out)}"


KINDS = {"top-five": (top_five_case, top_five, 600), "demographics": (demographics_case, demographics, 400)}
HEADS = {
    "top-five": "# city slots live:size:happy:unhappy | the city of each wonder -> the five slots with their points "
                "(tools/report_windows_check.py top-five)",
    "demographics": "# own civ, civs in play | for each civ advances:wonders:military units:advances known:squares:"
                    "embassies | cities live:owner:size:happy:unhappy:luxuries:tax:food:shields:trade:divisor:factor:"
                    "buildings -> 13 lines figure:rank:best civ=its figure (tools/report_windows_check.py demographics)",
}


def vectors(original, kind, cases):
    draw, run, _ = KINDS[kind]
    r = random.Random(f"{kind} 1")
    return [run(original, draw(r)) for _ in range(cases)]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("what", choices=["windows", *KINDS])
    parser.add_argument("--out", type=Path)
    parser.add_argument("--cases", type=int)
    parser.add_argument("--check", type=Path, help="compare with this file instead of writing one")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        sys.exit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    original = Original(binary)
    if args.what in KINDS:
        lines = [HEADS[args.what], *vectors(original, args.what, args.cases or KINDS[args.what][2])]
        text = "\n".join(lines) + "\n"
        if args.check:
            same = args.check.read_text() == text
            print(f"{args.what}: {len(lines) - 1} cases {'equal' if same else 'DIFFER'}")
            sys.exit(not same)
        if args.out:
            args.out.write_text(text)
        print("\n".join(lines[:4]))
        return
    result = {"tool": "tools/report_windows_check.py", "binary_sha256": hashlib.sha256(binary).hexdigest(),
              args.what: windows(original)}
    text = json.dumps(result, indent=1) + "\n"
    if args.out:
        args.out.write_text(text)
    print(text, end="")


if __name__ == "__main__":
    main()
