#!/usr/bin/env python3
"""Three rows of ToTPP's @COSMIC2, AICapitalizationLimit, BarbOffensiveUnitLimit and ImpassableAir, in the original with the library's own patches.

`tools/totpp_library.py` maps TOTPP.dll (0.18.4) beside the unpatched civ2.bak. Run are the questions themselves:

* limit - whether a computer's civ with so many units goes on to choose units (0x484a07 to 0x484a27 or 0x484a45) and envoys
          (0x483ef6 to 0x483f16 or 0x483f34);
* barbarians - what a city's shields are after 0x4c62e8..0x4c63b0, by its owner, the count of the civ's units on the landmass
          (the word 0x5f6a70 that the strategy pass 0x505df1 left there) and whether units stand in the city; the two questions
          about the tile, 0x5701d1 and 0x57054f, are answered by us. The line without a row is also run without the library;
* air   - whether a step asks about closed ground (0x54cc0f to 0x54cc29) or goes on without (0x54ccc6), for a land unit, an
          aeroplane and a ship.

  python3 tools/totpp_limits_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import struct
from pathlib import Path

import totpp_library as totpp
from research_check import OriginalCost

VECTORS = Path(__file__).resolve().parents[1] / 'docs/evidence/totpp-limits.json'
CIV, UNITS, STRIDE = 2, 0x5F690E, 3348


def ends(o, begin, places, frame):
    """Which of `places` a piece of a routine comes to; `frame` gives the locals."""
    from unicorn import UC_HOOK_CODE
    from unicorn.x86_const import UC_X86_REG_EBP
    met = []

    def stop(cpu, address, *_):
        met.append(address)
        cpu.emu_stop()
    hooks = [o.cpu.hook_add(UC_HOOK_CODE, stop, begin=p, end=p) for p in places]
    for offset, value in frame:
        o.cpu.mem_write(0x108000 + offset, struct.pack('<i', value))
    o.cpu.reg_write(UC_X86_REG_EBP, 0x108000)
    o.cpu.reg_write(o.sp, 0x108000 - 0x900)
    o.cpu.emu_start(begin, 0, count=10000)
    for hook in hooks:
        o.cpu.hook_del(hook)
    return places.index(met[0])


def shields_left(o, owner, units, guarded):
    """What stays of 37 shields in city 3, on landmass 9."""
    from unicorn.x86_const import UC_X86_REG_EBP
    for routine, at, answer in ((0x5701D1, 0x108800, 9), (0x57054F, 0x108804, owner if guarded else -1)):
        # mov eax, [at]; ret
        o.cpu.mem_write(routine, b'\xa1' + struct.pack('<I', at) + b'\xc3')
        o.cpu.mem_write(at, struct.pack('<i', answer))
    box = 0x5FD16E + 92 * 3
    o.cpu.mem_write(box, struct.pack('<h', 37))
    o.cpu.mem_write(0x5F6A70 + STRIDE * owner + 2 * 9, struct.pack('<H', units))
    for offset, value in ((-0x80, owner), (8, 3)):
        o.cpu.mem_write(0x108000 + offset, struct.pack('<i', value))
    o.cpu.reg_write(UC_X86_REG_EBP, 0x108000)
    o.cpu.reg_write(o.sp, 0x108000 - 0x900)
    o.cpu.emu_start(0x4C62E8, 0x4C63B0, count=10000)
    assert o.cpu.reg_read(o.ip) == 0x4C63B0
    return struct.unpack('<h', o.cpu.mem_read(box, 2))[0]


def build(home):
    from unicorn.x86_const import UC_X86_REG_EAX
    binary, library = (Path(home) / 'civ2.bak').read_bytes(), totpp.read(home)
    o = OriginalCost(binary)
    patched = totpp.Library(o, library, [totpp.IMPASSABLE_AIR, totpp.AI_TWEAKS])
    limits, air = [], []
    for row in (None, 512, 0, 1000, 2000):
        patched.rules(**({} if row is None else {'AICapitalizationLimit': row}))
        for units in (0, 1, 511, 512, 513, 999, 1000, 1001, 2000, 32767):
            o.cpu.mem_write(UNITS + STRIDE * CIV, struct.pack('<h', units))
            stops = []
            for begin, places in ((0x484A07, (0x484A27, 0x484A45)), (0x483EF6, (0x483F16, 0x483F34))):
                o.cpu.reg_write(UC_X86_REG_EAX, CIV)
                stops.append(ends(o, begin, places, ()) == 0)
            assert stops[0] == stops[1]
            limits.append([row, units, stops[0]])
    for row in (None, 0, 1, 2):
        patched.rules(**({} if row is None else {'ImpassableAir': row}))
        air += [[row, domain, ends(o, 0x54CC0F, (0x54CC29, 0x54CCC6), [(-0xE4, domain)]) == 0] for domain in (0, 1, 2)]
    cases = [(owner, units, guarded) for owner in (0, 1) for units in (0, 1, 15, 16, 17, 119, 120, 121, 40000)
             for guarded in (False, True)]
    barbarians = []
    for row in (None, 16, 0, 120, -1):
        patched.rules(**({} if row is None else {'BarbOffensiveUnitLimit': row}))
        barbarians += [[row, *case, shields_left(o, *case)] for case in cases]
    plain = OriginalCost(binary)
    assert [b[-1] for b in barbarians[:len(cases)]] == [shields_left(plain, *case) for case in cases]
    return json.dumps({'source': 'native probe', 'command': 'python3 tools/totpp_limits_check.py --check',
                       'binary_sha256': hashlib.sha256(binary).hexdigest(),
                       'library': {'name': 'TOTPP.dll 0.18.4, by TheNamelessOne', 'sha256': totpp.SHA256},
                       'patches': {'limit': ['0x483f0b', '0x484a1c'], 'barbarians': ['0x4c634e'], 'air': ['0x54cc0f']},
                       'limit: row, units, the civ stops building': limits,
                       'barbarians: row, owner, units there, guarded, shields left of 37': barbarians,
                       'air: row, domain, closed ground is asked about': air, 'scope': __doc__.strip()}, indent=1) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--check', action='store_true')
    report = build(os.environ['CIVTOT_HOME'])
    if not parser.parse_args().check:
        VECTORS.write_text(report)
    elif VECTORS.read_text() != report:
        raise SystemExit(f'{VECTORS.name} differs')
    print('ToTPP limits evidence matches' if VECTORS.read_text() == report else 'written')


if __name__ == '__main__':
    main()
