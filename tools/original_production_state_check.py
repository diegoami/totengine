#!/usr/bin/env python3
"""Probe the transient production state of unpatched Test of Time 1.1.

Run with the private ToT fixture and Unicorn/Capstone. The evidence stores
synthetic numeric inputs and outputs, never a game file or map image.
"""

import argparse
from collections import Counter
from functools import lru_cache
import hashlib
import json
import multiprocessing
import os
from pathlib import Path
import random
import struct

import unicorn
from unicorn import x86_const as ux

import original_production_check as chooser


CITIES, CIVS, UNIT_TABLE, UNIT_RULES = 0x5FD150, 0x5F68A0, 0x607C58, 0x5F4700
FOUND, FOUND_END = 0x4331EA, 0x43334A
WORK, SEARCH, INSERT_NOTE = 0x4CAD56, 0x4CA873, 0x4796D0
ROUND, ROUND_END, CITY_END, CITY_END_STOP = 0x4709D1, 0x4709FB, 0x4CB6F4, 0x4CB754
SUPPORT = 0x4C1BDF
WORK_FOUND, WORK_VALUE, WORK_X, WORK_Y, WORK_MAP = 0x5D75BC, 0x653854, 0x653860, 0x653868, 0x65386C
TOT_NAMES = ('food', 'settler_food', 'settlers', 'shields', 'support', 'trade', 'trade_lost',
             'happy', 'unhappy', 'row', 'waste', 'aggressive', 'supported_units')
REPORT = 'original-production-state.json'
VECTORS = 'original-production-state-vectors.txt'


def row(kind, label, *fields):
    return ' | '.join([f'{kind} {label}', *(' '.join(map(str, column)) for column in fields)]).rstrip()


class StateProbe(chooser.Machine):
    def __init__(self, *, execute_work_notes=False):
        super().__init__()
        self.world = chooser.World(self.native)
        self.action = None
        self.execute_work_notes = execute_work_notes
        addresses = (FOUND_END, SEARCH, 0x4CAEEC, 0x4CAF32, INSERT_NOTE, ROUND_END, CITY_END_STOP,
                     0x434E58, 0x4C20E3, 0x4C2225, 0x4C223A)
        for address in (*addresses, *chooser.WINDOW):
            self.uc.hook_add(unicorn.UC_HOOK_CODE, self._code, None, address, address)
        self.uc.ctl_flush_tb()

    def put(self, address, fmt, value):
        self.uc.mem_write(address, struct.pack('<' + fmt, value))

    def returned(self, result=0, purge=0):
        sp = self.uc.reg_read(ux.UC_X86_REG_ESP)
        self.uc.reg_write(ux.UC_X86_REG_EAX, result & 0xFFFFFFFF)
        self.uc.reg_write(ux.UC_X86_REG_ESP, sp + 4 + purge)
        self.uc.reg_write(ux.UC_X86_REG_EIP, self.native.get(sp, '<I'))

    def _at(self, uc, address):
        case = self.action
        if case is not None and case['kind'] == 'queue' and address == chooser.CHOOSER:
            self.returned(case['answer'])
            return
        if case is not None and case['kind'] == 'queue' and address in chooser.WINDOW:
            self.returned(purge=chooser.WINDOW[address])
            return
        super()._at(uc, address)
        if case is None:
            return

        kind = case['kind']
        if address == case.get('stop'):
            self.stopped = address
            uc.emu_stop()
        elif kind == 'work' and address == SEARCH:
            case['search_before'] = self.work_site()
            if case['control']:
                result = case['answer']
                if result is not None:
                    self.put_site(result)
                self.returned()
        elif kind == 'work' and address in (0x4CAEEC, 0x4CAF32):
            after = self.work_site()
            case['searches'].append(after if after != case['search_before'] else None)
        elif kind == 'work' and address == INSERT_NOTE:
            sp = uc.reg_read(ux.UC_X86_REG_ESP)
            owner, x, y, note, value, map_id = struct.unpack('<6i', uc.mem_read(sp + 4, 24))
            assert note == 0x15 and owner == case['owner']
            case['notes'].append((x, y, map_id, value))
            if not self.execute_work_notes:
                self.returned()
        elif kind == 'queue' and address == 0x434E58:
            case['middle'] = self.building_counts(case['owner'])
        elif kind == 'support' and address in (0x4C20E3, 0x4C2225, 0x4C223A):
            if address != 0x4C20E3 or chooser.s32(uc.reg_read(ux.UC_X86_REG_EAX)) >= 0:
                frame = uc.reg_read(ux.UC_X86_REG_EBP)
                case['sheltered'].add(self.native.get(frame - 0x14))

    def invoke(self, address, args=(), *, locals_=None, fourth=None):
        self._begin(bytes(0x20000), args, 'whole', None, None)
        if locals_ is not None:
            for offset, value in locals_.items():
                self.put(self.ebp - offset, 'i', value)
            if fourth is not None:
                self.put(self.ebp + 0x14, 'i', fourth)
            self.uc.reg_write(ux.UC_X86_REG_ESP, self.ebp - chooser.FRAME - chooser.SAVED)
            self.uc.reg_write(ux.UC_X86_REG_EBP, self.ebp)
        else:
            self.uc.reg_write(ux.UC_X86_REG_ESP, self.esp)
            self.uc.reg_write(ux.UC_X86_REG_EBP, chooser.STACK + 0x1F000)
        self._go(address)

    def work_site(self):
        if self.native.get(WORK_FOUND):
            return tuple(self.native.get(a) for a in (WORK_X, WORK_Y, WORK_MAP))
        return None

    def put_site(self, site):
        self.put(WORK_FOUND, 'i', int(site is not None))
        if site is not None:
            for address, value in zip((WORK_X, WORK_Y, WORK_MAP), site, strict=True):
                self.put(address, 'i', value)

    def bests(self):
        return [self.native.get(0x5F7370 + 3348 * civ, '<h') for civ in range(8)]

    def building_counts(self, owner):
        return list(self.uc.mem_read(0x5F6A20 + 3348 * owner, 80))

    def totals(self):
        return [self.native.get(chooser.TOTALS[name]) for name in TOT_NAMES]

    def map_tile(self, x, y):
        get = self.native.get
        width, height = get(0x6705A0, '<h'), get(0x6705A2, '<h')
        if not get(0x607638, '<H') & 0x8000:
            x %= width
        if 0 <= x < width and 0 <= y < height:
            return x, y, get(0x5DEAA8, '<I') + 6 * (y * (width // 2) + x // 2)
        return None


def start_worker():
    global MACHINE
    MACHINE = StateProbe()


@lru_cache(maxsize=1)
def base():
    state, raw = chooser.fresh_state(12000)
    state['world']['options'] |= 0x80
    return MACHINE.build(state, raw)


def pick_point(machine, index):
    get = machine.native.get
    width, height = get(0x6705A0, '<h'), get(0x6705A2, '<h')
    return ((8, 8), (0, 0), (width - 2, height - 2), (0, 8), (8, 0))[index % 5]


def founding_case(index, rng):
    m = MACHINE
    m.restore(base())
    m.put(0x607638, 'H', 0x8000 if index % 2 else 0)
    x, y = pick_point(m, index)
    flags = rng.choice((0x20000, 0x9000000, 0x80, 0x800, 0x80000, 0x200000))
    sizes = {1: 0, 2: 1, 3: 2, 4: 11, 255: rng.choice((1, 2, 7))}
    for region, size in sizes.items():
        m.put(0x61BCAC + 40 * region, 'h', size)
    dx, dy = [struct.unpack('<9b', m.uc.mem_read(a, 9)) for a in (0x5D1600, 0x5D1610)]
    inputs = []
    for offset_x, offset_y in zip(dx, dy, strict=True):
        tile = m.map_tile(x + offset_x, y + offset_y)
        if tile is None:
            inputs += [-1, 0, 0, 0]
            continue
        terrain = rng.choice((0, 1, 5, 10, 10, 10))
        river = int(rng.random() < 0.1)
        region = rng.choice(tuple(sizes))
        if index % 11 in (2, 3, 4):
            terrain, river, region = 1, 0, 1
            if len(inputs) == 0:
                terrain, region = 10, 255 if index % 11 != 4 else 2
            if len(inputs) == 4 and index % 11 == 3:
                terrain, region = 10, 255
        inputs += [terrain, river, region, sizes[region]]
        m.put(tile[2], 'B', terrain | river << 7)
        m.put(tile[2] + 3, 'B', region)
    m.put(CITIES + 6, 'I', flags)
    m.action = dict(kind='founding', stop=FOUND_END)
    m.invoke(FOUND, (x, y, 1), locals_={0x24: 0}, fourth=0)
    return row('founding', index, [flags], inputs, [m.native.get(CITIES + 6, '<I')])


def prepare_work_case(m, index, rng):
    m.restore(base())
    m.put(0x607638, 'H', 0x8000 if index % 2 else 0)
    x, y = pick_point(m, index)
    owner = rng.randrange(1, 8)
    flags = rng.choice((0, 0, 0x80000, 0x81000, 0x10000, 1))
    size = rng.choice((1, 3, 4, 5, 9))
    human, advance, palace = [int(rng.random() < 0.5) for _ in range(3)]
    for offset, fmt, value in ((0, 'h', x), (2, 'h', y), (4, 'h', 0), (6, 'I', flags),
                               (10, 'B', owner), (11, 'b', size), (54, 'B', palace << 1)):
        m.put(CITIES + offset, fmt, value)
    m.put(0x60765B, 'B', human << owner)
    m.put(0x5F6900 + 3348 * owner + 67 // 8, 'B', advance << (67 % 8))
    dx, dy = [struct.unpack('<21b', m.uc.mem_read(a, 21)) for a in (0x5D1620, 0x5D1650)]
    pollution = []
    for n, (offset_x, offset_y) in enumerate(zip(dx, dy, strict=True)):
        tile = m.map_tile(x + offset_x, y + offset_y)
        if tile is None:
            continue
        bits = 0
        if index % 4 == 0 or n == 20:
            bits = rng.choice((0, 0, 0x80, 0x82, 0x81))
        m.put(tile[2] + 1, 'B', bits)
        if n < 20 and bits & 0x82 == 0x80:
            pollution += [tile[0], tile[1], 0]
    weight = rng.choice((-1, 0, 1, 2, 3, 6, 8, 0x7FFFFFFF))
    m.put(WORK_VALUE, 'i', weight)
    old_site = (6, 6, 0) if index % 3 == 0 else None
    new_site = (12, 12, 0) if index % 5 in (1, 2) else None
    m.put_site(old_site)
    case = dict(kind='work', owner=owner, control=(index % 9 != 0), answer=new_site, notes=[], searches=[])
    m.action = case
    inputs = [flags, size, human, advance, palace, weight, int(case['control']), *(old_site or ())]
    return inputs, pollution


def work_case(index, rng):
    m = MACHINE
    inputs, pollution = prepare_work_case(m, index, rng)
    case = m.action
    m.invoke(WORK, (0,))
    after = m.work_site()
    return row('work', index, inputs,
               pollution, [value for result in case['searches'] for value in (result or (-1, 0, 0))],
               [m.native.get(CITIES + 6, '<I'), m.native.get(WORK_VALUE), *(after or ())],
               [value for note in case['notes'] for value in note])


def best_case(index, rng):
    m = MACHINE
    m.restore(base())
    civ = rng.randrange(8)
    old = [rng.choice((-32768, -3, 0, 1, 3, 12, 32767)) for _ in range(8)]
    for owner, value in enumerate(old):
        m.put(0x5F7370 + 3348 * owner, 'h', value)
    shields = rng.choice((-5, 0, 1, 4, 100, 16384, 32770, 0x40000000))
    support = rng.choice((-2, 0, 1, 2, 10, 100))
    m.put(0x65384C, 'i', shields)
    m.put(0x6537E8, 'i', support)
    m.put(0x5D75B8, 'i', 5)
    if index % 3 == 0:
        m.action = dict(kind='best', stop=ROUND_END)
        m.invoke(ROUND, (civ,))
        phase = 0
    else:
        m.action = dict(kind='best', stop=CITY_END_STOP)
        m.invoke(CITY_END, locals_={0x24: civ})
        phase = 1
    return row('best', index, [civ, phase, shields, support], old, m.bests(), [m.native.get(0x5D75B8)])


def queue_case(index, rng):
    m = MACHINE
    m.restore(base())
    owner = rng.randrange(8)
    m.put(CITIES + 10, 'B', owner)
    m.put(0x60765B, 'B', 0)
    m.put(0x6031B8, 'i', 1)
    old = rng.choice((-39, -5, -1, 0, 2, 30, 79))
    answer = rng.choice((99, 99, old, -39, -15, 0, 1, 2, 30, 79))
    m.put(CITIES + 59, 'b', old)
    initial = [rng.choice((0, 1, 2, 9, 255)) for _ in range(80)]
    m.uc.mem_write(0x5F6A20 + 3348 * owner, bytes(initial))
    case = dict(kind='queue', owner=owner, answer=answer)
    m.action = case
    m.invoke(chooser.WRAPPER, (0, 99))
    return row('queue', index, [owner, old, answer, m.native.get(CITIES + 59, '<b')], initial,
               case['middle'], m.building_counts(owner))


def cache_case(index):
    m = MACHINE
    state, raw = chooser.fresh_state(12200 + index)
    state['world']['options'] |= 0x80
    city_a, city_b = [spec[0] for spec in state['asks'][:2]]
    m.restore(m.build(state, raw))
    m.invoke(chooser.RECALCULATE, (city_a, 1))
    first = m.totals()
    m.invoke(chooser.RECALCULATE, (city_b, 0))
    unforced = m.totals()
    markers = [m.native.get(0x5D75B8)]
    owner = state['cities'][city_a]['owner']
    m.action = dict(kind='best', stop=CITY_END_STOP)
    m.invoke(CITY_END, locals_={0x24: owner})
    m.action = None
    m.invoke(chooser.RECALCULATE, (city_b, 0))
    retained = m.totals()
    markers += [m.native.get(0x5D75B8)]
    m.invoke(chooser.RECALCULATE, (city_b, 1))
    markers += [m.native.get(0x5D75B8)]
    return row('cache', index, [city_a, city_b, owner], first, unforced, retained, m.totals(), markers)


def support_case(index, rng):
    m = MACHINE
    m.restore(base())
    get = m.native.get
    owner = rng.randrange(1, 8)
    home = 0
    family = rng.choice((0, 0, 1, 2))
    m.put(0x607782, 'B', family)
    m.put(0x607638, 'H', 0)
    m.put(0x60765B, 'B', 1 << owner)
    m.put(0x607668, 'h', 3)
    places = ((8, 8), (16, 8), (24, 8), (10, 8), (32, 8), (18, 8), (20, 8))
    for i, (x, y) in enumerate(places):
        tile = m.map_tile(x, y)
        assert tile is not None
        m.put(tile[2] + 1, 'B', 2 if i < 3 else 0x40 if i in (3, 4) else 0)
        if i < 3:
            record = CITIES + 92 * i
            for offset, fmt, value in ((0, 'h', x), (2, 'h', y), (4, 'h', 0),
                                       (10, 'B', owner if i != 2 else (owner % 7) + 1),
                                       (11, 'b', 6), (86, 'I', i + 1)):
                m.put(record + offset, fmt, value)
    count = 18
    m.put(0x607666, 'h', count)
    inputs = []
    for slot in range(count):
        x, y = rng.choice(places)
        live, ours, homed = [int(rng.random() < 0.8) for _ in range(3)]
        role = rng.choice((0, 1, 2, 3, 4, 5, 6, 7))
        armed, air = [int(rng.random() < 0.5) for _ in range(2)]
        inputs.append([int(live and ours and homed), role, armed, air, int((x, y) == places[0])])
        rule = UNIT_RULES + 40 * slot
        m.put(rule + 9, 'b', 1 if air else 0)
        m.put(rule + 12, 'b', armed)
        m.put(rule + 18, 'b', role)
        unit = UNIT_TABLE + 40 * slot
        for offset, fmt, value in ((0, 'h', x), (2, 'h', y), (4, 'h', 0), (8, 'B', slot),
                                   (9, 'B', owner if ours else (owner % 7) + 1),
                                   (18, 'B', home if homed else 1), (30, 'I', slot + 1 if live else 0)):
            m.put(unit + offset, fmt, value)
    case = dict(kind='support', sheltered=set())
    m.action = case
    m.invoke(SUPPORT, (home,))
    for i in case['sheltered']:
        inputs[i][-1] = 1
    return row('support', index, [family], [entry for unit in inputs for entry in unit],
               [get(0x65388C), get(0x653864)])


CASES = {'founding': (256, founding_case), 'work': (256, work_case), 'best': (192, best_case),
         'queue': (192, queue_case), 'cache': (32, None), 'support': (160, support_case)}


def job(spec):
    kind, index = spec
    try:
        if kind == 'cache':
            return cache_case(index)
        rng = random.Random(f'production state {kind} {index}')
        return CASES[kind][1](index, rng)
    finally:
        MACHINE.action = None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    target = parser.add_mutually_exclusive_group(required=True)
    target.add_argument('--out', type=Path)
    target.add_argument('--check', type=Path)
    parser.add_argument('--jobs', type=int, default=2)
    args = parser.parse_args()
    if not os.environ.get('CIVTOT_HOME'):
        parser.error('CIVTOT_HOME must name the private ToT installation')
    tasks = [(kind, index) for kind, (count, _) in CASES.items() for index in range(count)]
    with multiprocessing.Pool(args.jobs, initializer=start_worker) as pool:
        lines = list(pool.imap(job, tasks, chunksize=4))
    assert len({line.split(' | ', 1)[0] for line in lines}) == len(lines), 'duplicate case label'
    vectors = '# Native Test of Time 1.1 transient production state witnesses.\n' + '\n'.join(lines) + '\n'
    report = {
        'edition': 'Test of Time 1.1 (civ2.bak, unpatched)',
        'executable_sha256': hashlib.sha256((Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()).hexdigest(),
        'command': 'CIVTOT_HOME=/path/to/CIVTOT python3 tools/original_production_state_check.py --check docs/evidence',
        'contexts': dict(Counter(line.split()[0] for line in lines)),
        'boundaries': {
            'founding': 'Original adjacency seam 0x4331ea..0x43334a; all map callees run.',
            'work': 'Original 0x4cad56. Original or supplied 0x4ca873 search answers. Note calls recorded.',
            'best': 'Original 0x4709d1..0x4709fb reset and 0x4cb6f4..0x4cb754 finalization.',
            'queue': 'Original 0x434d81 with a supplied chooser answer and the chooser harness UI stubs. '
                     'Count bytes recorded before, during and after.',
            'cache': 'Two original forced 0x4c5268 updates, unforced cache reads and the finalization marker clear.',
            'support': 'Original 0x4c1bdf support scan with measured city and fortress shelter facts.',
        },
        'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }
    success = True
    for name, result in ((REPORT, json.dumps(report, indent=2) + '\n'), (VECTORS, vectors)):
        if args.out:
            (args.out / name).write_text(result, encoding='utf-8')
        if args.check:
            same = (args.check / name).read_text(encoding='utf-8') == result
            print(f'{"ok" if same else "FAIL"} {name}')
            success &= same
    print(json.dumps(report, indent=2))
    return int(not success)


if __name__ == '__main__':
    raise SystemExit(main())
