#!/usr/bin/env python3
"""Rows of ToTPP's @COSMIC2 about production and trade, run by the original with the installed library's own patches in it.

`tools/totpp_library.py` maps TOTPP.dll (0.18.4) beside the unpatched civ2.bak. Then:

* trade  - whole arrivals of a caravan, the contexts of tools/trade_route_check.py from another seed, under percentages
           for gold and science;
* carry  - the three places where the original drops what is left of a city's shields, after a unit (0x4c7481), after an
           improvement or a wonder in the city (0x4c7f97) and in the routine for the others' wonders (0x4c0e42), under one or
           three values: what the box holds after it;
* veteran - the place where Leonardo's Workshop clears the veteran's bit (0x49d837);
* bought - the flag 0x40000000 of a city: buying (0x4eb892) sets it, the start of the city's turn (0x4cb100) clears it.

A line starts with its part. The rows' values stand behind it, `-` for a row that is not there.

  python3 tools/totpp_production_check.py [--check]
"""
import argparse
import collections
import hashlib
import json
import os
import random
from pathlib import Path

import totpp_library as totpp
import trade_route_check as trade
from research_check import OriginalCost

EVIDENCE = Path(__file__).resolve().parents[1] / 'docs/evidence'
VECTORS, REPORT = EVIDENCE / 'totpp-production-vectors.txt', EVIDENCE / 'totpp-production.json'
CITY, BOX, FLAGS, UNIT = 0x5FD150, 0x1E, 6, 0x607C58
TRADE_ROWS = ('TradeGoldMultiplier', 'TradeScienceMultiplier')


def caravans(binary, library, count=400):
    o = trade.Original(binary)
    patched = totpp.Library(o, library, [totpp.TRADE])
    o.pristine = bytes(o.cpu.mem_read(0x400000, 0x400000))
    rng = random.Random(16384)
    for number in range(count):
        values = [rng.choice((None, 0, 1, 33, 50, 50, 99, 100, 150, 250)) for _ in TRADE_ROWS]
        patched.rules(**{n: v for n, v in zip(TRADE_ROWS, values) if v is not None})
        yield 'trade ' + ','.join('-' if v is None else str(v) for v in values) + ' ' + trade.run_case(o, trade.random_case(rng))


class Pieces:
    """Runs a piece of a routine in a frame of ours."""

    def __init__(self, binary, library, installers):
        from unicorn.x86_const import UC_X86_REG_EBP
        self.o, self.bp = OriginalCost(binary), UC_X86_REG_EBP
        self.library = totpp.Library(self.o, library, installers)

    def run(self, begin, end, locals_=()):
        import struct
        frame, cpu = 0x108000, self.o.cpu
        for offset, value in locals_:
            cpu.mem_write(frame + offset, struct.pack('<i', value))
        cpu.reg_write(self.bp, frame)
        cpu.reg_write(self.o.sp, frame - 0x900)
        cpu.emu_start(begin, end, count=10000)
        assert cpu.reg_read(self.o.ip) == end, hex(cpu.reg_read(self.o.ip))

    def get(self, address, size):
        return int.from_bytes(self.o.cpu.mem_read(address, size), 'little')

    def put(self, address, value, size):
        self.o.cpu.mem_write(address, value.to_bytes(size, 'little'))


def carried(binary, library):
    p = Pieces(binary, library, [totpp.CARRY_OVER])
    rows = [None, (0,), (1,), (2,), (1, 0), (0, 1)] + [(a, b, c) for a in (0, 1) for b in (0, 1) for c in (0, 1)]
    # What the city made: the piece of the routine, and what its frame says; [ebp - 0x34] is the wonder's number.
    made = {'unit': (0x4C7481, 0x4C7498, [(8, 0)]), 'improvement': (0x4C7F97, 0x4C7FAE, [(8, 0), (-0x34, -1)]),
            'wonder': (0x4C7F97, 0x4C7FAE, [(8, 0), (-0x34, 5)]), 'wonder-of-others': (0x4C0E42, 0x4C0E59, [(0xC, 0)])}
    for row in rows:
        p.library.rules(**({} if row is None else {'ProductionCarryOver': row}))
        for what, (begin, end, frame) in made.items():
            p.put(CITY + BOX, 37, 2)
            p.run(begin, end, frame)
            yield f"carry {'-' if row is None else ','.join(map(str, row))} {what} 37 {p.get(CITY + BOX, 2)}"


def veterans(binary, library):
    p = Pieces(binary, library, [totpp.WORKSHOP])
    for row in (None, 0, 1, 2):
        p.library.rules(**({} if row is None else {'LWPreserveVeterancy': row}))
        for veteran in (0, 1):
            p.put(UNIT + 6, 0x4001 | veteran << 13, 2)
            p.run(0x49D837, 0x49D858, [(-0x60, 0)])
            after = p.get(UNIT + 6, 2)
            assert after & ~0x2000 == 0x4001
            yield f"veteran {'-' if row is None else row} {veteran} {after >> 13 & 1}"


def bought(binary, library):
    """The clearing alone: buying ends in the city's window, whose drawing is no part of this probe."""
    p = Pieces(binary, library, [totpp.RUSH_BUY])
    for flags in (0x40000000, 0xFFFFFFFF, 0x00400044, 0):
        p.put(CITY + FLAGS, flags, 4)
        p.run(0x4CB0F3, 0x4CB10B, [(8, 0)])
        yield f'bought {flags:x} {p.get(CITY + FLAGS, 4):x}'


def build(home):
    binary, library = (Path(home) / 'civ2.bak').read_bytes(), totpp.read(home)
    lines = [*caravans(binary, library), *carried(binary, library), *veterans(binary, library), *bought(binary, library)]
    text = ('# tools/totpp_production_check.py. trade gold%,science% and a line of tools/trade_route_check.py; carry row what box after;\n'
            '# veteran row before after; bought flags-before flags-after the start of the city\'s turn (hex)\n') + '\n'.join(lines) + '\n'
    report = {'source': 'native probe', 'command': 'python3 tools/totpp_production_check.py --check',
              'binary_sha256': hashlib.sha256(binary).hexdigest(),
              'library': {'name': 'TOTPP.dll 0.18.4, by TheNamelessOne', 'sha256': totpp.SHA256},
              'patches': {'trade': ['0x434118', '0x433e96'], 'carry': ['0x4c7484', '0x4c7f9a', '0x4c0e45'], 'veteran': ['0x49d837'],
                          'bought': ['0x4cb10a']},
              'contexts': dict(collections.Counter(line.split()[0] for line in lines)),
              'vectors_sha256': hashlib.sha256(text.encode()).hexdigest(), 'scope': __doc__.strip()}
    return text, json.dumps(report, indent=2) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    for path, output in zip((VECTORS, REPORT), build(os.environ['CIVTOT_HOME'])):
        if not args.check:
            path.write_text(output)
        elif path.read_text() != output:
            raise SystemExit(f'{path.name} differs')
    print('ToTPP production evidence matches' if args.check else json.loads(REPORT.read_text())['contexts'])


if __name__ == '__main__':
    main()
