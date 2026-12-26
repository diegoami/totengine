#!/usr/bin/env python3
"""Probe the worked-tile contribution to the city work request scratch."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random

from ai_work_site_check import CIV_DATA, HEIGHT, IDENTITY, Original, TECHS, WIDTH, WORK_FOUND, WORK_SITE, setup, tile
from palace_waste_check import RADIUS
import sea_transport_check as sea

ENTRY, PHASE, VALUE = 0x4C2B1F, 0x5D75A8, 0x653854
REPORT, VECTORS = 'ai-work-scratch.json', 'ai-work-scratch-vectors.txt'
CASES = 2000


def run(original, seed):
    rng = random.Random(f'E6 work scratch {seed}')
    owner = rng.randrange(1, 8)
    x, y = 16, 12
    advances = tuple(n for n in (7, 67) if rng.random() < 0.5)
    chosen = sorted(rng.sample(range(20), rng.randrange(1, 9))) + [20]
    world_tiles = [[0x42, 0, 0, 1, 0xff, 0xf0] for _ in range(WIDTH * HEIGHT // 2)]
    records = []
    for radius in chosen:
        dx, dy = RADIUS[radius]
        if radius == 20:
            ground, improvement = 2, 2
        else:
            ground = rng.choice((0, 1, 2, 3, 5, 6, 8, 10))
            improvement = rng.choice((0, 0, 4, 8, 0x10, 0x30, 0x40, 0x80))
        base = ground | 0x40 | (0x80 if rng.random() < 0.3 else 0)
        world_tiles[tile(x + dx, y + dy)] = [base, improvement, 0, 1, 0xff, owner << 4]
        records.append((radius, base, improvement))
    setup(original, ('scratch', True, owner, 0, 0, [], world_tiles, [(x, y, owner)], 1))
    original.w(PHASE, 1, '<i')
    original.w(VALUE, 0, '<i')
    original.w(0x607652, 0, '<B')
    original.cpu.mem_write(0x607736, b'\xff\xff' * 28)
    for terrain in range(11):
        row = sea.TERRAIN + terrain * 24
        original.w(row + 2, 1, '<b')
        original.w(row + 3, 0, '<b')
        original.w(row + 4, terrain % 3, '<b')
    for civ in range(8):
        address = sea.HEAP + 0x1000 * civ
        original.w(0x5DEAD0 + 4 * civ, address, '<I')
        original.w(0x676318 + 4 * civ, address, '<I')
    for tech in advances:
        address = TECHS + owner * CIV_DATA + tech // 8
        original.w(address, original.r(address, '<B') | (1 << tech % 8), '<B')
    for radius in chosen:
        original.call(ENTRY, 0, radius, 1)
    value = original.r(VALUE, '<i')
    site = tuple(original.r(a, '<i') for a in WORK_SITE) if original.r(WORK_FOUND, '<i') else ()
    return owner, advances, records, value, site


def encode(values):
    return ','.join(map(str, values)) or '-'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    digest = hashlib.sha256(binary).hexdigest()
    if digest != IDENTITY:
        parser.error('CIVTOT_HOME must contain the pinned ToT 1.1 civ2.bak')
    original = Original(binary)
    lines = ['# case owner advances worked-radius,terrain-byte,improvements -> weight[,x,y,map]']
    outcomes = Counter()
    for seed in range(CASES):
        owner, advances, records, value, site = run(original, seed)
        outcomes['sites'] += bool(site)
        outcomes['pollution_weight'] += value != 0
        text = '+'.join(map(encode, records))
        lines.append(f'{seed} {owner} {encode(advances)} {text} -> {encode((value, *site))}')
    vectors = '\n'.join(lines) + '\n'
    report = json.dumps({
        'source': 'unpatched ToT 1.1 civ2.bak', 'binary_sha256': digest, 'contexts': CASES,
        'routine': '0x4c2b1f, worked radius tiles in city-phase mode (0x5d75a8 = 1)',
        'outcomes': dict(outcomes), 'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }, indent=2) + '\n'
    for filename, body in ((REPORT, report), (VECTORS, vectors)):
        if args.check:
            assert (args.check / filename).read_text() == body, filename
        else:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / filename).write_text(body)
    print(f'{CASES} worked-tile groups, {outcomes["sites"]} sites, {outcomes["pollution_weight"]} pollution weights')


if __name__ == '__main__':
    main()
