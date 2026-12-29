#!/usr/bin/env python3
"""ToTPP's further advances (its patch "Extra techs"), and what the original does with an advance it cannot find.

`tools/totpp_library.py` maps TOTPP.dll (0.18.4) beside the unpatched civ2.bak. Run are the original's own routines, with the
library's patches and without:

* names   - 0x490440: the slot of an identifier, with as many advances as the row NumberOfTechs of @COSMIC2 asks for;
* knows   - 0x49c820(civ, advance) for a civ that knows some advances;
* unknown - what a prerequisite of -3 (a name nobody has) allows: a unit (0x49ed55), an improvement (0x49f381), the end of a
            wonder (0x4449b0). The end of a unit lies in 0x49ed55 as well;
* section - what the library writes into a save behind the name TECH.

  python3 tools/totpp_techs_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import struct
from pathlib import Path

import totpp_library as totpp
from research_check import OriginalCost

VECTORS = Path(__file__).resolve().parents[1] / 'docs/evidence/totpp-techs.json'
CIV, KNOWN = 2, (7, 35, 99, 104, 159, 200, 252)
CIVS, STRIDE = 0x5F68A0, 3348
UNIT, IMPROVEMENT, WONDER = 0x5F4700, 0x5F6680, 0x5F5C18


def call(o, address, *args):
    o.cpu.mem_write(0x108000, struct.pack(f'<{len(args) + 1}I', 0x100000, *(a & 0xFFFFFFFF for a in args)))
    o.cpu.reg_write(o.sp, 0x108000)
    o.cpu.emu_start(address, 0x100000, count=200000)
    assert o.cpu.reg_read(o.ip) == 0x100000, hex(o.cpu.reg_read(o.ip))
    value = o.cpu.reg_read(o.ax)
    return value - (1 << 32) if value >> 31 else value


def slot(o, name):
    o.cpu.mem_write(0x109000, name.encode() + b'\0')
    return call(o, 0x490440, 0x109000)


def machine(home, asked):
    """The original, and with a number of advances asked for the library's patch in it (0: the row is missing)."""
    o = OriginalCost((Path(home) / 'civ2.bak').read_bytes())
    if asked is not None:
        library = totpp.Library(o, totpp.read(home), [])
        library.call(totpp.TECHS_BEGIN)
        assert library.call(totpp.TECHS, totpp.CONFIG) == 1
        o.cpu.ctl_flush_tb()
        library.rules(**({'NumberOfTechs': asked} if asked else {}))
        count = struct.unpack('<i', o.cpu.mem_read(totpp.TECH_COUNT, 4))[0]
        for advance in KNOWN:
            at = totpp.TECHS_KNOWN + 32 * CIV + advance // 8
            o.cpu.mem_write(at, bytes([o.cpu.mem_read(at, 1)[0] | 1 << advance % 8]))
        return o, count
    for advance in KNOWN:
        if advance < 100:
            at = CIVS + STRIDE * CIV + 0x60 + advance // 8
            o.cpu.mem_write(at, bytes([o.cpu.mem_read(at, 1)[0] | 1 << advance % 8]))
    return o, 100


def allowed(o):
    """[unit by its prerequisite, unit by its end, improvement, wonder still going] for a few numbers."""
    out = {}
    for field in (-3, -2, -1, 7, 8):
        kind = 9
        o.cpu.mem_write(UNIT + 40 * kind, bytes(40))
        o.cpu.mem_write(UNIT + 40 * kind + 8, struct.pack('bbbbbbbb', -1, 0, 3, 0, 1, 1, 10, 1))
        o.cpu.mem_write(UNIT + 40 * kind + 0x13, struct.pack('bBB', field, 255, 0))
        begins = call(o, 0x49ED55, CIV, -1, kind) != 0
        o.cpu.mem_write(UNIT + 40 * kind + 0x13, struct.pack('b', -1))
        o.cpu.mem_write(UNIT + 40 * kind + 8, struct.pack('b', field))
        goes_on = call(o, 0x49ED55, CIV, -1, kind) != 0
        o.cpu.mem_write(IMPROVEMENT + 8 * 4 + 6, struct.pack('b', field))
        built = call(o, 0x49F381, CIV, -1, 4) != 0
        o.cpu.mem_write(WONDER + 3, struct.pack('b', field))
        out[str(field)] = [begins, goes_on, built, call(o, 0x4449B0, 3) == 0]
    return out


def written(o):
    """What the library writes into a save (0x1001b088), by the fwrite 0x5b4250 it calls: hexadecimal."""
    from unicorn import UC_HOOK_CODE
    out = bytearray()

    def write(cpu, *_):
        esp = cpu.reg_read(o.sp)
        back, at, size, count, _ = struct.unpack('<5I', cpu.mem_read(esp, 20))
        out.extend(cpu.mem_read(at, size * count))
        cpu.reg_write(o.sp, esp + 4)
        cpu.reg_write(o.ip, back)
    hook = o.cpu.hook_add(UC_HOOK_CODE, write, begin=0x5B4250, end=0x5B4250)
    call(o, 0x1001B088, 0)
    o.cpu.hook_del(hook)
    return out.hex()


def build(home):
    asked = {}
    names = ['nil', 'no', 'AFl', 'X7', 'X64', 'X68', 'x68', 'X9F', 'XA0', 'XFC', 'XFD', 'X104', 'Zzz']
    for count in (None, 0, 50, 100, 101, 160, 253, 999):
        o, held = machine(home, count)
        asked[str(count)] = {
            'held': held,
            'names': {name: slot(o, name) for name in names},
            'knows': [a for a in range(-3, 260) if call(o, 0x49C820, CIV, a)],
            'allowed': allowed(o),
        }
        if held == 160:
            asked[str(count)]['section'] = written(o)
    return {'binary_sha256': hashlib.sha256((Path(home) / 'civ2.bak').read_bytes()).hexdigest(),
            'library_sha256': totpp.SHA256, 'known': KNOWN, 'asked': asked}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    text = json.dumps(build(os.environ['CIVTOT_HOME']), indent=1) + '\n'
    if args.check:
        assert VECTORS.read_text() == text, 'the original answers otherwise'
    else:
        VECTORS.write_text(text)
    print('ToTPP further advances: agrees' if args.check else 'written')


if __name__ == '__main__':
    main()
