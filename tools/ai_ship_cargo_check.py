#!/usr/bin/env python3
"""Replay the original computer ship's cargo loading, carrying and port arrival."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random

import sea_transport_check as sea

IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'
COUNT = 2400
KINDS = ('depart', 'carry', 'arrive')
POLICY = 0x5F7270 + 3348 * sea.OWNER + 1
LAND_ROLES = {20: 1, 21: 5, 22: 7}
VECTORS = 'ai-ship-cargo-vectors.txt'
REPORT = 'ai-ship-cargo.json'


def run(binary):
    original = sea.Original(binary)
    rng = random.Random(56309)
    coverage = Counter()
    lines = ['# sea-transport vectors with the computer landmass policy appended']
    for index in range(COUNT):
        kind = KINDS[index % len(KINDS)]
        case = sea.random_case(rng, kind)
        sea.setup(original, case)
        original.w(sea.HUMAN_MASK, 0, '<B')
        policy = rng.choice((0, 1, 1, 4))
        original.w(POLICY, policy, '<B')
        for typ, role in LAND_ROLES.items():
            original.w(sea.TYPES + 40 * typ + 0x12, role, '<B')
        mover = case['units'][0]
        # A previous heading can refuse a ship turning straight back
        # before it reaches the cargo routine. No preceding step here.
        original.w(sea.UNITS + 40 * mover['slot'] + 0x0D, 0xFF, '<B')
        x, y = origin = mover['at']
        direction = case['direction']
        dest = x + sea.DX[direction], y + sea.DY[direction]
        before = {'origin': sea.stack(original, origin), 'dest': sea.stack(original, dest)}
        result = original.call(sea.MOVE, mover['slot'], direction, 3)
        after = {u['slot']: sea.unit_state(original, u['slot']) for u in case['units']}
        outcome = {
            'result': result, 'popups': original.popups, 'draws': original.draws,
            'units': after, 'origin': sea.stack(original, origin), 'dest': sea.stack(original, dest),
        }
        lines.append(f'{sea.encode(case, before, outcome)} {policy}')
        coverage[kind] += 1
        coverage[f'{kind}:moved'] += after[mover['slot']][:2] == dest
        for unit in case['units'][1:]:
            if unit['at'] == origin and unit['type'] in LAND_ROLES and after[unit['slot']][:2] == dest:
                coverage[f'{kind}:passengers'] += 1
                coverage[f'{kind}:orders-{unit["orders"]}'] += 1
                if policy == 1:
                    coverage[f'{kind}:defense-role-{LAND_ROLES[unit["type"]]}'] += 1
    return '\n'.join(lines) + '\n', coverage


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    assert hashlib.sha256(binary).hexdigest() == IDENTITY
    vectors, coverage = run(binary)
    report = json.dumps({
        'binary_sha256': IDENTITY, 'routines': ['0x54c69b', '0x56b9a4'], 'contexts': COUNT,
        'scope': 'Original move with computer ownership, synthetic mixed land roles, and port policy '
                 'values 0, 1 and 4. The ship has no previous heading. Uses the sea-transport probe’s UI and RNG stubs.',
        'coverage': dict(sorted(coverage.items())), 'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }, indent=2, ensure_ascii=False) + '\n'
    for name, body in ((VECTORS, vectors), (REPORT, report)):
        if args.check:
            assert (args.check / name).read_text(encoding='utf-8') == body, name
        else:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / name).write_text(body, encoding='utf-8')
    print(json.dumps(coverage, indent=2, sort_keys=True))


if __name__ == '__main__':
    main()
