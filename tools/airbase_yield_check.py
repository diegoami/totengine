#!/usr/bin/env python3
"""What a square with an airbase yields to a city, in Test of Time and in Multiplayer Gold Edition.

Runs the yield routine of a square of both programs, 0x4c22a7 of the unpatched civ2.bak and 0x4e868f of MGE's civ2.exe, on the
same squares: three terrains, with and without a river, bare, with a road, with an airbase (0x42: the city's bit and the
fortress's) and with a city's own byte. The fifteen helpers both call in the same order (map, city and wonder questions) are
answered by us; the arithmetic is theirs. The city is a Monarchy's, without buildings, not celebrating.

  python3 tools/airbase_yield_check.py [--check]      (CIVTOT_HOME, CIVMGE_HOME)
"""
import argparse
import hashlib
import json
import os
import struct
from pathlib import Path

from research_check import OriginalCost

REPORT = Path(__file__).resolve().parents[1] / 'docs/evidence/airbase-yield.json'
HELPERS = ('wrap', 'on the map', 'claim', 'owner', 'own', 'terrain', 'resource', 'improvements', 'has building', 'note work',
           'grassland shield', 'tile', 'note road', 'wonder in', 'knows')
EDITIONS = {
    'Test of Time': {
        'home': 'CIVTOT_HOME', 'file': 'civ2.bak', 'routine': 0x4C22A7, 'terrain': 0x5D11F0, 'cities': 0x5FD150, 'city': 92,
        'owner': 10, 'civs': 0x5F68A0, 'civ': 3348, 'government': 0x5F68BD,
        'calls': (0x566AE2, 0x4030F0, 0x5716D5, 0x570599, 0x57145C, 0x5700FF, 0x5707A6, 0x570F15, 0x43002E, 0x4C2943, 0x4095B0,
                  0x56FFF0, 0x4C2A7B, 0x444A28, 0x49C820)},
    'Multiplayer Gold Edition': {
        'home': 'CIVMGE_HOME', 'file': 'civ2.exe', 'routine': 0x4E868F, 'terrain': 0x627CC8, 'cities': 0x64F340, 'city': 88,
        'owner': 8, 'civs': 0x64C6A0, 'civ': 1428, 'government': 0x64C6B5,
        'calls': (0x4022ED, 0x4012D0, 0x4016D6, 0x4025D6, 0x40128F, 0x403648, 0x402342, 0x4019F1, 0x402C48, 0x4E8C8C, 0x402AF4,
                  0x401BB3, 0x4E8DB5, 0x4035DF, 0x402E7D)}}
# Food, shields, trade, and what irrigation and a mine add; the rows of terrains 1, 4 and 7 of the Roman Civil Wars.
TERRAINS = {1: (1, 1, 0, 1, 0), 4: (1, 0, 0, 1, 3), 7: (2, 1, 0, 1, 1)}
SQUARES = {'bare': 0, 'road': 0x10, 'airbase': 0x42, 'airbase and road': 0x52, 'city': 0x02}


def yields(edition, binary):
    from unicorn import UC_HOOK_CODE
    o, e, now = OriginalCost(binary), edition, {}
    cpu = o.cpu
    answers = {'on the map': 1, 'owner': 0, 'grassland shield': 1, 'wonder in': -1, 'tile': 0x10F000}

    def helper(name):
        def answer(*_):
            esp = cpu.reg_read(o.sp)
            back, first = struct.unpack('<Ii', cpu.mem_read(esp, 8))
            value = first if name == 'wrap' else now.get(name, answers.get(name, 0))
            cpu.reg_write(o.ax, value & 0xFFFFFFFF)
            cpu.reg_write(o.sp, esp + 4)
            cpu.reg_write(o.ip, back)
        return answer
    for name, address in zip(HELPERS, e['calls']):
        cpu.hook_add(UC_HOOK_CODE, helper(name), begin=address, end=address)
    cpu.mem_write(e['cities'] + e['owner'], b'\x01')
    cpu.mem_write(e['government'] + e['civ'], b'\x02')
    for terrain, (food, shields, trade, irrigated, mined) in TERRAINS.items():
        cpu.mem_write(e['terrain'] + 24 * terrain + 2, bytes((food, shields, trade)))
        cpu.mem_write(e['terrain'] + 24 * terrain + 8, bytes((irrigated, mined)))
    for terrain in TERRAINS:
        for river in (0, 1):
            for name, byte in SQUARES.items():
                now.update(terrain=terrain, improvements=byte)
                cpu.mem_write(0x10F000, bytes((terrain | 0x80 * river,)))
                got = []
                for kind in range(3):
                    cpu.mem_write(0x108000, struct.pack('<Iiii', 0x100000, 0, 3, kind))
                    cpu.reg_write(o.sp, 0x108000)
                    cpu.emu_start(e['routine'], 0x100000, count=100000)
                    assert cpu.reg_read(o.ip) == 0x100000, hex(cpu.reg_read(o.ip))
                    got.append(struct.unpack('<i', struct.pack('<I', cpu.reg_read(o.ax)))[0])
                yield f'terrain {terrain}{", river" if river else ""}: {name}', got


def build():
    tables, sums = {}, {}
    for title, edition in EDITIONS.items():
        binary = (Path(os.environ[edition['home']]) / edition['file']).read_bytes()
        tables[title], sums[title] = dict(yields(edition, binary)), hashlib.sha256(binary).hexdigest()
    tot, mge = tables.values()
    return json.dumps({
        'source': 'native probe', 'command': 'python3 tools/airbase_yield_check.py --check', 'binary_sha256': sums,
        'routines': {title: hex(e['routine']) for title, e in EDITIONS.items()},
        'food, shields, trade: Test of Time, Multiplayer Gold Edition': {k: [tot[k], mge[k]] for k in tot},
        'squares that differ': [k for k in tot if tot[k] != mge[k]], 'scope': __doc__.strip()}, indent=1) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--check', action='store_true')
    text = build()
    if not parser.parse_args().check:
        REPORT.write_text(text)
    elif REPORT.read_text() != text:
        raise SystemExit(f'{REPORT.name} differs')
    print('airbase yield evidence matches' if REPORT.read_text() == text else 'written')


if __name__ == '__main__':
    main()
