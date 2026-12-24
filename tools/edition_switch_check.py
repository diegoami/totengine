#!/usr/bin/env python3
"""The production switch in both originals: Test of Time 1.1 and MGE 5.4.0f (#792, #778).

One rule, the shields left after a production change, in four places:

  A. original MGE        civ2.exe of the installation (CIVMGE_HOME, or --mge)
  B. original ToT        civ2.bak (CIVTOT_HOME, or --tot)
  C. OpenCiv2 Cleanroom  its C06 specification names the rule in words and a formula
  D. ToTEngine           crates/engine/src/city_production.rs, one expression

This probe reads and runs the three native routines behind the rule in A and B
under Unicorn (nothing is launched, no file is written): the category of an item,
the snapshot of a city's current category and stock, and the stock after a change.
Every address except each routine's entry is found in the executable's own bytes,
so the two builds can be compared without assuming that their addresses or their
record layouts agree. C and D are evaluated here from their text, as formulas:
this is not a run of the C# or the Rust program.

  CIVTOT_HOME=... CIVMGE_HOME=... PYTHONPATH=/path/to/unicorn:tools \
      python3 tools/edition_switch_check.py --out docs/evidence/editions/production-switch.json
  python3 tools/edition_switch_check.py --check docs/evidence/editions/production-switch.json

Entry points are the only typed-in addresses. ToT's come from
tools/city_production_check.py; MGE's from the Cleanroom's C06 ("category/snapshot/
switch 004e7458/004e7492/004e74df"), which this probe shows are instruction
boundaries in our build (tools/openciv2_reference.py --check-mge).
"""
import argparse
import hashlib
import json
import os
import struct
import sys

try:
    import unicorn
    from unicorn import UC_ARCH_X86, UC_MODE_32, UC_HOOK_MEM_READ
    from unicorn.x86_const import (UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_ESP)
except ImportError:  # the same requirement as every native probe in this repository
    unicorn = None

import install_inventory as inv

SCHEMA = 'totengine-edition-switch-check/1'
ENTRIES = {'tot': {'category': 0x4c0eac, 'snapshot': 0x4c0ee6, 'switch': 0x4c0f37},
           'mge': {'category': 0x4e7458, 'snapshot': 0x4e7492, 'switch': 0x4e74df}}
SCAN = 128
STACK, SENTINEL = 0x7ff00000, 0x50000000


def s32(v):
    v &= 0xffffffff
    return v - (1 << 32) if v & 0x80000000 else v


def cleanroom(saved_stock, penalty_percent):
    """C06's formula: s32(savedStock - floor(penalty * unsignedLow16(savedStock) / 100))."""
    return s32(saved_stock - (penalty_percent * (saved_stock & 0xffff)) // 100)


def engine(initial, stored, penalty):
    """city_production.rs: `initial - i32::from(stored as u16) * i32::from(penalty) / 100`."""
    product = (stored & 0xffff) * penalty          # i32 arithmetic: positive, no overflow for a byte percent
    return s32(initial - int(product / 100))       # Rust's `/` truncates toward zero


def expected(difficulty, saved_category, saved_stock, penalty, category_of_new):
    if difficulty == 0 or category_of_new == saved_category:
        return s32(saved_stock)
    return cleanroom(saved_stock, penalty)


class Image:
    """One original executable mapped as it loads, with its bytes readable."""

    def __init__(self, path, label):
        self.path, self.label = path, label
        self.data = open(path, 'rb').read()
        self.pe = inv.parse_pe(self.data)
        self.base = int(self.pe['image_base'], 16)
        self.sections = inv.section_table(self.data)
        self.size = (self.pe['image_size'] + 0xfff) & ~0xfff
        self.uc = unicorn.Uc(UC_ARCH_X86, UC_MODE_32)
        self.uc.mem_map(self.base, self.size)
        pe = struct.unpack_from('<I', self.data, 0x3c)[0]
        self.uc.mem_write(self.base, self.data[:struct.unpack_from('<I', self.data, pe + 24 + 60)[0]])
        for _name, va, _vsz, rptr, rsz in self.sections:      # each section at its virtual address
            self.uc.mem_write(self.base + va, self.data[rptr:rptr + rsz])
        self.uc.mem_map(STACK, 0x20000)
        self.uc.mem_map(SENTINEL, 0x1000)
        self._operands = None

    def read(self, address, size):
        for _name, va, _vsz, rptr, rsz in self.sections:
            if self.base + va <= address < self.base + va + rsz:
                offset = rptr + address - self.base - va
                return self.data[offset:offset + size]
        raise ValueError('0x%x is not in a section' % address)

    def u32(self, address):
        return struct.unpack('<I', self.read(address, 4))[0]

    def mem_u32(self, address):
        return struct.unpack('<I', self.uc.mem_read(address, 4))[0]

    def one(self, start, opcode):
        """The offset of the one occurrence of `opcode` within SCAN bytes of `start`."""
        hits = [i for i in range(SCAN) if self.read(start + i, len(opcode)) == opcode]
        if len(hits) != 1:
            raise ValueError('%s: expected one %s within %d bytes of 0x%x, found %d'
                             % (self.label, opcode.hex(), SCAN, start, len(hits)))
        return hits[0]

    def first(self, start, opcode):
        """The offset of the first occurrence of `opcode` within SCAN bytes of `start`."""
        hits = [i for i in range(SCAN) if self.read(start + i, len(opcode)) == opcode]
        if not hits:
            raise ValueError('%s: no %s within %d bytes of 0x%x' % (self.label, opcode.hex(), SCAN, start))
        return hits[0]

    def find(self, start, opcode):
        """The dword operand of the one `opcode dword` instruction after `start`."""
        return self.u32(start + self.one(start, opcode) + len(opcode))

    def call_target(self, start):
        """Where the one call after `start` goes, through any `jmp` thunk."""
        site = start + self.first(start, b'\xe8')
        target = site + 5 + s32(self.u32(site + 1))
        while self.read(target, 1) == b'\xe9':
            target = target + 5 + s32(self.u32(target + 1))
        return target

    def operands(self):
        """Everything the three routines use, read from their bytes."""
        if self._operands is None:
            e = ENTRIES[self.label]
            e = ENTRIES[self.label]
            first = self.first(e['category'], b'\x83\x7d\x0c')                # cmp [ebp+0xc], imm8
            second = first + 4 + self.first(e['category'] + first + 4, b'\x83\x7d\x0c')
            signed = lambda off: struct.unpack('<b', self.read(e['category'] + off + 3, 1))[0]
            self._operands = {
                'entries': e,
                'category': {'compares': [signed(first), signed(second)]},
                'switch': {'difficulty': self.u32(e['switch'] + self.first(e['switch'], b'\xa0') + 1),
                           'saved_category': self.find(e['switch'], b'\x3b\x05'),
                           'saved_stock_load': self.find(e['switch'], b'\xa1'),
                           'saved_stock_word': self.find(e['switch'], b'\x66\x8b\x15'),
                           'saved_stock_penalty': self.find(e['switch'], b'\x8b\x0d'),
                           'penalty': self.find(e['switch'] + 0x20, b'\xa0'),
                           'category_call': self.call_target(e['switch'])},
                'snapshot': {'saved_category': self.u32(e['snapshot'] + self.first(e['snapshot'], b'\xa3') + 1),
                             'saved_stock': self.u32(e['snapshot'] + 0x30 + self.first(e['snapshot'] + 0x30, b'\xa3') + 1),
                             'category_call': self.call_target(e['snapshot']),
                             'item_base': self.u32(e['snapshot'] + self.one(e['snapshot'], b'\x0f\xbe\x04') + 4),
                             'shields_base': self.u32(e['snapshot'] + self.one(e['snapshot'], b'\x0f\xbf\x04') + 4)}}
        return self._operands

    def call(self, entry, args, writes=(), reads=None):
        """Run a routine with cdecl arguments; return its signed eax."""
        esp = STACK + 0x18000
        for address, value in writes:
            self.uc.mem_write(address, struct.pack('<I', value & 0xffffffff))
        for arg in reversed(args):
            esp -= 4
            self.uc.mem_write(esp, struct.pack('<I', arg & 0xffffffff))
        esp -= 4
        self.uc.mem_write(esp, struct.pack('<I', SENTINEL))
        self.uc.reg_write(UC_X86_REG_ESP, esp)
        self.uc.reg_write(UC_X86_REG_EBP, STACK + 0x1f000)
        hook = None
        if reads is not None:
            def on_read(_uc, _type, address, _size, _value, _data):
                if self.base <= address < self.base + self.size:
                    reads.append(address)
            hook = self.uc.hook_add(UC_HOOK_MEM_READ, on_read)
        try:
            self.uc.emu_start(entry, SENTINEL)
        finally:
            if hook is not None:
                self.uc.hook_del(hook)
        return s32(self.uc.reg_read(UC_X86_REG_EAX))

    def categories(self, lo=-100, hi=100):
        """The category routine run for every item from lo to hi."""
        entry = ENTRIES[self.label]['category']
        return {item: self.call(entry, (0, item)) for item in range(lo, hi + 1)}

    def city_fields(self):
        """Where the snapshot reads city slot 0's item and shields, and the record stride."""
        o = self.operands()['snapshot']
        entry = ENTRIES[self.label]['snapshot']

        def record_reads(slot):
            reads = []
            self.call(entry, (slot,), reads=reads)
            return [a for a in reads if any(base <= a < base + 0x4000 for base in (o['item_base'], o['shields_base']))]
        first, second = record_reads(0), record_reads(1)
        if len(first) != 2 or len(second) != 2:
            raise ValueError('%s: the snapshot read %d and %d city fields' % (self.label, len(first), len(second)))
        return {'item': first[0], 'shields': first[1], 'stride': second[0] - first[0]}

    def snapshot(self, item, shields):
        """Run the snapshot on city slot 0 after writing its item byte and shield word."""
        f = self.city_fields()
        o = self.operands()['snapshot']
        self.uc.mem_write(f['item'], struct.pack('<b', item))
        self.uc.mem_write(f['shields'], struct.pack('<h', shields))
        self.call(ENTRIES[self.label]['snapshot'], (0,),
                  writes=[(o['saved_category'], 0x55555555), (o['saved_stock'], 0x55555555)])
        return {'saved_category': s32(self.mem_u32(o['saved_category'])),
                'saved_stock': s32(self.mem_u32(o['saved_stock']))}

    def switch(self, difficulty, saved_category, saved_stock, penalty, new_item):
        o = self.operands()['switch']
        writes = [(o['difficulty'], difficulty), (o['saved_category'], saved_category),
                  (o['saved_stock_load'], saved_stock), (o['saved_stock_penalty'], saved_stock),
                  (o['saved_stock_word'], saved_stock), (o['penalty'], penalty)]
        return self.call(ENTRIES[self.label]['switch'], (0, new_item), writes)


def runs(table):
    """Contiguous item ranges with one category: [first, last, category]."""
    out, items = [], sorted(table)
    start = items[0]
    for a, b in zip(items, items[1:] + [None]):
        if b is None or table[a] != table[b]:
            out.append([start, a, table[a]])
            start = b
    return out


def engine_category(item):
    """city_production.rs `category`."""
    return 0 if item >= 0 else 1 if item > -36 else 2


def engine(initial_item, new_item, stored, difficulty, penalty):
    """city_production.rs `retained_shields` for an i16 stock; None outside that input."""
    if not -32768 <= stored <= 32767:
        return None
    if difficulty == 0 or engine_category(initial_item) == engine_category(new_item):
        return stored
    return s32(stored - int((stored & 0xffff) * penalty / 100))   # Rust's `/` truncates toward zero


def c06(saved_stock, penalty):
    """C06's formula: s32(savedStock - floor(penalty * unsignedLow16(savedStock) / 100))."""
    return s32(saved_stock - (penalty * (saved_stock & 0xffff)) // 100)


def reading(difficulty, saved_category, saved_stock, penalty, category_of_new):
    """What the switch routine's instructions say, for a known category routine."""
    if difficulty == 0 or category_of_new == saved_category:
        return s32(saved_stock)
    return c06(saved_stock, penalty)


def byte_differences(a, b):
    diffs = [i for i in range(len(a)) if a[i] != b[i]]
    ranges = []
    for i in diffs:
        if ranges and i - ranges[-1][1] <= 1:
            ranges[-1][1] = i
        else:
            ranges.append([i, i])
    return {'bytes': len(a), 'differing_bytes': len(diffs),
            'ranges': [{'offset': hex(s), 'tot': a[s:e + 1].hex(), 'mge': b[s:e + 1].hex()} for s, e in ranges]}


LENGTHS = {'category': 0x3a, 'snapshot': 0x51, 'switch': 0x6a}   # up to the next routine's first byte
CASES = [  # name, difficulty, saved category, saved stock, penalty percent, new item
    ('normal: 101 shields, 50 %, from a unit to an improvement', 1, 0, 101, 50, -1),
    ('same category: a unit after a unit', 1, 0, 101, 50, 5),
    ('back to the saved category', 1, 1, 101, 50, -3),
    ('Chieftain (difficulty 0) skips the penalty', 0, 0, 101, 50, -1),
    ('boundary: a stock of -1 loses the unsigned half', 1, 0, -1, 50, -1),
    ('penalty 100', 1, 0, 101, 100, -1),
    ('penalty 150 is not suppressed', 1, 0, 101, 150, -1),
    ('stock 32767: the largest positive word', 1, 0, 32767, 50, -1),
    ('stock 40000: above the engine\'s i16 input', 1, 0, 40000, 50, -1),
    ('stock 65535: a negative word, the largest unsigned value', 1, 0, 65535, 50, -1),
    ('item -36 after a unit: a category change in both', 1, 0, 101, 50, -36),
    ('item -36 after an ordinary improvement: a change in both', 1, 1, 101, 50, -36),
    ('the boundary item -35 after a unit: a change in both', 1, 0, 101, 50, -35),
    ('the boundary item -35 after an ordinary improvement: where the editions differ', 1, 1, 101, 50, -35),
]
SNAPSHOTS = [('an improvement with 300 shields', -3, 300), ('a unit with 300 shields', 7, 300),
             ('a deficit of -5', 7, -5), ('the item -36', -36, 40), ('the item -35', -35, 40)]


INITIAL = {0: 5, 1: -3, 2: -40}   # an item of each category, for the engine's expression


def experiment(tot_path, mge_path):
    tot, mge = Image(tot_path, 'tot'), Image(mge_path, 'mge')
    images = (('tot', tot), ('mge', mge))
    out = {'schema': SCHEMA,
           'sources': {name: {'file': os.path.basename(img.path), 'sha256': inv._sha256(img.data),
                              'pe_linked': img.pe['linked'],
                              'version': [v['string'] for v in inv.embedded_versions(img.data, img.sections)]}
                       for name, img in images},
           'method': "Unicorn runs the routines of each mapped executable; nothing is launched and no file "
                     "is written. Every operand address is read from the bytes. C06's formula and the "
                     "engine's expression are evaluated here as formulas, not run as programs."}
    for _name, img in images:
        o = img.operands()
        assert o['switch']['category_call'] == ENTRIES[img.label]['category'], 'the call misses the category routine'
        assert o['snapshot']['category_call'] == ENTRIES[img.label]['category']
        assert o['snapshot']['saved_category'] == o['switch']['saved_category']
        assert o['snapshot']['saved_stock'] in (o['switch']['saved_stock_load'], o['switch']['saved_stock_penalty'],
                                               o['switch']['saved_stock_word'])
        assert o['switch']['saved_stock_load'] == o['switch']['saved_stock_penalty'] == o['switch']['saved_stock_word']

    def shown(value):
        return hex(value) if isinstance(value, int) else value

    out['operands'] = {name: {part: {k: shown(v) for k, v in values.items()}
                              for part, values in img.operands().items()} for name, img in images}
    out['static'] = {
        'category_compare_values': {name: img.operands()['category']['compares'] for name, img in images},
        'bytes': {name: byte_differences(tot.read(ENTRIES['tot'][name], length),
                                         mge.read(ENTRIES['mge'][name], length)) for name, length in LENGTHS.items()}}
    cats = {name: img.categories() for name, img in images}
    fields = {name: img.city_fields() for name, img in images}
    differ = [i for i in cats['tot'] if cats['tot'][i] != cats['mge'][i]]
    out['dynamic'] = {
        'category': {name: runs(table) for name, table in cats.items()},
        'category_agreement': {'items': len(cats['tot']), 'differing_items': differ},
        'city_record': {name: {'item_address': hex(f['item']), 'shields_address': hex(f['shields']),
                               'stride': f['stride']} for name, f in fields.items()},
        'snapshot': [{'case': name, 'item': item, 'shields': shields, **{label: img.snapshot(item, shields)
                                                                         for label, img in images}}
                     for name, item, shields in SNAPSHOTS],
        'switch': []}
    for name, difficulty, saved, stock, penalty, item in CASES:
        row = {'case': name, 'difficulty': difficulty, 'saved_category': saved, 'saved_stock': stock,
               'penalty_percent': penalty, 'new_item': item,
               'category_of_new': {label: cats[label][item] for label, _img in images}}
        for label, img in images:
            row[label] = {'run': img.switch(difficulty, saved, stock, penalty, item),
                          'from_reading': reading(difficulty, saved, stock, penalty, cats[label][item])}
        # C06 is written for MGE and its category routine; the engine was ported from ToT's.
        row['c06_formula'] = c06(stock, penalty) if difficulty != 0 and cats['mge'][item] != saved \
            else s32(stock)
        row['engine_expression'] = engine(INITIAL[saved], item, stock, difficulty, penalty)
        out['dynamic']['switch'].append(row)
    rows = out['dynamic']['switch']
    out['conclusion'] = {
        'run_matches_reading': all(r[label]['run'] == r[label]['from_reading'] for r in rows for label, _i in images),
        'tot_matches_engine': all(r['engine_expression'] is None or r['engine_expression'] == r['tot']['run']
                                  for r in rows),
        'mge_matches_c06': all(r['mge']['run'] == r['c06_formula'] for r in rows),
        'tot_differs_from_mge_at': [r['case'] for r in rows if r['tot']['run'] != r['mge']['run']],
        'category_boundary': {'tot': runs(cats['tot']), 'mge': runs(cats['mge'])},
        'city_record_stride': {name: f['stride'] for name, f in fields.items()}}
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--tot', default=os.path.join(os.environ.get('CIVTOT_HOME', ''), 'civ2.bak'))
    ap.add_argument('--mge', default=os.path.join(os.environ.get('CIVMGE_HOME', ''), 'civ2.exe'))
    ap.add_argument('--out')
    ap.add_argument('--check', help='compare a stored record with a new run')
    args = ap.parse_args(argv)
    if unicorn is None:
        print('edition_switch_check: unicorn is not installed; see docs/environment.md', file=sys.stderr)
        return 2
    result = experiment(args.tot, args.mge)
    text = json.dumps(result, indent=1, sort_keys=True) + '\n'
    if args.out:
        with open(args.out, 'w', encoding='utf-8') as f:
            f.write(text)
    if args.check:
        same = open(args.check, encoding='utf-8').read() == text
        print('%s %s' % ('ok   ' if same else 'FAIL', args.check))
        return 0 if same else 1
    for row in result['dynamic']['switch']:
        print('%-66s ToT %7d  MGE %7d  C06 %7d  engine %7s' % (
            row['case'][:66], row['tot']['run'], row['mge']['run'], row['c06_formula'], row['engine_expression']))
    print('category runs: ToT %s | MGE %s' % (result['dynamic']['category']['tot'], result['dynamic']['category']['mge']))
    print('city record: %s' % result['dynamic']['city_record'])
    print('conclusion: %s' % result['conclusion'])
    return 0


if __name__ == '__main__':
    sys.exit(main())
