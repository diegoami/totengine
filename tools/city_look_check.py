#!/usr/bin/env python3
"""Which picture of the `Cities` sheet the unpatched civ2.bak draws for a city: its own routine 0x53805c under Unicorn, from its start
to the first picture it draws (0x538527), on cities made up at random. The row (style and era), the column (size, and a step
more for a capital) and whether the walled picture is taken are read from the picture's address.

Real: the routine, the building test 0x43002e and the advance test 0x49c820. Replaced: scaling, locking and text (nothing of the
choice), the units on the tile, and the question whether a wonder works for a civ (0x444a61), whose answer is drawn at random.

  python3 tools/city_look_check.py --write | --check        (CIVTOT_HOME, the probe Python)
"""
import argparse
import os
import random
import struct
import sys
from pathlib import Path

import old_save_check as loader

VECTORS = Path(__file__).resolve().parent.parent / "docs/evidence/city-look-vectors.txt"
LOOK, DRAW, SHEET = 0x53805C, 0x538527, 0x5E78E0
WONDER = 0x444A61
SCALED = (0x468080, 0x45EA20, 0x402FB0, 0x562BD0, 0x48C820, 0x42F990, 0x57054F)
CASES = 1500
HEADER = ("# kind of game | viewer | human mask | difficulty | owner | style of its leader | style in the file | advances (hex) | size | "
          "palace | walls | the Great Wall works for it -> row column walled (tools/city_look_check.py)\n")


class Original(loader.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ECX
        self.cx, self.works = UC_X86_REG_ECX, 0
        for address in SCALED:
            self.stubs[address] = lambda a: 0
        self.stubs[WONDER] = self.wonder
        for address in (*SCALED, WONDER):
            self.cpu.hook_add(UC_HOOK_CODE, self.stub, begin=address, end=address)

    def wonder(self, a):
        assert a[1] == 6, "not the Great Wall"
        return self.works

    def look(self, c):
        write = self.cpu.mem_write
        write(0x5D0000, self.clean)
        put = lambda form, address, *v: write(address, struct.pack("<" + form, *v))
        put("B", 0x607782, c["kind"])
        put("I", 0x67A6E0, c["viewer"])
        put("B", 0x60765B, c["humans"])
        put("B", 0x607658, c["difficulty"])
        put("B", 0x607657, 1)                             # the whole map is seen: the size as it is
        civ, leader = 0x5F68A0 + 3348 * c["owner"], 3 + c["owner"]
        put("h", civ + 14, leader)
        put("h", 0x606F50 + 60 * leader, c["style"])
        put("h", 0x5F5EF0 + 242 * c["owner"], c["named"])
        write(civ + 96, c["advances"].to_bytes(13, "little"))
        city = 0x5FD150 + 92 * 5
        put("3h", city, 10, 10, 0)
        put("bb", city + 10, c["owner"], c["size"])
        built = c["palace"] << 1 | c["walls"] << 8
        write(city + 54, built.to_bytes(5, "little"))
        self.works = c["great"]
        assert self.call(LOOK, 0, 5, 0, 0, 0, 0, on=DRAW) is None
        at = self.cpu.reg_read(self.cx) - SHEET
        row, rest = divmod(at, 544)
        column, rest = divmod(rest, 136)
        assert rest in (0, 68)
        return row, column, rest // 68


def case(r):
    advances = 0
    for a in (38, 37, 5, 24, 94, 93, 91):
        advances |= (r.random() < 0.35) << a
    for _ in range(r.randrange(5)):
        advances |= 1 << r.randrange(100)
    return {"kind": r.choice((0, 0, 1, 2)), "viewer": r.randrange(1, 8), "humans": r.randrange(256), "difficulty": r.randrange(6),
            "owner": r.randrange(8), "style": r.randrange(4), "named": r.randrange(4), "advances": advances,
            "size": r.randrange(1, 24), "palace": int(r.random() < 0.4), "walls": int(r.random() < 0.3),
            "great": int(r.random() < 0.2)}


def vectors():
    original, r = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()), random.Random(35)
    out = [HEADER]
    for _ in range(CASES):
        c = case(r)
        row, column, walled = original.look(c)
        c["advances"] = f"{c['advances']:x}"
        out.append("|".join(map(str, c.values())) + f" -> {row} {column} {walled}\n")
    return "".join(out)


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    if not os.environ.get("CIVTOT_HOME"):
        print("skipping: CIVTOT_HOME unset")
        return 0
    text = vectors()
    if a.write:
        VECTORS.write_text(text)
    if a.check and VECTORS.read_text() != text:
        print("differs from", VECTORS)
        return 1
    print(len(text.splitlines()) - 1, "cities")
    return 0


if __name__ == "__main__":
    sys.exit(main())
