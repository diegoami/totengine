#!/usr/bin/env python3
"""The leaders' groups of advances in a file: the original's loader puts them over those of the rules.

Runs the reader 0x45f285 (from version 0x32 on, 21 x 8 bytes @29728) of the unpatched civ2.bak under Unicorn, with fread
0x5b3810 answered from the probe's bytes: they go into the table 0x606f78, 60 bytes a leader, which @LEADERS2 has filled
before and which the two questions about an advance read (tools/tech_groups_check.py). Then the part of the loader that
reads the rules once more and keeps the states over it, 0x46148e to 0x461514, from the copy it has made of the table.
Every other byte of the table stays.

  python3 tools/filed_groups_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

from research_check import OriginalCost

REPORT = Path(__file__).resolve().parents[1] / 'docs/evidence/filed-groups.json'
READER, FREAD, STOP = 0x45F285, 0x5B3810, 0x100000
BEGIN, END, COPY, TABLE, LEADERS, ROW = 0x46148E, 0x461514, 0x1464, 0x606F78, 21, 60


def build():
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EBP
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    o, rng, contexts, filed, at = OriginalCost(binary), random.Random('filed groups'), 50, b'', 0

    def fread(cpu, *_):
        nonlocal at
        esp = cpu.reg_read(o.sp)
        back, to, size, count = struct.unpack('<4I', cpu.mem_read(esp, 16))
        cpu.mem_write(to, filed[at:at + size * count])
        at += size * count
        cpu.reg_write(o.ax, count)
        cpu.reg_write(o.sp, esp + 4)
        cpu.reg_write(o.ip, back)
    o.cpu.hook_add(UC_HOOK_CODE, fread, begin=FREAD, end=FREAD)

    def over(table):
        want = bytearray(table)
        for leader in range(LEADERS):
            want[ROW * leader:ROW * leader + 8] = filed[8 * leader:8 * leader + 8]
        return want
    for _ in range(contexts):
        filed, at = bytes(rng.randrange(3) for _ in range(8 * LEADERS)), 0
        ruled = bytes(rng.randrange(256) for _ in range(ROW * LEADERS))
        o.cpu.mem_write(TABLE, ruled)
        o.cpu.mem_write(0x108000, struct.pack('<IIII', 0, STOP, 0x32, 1))      # the version and the file
        o.cpu.reg_write(UC_X86_REG_EBP, 0x108000)
        o.cpu.reg_write(o.sp, 0x108000 - 0x10)
        o.cpu.emu_start(READER, STOP, count=100000)
        assert o.cpu.reg_read(o.ip) == STOP and o.cpu.reg_read(o.ax) == 1 and at == len(filed)
        now = bytes(o.cpu.mem_read(TABLE, ROW * LEADERS))
        assert now == over(ruled)
        again = bytes(rng.randrange(256) for _ in range(ROW * LEADERS))
        o.cpu.mem_write(TABLE, again)
        o.cpu.mem_write(0x108000 - COPY, now)
        o.cpu.reg_write(UC_X86_REG_EBP, 0x108000)
        o.cpu.reg_write(o.sp, 0x108000 - 0x1A00)
        o.cpu.emu_start(BEGIN, END, count=100000)
        assert o.cpu.reg_read(o.ip) == END and bytes(o.cpu.mem_read(TABLE, ROW * LEADERS)) == over(again)
    return json.dumps({'source': 'native probe', 'command': 'python3 tools/filed_groups_check.py --check',
                       'binary_sha256': hashlib.sha256(binary).hexdigest(), 'routines': ['0x45f285', '0x46148e..0x461514'],
                       'contexts': contexts, 'result': 'state of leader l and group g = byte @29728 + 8 l + g of the file',
                       'replacement_callees': ['0x5b3810 fread: the probe\'s bytes'], 'scope': __doc__.strip()}, indent=2) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--check', action='store_true')
    report = build()
    if not parser.parse_args().check:
        REPORT.write_text(report)
    elif REPORT.read_text() != report:
        raise SystemExit('filed-groups.json differs')
    print('the loader puts the file over the rules')


if __name__ == '__main__':
    main()
