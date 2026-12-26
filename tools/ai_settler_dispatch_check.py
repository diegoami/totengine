"""Probe standing and new Settler jobs through the native dispatcher."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random
import struct

from unicorn import UC_HOOK_CODE
from terrain_work_check import (
    ACTIVE, FIELDS, HUMAN_MASK, JOBS, OWNER, UNITS, Original as TerrainOriginal,
    parse_terrain, random_case, setup, tile_state,
)

ENTRY, VIEW, AI, JOB, WORK = 0x51B2BF, 0x46D7ED, 0x50EE31, 0x4A399A, 0x4A2560
TURN = 0x607648
COUNT = 2000
REPORT, VECTORS = 'ai-settler-dispatch.json', 'ai-settler-dispatch-vectors.txt'
IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'


class Original(TerrainOriginal):
    def __init__(self, binary, terrain, cosmic):
        super().__init__(binary, terrain, cosmic)
        self.observed = []
        self.request = None
        self.answer = 0
        for address, hook in ((VIEW, self.view), (AI, self.ai), (JOB, self.job), (WORK, self.work)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)
        self.cpu.ctl_flush_tb()

    def reply(self, answer):
        sp = self.cpu.reg_read(self.sp)
        self.cpu.reg_write(self.ax, answer)
        self.cpu.reg_write(self.ip, self.r(sp, '<I'))
        self.cpu.reg_write(self.sp, sp + 4)

    def view(self, *_):
        self.reply(0)

    def ai(self, *_):
        if self.request is not None:
            self.w(UNITS + 0x11, self.request, '<B')
            self.request = None
        self.reply(self.answer)

    def job(self, *_):
        sp = self.cpu.reg_read(self.sp)
        assert self.r(sp + 4, '<i') == 0
        self.observed.append('dispatch')

    def work(self, *_):
        sp = self.cpu.reg_read(self.sp)
        self.observed.append(f'work:{self.r(sp + 4, "<i")}:{self.r(sp + 8, "<i")}')


def run(original, index):
    rng = random.Random(f'E4 dispatcher {index}')
    job = JOBS[index % len(JOBS)]
    case = random_case(rng, job)
    if job == 8 and case['terrain'] == 10:
        case['terrain'] = 1
    kind = ('standing', 'new', 'exhausted', 'refused')[index // len(JOBS) % 4]
    case['units'] = [rng.choice((0, 0, 1, 3))]
    case['orders'] = [0xff if kind == 'new' else job]
    case['counters'] = [rng.randrange(4) if kind != 'new' else 0]
    setup(original, case)
    original.w(HUMAN_MASK, 0, '<B')
    original.w(0x607655, OWNER, '<B')
    original.w(0x607660, 1, '<h')
    original.w(0x607666, 1, '<h')
    original.w(ACTIVE, 0, '<h')
    original.w(TURN, 37, '<h')
    original.w(UNITS + 0x0a, 3 if kind == 'exhausted' else 0, '<B')
    original.request = job if kind == 'new' else None
    original.answer = int(kind == 'refused')

    def visit():
        original.observed.clear()
        original.call(ENTRY)
        orders = original.r(UNITS + 0x11, '<B')
        count = original.r(UNITS + 0x0f, '<B')
        spent = original.r(UNITS + 0x0a, '<B')
        tile = tile_state(original, case)
        calls = tuple(original.observed)
        return orders, count, spent, *tile, calls

    first, repeat = visit(), visit()
    original.w(UNITS + 0x0a, 0, '<B')
    original.w(TURN, 38, '<h')
    original.answer = 0
    next_turn = visit()
    return kind, case, first, repeat, next_turn


def encode(item):
    if isinstance(item, list):
        return ','.join(map(str, item)) or '-'
    if isinstance(item, bool):
        return str(int(item))
    return str(item)


def visit_text(visit):
    return ','.join(map(str, visit[:-1])) + ',' + ('+'.join(visit[-1]) or '-')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    home = Path(os.environ['CIVTOT_HOME'])
    binary = (home / 'civ2.bak').read_bytes()
    assert hashlib.sha256(binary).hexdigest() == IDENTITY
    rules = (home / 'Original/Rules.txt').read_text(encoding='latin-1')
    rows = rules.split('@COSMIC', 1)[1].split('\n@', 1)[0].splitlines()[1:]
    cosmic = [int(line.split(';')[0]) for line in rows if line.strip() and line.strip()[0].isdigit()][:22]
    original = Original(binary, parse_terrain(rules), cosmic)
    totals = Counter()
    lines = ['# mode x y and terrain-work case fields -> visits (orders,work,spent,terrain,improvements,job calls)']
    for index in range(COUNT):
        kind, case, first, repeat, next_turn = run(original, index)
        totals[kind] += 1
        totals[f'{kind}+work'] += any(call.startswith('work:') for call in first[-1])
        totals['repeat-work'] += any(call.startswith('work:') for call in repeat[-1])
        totals['next-work'] += any(call.startswith('work:') for call in next_turn[-1])
        assert (first[-1] != ()) == (kind in ('standing', 'new')), (index, kind, first)
        assert repeat == (*first[:-1], ()), (index, kind, first, repeat)
        lines.append(' '.join((kind, str(case['x']), str(case['y']), *(encode(case[key]) for key in FIELDS),
                               '->', *(visit_text(v) for v in (first, repeat, next_turn)))))
    vectors = '\n'.join(lines) + '\n'
    data = json.dumps({
        'edition': 'unpatched ToT 1.1 civ2.bak', 'binary_sha256': IDENTITY,
        'rules_sha256': hashlib.sha256(rules.encode('latin-1')).hexdigest(),
        'routines': ['0x51b2bf', '0x4a399a', '0x4a2560'], 'contexts': COUNT,
        'replacements': {'0x50ee31': 'standing job or directed new job and dispatch answer',
                         '0x46d7ed': 'view refresh', 'terrain_work_check': 'presentation calls'},
        'coverage': dict(totals), 'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }, indent=2) + '\n'
    for filename, body in ((REPORT, data), (VECTORS, vectors)):
        if args.check:
            assert (args.check / filename).read_text() == body, filename
        else:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / filename).write_text(body)
    print(json.dumps(totals, indent=2))


if __name__ == '__main__':
    main()
