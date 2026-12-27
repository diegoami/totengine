#!/usr/bin/env python3
"""What the original does when an event destroys a civilization, asked of its own routine on installed worlds.

DESTROYACIVILIZATION: the handler `0x4d1f1b` calls `0x4bc2d3(civ, 1, 1)`. The probe runs `0x4bc2d3(civ, 1, 0)` for every
living civ of each world: units, cities, routes, wonders and the marks on the map. The last argument would begin a new
tribe by `0x488499`, which has evidence of its own.

Replaced: drawing and windows (`STUBS`). Only names of files, counts and hashes leave this program.

  python3 tools/destroy_civ_check.py --write | --check      (CIVTOT_HOME, the probe Python)
"""
import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

from yields_check import OriginalCity

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "destroy-civ.json", EVIDENCE / "destroy-civ-vectors.txt"
WORLDS = ("Original/Ph_Auto2.SAV", "FallRome/ROMFALL.scn", "Scenario/Hannibal/Hannibal.scn",
          "Scenario/Roman Civil Wars/RomCivWars.SCN", "Scenario/ToT_Constantine/Const.scn")
DESTROY, CITIES, UNITS, CIVS = 0x4BC2D3, 0x5FD150, 0x607C58, 0x5F68A0
# Address: bytes of arguments the callee takes off the stack.
STUBS = {0x571972: 0, 0x5719C8: 0, 0x47DF23: 0, 0x47DE98: 0, 0x467E21: 0, 0x467C89: 0, 0x467D19: 0, 0x4326D7: 0, 0x4EDDDC: 4}


def fnv(data):
    h = 0xCBF29CE484222325
    for b in data:
        h = (h ^ b) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def hashed(values):
    return f"{len(values)} {fnv(' '.join(map(str, values)).encode())}"


def wiped(binary, home, name, civ):
    from unicorn import UC_HOOK_CODE
    o = OriginalCity(binary)
    _, walk, _, _ = o.load_saved(home, name)
    if civ is None:
        return o.cpu.mem_read(0x60765A, 1)[0]
    o.cpu.mem_map(0, 4096)
    o.write(0x6762F8, 0, "<i")
    o.write(0x659254, 1, "<i")

    def hook(cpu, address, _length, _context):
        if address in STUBS:
            sp = cpu.reg_read(o.sp)
            back, = struct.unpack("<I", cpu.mem_read(sp, 4))
            cpu.reg_write(o.sp, sp + 4 + STUBS[address])
            cpu.reg_write(o.ip, back)
            cpu.reg_write(o.ax, 0)
    o.cpu.hook_add(UC_HOOK_CODE, hook)
    o.call(DESTROY, civ, 1, 0)
    read = lambda fmt, at: struct.unpack("<" + fmt, o.cpu.mem_read(at, struct.calcsize("<" + fmt)))
    units, cities = read("2h", 0x607666)
    area = walk["map_header"]["values"][2]
    tiles = bytes(o.cpu.mem_read(0x700000, 6 * area))
    live = [k for k in range(cities) if read("I", CITIES + 92 * k + 86)[0]]
    return "|".join([
        name, str(civ), " ".join(str(read("h", CIVS + 3348 * c + 0x70)[0]) for c in range(8)), hashed(live),
        hashed([k for k in range(units) if read("I", UNITS + 40 * k + 30)[0]]),
        " ".join(map(str, read("28h", 0x607736))),
        hashed([read("b", CITIES + 92 * k + 60)[0] for k in live]),
        fnv(bytes(b >> 5 for b in tiles[2::6])), fnv(tiles[4::6]), fnv(bytes(b & 3 for b in tiles[1::6])),
        fnv(bytes(b & 15 for b in tiles[5::6])),
        str(read("B", 0x60765A)[0])])


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    if not os.environ.get("CIVTOT_HOME"):
        print("skipping: CIVTOT_HOME unset")
        return 0
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    lines = []
    for name in WORLDS:
        alive = wiped(binary, home, name, None)
        lines += [wiped(binary, home, name, c) for c in range(1, 8) if alive >> c & 1]
    text = ("# world | civ | cities of each civ | live cities | live units | wonders | routes | whose land | seen by | "
            "units and cities on the map | fertility | alive\n" + "".join(x + "\n" for x in lines))
    report = json.dumps({
        "binary_sha256": hashlib.sha256(binary).hexdigest(), "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "evidence": "native probe", "command": "python3 tools/destroy_civ_check.py --check", "contexts": len(lines),
        "worlds": list(WORLDS), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.split("\n\n")[1].replace("\n", " ")}, indent=1) + "\n"
    print(report, end="")
    if a.write:
        REPORT.write_text(report)
        VECTORS.write_text(text)
    if a.check and (REPORT.read_text(), VECTORS.read_text()) != (report, text):
        print("differs from", REPORT)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
