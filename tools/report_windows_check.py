#!/usr/bin/env python3
"""The original's report windows, executed from the unpatched civ2.bak under Unicorn.

`windows`: which dark picture belongs to which report. Each opener (`0x423f06` City Status and its nine neighbours) runs
unchanged together with the window's own `0x420eec`, up to the place where it names its drawing routine (`0x402ec0`).
Everything else they call is answered with 1 and does nothing. Kept: the resource number that reaches the loader of the
GIF pictures (`0x57b510`; the library is `TILES.DLL`, set at `0x420e48`) and the address of the drawing routine.

Nothing is drawn and no installation picture is read or kept.

CIVTOT_HOME=... python3 tools/report_windows_check.py windows [--out FILE]
"""

import argparse
import hashlib
import json
import os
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
        self.inside, self.seen, self.stop = [], [], None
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
        cpu.reg_write(self.ax, 1)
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


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("what", choices=["windows"])
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        sys.exit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    result = {"tool": "tools/report_windows_check.py", "binary_sha256": hashlib.sha256(binary).hexdigest(),
              args.what: windows(Original(binary))}
    text = json.dumps(result, indent=1) + "\n"
    if args.out:
        args.out.write_text(text)
    print(text, end="")


if __name__ == "__main__":
    main()
