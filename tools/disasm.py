#!/usr/bin/env python3
"""Disassemble a range of the unpatched civ2.bak (a virtual address, 0x400000-based).

usage: CIVTOT_HOME=/path/to/CIVTOT python3 tools/disasm.py START_HEX LENGTH_HEX
Needs `pip install capstone`; reads only the install, writes nothing. Used to decode the
native routines before writing a probe (the saved full listing, bak.asm, is in the private
fixture bundle).
"""
import os
import struct
import sys

import capstone

home = os.environ.get("CIVTOT_HOME")
if not home or len(sys.argv) != 3:
    sys.exit(__doc__)
b = open(os.path.join(home, "civ2.bak"), "rb").read()
pe = struct.unpack_from("<I", b, 0x3C)[0]
count = struct.unpack_from("<H", b, pe + 6)[0]
optional = struct.unpack_from("<H", b, pe + 20)[0]
sections = []
for i in range(count):
    _, size, va, raw_size, raw = struct.unpack_from("<8sIIII", b, pe + 24 + optional + 40 * i)
    sections.append((va, size, raw, raw_size))


def offset(address):
    rva = address - 0x400000
    for va, size, raw, raw_size in sections:
        if va <= rva < va + max(size, raw_size):
            return raw + rva - va
    sys.exit(f"{address:#x} is outside every section")


start, length = int(sys.argv[1], 16), int(sys.argv[2], 16)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
at = offset(start)
for i in md.disasm(b[at:at + length], start):
    print(f"{i.address:x}: {i.mnemonic} {i.op_str}")
