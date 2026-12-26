#!/usr/bin/env python3
"""Compose the original sea stack pass and transport prelude through a naval exit."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random

import ai_ferry_stack_check as stack
import ai_ring_common as ring
import air_units_check as au
import pillage_check as pc

COUNT = 2_000
IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'
TURN = 0x607648


class Original(stack.Original):
    STOPS = {0x512950: '512950', 0x513464: '513464', 0x514344: '514344'}


def native_case(o, rng, index):
    case = stack.random_case(rng)
    mover = case['units'][0]
    owner = mover['owner']
    turn = rng.choice((1, 2, 7, 8, 15, 101, 220))
    hold_flag = rng.choice((0, 0, 1))
    near = rng.choice((0, 0, 1, 2, 8, 9999))
    work = rng.choice((0, 1, 4, 127, 128, 200, 255))
    role = (2, 4, 4, 2, 0)[index % 5]
    case['types'][mover['type']] = (2, role)
    holds = {kind: rng.choice((0, 1, 2, 3, 4, 8)) for kind in case['types']}
    if role == 4:
        holds[mover['type']] = rng.choice((1, 2, 3, 4, 8))
    pc.setup(o, case)
    o.w(TURN, turn, '<h')
    for kind, (domain, type_role) in case['types'].items():
        base = au.TYPES + 40 * kind
        o.w(base + 9, domain, '<B')
        o.w(base + 0x11, holds[kind], '<B')
        o.w(base + 0x12, type_role, '<B')
    for unit in case['units']:
        o.w(au.UNITS + 40 * unit['slot'] + 0x11, unit['orders'], '<B')
    active = au.UNITS + 40 * mover['slot']
    o.w(active + 0x0F, work, '<B')
    locals_ = {
        0x144: 2, 0x168: mover['slot'], 0x3C: case['own_slot'], 0x11C: case['requested'],
        0x38: case['own_distance'], 0xF4: case['counter'], 0xE0: role, 0xD0: mover['at'][0],
        0xE4: mover['at'][1], 0x180: owner, 0x178: near, 0x1C: hold_flag,
    }
    stop = o.run_part(locals_)
    encoded_locals = ','.join(f'{key:x}:{value}' for key, value in sorted(locals_.items()))
    types = '+'.join(f'{kind}:{domain}:{type_role}:{holds[kind]}'
                     for kind, (domain, type_role) in sorted(case['types'].items()))
    units = ring.enc_units(case, ring.stack_positions(o, case))
    frame = '+'.join(f'{key:x}={value:x}' for key, value in sorted(o.writes.items()))
    orders = '+'.join(f"{u['slot']}:{o.r(au.UNITS + 40 * u['slot'] + 0x11, '<B')}" for u in case['units'])
    plans = '+'.join(o.plan_calls) or '-'
    answer = o.r(active + 0x0F, '<B')
    return ' '.join((encoded_locals, types, units, f'{turn},{work}', '->', stop, frame, orders, plans,
                     str(answer))), stop, answer != work


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    assert hashlib.sha256(binary).hexdigest() == IDENTITY
    o = Original(binary)
    rng = random.Random(0x5125A8)
    totals = Counter()
    lines = ['# frame locals, type rows, stacked units, turn and work -> exit, changed locals, unit orders, plan clears, work']
    for index in range(COUNT):
        row, stop, changed = native_case(o, rng, index)
        lines.append(row)
        totals[stop] += 1
        totals['work-changed'] += changed
    vectors = '\n'.join(lines) + '\n'
    report = json.dumps({
        'binary_sha256': IDENTITY, 'entry': '0x5125a8', 'contexts': COUNT,
        'boundary': 'Sea stack orders followed by the transport prelude when role is 4. '
                    'The plan clear at 0x4792e5 is recorded and stubbed.',
        'coverage': dict(sorted(totals.items())), 'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }, indent=2) + '\n'
    for name, body in (('ai-ship-prelude-vectors.txt', vectors), ('ai-ship-prelude.json', report)):
        if args.check:
            assert (args.check / name).read_text() == body, name
        else:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / name).write_text(body)
    print(json.dumps(totals, indent=2))


if __name__ == '__main__':
    main()
