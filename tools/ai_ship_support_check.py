#!/usr/bin/env python3
"""Probe the original ship dispatch's nearby-rival test and a city's coastal waters."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import random

import ai_ring_common as ring
import sea_transport_check as sea

SITE, WATERS = 0x56AF1F, 0x4359F9
SITE_RIVAL, WATER_SIZE = 0x6673F4, 0x61BCAC
OUT_SIZE, OUT_COUNT = 0x105000, 0x105004
IDENTITY = 'f9d20fc09287e96ca6ee95118294ebbc4db857cc9da672608d89d10bb1a1fd14'
CASES = 2_000
REGIONS = (0, 1, 2, 3, 4, 7, 255)
VECTORS = 'ai-ship-support-vectors.txt'
REPORT = 'ai-ship-support.json'


def compact_tile(o, at, fields):
    x, y = at
    if not 0 <= y < 20:
        return '-'
    tile = sea.TILE_BASE + 6 * sea.stored(x % 20, y)
    terrain, flags, region, owner = fields
    o.w(tile, terrain, '<B')
    o.w(tile + 1, flags, '<B')
    o.w(tile + 3, region, '<B')
    o.w(tile + 5, owner << 4, '<B')
    return f'{terrain:x}{flags:x}{region:02x}{owner:x}'


def probe(o, rng):
    case = ring.base_case(rng, edge=0.55)
    mover = case['units'][0]
    at, civ = mover['at'], mover['owner']
    # The coastal helper takes a city slot; its coordinates anchor the very same ring.
    case['cities'][0]['at'] = at
    ring.run_setup(o, case)
    sizes = [rng.choice((-9, -1, 0, 1, 2, 5, 37, 75)) for _ in REGIONS]
    allies = [rng.choice((0, 0, 4, 8, 8, 12, 0x2000)) for _ in range(8)]
    for region, size in zip(REGIONS, sizes):
        o.w(WATER_SIZE + 40 * region, size, '<h')
    for owner, word in enumerate(allies):
        o.w(ring.TREATY + ring.STRIDE * civ + 4 * owner, word, '<I')

    tuples = []
    for pos in (at, *ring.neighbours(at)):
        terrain = rng.choice((2, 2, 10, 10))
        flags = rng.choice((0, 0, 1, 1, 2, 3))
        owner = rng.choice((0, civ, civ, rng.randrange(1, 8), 15))
        tuples.append(compact_tile(o, pos, (terrain, flags, rng.choice(REGIONS), owner)))
    found = o.call(SITE, *at, civ)
    rival = o.r(SITE_RIVAL, '<i')
    o.w(OUT_SIZE, -9, '<i')
    o.w(OUT_COUNT, -9, '<i')
    water = o.call(WATERS, 1, OUT_SIZE, OUT_COUNT)
    size, count = o.r(OUT_SIZE, '<i'), o.r(OUT_COUNT, '<i')
    row = ' '.join((
        f'{at[0]},{at[1]},{civ}', ','.join(tuples), ','.join(map(str, allies)),
        ','.join(f'{r}:{s}' for r, s in zip(REGIONS, sizes)), '->',
        f'{found},{rival}', f'{water},{size},{count}',
    ))
    return row, found, rival, water, size, count


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--out', type=Path)
    mode.add_argument('--check', type=Path)
    args = parser.parse_args()
    binary = (Path(os.environ['CIVTOT_HOME']) / 'civ2.bak').read_bytes()
    assert hashlib.sha256(binary).hexdigest() == IDENTITY
    o = ring.Original(binary)
    rng = random.Random(0x4359F9)
    totals = Counter()
    lines = ['# x,y,civ center/ring(terrain,flags,region,owner in hex; - off map) treaty words regions:sizes -> rival answer,civ water last,size,direction count']
    for _ in range(CASES):
        row, hit, rival, water, size, count = probe(o, rng)
        lines.append(row)
        totals[f'danger:{hit}'] += 1
        totals[f'rival:{rival}'] += 1
        totals[f'water-region:{water}'] += 1
        totals['positive-size'] += size > 0
        totals[f'last-direction:{count}'] += 1
    vectors = '\n'.join(lines) + '\n'
    report = json.dumps({
        'binary_sha256': IDENTITY, 'routines': ['0x56af1f', '0x4359f9'], 'contexts': CASES,
        'scope': 'Original routines and callees over a generated tile ring, port, naval region sizes and treaty words.',
        'coverage': dict(sorted(totals.items())), 'vectors_sha256': hashlib.sha256(vectors.encode()).hexdigest(),
    }, indent=2) + '\n'
    for name, body in ((VECTORS, vectors), (REPORT, report)):
        if args.check:
            assert (args.check / name).read_text() == body, name
        else:
            args.out.mkdir(parents=True, exist_ok=True)
            (args.out / name).write_text(body)
    print(json.dumps(totals, indent=2))


if __name__ == '__main__':
    main()
