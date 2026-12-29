#!/usr/bin/env python3
"""The worth of an advance and a computer's choice of the next, with more than 100 advances.

The original's own routines as in `tools/ai_research_value_check.py` (0x49c95d, 0x49ecb6, 0x4a2098, 0x49f98b), here with the
patch "Extra techs" of the installed TOTPP.dll in them (`tools/totpp_library.py`), at 101, 160 and 253 advances. The library's
own tables hold the advances' rows and who knows them.

  python3 tools/totpp_research_check.py [--check]
"""
import argparse
import os
import random
import struct
from pathlib import Path

import ai_research_value_check as value
import totpp_library as totpp

VECTORS = Path(__file__).resolve().parents[1] / 'crates/engine/tests/fixtures/totpp-research-value.txt'
CIVS, STRIDE = 0x5F68A0, 3348


def context(rng, case, count):
    """As there; every advance number up to `count`, and now and then a name that no advance has (-3)."""
    civ = 1 + case % 7
    human = (1 << civ) if case % 2 else 0
    human |= 1 << (1 + (civ % 7))
    advance = lambda end: -3 if rng.randrange(40) == 0 else rng.randrange(-2, end)
    values = [civ, human, rng.choice((0, 4, 128, 132)), rng.randrange(2), (case // 2) % 23 - 1,
              rng.choice((-128, -1, 0, 1, 2, 127)), rng.randrange(-12, 100), 0]
    for i in range(count):
        values += [rng.randrange(-10, 25), rng.randrange(-5, 6), *(advance(i) if i and rng.randrange(3) else -1 for _ in range(2))]
    values += [advance(count) for _ in range(80 + 68 + 28)]
    values += [rng.randrange(4, 16), rng.randrange(16, 25)]
    values += [rng.randrange(count) for _ in range(8)]
    values += [rng.randrange(10) for _ in range(8)]
    values += [rng.choice((0, 32, 8192, 8196)) for _ in range(8)]
    values += [rng.randrange(2) for _ in range(32)]
    masks = [rng.choice((0, 0, 0, 0, 2, 4, 8, 16, 32, 64, 128)) for _ in range(count)]
    values[7] = masks[76]
    values += [*masks, 8]
    for owner in range(8):
        values += [owner, rng.randrange(-2, 30), rng.randrange(2)]
    return values + [rng.randrange(-2, 8) for _ in range(28)]


class Patched(value.OriginalValue):
    def call(self, entry, *args):
        self.cpu.mem_write(0x108000, struct.pack('<' + 'I' * (len(args) + 1), 0x10FF00, *args))
        self.cpu.reg_write(self.sp, 0x108000)
        self.cpu.emu_start(entry, 0x10FF00, count=60000000)
        assert self.cpu.reg_read(self.ip) == 0x10FF00
        result = self.cpu.reg_read(self.ax)
        return result if result < 0x80000000 else result - 0x100000000

    def __init__(self, binary, library, count):
        super().__init__(binary)
        self.cpu.mem_map(0xC0000, 0x40000)  # A deep tree is walked by recursion.
        patch = totpp.Library(self, library, [])
        patch.call(totpp.TECHS_BEGIN)
        assert patch.call(totpp.TECHS, totpp.CONFIG) == 1
        patch.rules(NumberOfTechs=count)
        self.cpu.ctl_flush_tb()
        self.count = count

    def load(self, values):
        """The first hundred go where the original has them, by its own loader; then all into the library's tables."""
        rows, rest = values[8:8 + 4 * self.count], values[8 + 4 * self.count:]
        at = 80 + 68 + 28 + 2 + 24 + 32
        masks = rest[at:at + self.count]
        byte = lambda n: (n + 128) % 256 - 128
        fields = [byte(n) for n in rest[:176]]
        super().load(values[:8] + rows[:4 * 100] + fields + rest[176:at] + masks[:100] + rest[at + self.count:])
        for i in range(self.count):
            base, modifier, *prerequisites = rows[4 * i:4 * i + 4]
            row = totpp.TECH_RULES + 20 * i
            self.cpu.mem_write(row + 4, struct.pack('<i', 0))
            self.cpu.mem_write(row + 13, struct.pack('<Bbbxxbb', 1, base, modifier, *map(byte, prerequisites)))
        self.cpu.mem_write(totpp.TECH_KNOWERS, bytes(masks))
        for civ in range(8):
            known = sum(1 << i for i, mask in enumerate(masks) if mask >> civ & 1)
            self.cpu.mem_write(totpp.TECHS_KNOWN + 32 * civ, known.to_bytes(32, 'little'))


def build(home):
    binary, library = (Path(home) / 'civ2.bak').read_bytes(), totpp.read(home)
    rng = random.Random(974)
    lines = ['# count | as in ai-research-value.txt, for so many advances']
    for count in (101, 160, 253):
        native = Patched(binary, library, count)
        for case in range(14):
            values = context(rng, case, count)
            native.load(values)
            scores = [native.call(0x49C95D, native.civ, i) for i in range(count)]
            open_ = [native.call(0x49ECB6, native.civ, i) and native.call(0x4A2098, native.civ, i)
                     and values[8 + 4 * i + 2:8 + 4 * i + 4] != [-2, -2] for i in range(count)]
            seed, difficulty = rng.getrandbits(32), case % 6
            native.write(0x5E2590, seed, '<I')
            native.write(0x607658, difficulty, '<B')
            winner = native.call(0x49F98B, native.civ)
            final = struct.unpack('<I', native.cpu.mem_read(0x5E2590, 4))[0]
            parts = [[count], values, scores, [int(bool(x)) for x in open_], [seed, difficulty, winner, final]]
            lines.append(' | '.join(' '.join(map(str, part)) for part in parts))
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    text = build(os.environ['CIVTOT_HOME'])
    if args.check:
        assert VECTORS.read_text() == text, 'the original answers otherwise'
    else:
        VECTORS.write_text(text)
    print('ToTPP research with more advances: agrees' if args.check else 'written')


if __name__ == '__main__':
    main()
