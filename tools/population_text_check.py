#!/usr/bin/env python3
"""The original's city and civilization population numbers and their text (#463).

Executes the unpatched civ2.bak routines under Unicorn on synthetic city records:

* 0x42fb9b(city): the city's population count, the sum 1..size (at least 1);
* 0x42fc04(civ): the civ's total, that count over its live cities, in 1..32000;
* 0x42fd7d(text, city) and 0x42fcc9(text, civ, -1): the displayed text, the count
  with a thousands comma from 100 on, followed by "0,000" (count x 10,000 people).

The CRT integer formatting and string append run natively. Only the city size,
owner and id bytes and the city count are written; no game data is retained.
"""

import argparse
import hashlib
import json
import os
import struct
from pathlib import Path

from unicorn import UC_ARCH_X86, UC_MODE_32, Uc
from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_ESP

CITIES, STRIDE, CITY_COUNT = 0x5FD100, 0x5C, 0x607668
OWNER, SIZE, CITY_ID = 0x5A, 0x5B, 0xA6
COUNT_OF_CITY, TOTAL_OF_CIV, TEXT_OF_CIV, TEXT_OF_CITY = 0x42FB9B, 0x42FC04, 0x42FCC9, 0x42FD7D
TEXT, STACK, STOP = 0x20000000, 0x21000000, 0x22000000


class Original:
    def __init__(self, binary):
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count, optional = struct.unpack_from("<H12xH", binary, pe + 6)
        base = struct.unpack_from("<I", binary, pe + 52)[0]
        size = struct.unpack_from("<I", binary, pe + 80)[0]
        self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        self.cpu.mem_map(base, (size + 0xFFF) & ~0xFFF)
        for i in range(count):
            at = pe + 24 + optional + 40 * i
            virtual, address, raw_size, raw = struct.unpack_from("<IIII", binary, at + 8)
            length = min(virtual, raw_size) if virtual else raw_size
            self.cpu.mem_write(base + address, binary[raw:raw + length])
        for address in (TEXT, STACK, STOP):
            self.cpu.mem_map(address, 0x10000)

    def call(self, function, *args):
        frame = struct.pack(f"<{len(args) + 1}i", STOP, *args)
        sp = STACK + 0x8000
        self.cpu.mem_write(sp, frame)
        self.cpu.reg_write(UC_X86_REG_ESP, sp)
        self.cpu.emu_start(function, STOP, count=2_000_000)
        return self.cpu.reg_read(UC_X86_REG_EAX)

    def cities(self, records):
        """`records`: (owner, size, city id) per slot."""
        self.cpu.mem_write(CITY_COUNT, struct.pack("<h", len(records)))
        for slot, (owner, size, city_id) in enumerate(records):
            at = CITIES + slot * STRIDE
            self.cpu.mem_write(at + OWNER, struct.pack("<bb", owner, size))
            self.cpu.mem_write(at + CITY_ID, struct.pack("<I", city_id))

    def text(self, function, *args):
        self.cpu.mem_write(TEXT, b"\0" * 64)
        self.call(function, TEXT, *args)
        return bytes(self.cpu.mem_read(TEXT, 64)).split(b"\0")[0].decode("ascii")


def run(binary):
    original = Original(binary)
    lines = []
    for size in range(128):
        original.cities([(1, size, 1)])
        lines.append(f"city {size} {original.call(COUNT_OF_CITY, 0)} {original.text(TEXT_OF_CITY, 0)}")
    for name, records in {
        "none": [(2, 5, 1)],
        "dead": [(1, 5, 0), (1, 3, 1)],
        "mixed": [(1, 1, 1), (1, 2, 2), (2, 9, 3), (1, 5, 4)],
        "clamp": [(1, 127, i + 1) for i in range(5)],
    }.items():
        original.cities(records)
        shape = ",".join(f"{o}:{s}:{int(bool(i))}" for o, s, i in records)
        lines.append(f"civ {name} {shape} {original.call(TOTAL_OF_CIV, 1)} {original.text(TEXT_OF_CIV, 1, -1)}")
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary)
    text = ("# city <size> <count> <text>; civ <name> <owner:size:live,...> <count of civ 1> <text>\n"
            + "\n".join(lines) + "\n")
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x42fb9b, 0x42fc04, 0x42fcc9, 0x42fd7d",
        "cases": len(lines),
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
